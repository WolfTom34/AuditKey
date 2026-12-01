# R4 — Décisions de correction

Statut : **validé le 1er décembre 2026** (D12). UI et trace uniquement ; aucun pouvoir
d’exécution implicite.

## 1. Types de décision

| Décision | Effet | Réserve |
|---|---|---|
| `Corriger maintenant` | Crée une action à exécuter (EC si adaptateur qualifié, sinon action manuelle) | Non |
| `Plus tard` | Crée une action différée, visible au rapport | Oui, réserve de report |
| `Ne pas corriger` | Enregistre un refus motivé | Oui, réserve signée |

## 2. Autorité

- Un **auditeur** ou un **dirigeant** peut enregistrer une décision.
- `Ne pas corriger` exige une justification non vide.
- Le **dirigeant** valide le rapport final et l’ensemble des réserves.
- Une décision de l’auditeur ne peut pas être écrasée silencieusement : toute correction du
  dirigeant crée un nouvel événement, avec acteur, rôle, horodatage et motif.
- L’historique est append-only ; aucune décision antérieure n’est réécrite.

## 3. Contenu d’un enregistrement

```text
finding_rule_id
host_session_id / asset_id
decision: FIX_NOW | LATER | DO_NOT_FIX
actor_role: AUDITOR | DIRECTOR
justification
reserve_code (si LATER ou DO_NOT_FIX)
created_at_utc_s
previous_decision_id (si révision)
```

## 4. Règles produit

- Aucune correction automatique silencieuse.
- Une action `Corriger maintenant` n’est pas un succès : elle doit être confirmée, exécutée
  par un adaptateur qualifié et vérifiée indépendamment.
- `Plus tard` et `Ne pas corriger` ne bloquent pas la clôture du poste, mais restent visibles
  au rapport avec leur réserve.
- Une faille critique sans décision explicite bloque le statut `Complet` du poste.
- Alfred peut expliquer un constat critique, mais ne décide pas et ne signe pas.

## 5. UI

- Trois boutons explicites par constat : `Corriger maintenant`, `Plus tard`,
  `Ne pas corriger`.
- Champ de justification obligatoire pour `Ne pas corriger`.
- Bandeau de réserve visible sur le poste et dans le rapport.
- Aucun code interne aux niveaux 1–2 ; les identifiants techniques restent dans « Détails ».

## 6. Rapport

Chaque décision alimente la section 7 (`Décisions et plan d’action`) et, pour `Plus tard` /
`Ne pas corriger`, la section 8 (`Réserves, limites et points ouverts`). Le rapport signale
l’acteur et la validation du dirigeant.
