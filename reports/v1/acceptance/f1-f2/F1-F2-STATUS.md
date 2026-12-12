# F1/F2 — Corrections de statut et collecteur H09 macOS

Statut : **implémentation locale**, non-acceptance. Aucune capacité n'est déclarée
`TESTED_ON_IDENTIFIED_CONFIG`.

Base : `8bb1b31` ; commit F1/F2 : `c3bee4a`.

## 1. Corrections

| Élément | Avant | Après | Preuve |
|---|---|---|---|
| `R01` Windows | `UNAVAILABLE:13` | `IMPLEMENTED_UNTESTED` | `smb2_output` branché dans `ports.rs`, codec cross-platform |
| `NET00/NET01` | `SIMULATED` | `IMPLEMENTED_UNTESTED` | `RealNetworkAdapter` utilisé par `run_network_real` |
| `H09` macOS | `SPECIFIED` | `IMPLEMENTED_UNTESTED` | collecteur `system_profiler` informatif, champs serial/UUID/UDID redacted |

`H03` et `H20` macOS restent `UNAVAILABLE` : aucune source locale non privilégiée fiable
n'a été trouvée. `H11` reste `SPECIFIED` / `POLICY_UNRESOLVED`.

## 2. Manifeste après F1/F2

158 entrées :

| Statut | Nombre |
|---|---:|
| `IMPLEMENTED_UNTESTED` | 135 |
| `UNAVAILABLE` | 15 |
| `SPECIFIED` | 2 |
| `NOT_APPLICABLE_WITH_REASON` | 4 |
| `DECLARED` | 2 |
| `SIMULATED` | 0 |
| `TESTED_ON_IDENTIFIED_CONFIG` | 0 |

## 3. Vérifications

| Commande | Résultat |
|---|---|
| `cargo test -p aak-ports --lib` | 24 tests OK |
| `cargo test -p aak-ports --test capability_manifest_complete` | 4 tests OK |
| `cargo test -p aak-collectors-real --lib` | 157 tests OK |
| `cargo clippy -p aak-ports -p aak-collectors-real --all-targets -- -D warnings` | OK |
| `./scripts/check-capabilities.sh` | OK (158 entrées) |
| `./scripts/check-all.sh` | 770 Rust, 198 UI, 9 helper, 158 capacités, 27 permissions — OK |

Le collecteur H09 a aussi été vérifié sur la machine de référence macOS 27.2.1 `26B131` :
`system_profiler SPiBridgeDataType SPHardwareDataType -json` expose bien
`ibridge_secure_boot` et `chip_type`.

## 4. CI

| Workflow | Run | Résultat |
|---|---|---|
| `ci-windows` | `49014523295` | **success** (44 min) |
| `ci-macos` | `49014523202` | **success** (1 h 13) |
