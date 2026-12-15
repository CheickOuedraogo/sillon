//! Écriture des métadonnées dans les fichiers audio, à la demande de l'utilisateur.

use crate::erreur::{Erreur, Resultat};
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::prelude::{Accessor, ItemKey};
use lofty::tag::{Tag, TagType};
use serde::Deserialize;
use std::path::Path;

/// Champs à modifier. Absent : inchangé. Texte vide ou zéro : effacé.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Modifications {
    pub titre: Option<String>,
    pub artiste: Option<String>,
    pub album: Option<String>,
    pub artiste_album: Option<String>,
    pub genre: Option<String>,
    pub annee: Option<u16>,
    pub numero: Option<u32>,
    pub disque: Option<u32>,
}

/// Modifie l'étiquette principale du fichier. Le travail se fait sur une copie,
/// qui ne remplace l'original qu'une fois l'écriture réussie.
pub fn modifier(
    chemin: &Path,
    changer: impl FnOnce(&mut Tag, TagType) -> Resultat<()>,
) -> Resultat<()> {
    let extension = chemin.extension().and_then(|e| e.to_str()).unwrap_or("tmp");
    let copie = chemin.with_extension(format!("sillon-tmp.{extension}"));
    std::fs::copy(chemin, &copie)?;
    let resultat = ecrire(&copie, changer)
        .and_then(|()| std::fs::rename(&copie, chemin).map_err(Erreur::from));
    if resultat.is_err() {
        let _ = std::fs::remove_file(&copie);
    }
    resultat
}

fn ecrire(chemin: &Path, changer: impl FnOnce(&mut Tag, TagType) -> Resultat<()>) -> Resultat<()> {
    let mut fichier = lofty::read_from_path(chemin)?;
    let type_principal = fichier.primary_tag_type();
    if fichier.primary_tag().is_none() {
        // Repart de l'étiquette existante, pour ne pas masquer ses autres champs.
        let mut tag = fichier
            .first_tag()
            .cloned()
            .unwrap_or_else(|| Tag::new(type_principal));
        tag.re_map(type_principal);
        fichier.insert_tag(tag);
    }
    let tag = fichier
        .primary_tag_mut()
        .ok_or("ce format n'accepte pas de métadonnées")?;
    changer(tag, type_principal)?;
    fichier
        .save_to_path(chemin, WriteOptions::default())
        .map_err(|e| Erreur(format!("écriture impossible : {e}")))
}

pub fn appliquer(chemin: &Path, m: &Modifications) -> Resultat<()> {
    modifier(chemin, |tag, _| {
        let textes = [
            (ItemKey::TrackTitle, &m.titre),
            (ItemKey::TrackArtist, &m.artiste),
            (ItemKey::AlbumTitle, &m.album),
            (ItemKey::AlbumArtist, &m.artiste_album),
            (ItemKey::Genre, &m.genre),
        ];
        for (cle, valeur) in textes {
            let Some(valeur) = valeur.as_deref().map(str::trim) else {
                continue;
            };
            tag.remove_key(cle);
            if !valeur.is_empty() && !tag.insert_text(cle, valeur.to_string()) {
                return Err("ce format n'accepte pas l'un des champs".into());
            }
        }
        if let Some(annee) = m.annee {
            tag.remove_key(ItemKey::Year);
            tag.remove_date();
            if annee > 0 {
                tag.set_date(lofty::tag::items::Timestamp {
                    year: annee,
                    ..Default::default()
                });
            }
        }
        match m.numero {
            Some(0) => tag.remove_track(),
            Some(n) => tag.set_track(n),
            None => {}
        }
        match m.disque {
            Some(0) => tag.remove_disk(),
            Some(n) => tag.set_disk(n),
            None => {}
        }
        Ok(())
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// WAV PCM 16 bits mono : 100 échantillons nuls.
    pub fn wav_silencieux() -> Vec<u8> {
        let mut wav = b"RIFF".to_vec();
        wav.extend(236u32.to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        for v in [1u16, 1] {
            wav.extend(v.to_le_bytes());
        }
        wav.extend(8000u32.to_le_bytes());
        wav.extend(16000u32.to_le_bytes());
        for v in [2u16, 16] {
            wav.extend(v.to_le_bytes());
        }
        wav.extend(b"data");
        wav.extend(200u32.to_le_bytes());
        wav.extend([0u8; 200]);
        wav
    }

    #[test]
    fn modifie_seulement_les_champs_demandes() {
        let dossier = std::env::temp_dir().join(format!("sillon-tags-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join("morceau.wav");
        std::fs::write(&chemin, wav_silencieux()).unwrap();

        appliquer(
            &chemin,
            &Modifications {
                titre: Some(" Ressac ".into()),
                artiste: Some("Nova Lune".into()),
                annee: Some(2018),
                numero: Some(3),
                ..Modifications::default()
            },
        )
        .unwrap();
        appliquer(
            &chemin,
            &Modifications {
                artiste: Some(String::new()),
                album: Some("Marées".into()),
                ..Modifications::default()
            },
        )
        .unwrap();

        let fichier = lofty::read_from_path(&chemin).unwrap();
        let tag = fichier.primary_tag().unwrap();
        assert_eq!(tag.title().as_deref(), Some("Ressac"));
        assert_eq!(tag.artist(), None);
        assert_eq!(tag.album().as_deref(), Some("Marées"));
        assert_eq!(tag.date().map(|d| d.year), Some(2018));
        assert_eq!(tag.track(), Some(3));
        // Aucune copie de travail ne reste derrière.
        assert_eq!(std::fs::read_dir(&dossier).unwrap().count(), 1);
        std::fs::remove_dir_all(&dossier).unwrap();
    }
}
