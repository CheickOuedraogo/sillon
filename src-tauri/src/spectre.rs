//! Analyse de spectre pour le visualiseur.
//!
//! La source audio est enveloppée : elle recopie les derniers échantillons
//! (mixés en mono) dans un tampon partagé, sans jamais bloquer le fil audio.

use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const BANDES: usize = 48;
const FENETRE: usize = 2048;

#[derive(Default)]
pub struct Tampon {
    echantillons: Vec<f32>,
    frequence: u32,
}

pub type TamponPartage = Arc<Mutex<Tampon>>;

pub struct Sonde<S> {
    source: S,
    tampon: TamponPartage,
    bloc: Vec<f32>,
    somme: f32,
    canal: u16,
}

impl<S: Source> Sonde<S> {
    pub fn new(source: S, tampon: TamponPartage) -> Self {
        Sonde {
            source,
            tampon,
            bloc: Vec::with_capacity(FENETRE),
            somme: 0.0,
            canal: 0,
        }
    }
}

impl<S: Source> Iterator for Sonde<S> {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        let echantillon = self.source.next()?;
        let canaux = self.source.channels().get();
        #[allow(clippy::unnecessary_cast)]
        {
            self.somme += echantillon as f32;
        }
        self.canal += 1;
        if self.canal >= canaux {
            self.bloc.push(self.somme / f32::from(canaux));
            self.somme = 0.0;
            self.canal = 0;
            if self.bloc.len() >= FENETRE {
                // `try_lock` : mieux vaut sauter une image que couper le son.
                if let Ok(mut t) = self.tampon.try_lock() {
                    t.echantillons.clear();
                    t.echantillons.extend_from_slice(&self.bloc);
                    t.frequence = self.source.sample_rate().get();
                }
                self.bloc.clear();
            }
        }
        Some(echantillon)
    }
}

impl<S: Source> Source for Sonde<S> {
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
        self.bloc.clear();
        self.somme = 0.0;
        self.canal = 0;
        self.source.try_seek(position)
    }
}

/// Niveaux (0 à 1) de bandes réparties logarithmiquement entre 40 Hz et 14 kHz.
pub fn niveaux(tampon: &TamponPartage) -> Option<Vec<f32>> {
    let (echantillons, frequence) = {
        let t = tampon.lock().ok()?;
        (t.echantillons.clone(), t.frequence)
    };
    (echantillons.len() >= FENETRE).then(|| analyser(&echantillons, frequence as f32))
}

/// Algorithme de Goertzel : suffisant et sans dépendance pour 48 bandes.
fn analyser(echantillons: &[f32], frequence: f32) -> Vec<f32> {
    let n = echantillons.len() as f32;
    let fenetres: Vec<f32> = echantillons
        .iter()
        .enumerate()
        .map(|(i, e)| e * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n).cos()))
        .collect();
    (0..BANDES)
        .map(|b| {
            let hz = 40.0 * (14_000.0f32 / 40.0).powf(b as f32 / (BANDES - 1) as f32);
            let coefficient = 2.0 * (std::f32::consts::TAU * hz / frequence).cos();
            let (mut s1, mut s2) = (0.0f32, 0.0f32);
            for &e in &fenetres {
                let s = e + coefficient * s1 - s2;
                s2 = s1;
                s1 = s;
            }
            let amplitude = (s1 * s1 + s2 * s2 - coefficient * s1 * s2).max(0.0).sqrt() * 4.0 / n;
            // Échelle en décibels : -60 dB → 0, -6 dB → 1.
            ((20.0 * amplitude.max(1e-6).log10() + 60.0) / 54.0).clamp(0.0, 1.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_son_pur_allume_la_bonne_bande() {
        let frequence = 44_100.0;
        let sinus: Vec<f32> = (0..FENETRE)
            .map(|i| (std::f32::consts::TAU * 1000.0 * i as f32 / frequence).sin() * 0.5)
            .collect();
        let niveaux = analyser(&sinus, frequence);
        let pic = (0..BANDES)
            .max_by(|&a, &b| niveaux[a].total_cmp(&niveaux[b]))
            .unwrap();
        let hz = 40.0 * (14_000.0f32 / 40.0).powf(pic as f32 / (BANDES - 1) as f32);
        assert!((850.0..1150.0).contains(&hz), "pic à {hz} Hz");
        assert!(analyser(&[0.0; FENETRE], frequence)
            .iter()
            .all(|&n| n == 0.0));
    }
}
