# R4-UI — Bilan du poste, module par module

Statut : **à implémenter**. Dépend de R2 et des événements de disposition de module.

## Écran

- Liste des 8 modules du poste actif.
- Pour chaque module : constats, preuves, priorité.
- Décisions : `Corriger maintenant`, `Plus tard`, `Ne pas corriger`.
- Justification obligatoire pour `Plus tard` / `Ne pas corriger`.
- Statut du poste : `À terminer — O05` ou `Complet` si O05 résolu.
- Alfred explique les constats critiques, sans décider.

## Événements requis

```text
Stage7ReviewModule { slot, module, disposition }
Stage7RecordDecision { slot, rule_id, decision, justification }
```

## Tests

- 8 modules, décisions tracées.
- `Ne pas corriger` crée une réserve.
- Un poste ne peut pas être `Complet` avec un module sans disposition.
- Aucun code interne aux niveaux 1–2.
