# AAK — Couverture de tests (23 novembre 2026)

Mesure : `./scripts/coverage.sh` (`cargo llvm-cov --workspace --summary-only`), toolchain
Rust 1.100.0, macOS arm64. Aucun seuil n'est imposé : ce document constate, il ne qualifie pas.

## Total workspace

| Axe | Couvert | Manqué | Total | Taux |
|---|---:|---:|---:|---:|
| Lignes | 20 712 | 4 420 | 25 132 | **78,66 %** |
| Fonctions | 1 528 | 312 | 1 840 | **79,58 %** |
| Régions | 21 003 | 4 411 | 25 414 | **79,00 %** |

## Points saillants

- Très couverts : `aak-ports/crypto` (100 %), `ids_and_outcomes` (100 %), `aak-core/transition`
  (100 %), `projection.rs` (96,45 %), `supervisor.rs` (96,81 %), `h26.rs` (97,83 %).
- Couverture moyenne : `lifecycle.rs` (83,24 %), `ec.rs` (83,77 %), `closure.rs` (81,99 %),
  `dispatch.rs` (79,35 %), `mod.rs` (79,66 %), `snapshot.rs` (76,11 %).
- Zones faibles : `commands.rs` (0 % — couche Tauri non testée unitairement), `lib.rs`/`main.rs`
  (0 %), `network.rs` (48,38 %), `stage7.rs` (54,25 %), `targets.rs` (63,54 %),
  `export.rs` (67,29 %), `ipc_dto.rs` (63,12 %), `aak-ports/network.rs` (47,83 %).
- Les chemins réseau réels et les commandes Tauri restent couverts par l'acceptance production
  (`ACCEPTANCE-PRODUCTION.md`, matrices réseau/hôte), pas par la couverture unitaire.

## Limites

- La couverture ne remplace pas la qualification : elle ne dit rien de la justesse métier,
  des configurations OS réelles, des secrets, ni de l'acceptance production.
- `commands.rs` étant une glue Tauri, son absence de couverture unitaire est attendue ;
  les tests d'intégration F1/F2 et les campagnes labo restent la preuve de bout en bout.
