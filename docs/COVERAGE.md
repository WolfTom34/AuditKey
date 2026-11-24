# AAK — Couverture de tests (23 novembre 2026)

Mesure : `./scripts/coverage.sh` (`cargo llvm-cov --workspace --summary-only`), toolchain
Rust 1.100.0, macOS arm64. Aucun seuil n'est imposé : ce document constate, il ne qualifie pas.

## Total workspace

| Axe | Couvert | Manqué | Total | Taux |
|---|---:|---:|---:|---:|
| Lignes | 20 649 | 4 400 | 25 049 | **78,69 %** |
| Fonctions | 1 517 | 305 | 1 822 | **79,89 %** |
| Régions | 20 926 | 4 390 | 25 316 | **79,02 %** |

## Points saillants

- Très couverts : `aak-ports/crypto` (100 %), `ids_and_outcomes` (100 %), `aak-core/transition`
  (100 %), `projection.rs` (96,45 %), `supervisor.rs` (96,81 %), `h26.rs` (97,83 %).
- Couverture moyenne : `lifecycle.rs` (83,24 %), `ec.rs` (83,77 %), `closure.rs` (81,99 %),
  `dispatch.rs` (79,35 %), `mod.rs` (79,66 %), `snapshot.rs` (76,11 %).
- Zones faibles : `commands.rs` (0 % — couche Tauri non testée unitairement), `lib.rs`/`main.rs`
  (0 %), `network.rs` (48,38 %), `stage7.rs` (54,25 %), `targets.rs` (63,54 %),
  `export.rs` (67,29 %), `ipc_dto.rs` (63,12 %), `aak-ports/network.rs` (47,83 %).
- Les chemins réseau réels et les commandes Tauri restent couverts par les campagnes G-08
  (`C-NETWORK`, `C-HOST-*`), pas par la couverture unitaire.

## Limites

- La couverture ne remplace pas la qualification : elle ne dit rien de la justesse métier,
  des configurations OS réelles, des secrets, ni des campagnes G-08.
- `commands.rs` étant une glue Tauri, son absence de couverture unitaire est attendue ;
  les tests d'intégration F1/F2 et les campagnes labo restent la preuve de bout en bout.
