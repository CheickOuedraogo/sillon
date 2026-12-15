//! Parcours des dossiers de musique et lecture des métadonnées.
//!
//! Le scan est incrémental : un fichier dont la date de modification n'a pas
//! changé depuis le dernier passage n'est pas relu.

use crate::db::{Base, NouvellePiste};
use crate::erreur::Resultat;
use crate::ffmpeg;
use image::GenericImageView;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::prelude::{Accessor, ItemKey};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, UNIX_EPOCH};
use walkdir::WalkDir;

const EXTENSIONS_AUDIO: &[&str] = &[
    "mp3", "flac", "ogg", "oga", "opus", "m4a", "wav", "aif", "aiff",
];
/// Vidéos : seul le son est joué, une image sert de jaquette.
const EXTENSIONS_VIDEO: &[&str] = &["mp4", "m4v", "mkv", "webm", "mov", "avi"];

const NOMS_POCHETTE: &[&str] = &["cover", "folder", "front", "album", "pochette"];
const TAILLE_POCHETTE: u32 = 600;
/// Les pistes sont enregistrées au fil de l'eau pour apparaître sans attendre.
const TAILLE_LOT: usize = 25;
const DELAI_LOT: Duration = Duration::from_secs(1);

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
    /// Dossiers inaccessibles (disque débranché…), laissés tels quels.
    pub indisponibles: usize,
}

fn extension_parmi(chemin: &Path, liste: &[&str]) -> bool {
    chemin
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| liste.contains(&e.to_ascii_lowercase().as_str()))
}

pub fn est_video(chemin: &Path) -> bool {
    extension_parmi(chemin, EXTENSIONS_VIDEO)
}

pub fn est_media(chemin: &Path) -> bool {
    est_video(chemin) || extension_parmi(chemin, EXTENSIONS_AUDIO)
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
        let avant = presents.len();
        for entree in WalkDir::new(&dossier)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file() && est_media(e.path()))
        {
            let chemin = entree.path().to_string_lossy().into_owned();
            presents.insert(chemin.clone());
            if dates.get(&chemin) != Some(&date_modification(entree.path())) {
                a_traiter.push((dossier.clone(), entree.into_path()));
            }
        }
        // Plus aucun fichier : disque débranché ou partage réseau absent. Supprimer
        // les pistes ferait perdre notes, likes et playlists.
        if presents.len() == avant && !dates.is_empty() {
            bilan.indisponibles += 1;
            continue;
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
    let pochettes = Pochettes::new(dossier_pochettes);
    let avec_ffmpeg = ffmpeg::disponible();
    let suivant = AtomicUsize::new(0);
    let fils = std::thread::available_parallelism()
        .map_or(2, |n| n.get())
        .min(8);

    // Les fichiers sont lus en parallèle ; seul ce fil écrit dans la base.
    std::thread::scope(|portee| -> Resultat<()> {
        let (envoi, reception) = mpsc::channel();
        for _ in 0..fils.min(total) {
            let envoi = envoi.clone();
            let (a_traiter, pochettes, suivant) = (&a_traiter, &pochettes, &suivant);
            portee.spawn(move || {
                while let Some((dossier, chemin)) =
                    a_traiter.get(suivant.fetch_add(1, Ordering::Relaxed))
                {
                    let resultat = lire_piste(dossier, chemin, pochettes, avec_ffmpeg);
                    if envoi.send((dossier, chemin, resultat)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(envoi);

        let mut lot = Vec::with_capacity(TAILLE_LOT);
        let mut dernier = Instant::now();
        for (traites, (dossier, chemin, resultat)) in reception.into_iter().enumerate() {
            match resultat {
                // Vidéo muette, ou illisible sans ffmpeg : rien à ajouter.
                Ok(None) => {}
                Ok(Some(p)) => {
                    if connus
                        .get(dossier)
                        .is_some_and(|d| d.contains_key(&p.chemin))
                    {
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
            if lot.len() >= TAILLE_LOT || dernier.elapsed() >= DELAI_LOT {
                base.enregistrer_pistes(&lot)?;
                lot.clear();
                dernier = Instant::now();
                progression(Progression {
                    traites: traites + 1,
                    total,
                    termine: false,
                });
            }
        }
        base.enregistrer_pistes(&lot)
    })?;

    progression(Progression {
        traites: total,
        total,
        termine: true,
    });
    Ok(bilan)
}

/// Relit un seul fichier, après modification de ses métadonnées.
pub fn relire(base: &Base, dossier_pochettes: &Path, dossier: &str, chemin: &Path) -> Resultat<()> {
    let pochettes = Pochettes::new(dossier_pochettes);
    match lire_piste(dossier, chemin, &pochettes, ffmpeg::disponible())? {
        Some(p) => base.enregistrer_pistes(&[p]),
        None => Ok(()),
    }
}

fn nom_sans_extension(chemin: &Path) -> String {
    chemin
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Métadonnées communes, quelle que soit la bibliothèque qui les a lues.
#[derive(Default)]
struct Metadonnees {
    titre: Option<String>,
    artiste: Option<String>,
    album: Option<String>,
    artiste_album: Option<String>,
    genre: Option<String>,
    annee: Option<i64>,
    numero: Option<i64>,
    disque: Option<i64>,
    duree: f64,
    image: Option<Vec<u8>>,
}

fn propre(valeur: Option<&str>) -> Option<String> {
    valeur
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
}

fn lire_etiquettes(chemin: &Path) -> Resultat<Metadonnees> {
    let fichier = lofty::read_from_path(chemin)?;
    let duree = fichier.properties().duration().as_secs_f64();
    // La jaquette peut se trouver dans n'importe laquelle des étiquettes.
    let image = fichier
        .tags()
        .iter()
        .find_map(|t| t.pictures().first())
        .map(|p| p.data().to_vec());
    let Some(tag) = fichier.primary_tag().or_else(|| fichier.first_tag()) else {
        return Ok(Metadonnees {
            duree,
            image,
            ..Metadonnees::default()
        });
    };
    Ok(Metadonnees {
        titre: propre(tag.title().as_deref()),
        artiste: propre(tag.artist().as_deref()),
        album: propre(tag.album().as_deref()),
        artiste_album: propre(tag.get_string(ItemKey::AlbumArtist)),
        genre: propre(tag.genre().as_deref()),
        annee: tag.date().map(|d| d.year as i64),
        numero: tag.track().map(i64::from),
        disque: tag.disk().map(i64::from),
        duree,
        image,
    })
}

fn depuis_ffprobe(infos: &ffmpeg::Infos) -> Metadonnees {
    let e = |cle: &str| infos.etiquettes.get(cle).cloned();
    // « 3/12 » → 3
    let nombre = |cle: &str| e(cle).and_then(|v| v.split('/').next()?.trim().parse().ok());
    Metadonnees {
        titre: e("title"),
        artiste: e("artist"),
        album: e("album"),
        artiste_album: e("album_artist"),
        genre: e("genre"),
        annee: e("date").and_then(|d| d.get(..4)?.parse().ok()),
        numero: nombre("track"),
        disque: nombre("disc"),
        duree: infos.duree,
        image: None,
    }
}

/// « Artiste - Titre.ext » : utile pour les fichiers sans métadonnées.
fn depuis_nom(nom: &str) -> (Option<String>, String) {
    match nom.split_once(" - ") {
        Some((artiste, titre))
            if !titre.trim().is_empty() && artiste.trim().chars().any(|c| !c.is_ascii_digit()) =>
        {
            (Some(artiste.trim().into()), titre.trim().into())
        }
        _ => (None, nom.into()),
    }
}

fn lire_piste(
    dossier: &str,
    chemin: &Path,
    pochettes: &Pochettes,
    avec_ffmpeg: bool,
) -> Resultat<Option<NouvellePiste>> {
    let video = est_video(chemin);
    // Sans ffmpeg une vidéo serait illisible : elle sera ajoutée une fois installé.
    if video && !avec_ffmpeg {
        return Ok(None);
    }
    let sonde = || avec_ffmpeg.then(|| ffmpeg::analyser(chemin)).flatten();
    // ffprobe est indispensable aux vidéos non MP4, et sait écarter les muettes.
    let mut infos = if video { sonde() } else { None };
    if infos.as_ref().is_some_and(|i| !i.a_du_son) {
        return Ok(None);
    }
    let mut m = match lire_etiquettes(chemin) {
        Ok(mut m) => {
            if let Some(i) = &infos {
                if m.titre.is_none() && m.artiste.is_none() {
                    m = Metadonnees {
                        image: m.image.take(),
                        ..depuis_ffprobe(i)
                    };
                }
            }
            m
        }
        Err(e) => {
            infos = infos.or_else(sonde);
            match &infos {
                Some(i) if i.a_du_son => depuis_ffprobe(i),
                _ => return Err(e),
            }
        }
    };

    let nom = nom_sans_extension(chemin);
    if m.titre.is_none() && m.artiste.is_none() {
        let (artiste, titre) = depuis_nom(&nom);
        m.artiste = artiste;
        m.titre = Some(titre);
    }
    let artiste = m.artiste.unwrap_or_else(|| "Artiste inconnu".into());

    // Ordre de préférence : image intégrée, image de même nom, image de la
    // vidéo, puis image du dossier.
    let repertoire = chemin.parent().unwrap_or(chemin);
    let image = m
        .image
        .or_else(|| image_de_meme_nom(chemin))
        .or_else(|| infos.as_ref().and_then(|i| ffmpeg::image(chemin, i)))
        .or_else(|| pochette_du_dossier(repertoire));
    let pochette = image.and_then(|octets| pochettes.enregistrer(&octets, chemin));

    Ok(Some(NouvellePiste {
        chemin: chemin.to_string_lossy().into_owned(),
        dossier: dossier.to_string(),
        titre: m.titre.unwrap_or(nom),
        artiste_album: m.artiste_album.unwrap_or_else(|| artiste.clone()),
        artiste,
        album: m
            .album
            .unwrap_or_else(|| if video { "Vidéos" } else { "Album inconnu" }.into()),
        annee: m.annee,
        numero: m.numero,
        disque: m.disque,
        genre: m.genre,
        duree: m.duree,
        pochette: pochette.as_ref().map(|p| p.0.clone()),
        couleur: pochette.map(|p| p.1),
        modifie_le: date_modification(chemin),
    }))
}

/// Pochettes déjà produites pendant le scan. Chacune est nommée d'après le
/// contenu de l'image : deux morceaux ne partagent une jaquette que si elle est
/// réellement identique.
struct Pochettes<'a> {
    dossier: &'a Path,
    /// Une case par image : deux fils ne la traitent jamais en même temps.
    connues: Mutex<HashMap<String, Case>>,
}

type Case = Arc<OnceLock<Option<(String, String)>>>;

impl<'a> Pochettes<'a> {
    fn new(dossier: &'a Path) -> Self {
        Pochettes {
            dossier,
            connues: Mutex::default(),
        }
    }

    fn enregistrer(&self, octets: &[u8], origine: &Path) -> Option<(String, String)> {
        let cle = sha1_smol::Sha1::from(octets).digest().to_string();
        let destination = self.dossier.join(format!("{cle}.jpg"));
        let case = self
            .connues
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entry(cle)
            .or_default()
            .clone();
        case.get_or_init(|| {
            enregistrer_pochette(octets, &destination)
                .map_err(|e| eprintln!("[sillon] pochette illisible : {} ({e})", origine.display()))
                .ok()
        })
        .clone()
    }
}

/// Image portant le même nom que le fichier (`morceau.jpg` pour `morceau.mp4`).
fn image_de_meme_nom(chemin: &Path) -> Option<Vec<u8>> {
    ["jpg", "jpeg", "png", "webp"]
        .iter()
        .find_map(|e| std::fs::read(chemin.with_extension(e)).ok())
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
        // Réduction par moyenne de blocs : bien plus rapide qu'un filtre, sans perte visible ici.
        image.thumbnail(TAILLE_POCHETTE, TAILLE_POCHETTE)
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
        assert!(est_media(Path::new("/a/b.FLAC")));
        assert!(est_media(Path::new("c.mp3")));
        assert!(est_video(Path::new("clip.MKV")));
        assert!(!est_media(Path::new("cover.jpg")));
        assert!(!est_media(Path::new("sans_extension")));
    }

    #[test]
    fn un_disque_debranche_ne_vide_pas_la_bibliotheque() {
        let racine = std::env::temp_dir().join(format!("sillon-scan-{}", std::process::id()));
        let musique = racine.join("musique");
        std::fs::create_dir_all(&musique).unwrap();
        let wav = crate::etiquettes::tests::wav_silencieux();
        for nom in ["a.wav", "b.wav"] {
            std::fs::write(musique.join(nom), &wav).unwrap();
        }
        let base = Base::en_memoire().unwrap();
        base.ajouter_dossier(&musique.to_string_lossy()).unwrap();
        let analyser = || scanner(&base, &racine.join("pochettes"), |_| {}).unwrap();
        assert_eq!(analyser().ajoutees, 2);

        // Un fichier effacé disparaît bien de la bibliothèque.
        std::fs::remove_file(musique.join("b.wav")).unwrap();
        assert_eq!(analyser().supprimees, 1);

        // Le dossier entier manque : rien n'est supprimé.
        std::fs::rename(&musique, racine.join("ailleurs")).unwrap();
        let bilan = analyser();
        assert_eq!((bilan.supprimees, bilan.indisponibles), (0, 1));
        assert_eq!(base.pistes().unwrap().len(), 1);
        std::fs::remove_dir_all(&racine).unwrap();
    }

    #[test]
    fn deduit_artiste_et_titre_du_nom() {
        assert_eq!(
            depuis_nom("Nova Lune - Ressac"),
            (Some("Nova Lune".into()), "Ressac".into())
        );
        assert_eq!(depuis_nom("01 - Intro"), (None, "01 - Intro".into()));
        assert_eq!(depuis_nom("Ressac"), (None, "Ressac".into()));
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

    /// Test manuel : `SILLON_DOSSIER=… cargo test -- --ignored scanne_un_dossier`.
    #[test]
    #[ignore]
    fn scanne_un_dossier() {
        let dossier = std::env::var("SILLON_DOSSIER").unwrap();
        let cache = Path::new(&dossier).with_extension("pochettes");
        let base = Base::en_memoire().unwrap();
        base.ajouter_dossier(&dossier).unwrap();
        println!("{:?}", scanner(&base, &cache, |_| {}).unwrap());
        for p in base.pistes().unwrap() {
            let son = if est_video(Path::new(&p.chemin)) || p.chemin.ends_with("opus") {
                let flac = ffmpeg::extraire_son(Path::new(&p.chemin), &cache.join("audio"));
                flac.map(|_| "ok".into()).unwrap_or_else(|e| e)
            } else {
                "direct".into()
            };
            let image = p.pochette.as_deref().and_then(|c| Path::new(c).file_stem());
            println!(
                "{} | {} | {} | {:.0}s | image {} | son {son}",
                Path::new(&p.chemin).file_name().unwrap().to_string_lossy(),
                p.artiste,
                p.album,
                p.duree,
                image.map_or("aucune".into(), |s| s.to_string_lossy()[..6].to_string()),
            );
        }
    }
}
