# D30 — Verrou d’inactivité persistant

Statut : **implémenté**, 11 décembre 2026.
Références : `REVIEW-FINAL-2026-12-10.md`, retour partenaire B-14, plan consolidé Lot 0.1.

## 1. Constat

`supervisor_tick` déclenchait le verrou de 10 minutes en mémoire
(`header.inactivity_locked = 1`) mais ne persistait aucun état au moment du déclenchement. Le
champ existait dans le snapshot, mais le dernier snapshot commité restait à `0` si
l’application était fermée juste après. À la réouverture, la session repartait déverrouillée
et le code auditeur pouvait suffire, alors que le verrou doit exiger le code dirigeant.

## 2. Décision

Un enregistrement dédié `aak/missions/<audit>/session_lock.json` est écrit **avant** que le
superviseur ne retourne `InactivityLocked`.

- En PRODUCTION, il est authentifié par le `K_mac` volume-level avec le domaine
  `AAK-SESSION-LOCK-V1`.
- En TEST, il est écrit en `UNPROTECTED` (`0600`).
- Le fichier contient : `audit_id`, `credential_epoch`, `locked_at_utc_s`, `reason`,
  rôle/epoch/scope interrompu, protection et MAC.
- À l’ouverture, le fichier est relu après le déverrouillage de l’enveloppe volume. Un
  fichier valide verrouille la session et restaure le rôle interrompu. Un fichier illisible,
  étranger ou non authentifié produit `SESSION_LOCK_UNVERIFIED` et verrouille aussi la
  session : il n’est jamais traité comme absent.
- Seul un `UnlockSession` réussi avec le code dirigeant supprime le fichier. Si la
  suppression échoue, la session courante reste déverrouillée mais le prochain démarrage
  redemandera le code dirigeant.
- Le champ `inactivity_locked` du snapshot reste un miroir de compatibilité ; le fichier est
  autoritaire quand il est présent.
- En reprise bootstrap pré-code, le verrou est ignoré (aucun code dirigeant n’existe) ; le
  fichier n’est pas créé dans ce mode.

## 3. Preuves

- `session_lock` : aller-retour production, altération, mauvais `audit_id`, mauvaise clé,
  `UNPROTECTED` refusé en production, suppression idempotente.
- `orchestrator` : verrou déclenché par le superviseur → fermeture → réouverture → toute
  mutation refusée (`SESSION_LOCKED_INACTIVITY`) → code auditeur refusé → code dirigeant
  accepté, rôle auditeur restauré et fichier supprimé.
- `cargo test -p aak-tauri --all-features --lib` : 231 tests OK.
- `cargo clippy --workspace --all-targets --features test-harness -- -D warnings` : OK.

## 4. Limite résiduelle

Un attaquant disposant d’un accès complet au volume peut supprimer le fichier et le snapshot.
Sans ancre externe, cette suppression n’est pas détectable. Le verrou protège contre la
fermeture/le crash et contre un redémarrage normal, pas contre une suppression adversarial
de l’état local.
