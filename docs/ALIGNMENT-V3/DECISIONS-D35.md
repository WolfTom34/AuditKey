# D35 — Gel des corrections EC à la soumission du rapport

Statut : **implémenté**, 11 décembre 2026.
Références : retour partenaire B-15, plan consolidé Lot 0.2.

## 1. Constat

Les quatre opérations EC (`propose`, `approve`, `execute`, `rollback`) acceptaient les phases
`Hosts` **et** `Report` sans regarder l’état du rapport. Après `Stage8SubmitCandidate` ou
`Stage8ValidateDirector`, une correction automatique pouvait encore modifier l’hôte et
invalider le candidat gelé ou le rapport validé.

## 2. Décision

Un garde unique `ensure_ec_report_not_frozen` s’applique aux quatre opérations :

- phase `Hosts` : autorisé ;
- phase `Report` : autorisé uniquement si `report_state ∈ {NotPrepared, ReviewRequired,
  DraftReady}` ;
- `AwaitingDirectorValidation` et `Validated` : refusé avec `EC_REPORT_FROZEN` ;
- toute autre phase : `STAGE7_NOT_CURRENT_PHASE`.

Après un renvoi en revue par le dirigeant (`ReviewRequired`), le cycle EC peut reprendre : le
candidat n’est plus gelé.

Le champ `report_state` reste la source autoritaire ; l’UI désactive les boutons EC avec le
motif, et le backend revalide.

## 3. Preuves

- `orchestrator` : après `Stage8SubmitCandidate`, les quatre événements EC retournent
  `EC_REPORT_FROZEN`.
- Les tests existants de la phase `Hosts` et du cycle EC restent verts.
- `cargo test -p aak-tauri --all-features --lib` : 232 tests OK.
- `cargo clippy --workspace --all-targets --features test-harness -- -D warnings` : OK.

## 4. Limite

Le garde protège le candidat soumis et le rapport validé. Une EC exécutée **avant** la
soumission reste possible et doit être intégrée au candidat ; `Stage8SubmitCandidate`
recalcule le digest et refuse un candidat modifié sans re-préparation.
