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

Tables : `dossiers`, `pistes`, `playlists`, `playlist_pistes`, `paroles`,
`ecoutes` (une ligne par écoute, pour les statistiques et l'historique).
Les favoris et compteurs d'écoutes sont des colonnes de `pistes` et survivent
aux réanalyses (l'upsert ne les écrase pas).

### `scanner.rs` — analyse des dossiers

1. Parcourt les dossiers enregistrés (`walkdir`) et compare la date de
   modification de chaque fichier à celle connue en base.
2. Supprime les pistes dont le fichier a disparu, sauf si plus aucun fichier du
   dossier n'est visible : c'est le signe d'un disque débranché, et supprimer
   ferait perdre notes, likes et playlists.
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

Chaque piste chargée a son propre `Player`. Avec le **fondu enchaîné**,
`lecteur:fin` est émis quelques secondes avant la fin réelle : l'interface charge
la piste suivante comme d'habitude, et le moteur fait descendre l'ancienne pendant
que la nouvelle monte.

### `egaliseur.rs` et `volume.rs` — traitement du son

La source traverse une cascade de 10 filtres en cloche, dont les réglages peuvent
changer pendant la lecture. Le niveau général est abaissé du gain le plus fort
pour ne pas saturer.

Le volume homogène vise -14 LUFS. Le gain vient des métadonnées ReplayGain, sinon
d'une mesure sur 8 extraits de 2 s (filtre K de la norme BS.1770), gardée en
mémoire jusqu'à la fermeture.

### `etiquettes.rs` et `m3u.rs`

Écriture des métadonnées (sur une copie, qui remplace l'original en cas de succès)
et conversion des playlists M3U. À l'import, un morceau introuvable par son chemin
est cherché par son nom de fichier, s'il est unique.

### `media.rs` — intégration système

`souvlaki` expose Sillon via MPRIS (Linux) et les System Media Transport
Controls (Windows). `MediaControls` n'étant pas `Send` partout, il vit dans un
`thread_local!` du thread principal ; les mises à jour y sont envoyées par
`run_on_main_thread`.

### `ffmpeg.rs` — vidéos et formats supplémentaires

ffmpeg est un programme externe facultatif. `ffprobe` lit les métadonnées des
conteneurs que `lofty` ne connaît pas, `ffmpeg` produit la jaquette d'une vidéo
et, à la lecture, extrait le son en FLAC dans `cache/audio/` (20 fichiers au
plus). Les entrées sont limitées au protocole `file`.

Les jaquettes en cache sont nommées d'après le contenu de l'image.

### `paroles.rs` — paroles

Priorité de lecture : paroles enregistrées dans Sillon (table `paroles`), puis
fichier `.lrc` voisin, puis métadonnées. La recherche en ligne interroge LRCLIB,
puis lyrics.ovh si aucun texte n'est trouvé.

Score de correspondance (0 à 100) : 50 % proximité de durée (pleine jusqu'à 2 s
d'écart, nulle à 20 s), 25 % titre, 15 % artiste, 10 % synchronisation. Il est
divisé par deux si les paroles continuent après la fin du morceau.

L'intégration passe par `etiquettes.rs`.

### `spectre.rs` — visualiseur

La source audio est enveloppée pour recopier les derniers échantillons ; 48
bandes sont calculées (Goertzel) et émises par `lecteur:spectre`.

## L'interface

| Fichier | Rôle |
| --- | --- |
| `lib/api.ts` | Enveloppes typées de toutes les commandes et évènements. |
| `lib/bibliotheque.svelte.ts` | Pistes, albums et artistes dérivés, playlists, dossiers. |
| `lib/lecteur.svelte.ts` | File d'attente, transport, aléatoire, répétition, minuterie, session. |
| `lib/reglages.svelte.ts` | Son, enchaînement et couleur ; transmis au moteur à chaque changement. |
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
| `basculer_favori`, `noter` | Like et note sur 5. |
| `compter_lecture`, `lister_ecoutes` | Historique ; l'interface décide quand un titre compte comme écouté. |
| `modifier_etiquettes`, `afficher_dans_dossier` | Métadonnées et accès au fichier. |
| `creer_playlist`, `renommer_playlist`, `supprimer_playlist`, `definir_pistes_playlist`, `exporter_playlist`, `importer_playlist` | Playlists. |
| `paroles_locales`, `chercher_paroles`, `enregistrer_paroles`, `supprimer_paroles`, `decaler_paroles`, `exporter_paroles`, `integrer_paroles` | Paroles. |
| `lire`, `pause`, `reprendre`, `chercher`, `regler_volume`, `regler_son`, `arreter`, `etat_lecteur` | Lecture. |

| Évènement | Contenu |
| --- | --- |
| `lecteur:etat` | `{ pisteId, position, duree, enLecture }` |
| `lecteur:fin` | id de la piste terminée, ou sur le point de l'être avec le fondu |
| `lecteur:erreur` | message |
| `lecteur:spectre` | 48 niveaux entre 0 et 1 |
| `media:commande` | `lecture`, `pause`, `basculer`, `suivant`, `precedent`, `arret`, `position:<s>` |
| `bibliotheque:progression` | `{ traites, total, termine }` |
| `bibliotheque:terminee` | bilan `{ ajoutees, misesAJour, supprimees, erreurs, indisponibles }` |
