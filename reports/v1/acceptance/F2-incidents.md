# F2 — Rapport d'incidents V1

Date : 13 novembre 2026
Statut : matrice couverte par tests ; aucune campagne matérielle G-08.

- 13 incidents documentés dans `docs/aak/f2/AAK_F2_Incidents_v1.md`.
- Les incidents de laboratoire sont refusés en `PRODUCTION` (`LAB_INCIDENTS_TEST_ONLY`).
- Aucun faux succès, aucun rejeu automatique, réconciliation obligatoire sur `UNKNOWN`.
- Tests : `f2_incident_matrix`, `commit_unknown_forces_reconciliation_and_blocks_activation`, `interrupted_dispatch_reopens_blocked_and_reconciles_without_replay`, `backup_b_unknown_outcome_blocks_closure_and_is_never_replayed_automatically`, `auditor_code_never_unlocks_the_inactivity_lock`.
- Limites : incidents réseau/EC réels simulés ; pannes physiques non qualifiées ; IA non livrée.
