# AAK — Alignement V3

Ce dossier porte le chantier produit/UX **Alignement V3**, séparé de la Phase C
sécurité/acceptance.

| Document | Objet |
|---|---|
| `DECISIONS-D1-D8.md` | Journal des décisions validées le 1er décembre 2026 |
| `MATRICE-V3-CODE.md` | État V3 ↔ code au HEAD `7e3170d` |
| `CONTRAT-UX-PROVISOIRE.md` | Historique R1a ; remplacé par V24.6.5 (D20) |
| `ACCEPTANCE-PILOTE.md` | Critères de sortie du pilote P1 |
| `TICKETS-R1-R6.md` | Backlog séquencé et dépendances |
| `PHASE-C-ISOLATION.md` | Règles de séparation avec la Phase C |
| `ACCESSIBILITY-R1A.md` | Périmètre accessibilité automatisé et vérifications manuelles |
| `DECISIONS-D9-D12.md` | Commande B1 / signature legacy, C0/C1, R2, R4/R5 |
| `R2-HOST-SESSION.md` | Blueprint multi-postes |
| `R4-DECISIONS.md` | Décisions Corriger / Plus tard / Ne pas corriger |
| `R5-REPORT.md` | Structure figée des 9 sections |
| `R3-PARC.md` | Blueprint pièces, appareils et carte |
| `ORDER-FILE-CONTRACT.md` | O0 — contrat legacy de la commande signée (TEST) |
| `R4-UI-PLAN.md` | R4-UI — bilan du poste module par module |
| `R6-PILOT-RUNBOOK.md` | R6 — runbook du pilote 3 postes |
| `ORDER-SIGNING-POLICY.md` | Politique de signature Alliance (legacy O2, TEST) |
| `order-keys.toml` | Clés publiques legacy O2 (TEST uniquement) |
| `key-ceremony.md` | Cérémonie O2 legacy, rotation, révocation |
| `test-vectors/` | Vecteurs legacy O2 valide, altéré, clé inconnue |
| `DECISIONS-D13.md` | Politique de signature Alliance (legacy O2) |
| `O2-PRODUCTION-CHECKLIST.md` | Legacy TEST — signature Alliance optionnelle ; B1 est le chemin PRODUCTION |
| `PILOT-PREP-CHECKLIST.md` | Préparation R6, polissage et accessibilité |
| `EC-WINDOWS-KIT.md` | Pré-état et procédure EC Windows |
| `UI-FINAL-REVIEW.md` | Revue UI et accessibilité de clôture |
| `R6-PILOT-PLAN.md` | Topologie, postes et preuves du pilote 3 postes |
| `R6-PILOT-RUNBOOK.md` | Runbook d'exécution R6 et préflight |
| `R6-EVIDENCE-TEMPLATE.md` | Modèle des preuves de campagne |
| `ACCESSIBILITY-MANUAL-R6.md` | Protocole VoiceOver/NVDA, zoom et contrastes |
| `DECISIONS-D14.md` | Classification 18 EC / 9 AM / 0 HV1 |
| `DECISIONS-D15.md` | Amendement : REM23 reclassée AM (17 / 10 / 0) |
| `DECISIONS-D16.md` | Qualification EC compilée, sans clé dédiée |
| `DECISIONS-D17.md` | Helper lié à l’application signée et à l’approbation |
| `DECISIONS-D18.md` | Provenance et staging des paquets REM07/REM22 |
| `DECISIONS-D19.md` | B1 remplace O2 en PRODUCTION, sans clé Alliance |
| `DECISIONS-D20-D28.md` | Cible V24.6.5, B1 V2, licence, suivi et périmètre R6 |
| `R1B-PLAN.md` | Plan directeur d’intégration de la maquette |
| `R1B-CONFORMITY-MATRIX.md` | Matrice des 16 écrans et des invariants |
| `ORDER-V2-CONTRACT.md` | `AAK-ORDER-V2` et bloc `company` |
| `LICENSE-AND-FOLLOWUP.md` | Licence 365 j, séquence et suivi |
| `RISK-POLICY-D21.md` | Politique risque / priorité / score / points |
| `REVIEW-FINAL-2026-12-10.md` | Revue finale, correctifs et réserves |
| `REMEDIATION-CLASSIFICATION-V3.md` | Q0 — registre, périmètres EC et classes de risque |
| `EC-PACKAGE-CATALOG.md` | P7 — catalogue des paquets signés REM07/REM22 |
| `EC-BACKUP-TARGETS.md` | REM21 — catalogue des cibles de sauvegarde macOS |
| `QUALIFICATION-PROTOCOL.md` | Option A — preuve par action, manifeste compilé |
| `EC-QUALIFICATION-KIT.md` | Kit E5 — collecte des preuves et génération du manifeste |
| `MACOS-EC-HELPER.md` | Helper privilégié de session macOS |
| `QUALIFICATION-STATUS.md` | Q3/Q4 — pré-état macOS, 0 action qualifiée |
| `NETWORK-POLICY-DECISIONS.md` | Décisions Lot 4 — R02/R06/R07/R08/R11–R13/R24, R03, élévation |
| `LOT5-RELEASE-READINESS.md` | Lot 5 — dry-run PR8 et matrice des blocages externes |
| `DECISIONS-F3-H11-R02-R13.md` | Décisions F3 — H11 metadata-only, R02 hors V1, règle R13 |
| `UX-COMMANDE.md` | Décisions UX de protection de la commande client |
| `ORDER-KEY-UPLOAD-CONTRACT.md` | H3 — contrat d'envoi de la clé publique au site |
| `ACCEPTANCE-H6-MANUAL-MACOS.md` | Runbook de pré-acceptation manuelle macOS |
| `ACCEPTANCE-H6-PROVISIONAL.md` | Pré-acceptance macOS provisoire, non signée |
| `ORDER-KEY-UPLOAD-CONFORMANCE.md` | Kit de conformité H3 (fixtures et attentes HTTP) |
| `ORDER-PROTECTION-CONTRACT.md` | Déchiffrement `commande.age` dans l'application AAK |
| `REPORT-PROTECTION-DESIGN.md` | Blueprint U11 de protection du rapport |
| `adr/ADR-REPORT-CONTAINER.md` | ADR conteneur AAKRP1 |
| `adr/ADR-REPORT-ARCHIVAL-TRUST.md` | ADR ouverture d'archive après 168 h |
| `adr/ADR-REPORT-KEY.md` | ADR clé de rapport `K_report` |

## Règles

- Aucun code produit n'est modifié avant validation R0.
- La maquette V24.6.5 est la cible ; le contrat UX provisoire reste l'historique R1a. Il s'appuie sur
  V3 et l'annexe de la revue.
- R1 est scindé en R1a (fonctionnel) et R1b (cible V24.6.5, 16 écrans).
- La Phase C reste en attente ; aucun tag de release n'est créé.

## Référence

- Plan robuste : `/Users/tomwolf/.opencode/plan/AAK-Alignement-V3-Plan-Robuste-2026-12-01.md`
- Parcours : `docs/aak/corpus/AAK_Parcours_Utilisateur_v3.md`
- Revue : `revue-code-AuditKey-V1.1.26-11-2026.md`
- Code : `7e3170d`
