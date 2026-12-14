# PLAN — Helper desktop de protection de commande

Status: Validated
Source: décisions UX `docs/ALIGNMENT-V3/UX-COMMANDE.md` (validées le 7 décembre 2026).

## 0. Objet

Livrer `aak-order-helper`, application locale qui génère l'identité X25519 AAK, le mot de
passe de commande, l'identité chiffrée et `recovery.json`, puis transmet au site uniquement
la clé publique et l'identité chiffrée.

Périmètre : H1 → H6. Aucun changement du cœur AAK, de la Phase C ou de PR8.

## 1. Décisions techniques

| Réf. | Décision |
|---|---|
| T1 | Crate partagée `aak-order-keygen` : X25519, age, scrypt, schéma `AAK-ORDER-RECOVERY-V1` |
| T2 | CLI `aak-order-keygen` pour les tests et l'exploitation |
| T3 | GUI Tauri minimale pour le client (H2) |
| T4 | Aucun réseau sauf upload explicite avec token one-time (H3) |
| T5 | Même version de la crate `age` que l'application et le pipeline |
| T6 | Aucune clé privée ni mot de passe dans les logs, fichiers temporaires ou rapports |
| T7 | `recovery.json` en clair, permissions `0600`, avertissement explicite |
| T8 | Binaire signé/notarisé, hash publié, pas d'auto-update |

## 2. Phases

### H1 — Crate et CLI

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-order-keygen/Cargo.toml`, `src/lib.rs`, `src/main.rs` |
| Contenu | Génération X25519, mot de passe 43 caractères, chiffrement age de l'identité, `recovery.json`, chiffrement/déchiffrement de commande |
| Tests | round-trip identité, mauvais mot de passe, round-trip commande, schéma recovery, absence de clé privée dans le JSON, permissions |
| Sortie | `cargo test -p aak-order-keygen` vert, CLI fonctionnelle |
| État | **H1 livré le 7 décembre 2026** — 7 tests verts, CLI opérationnelle |

### H2 — GUI Tauri

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-order-helper/` (nouvelle app Tauri), `src-ui-helper/` |
| Contenu | 3 écrans, génération, téléchargement obligatoire du kit, copier/coller, upload |
| Tests | tests UI, parcours complet, annulation, sauvegarde |
| État | **H2 livré le 7 décembre 2026** — GUI Tauri minimale, 9 tests UI verts, bundle release dev reconstruit (DMG `05661d95…`, non signé). Validation visuelle et signature en H4. |

### H3 — Upload

| Élément | Détail |
|---|---|
| Fichiers | endpoint site, client HTTP helper, token one-time |
| Contenu | token lié au compte/commande, TTL 15 min, usage unique, taille bornée |
| Tests | token expiré/réutilisé, mauvais compte, schéma, taille |
| État | **H3 client + contrat livrés le 7 décembre 2026** — commande `upload_bundle`, validation token/HTTPS, contrat `ORDER-KEY-UPLOAD-CONTRACT.md`, CLI `encrypt`. L'endpoint site reste à implémenter hors de ce dépôt. |

### H4 — Signature et packaging

| Élément | Détail |
|---|---|
| Fichiers | scripts packaging, SBOM, gate release |
| Contenu | macOS `.app`/DMG signé/notarisé, Windows `.exe`/MSI Authenticode |
| Tests | `codesign`/`spctl`, signtool, exécution sans admin |
| État | **Préparation outillée et validée en CI le 9 décembre 2026** — `build-order-helper.sh`, gate `--prepare`, workflow site-only, SBOM helper portable. CI `release-order-helper` run `48356728044` : macOS et Windows verts, MSI + NSIS non signés produits, SBOM et gate `--prepare` OK. Vérification locale 14 décembre 2026 : DMG macOS non signé produit (`8c9a7250…`), `--prepare=PREPARED_UNSIGNED`, `--release` bloqué (certificats). |

### H5 — Site et fallback

| Élément | Détail |
|---|---|
| Fichiers | page de blocage, téléchargement helper, documentation |
| Contenu | détection WASM, page de blocage, lien helper, hash publié |

### H6 — Acceptance

| Élément | Détail |
|---|---|
| Fichiers | rapport d'acceptance, vecteurs croisés |
| Contenu | macOS 27.2.1 `26B131`, Windows 11 26H2 `26300.9974`, navigateur/helper/app/pipeline |

## 3. Contrat de données

### 3.1 `recovery.json`

```json
{
  "schema": "AAK-ORDER-RECOVERY-V1",
  "orderId": "…",
  "createdAtUtcS": 0,
  "publicKey": "age1…",
  "password": "…",
  "encryptedIdentityB64": "…",
  "helperVersion": "…",
  "instructions": "Conservez ce fichier hors de la Clé A."
}
```

Interdits : clé privée en clair, JSON de commande, données bancaires.

### 3.2 Fichiers

```text
order-public.age      # age1… (0644)
order-identity.age    # identité chiffrée (0600)
recovery.json         # mot de passe + identité chiffrée (0600)
```

## 4. Invariants

1. Le mot de passe n'est jamais transmis au serveur.
2. La clé privée n'est jamais écrite en clair sur disque.
3. `recovery.json` est un secret ; permissions restrictives et avertissement.
4. Aucun réseau par défaut ; upload uniquement avec consentement et token.
5. Aucune télémétrie, aucun auto-update.
6. Aucun fallback silencieux vers un autre algorithme.
7. `age`/X25519 uniquement ; pas de profil cryptographique alternatif.

## 5. Critères de sortie H1

- [ ] `cargo test -p aak-order-keygen` vert.
- [ ] `cargo clippy -p aak-order-keygen -- -D warnings` vert.
- [ ] `cargo fmt --check` vert.
- [ ] `recovery.json` contient le mot de passe et l'identité chiffrée, jamais la clé privée.
- [ ] Mauvais mot de passe → erreur, pas de panique.
- [ ] Commande chiffrée à la clé publique → déchiffrée avec l'identité.
- [ ] Permissions `0600` sur les fichiers sensibles.
- [ ] Aucun secret dans les logs.
