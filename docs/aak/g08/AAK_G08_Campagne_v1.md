# AAK — Campagne G-08 et F1 V1 complète

Version : 1.0 — 15 novembre 2026
Statut : plan de campagne ; aucune exécution effectuée.

## 1. Préconditions

- `scripts/check-v1-complete-inputs.sh` retourne `READY`.
- Builds macOS 27.2.1 (26B131) et Windows 11 26H2 26300.9974 figées.
- Laboratoire isolé, snapshots et rollback disponibles.
- Table minimale de support OS fournie ; CVE hors produit.
- T3 et export qualifiés selon le profil retenu.
- Aucune incertitude de commit en attente.

## 2. Campagnes F1

| Campagne | Cible | Critère |
|---|---|---|
| F1-MAC | macOS 27.2.1 (26B131) Apple Silicon | parcours 3 → 8 nominal, export, clôture |
| F1-WIN | Windows 11 26H2 x64 | parcours 3 → 8 nominal, export, clôture |
| F1-RESUME | Les deux | reprise après interruption, aucun rejeu |
| F1-INCIDENT | Les deux | matrice F2 rejouée |

Chaque campagne produit : commandes, versions OS, captures d’état, SHA-256 des preuves, verdict et réserves.

## 3. Campagnes G-08

| Fonction | Scénario | Preuve attendue |
|---|---|---|
| Réseau NET02–NET08 | découverte sur labo isolé | paquets/journaux, scope, NET07 zéro émission |
| R01–R24 | contrôles réseau | résultat par contrôle, POLICY_UNRESOLVED explicite |
| H01–H26 | collecte locale macOS/Windows | support, qualité, preuve, statut par OS |
| REM01–REM06 | EC qualifiées ou AM | pré-état, approbation, vérification indépendante |
| Export T1–T7 | PDF, JSON, signature, lecteur | relecture exacte, axes séparés |
| Backup B | réelle TEST puis production | restauration vérifiée, secret exclu |
| Clôture E7 | `COMPLETE` | toutes les gates `PASSED` |
| Incidents F2 | 13 scénarios | état attendu, non-rejeu, réconciliation |

## 4. Format de preuve

Chaque preuve contient :

- identifiant de campagne ;
- OS, build, architecture ;
- date UTC et source de temps ;
- commande/opération exacte ;
- résultat observé ;
- résultat attendu ;
- verdict `PASS`, `FAIL`, `BLOCKED`, `NOT_RUN` ou `N/A` ;
- SHA-256 de l’artefact ;
- réserve éventuelle.

## 5. Arrêt

La campagne s’arrête immédiatement si :

- build non conforme ;
- OS non qualifié ;
- périmètre réseau ambigu ou public ;
- élévation non autorisée ;
- résultat `UNKNOWN` non réconcilié ;
- secret exposé ;
- gate `COMPLETE` non satisfaite.

## 6. Sorties

- `reports/v1/complete/g08/` : preuves par campagne ; gabarits `C-*.md` et index `README.md`.
- `reports/v1/complete/AAK_G08_Resultats_v1.md` : synthèse et verdict.
- Manifeste de capacités mis à jour.
- `ClosureRecord` `COMPLETE` seulement si toutes les gates passent.

## 7. Limites

Ce document ne remplace pas l’exécution. Aucun `PASS` n’est déclaré sans preuve datée sur la build cible.
