//! Moteur audio.
//!
//! La sortie audio vit dans un thread dédié qui reçoit des commandes par canal.
//! Ce thread publie régulièrement l'état de lecture via l'évènement
//! `lecteur:etat`, et `lecteur:fin` quand une piste se termine d'elle-même.
//! La file d'attente est gérée côté interface : le moteur ne joue qu'une piste à la fois.

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};
use serde::Serialize;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const INTERVALLE: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Etat {
    pub piste_id: Option<i64>,
    pub position: f64,
    pub duree: f64,
    pub en_lecture: bool,
}

enum Commande {
    Charger {
        id: i64,
        chemin: PathBuf,
        duree: f64,
        position: f64,
        demarrer: bool,
    },
    Pause,
    Reprendre,
    Chercher(f64),
    Volume(f32),
    Arreter,
}

pub struct Lecteur {
    envoi: Sender<Commande>,
    etat: Arc<Mutex<Etat>>,
}

impl Lecteur {
    pub fn demarrer(app: AppHandle) -> Self {
        let (envoi, reception) = mpsc::channel();
        let etat = Arc::new(Mutex::new(Etat::default()));
        let etat_thread = etat.clone();
        std::thread::Builder::new()
            .name("sillon-audio".into())
            .spawn(move || boucle(app, reception, etat_thread))
            .expect("impossible de démarrer le thread audio");
        Lecteur { envoi, etat }
    }

    pub fn etat(&self) -> Etat {
        self.etat.lock().map(|e| e.clone()).unwrap_or_default()
    }

    fn envoyer(&self, c: Commande) {
        // Le thread audio ne s'arrête qu'à la fermeture de l'application.
        let _ = self.envoi.send(c);
    }

    pub fn charger(&self, id: i64, chemin: PathBuf, duree: f64, position: f64, demarrer: bool) {
        self.envoyer(Commande::Charger {
            id,
            chemin,
            duree,
            position,
            demarrer,
        });
    }

    pub fn pause(&self) {
        self.envoyer(Commande::Pause);
    }

    pub fn reprendre(&self) {
        self.envoyer(Commande::Reprendre);
    }

    pub fn chercher(&self, secondes: f64) {
        self.envoyer(Commande::Chercher(secondes));
    }

    pub fn volume(&self, v: f32) {
        self.envoyer(Commande::Volume(v));
    }

    pub fn arreter(&self) {
        self.envoyer(Commande::Arreter);
    }
}

struct Sortie {
    // Doit rester vivant tant que le `Player` joue.
    _flux: MixerDeviceSink,
    player: Player,
}

fn ouvrir_sortie(volume: f32) -> Result<Sortie, String> {
    let mut flux = DeviceSinkBuilder::from_default_device()
        .and_then(|b| b.open_sink_or_fallback())
        .map_err(|e| format!("aucune sortie audio disponible : {e}"))?;
    flux.log_on_drop(false);
    let player = Player::connect_new(flux.mixer());
    player.set_volume(courbe_volume(volume));
    Ok(Sortie {
        _flux: flux,
        player,
    })
}

/// L'oreille perçoit le volume de façon logarithmique : une courbe
/// quadratique rend le curseur plus naturel.
fn courbe_volume(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v
}

fn decoder(chemin: &PathBuf) -> Result<Decoder<BufReader<File>>, String> {
    let fichier = File::open(chemin).map_err(|e| format!("fichier introuvable : {e}"))?;
    let taille = fichier.metadata().map(|m| m.len()).unwrap_or(0);
    let mut builder = Decoder::builder()
        .with_data(BufReader::new(fichier))
        .with_byte_len(taille)
        .with_seekable(true)
        .with_gapless(true);
    if let Some(ext) = chemin.extension().and_then(|e| e.to_str()) {
        builder = builder.with_hint(ext);
    }
    builder
        .build()
        .map_err(|e| format!("format non pris en charge : {e}"))
}

fn boucle(app: AppHandle, reception: Receiver<Commande>, etat: Arc<Mutex<Etat>>) {
    let mut sortie: Option<Sortie> = None;
    let mut volume = 1.0f32;
    // Vrai tant qu'une piste est chargée et n'a pas atteint sa fin.
    let mut active = false;

    let publier = |etat: &Arc<Mutex<Etat>>, maj: &dyn Fn(&mut Etat)| {
        let copie = {
            let mut e = etat.lock().unwrap_or_else(|e| e.into_inner());
            maj(&mut e);
            e.clone()
        };
        let _ = app.emit("lecteur:etat", copie);
    };

    loop {
        let commande = match reception.recv_timeout(INTERVALLE) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => break,
        };

        let tick = commande.is_none();
        match commande {
            Some(Commande::Charger {
                id,
                chemin,
                duree,
                position,
                demarrer,
            }) => {
                if sortie.is_none() {
                    match ouvrir_sortie(volume) {
                        Ok(s) => sortie = Some(s),
                        Err(e) => {
                            let _ = app.emit("lecteur:erreur", e);
                            continue;
                        }
                    }
                }
                let s = sortie.as_ref().expect("sortie ouverte juste au-dessus");
                s.player.clear();
                match decoder(&chemin) {
                    Ok(source) => {
                        s.player.append(source);
                        if position > 0.0 {
                            let _ = s.player.try_seek(Duration::from_secs_f64(position));
                        }
                        if demarrer {
                            s.player.play();
                        }
                        active = true;
                        publier(&etat, &|e| {
                            e.piste_id = Some(id);
                            e.duree = duree;
                            e.position = position;
                            e.en_lecture = demarrer;
                        });
                    }
                    Err(e) => {
                        active = false;
                        publier(&etat, &|e| {
                            e.piste_id = Some(id);
                            e.en_lecture = false;
                        });
                        let _ = app.emit("lecteur:erreur", format!("{} : {e}", chemin.display()));
                        let _ = app.emit("lecteur:fin", id);
                    }
                }
            }
            Some(Commande::Pause) => {
                if let Some(s) = &sortie {
                    s.player.pause();
                }
                publier(&etat, &|e| e.en_lecture = false);
            }
            Some(Commande::Reprendre) => {
                if let (Some(s), true) = (&sortie, active) {
                    s.player.play();
                    publier(&etat, &|e| e.en_lecture = true);
                }
            }
            Some(Commande::Chercher(secondes)) => {
                if let (Some(s), true) = (&sortie, active) {
                    let cible = secondes.max(0.0);
                    if s.player.try_seek(Duration::from_secs_f64(cible)).is_ok() {
                        publier(&etat, &|e| e.position = cible);
                    }
                }
            }
            Some(Commande::Volume(v)) => {
                volume = v;
                if let Some(s) = &sortie {
                    s.player.set_volume(courbe_volume(v));
                }
            }
            Some(Commande::Arreter) => {
                if let Some(s) = &sortie {
                    s.player.clear();
                }
                active = false;
                publier(&etat, &|e| *e = Etat::default());
            }
            None => {}
        }

        // Tick : progression et détection de fin de piste.
        if let (Some(s), true) = (&sortie, active) {
            if s.player.empty() {
                active = false;
                let id = etat.lock().ok().and_then(|e| e.piste_id);
                publier(&etat, &|e| {
                    e.en_lecture = false;
                    e.position = e.duree;
                });
                if let Some(id) = id {
                    let _ = app.emit("lecteur:fin", id);
                }
            } else if !s.player.is_paused() && tick {
                let position = s.player.get_pos().as_secs_f64();
                publier(&etat, &|e| e.position = position);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::courbe_volume;

    #[test]
    fn courbe_de_volume_bornee() {
        assert_eq!(courbe_volume(-1.0), 0.0);
        assert_eq!(courbe_volume(2.0), 1.0);
        assert!((courbe_volume(0.5) - 0.25).abs() < f32::EPSILON);
    }
}
