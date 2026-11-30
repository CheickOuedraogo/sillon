# Architecture

Sillon est une application [Tauri 2](https://v2.tauri.app) : un cœur en Rust
qui accède au disque et à la carte son, et une interface web (Svelte 5 +
TypeScript) affichée par la WebView du système (WebKitGTK sous Linux,
WebView2 sous Windows).

```
┌──────────────────────── Interface (src/) ────────────────────────┐
│  Vues Svelte ── stores ($state) ── api.ts (invoke / listen)      │
│                  │                                               │
│   bibliotheque   │  lecteur : file d'attente, aléatoire,         │
│   (pistes,       │  répétition, minuterie, session               │
│   albums...)     │                                               │
└──────────────────┼───────────────────────────────────────────────┘
          commandes│▲ évènements
┌──────────────────▼┴────── Cœur Rust (src-tauri/) ────────────────┐
│ commandes.rs ─┬─ db.rs ......... SQLite (bibliotheque.db)        │
│               ├─ scanner.rs .... walkdir + lofty + image         │
│               ├─ lecteur.rs .... thread audio rodio/symphonia    │
│               └─ media.rs ...... MPRIS / SMTC (souvlaki)         │
└──────────────────────────────────────────────────────────────────┘
```

## Répartition des responsabilités

| Côté | Rôle |
| --- | --- |
| Rust | Lire le disque, décoder et jouer l'audio, persister la bibliothèque, dialoguer avec le système (touches multimédia). |
| Interface | Tout ce qui est logique d'écoute : quelle piste vient ensuite, mélange, répétition, file, minuterie, navigation. |

Le moteur audio ne connaît qu'**une piste à la fois**. Quand elle se termine, il
émet `lecteur:fin` et l'interface décide de la suite. Ce choix garde le moteur
simple et toute la logique de file testable en TypeScript.

## Le cœur Rust

### `db.rs` — bibliothèque

Base SQLite unique (`bibliotheque.db`), en mode WAL. Le schéma est versionné
par `PRAGMA user_version` : pour faire évoluer la base, **ajouter** une entrée
au tableau `MIGRATIONS` (ne jamais modifier une migration existante).

Tables : `dossiers`, `pistes`, `playlists`, `playlist_pistes`.
Les favoris et compteurs d'écoutes sont des colonnes de `pistes` et survivent
aux réanalyses (l'upsert ne les écrase pas).

### `scanner.rs` — analyse des dossiers

1. Parcourt les dossiers enregistrés (`walkdir`) et compare la date de
   modification de chaque fichier à celle connue en base.
2. Supprime les pistes dont le fichier a disparu.
3. Lit les métadonnées des fichiers nouveaux ou modifiés (`lofty`), par lots
   de 200 dans une transaction.
4. Extrait une pochette par album (image intégrée, sinon `cover.jpg`,
   `folder.png`…), la réduit à 600 px dans le cache et calcule sa **couleur
   dominante**, utilisée pour teinter l'interface.

Le scan tourne dans un thread dédié et publie sa progression par évènement.

### `lecteur.rs` — moteur audio

Un thread `sillon-audio` possède la sortie audio (`rodio`, décodage
`symphonia`). Il reçoit des commandes par canal (`Charger`, `Pause`,
`Chercher`, `Volume`…) et publie l'état toutes les 250 ms. La sortie n'est
ouverte qu'à la première lecture : l'application démarre même sans carte son.

Le volume suit une courbe quadratique, plus proche de la perception humaine.

### `media.rs` — intégration système

`souvlaki` expose Sillon via MPRIS (Linux) et les System Media Transport
Controls (Windows). `MediaControls` n'étant pas `Send` partout, il vit dans un
`thread_local!` du thread principal ; les mises à jour y sont envoyées par
`run_on_main_thread`.

## L'interface

| Fichier | Rôle |
| --- | --- |
| `lib/api.ts` | Enveloppes typées de toutes les commandes et évènements. |
| `lib/bibliotheque.svelte.ts` | Pistes, albums et artistes dérivés, playlists, dossiers. |
| `lib/lecteur.svelte.ts` | File d'attente, transport, aléatoire, répétition, minuterie, session. |
| `lib/navigation.svelte.ts` | Vue courante et historique précédent / suivant. |
| `lib/outils.ts` | Fonctions pures (formatage, regroupement, recherche, mélange), testées. |
| `lib/composants/` | Briques visuelles réutilisables. |
| `lib/vues/` | Une page par type de vue. |

Les albums et artistes sont **dérivés en mémoire** à partir de la liste des
pistes : une seule requête au démarrage, puis tout est instantané. La liste des
titres est **virtualisée** (seules les lignes visibles sont rendues) pour
rester fluide avec des dizaines de milliers de morceaux.

Les pochettes sont servies par le protocole `asset:` de Tauri, limité au
dossier de cache des pochettes (`tauri.conf.json` → `assetProtocol.scope`).

## Commandes et évènements

| Commande | Effet |
| --- | --- |
| `lister_pistes`, `lister_dossiers`, `lister_playlists` | Lecture de la bibliothèque. |
| `ajouter_dossier`, `retirer_dossier`, `scanner_bibliotheque` | Gestion des sources. |
| `basculer_favori` | Like / unlike. |
| `creer_playlist`, `renommer_playlist`, `supprimer_playlist`, `definir_pistes_playlist` | Playlists. |
| `lire`, `pause`, `reprendre`, `chercher`, `regler_volume`, `arreter`, `etat_lecteur` | Lecture. |

| Évènement | Contenu |
| --- | --- |
| `lecteur:etat` | `{ pisteId, position, duree, enLecture }` |
| `lecteur:fin` | id de la piste terminée |
| `lecteur:erreur` | message |
| `media:commande` | `lecture`, `pause`, `basculer`, `suivant`, `precedent`, `arret`, `position:<s>` |
| `bibliotheque:progression` | `{ traites, total, termine }` |
| `bibliotheque:terminee` | bilan `{ ajoutees, misesAJour, supprimees, erreurs }` |
