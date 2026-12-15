# Journal des modifications

Toutes les évolutions notables de Sillon sont consignées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le
projet respecte le [versionnage sémantique](https://semver.org/lang/fr/).

## [Non publié]

## [0.3.0] - 2026-12-15

### Ajouté

- Recette `sillon-bin` pour Arch Linux (`paquets/aur/`).
- Égaliseur à 10 bandes avec présélections (touche E).
- Fondu enchaîné réglable, de 1 à 12 secondes.
- Volume homogène entre les titres, d'après ReplayGain ou une mesure rapide.
- Lecture continue et radio d'un titre : enchaînent des morceaux proches.
- Page « Mes écoutes » : statistiques par période et historique.
- Mix automatiques sur l'accueil : préférés, en boucle, nouveautés, oubliés.
- Modification des informations d'un ou plusieurs titres, écrites dans les fichiers.
- Import et export de playlists M3U ; la file d'attente s'enregistre en playlist.
- Filtre dans les listes (Ctrl+F), tri par colonne et navigation au clavier.
- Retrait de plusieurs titres d'une playlist à la fois, avec annulation.
- « Afficher dans le dossier » et aide des raccourcis (touche ?).
- Couleur d'interface au choix, fixe ou tirée de la pochette.
- Titre de la fenêtre assorti au morceau en cours.

### Modifié

- En lecture aléatoire, la liste qui joue s'affiche dans l'ordre mélangé, le
  titre en cours en haut : on la suit de haut en bas sans ouvrir la file.
  Avec « répéter tout », chaque tour est mélangé à nouveau.
- Mélange intelligent, actif par défaut : les titres bien notés ou likés passent
  plus souvent devant, et deux titres du même artiste ne se suivent plus.
  Mode « album par album » au choix. Réglables dans Son et dans le tirage.
- Un remélange peut être annulé, et le mélange en cours s'enregistre en playlist.
- Tirage aléatoire : section « Plus d'options » (likés, jamais ou déjà écoutés,
  genre, écarter les écoutes du jour) et longueur en durée (30 min, 1 h, 2 h).
- Une écoute n'est comptée qu'après 30 secondes, ou la moitié d'un titre court :
  passer un morceau ne fausse plus les classements.
- La bibliothèque est réanalysée au retour sur la fenêtre.
- Chaque genre a sa propre page, accessible avec précédent et suivant.

### Corrigé

- Un disque externe débranché ne fait plus perdre les titres de son dossier,
  avec leurs notes, likes et playlists.
- Supprimer une playlist depuis la barre latérale demande confirmation.
- Le genre « Rock » n'affiche plus les titres « Pop rock ».
- Le titre en cours n'est plus tronqué dans la barre de lecture en 1280 pixels.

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

[Non publié]: https://github.com/CheickOuedraogo/sillon/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/CheickOuedraogo/sillon/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/CheickOuedraogo/sillon/releases/tag/v0.2.0
[0.1.0]: https://github.com/CheickOuedraogo/sillon/commit/c01cd84
