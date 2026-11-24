# AAK E6 — Backup B réelle limitée TEST v1

Version : 1.0 — 12 novembre 2026
Statut : implémenté et vérifié en `TEST`, non qualifié sur macOS 27.2 / Windows 26H2.

## 1. Périmètre

`Backup B` réelle est limitée aux données de laboratoire `TEST` (OD-12). Le mode est opt-in dans la configuration de mission (`backupBRealTest`) ; la V1 limitée conserve `SIMULATED` par défaut.

Le package contient :

- `report.json`, `report.md`, `report.pdf` ;
- `ciphertext.bin`, `manifest.sig.json`, `descriptor.json` de l'export vérifié ;
- `mission-snapshot.json` (sans secret ni handle ; les justifications libres d'action sont retirées, seul le plan structurel reste).

Aucun code, credential, hash OS, ni secret d'export n'est inclus.

## 2. Manifeste

`BackupManifest` v1 fixe :

- `environment = TEST` ;
- `secret_excluded = true` ;
- `protection_status = NONE_DECLARED` ;
- `point_b_status = DEFERRED` ;
- `restore_check = READBACK_RECONSTRUCTED` ;
- `ruleset_version`, `ruleset_digest`, `report_digest` ;
- une entrée par fichier : nom, SHA-256, taille.

Le package binaire `AAKB1` est déterministe : manifeste JSON, puis fichiers triés par nom. La relecture vérifie l'intégrité SHA-256 et le manifeste.

## 3. Cycle

- Écriture réelle sur `Clé B`, `fsync`, relecture intégrale.
- `Verified` uniquement après relecture et concordance des hashes.
- Interruption → `UNKNOWN` et réconciliation obligatoire.
- Mismatch → `FAILED`, clôture bloquée.
- `Clé B` absente → `PENDING_CLIENT_KEY`.
- `Clé B` identique à `Clé A` → refus.
- Mode réel interdit en `PRODUCTION` (`BACKUP_B_REAL_TEST_ONLY`).

## 4. Preuves

- `backup_manifest_roundtrip` ;
- `backup_excludes_secrets` ;
- `backup_reread_sha256` ;
- `real_backup_package_is_written_to_b_and_committed` ;
- `real_backup_b_test_writes_a_verified_package_and_closes` ;
- `stage8_backup_b_refuses_export_secret_and_distinguishes_failure_from_unknown`.

## 5. Limites

- Le test de restauration réel sur une machine cible reste une campagne G-08 `C-BACKUP`.
- Le point B (protection/récupération matérielle) reste `DEFERRED`.
- Aucune protection cryptographique de `Clé B` n'est revendiquée.
- Aucune qualification macOS 27.2 / Windows 26H2.
