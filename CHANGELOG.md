# Journal des modifications

Toutes les évolutions notables de Sillon sont consignées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le
projet respecte le [versionnage sémantique](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté

- Recette `sillon-bin` pour Arch Linux (`paquets/aur/`).

## [0.2.0] - 2026-11-30

### Ajouté

- Note de 1 à 5 étoiles et lecture aléatoire limitée à une plage de notes.
- Générateur de playlist aléatoire (nombre de titres et plage de notes).
- Bande de paroles au-dessus de la barre de lecture (touche B).
- Lecture du son des vidéos, avec jaquette tirée de la vidéo.
- Lecture des fichiers Opus (avec ffmpeg).
- Artiste et titre déduits du nom « Artiste - Titre » en l'absence de métadonnées.
- Paroles synchronisées, depuis un fichier `.lrc` ou les métadonnées.
- Recherche de paroles en ligne avec score de correspondance, aperçu, décalage,
  export `.lrc` et intégration dans le fichier audio.
- Visualiseur de spectre en temps réel et disque vinyle animé.
- Bannière d'accueil.

### Modifié

- Les paroles choisies en ligne sont directement intégrées au fichier audio.
- Animations de pages, de fenêtres et de boutons ; fenêtre réduite mieux gérée.
- Analyse de la bibliothèque parallélisée, titres affichés au fur et à mesure.
- Interface refondue : fond d'ambiance, panneaux en relief, couleur d'accent
  tirée de la pochette.

### Corrigé

- Les notifications répétées ne s'empilent plus jusqu'en haut de l'écran.
- Noter plusieurs titres après un tri ou une recherche pouvait viser les mauvais.
- Recherche : « jokair » trouve « Jok'Air » ; Ctrl+K redonne le focus au champ.
- Recherche de paroles : second essai pour les titres « Artiste - Titre ».
- Les pochettes ne s'affichaient pas sous Linux (WebKitGTK).
- Les morceaux sans album partageaient tous la même jaquette.
- Pastille blanche parasite autour du bouton lecture des cartes.

## [0.1.0] - 2026-11-30

### Ajouté

- Bibliothèque construite à partir de dossiers locaux, avec analyse incrémentale.
- Lecture des formats MP3, FLAC, OGG Vorbis, M4A (AAC, ALAC), WAV et AIFF.
- Vues accueil, titres, albums, artistes, genres et recherche.
- Playlists (création, renommage, réordonnancement, glisser-déposer).
- Titres likés et compteur d'écoutes.
- File d'attente, lecture aléatoire, répétition et minuterie de sommeil.
- Affichage immersif et couleurs dynamiques tirées des pochettes.
- Touches multimédia (MPRIS sous Linux, contrôles multimédia sous Windows).
- Raccourcis clavier et reprise de la session au lancement.

[Non publié]: https://github.com/CheickOuedraogo/sillon/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/CheickOuedraogo/sillon/releases/tag/v0.2.0
[0.1.0]: https://github.com/CheickOuedraogo/sillon/commit/c01cd84
