<div align="center">

<img src="ressources/icone.svg" width="112" alt="Logo de Sillon" />

# Sillon

**Ta musique, chez toi.**
Un lecteur de musique local, rapide et élégant, pour Linux et Windows.

[![CI](https://github.com/OWNER/sillon/actions/workflows/ci.yml/badge.svg)](https://github.com/OWNER/sillon/actions/workflows/ci.yml)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-orange.svg)](LICENSE)
![Plateformes](https://img.shields.io/badge/plateformes-Linux%20%7C%20Windows-informational)

</div>

---

Sillon lit les fichiers audio de ton ordinateur avec une interface moderne et
inspirée des grands services de streaming, sans compte, sans publicité, sans
connexion internet. Tes fichiers ne sont jamais modifiés.

## Fonctionnalités

- **Bibliothèque automatique** : choisis un ou plusieurs dossiers, Sillon lit
  les métadonnées (titre, artiste, album, année, genre, numéro de piste) et les
  pochettes intégrées ou `cover.jpg`. Les analyses suivantes sont incrémentales.
- **Navigation complète** : accueil personnalisé, tous les titres, albums,
  artistes (discographie, titres populaires, apparitions), genres.
- **Recherche instantanée**, insensible aux accents et à la casse.
- **Playlists** : création, renommage, réordonnancement par glisser-déposer,
  ajout par clic droit ou en glissant un titre sur la playlist.
- **Titres likés** et compteur d'écoutes.
- **File d'attente** : lire ensuite, ajouter à la file, réordonner, retirer.
- **Lecture aléatoire** et **répétition** (tout / un titre).
- **Minuterie de sommeil** (15 min à 1 h, ou à la fin du titre).
- **Affichage immersif** plein écran avec pochette floutée animée.
- **Couleurs dynamiques** : l'interface se teinte selon la pochette.
- **Touches multimédia** et intégration système : MPRIS sous Linux
  (GNOME, KDE, `playerctl`, barres Waybar…), contrôles multimédia de Windows.
- **Raccourcis clavier** pour tout (voir *Réglages* dans l'application).
- **Reprise de session** : la file, le titre et la position sont restaurés au lancement.

**Formats pris en charge** : MP3, FLAC, OGG Vorbis, M4A (AAC et ALAC), WAV, AIFF.

## Installation

Les paquets sont publiés dans les [Releases](https://github.com/OWNER/sillon/releases) :

| Système | Paquet |
| --- | --- |
| Debian, Ubuntu, Mint | `.deb` |
| Fedora, openSUSE | `.rpm` |
| Toutes distributions | `.AppImage` |
| Windows 10 / 11 | installeur `.exe` (NSIS) ou `.msi` |

Sous Arch Linux, on peut compiler depuis les sources (voir ci-dessous).

## Compiler depuis les sources

### Prérequis

- [Rust](https://rustup.rs) 1.80 ou plus récent
- [Node.js](https://nodejs.org) 20+ et [pnpm](https://pnpm.io) 9+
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

## Où sont mes données ?

Sillon ne touche jamais à tes fichiers audio. Il conserve :

| Donnée | Linux | Windows |
| --- | --- | --- |
| Bibliothèque (SQLite) | `~/.local/share/fr.sillon.lecteur/` | `%APPDATA%\fr.sillon.lecteur\` |
| Pochettes en cache | `~/.cache/fr.sillon.lecteur/pochettes/` | `%LOCALAPPDATA%\fr.sillon.lecteur\pochettes\` |

Supprimer ces dossiers réinitialise complètement l'application.

## Licence

Distribué sous licence [MIT](LICENSE).
