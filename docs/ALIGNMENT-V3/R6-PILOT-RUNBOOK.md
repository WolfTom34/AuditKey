# R6 — Runbook du pilote 3 postes

Statut : **préparé, non exécuté**. R6 dépend de C1, du deuxième Mac, de Windows
`26300.9974`, des certificats et du LAN isolé.

## Prérequis

- C1 terminé sur `7e3170d`.
- Build V3 avec R1a/R2/R3/R4/R5.
- 3 postes réels, Clé A, code auditeur, H26 par poste.
- macOS 27.2.1 `26B131` + Windows 26H2 `26300.9974`.
- LAN isolé, aucun WAN.
- Données de commande réelles signées (pas de simulation).

## Parcours

1. Préparer la mission et la commande.
2. Déclarer 3 postes et au moins 3 pièces.
3. Auditer chaque poste séquentiellement, avec retrait/rebranchement de clé.
4. Enregistrer les décisions par constat.
5. Rapprocher le parc et vérifier les écarts.
6. Préparer, prévisualiser et valider le rapport 9 sections.
7. Publier, remettre le secret, Backup B, clôturer.

## Preuves

- Captures UI des 3 postes.
- Journaux sans secret.
- PDF 9 sections.
- Couverture hôte ≥ 70 %.
- Hash des preuves et rapport signé.

## Conditions d'arrêt

- Un secret dans un journal, rapport ou Backup B.
- Une couverture < 70 %.
- Un poste sans justification.
- Une donnée de commande simulée.
