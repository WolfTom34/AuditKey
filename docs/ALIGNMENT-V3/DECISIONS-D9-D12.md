# Décisions D9–D12 — Alignement V3

Statut : **validées le 1er décembre 2026** ; D9 complétée par l'avenant B1 du
9 décembre 2026 (format signé = legacy TEST, B1 = PRODUCTION).
Complètent `DECISIONS-D1-D8.md` sans les modifier.

| ID | Sujet | Décision | Conséquence |
|---|---|---|---|
| **D9** | Fichier de commande signé | Deux fichiers livrés sur Clé A : `order/commande.json` et `order/commande.sig.json`. Signature Alliance vérifiée hors ligne avec une clé publique épinglée. Une signature absente ou invalide **bloque l'activation**. | O0 définit le schéma et le format exact ; O2 implémente le vérificateur ; R1a-02 affiche le récapitulatif en lecture seule |
| **D10** | C0 / C1 et builds | C1 s'exécute sur le build gelé `7e3170d`. Le profil pilote utilise le build V3 ultérieur. La règle « même build » est remplacée par une régression ciblée sur le delta. | `PHASE-C-ISOLATION.md` §6 fait foi ; aucun merge V3 dans C1 |
| **D11** | R2 — audit multi-postes | Un seul poste actif à la fois. Auto-rattachement conservé : hostname + identifiant matériel concordants, candidat unique, aucune contradiction ; sinon confirmation humaine. `Complet` reste `POLICY_UNRESOLVED`. | UI et rapport affichent `À terminer` avec réserve `O05` ; `Complet` n'est jamais revendiqué sans arbitrage |
| **D12** | R4/R5 — décisions et rapport | Un auditeur ou un dirigeant peut décider `Corriger`, `Plus tard`, `Ne pas corriger`. `Ne pas corriger` exige une justification et crée une réserve signée. Le dirigeant valide le rapport et les réserves. Les 9 sections du rapport sont figées. | `R4-DECISIONS.md` et `R5-REPORT.md` font foi ; aucune décision silencieuse |

## Avenant B1 — 9 décembre 2026

D9 ne s'applique plus qu'au format signé **TEST** (`commande.json` + `commande.sig.json`).
Le chemin PRODUCTION B1 utilise `commande.age` + `order-identity.age`, chiffrés, sans
signature Alliance. Le contrat de référence est `ORDER-PROTECTION-CONTRACT.md` ;
`O2-PRODUCTION-CHECKLIST.md`, `ORDER-FILE-CONTRACT.md` et `ORDER-SIGNING-POLICY.md`
sont marqués legacy/test.

## Avenants

Toute modification de D9–D12 passe par un avenant daté dans ce fichier, avec impact sur :

- `TICKETS-R1-R6.md` ;
- `R2-HOST-SESSION.md` ;
- `R4-DECISIONS.md` ;
- `R5-REPORT.md` ;
- `ACCEPTANCE-PILOTE.md`.

## Points encore ouverts

- **D9** : format de signature produit par le mécanisme interne Alliance, clé publique et
  procédure de rotation. En attente d'un exemple signé.
- **D11** : `O05` reste ouvert ; aucune date d'arbitrage.
- **D12** : le dirigeant peut-il revenir sur une décision `Ne pas corriger` enregistrée par
  l'auditeur ? La règle retenue est : nouvel événement tracé, jamais d'écrasement silencieux.
