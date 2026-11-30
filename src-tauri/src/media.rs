//! Intégration avec les contrôles multimédia du système :
//! MPRIS sous Linux, System Media Transport Controls sous Windows.
//!
//! Les touches multimédia sont relayées à l'interface via l'évènement
//! `media:commande`, car c'est elle qui gère la file d'attente.
//!
//! `MediaControls` n'est pas `Send` sur toutes les plateformes : il est donc
//! conservé sur le thread principal et toujours manipulé depuis celui-ci.

use crate::db::Piste;
use souvlaki::{
    MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig,
};
use std::cell::RefCell;
use std::time::Duration;
#[cfg(target_os = "windows")]
use tauri::Manager;
use tauri::{AppHandle, Emitter};

thread_local! {
    static CONTROLES: RefCell<Option<MediaControls>> = const { RefCell::new(None) };
}

/// À appeler depuis le thread principal, une fois la fenêtre créée.
pub fn initialiser(app: &AppHandle) {
    #[cfg(not(target_os = "windows"))]
    let hwnd = None;
    #[cfg(target_os = "windows")]
    let hwnd = match app
        .get_webview_window("principale")
        .and_then(|f| f.hwnd().ok())
    {
        Some(h) => Some(h.0 as *mut std::ffi::c_void),
        None => return,
    };

    let config = PlatformConfig {
        dbus_name: "sillon",
        display_name: "Sillon",
        hwnd,
    };
    let mut controles = match MediaControls::new(config) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[sillon] contrôles multimédia indisponibles : {e:?}");
            return;
        }
    };

    let app_evt = app.clone();
    let attache = controles.attach(move |evt: MediaControlEvent| {
        let action = match evt {
            MediaControlEvent::Play => "lecture".to_string(),
            MediaControlEvent::Pause => "pause".to_string(),
            MediaControlEvent::Toggle => "basculer".to_string(),
            MediaControlEvent::Next => "suivant".to_string(),
            MediaControlEvent::Previous => "precedent".to_string(),
            MediaControlEvent::Stop => "arret".to_string(),
            MediaControlEvent::SetPosition(MediaPosition(p)) => {
                format!("position:{}", p.as_secs_f64())
            }
            _ => return,
        };
        let _ = app_evt.emit("media:commande", action);
    });
    if let Err(e) = attache {
        eprintln!("[sillon] contrôles multimédia indisponibles : {e:?}");
        return;
    }
    CONTROLES.with(|c| *c.borrow_mut() = Some(controles));
}

fn sur_thread_principal(app: &AppHandle, f: impl FnOnce(&mut MediaControls) + Send + 'static) {
    let _ = app.run_on_main_thread(move || {
        CONTROLES.with(|c| {
            if let Some(controles) = c.borrow_mut().as_mut() {
                f(controles);
            }
        });
    });
}

pub fn metadonnees(app: &AppHandle, piste: &Piste) {
    let titre = piste.titre.clone();
    let artiste = piste.artiste.clone();
    let album = piste.album.clone();
    let pochette = piste.pochette.as_ref().map(|p| {
        let p = p.replace('\\', "/");
        if p.starts_with('/') {
            format!("file://{p}")
        } else {
            format!("file:///{p}")
        }
    });
    let duree = Duration::from_secs_f64(piste.duree.max(0.0));
    sur_thread_principal(app, move |c| {
        let _ = c.set_metadata(MediaMetadata {
            title: Some(&titre),
            artist: Some(&artiste),
            album: Some(&album),
            cover_url: pochette.as_deref(),
            duration: Some(duree),
        });
    });
}

pub fn etat(app: &AppHandle, en_lecture: Option<bool>, position: f64) {
    let progress = Some(MediaPosition(Duration::from_secs_f64(position.max(0.0))));
    let lecture = match en_lecture {
        None => MediaPlayback::Stopped,
        Some(true) => MediaPlayback::Playing { progress },
        Some(false) => MediaPlayback::Paused { progress },
    };
    sur_thread_principal(app, move |c| {
        let _ = c.set_playback(lecture);
    });
}
