# PLAN R3 — Parc, pièces et carte

Status: **Validated**
Sources: `docs/CONTEXT.md` §9 (Validated), `docs/DESIGN.md` §R3 (Validated),
`docs/ALIGNMENT-V3/R3-PARC.md`.

| Phase | Scope | Fichiers (3–5 max) | Tests | Done? |
|---|---|---|---|---|
| **R3-1** | Modèle `Room`, `ParcDevice`, états, bornes, opérations de base | `crates/aak-core/src/parc.rs`<br>`crates/aak-core/src/lib.rs` | `cargo test -p aak-core parc_` | [x] |
| **R3-2** | Snapshot v6, projection et migration | `src-tauri/src/snapshot.rs`<br>`src-tauri/src/orchestrator/lifecycle.rs`<br>`src-tauri/src/orchestrator/mod.rs` | `cargo test -p aak-tauri snapshot_v6` | [x] |
| **R3-3a** | UI carte read-only : pièces, appareils, états | `src-ui/src/types.ts`<br>`src-ui/src/cockpit-app.ts`<br>`src-ui/src/cockpit-app.test.ts`<br>`src-ui/src/styles.css` | `npm --prefix src-ui test` | [x] |
| **R3-3b** | UI actions : confirmer, renommer, déplacer, exclure, glisser-déposer | `src-ui/src/cockpit-app.ts`<br>`src-ui/src/types.ts` | `npm --prefix src-ui test` | [x] |
| **R3-4a** | Rapprochement core MAC/IP/nom, ajout `TO_QUALIFY`, sans inclusion | `crates/aak-core/src/parc.rs` | `cargo test -p aak-core parc_` | [x] |
| **R3-4b** | Intégration orchestrateur des observations R19 et des écarts | `src-tauri/src/orchestrator/stage6.rs`<br>`src-tauri/src/orchestrator/tests.rs` | `cargo test -p aak-tauri parc_rooms` | [x] |

## Gate

`scripts/check-plan-gate.sh docs/PLAN-R3.md` exige `Status: Validated` avant tout `/r-impl`.
