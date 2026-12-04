# Décision D14 — Classification 18 EC / 9 AM / 0 HV1

> **Amendement D15 (4 décembre 2026)** : REM23 est reclassée AM. La cible devient
> **17 EC / 10 AM / 0 HV1**. Les autres termes de D14 restent valides.

Statut : **validée par le porteur produit le 4 décembre 2026**.
Portée : classification des 27 remédiations du catalogue V1. Ne vaut pas qualification.

| Sujet | Décision |
|---|---|
| EC | 18 identifiants : REM01–REM07, REM09, REM11, REM12, REM14, REM16, REM17, REM19, REM20, REM21, REM22, REM23 |
| AM | 9 identifiants : REM08, REM10, REM13, REM15, REM18, REM24, REM25, REM26, REM27 |
| HV1 | 0 — les six anciennes HV1 sont reclassées : REM22/REM23 en EC, REM24–REM27 en AM guidées |
| Périmètre | Chaque EC est atomique : un paramètre exact, un OS/build qualifié ; le reste de l'identifiant reste AM |
| Classes | `REVERSIBLE` (13), `MAINTENANCE` (3 : REM07/21/22), `IRREVERSIBLE` (2 : REM09/23) |
| Redémarrage | Jamais automatique, y compris pour REM07/09/22/23 ; REM08 reste AM |
| Qualification | Une EC non qualifiée est `BLOCKED` et propose l'AM ; `SD` ≠ disponible |
| Source | `REMEDIATION-CLASSIFICATION-V3.md` |

Justification : le public cible (dirigeant, auditeur non administrateur) commet plus d'erreurs
en recopiant des commandes qu'en validant une action encadrée. L'EC apporte cible exacte,
pré-état, approbation unique, relecture indépendante et rollback ; l'AM ne borne rien.

Conséquences :

- `EcRemediationId` doit couvrir 18 actions et le masque de vérification doit être élargi.
- Le catalogue et le manifeste de capacités distinguent `EC spécifiée`, `EC livrée`,
  `EC qualifiée` et `AM guidée`.
- Les adaptateurs sont livrés par lots, Windows d'abord pour REM17/REM19.
- Aucune EC `IRREVERSIBLE` ne peut être exécutée sans clé de récupération ou chemin de
  récupération constructeur confirmé.

Références : `REMEDIATION-CLASSIFICATION-V3.md`, `docs/ACCEPTANCE-PRODUCTION.md`,
`docs/aak/corpus/AAK_Catalogue_Remediations_v2.md`.
