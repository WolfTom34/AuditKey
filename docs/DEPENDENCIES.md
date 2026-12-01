# AAK — Dépendances (1er décembre 2026)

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

## Runtime et doubles de test

`aak-adapters-sim` est le runtime : volume, credentials, `K_time`, policy et Alfred statique.
Les incidents et les doubles réseau/host/rémédiation sont dans `aak-test-doubles`, dépendance
optionnelle `test-harness` de `src-tauri`. Le graphe release est vérifié sans
`aak-test-doubles` ; le champ réseau simulé de l'orchestrateur est cfg-gated.

## Avis `RUSTSEC-2026-0620` — `curve25519-dalek 4.1.3`

- Chemin : `age 0.12.1` → `x25519-dalek 2.0.1` → `curve25519-dalek 4.1.3`.
- Correctif amont : `curve25519-dalek >= 5.1.0`.
- `x25519-dalek 3` utilise la nouvelle API, mais `age 0.12.1` épingle encore `x25519-dalek 2`.
- Aucune version compatible d’`age` n’existe à ce jour.
- Mitigation : X25519 n’est plus émis ; la lecture historique est limitée aux paquets
  approuvés. Aucun patch vendorisé n’est appliqué sans ADR.
- Décision : ignorer explicitement dans `.cargo/audit.toml`, réévaluer à chaque montée d’`age`.

## Vérification

- `cargo check --workspace --all-targets` : OK.
- `cargo tree -d --workspace` : seuls les doublons transitifs ci-dessus subsistent.
- `./scripts/check-all.sh` : `check-all=OK`.
