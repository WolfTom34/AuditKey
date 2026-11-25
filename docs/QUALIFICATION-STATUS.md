# AAK — Statut de qualification (23 novembre 2026, runbook OD-4 ajouté le 25 novembre 2026)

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

## 6. Runbook de préparation OD-4 (sans résultat de qualification)

Cette section prépare l'exécution ; elle ne remplace aucune campagne et ne produit aucun `PASS`.
Les preuves restent hors du dépôt (volume de campagne dédié, horodaté et haché).

### 6.1 Configuration cible à figer

| Élément | Valeur attendue |
|---|---|
| macOS | 27.2 (`26B123`), MacBook Pro 14 Mac15,6 / M3 Pro / 18 Go |
| Windows | Windows 11 26H2 Pro x64 `26300.9974`, Dell Pro Tower QCT1250 |
| Chaîne Rust | `rustc --version`, `cargo --version` identiques sur les deux postes |
| UI | Node 22, `npm --prefix src-ui ci --ignore-scripts` |
| Source | `git rev-parse HEAD` + `git status --short` vide |
| Règles/capacités | SHA-256 de `rules/v1/MANIFEST.sha256` et du manifeste de capacités |

### 6.2 Préflight Windows (PowerShell 5.1, non destructif)

```powershell
$ErrorActionPreference = "Stop"
$out = "C:\AAK-QUALIFICATION\$((Get-Date).ToString('yyyyMMdd-HHmmss'))"
New-Item -ItemType Directory -Path $out -Force | Out-Null

# Identité de la configuration (à consigner, jamais inventée).
[System.Environment]::OSVersion.Version.ToString() | Tee-Object "$out\os-version.txt"
(Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').DisplayVersion |
  Tee-Object "$out\os-display-version.txt"
(Get-CimInstance Win32_ComputerSystem).Model | Tee-Object "$out\hardware-model.txt"
(Get-CimInstance Win32_Processor).Name | Tee-Object "$out\cpu.txt"
rustc --version | Tee-Object "$out\rustc.txt"
cargo --version | Tee-Object "$out\cargo.txt"
node --version | Tee-Object "$out\node.txt"
npm --version | Tee-Object "$out\npm.txt"
git rev-parse HEAD | Tee-Object "$out\head.txt"
git status --short | Tee-Object "$out\git-status.txt"

# Gate de développement (Git Bash requis) : ne remplace pas une campagne.
bash ./scripts/check-all.sh 2>&1 | Tee-Object "$out\check-all.log"
Get-FileHash .\reports\v1\acceptance\baseline-v1-limitee.txt -Algorithm SHA256 |
  Format-List | Tee-Object "$out\baseline.sha256.txt"

# Preuve reparse point (symlink fichier) : le marqueur NOT_EXERCISED_PRIVILEGE
# signifie « non exécuté », jamais « PASS ».
cargo test -p aak-adapters-sim windows_file_symlink_writes_are_refused_without_truncating_the_target -- --nocapture 2>&1 |
  Tee-Object "$out\windows-reparse.log"
```

> Sans Git Bash, exécuter `./scripts/check-all.sh` depuis WSL ; le résultat reste un
> gate de développement, jamais un résultat de qualification.

### 6.3 Préflight macOS (non destructif)

```bash
sw_vers
system_profiler SPHardwareDataType | sed -n '1,20p'
rustc --version; cargo --version; node --version; npm --version
git rev-parse HEAD; git status --short
./scripts/check-all.sh
shasum -a 256 reports/v1/acceptance/baseline-v1-limitee.txt
```

### 6.4 Ordre d'exécution des campagnes

1. Geler source, binaires, SBOM, règles et manifeste de capacités ; consigner les SHA-256.
2. Exécuter `C-HOST-MACOS` puis `C-HOST-WINDOWS` (ou l'inverse selon le poste disponible).
3. `C-NETWORK` sur le LAN isolé OD-4 (ER605 WAN down, SPAN sur TL-SG108E port 7).
4. `C-EC` sur le poste Windows de laboratoire, uniquement avec adaptateur qualifié et
   approbation à usage unique ; `REM-03`/`REM-05` restent sans backend.
5. `C-EXPORT`, `C-BACKUP`, `C-CRYPTO`, `C-RETENTION`, `C-OFFLINE`, `C-AUDIT`.
6. Consigner chaque campagne `PASS`/`FAIL`/`BLOCKED`/`N/A`/`NOT_RUN` avec preuve, hash,
   opérateur, date UTC et version de configuration.

### 6.5 Conditions d'arrêt

- Toute différence de build/configuration non déclarée invalide la campagne.
- Tout `UNKNOWN` non réconcilié bloque la campagne suivante.
- Aucun résultat n'est promu `QUALIFIED` sans revue indépendante et rapport signé.
- Le secret d'export et les codes ne doivent jamais apparaître dans les preuves de campagne.
