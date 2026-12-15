//! Bibliothèque musicale persistée dans SQLite.
//!
//! Le schéma est versionné via `PRAGMA user_version` : chaque migration
//! s'applique une seule fois, dans l'ordre.

use crate::erreur::Resultat;
use crate::paroles::Paroles;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MIGRATIONS: &[&str] = &[
    // v1 : schéma initial
    r#"
    CREATE TABLE dossiers (
        chemin TEXT PRIMARY KEY
    );

    CREATE TABLE pistes (
        id               INTEGER PRIMARY KEY,
        chemin           TEXT NOT NULL UNIQUE,
        dossier          TEXT NOT NULL,
        titre            TEXT NOT NULL,
        artiste          TEXT NOT NULL,
        album            TEXT NOT NULL,
        artiste_album    TEXT NOT NULL,
        annee            INTEGER,
        numero           INTEGER,
        disque           INTEGER,
        genre            TEXT,
        duree            REAL NOT NULL DEFAULT 0,
        pochette         TEXT,
        couleur          TEXT,
        modifie_le       INTEGER NOT NULL,
        ajoute_le        INTEGER NOT NULL,
        favori           INTEGER NOT NULL DEFAULT 0,
        lectures         INTEGER NOT NULL DEFAULT 0,
        derniere_lecture INTEGER
    );
    CREATE INDEX pistes_dossier ON pistes(dossier);

    CREATE TABLE playlists (
        id      INTEGER PRIMARY KEY,
        nom     TEXT NOT NULL,
        cree_le INTEGER NOT NULL
    );

    CREATE TABLE playlist_pistes (
        playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
        piste_id    INTEGER NOT NULL REFERENCES pistes(id) ON DELETE CASCADE,
        position    INTEGER NOT NULL,
        PRIMARY KEY (playlist_id, position)
    );
    "#,
    // v2 : paroles choisies par l'utilisateur
    r#"
    CREATE TABLE paroles (
        piste_id      INTEGER PRIMARY KEY REFERENCES pistes(id) ON DELETE CASCADE,
        synchronisees TEXT,
        texte         TEXT,
        source        TEXT,
        decalage      REAL NOT NULL DEFAULT 0
    );
    "#,
    // v3 : jaquettes désormais propres à chaque image, tout est à relire
    "UPDATE pistes SET modifie_le = 0;",
    // v4 : note de 0 (sans note) à 5
    "ALTER TABLE pistes ADD COLUMN note INTEGER NOT NULL DEFAULT 0;",
    // v5 : historique des écoutes, amorcé avec la dernière connue de chaque titre
    r#"
    CREATE TABLE ecoutes (
        id       INTEGER PRIMARY KEY,
        piste_id INTEGER NOT NULL REFERENCES pistes(id) ON DELETE CASCADE,
        date     INTEGER NOT NULL
    );
    CREATE INDEX ecoutes_date ON ecoutes(date);
    CREATE INDEX ecoutes_piste ON ecoutes(piste_id);
    INSERT INTO ecoutes (piste_id, date)
        SELECT id, derniere_lecture FROM pistes WHERE derniere_lecture IS NOT NULL;
    "#,
];

pub fn maintenant() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Piste {
    pub id: i64,
    pub chemin: String,
    pub titre: String,
    pub artiste: String,
    pub album: String,
    pub artiste_album: String,
    pub annee: Option<i64>,
    pub numero: Option<i64>,
    pub disque: Option<i64>,
    pub genre: Option<String>,
    pub duree: f64,
    pub pochette: Option<String>,
    pub couleur: Option<String>,
    pub ajoute_le: i64,
    pub favori: bool,
    pub lectures: i64,
    pub derniere_lecture: Option<i64>,
    /// De 1 à 5 étoiles, 0 si non noté.
    pub note: i64,
}

const COLONNES_PISTE: &str = "id, chemin, titre, artiste, album, artiste_album, annee, numero, \
     disque, genre, duree, pochette, couleur, ajoute_le, favori, lectures, derniere_lecture, note";

impl Piste {
    fn depuis_ligne(r: &Row) -> rusqlite::Result<Self> {
        Ok(Piste {
            id: r.get(0)?,
            chemin: r.get(1)?,
            titre: r.get(2)?,
            artiste: r.get(3)?,
            album: r.get(4)?,
            artiste_album: r.get(5)?,
            annee: r.get(6)?,
            numero: r.get(7)?,
            disque: r.get(8)?,
            genre: r.get(9)?,
            duree: r.get(10)?,
            pochette: r.get(11)?,
            couleur: r.get(12)?,
            ajoute_le: r.get(13)?,
            favori: r.get::<_, i64>(14)? != 0,
            lectures: r.get(15)?,
            derniere_lecture: r.get(16)?,
            note: r.get(17)?,
        })
    }
}

/// Données extraites d'un fichier audio, prêtes à être enregistrées.
#[derive(Debug, Clone)]
pub struct NouvellePiste {
    pub chemin: String,
    pub dossier: String,
    pub titre: String,
    pub artiste: String,
    pub album: String,
    pub artiste_album: String,
    pub annee: Option<i64>,
    pub numero: Option<i64>,
    pub disque: Option<i64>,
    pub genre: Option<String>,
    pub duree: f64,
    pub pochette: Option<String>,
    pub couleur: Option<String>,
    pub modifie_le: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub nom: String,
    pub cree_le: i64,
    pub pistes: Vec<i64>,
}

/// Une écoute effective d'un titre.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ecoute {
    pub piste_id: i64,
    pub date: i64,
}

pub struct Base {
    conn: Mutex<Connection>,
}

impl Base {
    pub fn ouvrir(chemin: &Path) -> Resultat<Self> {
        let conn = Connection::open(chemin)?;
        Self::preparer(conn)
    }

    #[cfg(test)]
    pub fn en_memoire() -> Resultat<Self> {
        Self::preparer(Connection::open_in_memory()?)
    }

    fn preparer(conn: Connection) -> Resultat<Self> {
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;",
        )?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        for (i, migration) in MIGRATIONS.iter().enumerate().skip(version as usize) {
            conn.execute_batch(&format!(
                "BEGIN; {migration} PRAGMA user_version = {}; COMMIT;",
                i + 1
            ))?;
        }
        Ok(Base {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        // Un panic pendant une requête ne doit pas rendre la base inutilisable.
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }

    // ---- Dossiers ----------------------------------------------------------

    pub fn dossiers(&self) -> Resultat<Vec<String>> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT chemin FROM dossiers ORDER BY chemin")?;
        let lignes = stmt.query_map([], |r| r.get(0))?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    pub fn ajouter_dossier(&self, chemin: &str) -> Resultat<()> {
        self.conn().execute(
            "INSERT OR IGNORE INTO dossiers (chemin) VALUES (?1)",
            [chemin],
        )?;
        Ok(())
    }

    pub fn retirer_dossier(&self, chemin: &str) -> Resultat<()> {
        let conn = self.conn();
        conn.execute("DELETE FROM dossiers WHERE chemin = ?1", [chemin])?;
        conn.execute("DELETE FROM pistes WHERE dossier = ?1", [chemin])?;
        Ok(())
    }

    // ---- Pistes ------------------------------------------------------------

    pub fn pistes(&self) -> Resultat<Vec<Piste>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(&format!(
            "SELECT {COLONNES_PISTE} FROM pistes
             ORDER BY artiste_album COLLATE NOCASE, album COLLATE NOCASE,
                      disque, numero, titre COLLATE NOCASE"
        ))?;
        let lignes = stmt.query_map([], Piste::depuis_ligne)?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    pub fn piste(&self, id: i64) -> Resultat<Option<Piste>> {
        let conn = self.conn();
        Ok(conn
            .query_row(
                &format!("SELECT {COLONNES_PISTE} FROM pistes WHERE id = ?1"),
                [id],
                Piste::depuis_ligne,
            )
            .optional()?)
    }

    /// Date de modification connue pour chaque fichier d'un dossier,
    /// utilisée pour ne relire que les fichiers modifiés.
    pub fn dates_modification(
        &self,
        dossier: &str,
    ) -> Resultat<std::collections::HashMap<String, i64>> {
        let conn = self.conn();
        let mut stmt = conn.prepare("SELECT chemin, modifie_le FROM pistes WHERE dossier = ?1")?;
        let lignes = stmt.query_map([dossier], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    /// Insère ou met à jour un lot de pistes en une seule transaction.
    /// Les compteurs (favori, lectures) sont conservés lors d'une mise à jour.
    pub fn enregistrer_pistes(&self, pistes: &[NouvellePiste]) -> Resultat<()> {
        let mut conn = self.conn();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO pistes (chemin, dossier, titre, artiste, album, artiste_album, annee,
                     numero, disque, genre, duree, pochette, couleur, modifie_le, ajoute_le)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
                 ON CONFLICT(chemin) DO UPDATE SET
                     dossier = excluded.dossier, titre = excluded.titre,
                     artiste = excluded.artiste, album = excluded.album,
                     artiste_album = excluded.artiste_album, annee = excluded.annee,
                     numero = excluded.numero, disque = excluded.disque,
                     genre = excluded.genre, duree = excluded.duree,
                     pochette = excluded.pochette, couleur = excluded.couleur,
                     modifie_le = excluded.modifie_le",
            )?;
            let ajoute_le = maintenant();
            for p in pistes {
                stmt.execute(params![
                    p.chemin,
                    p.dossier,
                    p.titre,
                    p.artiste,
                    p.album,
                    p.artiste_album,
                    p.annee,
                    p.numero,
                    p.disque,
                    p.genre,
                    p.duree,
                    p.pochette,
                    p.couleur,
                    p.modifie_le,
                    ajoute_le
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn supprimer_chemins(&self, chemins: &[String]) -> Resultat<()> {
        let mut conn = self.conn();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare("DELETE FROM pistes WHERE chemin = ?1")?;
            for c in chemins {
                stmt.execute([c])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn basculer_favori(&self, id: i64) -> Resultat<bool> {
        let conn = self.conn();
        conn.execute("UPDATE pistes SET favori = 1 - favori WHERE id = ?1", [id])?;
        let favori: i64 = conn.query_row("SELECT favori FROM pistes WHERE id = ?1", [id], |r| {
            r.get(0)
        })?;
        Ok(favori != 0)
    }

    pub fn noter(&self, ids: &[i64], note: i64) -> Resultat<()> {
        let mut conn = self.conn();
        let tx = conn.transaction()?;
        {
            let mut stmt = tx.prepare("UPDATE pistes SET note = ?2 WHERE id = ?1")?;
            for id in ids {
                stmt.execute(params![id, note.clamp(0, 5)])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn compter_lecture(&self, id: i64) -> Resultat<()> {
        let mut conn = self.conn();
        let date = maintenant();
        let tx = conn.transaction()?;
        let connue = tx.execute(
            "UPDATE pistes SET lectures = lectures + 1, derniere_lecture = ?2 WHERE id = ?1",
            params![id, date],
        )?;
        if connue > 0 {
            tx.execute(
                "INSERT INTO ecoutes (piste_id, date) VALUES (?1, ?2)",
                params![id, date],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Écoutes depuis une date, de la plus récente à la plus ancienne.
    pub fn ecoutes(&self, depuis: i64) -> Resultat<Vec<Ecoute>> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT piste_id, date FROM ecoutes WHERE date >= ?1 ORDER BY date DESC, id DESC",
        )?;
        let lignes = stmt.query_map([depuis], |r| {
            Ok(Ecoute {
                piste_id: r.get(0)?,
                date: r.get(1)?,
            })
        })?;
        Ok(lignes.collect::<Result<_, _>>()?)
    }

    /// Dossier de la bibliothèque auquel appartient un titre.
    pub fn dossier_de(&self, id: i64) -> Resultat<String> {
        Ok(self
            .conn()
            .query_row("SELECT dossier FROM pistes WHERE id = ?1", [id], |r| {
                r.get(0)
            })?)
    }

    // ---- Paroles -----------------------------------------------------------

    pub fn paroles(&self, id: i64) -> Resultat<Option<Paroles>> {
        Ok(self
            .conn()
            .query_row(
                "SELECT synchronisees, texte, source, decalage FROM paroles WHERE piste_id = ?1",
                [id],
                |r| {
                    Ok(Paroles {
                        synchronisees: r.get(0)?,
                        texte: r.get(1)?,
                        origine: "enregistrees".into(),
                        source: r.get(2)?,
                        decalage: r.get(3)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn enregistrer_paroles(
        &self,
        id: i64,
        synchronisees: Option<&str>,
        texte: Option<&str>,
        source: Option<&str>,
        decalage: f64,
    ) -> Resultat<()> {
        self.conn().execute(
            "INSERT OR REPLACE INTO paroles (piste_id, synchronisees, texte, source, decalage)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, synchronisees, texte, source, decalage],
        )?;
        Ok(())
    }

    pub fn supprimer_paroles(&self, id: i64) -> Resultat<()> {
        self.conn()
            .execute("DELETE FROM paroles WHERE piste_id = ?1", [id])?;
        Ok(())
    }

    // ---- Playlists ---------------------------------------------------------

    pub fn playlists(&self) -> Resultat<Vec<Playlist>> {
        let conn = self.conn();
        let mut stmt =
            conn.prepare("SELECT id, nom, cree_le FROM playlists ORDER BY cree_le, id")?;
        let mut playlists: Vec<Playlist> = stmt
            .query_map([], |r| {
                Ok(Playlist {
                    id: r.get(0)?,
                    nom: r.get(1)?,
                    cree_le: r.get(2)?,
                    pistes: Vec::new(),
                })
            })?
            .collect::<Result<_, _>>()?;

        let mut stmt = conn.prepare(
            "SELECT piste_id FROM playlist_pistes WHERE playlist_id = ?1 ORDER BY position",
        )?;
        for p in &mut playlists {
            p.pistes = stmt
                .query_map([p.id], |r| r.get(0))?
                .collect::<Result<_, _>>()?;
        }
        Ok(playlists)
    }

    pub fn creer_playlist(&self, nom: &str) -> Resultat<Playlist> {
        let conn = self.conn();
        let cree_le = maintenant();
        conn.execute(
            "INSERT INTO playlists (nom, cree_le) VALUES (?1, ?2)",
            params![nom, cree_le],
        )?;
        Ok(Playlist {
            id: conn.last_insert_rowid(),
            nom: nom.to_string(),
            cree_le,
            pistes: Vec::new(),
        })
    }

    pub fn renommer_playlist(&self, id: i64, nom: &str) -> Resultat<()> {
        self.conn().execute(
            "UPDATE playlists SET nom = ?2 WHERE id = ?1",
            params![id, nom],
        )?;
        Ok(())
    }

    pub fn supprimer_playlist(&self, id: i64) -> Resultat<()> {
        self.conn()
            .execute("DELETE FROM playlists WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Remplace entièrement le contenu d'une playlist (ajout, retrait, réordonnancement).
    pub fn definir_pistes_playlist(&self, id: i64, pistes: &[i64]) -> Resultat<()> {
        let mut conn = self.conn();
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM playlist_pistes WHERE playlist_id = ?1", [id])?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO playlist_pistes (playlist_id, piste_id, position) VALUES (?1, ?2, ?3)",
            )?;
            for (position, piste) in pistes.iter().enumerate() {
                stmt.execute(params![id, piste, position as i64])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piste(chemin: &str) -> NouvellePiste {
        NouvellePiste {
            chemin: chemin.into(),
            dossier: "/musique".into(),
            titre: "Titre".into(),
            artiste: "Artiste".into(),
            album: "Album".into(),
            artiste_album: "Artiste".into(),
            annee: Some(2024),
            numero: Some(1),
            disque: None,
            genre: None,
            duree: 180.0,
            pochette: None,
            couleur: None,
            modifie_le: 1,
        }
    }

    #[test]
    fn enregistre_et_conserve_les_favoris() {
        let base = Base::en_memoire().unwrap();
        base.enregistrer_pistes(&[piste("/musique/a.flac")])
            .unwrap();
        let id = base.pistes().unwrap()[0].id;
        assert!(base.basculer_favori(id).unwrap());
        base.noter(&[id], 9).unwrap();

        // Une relecture du fichier ne doit pas effacer le favori.
        let mut modifiee = piste("/musique/a.flac");
        modifiee.titre = "Nouveau titre".into();
        base.enregistrer_pistes(&[modifiee]).unwrap();
        let p = base.piste(id).unwrap().unwrap();
        assert_eq!(p.titre, "Nouveau titre");
        assert!(p.favori);
        assert_eq!(p.note, 5);
    }

    #[test]
    fn historique_des_ecoutes() {
        let base = Base::en_memoire().unwrap();
        base.enregistrer_pistes(&[piste("/musique/a.flac")])
            .unwrap();
        let id = base.pistes().unwrap()[0].id;
        base.compter_lecture(id).unwrap();
        base.compter_lecture(id).unwrap();
        // Un titre disparu entre-temps ne doit pas provoquer d'erreur.
        base.compter_lecture(id + 1).unwrap();
        assert_eq!(base.ecoutes(0).unwrap().len(), 2);
        assert!(base.ecoutes(maintenant() + 10).unwrap().is_empty());
        assert_eq!(base.piste(id).unwrap().unwrap().lectures, 2);

        base.supprimer_chemins(&["/musique/a.flac".into()]).unwrap();
        assert!(base.ecoutes(0).unwrap().is_empty());
    }

    #[test]
    fn playlists_ordonnees() {
        let base = Base::en_memoire().unwrap();
        base.enregistrer_pistes(&[piste("/musique/a.flac"), piste("/musique/b.flac")])
            .unwrap();
        let ids: Vec<i64> = base.pistes().unwrap().iter().map(|p| p.id).collect();
        let pl = base.creer_playlist("Soirée").unwrap();
        base.definir_pistes_playlist(pl.id, &[ids[1], ids[0], ids[1]])
            .unwrap();
        let lues = base.playlists().unwrap();
        assert_eq!(lues[0].pistes, vec![ids[1], ids[0], ids[1]]);
    }

    #[test]
    fn retirer_dossier_supprime_ses_pistes_et_les_playlists_suivent() {
        let base = Base::en_memoire().unwrap();
        base.ajouter_dossier("/musique").unwrap();
        base.enregistrer_pistes(&[piste("/musique/a.flac")])
            .unwrap();
        let id = base.pistes().unwrap()[0].id;
        let pl = base.creer_playlist("X").unwrap();
        base.definir_pistes_playlist(pl.id, &[id]).unwrap();

        base.retirer_dossier("/musique").unwrap();
        assert!(base.pistes().unwrap().is_empty());
        assert!(base.playlists().unwrap()[0].pistes.is_empty());
    }
}
