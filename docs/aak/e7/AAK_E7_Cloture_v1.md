# AAK E7 — Checklist de clôture V1 et `ClosureRecord`

Version : 1.0 — 13 novembre 2026
Statut : implémenté en `TEST` ; la clôture complète reste refusée tant que F1/G-08 ne sont pas exécutés.

## 1. Portée

E7 ajoute une checklist explicite et un enregistrement de clôture signé par le dirigeant. Deux profils existent :

| Profil | Règle |
|---|---|
| `DEMO` | Accepte les gates `DEFERRED` ou `PASSED_WITH_RESERVE` **uniquement** si un code de réserve explicite est enregistré. Refuse `MISSING` et `FAILED`. |
| `COMPLETE` | Exige que **toutes** les gates soient `PASSED`. Toute gate différée, manquante ou en échec bloque la clôture avant toute opération sur `Clé B`. |

Le profil est fixé dans `MissionConfig.closure_profile` (défaut `DEMO`, surchargeable par l'IPC `closureProfile`).

## 2. Gates

| Gate | Source | `DEMO` attendu |
|---|---|---|
| `REPORT_VALIDATED` | digest du rapport validé | `PASSED` |
| `DELIVERABLES_PUBLISHED_VERIFIED` | export `PUBLISHED_VERIFIED` + livrables obligatoires relus | `PASSED` |
| `SECRET_DESTROYED` | buffer du secret détruit | `PASSED` |
| `BACKUP_VERIFIED` | `Backup B` vérifiée ou simulée | `PASSED` / `PASSED_WITH_RESERVE(806)` |
| `NO_PENDING_UNCERTAINTY` | aucune incertitude de commit | `PASSED` |
| `NO_BLOCKING_INCIDENT` | aucun incident bloquant | `PASSED` |
| `CAPABILITY_MANIFEST_COMPLETE` | manifeste de capacités valide | `PASSED` |
| `F1_MAC_OS_PASSED` | rejeu macOS 27.2 | `DEFERRED(801)` |
| `F1_WINDOWS_PASSED` | rejeu Windows 11 26H2 | `DEFERRED(801)` |
| `F2_INCIDENTS_COVERED` | matrice F2 | `PASSED_WITH_RESERVE(802)` |
| `F3_BILAN_SIGNED` | bilan F3 | `PASSED_WITH_RESERVE(803)` |
| `RETENTION_APPLIED` | fenêtre fournie par `POLICY` | `PASSED` ou `DEFERRED(804)` |
| `DELETION_PLAN_RECORDED` | plan de suppression | `PASSED_WITH_RESERVE(805)` |
| `QUALIFICATION_COMPLETE` | campagnes G-08 | `DEFERRED(807)` |

## 3. Codes de réserve

| Code | Sens |
|---|---|
| 801 | F1 macOS/Windows non exécuté (OD-3). |
| 802 | F2 couvert par tests seulement, incidents réels non rejoués (G-08). |
| 803 | F3 établi mais non signé par une autorité externe ; V1 complète non réceptionnable. |
| 804 | Fenêtre de rétention non fournie par `POLICY`. |
| 805 | Plan de suppression documenté, suppression différée à la fin de la rétention. |
| 806 | `Backup B` simulée (V1 limitée) ou réelle limitée aux données `TEST` (OD-12). |
| 807 | Qualification G-08 non exécutée. |
| 808 | `Backup B` pas encore exécutée au moment de la checklist informative. |

## 4. `ClosureRecord`

```json
{
  "schemaVersion": 1,
  "auditId": [17, ...],
  "closedAtUtcS": 1790000000,
  "profile": "DEMO",
  "gates": [{ "gate": "REPORT_VALIDATED", "status": "PASSED", "detailCode": 0 }],
  "reserves": [801, 802, 803, 805, 807],
  "signatory": 2,
  "retentionExpiresUtcS": null
}
```

- Écrit sur `Clé A` sous `closure_<audit>_<asset>.json` avec fsync et relecture, puis commit `ArtifactKind::ClosureRecord`.
- Aucun secret, code ou identifiant personnel n'y figure.
- À la réouverture d'une mission close, le record est relu depuis `Clé A`, revalidé, et son absence rend la réouverture impossible (`CLOSURE_RECORD_MISSING`).
- La clôture `COMPLETE` est pré-vérifiée **avant** l'exécution de `Backup B` ; une gate différée renvoie `CLOSURE_GATE_NOT_PASSED` sans consommer l'approbation.

## 5. Rétention et suppression

- La rétention contractuelle court à partir de la validation finale. La valeur exacte reste fournie par `POLICY` : sans valeur, la gate est `DEFERRED(804)` en démonstration.
- Aucune suppression n'est exécutée à la clôture. Le plan de suppression (`AAK_E7_Plan_Suppression_v1.md`) décrit les conditions, les preuves à conserver et l'autorisation requise.
- `aak_core::deletion` fournit `DeletionPlan` et `DeletionRecord` : un résultat `Simulated` ne vaut jamais succès, `Unknown` exige une réconciliation, et une exception de preuve de recette ne peut pas couvrir des données d'expérimentation.
- `Backup B` ne contient jamais le secret de remise.

## 6. Tests

- `closure_checklist_is_explicit_and_demo_closure_persists_a_record`
- `complete_closure_is_refused_before_backup_when_a_gate_is_deferred`
- `reopened_closed_mission_requires_a_valid_closure_record`
- `demo_accepts_deferred_gates_and_complete_refuses_them`
- `duplicate_gates_are_refused`

## 7. Limites

- Aucune gate `F1`, `QUALIFICATION` ou rétention réelle n'est revendiquée.
- La signature du record est portée par l'acteur dirigeant authentifié ; aucune signature cryptographique externe n'est ajoutée en V1.
- Le format du record est versionné (`schemaVersion: 1`) ; toute évolution incompatible devra être refusée explicitement.
