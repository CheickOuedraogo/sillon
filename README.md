<div align="center">

<img src="ressources/icone.svg" width="112" alt="Logo de Sillon" />

# Sillon

**Ta musique, chez toi.**
Un lecteur de musique local, rapide et élégant, pour Linux et Windows.

[![CI](https://github.com/CheickOuedraogo/sillon/actions/workflows/ci.yml/badge.svg)](https://github.com/CheickOuedraogo/sillon/actions/workflows/ci.yml)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-orange.svg)](LICENSE)
![Plateformes](https://img.shields.io/badge/plateformes-Linux%20%7C%20Windows-informational)

<img src="docs/captures/accueil.png" alt="Page d'accueil de Sillon" />

</div>

---

Sillon lit les fichiers audio de ton ordinateur avec une interface moderne et
inspirée des grands services de streaming, sans compte ni publicité. La lecture
fonctionne entièrement hors ligne. Tes fichiers ne sont modifiés que lorsque tu
intègres des paroles ou modifies leurs informations.

## Aperçu

| Bibliothèque et bande de paroles | Paroles synchronisées |
| --- | --- |
| ![Liste des titres](docs/captures/titres.png) | ![Paroles](docs/captures/paroles.png) |
| **Affichage immersif** | **Playlist aléatoire** |
| ![Affichage immersif](docs/captures/immersif.png) | ![Générateur de playlist](docs/captures/playlist.png) |
| **Mes écoutes** | **Égaliseur et réglages du son** |
| ![Statistiques d'écoute](docs/captures/ecoutes.png) | ![Égaliseur](docs/captures/son.png) |

*Captures réalisées avec une bibliothèque de démonstration fictive.*

## Fonctionnalités

- **Bibliothèque automatique** : choisis un ou plusieurs dossiers, Sillon lit
  les métadonnées (titre, artiste, album, année, genre, numéro de piste) et les
  pochettes intégrées ou `cover.jpg`. Les analyses suivantes sont incrémentales.
- **Navigation complète** : accueil personnalisé, tous les titres, albums,
  artistes (discographie, titres populaires, apparitions), genres.
- **Recherche instantanée**, insensible aux accents et à la casse.
- **Playlists** : création, renommage, réordonnancement par glisser-déposer,
  ajout par clic droit ou en glissant un titre sur la playlist, import et export M3U.
- **Listes pratiques** : filtre instantané, tri par colonne, sélection multiple
  et navigation au clavier.
- **Titres likés** et mix automatiques : préférés, en boucle, nouveautés, oubliés.
- **Mes écoutes** : temps d'écoute, artistes, albums et titres favoris par période,
  et historique complet. Tout reste sur ta machine.
- **Modification des informations** (titre, artiste, album, genre, année…) d'un
  ou plusieurs morceaux à la fois.
- **Notes sur 5 étoiles** et lecture aléatoire entre une note minimale et maximale.
- **Playlist aléatoire** générée en un clic, enregistrée et lue aussitôt.
- **Égaliseur** à 10 bandes avec présélections, **fondu enchaîné** et **volume
  homogène** d'un titre à l'autre.
- **Radio d'un titre** et **lecture continue** : enchaînent des morceaux proches.
- **File d'attente** : lire ensuite, ajouter à la file, réordonner, retirer,
  enregistrer comme playlist.
- **Lecture aléatoire** et **répétition** (tout / un titre).
- **Minuterie de sommeil** (15 min à 1 h, ou à la fin du titre).
- **Affichage immersif** plein écran : pochette, disque vinyle qui tourne et spectre.
- **Visualiseur** en temps réel, calculé sur le son réellement joué.
- **Paroles** synchronisées façon karaoké (clic sur une ligne pour y aller),
  lues depuis un fichier `.lrc` ou les métadonnées.
- **Bande de paroles** visible sur toutes les pages, même en fenêtre réduite.
- **Recherche de paroles en ligne** à la demande ([LRCLIB](https://lrclib.net),
  puis [lyrics.ovh](https://lyrics.ovh)), avec un score de correspondance basé
  sur la durée, le titre et l'artiste. Les paroles choisies sont intégrées au
  fichier audio ; réglage du décalage et export `.lrc`.
- **Couleurs dynamiques** : l'interface se teinte selon la pochette.
- **Touches multimédia** et intégration système : MPRIS sous Linux
  (GNOME, KDE, `playerctl`, barres Waybar…), contrôles multimédia de Windows.
- **Raccourcis clavier** pour tout (voir *Réglages* dans l'application).
- **Reprise de session** : la file, le titre et la position sont restaurés au lancement.

**Formats pris en charge** : MP3, FLAC, OGG Vorbis, Opus, M4A (AAC et ALAC), WAV, AIFF.

**Vidéos** (MP4, M4V, MKV, WebM, MOV, AVI) : seul le son est joué, jamais
l'image animée. La jaquette est, dans l'ordre : l'image intégrée au fichier,
une image de même nom (`clip.jpg` à côté de `clip.mp4`), une image tirée de la
vidéo, puis celle du dossier. Les vidéos sans son sont ignorées.

### ffmpeg

Les vidéos et les fichiers Opus nécessitent [ffmpeg](https://ffmpeg.org)
(`ffmpeg` et `ffprobe` accessibles dans le `PATH`). Sans lui, les vidéos sont
ignorées et tout le reste fonctionne.

```sh
sudo pacman -S ffmpeg      # Arch
sudo apt install ffmpeg    # Debian, Ubuntu
winget install ffmpeg      # Windows
```

## Installation

Les paquets sont publiés dans les [Releases](https://github.com/CheickOuedraogo/sillon/releases) :

| Système | Paquet |
| --- | --- |
| Debian, Ubuntu, Mint | `.deb` |
| Fedora, openSUSE | `.rpm` |
| Toutes distributions | `.AppImage` |
| Windows 10 / 11 | installeur `.exe` (NSIS) ou `.msi` |

Sous Arch Linux, la recette `sillon-bin` du dépôt construit et installe le
paquet à partir de la release (elle n'est pas encore sur l'AUR) :

```sh
sudo pacman -S --needed base-devel git
git clone https://github.com/CheickOuedraogo/sillon.git
cd sillon/paquets/aur
makepkg -si
```

Les installeurs ne sont pas signés : sous Windows, SmartScreen peut afficher un
avertissement (« Informations complémentaires » → « Exécuter quand même »).

## Premiers pas

1. Lance Sillon et choisis le dossier qui contient ta musique.
2. L'analyse démarre ; les titres apparaissent au fur et à mesure.
3. Double-clique sur un titre pour l'écouter. Le clic droit donne accès à la file
   d'attente, aux playlists et à la note.

## Raccourcis clavier

| Touche | Action |
| --- | --- |
| `Espace` | Lecture / pause |
| `Ctrl` + `→` / `←` | Titre suivant / précédent |
| `→` / `←` | Avancer / reculer de 5 s |
| `↑` / `↓` | Volume |
| `M` | Couper le son |
| `S` | Lecture aléatoire |
| `R` | Mode de répétition |
| `L` | Liker le titre en cours |
| `Q` | File d'attente |
| `F` | Affichage immersif |
| `P` | Paroles |
| `B` | Bande de paroles |
| `E` | Égaliseur et son |
| `Ctrl` + `K` | Rechercher |
| `Ctrl` + `F` | Filtrer la liste affichée |
| `Alt` + `←` / `→` | Page précédente / suivante |
| `?` | Aide des raccourcis |

Dans une liste de titres : `↑` / `↓` pour se déplacer, `Maj` pour étendre la
sélection, `Ctrl` + `A` pour tout sélectionner, `Entrée` pour lire et `Suppr`
pour retirer de la playlist.

## Compiler depuis les sources

### Prérequis

- [Rust](https://rustup.rs) 1.90 ou plus récent
- [Node.js](https://nodejs.org) 22.13+ et [pnpm](https://pnpm.io) 11
- Les dépendances système de Tauri :

**Arch Linux**

```sh
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl \
  appmenu-gtk-module libappindicator-gtk3 librsvg alsa-lib
```

**Debian / Ubuntu**

```sh
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev libasound2-dev
```

**Fedora**

```sh
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel alsa-lib-devel
```

**Windows** : [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
(charge de travail « Développement desktop en C++ ») et WebView2 (déjà présent sous Windows 11).

### Lancer et construire

```sh
pnpm install
pnpm tauri dev      # mode développement avec rechargement à chaud
pnpm tauri build    # paquets de production dans src-tauri/target/release/bundle/
```

## Documentation

- [Architecture](docs/architecture.md) : comment les morceaux s'emboîtent
- [Guide de développement](docs/developpement.md) : outils, tests, conventions
- [Contribuer](CONTRIBUTING.md)
- [Journal des modifications](CHANGELOG.md)

## Vie privée

Sillon n'accède à internet que lorsque tu cliques sur « Chercher les paroles ».
Le titre et l'artiste sont alors envoyés à LRCLIB et, en secours, à lyrics.ovh.
Aucune autre donnée ne quitte ta machine. Les paroles restent la propriété de
leurs auteurs : elles sont destinées à un usage personnel.

## Où sont mes données ?

Sillon ne touche à ta musique que sur demande : export `.lrc`, intégration des
paroles que tu télécharges et modification des informations. Il conserve :

| Donnée | Linux | Windows |
| --- | --- | --- |
| Bibliothèque (SQLite) | `~/.local/share/fr.sillon.lecteur/` | `%APPDATA%\fr.sillon.lecteur\` |
| Pochettes en cache | `~/.cache/fr.sillon.lecteur/pochettes/` | `%LOCALAPPDATA%\fr.sillon.lecteur\pochettes\` |

Supprimer ces dossiers réinitialise complètement l'application.

## Licence

Distribué sous licence [MIT](LICENSE).
