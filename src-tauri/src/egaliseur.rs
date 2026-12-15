//! Égaliseur graphique à 10 bandes.
//!
//! La source audio est enveloppée : chaque échantillon traverse une cascade de
//! filtres « cloche ». Les réglages sont partagés avec l'interface et pris en
//! compte pendant la lecture, sans jamais bloquer le fil audio.

use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};
use std::f64::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const FREQUENCES: [f64; 10] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 16_000.0,
];
pub const GAIN_MAX: f32 = 12.0;
/// Largeur d'une octave, l'écart entre deux bandes.
const QUALITE: f64 = 1.41;

/// Filtre du second ordre (forme directe II transposée).
#[derive(Debug, Clone, Copy)]
pub struct Filtre {
    b: [f64; 3],
    a: [f64; 2],
}

impl Filtre {
    fn normalise(b: [f64; 3], a: [f64; 3]) -> Self {
        Filtre {
            b: b.map(|x| x / a[0]),
            a: [a[1] / a[0], a[2] / a[0]],
        }
    }

    // Formules du « Audio EQ Cookbook » de Robert Bristow-Johnson.

    pub fn cloche(hz: f64, gain_db: f64, q: f64, echantillonnage: f64) -> Self {
        let a = 10f64.powf(gain_db / 40.0);
        let (sin, cos) = (TAU * hz / echantillonnage).sin_cos();
        let alpha = sin / (2.0 * q);
        Self::normalise(
            [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
            [1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a],
        )
    }

    pub fn plateau_aigu(hz: f64, gain_db: f64, q: f64, echantillonnage: f64) -> Self {
        let a = 10f64.powf(gain_db / 40.0);
        let (sin, cos) = (TAU * hz / echantillonnage).sin_cos();
        let pente = 2.0 * a.sqrt() * sin / (2.0 * q);
        let (p, m) = (a + 1.0, a - 1.0);
        Self::normalise(
            [
                a * (p + m * cos + pente),
                -2.0 * a * (m + p * cos),
                a * (p + m * cos - pente),
            ],
            [
                p - m * cos + pente,
                2.0 * (m - p * cos),
                p - m * cos - pente,
            ],
        )
    }

    pub fn passe_haut(hz: f64, q: f64, echantillonnage: f64) -> Self {
        let (sin, cos) = (TAU * hz / echantillonnage).sin_cos();
        let alpha = sin / (2.0 * q);
        Self::normalise(
            [(1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0],
            [1.0 + alpha, -2.0 * cos, 1.0 - alpha],
        )
    }

    #[inline]
    pub fn appliquer(&self, memoire: &mut [f64; 2], x: f64) -> f64 {
        let y = self.b[0] * x + memoire[0];
        memoire[0] = self.b[1] * x - self.a[0] * y + memoire[1];
        memoire[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// Réglages partagés entre l'interface et les sources en cours de lecture.
#[derive(Default)]
pub struct Reglages {
    /// `None` : égaliseur coupé.
    gains: Mutex<Option<[f32; 10]>>,
    version: AtomicU32,
}

impl Reglages {
    pub fn definir(&self, gains: Option<[f32; 10]>) {
        let gains = gains
            .map(|g| g.map(|x| x.clamp(-GAIN_MAX, GAIN_MAX)))
            .filter(|g| g.iter().any(|x| x.abs() > 0.05));
        *self.gains.lock().unwrap_or_else(|e| e.into_inner()) = gains;
        self.version.fetch_add(1, Ordering::Release);
    }
}

type Memoires = [[f64; 2]; 10];

pub struct Egaliseur<S> {
    source: S,
    reglages: Arc<Reglages>,
    /// Version des réglages actuellement appliquée.
    version: Option<u32>,
    frequence: u32,
    filtres: Vec<(usize, Filtre)>,
    /// Évite la saturation lorsque des bandes sont amplifiées.
    preampli: f64,
    /// Mémoire des filtres, par canal.
    memoires: Vec<Memoires>,
    canal: usize,
    canaux: usize,
}

impl<S: Source> Egaliseur<S> {
    pub fn new(source: S, reglages: Arc<Reglages>) -> Self {
        Egaliseur {
            source,
            reglages,
            version: None,
            frequence: 0,
            filtres: Vec::new(),
            preampli: 1.0,
            memoires: Vec::new(),
            canal: 0,
            canaux: 0,
        }
    }

    /// Au début de chaque groupe d'échantillons : suit les changements de
    /// réglages, de fréquence et de nombre de canaux.
    fn actualiser(&mut self) {
        self.canaux = usize::from(self.source.channels().get());
        if self.memoires.len() != self.canaux {
            self.memoires = vec![Memoires::default(); self.canaux];
        }
        let version = self.reglages.version.load(Ordering::Acquire);
        let frequence = self.source.sample_rate().get();
        if self.version == Some(version) && self.frequence == frequence {
            return;
        }
        // `try_lock` : mieux vaut appliquer le réglage un peu plus tard.
        let Ok(gains) = self.reglages.gains.try_lock().map(|g| *g) else {
            return;
        };
        self.version = Some(version);
        self.frequence = frequence;
        let gains = gains.unwrap_or_default();
        let maximum = gains.iter().copied().fold(0.0f32, f32::max);
        self.preampli = 10f64.powf(-f64::from(maximum) / 20.0);
        self.filtres = FREQUENCES
            .iter()
            .zip(gains)
            .enumerate()
            // Une bande proche de la moitié de la fréquence d'échantillonnage serait instable.
            .filter(|(_, (hz, gain))| gain.abs() > 0.05 && **hz < f64::from(frequence) * 0.45)
            .map(|(i, (hz, gain))| {
                let f = Filtre::cloche(*hz, f64::from(gain), QUALITE, f64::from(frequence));
                (i, f)
            })
            .collect();
    }
}

impl<S: Source> Iterator for Egaliseur<S> {
    type Item = Sample;

    #[inline]
    #[allow(clippy::unnecessary_cast)]
    fn next(&mut self) -> Option<Sample> {
        if self.canal == 0 {
            self.actualiser();
        }
        let echantillon = self.source.next()?;
        let canal = self.canal;
        self.canal = (canal + 1) % self.canaux.max(1);
        if self.filtres.is_empty() {
            return Some(echantillon);
        }
        let memoires = &mut self.memoires[canal];
        let y = self
            .filtres
            .iter()
            .fold(echantillon as f64 * self.preampli, |x, (i, f)| {
                f.appliquer(&mut memoires[*i], x)
            });
        Some(y as Sample)
    }
}

impl<S: Source> Source for Egaliseur<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source.current_span_len()
    }
    fn channels(&self) -> ChannelCount {
        self.source.channels()
    }
    fn sample_rate(&self) -> SampleRate {
        self.source.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }
    fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
        self.memoires.clear();
        self.canal = 0;
        self.source.try_seek(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;

    const HZ: u32 = 44_100;

    /// Gain mesuré, en décibels, d'un son pur stéréo passé dans l'égaliseur.
    fn gain_mesure(hz: f64, gains: Option<[f32; 10]>) -> f64 {
        let reglages = Arc::new(Reglages::default());
        reglages.definir(gains);
        let onde: Vec<f32> = (0..HZ as usize)
            .flat_map(|i| [((TAU * hz * i as f64 / f64::from(HZ)).sin() * 0.25) as f32; 2])
            .collect();
        let efficace = |s: &[f32]| {
            (s.iter().map(|x| f64::from(*x).powi(2)).sum::<f64>() / s.len() as f64).sqrt()
        };
        let source = SamplesBuffer::new(
            ChannelCount::new(2).unwrap(),
            SampleRate::new(HZ).unwrap(),
            onde.clone(),
        );
        let sortie: Vec<f32> = Egaliseur::new(source, reglages).collect();
        assert_eq!(sortie.len(), onde.len());
        // Le début, où les filtres se stabilisent, est ignoré.
        20.0 * (efficace(&sortie[HZ as usize..]) / efficace(&onde[HZ as usize..])).log10()
    }

    #[test]
    fn neutre_sans_reglage() {
        assert!(gain_mesure(1_000.0, None).abs() < 0.001);
        assert!(gain_mesure(1_000.0, Some([0.0; 10])).abs() < 0.001);
    }

    #[test]
    fn attenue_la_bande_visee_sans_toucher_aux_autres() {
        let mut gains = [0.0; 10];
        gains[5] = -12.0;
        assert!((gain_mesure(1_000.0, Some(gains)) + 12.0).abs() < 0.1);
        assert!(gain_mesure(62.0, Some(gains)).abs() < 0.2);
    }

    #[test]
    fn amplifier_ne_sature_pas() {
        let mut gains = [0.0; 10];
        gains[1] = 9.0;
        // La bande amplifiée garde son niveau, le reste est abaissé d'autant.
        assert!(gain_mesure(62.0, Some(gains)).abs() < 0.1);
        assert!((gain_mesure(4_000.0, Some(gains)) + 9.0).abs() < 0.2);
    }
}
