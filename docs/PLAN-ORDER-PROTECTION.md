# PLAN — Déchiffrement de la commande dans l'application AAK

Status: Validated
Source: décisions UX `docs/ALIGNMENT-V3/UX-COMMANDE.md` (B1) et validation du
7 décembre 2026.

## 0. Objet

L'application AAK lit `order/commande.age` (chiffré vers AAK) et
`order/order-identity.age` (identité chiffrée par mot de passe). Elle demande le mot de
passe à l'activation, déchiffre l'identité puis la commande, vérifie les IDs et affiche le
récapitulatif. Le mot de passe et le JSON clair ne sont jamais persistés.

## 1. Décisions

| Réf. | Décision |
|---|---|
| D1 | `order.rs` détecte `commande.age` et retourne `ORDER_PASSPHRASE_REQUIRED` sans mot de passe |
| D2 | Nouveau `SecretPurpose::OrderPassphrase` (code 7, slot 3) |
| D3 | Événement `Stage3UnlockOrder { orderPassphrase: SecretHandle }` |
| D4 | L'activation reste bloquée jusqu'à `VERIFIED` |
| D5 | En PRODUCTION, le format clair est refusé ; en TEST, il reste accepté pour compatibilité |
| D6 | Snapshot : statut + digest du ciphertext/identité, jamais le mot de passe ni le clair |
| D7 | L'identité et le clair sont zéroïsés après usage |

## 2. Phases

### D1 — `order.rs`

| Élément | Détail |
|---|---|
| Fichiers | `src-tauri/Cargo.toml`, `src-tauri/src/order.rs` |
| Contenu | Statuts `PassphraseRequired`, `IdentityMissing`, `DecryptFailed` ; `OrderProtectionMode` ; `load_encrypted_order` ; détection `commande.age` |
| Tests | commande chiffrée + bon mot de passe, mauvais mot de passe, identité absente, ciphertext altéré, IDs incohérents, legacy TEST/PROD |
| État | **D1 fait le 7 décembre 2026** — 13 tests `order::tests` verts |

### D2 — Orchestrateur et SECRET_UI

| Élément | Détail |
|---|---|
| Fichiers | `src-tauri/src/orchestrator/mod.rs`, `dispatch.rs`, `ipc_dto.rs`, `commands.rs` |
| Contenu | `SecretPurpose::OrderPassphrase`, `Stage3UnlockOrder`, `unlock_order`, mapping DTO |
| Tests | handle invalide, mauvais mot de passe, succès, redémarrage |
| État | **D2 fait le 7 décembre 2026** — déverrouillage avant/après activation, digest et handle unique testés |

### D3 — UI

| Élément | Détail |
|---|---|
| Fichiers | `src-ui/src/cockpit-app.ts`, `types.ts`, `tauri-bridge.ts`, `secret-main.ts`, `secret-ui.ts`, `i18n.ts` |
| Contenu | Bouton « Déverrouiller la commande », purpose `ORDER_PASSPHRASE`, messages d'erreur, activation bloquée |
| Tests | affichage, saisie, refus, succès |
| État | **D3 fait le 7 décembre 2026** — bouton d'activation et bandeau de déverrouillage après activation, 139 tests UI |

### D4 — Acceptance

| Élément | Détail |
|---|---|
| Fichiers | tests `src-tauri/src/order.rs`, `src-tauri/src/orchestrator/tests.rs`, `src-ui/src/*.test.ts` |
| Contenu | Vecteurs chiffrés, restauration, absence de clair dans le snapshot |
| État | **D4 partiel** — 30 tests ordre `aak-tauri`, 6 tests helper et 201 tests UI verts (14 décembre 2026) ; acceptance manuelle macOS/Windows à faire |

### D5 — Documentation

| Élément | Détail |
|---|---|
| Fichiers | `docs/ALIGNMENT-V3/ORDER-PROTECTION-CONTRACT.md`, `docs/PLAN-ORDER-PROTECTION.md` |
| Contenu | Statuts, cycle, refus PRODUCTION, preuves |
| État | **D5 fait le 7 décembre 2026** — `ORDER-PROTECTION-CONTRACT.md` |

## 3. Invariants

1. Aucun mot de passe dans le snapshot, les logs ou le rapport.
2. Aucun JSON clair écrit sur disque par l'application.
3. L'activation exige `VERIFIED`.
4. Un échec de déchiffrement ne révèle ni clé ni contenu.
5. Le legacy clair est refusé en PRODUCTION.
6. L'identité et le clair sont zéroïsés.
