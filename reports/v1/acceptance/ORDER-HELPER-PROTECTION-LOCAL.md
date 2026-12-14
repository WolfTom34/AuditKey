# Order helper / order protection — vérification locale

Statut : **vérification locale**, 14 décembre 2026. Aucune acceptance H6/D4 n'est
revendiquée.

## 1. Order helper

| Vérification | Résultat |
|---|---|
| `cargo test -p aak-order-keygen --lib` | **7 tests OK** |
| `cargo test -p aak-order-helper` | **6 tests OK** (dont mapping HTTP H3) |
| `npm --prefix crates/aak-order-helper/ui-tests test` | **9 tests OK** |
| `scripts/build-order-helper.sh` | **OK** — DMG macOS non signé |
| `scripts/check-order-helper-release.sh --prepare` | **PREPARED_UNSIGNED** |
| `scripts/check-order-helper-release.sh --release` | **BLOQUÉ** — manifest signé requis |
| `scripts/check-order-key-upload-fixtures.py` | **OK** — 5 fixtures conformes |
| `scripts/check-order-keys.sh` | `EMPTY` (B1 n'utilise pas de clé Alliance) |

Bundle produit :

```text
artifacts/order-helper/
  AAK Order Helper_0.1.0_aarch64.dmg
  manifest.json
  SHA256SUMS
```

| Fichier | SHA-256 |
|---|---|
| `AAK Order Helper_0.1.0_aarch64.dmg` | `13278ae1e9ce46ad7ccb8b9049a6eb0c0dc8d02fde84c524c11736de84488acf` |

Le DMG est **non signé et non notarié**. Aucun `recovery.json`, `order-identity.age` ou
secret n'est présent dans le bundle.

## 2. Order protection

| Vérification | Résultat |
|---|---|
| `cargo test -p aak-tauri --lib --features test-harness order` | **30 tests OK** |
| `npm --prefix src-ui test` | 201 tests OK (dont order-v2 et a11y DOM) |

Les tests couvrent le statut `ORDER_PASSPHRASE_REQUIRED`, le bon/mauvais mot de passe,
l'identité absente, le ciphertext altéré, les IDs incohérents, le refus du clair en
PRODUCTION, le redémarrage avant/après activation et `ORDER_CHANGED_AFTER_ACTIVATION`.

## 3. Blocages

| Prérequis | État |
|---|---|
| Certificats Apple Developer ID + notarisation | **absents** |
| Certificat Authenticode Windows | **absent** |
| Preuve de signature `signature-proof.json` | **absente** |
| Acceptance H6 macOS/Windows | **non exécutée** |
| Endpoint site d'upload H3 | **hors dépôt** |
| Acceptance manuelle D4 macOS/Windows | **non exécutée** |

## 4. Décision

H1–H3 et D1–D3/D5 sont validés localement. H4 (signature), H5 (site) et H6/D4
(acceptance) restent bloqués par les certificats, le site et les machines de référence.
Aucune signature ni acceptance n'est déclarée.
