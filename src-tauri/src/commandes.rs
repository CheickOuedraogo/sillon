//! Commandes exposées à l'interface via `invoke`.

use crate::db::{Base, Piste, Playlist};
use crate::erreur::{Erreur, Resultat};
use crate::lecteur::{Etat, Lecteur};
use crate::paroles::{self, Candidat, Paroles};
use crate::{ffmpeg, media, scanner};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

pub struct Application {
    pub base: Arc<Base>,
    pub lecteur: Lecteur,
    pub dossier_pochettes: PathBuf,
    pub scan_en_cours: Arc<AtomicBool>,
}

// ---- Bibliothèque ------------------------------------------------------------

#[tauri::command]
pub fn lister_pistes(app: State<Application>) -> Resultat<Vec<Piste>> {
    app.base.pistes()
}

#[tauri::command]
pub fn lister_dossiers(app: State<Application>) -> Resultat<Vec<String>> {
    app.base.dossiers()
}

#[tauri::command]
pub fn ajouter_dossier(app: State<Application>, chemin: String) -> Resultat<()> {
    let nouveau = Path::new(&chemin);
    if !nouveau.is_dir() {
        return Err("ce dossier n'existe pas".into());
    }
    for existant in app.base.dossiers()? {
        let existant = Path::new(&existant);
        if nouveau.starts_with(existant) {
            return Err(format!("déjà inclus dans {}", existant.display()).into());
        }
        if existant.starts_with(nouveau) {
            return Err(format!(
                "contient le dossier déjà ajouté {} : retire-le d'abord",
                existant.display()
            )
            .into());
        }
    }
    app.base.ajouter_dossier(&chemin)
}

#[tauri::command]
pub fn retirer_dossier(app: State<Application>, chemin: String) -> Resultat<()> {
    app.base.retirer_dossier(&chemin)
}

/// Lance un scan en arrière-plan. La progression arrive via
/// `bibliotheque:progression`, le bilan via `bibliotheque:terminee`.
#[tauri::command]
pub fn scanner_bibliotheque(handle: AppHandle, app: State<Application>) -> Resultat<bool> {
    if app.scan_en_cours.swap(true, Ordering::SeqCst) {
        return Ok(false);
    }
    let base = app.base.clone();
    let pochettes = app.dossier_pochettes.clone();
    let drapeau = app.scan_en_cours.clone();
    std::thread::spawn(move || {
        let resultat = scanner::scanner(&base, &pochettes, |p| {
            let _ = handle.emit("bibliotheque:progression", p);
        });
        drapeau.store(false, Ordering::SeqCst);
        match resultat {
            Ok(bilan) => {
                let _ = handle.emit("bibliotheque:terminee", bilan);
            }
            Err(e) => {
                let _ = handle.emit("bibliotheque:erreur", e.to_string());
            }
        }
    });
    Ok(true)
}

#[tauri::command]
pub fn basculer_favori(app: State<Application>, id: i64) -> Resultat<bool> {
    app.base.basculer_favori(id)
}

#[tauri::command]
pub fn noter(app: State<Application>, ids: Vec<i64>, note: i64) -> Resultat<()> {
    app.base.noter(&ids, note)
}

// ---- Playlists ---------------------------------------------------------------

#[tauri::command]
pub fn lister_playlists(app: State<Application>) -> Resultat<Vec<Playlist>> {
    app.base.playlists()
}

fn nom_valide(nom: &str) -> Resultat<&str> {
    let nom = nom.trim();
    if nom.is_empty() {
        Err("le nom ne peut pas être vide".into())
    } else {
        Ok(nom)
    }
}

#[tauri::command]
pub fn creer_playlist(app: State<Application>, nom: String) -> Resultat<Playlist> {
    app.base.creer_playlist(nom_valide(&nom)?)
}

#[tauri::command]
pub fn renommer_playlist(app: State<Application>, id: i64, nom: String) -> Resultat<()> {
    app.base.renommer_playlist(id, nom_valide(&nom)?)
}

#[tauri::command]
pub fn supprimer_playlist(app: State<Application>, id: i64) -> Resultat<()> {
    app.base.supprimer_playlist(id)
}

#[tauri::command]
pub fn definir_pistes_playlist(app: State<Application>, id: i64, pistes: Vec<i64>) -> Resultat<()> {
    app.base.definir_pistes_playlist(id, &pistes)
}

// ---- Lecture -----------------------------------------------------------------

#[tauri::command]
pub fn lire(
    handle: AppHandle,
    app: State<Application>,
    id: i64,
    position: Option<f64>,
    demarrer: Option<bool>,
) -> Resultat<()> {
    let piste = app
        .base
        .piste(id)?
        .ok_or_else(|| Erreur("piste introuvable".into()))?;
    let demarrer = demarrer.unwrap_or(true);
    let position = position.unwrap_or(0.0);
    app.lecteur.charger(
        piste.id,
        PathBuf::from(&piste.chemin),
        piste.duree,
        position,
        demarrer,
    );
    if demarrer {
        app.base.compter_lecture(id)?;
    }
    media::metadonnees(&handle, &piste);
    media::etat(&handle, Some(demarrer), position);
    Ok(())
}

#[tauri::command]
pub fn pause(handle: AppHandle, app: State<Application>) {
    app.lecteur.pause();
    media::etat(&handle, Some(false), app.lecteur.etat().position);
}

#[tauri::command]
pub fn reprendre(handle: AppHandle, app: State<Application>) {
    app.lecteur.reprendre();
    media::etat(&handle, Some(true), app.lecteur.etat().position);
}

#[tauri::command]
pub fn chercher(handle: AppHandle, app: State<Application>, secondes: f64) {
    app.lecteur.chercher(secondes);
    let etat = app.lecteur.etat();
    media::etat(&handle, Some(etat.en_lecture), secondes);
}

#[tauri::command]
pub fn regler_volume(app: State<Application>, volume: f32) {
    app.lecteur.volume(volume);
}

#[tauri::command]
pub fn arreter(handle: AppHandle, app: State<Application>) {
    app.lecteur.arreter();
    media::etat(&handle, None, 0.0);
}

#[tauri::command(async)]
pub fn ffmpeg_disponible() -> bool {
    ffmpeg::disponible()
}

#[tauri::command]
pub fn etat_lecteur(app: State<Application>) -> Etat {
    app.lecteur.etat()
}

// ---- Paroles -----------------------------------------------------------------

fn piste(app: &Application, id: i64) -> Resultat<Piste> {
    app.base
        .piste(id)?
        .ok_or_else(|| Erreur("piste introuvable".into()))
}

/// Paroles enregistrées dans Sillon, sinon fichier `.lrc` ou métadonnées.
fn paroles_de(app: &Application, id: i64) -> Resultat<Option<Paroles>> {
    if let Some(p) = app.base.paroles(id)? {
        return Ok(Some(p));
    }
    Ok(paroles::lire_fichier(Path::new(&piste(app, id)?.chemin)))
}

/// Contenu à écrire sur disque, décalage compris.
fn contenu_a_ecrire(app: &Application, id: i64) -> Resultat<String> {
    let p = paroles_de(app, id)?.ok_or_else(|| Erreur("aucune parole à écrire".into()))?;
    match (p.synchronisees, p.texte) {
        (Some(lrc), _) => Ok(paroles::decaler(&lrc, p.decalage)),
        (None, Some(texte)) => Ok(texte),
        _ => Err("aucune parole à écrire".into()),
    }
}

#[tauri::command(async)]
pub fn paroles_locales(app: State<Application>, id: i64) -> Resultat<Option<Paroles>> {
    paroles_de(&app, id)
}

/// Interroge les services en ligne : uniquement à la demande de l'utilisateur.
#[tauri::command(async)]
pub fn chercher_paroles(
    app: State<Application>,
    id: i64,
    titre: String,
    artiste: String,
) -> Resultat<Vec<Candidat>> {
    paroles::rechercher(&piste(&app, id)?, &titre, &artiste)
}

#[tauri::command]
pub fn enregistrer_paroles(
    app: State<Application>,
    id: i64,
    synchronisees: Option<String>,
    texte: Option<String>,
    source: Option<String>,
) -> Resultat<()> {
    app.base.enregistrer_paroles(
        id,
        synchronisees.as_deref(),
        texte.as_deref(),
        source.as_deref(),
        0.0,
    )
}

#[tauri::command]
pub fn supprimer_paroles(app: State<Application>, id: i64) -> Resultat<()> {
    app.base.supprimer_paroles(id)
}

#[tauri::command(async)]
pub fn decaler_paroles(app: State<Application>, id: i64, decalage: f64) -> Resultat<()> {
    let p = paroles_de(&app, id)?.ok_or_else(|| Erreur("aucune parole".into()))?;
    app.base.enregistrer_paroles(
        id,
        p.synchronisees.as_deref(),
        p.texte.as_deref(),
        p.source.as_deref(),
        decalage.clamp(-60.0, 60.0),
    )
}

#[tauri::command(async)]
pub fn exporter_paroles(app: State<Application>, id: i64, ecraser: bool) -> Resultat<String> {
    let contenu = contenu_a_ecrire(&app, id)?;
    let chemin = piste(&app, id)?.chemin;
    let destination = paroles::exporter_lrc(Path::new(&chemin), &contenu, ecraser)?;
    Ok(destination.to_string_lossy().into_owned())
}

/// Modifie le fichier audio : l'interface demande confirmation avant.
#[tauri::command(async)]
pub fn integrer_paroles(app: State<Application>, id: i64) -> Resultat<()> {
    let contenu = contenu_a_ecrire(&app, id)?;
    let chemin = piste(&app, id)?.chemin;
    if scanner::est_video(Path::new(&chemin)) {
        return Err("Sillon ne modifie pas les vidéos : utilise « Exporter .lrc »".into());
    }
    paroles::integrer(Path::new(&chemin), &contenu)
}
