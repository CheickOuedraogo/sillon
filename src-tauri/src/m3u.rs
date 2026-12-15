//! Playlists au format M3U, lisibles par la plupart des lecteurs.

use crate::db::Piste;
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

/// Les morceaux placés sous le dossier de la playlist sont notés en chemin
/// relatif : l'ensemble reste utilisable s'il est déplacé ou copié.
pub fn ecrire(pistes: &[Piste], dossier: &Path) -> String {
    let mut sortie = String::from("#EXTM3U\n");
    for p in pistes {
        let chemin = Path::new(&p.chemin);
        let chemin = chemin.strip_prefix(dossier).unwrap_or(chemin);
        let une_ligne = |s: &str| s.replace(['\n', '\r'], " ");
        sortie.push_str(&format!(
            "#EXTINF:{},{} - {}\n{}\n",
            p.duree.round(),
            une_ligne(&p.artiste),
            une_ligne(&p.titre),
            chemin.display()
        ));
    }
    sortie
}

/// UTF-8, sinon Latin-1 (anciens fichiers `.m3u`).
pub fn decoder(octets: &[u8]) -> String {
    let octets = octets.strip_prefix(b"\xef\xbb\xbf").unwrap_or(octets);
    match std::str::from_utf8(octets) {
        Ok(s) => s.to_string(),
        Err(_) => octets.iter().map(|&o| o as char).collect(),
    }
}

/// Retire les `.` et `..` sans consulter le disque.
fn simplifier(chemin: &Path) -> PathBuf {
    let mut propre = PathBuf::new();
    for c in chemin.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                propre.pop();
            }
            _ => propre.push(c),
        }
    }
    propre
}

fn nom_de_fichier(chemin: &str) -> String {
    chemin
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(chemin)
        .to_lowercase()
}

/// Retrouve les morceaux d'une playlist dans la bibliothèque : par chemin, sinon
/// par nom de fichier s'il est unique. Renvoie aussi le nombre d'introuvables.
pub fn retrouver(contenu: &str, dossier: &Path, pistes: &[Piste]) -> (Vec<i64>, usize) {
    let par_chemin: HashMap<&Path, i64> = pistes
        .iter()
        .map(|p| (Path::new(&p.chemin), p.id))
        .collect();
    let mut par_nom: HashMap<String, Option<i64>> = HashMap::new();
    for p in pistes {
        par_nom
            .entry(nom_de_fichier(&p.chemin))
            .and_modify(|id| *id = None)
            .or_insert(Some(p.id));
    }
    let (mut trouves, mut introuvables) = (Vec::new(), 0);
    for ligne in contenu.lines().map(str::trim) {
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let ligne = ligne.strip_prefix("file://").unwrap_or(ligne);
        let chemin = simplifier(&dossier.join(ligne));
        let id = par_chemin
            .get(chemin.as_path())
            .copied()
            .or_else(|| par_nom.get(&nom_de_fichier(ligne)).copied().flatten());
        match id {
            Some(id) => trouves.push(id),
            None => introuvables += 1,
        }
    }
    (trouves, introuvables)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn piste(id: i64, chemin: &str) -> Piste {
        Piste {
            id,
            chemin: chemin.into(),
            titre: format!("Titre {id}"),
            artiste: "Artiste".into(),
            album: String::new(),
            artiste_album: String::new(),
            annee: None,
            numero: None,
            disque: None,
            genre: None,
            duree: 61.4,
            pochette: None,
            couleur: None,
            ajoute_le: 0,
            favori: false,
            lectures: 0,
            derniere_lecture: None,
            note: 0,
        }
    }

    #[test]
    fn exporte_puis_reimporte() {
        let pistes = [
            piste(1, "/musique/a/un.flac"),
            piste(2, "/ailleurs/deux.mp3"),
        ];
        let texte = ecrire(&pistes, Path::new("/musique"));
        assert!(texte.contains("#EXTINF:61,Artiste - Titre 1\na/un.flac\n"));
        assert!(texte.contains("\n/ailleurs/deux.mp3\n"));
        let lues = retrouver(&texte, Path::new("/musique"), &pistes);
        assert_eq!(lues, (vec![1, 2], 0));
    }

    #[test]
    fn retrouve_les_fichiers_deplaces() {
        let pistes = [
            piste(1, "/m/été.flac"),
            piste(2, "/m/x/piste.mp3"),
            piste(3, "/m/y/piste.mp3"),
        ];
        // Latin-1, chemin Windows, chemin relatif remontant, nom ambigu, inconnu.
        let contenu = decoder(
            b"C:\\Musique\\\xe9t\xe9.flac\r\n../x/piste.mp3\n/z/piste.mp3\n# note\ninconnu.ogg\n",
        );
        let lues = retrouver(&contenu, Path::new("/m/listes"), &pistes);
        assert_eq!(lues, (vec![1, 2], 2));
    }
}
