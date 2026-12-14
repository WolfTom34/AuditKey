# F3 — H11 / R02 / R13

Statut : **implémentation locale**, non-acceptance. Aucune capacité n'est déclarée
`TESTED_ON_IDENTIFIED_CONFIG`.

Base : `c3bee4a` ; commit F3 : `b1e2b43`.

## 1. Décisions appliquées

| Sujet | Décision |
|---|---|
| **H11** | Comptes locaux interactifs activés uniquement ; métadonnées seules, aucun hash ; exceptions PKINIT/SmartCard/SSO ; noms internes, redacted shareable ; aucune remédiation V1. |
| **R02** | Reste hors V1 / `POLICY_UNRESOLVED` ; conditions d'activation future documentées (allowlist signée, HTTP/HTTPS + SSH, `SECRET_UI`/`POLICY`, une tentative, LAN isolé, autorisation écrite). |
| **R13** | TLS < 1.2 = non conforme ; certificat expiré + temps `LocalAnchored` = non conforme ; self-signed/hostname mismatch/cipher faible = incertain ; services TLS déclarés uniquement. |

## 2. Implémentation

| Élément | Détail |
|---|---|
| H11 macOS | `dscl` (`UniqueID`, `UserShell`, `AuthenticationAuthority`) ; aucun `ShadowHash` lu ni stocké |
| H11 Windows | `Get-LocalUser` (`Name`, `Enabled`, `PasswordRequired`) |
| H11 règle | `rules/v1/g01.toml` H-11 `RULE`, priorité P1 |
| R13 macOS | `openssl s_client -brief` ; parsing protocole/cipher/erreurs de vérification |
| R13 Windows | sonde native PowerShell `SslStream` ; protocole/cipher/certificat/name mismatch |
| R13 temps | promotion certificat expiré → non conforme seulement si `TimeConfidence::LocalAnchored` |
| R02 | aucun code ; statut `UNAVAILABLE:17` maintenu |

## 3. Manifeste après F3

158 entrées :

| Statut | Nombre |
|---|---:|
| `IMPLEMENTED_UNTESTED` | **138** |
| `UNAVAILABLE` | 14 |
| `SPECIFIED` | 0 |
| `NOT_APPLICABLE_WITH_REASON` | 4 |
| `DECLARED` | 2 |
| `SIMULATED` | 0 |
| `TESTED_ON_IDENTIFIED_CONFIG` | 0 |

## 4. Vérifications

| Commande | Résultat |
|---|---|
| `cargo test -p aak-ports` | OK |
| `cargo test -p aak-core` | OK |
| `cargo test -p aak-collectors-real` | OK |
| `cargo test -p aak-core --test g01_priority_derivation` | OK |
| `cargo test -p aak-core --test rules_registry` | OK |
| `cargo test -p aak-core --test rules_hash` | OK |
| `cargo test -p aak-core --test g07_requirement_links` | OK |
| `cargo test -p aak-collectors-real --test acceptance_production` | OK |
| `cargo clippy --workspace --all-targets --features test-harness -- -D warnings` | OK |
| `./scripts/check-capabilities.sh` | OK (158 entrées) |
| `./scripts/check-all.sh` | 778 Rust, 198 UI, 9 helper, 158 capacités, 27 permissions — OK |

## 5. CI

| Workflow | Run | Résultat |
|---|---|---|
| `ci-macos` | `49172696001` | **success** (1 h 11) |
| `ci-windows` | `49172696005` | **success** (58 min) |

Les deux workflows sont verts sur `b1e2b43`.

## 6. Limites

- La sonde TLS Windows est compilée et parsée par fixtures, mais son exécution live
  `SslStream` reste à vérifier sur Windows 26H2 (`C1`/`R6`).
- La règle H11 est metadata-only ; un compte non lisible reste `UNKNOWN`/`INCERTAIN`, jamais
  conforme par défaut.
- R02 reste volontairement non exécuté : aucun couple de credentials par défaut n'est
  autorisé.
