# Politique de sécurité

## Versions maintenues

Seule la dernière version publiée reçoit des correctifs de sécurité.

## Signaler une vulnérabilité

Merci de **ne pas** ouvrir d'issue publique. Utilise plutôt
[le signalement privé de GitHub](../../security/advisories/new)
(onglet *Security* → *Report a vulnerability*).

Décris le problème, son impact et les étapes pour le reproduire. Tu recevras
une réponse sous quelques jours ; le correctif sera publié dès que possible,
avec ton nom dans les remerciements si tu le souhaites.

## Périmètre

Sillon ne lit que les dossiers choisis par l'utilisateur. Le seul accès réseau
est la recherche de paroles, déclenchée par l'utilisateur (HTTPS, depuis le cœur
Rust). Un fichier audio n'est modifié que lorsque l'utilisateur
télécharge des paroles ou demande leur intégration. L'interface n'a accès qu'aux commandes déclarées dans
`src-tauri/capabilities/` et le protocole `asset:` est limité au cache des pochettes.
