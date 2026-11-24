# AAK — Dépendances (23 novembre 2026)

Objet : consigner l'état des dépendances directes et des versions dupliquées après le lot 7.

## Dépendances directes centralisées

Les versions des dépendances partagées sont déclarées une seule fois dans
`[workspace.dependencies]` (`Cargo.toml` racine) :

| Dépendance | Version | Consommateurs |
|---|---|---|
| `argon2` | `0.5` | `aak-adapters-sim` |
| `fs2` | `0.4` | `aak-adapters-sim` |
| `getrandom` | `0.3` | `aak-adapters-sim` |
| `serde` | `1` (`derive`) | `aak-core`, `aak-export`, `aak-tauri` |
| `serde_json` | `1` | `aak-core`, `aak-export`, `aak-collectors-real`, `aak-tauri` |

Les autres dépendances directes restent locales à leur crate lorsque leur version n'est pas
partagée (`age`, `bech32`, `chacha20poly1305`, `ed25519-dalek`, `tauri`, `toml`).

## Versions dupliquées restantes

`cargo tree -d --workspace` au 23 novembre 2026 :

| Crate | Versions | Chaînes | Action possible |
|---|---|---|---|
| `base64` | `0.21.7`, `0.22.1`, `0.23.1` | `swift-rs` (Tauri), `age`, `plist` (Tauri) | non : trois majeures transitives, aucune version unificatrice |
| `getrandom` | `0.2.17`, `0.3.4`, `0.4.3` | `elliptic-curve`/`crypto-bigint`, `aak-adapters-sim` + `tauri`, `uuid`/`schemars` | non : contraintes amont différentes ; notre dépendance directe est déjà en `0.3` |
| `syn` | `2.0.119`, `3.0.9` | écosystème proc-macro (dérivations, `darling`, etc.) | non : les macros amont n'ont pas toutes migré |

Ces doublons sont **transitifs** et ne peuvent pas être supprimés par un simple
`cargo update` ou un `[patch]` sans casser une dépendance amont. Ils sont conservés et
surveillés via `cargo audit` (deux avis RustSec acceptés/documentés dans `SECURITY.md`).

## Feature `sim`

Aucune feature `sim` n'est introduite : les doublures `aak-adapters-sim` sont utilisées par
le binaire de production pour le mode `TEST` (refus explicite en `PRODUCTION`) et par le
harnais F1. Les rendre optionnelles exigerait de cfg-gater l'orchestrateur et les collecteurs,
ce qui changerait la surface de production pour un gain de taille non démontré. Décision :
conserver la dépendance, documenter le choix, réévaluer si un binaire `PRODUCTION` sans
doublures devient une exigence.

## Vérification

- `cargo check --workspace --all-targets` : OK.
- `cargo tree -d --workspace` : seuls les doublons transitifs ci-dessus subsistent.
- `./scripts/check-all.sh` : `check-all=OK`.
