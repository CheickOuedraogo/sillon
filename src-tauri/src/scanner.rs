//! Parcours des dossiers de musique et lecture des métadonnées.
//!
//! Le scan est incrémental : un fichier dont la date de modification n'a pas
//! changé depuis le dernier passage n'est pas relu.

use crate::db::{Base, NouvellePiste};
use crate::erreur::Resultat;
use image::GenericImageView;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::prelude::{Accessor, ItemKey};
use lofty::tag::Tag;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

pub const EXTENSIONS: &[&str] = &["mp3", "flac", "ogg", "oga", "m4a", "wav", "aif", "aiff"];

const NOMS_POCHETTE: &[&str] = &["cover", "folder", "front", "album", "pochette"];
const TAILLE_POCHETTE: u32 = 600;
const TAILLE_LOT: usize = 200;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progression {
    pub traites: usize,
    pub total: usize,
    pub termine: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bilan {
    pub ajoutees: usize,
    pub mises_a_jour: usize,
    pub supprimees: usize,
    pub erreurs: usize,
}

pub fn est_audio(chemin: &Path) -> bool {
    chemin
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn date_modification(chemin: &Path) -> i64 {
    std::fs::metadata(chemin)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Scanne tous les dossiers enregistrés et synchronise la base.
pub fn scanner(
    base: &Base,
    dossier_pochettes: &Path,
    mut progression: impl FnMut(Progression),
) -> Resultat<Bilan> {
    std::fs::create_dir_all(dossier_pochettes)?;
    let mut bilan = Bilan::default();

    // 1. Inventaire des fichiers présents sur le disque.
    let mut a_traiter: Vec<(String, PathBuf)> = Vec::new();
    let mut connus: HashMap<String, HashMap<String, i64>> = HashMap::new();
    let mut presents: HashSet<String> = HashSet::new();

    for dossier in base.dossiers()? {
        let dates = base.dates_modification(&dossier)?;
        for entree in WalkDir::new(&dossier)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file() && est_audio(e.path()))
        {
            let chemin = entree.path().to_string_lossy().into_owned();
            presents.insert(chemin.clone());
            if dates.get(&chemin) != Some(&date_modification(entree.path())) {
                a_traiter.push((dossier.clone(), entree.into_path()));
            }
        }
        connus.insert(dossier, dates);
    }

    // 2. Suppression des pistes dont le fichier a disparu.
    let disparus: Vec<String> = connus
        .values()
        .flat_map(|d| d.keys())
        .filter(|c| !presents.contains(*c))
        .cloned()
        .collect();
    bilan.supprimees = disparus.len();
    base.supprimer_chemins(&disparus)?;

    // 3. Lecture des métadonnées des fichiers nouveaux ou modifiés.
    let total = a_traiter.len();
    let mut cache_pochettes: HashMap<PathBuf, Option<(String, String)>> = HashMap::new();
    let mut lot = Vec::with_capacity(TAILLE_LOT);

    for (i, (dossier, chemin)) in a_traiter.iter().enumerate() {
        let deja_connu = connus
            .get(dossier)
            .is_some_and(|d| d.contains_key(&*chemin.to_string_lossy()));
        match lire_piste(dossier, chemin, dossier_pochettes, &mut cache_pochettes) {
            Ok(p) => {
                if deja_connu {
                    bilan.mises_a_jour += 1;
                } else {
                    bilan.ajoutees += 1;
                }
                lot.push(p);
            }
            Err(e) => {
                bilan.erreurs += 1;
                eprintln!("[sillon] lecture impossible : {} ({e})", chemin.display());
            }
        }
        if lot.len() >= TAILLE_LOT {
            base.enregistrer_pistes(&lot)?;
            lot.clear();
        }
        if i % 25 == 0 {
            progression(Progression {
                traites: i,
                total,
                termine: false,
            });
        }
    }
    base.enregistrer_pistes(&lot)?;
    progression(Progression {
        traites: total,
        total,
        termine: true,
    });
    Ok(bilan)
}

fn nom_sans_extension(chemin: &Path) -> String {
    chemin
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn texte(tag: Option<&Tag>, f: impl Fn(&Tag) -> Option<String>) -> Option<String> {
    tag.and_then(f)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn lire_piste(
    dossier: &str,
    chemin: &Path,
    dossier_pochettes: &Path,
    cache: &mut HashMap<PathBuf, Option<(String, String)>>,
) -> Resultat<NouvellePiste> {
    let fichier = lofty::read_from_path(chemin)?;
    let tag = fichier.primary_tag().or_else(|| fichier.first_tag());
    let duree = fichier.properties().duration().as_secs_f64();

    let titre = texte(tag, |t| t.title().map(|s| s.into_owned()))
        .unwrap_or_else(|| nom_sans_extension(chemin));
    let artiste = texte(tag, |t| t.artist().map(|s| s.into_owned()))
        .unwrap_or_else(|| "Artiste inconnu".into());
    let album =
        texte(tag, |t| t.album().map(|s| s.into_owned())).unwrap_or_else(|| "Album inconnu".into());
    let artiste_album = texte(tag, |t| {
        t.get_string(ItemKey::AlbumArtist).map(String::from)
    })
    .unwrap_or_else(|| artiste.clone());
    let genre = texte(tag, |t| t.genre().map(|s| s.into_owned()));
    let annee = tag.and_then(|t| t.date()).map(|d| d.year as i64);
    let numero = tag.and_then(|t| t.track()).map(i64::from);
    let disque = tag.and_then(|t| t.disk()).map(i64::from);

    // Une seule pochette par album : la clé regroupe artiste + album.
    let cle = format!(
        "{}\u{0}{}",
        artiste_album.to_lowercase(),
        album.to_lowercase()
    );
    let fichier_pochette = dossier_pochettes.join(format!(
        "{}.jpg",
        sha1_smol::Sha1::from(cle.as_bytes()).digest()
    ));
    let repertoire = chemin.parent().unwrap_or(chemin).to_path_buf();

    let pochette = match cache.get(&fichier_pochette) {
        Some(p) => p.clone(),
        None => {
            let image = tag
                .and_then(|t| t.pictures().first())
                .map(|p| p.data().to_vec())
                .or_else(|| pochette_du_dossier(&repertoire));
            let resultat = image.and_then(|octets| {
                enregistrer_pochette(&octets, &fichier_pochette)
                    .map_err(|e| {
                        eprintln!("[sillon] pochette illisible : {} ({e})", chemin.display())
                    })
                    .ok()
            });
            cache.insert(fichier_pochette.clone(), resultat.clone());
            resultat
        }
    };

    Ok(NouvellePiste {
        chemin: chemin.to_string_lossy().into_owned(),
        dossier: dossier.to_string(),
        titre,
        artiste,
        album,
        artiste_album,
        annee,
        numero,
        disque,
        genre,
        duree,
        pochette: pochette.as_ref().map(|p| p.0.clone()),
        couleur: pochette.map(|p| p.1),
        modifie_le: date_modification(chemin),
    })
}

/// Cherche une image du type `cover.jpg` à côté des fichiers audio.
fn pochette_du_dossier(repertoire: &Path) -> Option<Vec<u8>> {
    let entrees = std::fs::read_dir(repertoire).ok()?;
    let mut images: Vec<PathBuf> = entrees
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .map(|e| {
                    matches!(
                        e.to_ascii_lowercase().as_str(),
                        "jpg" | "jpeg" | "png" | "webp"
                    )
                })
                .unwrap_or(false)
        })
        .collect();
    images.sort();
    let preferee = images
        .iter()
        .find(|p| {
            let nom = nom_sans_extension(p).to_lowercase();
            NOMS_POCHETTE.iter().any(|n| nom.contains(n))
        })
        .or(images.first())?;
    std::fs::read(preferee).ok()
}

/// Redimensionne la pochette, l'écrit en JPEG et renvoie (chemin, couleur dominante).
fn enregistrer_pochette(octets: &[u8], destination: &Path) -> Resultat<(String, String)> {
    let image = image::load_from_memory(octets)?;
    let miniature = if image.width() > TAILLE_POCHETTE || image.height() > TAILLE_POCHETTE {
        image.resize(
            TAILLE_POCHETTE,
            TAILLE_POCHETTE,
            image::imageops::FilterType::Triangle,
        )
    } else {
        image
    };
    miniature.to_rgb8().save(destination)?;
    let couleur = couleur_dominante(&miniature);
    Ok((destination.to_string_lossy().into_owned(), couleur))
}

/// Couleur moyenne des pixels assez saturés, pour teinter l'interface.
fn couleur_dominante(image: &image::DynamicImage) -> String {
    let petite = image.thumbnail(32, 32);
    let (mut r, mut v, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
    let (mut rt, mut vt, mut bt) = (0u64, 0u64, 0u64);
    for (_, _, px) in petite.pixels() {
        let [pr, pv, pb, _] = px.0;
        rt += pr as u64;
        vt += pv as u64;
        bt += pb as u64;
        let max = pr.max(pv).max(pb) as i32;
        let min = pr.min(pv).min(pb) as i32;
        // On ignore les pixels presque gris, trop sombres ou trop clairs.
        if max - min > 40 && max > 50 && min < 230 {
            r += pr as u64;
            v += pv as u64;
            b += pb as u64;
            n += 1;
        }
    }
    let total = (petite.width() * petite.height()).max(1) as u64;
    let (r, v, b) = if n > total / 20 {
        (r / n, v / n, b / n)
    } else {
        (rt / total, vt / total, bt / total)
    };
    format!("#{r:02x}{v:02x}{b:02x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconnait_les_extensions_audio() {
        assert!(est_audio(Path::new("/a/b.FLAC")));
        assert!(est_audio(Path::new("c.mp3")));
        assert!(!est_audio(Path::new("cover.jpg")));
        assert!(!est_audio(Path::new("sans_extension")));
    }

    #[test]
    fn couleur_dominante_d_une_image_unie() {
        let image = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            8,
            8,
            image::Rgb([200, 40, 40]),
        ));
        assert_eq!(couleur_dominante(&image), "#c82828");
    }
}
