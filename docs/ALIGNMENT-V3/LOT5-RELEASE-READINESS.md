# Lot 5 — PR8 dry-run et matrice des blocages externes

Statut : **NON_ACCEPTANCE** — dry-run exécuté le 11 décembre 2026 (UTC) sur la machine de
travail. Ce document ne vaut ni acceptance C1, ni autorisation de release, ni preuve de
signature.

Candidat Lot 5 : `e6945dc6d5a2c6ce826aa3d4a1f240ef56afb180` sur
`feature/alignement-v3` (dry-run initial sur `f086e3d`, puis correctifs gate, CI Windows
et documentation). La preuve CI de ce candidat est ajoutée par le commit de documentation
suivant.

Machine : Mac15,6, Apple Silicon arm64, 18 Go, macOS 27.2.1 build 26B131.

## 1. Périmètre

Le Lot 5 exécute tout ce qui est vérifiable **sans** les machines de référence, les
certificats et les campagnes destructives :

- build release sans `test-harness` et sans doublures de test ;
- SBOM CycloneDX, checksums et vérification statique du packaging ;
- `check-production --release` fail-closed ;
- pré-état EC macOS en lecture seule ;
- correctif CI Windows pour l'installateur `cargo-audit` ;
- matrice des preuves externes restantes.

Sont **hors exécution** : acceptance C1 macOS/Windows, certificats Apple/Authenticode,
EC `apply` sur machine jetable, LAN isolé/VLAN R20, parcours 3 postes R6 et commande V2
réelle. Aucun de ces éléments n'est simulé ou fabriqué ici.

## 2. Résultats locaux

| Commande | Résultat | Code | Preuve |
|---|---|---:|---|
| `scripts/check-production.sh --dry-run` | `SKELETON_OK` | 0 | `check-production-dry-run.log` |
| `scripts/verify-package.sh` | `packaging=OK` | 0 | `verify-package.log` |
| `scripts/generate-sbom.sh` | `generate-sbom=OK` | 0 | `generate-sbom.log` |
| `scripts/check-release.sh` | `check-release=OK` | 0 | `check-release.log` |
| `scripts/build-release.sh` | bloqué D16 : `qualification/macos.json` absent | 1 | `build-release.log` |
| `scripts/package-release.sh` | bloqué D16 : `qualification/macos.json` absent | 1 | `package-release.log` |
| `scripts/check-production.sh --release` | `RELEASE_BLOCKED` attendu | 1 | `check-production-release.log` |
| `scripts/check-history-secrets.sh` | 224 commits, aucun secret | 0 | `check-history-secrets.log` |
| `scripts/ec-macos-acceptance.sh pre-state` | 11 entrées `PRE_STATE`, aucune mutation | 0 | `ec-pre-state.jsonl` |
| `scripts/check-all.sh` | `check-all=OK` — 765 Rust, 198 UI, 9 helper, 158 capacités, 27 permissions | 0 | `check-all.log` |
| `scripts/c1-preflight.sh` | `c1-preflight=BLOCKED` attendu | 0 | `c1-preflight.log`, `c1-readiness.json` |
| `scripts/r6-preflight.sh` | `r6-preflight=BLOCKED` attendu | 0 | `r6-preflight.log`, `r6-readiness.json` |
| `cargo check`/`clippy --target x86_64-pc-windows-msvc` | OK après correctif Windows | 0 | `windows-target-check.log` |

`check-production.sh --dry-run` échouait avant le Lot 5 : le manifeste est passé en
`manifestVersion: 7` et 158 entrées, alors que le gate exigeait encore `== 2` et 136
entrées. Le gate vérifie désormais `manifestVersion >= 2` et un plancher de 136 entrées ;
`check-capabilities` reste le contrôle de complétude (158 entrées, aucune
`AVAILABLE_VERIFIED` sans preuve).

Après les correctifs Windows, `check-all.sh` a été rejoué sur macOS :
`check-all=OK` (765 Rust, 198 UI, 9 helper), journal
`check-all-after-windows-fix.log`.

## 3. SBOM et binaires de profil release

`artifacts/sbom/` contient :

| Fichier | SHA-256 |
|---|---|
| `rust/aak-release.cdx.json` (CycloneDX 1.5, 364 composants) | `964222ab450e7bcabd73b902c24c41131ba55a825670f1eb516bf11eb5782618` |
| `rust/aak-order-helper.cdx.json` | `30e34dec92d84ca2658758f1a753f5eec879b8bfb3aa736cd904a1ee46e5af1c` |
| `rust/aak-order-keygen.cdx.json` | `533002fc171af273c002ea45c1391052d6e34222de3a6b52862fefd39d95df74` |
| `npm/aak-ui.cdx.json` | `5ca4c1afac36d3516432952060bfe966198adda576717b94f259a8911f2cd0ad` |

Le SBOM `aak-release.cdx.json` ne contient ni `aak-test-doubles` ni `aak-testkit`
(vérifié par le script et par recherche directe). `check-release.sh` a construit :

| Binaire | SHA-256 | Taille |
|---|---|---:|
| `target/release/aak-tauri` | `7bd9afed20677a9385b8c39a2820c7a65f638344d493f150ca81289055b30533` | 14 722 208 o |
| `target/release/aak-verify` | `577da1e3e7964ed850de300191abcaf100507ef14ba949895a9f0eb9728fd079` | 1 544 912 o |

Ces binaires sont des sorties de **profil release** pour vérifier le graphe ; ils ne sont
ni signés, ni notariés, ni copiés dans `artifacts/release/`.

## 4. Preuve fail-closed

`scripts/build-release.sh` et `scripts/package-release.sh` échouent avant toute compilation
release :

```text
FAIL: qualification manifest missing: qualification/macos.json (D16 requires E5 evidence before release)
```

`scripts/check-production.sh --release` refuse la release sur la liste exacte suivante :

```text
check-production: manifest v2 metadata OK (158 entries)
MISSING: artifacts/release/manifest.json
MISSING: artifacts/release/SHA256SUMS
MISSING: artifacts/release/bundles/manifest.json
MISSING: inputs/acceptance/macos-27.2.1.json
MISSING: inputs/acceptance/windows-26h2.json
MISSING: inputs/acceptance/certificates.json
MISSING: inputs/acceptance/signature-proof.json
check-production=RELEASE_BLOCKED
```

Le pré-état EC est en lecture seule : 11 enregistrements `PRE_STATE`, aucun `apply`,
aucune remédiation exécutée sur la machine de travail.

## 5. Matrice des blocages externes

| Preuve | Porte | État | Pourquoi elle manque | Déblocage |
|---|---|---|---|---|
| `qualification/macos.json` | D16, build/package release | **BLOQUÉ** | exige un `apply` EC destructif sur un Mac jetable `Mac15,6` / `26B131` ; interdit sur la machine de travail | exécuter `ec-macos-acceptance.sh pre-state` puis `apply` sur le Mac jetable, agréger le manifeste, `check-ec-qualification.sh` |
| `qualification/windows.json` | D16 Windows | **BLOQUÉ** | aucune machine Windows 11 26H2 `26300.9974` | préparer la machine jetable, exécuter le kit EC Windows, agréger le manifeste |
| `inputs/acceptance/macos-27.2.1.json` | C1 macOS | **BLOQUÉ** | deuxième Mac identique, parcours GUI 3 → 8, couverture ≥ 70 %, export T1.1 | campagne C1 macOS, hasher les preuves, revue |
| `inputs/acceptance/windows-26h2.json` | C1 Windows | **BLOQUÉ** | build Windows 26H2 absente | `acceptance-windows.ps1` sur la machine de référence, puis revue |
| `inputs/acceptance/certificates.json` | signature | **BLOQUÉ** | certificats Apple Developer ID et Authenticode non émis | émettre les certificats, ne consigner que fingerprints et expirations |
| `inputs/acceptance/signature-proof.json` | signature | **BLOQUÉ** | dépend des certificats et de `verify-signatures.sh` | signer/notarier, puis vérifier les binaires et bundles |
| `artifacts/release/{manifest.json,SHA256SUMS,bundles/manifest.json}` | release | **BLOQUÉ** | `build-release.sh` et `package-release.sh` s'arrêtent sur D16 | produire le manifeste EC, puis rebuild `C_rel` et packaging |
| Preuve CI macOS/Windows du candidat V3 | CI release | **VERT** | runs macOS `48900921779` et Windows `48900921686` sur `e6945dc` | preuve enregistrée dans `inputs/acceptance/ci-proof.json` |
| C1/R6 externe | acceptance | **HORS PÉRIMÈTRE** | 3 postes/LAN isolé, VLAN R20, Windows 26H2, commande V2 réelle | campagne R6 dédiée, après C1 |

Les préflights `c1-preflight.sh` et `r6-preflight.sh` (lecture seule) confirment la même
matrice : `c1-readiness=BLOCKED`, `r6-readiness=BLOCKED`, sans accès secret. Les JSON sont
dans `c1-readiness.json` et `r6-readiness.json`.

### CI Windows

Les runs `114d803`, `479fb74`, `c3a62c4` et `f086e3d` échouaient tous à la même étape :
`taiki-e/install-action` ne trouve pas `unzip` sur `windows-latest`. Le workflow installe
désormais `cargo-audit 0.23.0` avec `cargo install --locked --version 0.23.0`, sans
dépendre de l'image du runner.

Le premier run avec ce correctif (`48896843957`, commit `ab45edf`) a ensuite révélé un
échec de compilation Windows latent, masqué jusque-là par l'échec d'installation :
`remediation_macos.rs` référençait `crate::macos_helper`, gated macOS, et
`aak-order-keygen` laissait `path` inutilisé hors Unix. Correctifs :

- stub de refus non-macOS `crates/aak-collectors-real/src/macos_helper_stub.rs` ;
- dépendances `base64`/`getrandom` limitées à macOS ;
- `let _ = path` explicite hors Unix.

La vérification croisée locale `cargo check` et `cargo clippy --workspace --all-targets
--features test-harness --target x86_64-pc-windows-msvc -- -D warnings` passe avec
`llvm-rc` dans le `PATH`. Sur `e6945dc`, le run Windows `48900921686` est **vert**
(45 min, `check-all` + SBOM) et le run macOS `48900921779` est **vert**
(1 h 20, `check-all` + SBOM + couverture).

## 6. Absence de preuve fabriquée

Aucun fichier `inputs/acceptance/macos-27.2.1.json`, `windows-26h2.json`,
`certificates.json` ou `signature-proof.json` n'a été créé. Aucun `qualification/*.json`
n'a été inventé. Aucun `apply` EC, aucune signature, aucun tag de release et aucun merge
vers `main`/`release` n'ont été exécutés. Les seules preuves ajoutées sont les journaux
locaux de commandes réellement exécutées.

## 7. Prochaines actions

1. Exécuter la campagne E5 sur le Mac jetable et produire `qualification/macos.json`.
2. Exécuter la campagne E5 Windows et produire `qualification/windows.json`.
3. Rebuilder `C_rel` : `build-release.sh`, `package-release.sh`.
4. Signer/notarier, puis `verify-signatures.sh --proof inputs/acceptance/signature-proof.json`.
5. Exécuter C1 macOS/Windows et déposer les quatre preuves d'acceptance.
6. CI déjà à jour : macOS `48900921779` et Windows `48900921686` verts sur `e6945dc`.
7. `check-production.sh --release` doit alors passer ; seulement ensuite envisager le
   merge et le tag.

## 8. Preuves locales

Les journaux et hashes sont dans `reports/v1/acceptance/lot5-dry-run/` :
`environment.txt`, `exit-codes.txt`, `check-all.log`, `check-all-after-windows-fix.log`,
`check-production-dry-run.log`,
`verify-package.log`, `generate-sbom.log`, `check-release.log`, `build-release.log`,
`package-release.log`, `check-production-release.log`, `check-history-secrets.log`,
`ec-pre-state.jsonl`, `ec-pre-state.err`, `c1-preflight.log`, `c1-readiness.json`,
`r6-preflight.log`, `r6-readiness.json`, `windows-target-check.log`,
`ci-windows-ab45edf-failure.txt`, `ci-windows-green.txt`, `ci-macos-green.txt`.

## 9. Mise à jour F1/F2/F3 (12–13 décembre 2026)

Statuts F1/F2 alignés sur le code réel :

- `R01` Windows : `UNAVAILABLE:13` → `IMPLEMENTED_UNTESTED` (le codec SMB2 est
  cross-platform et le chemin `smb2_output` est branché) ;
- `NET00/NET01` : `SIMULATED` → `IMPLEMENTED_UNTESTED` (`RealNetworkAdapter` est utilisé par
  `run_network_real`) ;
- `H09` macOS : `SPECIFIED` → `IMPLEMENTED_UNTESTED` (collecteur `system_profiler`
  informatif Secure Boot + puce, serial/UUID/UDID redacted, sans verdict).

F3 complète les décisions produit :

- `H11` macOS/Windows : `SPECIFIED` → `IMPLEMENTED_UNTESTED` (métadonnées seules, aucun
  hash ; comptes interactifs activés ; exceptions PKINIT/SmartCard/SSO) ;
- `R13` Windows : `UNAVAILABLE:28` → `IMPLEMENTED_UNTESTED` (sonde native `SslStream`,
  règle TLS F3) ;
- `R02` macOS/Windows : reste `UNAVAILABLE:17` / hors V1, conditions d'activation
  documentées.

Manifeste après F3 : **138 `IMPLEMENTED_UNTESTED`**, 14 `UNAVAILABLE`, 0 `SPECIFIED`,
4 `NOT_APPLICABLE_WITH_REASON`, 2 `DECLARED`, 0 `SIMULATED`, 0
`TESTED_ON_IDENTIFIED_CONFIG`.

`H03`/`H20` macOS restent `UNAVAILABLE` : aucune source locale non privilégiée fiable n'a
été trouvée. La gate release reste inchangée et toujours bloquée sur les preuves externes.
