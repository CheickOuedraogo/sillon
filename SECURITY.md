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

Sillon fonctionne hors ligne et ne lit que les dossiers choisis par
l'utilisateur. L'interface n'a accès qu'aux commandes déclarées dans
`src-tauri/capabilities/` et le protocole `asset:` est limité au cache des pochettes.
