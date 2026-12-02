# PLAN R3 — Parc, pièces et carte

Status: **Validated**
Sources: `docs/CONTEXT.md` §9 (Validated), `docs/DESIGN.md` §R3 (Validated),
`docs/ALIGNMENT-V3/R3-PARC.md`.

| Phase | Scope | Fichiers (3–5 max) | Tests | Done? |
|---|---|---|---|---|
| **R3-1** | Modèle `Room`, `ParcDevice`, états, bornes, opérations de base | `crates/aak-core/src/parc.rs`<br>`crates/aak-core/src/lib.rs` | `cargo test -p aak-core parc_` | [x] |
| **R3-2** | Snapshot v6, projection et migration | `src-tauri/src/snapshot.rs`<br>`src-tauri/src/orchestrator/lifecycle.rs`<br>`src-tauri/src/orchestrator/mod.rs` | `cargo test -p aak-tauri snapshot_v6` | [ ] |
| **R3-3** | UI carte, pièces, panneau, glisser-déposer | `src-ui/src/types.ts`<br>`src-ui/src/cockpit-app.ts`<br>`src-ui/src/cockpit-app.test.ts`<br>`src-ui/src/styles.css` | `npm --prefix src-ui test` | [ ] |
| **R3-4** | Rapprochement MAC/nom/série, écarts, 3 pièces | `crates/aak-core/src/parc.rs`<br>`src-tauri/src/orchestrator/stage6.rs`<br>`src-tauri/src/orchestrator/tests.rs` | `cargo test -p aak-tauri parc_` | [ ] |

## Gate

`scripts/check-plan-gate.sh docs/PLAN-R3.md` exige `Status: Validated` avant tout `/r-impl`.
