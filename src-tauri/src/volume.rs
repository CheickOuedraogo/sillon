//! Volume homogène d'un titre à l'autre.
//!
//! Le gain vient des métadonnées ReplayGain si le fichier en a, sinon d'une
//! mesure rapide du volume perçu sur quelques extraits (filtre K et fenêtrage
//! inspirés de la norme ITU-R BS.1770).

use crate::egaliseur::Filtre;
use lofty::file::TaggedFileExt;
use lofty::prelude::ItemKey;
use rodio::Source;
use std::path::Path;
use std::time::Duration;

/// Niveau visé, en LUFS : celui des grands services de streaming.
const CIBLE: f64 = -14.0;
/// ReplayGain vise -18 LUFS.
const ECART_REPLAYGAIN: f64 = CIBLE + 18.0;
const GAIN_MAX: f64 = 9.0;
const EXTRAITS: u32 = 8;
const DUREE_EXTRAIT: f64 = 2.0;

fn facteur(gain_db: f64, crete: f64) -> f32 {
    let gain = 10f64.powf(gain_db.min(GAIN_MAX) / 20.0);
    // Jamais au point de saturer.
    gain.min(1.0 / crete.max(0.001)) as f32
}

/// « -7.30 dB » → -7.3
fn decibels(texte: &str) -> Option<f64> {
    texte.split_whitespace().next()?.parse().ok()
}

/// Gain tiré des métadonnées ReplayGain du fichier.
pub fn depuis_etiquettes(chemin: &Path) -> Option<f32> {
    let fichier = lofty::read_from_path(chemin).ok()?;
    let tag = fichier.primary_tag().or_else(|| fichier.first_tag())?;
    let gain = decibels(tag.get_string(ItemKey::ReplayGainTrackGain)?)?;
    let crete = tag
        .get_string(ItemKey::ReplayGainTrackPeak)
        .and_then(decibels)
        .unwrap_or(1.0);
    Some(facteur(gain + ECART_REPLAYGAIN, crete))
}

/// Gain estimé en décodant quelques extraits répartis dans le morceau.
#[allow(clippy::unnecessary_cast)]
pub fn mesurer(mut source: impl Source, duree: f64) -> f32 {
    let mut energies = Vec::new();
    let mut crete = 0.0f64;
    for i in 0..EXTRAITS {
        let debut = duree * f64::from(i + 1) / f64::from(EXTRAITS + 1);
        if duree > DUREE_EXTRAIT * f64::from(EXTRAITS)
            && source
                .try_seek(Duration::from_secs_f64(debut.max(0.0)))
                .is_err()
        {
            break;
        }
        let canaux = usize::from(source.channels().get());
        let frequence = f64::from(source.sample_rate().get());
        let etages = [
            Filtre::plateau_aigu(1681.97, 4.0, 0.7072, frequence),
            Filtre::passe_haut(38.14, 0.5003, frequence),
        ];
        let mut memoires = vec![[[0.0; 2]; 2]; canaux];
        let voulus = (DUREE_EXTRAIT * frequence) as usize * canaux;
        let (mut somme, mut lus) = (0.0, 0usize);
        for (n, e) in source.by_ref().take(voulus).enumerate() {
            let e = e as f64;
            crete = crete.max(e.abs());
            let m = &mut memoires[n % canaux];
            let y = etages[0].appliquer(&mut m[0], e);
            somme += etages[1].appliquer(&mut m[1], y).powi(2);
            lus += 1;
        }
        if lus == 0 {
            break;
        }
        energies.push(somme / (lus / canaux).max(1) as f64);
    }
    match niveau(&energies) {
        Some(lufs) => facteur(CIBLE - lufs, crete),
        None => 1.0,
    }
}

/// Volume perçu en LUFS, sans tenir compte des passages silencieux.
fn niveau(energies: &[f64]) -> Option<f64> {
    let lufs = |e: f64| -0.691 + 10.0 * e.max(1e-12).log10();
    let moyenne = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let audibles: Vec<f64> = energies
        .iter()
        .copied()
        .filter(|e| lufs(*e) > -70.0)
        .collect();
    if audibles.is_empty() {
        return None;
    }
    let seuil = lufs(moyenne(&audibles)) - 10.0;
    let retenus: Vec<f64> = audibles.into_iter().filter(|e| lufs(*e) > seuil).collect();
    Some(lufs(moyenne(&retenus)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;
    use rodio::{ChannelCount, SampleRate};

    fn son_pur(amplitude: f64, secondes: usize) -> SamplesBuffer {
        let onde: Vec<f32> = (0..48_000 * secondes)
            .flat_map(|i| {
                let x = amplitude * (std::f64::consts::TAU * 997.0 * i as f64 / 48_000.0).sin();
                [x as f32; 2]
            })
            .collect();
        SamplesBuffer::new(
            ChannelCount::new(2).unwrap(),
            SampleRate::new(48_000).unwrap(),
            onde,
        )
    }

    #[test]
    fn ramene_les_titres_au_meme_niveau() {
        // Un son pur stéréo d'amplitude 1 à 997 Hz vaut 0 LUFS.
        let fort = f64::from(mesurer(son_pur(0.8, 20), 20.0)) * 0.8;
        let faible = f64::from(mesurer(son_pur(0.1, 20), 20.0)) * 0.1;
        let cible = 10f64.powf(CIBLE / 20.0);
        assert!((fort - cible).abs() < 0.01, "{fort} au lieu de {cible}");
        assert!((fort - faible).abs() < 0.005, "{fort} et {faible}");
    }

    #[test]
    fn le_silence_reste_tel_quel() {
        assert_eq!(mesurer(son_pur(0.0, 2), 2.0), 1.0);
    }

    #[test]
    fn lit_les_gains_replaygain() {
        assert_eq!(decibels("-7.30 dB"), Some(-7.3));
        assert_eq!(decibels("+2.1"), Some(2.1));
        assert_eq!(decibels("n/a"), None);
        // Une crête à pleine échelle interdit toute amplification.
        assert_eq!(facteur(6.0, 1.0), 1.0);
    }
}
