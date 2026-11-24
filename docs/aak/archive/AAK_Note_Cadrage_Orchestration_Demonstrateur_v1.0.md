# Alliance Audit Key — Note de cadrage et d'orchestration du démonstrateur

Version 1.0 — 9 novembre 2026
Statut: Cadrage validé pour la V1 de démonstration en laboratoire. Ne constitue ni une réception technique ni une qualification de production.
Remplace: Proposition v0.1 du 30 octobre 2026, archivée dans `docs/aak/archive/AAK_Note_Cadrage_Orchestration_Demonstrateur_v0.1.md`.

## 1. Objet et périmètre

Construire un démonstrateur intégré couvrant les étapes 3 à 8 : activation → présentation → déclarations et accès → audit réseau → audit local des postes → rapport, livrables, sauvegarde B et clôture.

La cible retenue est une **V1 de démonstration limitée** (décision Q3) :

- H01–H09 destinés à être exécutés réellement sur macOS 15 Apple Silicon ; l'hôte de développement actuel est macOS 27.2 et les tests macOS 15 restent à exécuter ;
- réseau et H10–H26 explicitement simulés et étiquetés ;
- rapport, livrables et export local vérifiés ;
- Windows 11 23H2 x64 comme seconde cible de référence, qualification à exécuter ;
- Backup B explicitement `SIMULATED` (décision Q2) ;
- aucune promesse de clôture complète ni de qualification de production.

Cette note ne gèle pas les six pseudocodes et ne remplace pas le registre unique de décisions `docs/aak/AAK_Decisions_2026-11-05.md` v2.0.

## 2. Autorité documentaire

Ordre de priorité :

1. `docs/aak/AAK_Decisions_2026-11-05.md` v2.0 (décisions consolidées du 5 et 9 novembre 2026).
2. `docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md` (politiques V1–V9).
3. `docs/aak/corpus/mise-a-jour-section-25-authentification-permissions.md` (A1–A7).
4. `docs/aak/corpus/reference-generale-v1-edition-travail.md` (spécification générale, non gelée, G01–G08).
5. `docs/aak/corpus/AAK_Modele_Donnees_Metier.md` et `AAK_Architecture_Fonctionnelle.md`.
6. Catalogues R/H, Export v2, Moteur de règles, Parcours V3, six pseudocodes et présente note.

`V2 Audit/` et `OLD_DOCS/` sont exclus et ne servent pas de référence. Toute contradiction doit être signalée, sans arbitrage silencieux.

## 3. Décisions consolidées Q1–Q11

| Réf. | Décision |
|---|---|
| Q1 | Windows 11 **23H2 x64** référence principale ; 25H2 non retenu. |
| Q2 | Point B reporté ; Backup B `SIMULATED` ; aucune clôture complète sur ce jeton. |
| Q3 | V1 de démonstration limitée (H01–H09 macOS réels, réseau/H10–H26 simulés, rapport/export local vérifiés). |
| Q4 | Doublures comptées en TEST, mais split réel/simulé obligatoire ; jamais « 70 % réel ». |
| Q5 | G-01 rédigé par l'ingénierie à partir des critères documentés ; seuls les nouveaux critères métier sont soumis au produit. |
| Q6 | Dernière exécution terminée = référence ; exécution interrompue ne remplace jamais ; historique conservé. |
| Q7 | Suppression vérifiée des données/traces de l'expérimentation après examen/réception. |
| Q8 | Dossier abandonné/jamais validé : conservation 12 mois après dernière activité, puis purge. |
| Q9 | Secret d'export : cycle simplifié 60 s pour la démo ; cycle Export v2 complet réservé à la V1 complète. |
| Q10 | Fournis : OUI, R-02, R-21, R-22, réseau labo, macOS 15, Windows 23H2/VM. Différés : EOL, CVE. |
| Q11 | Corpus dans `docs/aak/corpus/` avec index ; registre unique v2.0. |

## 4. Lots A à F

- **Lot A — Contrats communs** : réalisé (identifiants, ports, `CommitOutcome`, états, data model de référence).
- **Lot B — Parcours intégré 3 → 8** : réalisé en TEST ; V1 limitée en cours de validation.
- **Lot C — Services critiques réels** : C1–C6 réalisés avec réserves ; corrections 1A à faire (snapshot payload, Backup B, secret d'export, UI recovery, MAC credentials).
- **Lot D — Collectes et règles** : prochain lot ; D1 réalisé, D2–D6 à faire.
- **Lot E — Traitements et finalisation** : après D ; E1–E7.
- **Lot F — Réception** : après E ; configuration, matrice de tests, bilan de faisabilité.

## 5. Contrats à maintenir

- **Un seul modèle d'état** : `audit_id`, `operational_key_A_id`, `asset_id`, `scope_version`, `credential_epoch`, session.
- **Ports partagés** : `DEP-KEY`, `STORE`/`RECOVERY`, `AUTH`, `TIME`, `POLICY`, `RULES`, `EXECUTOR`, `SUPERVISOR`.
- **CommitOutcome** : `CONFIRMED`, `ALREADY_CONFIRMED`, `NO_EFFECT`, `UNKNOWN`, `CONFLICT` ; `UNKNOWN` bloque et impose réconciliation.
- **Données métier** : Audit, Session, Acteur, Actif, Preuve, Constat, Priorité, Action, Rapport, Périmètre, Fait, Règle, Décision, Journal, Réserve, Couverture, Périphérique clé.
- **Finalisation** : rapport validé ≠ publication vérifiée ≠ remise ≠ sauvegarde B ≠ clôture.

## 6. Politique de simulation

- Chaque doublure respecte l'interface du port cible et porte `origin: SIMULATED`, `environment: TEST` et l'hypothèse nommée.
- En `PRODUCTION`, tout composant ou résultat `SIMULATED` est refusé.
- Une démonstration TEST est un jalon, pas une preuve de faisabilité réelle.
- La couverture TEST distingue **réel** et **simulé** ; les seuils de réception utilisent le réel.

## 7. Scénario nominal

1. **Activation** : mission préparée, Envelope ID normalisé, activation unique, reprise pré-code limitée D01–D04.
2. **Présentation** : S01–S07, mode `PAS_A_PAS` / `COMPRENDRE` / `DETAILS`, handoff idempotent.
3. **Déclarations** : D01–D07, codes distincts, 3 échecs, 10 min, 72 h depuis D07, remise séparée.
4. **Réseau** : phase simulée dans la V1 limitée ; ScopeGuard, NET07 passif, R20 séparé, O09.
5. **Postes** : HST01, H01–H09 macOS réels ; H10–H26 simulés ; baseline P1, P2, P3.
6. **Rapport** : couverture 70 % hôte, réserves, split réel/simulé, validation dirigeant.
7. **Finalisation** : livrables locaux vérifiés, secret 60 s, Backup B `SIMULATED`, clôture `SIMULATED` sans promesse de production.

## 8. Incidents indispensables

- Retrait/perte de A : arrêt sûr, masquage, reprise depuis le dernier état confirmé.
- Commit interrompu/UNKNOWN : réconciliation avant toute mutation, aucun rejeu.
- Session verrouillée/délégation invalide : nouvelles opérations refusées.
- Refus d'élévation/collecteur absent : limites visibles, aucune conformité par défaut.
- Réseau refusé : aucun scan ; `HOST_ONLY` seulement si policy.
- Publication partielle/Backup B échoué : statut explicite, pas de clôture complète.

## 9. Réserves et travaux restants (G-01 à G-08)

| Réf. | Travail restant | Nature |
|---|---|---|
| G-01 | Registre détaillé contrôle→règle→faits→preuve→résultat→priorité | Spécification (Q5 A) |
| G-02 | Couverture détaillée, split réel/simulé, `Partial` non conforme par défaut | Développement |
| G-03 | Budget de finalisation, réservations, taille | Développement |
| G-04 | Adaptateurs multi-OS, tests Windows 23H2/macOS 15 | Tests/qualification |
| G-05 | Estimations de taille et réservations complètes | Spécification |
| G-06 | Dossiers non validés : 12 mois après activité (Q8) | Décision intégrée |
| G-07 | Matrice de traçabilité exigences→fonctions/tests | Documentation |
| G-08 | Campagnes de qualification matérielle/crypto/métier | Tests/qualification |

**Inputs différés** : EOL, CVE. H02/H23 restent `SpecifiedNotDelivered`/`Unknown`.
**Corrections 1A** : snapshot payload, Backup B `SIMULATED`, secret d'export, UI recovery, MAC credentials, activation avant gardes.

## 10. Réception

Critères de la V1 limitée :

- étapes 3 à 8 intégrées sur une même mission ;
- H01–H09 macOS réels (macOS 15 à qualifier) et preuves persistées ;
- réseau/H10–H26 simulés et étiquetés ;
- rapport/export local vérifiés, split réel/simulé ;
- incidents sans faux succès ni rejeu ;
- Backup B `SIMULATED` clairement identifié ;
- configuration et limites documentées ;
- G-01 à G-08 suivis avec responsable et critère de clôture.

La réception de la V1 limitée ne vaut ni réception de la V1 complète, ni qualification de production.

## 11. Références

- `docs/aak/AAK_Decisions_2026-11-05.md` v2.0
- `docs/aak/corpus/README.md`
- `docs/aak/AAK_Questionnaire_Verification_Implementation_V1_Consolidee.md`
- `docs/aak/AAK_Catalogue_Commandes_v2.md`
- `docs/aak/AAK_Catalogue_Remediations_v2.md`
- `docs/aak/AAK_Export_v2.md`
- `docs/aak/AAK_Moteur_de_Regles.md`
- `docs/aak/AAK_Parcours_Utilisateur_v3.md`
- `docs/aak/AAK_Etape_3...` à `AAK_Etape_8...`
- `docs/CONTEXT.md`, `docs/DESIGN.md`, `docs/PLAN.md`
