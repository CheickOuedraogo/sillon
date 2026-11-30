//! Type d'erreur commun, sérialisable vers le frontend sous forme de texte.

use serde::{Serialize, Serializer};
use std::fmt;

#[derive(Debug)]
pub struct Erreur(pub String);

pub type Resultat<T> = Result<T, Erreur>;

impl fmt::Display for Erreur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Erreur {}

impl Serialize for Erreur {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

macro_rules! depuis {
    ($($t:ty),* $(,)?) => {
        $(impl From<$t> for Erreur {
            fn from(e: $t) -> Self {
                Erreur(e.to_string())
            }
        })*
    };
}

depuis!(
    rusqlite::Error,
    std::io::Error,
    tauri::Error,
    lofty::error::FileParseError,
    image::ImageError,
);

impl From<String> for Erreur {
    fn from(e: String) -> Self {
        Erreur(e)
    }
}

impl From<&str> for Erreur {
    fn from(e: &str) -> Self {
        Erreur(e.to_string())
    }
}
