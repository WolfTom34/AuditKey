# AAK — Runbook de démonstration V1 limitée

Version : 1.0 — 13 novembre 2026
Mode : `TEST` uniquement. Aucune qualification de production.

## 1. Prérequis

- Deux dossiers montés : `Clé A` et `Clé B`.
- Mode `TEST`, OS cible macOS ou Windows.
- Aucun accès Internet requis.
- Les secrets de démonstration sont fournis séparément, jamais dans ce document.

## 2. Parcours 3 → 8

1. **Activation** : saisir l’Envelope ID contractuel, vérifier l’état `Presentation`.
2. **Présentation** : parcourir S01–S07, confirmer un mode d’accompagnement.
3. **Déclarations** : D01 entreprise/risque, D02 auditeur, D03 périmètre, D04 code dirigeant, D05 confirmation, D06 code auditeur, D07 entrée auditeur.
4. **Réseau** : approuver le plan, lancer la phase réseau simulée, vérifier les actifs observés.
5. **Postes** : lancer la baseline, vérifier la couverture et les réserves.
6. **Rapport** : préparer le rapport, soumettre le candidat, valider avec un code dirigeant frais.
7. **Livrables** : publier, vérifier T1.1, révéler le secret 60 s, remettre le paquet TEST, fermer le secret.
8. **Backup B / clôture** : exécuter `Backup B` (simulée par défaut), fermer la mission, vérifier le `ClosureRecord` et les réserves.

## 3. Incidents à rejouer

- retrait de `Clé A` ;
- `COMMIT_UNKNOWN` et réconciliation ;
- verrou d’inactivité 10 min ;
- expiration 72 h ;
- refus réseau ;
- refus d’élévation ;
- échec `Backup B` ;
- secret hors bornes ;
- H26 invalide.

Chaque incident doit produire un état explicite, sans rejeu automatique.

## 4. Ce qu’il est interdit de revendiquer

- Une preuve réseau ou EC réelle.
- Une qualification macOS 27.2 / Windows 11 26H2.
- Une signature T3-HW ou une non-exportabilité matérielle.
- Une clôture `COMPLETE`.
- Une récupération de production depuis `Clé B`.
- Un effacement absolu des données.
- Une conformité par défaut.

## 5. Sortie attendue

Mission `CLOSED`, `ClosureRecord` `DEMO` avec réserves 801–808, export `PUBLISHED_VERIFIED` en `TEST`, `Backup B` `SIMULATED` ou `VERIFIED` en `TEST`, UI en lecture seule.

## 6. Nettoyage

Les données de démonstration restent sur les supports de laboratoire jusqu’à la décision de fin de campagne. La suppression suit `AAK_E7_Plan_Suppression_v1.md` ; aucune suppression n’est exécutée par l’application.
