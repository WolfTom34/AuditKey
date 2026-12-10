# Backlog Alignement V3 — R0 à R6 et POST-PILOTE

Statut : proposition R0. Aucun ticket n'est ouvert avant validation R0.

## R0 — Cadrage

| ID | Tâche | Sortie |
|---|---|---|
| R0-01 | Journal D1–D8 | `DECISIONS-D1-D8.md` |
| R0-02 | Matrice V3 ↔ code | `MATRICE-V3-CODE.md` |
| R0-03 | Contrat UX provisoire | `CONTRAT-UX-PROVISOIRE.md` |
| R0-04 | Acceptance pilote | `ACCEPTANCE-PILOTE.md` |
| R0-05 | Isolation Phase C | `PHASE-C-ISOLATION.md` |
| R0-06 | Référence UI | **V24.6.5 validée (D20)** |

## R1a — Socle fonctionnel

| ID | Tâche | Dépendance |
|---|---|---|
| R1a-01 | Navigation 5 phases | R0 — **fait** |
| R1a-02 | Résumé commande/entreprise | D2 — **OK** (récap B1 ; O2 legacy non requis) |
| R1a-03 | Masquage des codes internes | R1a-01 — **fait** |
| R1a-04 | Alfred 3 niveaux modifiable | R1a-01 — **fait** |
| R1a-05 | Bandeaux `SIMULATED`/`UNKNOWN`/couverture | R1a-01 — **fait** |
| R1a-06 | Accessibilité de base | R1a-01 — **fait (automatisé)**, VoiceOver/NVDA à faire |
| R1a-07 | Tests UI/i18n | R1a-01 — **fait** (119 Vitest) |

## R1b — Cible V24.6.5 (16 écrans)

| ID | Tâche | Dépendance |
|---|---|---|
| R1b-01 | Design system | V24.6.5 — **fait (10 déc.)** |
| R1b-02 | Application aux 16 écrans | R1a — **vagues 1–5 faites** (`commande`, `activation`, `entreprise`, `auditeur`, `login`, `declaration`, `scan`, `carte`, `securite`, `postes`, `poste`, `remediation`, `cloture`, `rapport`, `missions`, `expired`) |
| R1b-03 | Licence 365 j et 5e phase | R1b-02 — **contrats faits** ; écrans de suivi en vague 6 |
| R1b-04 | Validation visuelle, FR/EN et accessibilité | R1b-02 — en attente des vagues |


## R2 — Multi-postes

| ID | Tâche | Dépendance |
|---|---|---|
| R2-01 | `HostSession` state machine | R0 — **blueprint validé** |
| R2-02 | Baseline par poste | R2-01 — **fait** |
| R2-03 | Liste/statuts des postes | R2-02 — **fait** |
| R2-04 | Agrégation couverture | R2-02 — **fait** |
| R2-05 | Reprise/retrait clé | R2-01 — **partiel** (blocage testé) |
| R2-06 | Tests 3 postes | R2-05 — **fait** |
| R2-07 | Identité poste hostname + matériel | R2-01 — **fait** |
| R2-08 | Historique de décision append-only | R2-04 — **fait** |

## R3 — Parc et carte

| ID | Tâche | Dépendance |
|---|---|---|
| R3-01 | Modèle pièce/appareil | R2 — **fait** |
| R3-02 | États déclaré/observé/confirmé | R3-01 — **fait** |
| R3-03 | Carte et renommage | R3-01 — **fait** |
| R3-04 | Glisser-déposer | R3-03 — **fait** |
| R3-05 | Écarts déclaré/observé | R3-02 — **fait** (sync explicite) |
| R3-06 | Rapprochement MAC/nom/série | R3-02 — **fait** (core) |

## R4 — Bilan module par module

| ID | Tâche | Dépendance |
|---|---|---|
| R4-01 | Mapping 26 contrôles → 8 modules | R2 — **fait** |
| R4-02 | Corriger / Plus tard / Ne pas corriger | R4-01 — **fait** |
| R4-03 | Aide Alfred par constat critique | R4-02 — **fait** (local statique) |
| R4-04 | Traçabilité décisions | R4-02 — **fait** |
| R4-05 | Statut poste | R4-04 — **fait** |

## R5 — Rapport 9 sections

| ID | Tâche | Dépendance |
|---|---|---|
| R5-01 | `ReportPresentation` | R2–R4 — **fait** |
| R5-02 | 9 sections | R5-01 — **fait** |
| R5-03 | Version interne / partageable | R5-01 — **fait** |
| R5-04 | Aperçu avant export | R5-02 — **fait** |
| R5-05 | PDF après code dirigeant | R5-02 — **fait** |
| R5-06 | Tests expurgation | R5-03 — **fait** |

## EC-18 — Extension des remédiations exécutables

Décision : `DECISIONS-D14.md`, amendée par `DECISIONS-D15.md` — cible **17 EC / 10 AM / 0 HV1**.
Registre : `REMEDIATION-CLASSIFICATION-V3.md`.

| ID | Tâche | Dépendance |
|---|---|---|
| EC18-00 | Figer le registre 17/10/0, les paramètres et les classes | D14/D15 — **fait** |
| EC18-01 | Harnais de qualification (pré-état, relecture, rollback) | EC18-00 — **partiel** (tests par famille, campagne lab à faire) |
| EC18-02 | Étendre `EcRemediationId` et le masque de vérification | EC18-00 — **fait** |
| EC18-03 | Adaptateurs réversibles : REM16, REM19, REM14, REM12, REM20, REM11, REM17 | EC18-02 — **fait** (REM17 macOS NA, REM19 macOS UN) |
| EC18-04 | Adaptateurs maintenance : REM07, REM21, REM22 | EC18-03 — **fait** (REM21 Windows `UNAVAILABLE:7`) |
| EC18-05 | Adaptateurs irréversibles : REM09 | EC18-04 — **partiel** (BitLocker Windows livré ; macOS `UNAVAILABLE`, repli AM) |
| EC18-06 | UI : badges de classe, paramètre exact, confirmations renforcées | EC18-03 — **fait** (cibles typées, badge, paquets) |
| EC18-07 | AM guidées : REM08, REM10, REM13, REM15, REM18, REM23, REM24–REM27 | EC18-00 — **fait** (10 fiches, aucun bouton d’exécution) |
| EC18-08 | Acceptance par OS/build et revue Security | EC18-03…07 — **partiel** (pré-état macOS, `apply` bloqué faute de cible jetable) |
| EC18-09 | Catalogue, manifeste, rapport et matrice alignés | EC18-08 — **partiel** (docs/manifeste alignés, qualification à faire) |

## R6 — Essai réel

| ID | Tâche | Dépendance |
|---|---|---|
| R6-01 | Campagne 3 postes | R1–R5 |
| R6-02 | Captures/journaux/PDF | R6-01 |
| R6-03 | Preuves d'acceptance | R6-01 |
| R6-04 | Profil PRODUCTION | Phase C |

## POST-PILOTE — V3 complète

| ID | Tâche | Dépendance |
|---|---|---|
| POST-PILOTE-01 | ~~Étape 9~~ | **R6 (D20)** |
| POST-PILOTE-02 | ~~Licence 365 j~~ | **R6 (D22)** |
| POST-PILOTE-03 | Chiffrement au repos | R6 |
| POST-PILOTE-04 | R02/H11/R10/R24 | R6 |
| POST-PILOTE-05 | Alfred complet | R1 |
| POST-PILOTE-06 | H04-A UX | R1 |
| POST-PILOTE-07 | ~~Licence à acheter~~ | **R6 (D22)** |
| POST-PILOTE-08 | Rétention 12 mois | R6 |
