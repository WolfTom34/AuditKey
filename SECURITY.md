# Sécurité — état des dépendances et des risques acceptés

Dernière revue : 24 novembre 2026 (`cargo audit` + revue ciblée §11).

## Revue ciblée du 24 novembre 2026

| Point | Constat |
|---|---|
| `deliver_export_package` | répertoire de livraison confiné sous `Clé A` (canonicalisation + refus de symlink), fichiers créés en `create_new`, relecture SHA-256 et vérification T1.1 de la copie livrée |
| Rétention / suppression | `retention.rs` et `deletion.rs` sont des modèles purs : aucun `fs::remove`, purge uniquement `Simulated` ; `closure.rs` valide des gates, sans suppression |
| Sinks frontend | aucun `innerHTML` avec un secret ; codes et secrets écrits via `textContent` ; erreurs échappées ; buffers de saisie remis à zéro après `submitSecret` |
| `RUSTSEC-2024-0429` (`glib`) | absent de l'arbre macOS de référence (`cargo tree -i glib` vide) ; Linux/GTK uniquement |
| `RUSTSEC-2024-0370` (`proc-macro-error`) | absent de l'arbre résolu actuel ; build-only s'il réapparaît |
| `RUSTSEC-2026-0387` (`p256`) | compilé via `age`, aucun appel AAK à `p256` ; `aak-export` utilise `x25519`/`scrypt` |
| `cargo audit` | 0 vulnérabilité, 2 avertissements autorisés (`basic-toml`, `chrono` non maintenus) |
| `npm audit` | 16 alertes Dependabot, toutes **dev-only** (Vite/Vitest/tinypool/esbuild) ; upgrade Vite 8.3.8 + Vitest 5.1.1 + jsdom 31.0.1 ; **0 vulnérabilité** après upgrade |
| `npm audit --omit=dev` | 0 vulnérabilité ; étape ajoutée à `check-all.sh` |
| Dependabot | 16 alertes dev-only initiales, ramenées à **1 alerte modérée** après upgrade ; l'alerte restante correspond à `RUSTSEC-2026-0387` (`crypto-bigint` via `age`/`p256`), déjà acceptée dans `.cargo/audit.toml`. Dependabot ne lit pas cette configuration : à dismisser comme risque accepté après revue. |

## Vulnérabilités et avertissements

| Avis | Crate | Nature | Décision |
|---|---|---|---|
| `RUSTSEC-2026-0387` | `crypto-bigint` 0.5.5 | variabilité temporelle d'opérations censées être constant-time | **risque accepté, documenté** |
| `RUSTSEC-2024-0429` | `glib` | *unsoundness* de `VariantStrIter` | non expédié (Linux/GTK uniquement) |
| `RUSTSEC-2024-0370` | `proc-macro-error` | non maintenu, aucune vulnérabilité | dépendance de build transitive |
| `RUSTSEC-2026-0374` | `basic-toml` | non maintenu | dépendance de build transitive |
| `RUSTSEC-2026-0543` | `chrono` | non maintenu | à remplacer lors d'une montée de version |

## Analyse de `RUSTSEC-2026-0387`

- Chaîne : `aak-export` → `age` → `p256` → `elliptic-curve` → `crypto-bigint 0.5.5`.
- `p256` n'est pas optionnel dans `age` 0.12 : il ne peut pas être retiré par une
  fonctionnalité Cargo.
- Le produit utilise `age::x25519` et `age::scrypt` uniquement ; le chemin `p256` est compilé
  mais **jamais exécuté** par le code AAK.
- Aucune version corrigée n'est disponible en amont : `crypto-bigint >= 0.7.6` exige
  `elliptic-curve 0.14`, non publié par `age` à cette date.

**Réexamen obligatoire** : dès qu'`age` met à jour sa pile de courbes, retirer l'exception de
`.cargo/audit.toml` et vérifier `cargo audit` sans ignore.

## Ce que le dépôt ne contient pas

- aucun secret, clé privée ou certificat ;
- aucune donnée client ou de mission réelle ;
- aucune preuve de qualification revendiquée.

## Bonnes pratiques appliquées

- `cargo audit` exécuté par `make check` ;
- `scripts/scan-secrets.sh` exécuté par `make check` ;
- permissions Tauri limitées aux commandes réellement exposées ;
- aucun `unwrap()` dans le code de production des bibliothèques.

## Signalement

Toute vulnérabilité doit être consignée dans ce fichier avec : avis, chaîne de dépendance,
chemin d'exécution réel, décision et condition de réexamen.
