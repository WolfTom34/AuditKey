# AAK — Registre unique des décisions produit et techniques

Version: 2.0
Date: 9 novembre 2026
Statut: Registre unique consolidé — décisions antérieures, V1–V9, A1–A7, réponses Q1–Q11 et Questionnaire V1
Source de suivi: Open-Memex, scope projet AuditKey (décisions du 5 et 9 novembre 2026)

## 0. Historique et autorité

| Version | Date | Contenu |
|---|---|---|
| v1.0 | 5 novembre 2026 | Archive initiale des décisions Q-012, Q-019, OPEN-*, première tranche et finalisation. |
| v1.1 | 5 novembre 2026 | Corrections de conversation référencées par le Questionnaire V1 ; aucun fichier séparé n'a été retrouvé. |
| **v2.0** | **9 novembre 2026** | **Registre unique : décisions v1.0 conservées, V1–V9 et A1–A7 référencées, réponses Q1–Q11, 74 réponses au Questionnaire V1, statut 1A corrigé, registre des écarts et index du corpus.** |

Ce document est la référence unique des décisions de consolidation. Il ne remplace pas les pseudocodes, les catalogues, le modèle métier ni les contrats spécialisés ; il fixe les choix et référence les documents qui les portent. Les décisions déjà validées ne sont pas rouvertes.

## 1. Objet

Ce registre archive les décisions prises pour débloquer les lots C → F et la première tranche réelle du démonstrateur AAK. Il consolide les décisions du 5 novembre 2026, les politiques V1–V9, les décisions A1–A7 et les réponses au Questionnaire de vérification V1. Il distingue explicitement :

- les **décisions produit** closes ;
- les **travaux de spécification, développement et qualification** restants (G-01 à G-08) ;
- les **inputs externes** fournis ou différés ;
- les **écarts d'implémentation** constatés dans le code.

## 2. Décisions Q-012, Q-019 et OPEN-DELIVERY (v1.0, conservées)

| ID | Décision | Conséquence |
|---|---|---|
| **Q-012** | `TimePort` lit l'horloge UTC/monotone du poste hôte. En `TEST`, la source est marquée `LabSystemClock` / `Simulated`. En `PRODUCTION`, elle n'est pas `AuthenticatedHardware` : `observe_qualified_time` retourne `Uncertain` ou `POLICY_UNRESOLVED`, et les fonctions dépendantes (expiration 72 h, horodatages de preuve, rétention 12 mois) restent bloquées. | Aucun secure element/RTC en V0. La production reste non qualifiée pour le temps. |
| **Q-019** | Journal fichier à double slot : numéros de séquence, checksums, `fsync`, relecture SHA-256 et tests de coupure aux points critiques. | Remplace/étend le journal 2 phases `intent → commit`. La qualification physique du flash reste à démontrer. |
| **OPEN-DELIVERY — canal** | Remise des codes dirigeant/auditeur et du secret d'export uniquement via `SECRET_UI` local, avec remise physique en face à face. Aucun email, réseau, presse-papiers, QR, impression, téléchargement ou copie. | Aucun canal externe à intégrer ; le secret d'export n'est jamais sérialisé. |
| **OPEN-DELIVERY — réaffichage** | Aucun réaffichage d'un code auditeur ; perte = renouvellement par le dirigeant, ancien epoch invalidé. Remise déclarée obligatoire avant D07. Secret d'export non réaffiché après 60 s ; nouvelle publication/nouveau secret si besoin. | Un chemin de renouvellement du code auditeur doit être ajouté. |

## 3. Décisions de la première tranche (v1.0, conservées)

| ID | Décision | Conséquence |
|---|---|---|
| **OPEN-BOOTSTRAP / OPEN-PRECODE** | Reprise pré-code limitée à D01–D04 via Envelope ID + possession de `Clé A`, sans droit d'audit et sans affirmation d'identité personnelle. Hypothèse `TEST` nommée. | La production reste bloquée jusqu'au contrat bootstrap complet. |
| **OPEN-72H** | Validité de 72 h à partir de la **première authentification D07 réussie**. | `Stage5State` stocke `first_authenticated_at` et calcule l'expiration depuis D07 ; aucun prolongement à la connexion, au déverrouillage ou à la remise. |
| **OPEN-CREDENTIALS** | Codes CSPRNG au format 12 caractères Base32 Crockford (sans I/L/O/U) ; vérificateur Argon2id avec sel par mission, paramètres 64 MiB, t=3, p=1 ; 3 échecs persistants. | Remplace le SHA-256 salé. Les paramètres sont à mesurer sur macOS 15 Apple Silicon et Windows 11 23H2 x64. |
| **EXEC-BUDGETS** | 5 s / 64 Kio par contrôle ; 30 s / 1 Mio par module. | Bornes configurables via `POLICY` ; refus si absentes en production. |
| **Configuration de référence** | macOS 15.x Apple Silicon + Windows 11 **23H2 x64** (référence confirmée Q1). | Deux cibles de la première tranche ; versions/builds exacts à figer dans la fiche Q0. |

## 4. Décisions de périmètre et de collecte (v1.0, conservées)

| ID | Décision | Conséquence |
|---|---|---|
| **OPEN-HOST-ONLY** | Voie dégradée autorisée uniquement si `POLICY` l'autorise explicitement, avec réserves de couverture ; aucune compensation par la couverture réseau. | Production derrière un gate `POLICY` ; `TEST` possible. |
| **OPEN-NET-COVERAGE-O09** | Couverture réseau = couples `(actif inclus, contrôle R01–R24 applicable)` avec outcome exploitable ; contrôles non applicables exclus avec motif ; aucun seuil 70 % réseau et aucune compensation de la couverture hôte. | Hypothèse `TEST` nommée, production à qualifier. |
| **E6-O08** | `NOM-PC-V1` : 1–64 octets ASCII imprimables, trim des espaces U+0020 extérieurs, rejet des caractères de contrôle, unicité insensible à la casse ASCII. | `display_name` de mission uniquement ; jamais de renommage OS ni de modification de `asset_id`. |
| **E7-O05** | `Complet` = baseline close + 8 modules M01–M08 dispositionnés + outcome pour chaque contrôle applicable (couvert ou réserve/unknown documenté). | `Complet` ne signifie pas conforme et n'exige pas que tous les constats soient corrigés. |
| **H11** | `SpecifiedNotDelivered` en V1. | Aucune lecture de hash ; H11 reste dans le dénominateur, sans faux constat. |
| **OPEN-SCHEMAS** | Schéma V1 minimal : entreprise (nom, activité), risque perçu à 5 niveaux, auditeur (nom/référence), périmètre par actif (type, hostname, OS, notes) et exclusions explicites. | Pas de champs juridiques non nécessaires. |
| **OPEN-CHANGE** | Toute modification de D02 ou D03 crée une nouvelle version et invalide D05, D06, D07 et les confirmations liées. | Aucun amendement silencieux ; historique conservé. |
| **OPEN-BYOD** | Équipements personnels exclus par défaut ; inclusion seulement avec justification explicite, décision du dirigeant et politique résolue. | Aucun BYOD dans la V0. |

## 5. Décisions de finalisation (v1.0, conservées)

| ID | Décision | Conséquence |
|---|---|---|
| **OPEN-RETENTION-12M** | 12 mois calendaires après validation, même jour/heure l'année suivante, repli sur le dernier jour du mois cible ; jamais 365 jours silencieux. | Date de validation issue de l'horloge hôte en `TEST` ; en `PRODUCTION`, horloge `Uncertain` ⇒ rétention qualifiée bloquée. |
| **E4 — destination** | Dossier local qualifié choisi par l'acteur autorisé, écriture puis relecture SHA-256, aucun envoi réseau. | Chemin journalisé sans secret. |
| **E4 — signature** | Ed25519 avec clé logicielle protégée sur `Clé A`, en `TEST` uniquement. | Production bloquée jusqu'à qualification d'un secure element et d'une attestation matérielle ; un digest seul n'est pas une signature. |
| **D4 — EOL/CVE** | Snapshot local daté et versionné (CSV/JSON) fourni par le produit, intégré, haché et versionné. | Tant qu'il manque, H02 et H23 restent `SpecifiedNotDelivered`/`Unknown`. |
| **E1/Q0 — remédiations** | Première campagne EC sur Windows 11 23H2 x64 (VM, snapshots, arrêt sûr, rollback) pour REM01/REM02/REM04/REM06 ; macOS 15 Apple Silicon reste `AM` jusqu'à qualification. | Laboratoire autorisé pour cette campagne. |

## 6. Décisions consolidées du 9 novembre 2026 (Q1–Q11)

| Réf. | Décision | Conséquence |
|---|---|---|
| **Q1 — Windows** | Windows 11 **23H2 x64** est la référence principale de la V1 de démonstration ; Windows 11 Pro 25H2 n'est pas la référence retenue. | Mettre à jour `AGENTS.md`, `PLAN.md`, la note et la fiche Q0 ; 23H2 reste la cible des tests Windows. |
| **Q2 — Point B / Backup B** | Point B reporté. Backup B est explicitement `SIMULATED` dans la V1 de démonstration ; aucune clôture « complète » n'est annoncée sur ce jeton. Un Backup B réel (snapshot + livrables, hors secret, manifeste + SHA-256) est requis avant réception technique. | Le code ne doit plus enregistrer `BackupBState::Verified` sur un digest de 32 octets ; l'UI doit afficher `SIMULATED`. |
| **Q3 — Périmètre V1** | V1 de démonstration **limitée** : H01–H09 macOS réels, rapport/livrables/export local vérifiés ; réseau et H10–H26 simulés et étiquetés. | Le Lot D étend ensuite vers la V1 complète ; aucune promesse de couverture réelle réseau/H10–H26 dans cette démo. |
| **Q4 — Doublures** | Les doublures comptent en `TEST`, mais le rapport distingue **réel vs simulé** et ne prétend jamais « 70 % réel » ; seuls les contrôles réels comptent pour une réception technique. | `compute_global_host_coverage` doit exposer le split réel/simulé ; les seuils de réception utilisent le réel. |
| **Q5 — G-01** | L'ingénierie rédige le registre détaillé contrôle→règle→faits→preuve→résultat→priorité à partir des critères documentés (V1–V3) et ne soumet au produit que les **critères métier nouveaux**. | Retirer la formule de priorité inventée ; aucune priorité non sourcée. Revue de validation avant Lot D. |
| **Q6 — Exécution de référence** | La dernière exécution **terminée** est la référence ; une exécution interrompue/incomplète ne la remplace jamais ; l'historique reste conservé. | Implémenter HST02/HST08 et l'historique des runs ; pas de sélection manuelle implicite. |
| **Q7 — Fin d'expérimentation** | Plan de suppression vérifiée des données/traces après examen/réception, avec recensement des supports, dossiers, sorties, temporaires et limites. | Intégrer au plan de fin de campagne ; aucune suppression silencieuse de journaux système. |
| **Q8 — G-06** | Dossier abandonné/jamais validé : conservation **12 mois après la dernière activité**, puis purge ; exception explicite pour les preuves de recette. | Politique de rétention distincte des 12 mois après validation finale. |
| **Q9 — Secret d'export** | Cycle simplifié : révélation **60 s**, puis fermeture/destruction. | Le cycle Export v2 complet (60 s / 600 s / 4200 s) est réservé à la V1 complète. |
| **Q10 — Inputs** | Fournis : OUI, R-02, R-21, R-22, réseau labo, build macOS 15, build Windows 23H2/VM. Différés : tables EOL, base CVE. | H02/H23 restent `SpecifiedNotDelivered`/`Unknown` jusqu'à fourniture. |
| **Q11 — Corpus / version** | Copie structurante dans `docs/aak/corpus/` avec index et hashes ; `V2 Audit/` et `OLD_DOCS/` exclus. Registre unique mis à jour en v2.0. | Voir `docs/aak/corpus/README.md` ; les copies sont byte-identiques aux sources. |

## 7. Décisions déjà validées, non rouvertes

Les décisions suivantes sont référencées, pas revalidées :

- **V1–V9** (`docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md`) : registre des contrôles, priorisation P1–P4, incertitude vs gravité, couverture V4/V5/V6, rapport partiel, budget de finalisation, dépassement, profil unique.
- **A1–A7** (`docs/aak/corpus/mise-a-jour-section-25-authentification-permissions.md`) : expiration auditeur, révocation, inactivité, déverrouillage dirigeant, élévation, purge, arrêt sûr.
- **Q-012 / Q-019**, **OPEN-72H**, **OPEN-CREDENTIALS**, **EXEC-BUDGETS**, **OPEN-HOST-ONLY**, **O09**, **E6-O08**, **E7-O05**, **H11**, **OPEN-SCHEMAS**, **OPEN-CHANGE**, **OPEN-BYOD**, **OPEN-RETENTION-12M**, **E4 destination/signature**, **27 remédiations/A/M/P**, **modèle métier**, **architecture fonctionnelle**.
- **70 % hôte global**, réseau séparé, pas de seuil par poste.

## 8. Réponses au Questionnaire V1 (74 questions)

### 8.0 Lecture des statuts

Le tableau ci-dessous mesure la **couverture des réponses** au Questionnaire, pas l'état des décisions produit. Une question peut être « partiellement couverte » alors que la décision est déjà prise ; inversement, une question « décidée » peut avoir une implémentation à faire.

| Statut | Signification |
|---|---|
| **Couvert** | Réponse complète, avec preuve documentaire, code ou test. |
| **Couvert TEST / bloqué production** | Fonctionne en TEST ; la production reste volontairement bloquée par un point ouvert. |
| **Couvert après finalisation / v2.0** | Décision/document intégré dans cette version ; plus rien à arbitrer. |
| **Couvert avec réserves / partiel physique** | Preuve logique présente ; qualification matérielle ou physique non démontrée. |
| **Partiellement couvert** | Une partie de la réponse existe ; il manque une preuve, un test, une implémentation ou une intégration. |
| **Manquant** | Aucune preuve/implémentation/input disponible à ce jour ; travail, test ou input à produire. |
| **Décidé — intégré** | Question tranchée et déjà reprise dans le V2, la note ou les documents de pilotage. |
| **Décidé — non implémenté** | Décision prise ; code/UI à réaliser. |
| **Décidé — à intégrer** | Décision prise ; plan/procédure à intégrer. |

**Synthèse des 74 réponses** : 16 couvertes ou couvertes sous conditions, 44 partiellement couvertes, 10 manquantes, 4 décidées (2 intégrées, 1 non implémentée, 1 à intégrer). Les 10 « manquantes » sont des travaux, inputs ou tests (G-01, G-02, EOL/CVE, élévation, réseau/EC, tests Windows/macOS 15, validation, Backup B, historique d'exécution, HST08), **pas des décisions produit ouvertes**. Seul le point de sécurité 1A-02 (record de credentials non authentifié) reste un choix de traitement : Clé A supposée trusted en V1 de démonstration, correction cryptographique reportée à la production.

### 8.1 R-01 à R-05 — base examinée

| ID | Réponse | Référence / preuve | Couverture |
|---|---|---|---|
| R-01 | Base utilisée : `AAK_Decisions` v1.0 (5 nov.), V1–V9, A1–A7, référence générale du 28 oct., code du 9 nov. La révision v1.1 n'existe pas comme fichier séparé ; elle est intégrée dans ce v2.0. | `docs/aak/AAK_Decisions_2026-11-05.md`, `docs/aak/corpus/`, `docs/PLAN.md` | Partiellement couvert |
| R-02 | Révision du code : snapshot de travail du 9 nov. 2026, sans git ; binaire `target/release/aak-tauri` du 6 nov. ; 136 tests Rust et 87 tests Vitest déclarés. | Workspace, `cargo test -- --list`, `npm test` | Partiellement couvert |
| R-03 | Périmètre retenu : V1 limitée (Q3) — H01–H09 macOS réels, réseau/H10–H26/EC/export local simulés ou partiels. Le manifeste de capacités ne couvre que H01–H26. | `orchestrator.rs:993`, `m01_to_m03_collectors.rs:686` | Partiellement couvert |
| R-04 | V0 réalisée : parcours TEST 3→8, snapshot/reprise, auth, journal, H01–H09 macOS, JSON/Markdown. V1 limitée : rapport/export local vérifiés, distinction réel/simulé, corrections 1A. V1 complète : réseau, H10–H26, EC, Export v2. | `docs/PLAN.md`, code | Partiellement couvert |
| R-05 | Contradictions restantes : formule de priorité inventée (G-01), budget module 30 s/1 Mio non appliqué, `Partial`→`Valide`, Backup B factice, `AAK_Decisions` v1.1 absent, H11 catalogue vs décision. Windows 25H2/23H2 tranché par Q1 (23H2). | Ce registre, sections 6 et 9 | Partiellement couvert |

### 8.2 A-01 à A-12 — règles et priorités

| ID | Réponse | Référence / preuve | Couverture |
|---|---|---|---|
| A-01 | Aucun registre complet contrôle→règle pour les 50 contrôles. Seul H01–H09 est interprété par un adaptateur générique. G-01 est confié à l'ingénierie (Q5). | `sim_ports_and_alfred.rs:152`, G-01 | Manquant |
| A-02 | Le moteur gère faits/préconditions/preuves ; l'adaptateur code en dur `audit_id`, `session_id`, `asset_id`, `timestamp` et `expected_compliant_value=1`. Pas de faits requis par contrôle. | `rules_engine.rs:430`, `sim_ports_and_alfred.rs:219` | Partiellement couvert |
| A-03 | Les sorties `Conforme`, `Non conforme`, `Incertain`, `Non applicable`, `Bloquant` et les statuts de constat sont définis dans le moteur. | `rules_engine.rs:200-300` | Couvert (moteur) |
| A-04 | Le moteur gère absent/refus/erreur/contradiction ; l'adaptateur transforme `Partial` en `Valide` (bug à corriger). H02/H03/H09/H11 restent explicitement inconnus. | `sim_ports_and_alfred.rs:223`, tests | Partiellement couvert |
| A-05 | La politique P1–P4 V2 est validée, mais aucune table détaillée n'est rédigée ; le code applique une formule inventée (`base_severity*6 + …`, seuils 80/50). | `rules_engine.rs:594`, `sim_ports_and_alfred.rs:189`, G-01 | Manquant |
| A-06 | Confiance et gravité sont séparées dans le moteur ; le mapping `Partial`→`Valide` fausse la conclusion. | `rules_engine.rs`, bug `sim_ports_and_alfred.rs:223` | Partiellement couvert |
| A-07 | `NormalizedFact`, `DeterministicFinding` et `ArtifactRef` existent ; les règles, constats, priorités et actions ne sont pas persistés dans le snapshot. | `rules_engine.rs`, `snapshot.rs` | Partiellement couvert |
| A-08 | `compute_global_host_coverage` applique V4/V5 (70 %, 0/0 non couvert, refus/inconnus au dénominateur), mais ignore `origin_sim_mask` et compte `Partial` comme couvert. | `stage8_report_and_closure.rs:129`, `sim_ports_and_alfred.rs:223` | Partiellement couvert |
| A-09 | Tables EOL et base CVE absentes ; H02/H23 restent `SpecifiedNotDelivered`/`Unknown`. Q10 les diffère. | `m01_to_m03_collectors.rs:607`, Q10 | Manquant (input différé) |
| A-10 | H11 `SpecifiedNotDelivered`, aucune lecture de hash ; le code ne collecte pas H11. | `m01_to_m03_collectors.rs:710`, décision H11 | Couvert |
| A-11 | Le moteur a 13 tests, l'adaptateur des tests génériques ; pas de tests par contrôle/règle. | `rules_engine.rs`, `sim_ports_and_alfred.rs` | Partiellement couvert |
| A-12 | Manquent : registre G-01, règles H11/H21/H24, EOL/CVE, R-02/R-21/R-22. Q5/Q10 encadrent la suite ; aucune revalidation générale. | G-01, Q5, Q10 | Partiellement couvert |

### 8.3 B-01 à B-05 — protection / récupération

| ID | Réponse | Référence / preuve | Couverture |
|---|---|---|---|
| B-01 | Le report du point B n'est pas mentionné dans `PLAN.md` v1.0 ; il est intégré dans ce v2.0 et dans la note v1.0. | `PLAN.md`, ce registre Q2 | Partiellement couvert |
| B-02 | Mécanismes V0 : volumes A/B montés, journal double slot, Argon2id, snapshot, intention/recovery. Limites : pas de secure element, MAC de credentials non clé, Backup B 32 octets, export non chiffré. | `volume_store_and_key.rs`, `auth_and_secrets.rs`, code Stage 8 | Partiellement couvert |
| B-03 | Envelope ID et codes distincts conservés ; la proposition de code dirigeant unique n'est pas appliquée. | `stage3_activation.rs`, `stage4_and_5.rs` | Couvert |
| B-04 | Dépendent du point B : Backup B, protection de l'export, récupération matérielle. États actuels : simulé/partiel/bloqué. | Q2, code Stage 8 | Partiellement couvert |
| B-05 | Scénario labo compatible si Backup B est `SIMULATED` et si aucune clôture complète n'est annoncée (Q2 A). | Q2 A | Couvert avec réserves |

### 8.4 C-01 à C-12 — méthodes techniques

| ID | Réponse | Référence / preuve | Couverture |
|---|---|---|---|
| C-01 | HST01/H01–H09 : commandes absolues macOS/Windows (`sw_vers`, `ioreg`, `ifconfig`, `socketfilterfw`, `fdesetup`, PowerShell, `reg`, `netsh`, `manage-bde`). Windows non exécuté. | `local_identity.rs`, `m01_to_m03_collectors.rs` | Partiellement couvert |
| C-02 | Entrées/sorties bornées, `RawCollectorOutput`, `ControlRecord`, pas de secrets ; champs H01–H09 définis. | `m01_to_m03_collectors.rs`, `verified_deliverable.rs` | Couvert pour H01–H09 |
| C-03 | `_elevated` est ignoré ; aucune demande d'élévation réelle ; A5 non implémenté ; seul l'incident `ELEVATION_REFUSED` existe. | `m01_to_m03_collectors.rs:651`, A5 | Manquant |
| C-04 | Parseurs explicites testés sur fixtures macOS/Windows ; variations localisées non couvertes. | Tests `aak-collectors-real` | Partiellement couvert |
| C-05 | 5 s/64 Kio par contrôle appliqué ; budget module 30 s/1 Mio non appliqué ; pas d'agrégat par module. | `orchestrator.rs:2078`, Q10/EXEC-BUDGETS | Partiellement couvert |
| C-06 | `BudgetExceeded`/`Cancelled` explicites ; pas de sortie tronquée présentée comme complète ; arrêt des sous-processus à vérifier par OS. | `run_bounded_command`, tests | Partiellement couvert |
| C-07 | Aucun code réseau/Internet ; H04 lit l'historique local ; commandes absolues ; aucune installation persistante. | `local_identity.rs`, `m01_to_m03_collectors.rs` | Couvert |
| C-08 | Preuves H01–H09 écrites sur Clé A avec `ArtifactRef` réel ; preuves réseau/H10–H26 non persistées. | `persist_evidence`, `snapshot.rs` | Partiellement couvert |
| C-09 | Statuts par OS dans `capability_support` ; Windows non testé ; H03 macOS `Unavailable` ; H15 macOS `N/A` ; H19/H21 `SND` des deux côtés. | `m01_to_m03_collectors.rs:686` | Partiellement couvert |
| C-10 | Aucun test Windows ni macOS 15 ; hôte macOS 27.2. Q1 = 23H2, Q10 fournit les builds ; tests à exécuter. | Q1/Q10, `sw_vers` | Manquant (tests) |
| C-11 | Réseau simulé, R20 non séparé, EC non réelles ; méthodes/cibles/autorisations non opérationnelles. | `run_network`, Q3 | Manquant |
| C-12 | Manquent EOL/CVE (différées) ; R-02/R-21/R-22/OUI/lab/builds sont fournis (Q10) ; les méthodes restent à qualifier. | Q10 | Partiellement couvert |

### 8.5 D-01 à D-12 — finalisation

| ID | Réponse | Référence / preuve | Couverture |
|---|---|---|---|
| D-01 | `SnapshotDto` couvre header, stages, SoA, records, deliverable ; pas de rapport/finding/rule/priority/action consolidés. | `snapshot.rs:888` | Partiellement couvert |
| D-02 | Gardes Stage 8 présentes ; `write_reservations` retourne toujours `true` ; pas de réserves nominatives par actif critique. | `orchestrator.rs:1534`, V6 | Partiellement couvert |
| D-03 | Le candidat utilise `digest_label("report-candidate")`, pas un hash du contenu ; validation non intentionnelle et sans ré-auth fraîche. | `orchestrator.rs:1570`, `:2228` | Manquant |
| D-04 | `prepare_and_confirm_deliverable_plan` existe ; `preview`, `expected` et `realized` valent le même hash JSON ; pas de plan/aperçu séparés. | `orchestrator.rs:2279`, Stage 8 | Partiellement couvert |
| D-05 | Export local JSON/Markdown uniquement ; pas de PDF/JSON/annexes/profils. Q3 B limite la démo ; Export v2 complet plus tard. | `verified_deliverable.rs`, Q3 | Partiellement couvert |
| D-06 | Destination locale, relecture SHA-256, secret 60 s ; pas de chiffrement ni signature ; `TEST` explicite. | `stage8_publish`, Q9 A | Partiellement couvert |
| D-07 | États Stage 8 séparés ; `publish_and_verify_deliverable` non appelé ; `ReconcileStep8` non exposé. | `stage8_report_and_closure.rs`, `ipc_dto.rs` | Partiellement couvert |
| D-08 | Paramètres Export v2 disponibles ; code limité à des contrôles d'espace 65 Kio ; budget complet non implémenté. | `AAK_Export_v2`, `ensure_key_a_space` | Partiellement couvert |
| D-09 | `BackupBOutcome` distingue Verified/Unknown/Failed ; le code actuel écrit 32 octets et déclare Verified. Q2 A impose `SIMULATED`. | `stage8_backup_and_close`, Q2 | Partiellement couvert |
| D-10 | Le code annonce actuellement une clôture sur un Backup B factice ; doit être corrigé (Q2 A). | `orchestrator.rs:2342` | Manquant (à corriger) |
| D-11 | `add_calendar_months_utc` applique 12 mois calendaires, dernier jour du mois cible ; TEST temps hôte ; production bloquée. | `calendar.rs`, décision 12M | Couvert TEST / bloqué production |
| D-12 | `ReconcileDispatch` couvre l'intention/store ; `ReconcileStep8` n'est pas exposé ; transitions Stage 8 partielles. | `orchestrator.rs:1105`, `stage8_report_and_closure.rs:961` | Partiellement couvert |

### 8.6 V-A1 à V-AC3 — décisions CV1

| ID | Réponse | Référence / preuve | Couverture |
|---|---|---|---|
| V-A1 | La note v1.0 et ce registre identifient la cible comme V1 de démonstration en laboratoire, non produit commercialisable. | Note v1.0, Q3 | Partiellement couvert (à finaliser) |
| V-A2 | Réel/simulé/indisponible distingués dans l'UI et les notices ; le manifeste contredit H10–H26 ; Q4 A impose le split réel/simulé. | UI, `capability_manifest`, Q4 | Partiellement couvert |
| V-A3 | Gel documentaire, démarrage et réception sont distingués dans la note v1.0 ; les reports production restent hors blocage du scénario. | Note v1.0 | Couvert après finalisation |
| V-B1 | Windows 11 Pro 25H2 n'est pas la référence principale : Q1 retient **23H2 x64**. | Q1 B, note v1.0, PLAN, AGENTS | Décidé — intégré |
| V-B2 | Q0 doit préciser les builds exactes ; macOS 15 et Windows 23H2 sont fournis (Q10), les numéros de build restent à renseigner. | Q10 | Partiellement couvert |
| V-B3 | 23H2 est la référence principale ; 25H2 n'est pas utilisé pour la V1. Les résultats 23H2 ne sont donc pas « historiques ». | Q1 B, note v1.0, PLAN, AGENTS | Décidé — intégré |
| V-E1 | Dernière exécution terminée = référence ; exécution interrompue ne remplace pas ; Q6 A. Non implémenté. | Q6 A | Décidé, non implémenté |
| V-E2 | L'exécution retenue n'est pas identifiable dans un historique de runs ; modèle Session/Run non implémenté. | Modèle métier, code | Manquant |
| V-E3 | L'historique des exécutions n'est pas conservé ; un seul baseline par poste. | `HostCoverageSoA` | Partiellement couvert |
| V-E4 | « Terminée » n'est pas raccordé à HST02/HST08 ; pas de statut d'exécution. | Étape 7, code | Manquant |
| V-G1 | La suppression vérifiée est intégrée à la note/plan v2 (Q7 A). | Q7 A, note v1.0 | Décidé, à intégrer |
| V-G2 | Les emplacements à recenser sont listés dans la note (supports, dossiers, sorties, temporaires, copies). | Q7 A, note | Partiellement couvert |
| V-G3 | Moyen de suppression/vérification à définir ; aucune promesse d'effacement absolu. | Note v1.0 | Partiellement couvert |
| V-G4 | Examen/réception avant suppression : séquence prévue dans la note. | Note v1.0 | Partiellement couvert |
| V-G5 | Périmètre expérimentation vs configurations de remédiation : à expliciter avant suppression ; pas d'effacement de journaux système. | Q7 A | Partiellement couvert |
| V-H1 | `AAK_Decisions` v2.0 est le registre unique ; v1.0/v1.1 restent dans l'historique. | Ce document | Couvert après v2.0 |
| V-H2 | Le plan doit reprendre décisions/travaux/reports ; mise à jour `PLAN.md` à faire. | `PLAN.md` | Partiellement couvert |
| V-H3 | `CONTEXT.md`, `DESIGN.md`, `PLAN.md` à mettre à jour avec ce registre et la note v1.0. | Docs projet | Partiellement couvert |
| V-H4 | Transmission, réception technique et qualification sont distinguées dans la note v1.0. | Note v1.0 | Couvert après finalisation |
| V-AC1 | CSPRNG 12 Base32 Crockford, Argon2id 64 MiB/t=3/p=1, 3 échecs, 72 h D07 : implémenté et testé. | `auth_and_secrets.rs`, tests | Couvert TEST |
| V-AC2 | Remise locale, pas de réaffichage, renouvellement, invalidation d'epoch : implémenté/testé. | Code Stage 5/6, tests | Couvert |
| V-AC3 | Ancre D07 persistée, pas de prolongement ; TEST OK, production bloquée par le temps. | `auth_and_secrets.rs:709`, tests | Couvert TEST / bloqué production |

### 8.7 T-01 à T-06 — Tranche 1A

| ID | Réponse | Référence / preuve | Couverture |
|---|---|---|---|
| T-01 | `SnapshotDto`, `write_snapshot`/`latest_snapshot`, `open_existing`, tests ; **réserve** : suppression du payload sur `Unknown` (revue #1). | `snapshot.rs`, `volume_store_and_key.rs`, tests | Partiellement couvert |
| T-02 | Commande `open_mission`, UI « Ouvrir une mission existante », reprise sans re-provisionnement, tests. | `commands.rs:68`, UI, tests | Couvert |
| T-03 | `SimTimePolicyAdapter::new_host_clock`, blocage Stage 3 en production, test. | `sim_ports_and_alfred.rs:88`, test | Couvert TEST |
| T-04 | Journal double slot, séquences, checksums, récupération, tests de coupure ; qualification physique non démontrée. | `volume_store_and_key.rs`, tests | Couvert logique / partiel physique |
| T-05 | Argon2id/Base32/72 h D07/renouvellement, tests ; **réserve** : record de credentials à MAC non clé (revue #2). | `auth_and_secrets.rs`, tests | Partiellement couvert |
| T-06 | `persist_evidence`, `ArtifactRef` réel, livrables JSON/Markdown ; réseau/H10–H26 non persistés. | `persist_evidence`, `verified_deliverable.rs`, tests | Partiellement couvert |

### 8.8 Synthèse et avis de démarrage

- **Décisions produit** : les questions Q1–Q11 sont tranchées ; aucune autre décision produit n'est nécessaire pour la V1 limitée.
- **Travaux restants** : G-01 à G-08, corrections 1A, Lot D/E/F, tests de qualification.
- **Inputs** : OUI, R-02, R-21, R-22, réseau labo, macOS 15, Windows 23H2 fournis ; EOL/CVE différés.
- **Avis** : **démarrage possible avec réserves ciblées** pour la V1 limitée. Les réserves sont G-01 (registre règles/priorités), G-04/G-08 (qualification), corrections 1A, et les inputs différés EOL/CVE.

## 9. Registre des écarts réels

| Écart | Référence | Information absente / contradiction | Fonction impactée | Nature | Suite |
|---|---|---|---|---|---|
| G-01 | `bloc-6-decisions`, `reference-generale` | Registre détaillé règles/priorités non rédigé ; formule de priorité codée en dur non sourcée | Moteur de règles, constats, priorités | Spécification | Ingénierie rédige (Q5 A), revue produit des nouveaux critères |
| G-02 | V4–V6, `stage8_report_and_closure.rs` | Couverture détaillée non alignée : `origin_sim_mask` ignoré, `Partial`→`Valide` | Couverture, rapport | Développement | Corriger V4/V5, split réel/simulé |
| G-03 | V7–V9, Export v2 | Budget de finalisation non implémenté | Export, stockage | Développement | Implémenter les paramètres validés |
| G-04 | Catalogue, `reference-generale` | Adaptateurs multi-OS non qualifiés ; Windows/macOS 15 non testés ; réseau/EC absents | Collecteurs, réseau, EC | Tests/qualification | Q10 inputs, campagnes labo |
| G-05 | Export v2 | Estimations de taille/réservations non toutes chiffrées | Export | Spécification | Compléter la comptabilité |
| G-06 | `reference-generale` | Sort des dossiers non validés | Rétention | Décision | Q8 A : 12 mois après dernière activité |
| G-07 | Note, `reference-generale` | Matrice de traçabilité exigences→fonctions/tests incomplète | Gouvernance | Documentation | Compléter avant réception |
| G-08 | Plan de qualification | Aucune campagne matérielle/crypto/métier exécutée | Qualification | Tests | Exécuter et revoir |
| 1A-01 | `volume_store_and_key.rs:376` | Payload snapshot supprimé sur `Unknown` | Reprise, intégrité | Développement | Corriger avant démo |
| 1A-02 | `auth_and_secrets.rs:247` | Record de credentials à SHA-256 non clé | Authentification | Sécurité/production | Décider du modèle de menace ou corriger |
| 1A-03 | `orchestrator.rs:2354` | Backup B = 32 octets, `Verified` sans données | Clôture | Développement | Q2 A : marquer `SIMULATED` |
| 1A-04 | `submit_secret_ui` | Secret d'export écrasable | Export | Développement | Garde de session |
| 1A-05 | `cockpit-app.ts:825` | UI recovery non rafraîchie après erreur | Reprise | Développement | `getProjection()` dans le catch |
| 1A-06 | `sim_ports_and_alfred.rs:223` | `Partial`→`Valide` | Constats | Développement | Mapper `Incomplet` |
| 1A-07 | `orchestrator.rs:1592` | Commit d'activation avant gardes/temps | Activation | Développement | Recheck avant écriture |
| Inputs | Q10 | EOL/CVE différés | H02/H23 | Input | Statut `SpecifiedNotDelivered`/`Unknown` |

## 10. Statut d'implémentation — Tranche 1A corrigé

| Élément | Statut v2.0 | Preuve / réserve |
|---|---|---|
| C1 — snapshot | Réalisé avec réserve | DTO/enveloppe/relecture ; **payload supprimé sur `Unknown`** (1A-01) ; corriger avant clôture. |
| C5 — open_mission | Réalisé | Commande/UI/reprise ; tests. |
| C2 — horloge hôte | Réalisé TEST / bloqué PRODUCTION | `LabSystemClock`/`Uncertain` ; Stage 3 bloque la production. |
| C3 — journal double slot | Réalisé avec réserve | Double slot, tests ; qualification physique non démontrée. |
| C4 — Argon2id + 72 h D07 | Réalisé avec réserve | Argon2id/Base32/D07/renouvellement ; record de credentials à MAC non clé (1A-02). |
| D1 — preuves persistées | Réalisé | `ArtifactRef` réel, livrables JSON/Markdown ; réseau/H10–H26 non persistés. |
| C6 — incidents | Réalisé avec réserve | Tests journal/reprise/incidents ; UI recovery à corriger (1A-05). |

## 11. Corpus de référence

Le corpus structurant est copié dans `docs/aak/corpus/` avec index et hashes :

- `AAK_Architecture_Fonctionnelle.md`
- `AAK_Modele_Donnees_Metier.md`
- `bloc-6-decisions-v1-v9-validees.md`
- `bloc-6-revue-corpus-et-reference-consolidation.md`
- `reference-generale-v1-edition-travail.md`
- `pseudocode-alfred-consolide-validations-conversation.md`
- `mise-a-jour-section-25-authentification-permissions.md`
- `registre-lacunes-avant-gel.csv`
- `inventaire-corpus-sha256.csv`

`V2 Audit/` et `OLD_DOCS/` sont exclus et ne servent pas de référence. Voir `docs/aak/corpus/README.md`.

## 12. Prochaines étapes

1. **Corrections 1A** : snapshot payload, Backup B `SIMULATED`, secret d'export, UI recovery, `Partial`→`Incomplet`, activation avant gardes.
2. **G-01** : rédiger le registre règles/priorités à partir des critères V1–V3 ; retirer la formule inventée.
3. **G-02/G-03/G-04** : aligner couverture/budget, qualifier les adaptateurs.
4. **Note de cadrage v1.0** : finaliser avec Q1–Q11, G-01–G-08 et les réserves.
5. **Mettre à jour `CONTEXT.md`, `DESIGN.md`, `PLAN.md`** avec ce registre et la note.
6. **Lot D** : D0/D4a/D5, puis D2a/D3a, D2b/D2c/D3b, D4b/D5/D6.
7. **Lot E/F** : finalisation, réception, bilan de faisabilité.

## 13. Références

- `docs/aak/corpus/` (index et hashes)
- `docs/aak/AAK_Note_Cadrage_Orchestration_Demonstrateur.md`
- `docs/aak/AAK_Questionnaire_Verification_Implementation_V1_Consolidee.md`
- `docs/aak/AAK_Catalogue_Commandes_v2.md`
- `docs/aak/AAK_Catalogue_Remediations_v2.md`
- `docs/aak/AAK_Export_v2.md`
- `docs/aak/AAK_Moteur_de_Regles.md`
- `docs/CONTEXT.md`, `docs/DESIGN.md`, `docs/PLAN.md`
- Open-Memex, scope projet AuditKey, décisions du 5 et 9 novembre 2026.
