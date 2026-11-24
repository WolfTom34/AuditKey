# AAK — Statut de qualification (23 novembre 2026)

Objet : constater l'état de la qualification G-08 après la clôture des lots 5 à 8.
**Aucune campagne n'est déclarée `PASS` ou `QUALIFIED`.**

## 1. État global

| Élément | État |
|---|---|
| Plan G-08 | `PREPARED_NOT_EXECUTED` (`reports/v1/acceptance/qualification-plan.toml`) |
| macOS 27.2.1 (`26B131`), Mac15,6 / M3 Pro / 18 Go | `READY` |
| Windows 11 26H2 Pro x64 (`26300.9974`), Dell Pro Tower QCT1250 | `BLOCKED` — compatibilité matérielle `NOT_VERIFIED` |
| Labo OD-4 (LAN isolé, ER605 WAN down, TL-SG108E SPAN 7, NAS Synology, 4 imprimantes) | `PLANNED`, non installé |
| Signataire du rapport | responsable produit (décidé) |
| Campagnes exécutées | **aucune** |
| Capacités `TESTED_ON_IDENTIFIED_CONFIG` | **aucune** |

## 2. Campagnes

| Campagne | Statut |
|---|---|
| `C-HOST-MACOS` | `TO_RUN` |
| `C-HOST-WINDOWS` | `TO_RUN` — bloquée par OD-3 |
| `C-NETWORK` | `TO_RUN` |
| `C-EC` | `PARTIAL` — REM-01/02/04/06 ; REM-03/05 sans backend |
| `C-EXPORT` | `TO_RUN` |
| `C-BACKUP` | `TO_RUN` |
| `C-CRYPTO` | `TO_RUN` |
| `C-RETENTION` | `TO_RUN` |
| `C-OFFLINE` | `TO_RUN` |
| `C-AUDIT` | `TO_RUN` |

## 3. Ce qui a été exécuté dans cet environnement

- `./scripts/check-all.sh` : `check-all=OK` (format, clippy, tests, UI, paquet, capacités,
  littéraux de règles, secrets, audit).
- 417 tests Rust et 107 tests Vitest.
- Harnais F1 en `TEST`/`SIMULATED` sur macOS, avec preuve sur `Clé A`.
- Test du plan G-08 : aucune campagne non exécutée n'est marquée comme réussie.

Ces exécutions sont des **vérifications de développement**, pas des résultats de qualification :
elles ne portent pas sur la configuration OD-3 complète ni sur le labo OD-4.

## 4. Prérequis avant la première campagne

1. Installer et vérifier le labo OD-4 (topologie, snapshots, rollback, preuves horodatées).
2. Fournir et vérifier le build Windows 11 26H2 `26300.9974` sur le matériel cible
   (ou déclarer une autre configuration explicitement).
3. Figer les binaires, SBOM, versions de règles et manifeste de capacités.
4. Exécuter les 10 campagnes, consigner `PASS`/`FAIL`/`BLOCKED`/`N/A`/`NOT_RUN` sans
   masquage, avec hashes SHA-256 et rapport signé.
5. Exécuter F1/F2/F3 et la clôture `COMPLETE`.

## 5. Commandes de préparation (hors qualification)

```bash
./scripts/check-all.sh
./scripts/coverage.sh
cargo test -p aak-collectors-real --test g08_campaign_results
cargo test -p aak-collectors-real --test f2_incident_matrix
```

La qualification reste **bloquée par le matériel et le labo**, pas par le code.
