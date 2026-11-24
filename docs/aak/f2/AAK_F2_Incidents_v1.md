# AAK F2 — Matrice d'incidents v1

Version : 1.0 — 13 novembre 2026
Statut : matrice préparée et vérifiée par tests ; aucune campagne matérielle G-08 exécutée.

## 1. Portée

Chaque incident est déclenché uniquement par le testkit ou un événement typé. Aucun incident ne produit de faux succès, ne rejoue automatiquement une opération, et ne contourne la réconciliation.

| ID | Incident | Déclencheur | État attendu | Non-rejeu / réconciliation | Preuve |
|---|---|---|---|---|---|
| F2-01 | `KEY_REMOVED` | `inject_lab_incident(KeyRemoved)` | acteur `NONE`, secrets masqués, gate `HaltedKeyRemoved`, opérations arrêtées | reprise depuis le dernier état confirmé, aucun repli hôte | `supervisor_detects_key_removal_and_auditor_expiry` |
| F2-02 | `COMMIT_UNKNOWN` | `inject_lab_incident(CommitUnknown)` | prochaine écriture `UNKNOWN`, gate bloqué, aucune continuation | `ReconcileDispatch` obligatoire, aucun rejeu | `commit_unknown_forces_reconciliation_and_blocks_activation`, `interrupted_dispatch_reopens_blocked_and_reconciles_without_replay` |
| F2-03 | `THREE_STRIKES` | 3 codes invalides consécutifs | code bloqué, compteur persisté avant annonce | redémarrage conserve le blocage ; renouvellement dirigeant | `auth_secret_slab_enforces_persistent_three_strikes_72h_epoch_and_60s_secret` |
| F2-04 | `INACTIVITY_10M` | `inject_lab_incident(Inactivity10m)` | session verrouillée, secrets masqués | seul le code dirigeant déverrouille | `inactivity_lock_blocks_mutations_until_the_director_unlocks`, `auditor_code_never_unlocks_the_inactivity_lock` |
| F2-05 | `AUDITOR_72H` | expiration de l'époque de délégation | session auditeur terminée, `AuditorExpired` | renouvellement par le dirigeant, pas de prolongation | `supervisor_detects_key_removal_and_auditor_expiry`, `d07_replay_does_not_extend_the_72h_window` |
| F2-06 | `EXPORT_INTERRUPTED` | coupure de publication | `INTERRUPTED_RECONCILIATION_REQUIRED`, approbation consommée | réconciliation explicite, aucune réécriture automatique | `mark_publication_interrupted`, tests Stage8 |
| F2-07 | `BACKUP_B_FAILED` | `inject_lab_incident(BackupBFailed)` | `BackupBState::Failed`, clôture bloquée | exports conservés, nouvelle tentative explicite | `backup_b_failure_is_proven_and_blocks_the_v1_closure` |
| F2-08 | `BACKUP_B_UNKNOWN` | coupure pendant `Backup B` | `BackupBState::Unknown`, `PendingUncertainty(BackupCommit)` | réconciliation avant clôture, zéro rejeu | `backup_b_unknown_outcome_blocks_closure_and_is_never_replayed_automatically` |
| F2-09 | `NETWORK_REFUSED` | `inject_lab_incident(NetworkRefused)` | découverte bloquée, phase inchangée | `HOST_ONLY` seulement si policy, réserves | `network_refusal_fails_the_stage6_run_before_any_asset_is_included` |
| F2-10 | `ELEVATION_REFUSED` | `inject_lab_incident(ElevationRefused)` | collecte élevée refusée, limites visibles | aucun succès par défaut, baseline bloquée | `elevation_refusal_blocks_the_host_baseline` |
| F2-11 | `SECRET_OUT_OF_BOUNDS` | révélation > 60 s, session > 600/4200 s | masquage, fin de session, buffer détruit | aucune récupération depuis `Clé B` | tests E5 `secret_*`, `supervisor_masks_the_export_secret_when_the_60s_deadline_is_reached` |
| F2-12 | `H26_INVALID` | déclaration H26 incomplète ou tardive | refus explicite, aucun verdict | correction avant baseline, pas de déclaration après clôture | `h26_declaration_rejects_incomplete_fields`, `h26_declaration_is_refused_after_the_baseline` |
| F2-13 | `IA_UNAVAILABLE` | absence de modèle/AL-3 | repli déterministe AL-1 | aucun appel réseau, aucune substitution de modèle | `alfred_boundaries`, `alfred_source_has_no_shell_network_or_secret_access` |

## 2. Règles

- Un état `UNKNOWN` n'est jamais un succès ni une absence d'effet.
- Une opération interrompue n'est jamais rejouée ; elle est réconciliée.
- Un incident de laboratoire est refusé hors `TEST` (`LAB_INCIDENTS_TEST_ONLY`).
- Les secrets sont masqués avant toute projection ou journal.
- Un incident bloquant interdit la clôture complète.

## 3. Limites

- Les incidents réseau et EC réels restent simulés (`SIMULATED_TEST_ONLY`) ; G-08 doit les rejouer sur le labo.
- Les pannes physiques de `Clé A`/`Clé B` ne sont pas qualifiées.
- Aucun incident IA réel n'est disponible tant que AL-3 n'est pas livré ; seul le repli déterministe est testé.

## 4. Références

- `crates/aak-adapters-sim/src/volume_store_and_key.rs` (`LabIncidentKind`).
- `src-tauri/src/orchestrator/mod.rs` (`inject_lab_incident`, superviseur, Stage8).
- `crates/aak-adapters-sim/tests/alfred_boundaries.rs`.
