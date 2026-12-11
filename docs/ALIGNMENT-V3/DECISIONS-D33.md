# D33 — Authentification des snapshots avec `K_snapshot`

Statut : **implémenté**, 11 décembre 2026.
Références : plan consolidé Lot 1.2, revue partenaire « sauvegardes d’audit sans
authentification ».

## 1. Constat

Les snapshots de mission étaient protégés par `AAKSNAP1` : magie + SHA-256 du corps. Le
SHA-256 détecte la corruption mais ne prouve pas l’origine : un adversaire avec accès au
volume peut réécrire le corps et recalculer le digest. La revue demandait une authentification
par `K_mac`.

## 2. Décision

Une sous-clé volume dédiée `K_snapshot` est dérivée du `MK_volume` :

```text
K_snapshot = HKDF-SHA256(MK_volume,
                         volume_id ‖ key_a_id ‖ "AAK-VOLUME-V1",
                         info = "AAK-VKSNAPSHOT-V1")
```

Les nouveaux snapshots utilisent `AAKSNAP2` :

```text
"AAKSNAP2" [8]
SHA-256(body) [32]
HMAC-SHA256(K_snapshot, "AAK-SNAPSHOT-MAC-V1" ‖ SHA-256(body) ‖ body) [32]
body
```

- `MountedVolumeAdapter` reçoit `K_snapshot` via `with_snapshot_key`.
- Le store de mission (`new_internal`, `open_existing_internal`) et le rescan du snapshot
  précédent (`projection.rs`) passent la clé volume.
- Un store avec clé refuse `AAKSNAP1` : le downgrade vers l’intégrité seule est rejeté.
- Un store sans clé (TEST) continue à lire/écrire `AAKSNAP1`.
- Un store sans clé refuse `AAKSNAP2` : une MAC ne doit jamais être ignorée.
- Le commit de snapshot conserve `SHA-256(body)` comme digest d’artefact ; la MAC couvre le
  digest et le corps. `snapshot_payload_matches` vérifie aussi la MAC et refuse `AAKSNAP1`
  lorsqu’une clé est présente, y compris dans le chemin de commit/réconciliation.
- Le rescan ne re-vérifie plus la magie sur le corps retourné par `latest_snapshot` ; il
  parse directement le corps déjà authentifié.

## 3. Preuves

- `authenticated_snapshots_round_trip_and_refuse_tampering` : aller-retour `AAKSNAP2`,
  altération du corps refusée, `AAKSNAP1` refusé par un store avec clé.
- `open_existing_refuses_a_legacy_test_snapshot_in_production` : un snapshot TEST non
  authentifié ne peut pas être ouvert comme mission PRODUCTION.
- 237 tests Rust `aak-tauri`, tests adaptateurs et `check-all` OK.

## 4. Limite

La MAC authentifie le contenu du snapshot, pas sa fraîcheur. Une paire
snapshot/commit/sidecar ancienne et valide peut être restaurée par un adversaire disposant
du volume ; sans ancre externe, le rejeu local reste indétectable. Cette limite est la même
que pour la licence et doit être documentée dans l’acceptance.
