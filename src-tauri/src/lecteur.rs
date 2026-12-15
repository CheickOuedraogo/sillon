//! Moteur audio.
//!
//! La sortie audio vit dans un thread dédié qui reçoit des commandes par canal.
//! Ce thread publie régulièrement l'état de lecture via l'évènement
//! `lecteur:etat`, et `lecteur:fin` quand une piste se termine d'elle-même.
//! La file d'attente est gérée côté interface : le moteur ne joue qu'une piste à la fois.
//!
//! Avec le fondu enchaîné, `lecteur:fin` est émis quelques secondes avant la fin
//! réelle : la piste chargée ensuite monte pendant que l'ancienne s'efface.

use crate::egaliseur::{self, Egaliseur};
use crate::ffmpeg;
use crate::scanner;
use crate::spectre::{self, Sonde, TamponPartage};
use crate::volume;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// Rythme du visualiseur ; l'état n'est publié qu'une fois sur `IMAGES_PAR_ETAT`.
const INTERVALLE: Duration = Duration::from_millis(40);
const INTERVALLE_REPOS: Duration = Duration::from_millis(250);
const IMAGES_PAR_ETAT: u32 = 6;
/// Pendant un fondu, le volume est ajusté plus souvent pour rester lisse.
const INTERVALLE_FONDU: Duration = Duration::from_millis(15);
/// Fondu appliqué lorsqu'on change de titre à la main.
const FONDU_MANUEL: f64 = 0.4;

/// Réglages sonores choisis dans l'interface.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReglagesSon {
    /// Gains en décibels des 10 bandes, ou rien si l'égaliseur est coupé.
    pub egaliseur: Option<[f32; 10]>,
    /// Durée du fondu enchaîné en secondes, 0 pour enchaîner sans fondu.
    pub fondu: f64,
    /// Ramène tous les titres au même volume perçu.
    pub normaliser: bool,
}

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
    Regler(ReglagesSon),
    Arreter,
}

pub struct Lecteur {
    envoi: Sender<Commande>,
    etat: Arc<Mutex<Etat>>,
}

impl Lecteur {
    pub fn demarrer(app: AppHandle, cache: PathBuf) -> Self {
        let (envoi, reception) = mpsc::channel();
        let etat = Arc::new(Mutex::new(Etat::default()));
        let etat_thread = etat.clone();
        std::thread::Builder::new()
            .name("sillon-audio".into())
            .spawn(move || boucle(app, reception, etat_thread, cache))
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

    pub fn regler(&self, reglages: ReglagesSon) {
        self.envoyer(Commande::Regler(reglages));
    }

    pub fn arreter(&self) {
        self.envoyer(Commande::Arreter);
    }
}

fn ouvrir_sortie() -> Result<MixerDeviceSink, String> {
    let mut flux = DeviceSinkBuilder::from_default_device()
        .and_then(|b| b.open_sink_or_fallback())
        .map_err(|e| format!("aucune sortie audio disponible : {e}"))?;
    flux.log_on_drop(false);
    Ok(flux)
}

/// Variation progressive du volume entre 0 et 1.
#[derive(Clone, Copy)]
struct Fondu {
    debut: Instant,
    duree: f64,
}

impl Fondu {
    fn new(duree: f64) -> Self {
        Fondu {
            debut: Instant::now(),
            duree,
        }
    }

    fn avancement(&self) -> f32 {
        if self.duree <= 0.0 {
            return 1.0;
        }
        (self.debut.elapsed().as_secs_f64() / self.duree).min(1.0) as f32
    }
}

/// À puissance constante : la somme des deux titres garde le même volume.
fn montee(avancement: f32) -> f32 {
    (avancement * std::f32::consts::FRAC_PI_2).sin()
}

fn descente(avancement: f32) -> f32 {
    (avancement * std::f32::consts::FRAC_PI_2).cos()
}

/// Piste chargée dans le moteur.
struct Voix {
    player: Player,
    chemin: PathBuf,
    duree: f64,
    /// Gain de normalisation propre au titre.
    gain: f32,
    tampon: TamponPartage,
    /// Fondu d'entrée, ou de sortie une fois la piste remplacée.
    fondu: Option<Fondu>,
    /// Vrai si la fin a été annoncée en avance à l'interface.
    fin_annoncee: bool,
}

impl Voix {
    fn regler_volume(&self, volume: f32, enveloppe: f32) {
        self.player
            .set_volume(courbe_volume(volume) * self.gain * enveloppe);
    }

    /// Enveloppe du fondu d'entrée, oublié une fois terminé.
    fn entree(&mut self) -> f32 {
        let Some(f) = self.fondu else { return 1.0 };
        let avancement = f.avancement();
        if avancement >= 1.0 {
            self.fondu = None;
        }
        montee(avancement)
    }
}

/// Le fondu n'a pas de sens sur un titre à peine plus long que lui.
fn debut_du_fondu(duree: f64, fondu: f64) -> Option<f64> {
    (fondu > 0.0 && duree > fondu * 3.0).then_some(duree - fondu)
}

/// Calcule (une seule fois par fichier) le gain de normalisation d'un titre.
#[derive(Default)]
struct Gains(HashMap<PathBuf, f32>);

impl Gains {
    fn pour(&mut self, chemin: &PathBuf, duree: f64, cache: &Path) -> f32 {
        if let Some(g) = self.0.get(chemin) {
            return *g;
        }
        let gain = volume::depuis_etiquettes(chemin).unwrap_or_else(|| {
            ouvrir_source(chemin, cache).map_or(1.0, |source| volume::mesurer(source, duree))
        });
        self.0.insert(chemin.clone(), gain);
        gain
    }
}

/// L'oreille perçoit le volume de façon logarithmique : une courbe
/// quadratique rend le curseur plus naturel.
fn courbe_volume(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v
}

/// Décode directement les fichiers audio, avec repli sur ffmpeg. Les vidéos
/// passent toujours par ffmpeg : face à un MP4 contenant de l'image, le
/// décodeur choisit la mauvaise piste et ne produit aucun son.
fn ouvrir_source(chemin: &PathBuf, cache: &Path) -> Result<Decoder<BufReader<File>>, String> {
    if !scanner::est_video(chemin) {
        if let Ok(source) = decoder(chemin) {
            return Ok(source);
        }
    }
    decoder(&ffmpeg::extraire_son(chemin, cache)?)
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

fn boucle(app: AppHandle, reception: Receiver<Commande>, etat: Arc<Mutex<Etat>>, cache: PathBuf) {
    // La sortie doit rester vivante tant que les voix jouent.
    let mut sortie: Option<MixerDeviceSink> = None;
    let mut volume = 1.0f32;
    let mut reglages = ReglagesSon::default();
    let egaliseur = Arc::new(egaliseur::Reglages::default());
    let mut gains = Gains::default();
    // Piste en cours, tant qu'elle n'a pas atteint sa fin.
    let mut voix: Option<Voix> = None;
    // Piste précédente, pendant un fondu enchaîné.
    let mut sortante: Option<Voix> = None;
    let mut dernier_spectre = Instant::now();
    let mut images = 0u32;

    let publier = |etat: &Arc<Mutex<Etat>>, maj: &dyn Fn(&mut Etat)| {
        let copie = {
            let mut e = etat.lock().unwrap_or_else(|e| e.into_inner());
            maj(&mut e);
            e.clone()
        };
        let _ = app.emit("lecteur:etat", copie);
    };

    loop {
        let joue = voix.as_ref().is_some_and(|v| !v.player.is_paused());
        let en_fondu = sortante.is_some() || voix.as_ref().is_some_and(|v| v.fondu.is_some());
        let attente = match (joue, en_fondu) {
            (true, true) => INTERVALLE_FONDU,
            (true, false) => INTERVALLE,
            (false, true) => INTERVALLE_FONDU,
            (false, false) => INTERVALLE_REPOS,
        };
        let commande = match reception.recv_timeout(attente) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => break,
        };

        match commande {
            Some(Commande::Charger {
                id,
                chemin,
                duree,
                position,
                demarrer,
            }) => {
                if sortie.is_none() {
                    match ouvrir_sortie() {
                        Ok(s) => sortie = Some(s),
                        Err(e) => {
                            let _ = app.emit("lecteur:erreur", e);
                            continue;
                        }
                    }
                }
                let flux = sortie.as_ref().expect("sortie ouverte juste au-dessus");
                match ouvrir_source(&chemin, &cache) {
                    Ok(source) => {
                        let gain = if reglages.normaliser {
                            gains.pour(&chemin, duree, &cache)
                        } else {
                            1.0
                        };
                        // L'ancienne piste s'efface, ou s'arrête net sans fondu.
                        let mut entree = None;
                        sortante = voix
                            .take()
                            .filter(|v| demarrer && reglages.fondu > 0.0 && !v.player.is_paused());
                        if let Some(v) = &mut sortante {
                            let automatique = v.fin_annoncee;
                            let duree = if automatique {
                                let reste = v.duree - v.player.get_pos().as_secs_f64();
                                reste.clamp(FONDU_MANUEL, reglages.fondu)
                            } else {
                                FONDU_MANUEL
                            };
                            v.fondu = Some(Fondu::new(duree));
                            entree = automatique.then(|| Fondu::new(duree));
                        }

                        let tampon = TamponPartage::default();
                        let player = Player::connect_new(flux.mixer());
                        player.pause();
                        let mut nouvelle = Voix {
                            player,
                            chemin,
                            duree,
                            gain,
                            tampon: tampon.clone(),
                            fondu: entree,
                            fin_annoncee: false,
                        };
                        let enveloppe = nouvelle.entree();
                        nouvelle.regler_volume(volume, enveloppe);
                        let source = Egaliseur::new(source, egaliseur.clone());
                        nouvelle.player.append(Sonde::new(source, tampon));
                        if position > 0.0 {
                            let _ = nouvelle.player.try_seek(Duration::from_secs_f64(position));
                        }
                        if demarrer {
                            nouvelle.player.play();
                        }
                        voix = Some(nouvelle);
                        publier(&etat, &|e| {
                            e.piste_id = Some(id);
                            e.duree = duree;
                            e.position = position;
                            e.en_lecture = demarrer;
                        });
                    }
                    Err(e) => {
                        voix = None;
                        sortante = None;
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
                sortante = None;
                if let Some(v) = &voix {
                    v.player.pause();
                }
                publier(&etat, &|e| e.en_lecture = false);
            }
            Some(Commande::Reprendre) => {
                if let Some(v) = &voix {
                    v.player.play();
                    publier(&etat, &|e| e.en_lecture = true);
                }
            }
            Some(Commande::Chercher(secondes)) => {
                if let Some(v) = &mut voix {
                    let cible = secondes.max(0.0);
                    if v.player.try_seek(Duration::from_secs_f64(cible)).is_ok() {
                        publier(&etat, &|e| e.position = cible);
                    }
                }
            }
            Some(Commande::Volume(v)) => volume = v,
            Some(Commande::Regler(nouveaux)) => {
                egaliseur.definir(nouveaux.egaliseur);
                if let Some(v) = voix
                    .as_mut()
                    .filter(|_| nouveaux.normaliser != reglages.normaliser)
                {
                    v.gain = if nouveaux.normaliser {
                        gains.pour(&v.chemin, v.duree, &cache)
                    } else {
                        1.0
                    };
                }
                reglages = nouveaux;
            }
            Some(Commande::Arreter) => {
                voix = None;
                sortante = None;
                publier(&etat, &|e| *e = Etat::default());
            }
            None => {}
        }

        // Volume et fondus.
        if let Some(v) = &sortante {
            let avancement = v.fondu.map_or(1.0, |f| f.avancement());
            if avancement >= 1.0 || v.player.empty() {
                sortante = None;
            } else {
                v.regler_volume(volume, descente(avancement));
            }
        }
        if let Some(v) = &mut voix {
            let enveloppe = v.entree();
            v.regler_volume(volume, enveloppe);
        }

        // Progression et détection de fin de piste.
        let Some(v) = &mut voix else { continue };
        let id = etat.lock().ok().and_then(|e| e.piste_id);
        if v.player.empty() {
            let deja_annoncee = v.fin_annoncee;
            voix = None;
            publier(&etat, &|e| {
                e.en_lecture = false;
                e.position = e.duree;
            });
            if let (Some(id), false) = (id, deja_annoncee) {
                let _ = app.emit("lecteur:fin", id);
            }
        } else if !v.player.is_paused() && dernier_spectre.elapsed() >= INTERVALLE {
            dernier_spectre = Instant::now();
            if let Some(niveaux) = spectre::niveaux(&v.tampon) {
                let _ = app.emit("lecteur:spectre", niveaux);
            }
            let position = v.player.get_pos().as_secs_f64();
            match debut_du_fondu(v.duree, reglages.fondu) {
                Some(debut) if position >= debut => {
                    if let (Some(id), false) = (id, v.fin_annoncee) {
                        v.fin_annoncee = true;
                        let _ = app.emit("lecteur:fin", id);
                    }
                }
                // Retour en arrière après l'annonce : elle sera refaite.
                _ => v.fin_annoncee = false,
            }
            images += 1;
            if images >= IMAGES_PAR_ETAT {
                images = 0;
                publier(&etat, &|e| e.position = position);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{courbe_volume, debut_du_fondu, descente, montee, ouvrir_source};

    /// Test manuel : `SILLON_DOSSIER=… cargo test -- --ignored decode_un_dossier`.
    #[test]
    #[ignore]
    fn decode_un_dossier() {
        use rodio::Source;
        let dossier = std::env::var("SILLON_DOSSIER").unwrap();
        let cache = std::path::Path::new(&dossier).with_extension("audio");
        for entree in std::fs::read_dir(&dossier).unwrap() {
            let chemin = entree.unwrap().path();
            match ouvrir_source(&chemin, &cache) {
                Ok(s) => {
                    let (f, c) = (s.sample_rate().get(), s.channels().get());
                    let n = s.count();
                    println!(
                        "{} : {:.1} s",
                        chemin.display(),
                        n as f64 / f64::from(f) / f64::from(c)
                    );
                }
                Err(e) => println!("{} : {e}", chemin.display()),
            }
        }
    }

    #[test]
    fn courbe_de_volume_bornee() {
        assert_eq!(courbe_volume(-1.0), 0.0);
        assert_eq!(courbe_volume(2.0), 1.0);
        assert!((courbe_volume(0.5) - 0.25).abs() < f32::EPSILON);
    }

    #[test]
    fn fondu_a_puissance_constante() {
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            assert!((montee(t).powi(2) + descente(t).powi(2) - 1.0).abs() < 1e-5);
        }
        assert_eq!(debut_du_fondu(200.0, 6.0), Some(194.0));
        assert_eq!(debut_du_fondu(200.0, 0.0), None);
        assert_eq!(debut_du_fondu(10.0, 6.0), None);
    }
}
