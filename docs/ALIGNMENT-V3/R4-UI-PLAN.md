# R4-UI — Bilan du poste, module par module

Statut : **à implémenter**. Dépend de R2 et des événements de disposition de module.

## Écran

- Liste des 8 modules du poste actif.
- Pour chaque module : constats, preuves, priorité.
- Décisions : `Corriger maintenant`, `Plus tard`, `Ne pas corriger`.
- Justification obligatoire pour `Plus tard` / `Ne pas corriger`.
- Statut du poste : `À terminer — O05` ou `Complet` si O05 résolu.
- Alfred explique les constats critiques, sans décider.

## Événements

```text
Stage7RecordDecision { slot, rule_id, decision, justification }   // implémenté
Stage7ReviewModule { slot, module, disposition }                   // à faire
```

## État

- Liste des 8 modules et constats : **fait**.
- Décisions `Corriger` / `Plus tard` / `Ne pas corriger` : **fait**.
- Justification obligatoire : **fait**.
- Attribution au poste : **fait**.
- Réserve `Plus tard` / `Ne pas corriger` : **fait** (via R2-5).
- `Stage7ReviewModule` persistant : **fait** (masque revu, snapshot v7).
- Alfred par constat critique : **fait** (explication locale statique).

## Tests

- Décision attribuée au bon poste.
- `Ne pas corriger` sans justification refusé.
- `Ne pas corriger` avec justification crée une réserve.
- 8 modules affichés.
- Aucun code interne aux niveaux 1–2.
