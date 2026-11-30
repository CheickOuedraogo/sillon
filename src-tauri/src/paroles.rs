//! Paroles : lecture locale, recherche en ligne, calcul de correspondance,
//! export `.lrc` et intégration dans les métadonnées du fichier audio.
//!
//! La recherche en ligne n'a lieu que sur demande explicite de l'utilisateur.
//! Sources : LRCLIB (paroles synchronisées, avec durée) puis lyrics.ovh
//! (texte seul, en secours).

use crate::db::Piste;
use crate::erreur::{Erreur, Resultat};
use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::prelude::ItemKey;
use lofty::tag::{Tag, TagType};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;

const AGENT: &str = concat!("Sillon/", env!("CARGO_PKG_VERSION"));
const MAX_CANDIDATS: usize = 15;
const SCORE_CONVAINCANT: u8 = 70;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Paroles {
    /// Paroles au format LRC (avec horodatages).
    pub synchronisees: Option<String>,
    pub texte: Option<String>,
    /// « enregistrees », « fichier-lrc » ou « integrees ».
    pub origine: String,
    pub source: Option<String>,
    /// Décalage en secondes appliqué à l'affichage (positif : paroles plus tard).
    pub decalage: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidat {
    pub source: String,
    pub titre: String,
    pub artiste: String,
    pub album: Option<String>,
    pub duree: Option<f64>,
    pub instrumental: bool,
    pub synchronisees: Option<String>,
    pub texte: Option<String>,
    /// Correspondance de 0 à 100.
    pub score: u8,
    /// Durée du candidat moins durée du morceau, en secondes.
    pub ecart: Option<f64>,
    /// Horodatage de la dernière ligne chantée.
    pub derniere_ligne: Option<f64>,
}

// ---- Format LRC --------------------------------------------------------------

/// Analyse un horodatage `mm:ss.xx`.
fn horodatage(texte: &str) -> Option<f64> {
    let (m, s) = texte.split_once(':')?;
    let minutes: u32 = m.trim().parse().ok()?;
    let secondes: f64 = s.trim().replace(',', ".").parse().ok()?;
    (0.0..60.0)
        .contains(&secondes)
        .then_some(f64::from(minutes) * 60.0 + secondes)
}

/// Sépare les horodatages de tête d'une ligne LRC de son texte.
fn decouper(ligne: &str) -> (Vec<f64>, &str) {
    let mut temps = Vec::new();
    let mut reste = ligne.trim_start();
    while let Some(apres) = reste.strip_prefix('[') {
        let Some((balise, suite)) = apres.split_once(']') else {
            break;
        };
        let Some(t) = horodatage(balise) else { break };
        temps.push(t);
        reste = suite;
    }
    (temps, reste.trim())
}

pub fn est_synchronise(texte: &str) -> bool {
    texte.lines().any(|l| !decouper(l).0.is_empty())
}

fn derniere_ligne(lrc: &str) -> Option<f64> {
    lrc.lines()
        .map(decouper)
        .filter(|(_, texte)| !texte.is_empty())
        .flat_map(|(temps, _)| temps)
        .reduce(f64::max)
}

/// Texte seul, sans horodatages ni balises.
pub fn sans_horodatage(lrc: &str) -> String {
    lrc.lines()
        .filter_map(|l| {
            let (temps, texte) = decouper(l);
            // Les balises de métadonnées ([ar:…], [ti:…]) sont ignorées.
            (!temps.is_empty() || !l.trim_start().starts_with('[')).then_some(texte)
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn formater_horodatage(secondes: f64) -> String {
    let centiemes = (secondes.max(0.0) * 100.0).round() as u64;
    format!(
        "[{:02}:{:02}.{:02}]",
        centiemes / 6000,
        centiemes / 100 % 60,
        centiemes % 100
    )
}

/// Applique définitivement un décalage à tous les horodatages.
pub fn decaler(lrc: &str, decalage: f64) -> String {
    if decalage == 0.0 {
        return lrc.to_string();
    }
    lrc.lines()
        .map(|l| {
            let (temps, texte) = decouper(l);
            if temps.is_empty() {
                return l.to_string();
            }
            let balises: String = temps
                .iter()
                .map(|t| formater_horodatage(t + decalage))
                .collect();
            format!("{balises}{texte}")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// ---- Lecture locale ----------------------------------------------------------

fn depuis_texte(contenu: String, origine: &str) -> Option<Paroles> {
    let contenu = contenu.trim_start_matches('\u{feff}').trim().to_string();
    if contenu.is_empty() {
        return None;
    }
    let synchro = est_synchronise(&contenu);
    Some(Paroles {
        texte: Some(if synchro {
            sans_horodatage(&contenu)
        } else {
            contenu.clone()
        }),
        synchronisees: synchro.then_some(contenu),
        origine: origine.into(),
        source: None,
        decalage: 0.0,
    })
}

/// Cherche un fichier `.lrc` à côté du morceau, puis des paroles intégrées.
pub fn lire_fichier(chemin: &Path) -> Option<Paroles> {
    if let Ok(contenu) = std::fs::read_to_string(chemin.with_extension("lrc")) {
        if let Some(p) = depuis_texte(contenu, "fichier-lrc") {
            return Some(p);
        }
    }
    let fichier = lofty::read_from_path(chemin).ok()?;
    let contenu = fichier.tags().iter().find_map(|t| {
        t.get_string(ItemKey::Lyrics)
            .or_else(|| t.get_string(ItemKey::UnsyncLyrics))
    })?;
    depuis_texte(contenu.to_string(), "integrees")
}

// ---- Écriture ----------------------------------------------------------------

pub fn exporter_lrc(chemin: &Path, contenu: &str, ecraser: bool) -> Resultat<PathBuf> {
    let destination = chemin.with_extension("lrc");
    if destination.exists() && !ecraser {
        return Err("existe-deja".into());
    }
    std::fs::write(&destination, format!("{}\n", contenu.trim_end()))?;
    Ok(destination)
}

/// Écrit les paroles dans les métadonnées. Le travail se fait sur une copie,
/// qui ne remplace l'original qu'une fois l'écriture réussie.
pub fn integrer(chemin: &Path, contenu: &str) -> Resultat<()> {
    let extension = chemin.extension().and_then(|e| e.to_str()).unwrap_or("tmp");
    let copie = chemin.with_extension(format!("sillon-tmp.{extension}"));
    std::fs::copy(chemin, &copie)?;
    let resultat = ecrire_etiquette(&copie, contenu)
        .and_then(|()| std::fs::rename(&copie, chemin).map_err(Erreur::from));
    if resultat.is_err() {
        let _ = std::fs::remove_file(&copie);
    }
    resultat
}

fn ecrire_etiquette(chemin: &Path, contenu: &str) -> Resultat<()> {
    let mut fichier = lofty::read_from_path(chemin)?;
    let type_principal = fichier.primary_tag_type();
    if fichier.primary_tag().is_none() {
        fichier.insert_tag(Tag::new(type_principal));
    }
    let tag = fichier
        .primary_tag_mut()
        .ok_or("ce format n'accepte pas de métadonnées")?;
    // ID3v2 n'accepte que la trame « paroles non synchronisées » (USLT).
    let cle = if type_principal == TagType::Id3v2 {
        ItemKey::UnsyncLyrics
    } else {
        ItemKey::Lyrics
    };
    tag.remove_key(ItemKey::Lyrics);
    tag.remove_key(ItemKey::UnsyncLyrics);
    if !tag.insert_text(cle, contenu.to_string()) {
        return Err("ce format n'accepte pas les paroles intégrées".into());
    }
    fichier
        .save_to_path(chemin, WriteOptions::default())
        .map_err(|e| Erreur(format!("écriture impossible : {e}")))
}

// ---- Correspondance ----------------------------------------------------------

/// Retire les mentions parasites : « (feat. X) », « [Official Video] », « - Remastered »…
pub fn nettoyer(titre: &str) -> String {
    let mut sortie = String::new();
    let mut profondeur = 0u32;
    for c in titre.chars() {
        match c {
            '(' | '[' => profondeur += 1,
            ')' | ']' => profondeur = profondeur.saturating_sub(1),
            _ if profondeur == 0 => sortie.push(c),
            _ => {}
        }
    }
    let bas = sortie.to_lowercase();
    let coupure = [
        " feat.",
        " feat ",
        " ft.",
        " - remaster",
        " - radio",
        " - live",
    ]
    .iter()
    .filter_map(|m| bas.find(m))
    .min();
    if let Some(i) = coupure {
        if sortie.is_char_boundary(i) {
            sortie.truncate(i);
        }
    }
    let sortie = sortie.trim();
    if sortie.is_empty() {
        titre.trim().to_string()
    } else {
        sortie.to_string()
    }
}

fn mots(texte: &str) -> std::collections::BTreeSet<String> {
    nettoyer(texte)
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' => 'i',
            'ô' | 'ö' | 'ó' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect::<String>()
        .split_whitespace()
        .map(String::from)
        .collect()
}

fn ressemblance(a: &str, b: &str) -> f64 {
    let (a, b) = (mots(a), mots(b));
    let union = a.union(&b).count();
    if union == 0 {
        return 0.0;
    }
    a.intersection(&b).count() as f64 / union as f64
}

/// 1 jusqu'à 2 s d'écart, puis décroît jusqu'à 0 à 20 s.
fn proximite_duree(ecart: f64) -> f64 {
    (1.0 - (ecart.abs() - 2.0).max(0.0) / 18.0).max(0.0)
}

/// Note un candidat : 50 % durée, 25 % titre, 15 % artiste, 10 % synchronisation.
/// Des paroles qui continuent après la fin du morceau sont fortement pénalisées.
pub fn noter(c: &mut Candidat, titre: &str, artiste: &str, duree: f64) {
    c.ecart = c.duree.filter(|_| duree > 0.0).map(|d| d - duree);
    c.derniere_ligne = c.synchronisees.as_deref().and_then(derniere_ligne);
    // Durée inconnue : on reste prudent.
    let note_duree = c.ecart.map_or(0.3, proximite_duree);
    let synchro = if c.synchronisees.is_some() { 1.0 } else { 0.0 };
    let mut total = 50.0 * note_duree
        + 25.0 * ressemblance(&c.titre, titre)
        + 15.0 * ressemblance(&c.artiste, artiste)
        + 10.0 * synchro;
    if duree > 0.0 && c.derniere_ligne.is_some_and(|t| t > duree + 3.0) {
        total *= 0.5;
    }
    c.score = total.round().clamp(0.0, 100.0) as u8;
}

/// Sépare « Artiste - Titre (Clip officiel) | Chaîne », forme courante des titres
/// tirés de vidéos, où le champ artiste ne contient souvent que le nom de la chaîne.
fn separer(titre: &str) -> Option<(String, String)> {
    let titre = titre.replace(" – ", " - ");
    let (artiste, reste) = titre.split_once(" - ")?;
    let reste = reste.split('|').next().unwrap_or(reste);
    let artiste = nettoyer(artiste);
    let reste = nettoyer(reste).trim_matches('"').trim().to_string();
    (!artiste.is_empty() && !reste.is_empty()).then_some((artiste, reste))
}

// ---- Recherche en ligne ------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReponseLrclib {
    track_name: Option<String>,
    artist_name: Option<String>,
    album_name: Option<String>,
    duration: Option<f64>,
    #[serde(default)]
    instrumental: bool,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
}

#[derive(Deserialize)]
struct ReponseOvh {
    lyrics: Option<String>,
}

fn client() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .user_agent(AGENT)
        .build()
        .into()
}

fn lrclib(agent: &ureq::Agent, parametres: &[(&str, &str)]) -> Resultat<Vec<Candidat>> {
    let mut requete = agent.get("https://lrclib.net/api/search");
    for (cle, valeur) in parametres {
        requete = requete.query(*cle, *valeur);
    }
    let reponses: Vec<ReponseLrclib> = requete
        .call()
        .and_then(|mut r| r.body_mut().read_json())
        .map_err(|e| Erreur(format!("LRCLIB injoignable : {e}")))?;
    Ok(reponses
        .into_iter()
        .map(|r| Candidat {
            source: "LRCLIB".into(),
            titre: r.track_name.unwrap_or_default(),
            artiste: r.artist_name.unwrap_or_default(),
            album: r.album_name,
            duree: r.duration,
            instrumental: r.instrumental,
            synchronisees: r.synced_lyrics.filter(|s| !s.trim().is_empty()),
            texte: r.plain_lyrics.filter(|s| !s.trim().is_empty()),
            score: 0,
            ecart: None,
            derniere_ligne: None,
        })
        .filter(|c| c.instrumental || c.synchronisees.is_some() || c.texte.is_some())
        .collect())
}

fn encoder(segment: &str) -> String {
    segment
        .bytes()
        .map(|o| match o {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (o as char).to_string()
            }
            _ => format!("%{o:02X}"),
        })
        .collect()
}

fn lyrics_ovh(agent: &ureq::Agent, titre: &str, artiste: &str) -> Option<Candidat> {
    let url = format!(
        "https://api.lyrics.ovh/v1/{}/{}",
        encoder(artiste),
        encoder(titre)
    );
    let reponse: ReponseOvh = agent.get(&url).call().ok()?.body_mut().read_json().ok()?;
    let texte = reponse.lyrics?.replace("\r\n", "\n").trim().to_string();
    (!texte.is_empty()).then(|| Candidat {
        source: "lyrics.ovh".into(),
        titre: titre.into(),
        artiste: artiste.into(),
        album: None,
        duree: None,
        instrumental: false,
        synchronisees: None,
        texte: Some(texte),
        score: 0,
        ecart: None,
        derniere_ligne: None,
    })
}

/// Recherche des candidats et les trie du meilleur au moins bon.
pub fn rechercher(piste: &Piste, titre: &str, artiste: &str) -> Resultat<Vec<Candidat>> {
    let agent = client();
    let separe = separer(titre);
    let titre = nettoyer(titre);
    let artiste = match artiste.trim() {
        "Artiste inconnu" => "",
        a => a,
    };

    let mut parametres = vec![("track_name", titre.as_str())];
    if !artiste.is_empty() {
        parametres.push(("artist_name", artiste));
    }
    let mut erreur = None;
    let mut candidats = lrclib(&agent, &parametres).unwrap_or_else(|e| {
        erreur = Some(e);
        Vec::new()
    });
    // Repli sur la recherche libre, plus tolérante.
    if candidats.is_empty() && erreur.is_none() {
        let libre = format!("{artiste} {titre}");
        candidats = lrclib(&agent, &[("q", libre.trim())])?;
    }
    if !artiste.is_empty() && !candidats.iter().any(|c| c.texte.is_some()) {
        candidats.extend(lyrics_ovh(&agent, &titre, artiste));
    }
    for c in &mut candidats {
        noter(c, &titre, artiste, piste.duree);
    }

    // Second essai quand le premier ne donne rien de convaincant.
    if let Some((artiste, titre)) = separe {
        if candidats.iter().all(|c| c.score < SCORE_CONVAINCANT) {
            let parametres = [("track_name", &*titre), ("artist_name", &*artiste)];
            // Un échec ici ne doit pas faire perdre les premiers résultats.
            let mut autres = lrclib(&agent, &parametres).unwrap_or_default();
            if !autres.iter().any(|c| c.texte.is_some()) {
                autres.extend(lyrics_ovh(&agent, &titre, &artiste));
            }
            for c in &mut autres {
                noter(c, &titre, &artiste, piste.duree);
            }
            candidats.extend(autres);
        }
    }

    if candidats.is_empty() {
        if let Some(e) = erreur {
            return Err(e);
        }
    }
    candidats.sort_by_key(|c| std::cmp::Reverse(c.score));
    candidats.truncate(MAX_CANDIDATS);
    Ok(candidats)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LRC: &str =
        "[ar:Quelqu'un]\n[00:10.00]Première ligne\n[00:20.50][01:00.00]Refrain\n[01:30.00]";

    fn candidat(duree: Option<f64>, lrc: Option<&str>) -> Candidat {
        Candidat {
            source: "test".into(),
            titre: "Marées hautes".into(),
            artiste: "Nova Lune".into(),
            album: None,
            duree,
            instrumental: false,
            synchronisees: lrc.map(String::from),
            texte: None,
            score: 0,
            ecart: None,
            derniere_ligne: None,
        }
    }

    #[test]
    fn analyse_le_format_lrc() {
        assert!(est_synchronise(LRC));
        assert!(!est_synchronise("[Refrain]\nLa la"));
        assert_eq!(derniere_ligne(LRC), Some(60.0));
        assert_eq!(sans_horodatage(LRC), "Première ligne\nRefrain");
    }

    #[test]
    fn decale_les_horodatages() {
        assert_eq!(
            decaler("[00:10.00]a\n[00:00.20]b", -0.5),
            "[00:09.50]a\n[00:00.00]b"
        );
        assert_eq!(decaler("[00:59.99]a", 0.02), "[01:00.01]a");
    }

    #[test]
    fn nettoie_les_titres() {
        assert_eq!(nettoyer("Song (feat. X) [Official Video]"), "Song");
        assert_eq!(nettoyer("Song - Remastered 2011"), "Song");
        assert_eq!(nettoyer("(Intro)"), "(Intro)");
    }

    #[test]
    fn separe_les_titres_de_videos() {
        assert_eq!(
            separer("Disiz - Mais moi (Clip officiel) | Chaîne"),
            Some(("Disiz".into(), "Mais moi".into()))
        );
        assert_eq!(separer("Penalty"), None);
    }

    #[test]
    fn la_duree_departage_les_candidats() {
        let note = |mut c: Candidat| {
            noter(&mut c, "Marées hautes", "Nova Lune", 180.0);
            c.score
        };
        let parfait = note(candidat(Some(181.0), Some("[02:40.00]fin")));
        let eloigne = note(candidat(Some(230.0), Some("[02:40.00]fin")));
        let depasse = note(candidat(Some(181.0), Some("[03:30.00]fin")));
        assert_eq!(parfait, 100);
        assert_eq!(eloigne, 50);
        assert_eq!(depasse, 50);
    }

    #[test]
    fn integre_puis_relit_les_paroles_d_un_wav() {
        let dossier = std::env::temp_dir().join(format!("sillon-test-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let chemin = dossier.join("silence.wav");
        // WAV PCM 16 bits mono, 100 échantillons nuls.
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
        std::fs::write(&chemin, wav).unwrap();

        integrer(&chemin, "[00:01.00]Bonjour").unwrap();
        let lues = lire_fichier(&chemin).unwrap();
        assert_eq!(lues.origine, "integrees");
        assert_eq!(lues.synchronisees.as_deref(), Some("[00:01.00]Bonjour"));

        // Le fichier .lrc voisin est prioritaire et n'est pas écrasé sans accord.
        exporter_lrc(&chemin, "[00:02.00]Salut", false).unwrap();
        assert!(exporter_lrc(&chemin, "x", false).is_err());
        assert_eq!(lire_fichier(&chemin).unwrap().origine, "fichier-lrc");
        std::fs::remove_dir_all(dossier).unwrap();
    }

    /// Test manuel : `SILLON_FICHIER=morceau.mp3 cargo test -- --ignored integre_un_fichier`.
    #[test]
    #[ignore]
    fn integre_un_fichier() {
        let chemin = PathBuf::from(std::env::var("SILLON_FICHIER").unwrap());
        integrer(&chemin, "[00:01.00]Essai accentué é").unwrap();
        let lues = lire_fichier(&chemin).unwrap();
        assert_eq!(
            lues.synchronisees.as_deref(),
            Some("[00:01.00]Essai accentué é")
        );
    }

    /// Test manuel, avec accès réseau.
    #[test]
    #[ignore]
    fn recherche_en_ligne() {
        let piste = Piste {
            id: 1,
            chemin: String::new(),
            titre: "Imagine".into(),
            artiste: "John Lennon".into(),
            album: String::new(),
            artiste_album: String::new(),
            annee: None,
            numero: None,
            disque: None,
            genre: None,
            duree: 188.0,
            pochette: None,
            couleur: None,
            ajoute_le: 0,
            favori: false,
            lectures: 0,
            derniere_lecture: None,
            note: 0,
        };
        let candidats = rechercher(&piste, &piste.titre, &piste.artiste).unwrap();
        for c in candidats.iter().take(3) {
            println!(
                "{} | {} | écart {:?} | synchro {}",
                c.score,
                c.titre,
                c.ecart,
                c.synchronisees.is_some()
            );
        }
        assert!(candidats[0].score >= 90);
    }
}
