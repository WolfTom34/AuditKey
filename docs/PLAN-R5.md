# PLAN R5 — Rapport en 9 sections

Status: **Validated**
Sources: `docs/ALIGNMENT-V3/R5-REPORT.md`, `docs/DESIGN.md` §R2, `docs/CONTEXT.md` §8.

| Phase | Scope | Fichiers | Tests | Done? |
|---|---|---|---|---|
| **R5-1** | `ReportPresentationView`, audience interne/partageable | `src-tauri/src/orchestrator/presentation.rs` | `cargo test -p aak-tauri report_presentation` | [x] |
| **R5-2** | Les 9 sections | `src-tauri/src/orchestrator/presentation.rs` | idem | [x] |
| **R5-3** | Version interne / partageable | `presentation.rs`, `ipc_dto.rs` | idem | [x] |
| **R5-4** | Aperçu UI avant export | `src-ui/src/cockpit-app.ts` | `npm --prefix src-ui test` | [x] |
| **R5-5** | PDF à partir des 9 sections | `src-tauri/src/orchestrator/export.rs` | export tests | [x] |
| **R5-6** | Tests d’expurgation | `src-tauri/src/orchestrator/tests.rs` | `report_presentation` | [x] |
| **R5-7** | JSON/Markdown alignés sur les 9 sections | `src-tauri/src/orchestrator/export.rs` | `nominal_stage3` | [x] |

## Gate

`scripts/check-plan-gate.sh docs/PLAN-R5.md` exige `Status: Validated`.
