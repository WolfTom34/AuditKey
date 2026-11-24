# E7 — Checklist de clôture et `ClosureRecord`

Date : 13 novembre 2026
Statut : implémenté en `TEST` ; clôture complète refusée.

- 14 gates : rapport validé, livrables relus, secret détruit, `Backup B`, incertitude, incident bloquant, manifeste de capacités, F1 macOS/Windows, F2, F3, rétention, plan de suppression, G-08.
- Profil `DEMO` : gates différées ou réservées acceptées seulement avec un code de réserve (801–808).
- Profil `COMPLETE` : toutes les gates `PASSED` ; refus `CLOSURE_GATE_NOT_PASSED` avant toute opération `Clé B` tant que F1/G-08 sont différés.
- `ClosureRecord` schéma 1 persisté sur `Clé A` (`closure_<audit>_<asset>.json`), relecture et validation à la réouverture ; absence = `CLOSURE_RECORD_MISSING`.
- Plan de suppression : `docs/aak/e7/AAK_E7_Plan_Suppression_v1.md`, aucune suppression exécutée.
- Tests : `closure_checklist_is_explicit_and_demo_closure_persists_a_record`, `complete_closure_is_refused_before_backup_when_a_gate_is_deferred`, `reopened_closed_mission_requires_a_valid_closure_record`, `demo_accepts_deferred_gates_and_complete_refuses_them`, `duplicate_gates_are_refused`.
- Limites : F1 et G-08 non exécutés ; rétention réelle dépend de `POLICY` ; pas de signature cryptographique externe.
