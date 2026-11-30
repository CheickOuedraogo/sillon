//! Appels à ffmpeg et ffprobe, utilisés s'ils sont installés : lecture du son
//! des vidéos et des formats que le moteur ne sait pas décoder (Opus…), et
//! extraction d'une image servant de jaquette.

use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

/// Nombre de pistes converties conservées en cache.
const CACHE_MAX: usize = 20;

fn commande(programme: &str) -> Command {
    let mut c = Command::new(programme);
    c.stdin(Stdio::null()).stderr(Stdio::null());
    // Sous Windows, évite qu'une console clignote à chaque appel.
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

pub fn disponible() -> bool {
    ["ffmpeg", "ffprobe"].iter().all(|p| {
        commande(p)
            .arg("-version")
            .stdout(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    })
}

/// Argument d'entrée limité aux fichiers locaux : un fichier piégé (liste de
/// lecture déguisée) ne doit pas pouvoir déclencher d'accès réseau.
fn entree(c: &mut Command, chemin: &Path) {
    let mut source = std::ffi::OsString::from("file:");
    source.push(chemin);
    c.args(["-protocol_whitelist", "file,pipe", "-i"])
        .arg(source);
}

#[derive(Deserialize, Default)]
struct Sonde {
    #[serde(default)]
    streams: Vec<Flux>,
    #[serde(default)]
    format: Format,
}

#[derive(Deserialize)]
struct Flux {
    codec_type: Option<String>,
    #[serde(default)]
    disposition: HashMap<String, u8>,
    #[serde(default)]
    tags: HashMap<String, String>,
}

#[derive(Deserialize, Default)]
struct Format {
    duration: Option<String>,
    #[serde(default)]
    tags: HashMap<String, String>,
}

#[derive(Debug, Default)]
pub struct Infos {
    pub duree: f64,
    pub a_du_son: bool,
    /// Rang (parmi les flux vidéo) d'une jaquette jointe au fichier.
    pub jaquette_jointe: Option<usize>,
    /// Métadonnées, clés en minuscules.
    pub etiquettes: HashMap<String, String>,
}

fn interpreter(json: &[u8]) -> Option<Infos> {
    let sonde: Sonde = serde_json::from_slice(json).ok()?;
    let mut infos = Infos {
        duree: sonde
            .format
            .duration
            .and_then(|d| d.parse().ok())
            .unwrap_or(0.0),
        ..Infos::default()
    };
    let mut rang_video = 0;
    for flux in &sonde.streams {
        match flux.codec_type.as_deref() {
            Some("audio") => infos.a_du_son = true,
            Some("video") => {
                if flux.disposition.get("attached_pic") == Some(&1) {
                    infos.jaquette_jointe.get_or_insert(rang_video);
                }
                rang_video += 1;
            }
            _ => {}
        }
    }
    // Les tags du conteneur priment sur ceux des flux.
    let tags_flux = sonde.streams.into_iter().flat_map(|f| f.tags);
    for (cle, valeur) in tags_flux.chain(sonde.format.tags) {
        let valeur = valeur.trim();
        if !valeur.is_empty() {
            infos.etiquettes.insert(cle.to_lowercase(), valeur.into());
        }
    }
    Some(infos)
}

pub fn analyser(chemin: &Path) -> Option<Infos> {
    let mut c = commande("ffprobe");
    c.args(["-v", "quiet", "-print_format", "json"])
        .args(["-show_format", "-show_streams"]);
    entree(&mut c, chemin);
    let sortie = c.output().ok()?;
    sortie.status.success().then_some(())?;
    interpreter(&sortie.stdout)
}

/// Image JPEG tirée du fichier : la jaquette jointe, sinon une image
/// représentative prise vers 10 % de la vidéo.
pub fn image(chemin: &Path, infos: &Infos) -> Option<Vec<u8>> {
    let capturer = |instant: Option<f64>, flux: usize, choisir: bool| {
        let mut c = commande("ffmpeg");
        c.args(["-v", "quiet"]);
        if let Some(t) = instant {
            c.args(["-ss", &format!("{t:.2}")]);
        }
        entree(&mut c, chemin);
        c.args(["-map", &format!("0:v:{flux}")]);
        if choisir {
            // `thumbnail` écarte les images noires ou de transition.
            c.args(["-vf", "scale=640:-2,thumbnail=12"]);
        }
        c.args(["-frames:v", "1", "-f", "image2pipe", "-c:v", "mjpeg", "-"]);
        let sortie = c.output().ok()?;
        (sortie.status.success() && !sortie.stdout.is_empty()).then_some(sortie.stdout)
    };
    match infos.jaquette_jointe {
        Some(rang) => capturer(None, rang, false),
        None => capturer(Some(infos.duree * 0.1), 0, true).or_else(|| capturer(None, 0, false)),
    }
}

fn purger(dossier: &Path) {
    let Ok(entrees) = std::fs::read_dir(dossier) else {
        return;
    };
    let mut fichiers: Vec<(SystemTime, PathBuf)> = entrees
        .filter_map(|e| e.ok())
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    fichiers.sort_by_key(|f| std::cmp::Reverse(f.0));
    for (_, ancien) in fichiers.into_iter().skip(CACHE_MAX - 1) {
        let _ = std::fs::remove_file(ancien);
    }
}

/// Extrait la piste audio en FLAC dans le cache (réutilisé tant que le fichier
/// d'origine n'a pas changé).
pub fn extraire_son(chemin: &Path, cache: &Path) -> Result<PathBuf, String> {
    let modifie = std::fs::metadata(chemin)
        .and_then(|m| m.modified())
        .map_err(|e| format!("fichier introuvable : {e}"))?;
    let cle = format!("{}\u{0}{modifie:?}", chemin.display());
    let destination = cache.join(format!(
        "{}.flac",
        sha1_smol::Sha1::from(cle.as_bytes()).digest()
    ));
    if destination.exists() {
        return Ok(destination);
    }
    std::fs::create_dir_all(cache).map_err(|e| e.to_string())?;
    purger(cache);

    let partiel = destination.with_extension("partiel");
    let mut c = commande("ffmpeg");
    c.args(["-v", "quiet", "-y"]);
    entree(&mut c, chemin);
    c.args(["-map", "0:a:0", "-vn", "-c:a", "flac", "-f", "flac"])
        .arg(&partiel);
    let reussi = c
        .status()
        .map_err(|_| "ffmpeg est nécessaire pour lire ce fichier".to_string())?
        .success();
    if !reussi {
        let _ = std::fs::remove_file(&partiel);
        return Err("ffmpeg n'a pas pu extraire le son".into());
    }
    std::fs::rename(&partiel, &destination).map_err(|e| e.to_string())?;
    Ok(destination)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interprete_la_sortie_de_ffprobe() {
        let infos = interpreter(
            br#"{"streams":[
                {"codec_type":"video","disposition":{"attached_pic":0}},
                {"codec_type":"audio","tags":{"title":"Flux","ARTIST":"Quelqu'un"}},
                {"codec_type":"video","disposition":{"attached_pic":1}}],
              "format":{"duration":"12.5","tags":{"TITLE":"Conteneur"}}}"#,
        )
        .unwrap();
        assert_eq!(infos.duree, 12.5);
        assert!(infos.a_du_son);
        assert_eq!(infos.jaquette_jointe, Some(1));
        assert_eq!(infos.etiquettes["title"], "Conteneur");
        assert_eq!(infos.etiquettes["artist"], "Quelqu'un");
    }
}
