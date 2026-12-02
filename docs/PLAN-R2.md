# PLAN R2 — Audit multi-postes

Status: **Validated**
Sources: `docs/CONTEXT.md` §8 (Validated), `docs/DESIGN.md` §R2 (Validated),
`docs/ALIGNMENT-V3/R2-HOST-SESSION.md` (blueprint validé).

> Plan dédié à l’extension R2. Le `docs/PLAN.md` historique reste `Validated` pour les
> phases 1–8 du démonstrateur ; il ne couvre pas R2. Le gate R2 s’exécute avec
> `scripts/check-plan-gate.sh docs/PLAN-R2.md`.

## Phases

| Phase | Scope | Fichiers (3–5 max) | Tests d’acceptance | Done? |
|---|---|---|---|---|
| **R2-1** | **Core — `HostSession` et registre** : états, `HostSessionRecord`, `HostSessionRegistry`, plages `record_start`/`record_len`, `include_host`, `open_baseline`, `close_baseline`, `finish_host`. Aucune intégration orchestrateur. | `crates/aak-core/src/stage7_hosts.rs`<br>`crates/aak-core/src/stage7_sessions.rs`<br>`crates/aak-core/src/lib.rs` | `cargo test -p aak-core stage7_sessions_` | [x] |
| **R2-2** | **Snapshot v5, restore et migration** : `HostSessionDto`, `record_ranges`, `h26_declarations`, `update_checks`, `baseline_deliverables`, `active_host` ; API `restore_session`/`restore_active` ; réutiliser `validate_lockstep` (livré en R2-1) ; migration v4→v5, ancien mono-poste → slot 0. | `src-tauri/src/snapshot.rs`<br>`src-tauri/src/orchestrator/lifecycle.rs`<br>`src-tauri/src/orchestrator/mod.rs`<br>`crates/aak-core/src/stage7_sessions.rs` | `cargo test -p aak-core stage7_sessions_`<br>`cargo test -p aak-tauri --features test-harness snapshot_v5` | [x] |
| **R2-3** | **Orchestrateur multi-postes** : registre actif, un seul poste en baseline, enregistrements/H26/update/livrable par poste, projection de la liste des postes. Remplace le refus global `BASELINE_ALREADY_STARTED` par une garde par poste. Ferme la baseline sur les 26 contrôles enregistrés par la boucle orchestrateur et vérifie `start + len == records.len()`. | `src-tauri/src/orchestrator/stage7.rs`<br>`src-tauri/src/orchestrator/mod.rs`<br>`src-tauri/src/orchestrator/projection.rs`<br>`src-tauri/src/ipc_dto.rs` | `cargo test -p aak-tauri three_hosts` | [x] |
| **R2-4** | **Attribution des constats et actions au poste** : `host_asset_id` sur `ActionRecord`, `ReportFinding`, `ReportAction` ; sérialisation compatible ; agrégation rapport par poste. | `crates/aak-core/src/action.rs`<br>`crates/aak-core/src/report.rs`<br>`crates/aak-core/src/lib.rs` | `cargo test -p aak-core report::`<br>`cargo test -p aak-tauri three_hosts` | [x] |
| **R2-5** | **R4 — autorité d’acceptation de risque** : autoriser auditeur ou dirigeant pour `AcceptationDeRisque`, justification obligatoire, validation dirigeant au rapport, suppression de la garde `RiskAcceptanceDirectorOnly`. **Revue Security obligatoire avant clôture.** | `crates/aak-core/src/action.rs`<br>`src-tauri/src/orchestrator/report.rs`<br>`src-tauri/src/orchestrator/tests.rs` | `cargo test -p aak-core action::`<br>`cargo test -p aak-tauri risk_acceptance` | [x] |
| **R2-6** | **UI — liste des postes et passage de clé** : liste, poste actif, reprise, statut `À terminer` avec réserve `O05`, décisions par poste, aucun `Complet` sans arbitrage. | `src-ui/src/types.ts`<br>`src-ui/src/cockpit-app.ts`<br>`src-ui/src/cockpit-app.test.ts`<br>`src-ui/src/i18n.ts` | `npm --prefix src-ui test`<br>`npm --prefix src-ui run build` | [x] |
| **R2-8** | **Identité poste** : hostname + identifiant matériel, unicité, garde PRODUCTION | `crates/aak-core/src/stage7_sessions.rs`<br>`src-tauri/src/orchestrator/stage7.rs` | `cargo test -p aak-core stage7_sessions_identity` | [x] |
| **R2-9** | **Historique de décision append-only** : `ActionDecision`, digest de rapport | `crates/aak-core/src/action.rs`<br>`crates/aak-core/src/report.rs` | `cargo test -p aak-core action:: report::` | [x] |
| **R2-11** | **Attestation HST01** : comparaison hostname/hardware observés avant baseline | `crates/aak-core/src/stage7_sessions.rs`<br>`src-tauri/src/orchestrator/stage7.rs` | `cargo test -p aak-tauri three_hosts` | [x] |
| **R2-12** | **Rotation multi-clés PRODUCTION** : registre généré, plusieurs clés | `src-tauri/src/order_keys.rs`<br>`scripts/provision-order-key.sh` | `cargo test -p aak-tauri order::tests` | [x] |
| **R2-10** | **Commande changée après activation** : digest figé à l'activation, statut `CHANGED`, snapshot v9 | `src-tauri/src/order.rs`<br>`src-tauri/src/orchestrator/stages.rs`<br>`src-tauri/src/snapshot.rs` | `cargo test -p aak-tauri post_activation` | [x] |
| **R2-7** | **E2E 3 postes** : trois postes, un seul actif, retrait de clé entre deux, reprise sans rejeu, couverture agrégée, rapport avec 3 postes. | `src-tauri/src/orchestrator/tests.rs`<br>`src-tauri/src/orchestrator/stage7.rs` | `cargo test -p aak-tauri three_hosts`<br>`cargo test -p aak-tauri key_removal_between_hosts` | [x] |

## Dépendances

```text
R2-1 → R2-2 → R2-3 → R2-6
             └──→ R2-4 → R2-5
                        └──→ R2-7
```

- R2-6 peut démarrer après R2-3, en parallèle de R2-4/R2-5 (UI seule).
- R2-5 est une phase sécurité : revue `Security` avant clôture.
- R2-7 clôt R2 après R2-3, R2-4 et R2-5.

## Critères de done

Chaque phase Rust doit passer :

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --features test-harness -- -D warnings
cargo test --workspace --features test-harness
cargo doc --workspace --no-deps
```

Puis `Test` et `Review` (zéro `[BLOCKING]`/`[IMPORTANT]`). La phase UI passe
`npm --prefix src-ui test` et `npm --prefix src-ui run build`.

## Gate

- `scripts/check-plan-gate.sh docs/PLAN-R2.md` exige `Status: Validated` avant tout `/r-impl`.
- Aucun `.rs` de production R2 avant validation explicite de ce plan.
- Aucun merge dans le train C1 ; C1 reste figé sur `7e3170d`.

## Revue Security R2-4/R2-5 (2 décembre 2026)

- Justification obligatoire pour `AcceptationDeRisque`/`Report` : **corrigé**.
- Réserves de rapport pour risque accepté/reporté : **corrigé**.
- `decided_by` et cohérence des acteurs : **corrigé**.
- Tri canonique des constats par hôte : **corrigé**.
- **Réserve maintenue** : l'inclusion d'un poste reste déclarative ; la liaison
  hostname + identifiant matériel et le refus d'un même poste physique réutilisé
  sont reportés à R3/R6 et à la Phase C. Aucune revendication de couverture
  multi-postes ne doit être faite avant cette vérification.
