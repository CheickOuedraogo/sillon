# Guide de développement

## Mise en route

```sh
pnpm install
pnpm tauri dev
```

Le premier lancement compile toutes les dépendances Rust (plusieurs minutes) ;
les suivants sont rapides.

## Commandes utiles

| Commande | Rôle |
| --- | --- |
| `pnpm tauri dev` | Application en développement, rechargement à chaud de l'interface. |
| `pnpm tauri build` | Paquets de production (`src-tauri/target/release/bundle/`). |
| `pnpm check` | Vérification des types TypeScript et Svelte. |
| `pnpm test` | Tests unitaires de l'interface (Vitest). |
| `cargo test` | Tests du cœur Rust (depuis `src-tauri/`). |
| `cargo clippy --all-targets -- -D warnings` | Analyse statique Rust. |
| `cargo fmt` | Formatage Rust. |

La CI exécute tout cela sur Linux et Windows à chaque pull request.

## Arborescence

```
sillon/
├── src/                    Interface Svelte
│   ├── App.svelte          Mise en page générale
│   ├── lib/
│   │   ├── composants/     Briques visuelles
│   │   ├── vues/           Pages
│   │   └── *.svelte.ts     États réactifs (stores)
│   └── styles/global.css   Thème
├── src-tauri/              Cœur Rust
│   ├── src/
│   ├── capabilities/       Permissions accordées à l'interface
│   ├── icons/              Icônes générées (ne pas modifier à la main)
│   └── tauri.conf.json
├── ressources/icone.svg    Source de l'icône
└── docs/
```

## Conventions

- **Tout est en français** : code, commentaires, messages de commit, documentation.
  Les noms suivent ce qu'ils désignent (`piste`, `lecteur`, `pochette`…).
- Rust : `cargo fmt` et zéro avertissement `clippy`.
- TypeScript : mode strict, `pnpm check` sans erreur.
- Les fonctions sans effet de bord vont dans `src/lib/outils.ts` et sont testées.
- Une commande Tauri par action, renvoyant `Resultat<T>` ; les erreurs
  arrivent dans l'interface sous forme de texte lisible.

### Messages de commit

Format [Conventional Commits](https://www.conventionalcommits.org/fr/), en français :

```
feat(lecteur): ajoute la minuterie de sommeil
fix(scanner): ignore les fichiers cachés
docs: précise les dépendances Fedora
```

Types : `feat`, `fix`, `perf`, `refactor`, `style`, `test`, `docs`, `build`, `ci`, `chore`.

## Faire évoluer la base de données

Ajouter une nouvelle chaîne SQL **à la fin** de `MIGRATIONS` dans
`src-tauri/src/db.rs`. Elle s'appliquera une fois chez chaque utilisateur.
Ne jamais modifier une migration déjà publiée.

## Régénérer les icônes

```sh
pnpm tauri icon ressources/icone.svg
rm -rf src-tauri/icons/android src-tauri/icons/ios
```

## Publier une version

1. Mettre à jour la version dans `package.json`, `src-tauri/Cargo.toml` et
   `src-tauri/tauri.conf.json`.
2. Compléter `CHANGELOG.md`.
3. Créer et pousser un tag : `git tag v0.2.0 && git push origin v0.2.0`.
4. Le workflow *Publication* construit les paquets Linux et Windows et crée
   un brouillon de release sur GitHub, à relire puis publier.

## Déboguer

- Images : toute balise `<img>` pointant vers une URL `asset:` doit porter
  `crossorigin="anonymous"`, sinon WebKitGTK la bloque. Éviter pour la même
  raison les `background-image` CSS vers ces URL.

- Interface : clic droit est désactivé dans l'application, mais l'inspecteur
  web reste accessible en développement avec `Ctrl+Maj+I`.
- Rust : les messages préfixés `[sillon]` apparaissent dans le terminal qui a
  lancé `pnpm tauri dev`.
- Sous Wayland, si la fenêtre reste blanche, essayer
  `WEBKIT_DISABLE_DMABUF_RENDERER=1 pnpm tauri dev`.
