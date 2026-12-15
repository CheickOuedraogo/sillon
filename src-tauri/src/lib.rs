//! Sillon — lecteur de musique local.

mod commandes;
mod db;
mod egaliseur;
mod erreur;
mod etiquettes;
mod ffmpeg;
mod lecteur;
mod m3u;
mod media;
mod paroles;
mod scanner;
mod spectre;
mod volume;

use commandes::Application;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let donnees = app.path().app_data_dir()?;
            let cache = app.path().app_cache_dir()?;
            std::fs::create_dir_all(&donnees)?;
            std::fs::create_dir_all(&cache)?;

            let base = db::Base::ouvrir(&donnees.join("bibliotheque.db"))?;
            app.manage(Application {
                base: Arc::new(base),
                lecteur: lecteur::Lecteur::demarrer(app.handle().clone(), cache.join("audio")),
                dossier_pochettes: cache.join("pochettes"),
                scan_en_cours: Arc::new(AtomicBool::new(false)),
            });

            media::initialiser(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commandes::lister_pistes,
            commandes::lister_dossiers,
            commandes::ajouter_dossier,
            commandes::retirer_dossier,
            commandes::scanner_bibliotheque,
            commandes::basculer_favori,
            commandes::noter,
            commandes::compter_lecture,
            commandes::lister_ecoutes,
            commandes::modifier_etiquettes,
            commandes::afficher_dans_dossier,
            commandes::lister_playlists,
            commandes::creer_playlist,
            commandes::renommer_playlist,
            commandes::supprimer_playlist,
            commandes::definir_pistes_playlist,
            commandes::exporter_playlist,
            commandes::importer_playlist,
            commandes::lire,
            commandes::pause,
            commandes::reprendre,
            commandes::chercher,
            commandes::regler_volume,
            commandes::regler_son,
            commandes::arreter,
            commandes::etat_lecteur,
            commandes::ffmpeg_disponible,
            commandes::paroles_locales,
            commandes::chercher_paroles,
            commandes::enregistrer_paroles,
            commandes::supprimer_paroles,
            commandes::decaler_paroles,
            commandes::exporter_paroles,
            commandes::integrer_paroles,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de Sillon");
}
