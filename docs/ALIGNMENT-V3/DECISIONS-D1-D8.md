# Décisions D1–D8 — Alignement V3

Statut : **validées le 1er décembre 2026** par le porteur produit.
Référence : `AAK-Alignement-V3-Plan-Robuste-2026-12-01.md`.

| ID | Sujet | Décision | Conséquence |
|---|---|---|---|
| **D1** | Cible du prochain jalon | Pilote P1 d'abord (étapes 3–8 + expérience), V3 complète ensuite | R6 clôt le pilote ; POST-PILOTE porte étape 9, licence, chiffrement au repos |
| **D2** | Étapes 1–2 dans l'app | Résumé de commande en lecture seule + confirmations ; flux e-commerce hors app | Pas d'écran de commande actif ; fiche entreprise et documents en lecture |
| **D3** | Étape 9 dans le pilote | Après le pilote, dans la cible V3 | Le pilote s'arrête au rapport avec une promesse explicite de suivi |
| **D4** | Licence 365 jours | Décision commerciale ; POST-PILOTE sauf engagement contractuel | Aucun écran « Licence expirée » avant arbitrage |
| **D5** | Code d'activation | DocuSign + code dirigeant pour le pilote | Pas de code imprimé sur carte en V1 |
| **D6** | Information vs consentement salariés | Information + D05 ; consentement seulement si le juridique l'exige | Aucun consentement généralisé sans validation juridique |
| **D7** | Durée du code auditeur | 72 h comme paramètre de politique | Renouvellement par le dirigeant ; révision possible |
| **D8** | Référence UI | Contrat UX provisoire V3 maintenant ; V24.6.4 pour R1b | R1a peut démarrer sans maquette ; habillage ensuite |

## Points laissés ouverts

- **D6** : validation juridique requise avant tout écran de consentement.
- **D4** : décision commerciale requise avant licence/expiration.
- **D8** : V24.6.4 et l'exemple PDF restent attendus pour R1b.

## Règle de changement

Toute modification de D1–D8 passe par un avenant daté dans ce fichier, avec impact sur
`TICKETS-R1-R6.md` et `ACCEPTANCE-PILOTE.md`.

## Avenants

Les décisions D9–D12 sont consignées dans `DECISIONS-D9-D12.md`.

**Avenant D20 (10 décembre 2026)** : D1, D3, D4 et D8 sont amendées pour R6.

- D1 : R6 couvre la cible V24.6.5, les 16 écrans, la 5e phase et la licence 365 j.
- D3 : l'étape 9 n'est plus post-pilote ; elle est dans R6.
- D4 : la licence 365 j n'est plus post-pilote ; elle est dans R6.
- D8 : la référence UI est V24.6.5, pas V24.6.4.
- Détail : `DECISIONS-D20-D28.md`.
