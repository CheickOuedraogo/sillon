# Contribuer à Sillon

Merci de vouloir améliorer Sillon ! Toute aide est la bienvenue : rapports de
bugs, idées, traductions de la documentation, code.

## Signaler un bug ou proposer une idée

Ouvre une [issue](../../issues/new/choose) en choisissant le bon modèle.
Pour un bug, indique ton système (distribution, version de Windows), la
version de Sillon et, si possible, les étapes pour le reproduire.

Pour une faille de sécurité, suis plutôt [SECURITY.md](SECURITY.md).

## Proposer une modification

1. Forke le dépôt et crée une branche depuis `main` :
   `git switch -c feat/ma-fonctionnalite`.
2. Installe l'environnement (voir [docs/developpement.md](docs/developpement.md)).
3. Fais tes modifications en respectant les conventions du projet
   (code et commentaires en français, voir le guide de développement).
4. Vérifie que tout passe :
   ```sh
   pnpm check && pnpm test
   cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
   ```
5. Rédige des commits au format [Conventional Commits](https://www.conventionalcommits.org/fr/).
6. Ouvre une pull request en remplissant le modèle. Ajoute une ligne dans la
   section « Non publié » de [CHANGELOG.md](CHANGELOG.md) si le changement est
   visible par les utilisateurs.

Une pull request doit rester concentrée sur un seul sujet : plusieurs petites
PR sont plus faciles à relire qu'une grosse.

## Code de conduite

Ce projet suit le [code de conduite](CODE_OF_CONDUCT.md). En participant, tu
t'engages à le respecter.
