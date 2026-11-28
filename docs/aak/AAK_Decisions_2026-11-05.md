# AAK — Registre unique des décisions produit et techniques

Version: 2.9
Date: 28 novembre 2026
Statut: Registre unique consolidé — décisions antérieures, V1–V9, A1–A7, réponses Q1–Q11, Questionnaire V1, décisions V1 complète OD-5 à OD-28, décisions production H-01 à H-15 et EP-1–EP-5
Source de suivi: Open-Memex, scope projet AuditKey (décisions du 5, 9, 11, 16, 17 et 27 novembre 2026) ; plan production validé `docs/PRODUCTION-PLAN.md`

## 0. Historique et autorité

| Version | Date | Contenu |
|---|---|---|
| **v2.9** | **28 novembre 2026** | **Décisions production : H-01 B (`PLATFORM_ANCHORED_LOCAL_TIME`), H-02 B (`SECRET-SCRYPT-V1` émission), H-03 B (Backup B Argon2id standalone), H-04 (R03 DB, R23 `NEGOTIATE`), H-05 A (EC macOS statuées), H-07 A (pas de legal hold V1), H-08/H-13 A (environnement Windows), H-09 C (ancre), H-12 B (builds), H-15 (B client-owned), EP-1–EP-5, T1.1 CLI et release macOS+Windows. Amendements OD-12/14/18/20/21/27/28, Q-012, OPEN-RETENTION ; G-08 retiré et remplacé par l'acceptance production. Les copies du corpus ne sont pas modifiées ; addendum de travail `docs/aak/corpus/AAK_Addendum_Production_v2.9.md`.** |
| v1.0 | 5 novembre 2026 | Archive initiale des décisions Q-012, Q-019, OPEN-*, première tranche et finalisation. |
| v1.1 | 5 novembre 2026 | Corrections de conversation référencées par le Questionnaire V1 ; aucun fichier séparé n'a été retrouvé. |
| v2.0 | 9 novembre 2026 | Registre unique : décisions v1.0 conservées, V1–V9 et A1–A7 référencées, réponses Q1–Q11, 74 réponses au Questionnaire V1, statut 1A corrigé, registre des écarts et index du corpus. |
| **v2.1** | **9 novembre 2026** | **Décisions V1 complète OD-5 à OD-13 (section 6.2) ; Q1 révisée (Windows 11 26H2) ; Q2, Q8, Q9 et E1/Q0 précisées ; Q10 alignée sur les inputs à fournir ; identifiants G-02 à G-05 de la section 9 réalignés sur le corpus (`registre-lacunes-avant-gel.csv`) ; points ouverts OD-1 à OD-4 (section 6.3).** |
| **v2.2** | **11 novembre 2026** | **Arbitrage OD-14 : schéma minimal de déclaration H26 approuvé ; H11/H23/H20 macOS et réserves H02/H03/H09 maintenus explicites. Aucune lecture de hash, aucune base CVE inventée, aucun seuil abaissé.** |
| **v2.8** | **19 novembre 2026** | **OD-27 : liste fermée des services déclarés par cible (`smb`, `ssh`, `rdp`, `telnet`, `ftp`, `vnc`, `rtsp`, `nfs`, `printing`, `http`, `https`), un port par contrôle. OD-28 : `R03` retiré de la passe réelle et déclaré `UNAVAILABLE` (`R03_DB_PROTOCOL_ABSENT`), car le corpus attend un handshake de base de données et non du HTTP.** |
| **v2.7** | **19 novembre 2026** | **OD-25 : contrat TOML de liste de cibles déclarées (128 actifs, 256 Kio, validation stricte, fusion avec l'observation). OD-26 : passe réseau de 10 minutes avec décision explicite de l'auditeur, clôture partielle autorisée avec réserve `NETWORK_COVERAGE_PARTIAL`, aucun rejeu. Ni l'une ni l'autre n'ajoute de valeur métier inventée.** |
| **v2.6** | **19 novembre 2026** | **OD-18 : macOS 27.2.1 (26B131) remplace la build 27.2 (26B123) comme référence. Arbitrages du 19 novembre 2026 : `R02` maintenue `POLICY_UNRESOLVED`, `R23` `UNAVAILABLE`, `REM03`/`REM05` `MANUAL_ONLY`, IA locale hors V1, retour arrière EC à implémenter, harnais F1 retenu. Les 7 points ouverts de la V1 limitée reçoivent une disposition finale (section 6.6).** |
| **v2.5** | **17 novembre 2026** | **OD-17 : CVE non-goal permanent du produit ; H23 `OUT_OF_SCOPE_PRODUCT`, exclu de la couverture. H02 conserve une table minimale de support OS ; `SUPPORT_ENDED_NO_UPGRADE_PATH` est un constat de cycle de vie P1. H04-A couvre la disponibilité des mises à jour.** |
| **v2.4** | **17 novembre 2026** | **OD-16 : contrôle M01 de disponibilité des mises à jour. L’hôte d’audit peut être connecté pour H04-A ; la clé reste hors ligne ; le cœur AAK reste network-denied ; H02/H23 restent optionnels sur snapshot local et UNKNOWN sans données.** |
| **v2.3** | **17 novembre 2026** | **OD-15 : macOS 27.2 (26B123) sur Mac15,6 devient la référence de qualification V1 ; macOS 15/26 et Windows 25H2 restent au catalogue commercial, sans qualification. OD-3 mise à jour avec le Dell Pro Tower QCT1250 et la compatibilité 26H2 `NOT_VERIFIED`. OD-4 configurée en `PLANNED` : LAN isolé `192.168.50.0/24`, ER605 WAN down, TL-SG108E SPAN 7, NAS Synology, 4 imprimantes, Clonezilla/Time Machine. Politique OD-2 fixée : snapshot EOL/CVE 60 jours, allowlist, macOS EOL_UNKNOWN, no-match UNKNOWN, clé dédiée.** |

Ce document est la référence unique des décisions de consolidation. Il ne remplace pas les pseudocodes, les catalogues, le modèle métier ni les contrats spécialisés ; il fixe les choix et référence les documents qui les portent. Les décisions déjà validées ne sont pas rouvertes. Seule exception en v2.1 : Q1, révisée par OD-5 à la demande du responsable produit.

## 1. Objet

Ce registre archive les décisions prises pour débloquer les lots C → F et la première tranche réelle du démonstrateur AAK. Il consolide les décisions du 5 novembre 2026, les politiques V1–V9, les décisions A1–A7 et les réponses au Questionnaire de vérification V1. Il distingue explicitement :

- les **décisions produit** closes ;
- les **travaux de spécification, développement et qualification** restants (G-01 à G-07 ; G-08 retiré) ;
- les **inputs externes** fournis ou différés ;
- les **écarts d'implémentation** constatés dans le code.

## 2. Décisions Q-012, Q-019 et OPEN-DELIVERY (v1.0, conservées)

| ID | Décision | Conséquence |
|---|---|---|
| **Q-012 — amendée v2.9** | `TimePort` lit l'UTC **local** et l'ancre avec `K_time` (PR2), continuité et anti-rollback ; `TimeConfidence::{LocalAnchored, Unavailable}`. Aucune UTC authentifiée, aucun TPM/Secure Enclave. | Les fonctions dépendantes (expiration 72 h, horodatages de preuve, rétention 12 mois) sont débloquées après PR2/PR6 ; un saut avant est un risque documenté. PR2 est `NON_PRODUCTION` pour l'horodatage critique jusqu'à l'enveloppe `K_enc` en PR6. |
| **Q-019** | Journal fichier à double slot : numéros de séquence, checksums, `fsync`, relecture SHA-256 et tests de coupure aux points critiques. | Remplace/étend le journal 2 phases `intent → commit`. La qualification physique du flash reste à démontrer. |
| **OPEN-DELIVERY — canal** | Remise des codes dirigeant/auditeur et du secret d'export uniquement via `SECRET_UI` local, avec remise physique en face à face. Aucun email, réseau, presse-papiers, QR, impression, téléchargement ou copie. | Aucun canal externe à intégrer ; le secret d'export n'est jamais sérialisé. |
| **OPEN-DELIVERY — réaffichage** | Aucun réaffichage d'un code auditeur ; perte = renouvellement par le dirigeant, ancien epoch invalidé. Remise déclarée obligatoire avant D07. Secret d'export non réaffiché après 60 s ; nouvelle publication/nouveau secret si besoin. | Un chemin de renouvellement du code auditeur doit être ajouté. Pour la V1 complète, le secret d'export suit le cycle Export v2 (Q9). |

## 3. Décisions de la première tranche (v1.0, conservées)

| ID | Décision | Conséquence |
|---|---|---|
| **OPEN-BOOTSTRAP / OPEN-PRECODE** | Reprise pré-code limitée à D01–D04 via Envelope ID + possession de `Clé A`, sans droit d'audit et sans affirmation d'identité personnelle. Hypothèse `TEST` nommée. | La production reste bloquée jusqu'au contrat bootstrap complet. |
| **OPEN-72H** | Validité de 72 h à partir de la **première authentification D07 réussie**. | `Stage5State` stocke `first_authenticated_at` et calcule l'expiration depuis D07 ; aucun prolongement à la connexion, au déverrouillage ou à la remise. |
| **OPEN-CREDENTIALS** | Codes CSPRNG au format 12 caractères Base32 Crockford (sans I/L/O/U) ; vérificateur Argon2id avec sel par mission, paramètres 64 MiB, t=3, p=1 ; 3 échecs persistants. | Remplace le SHA-256 salé. Les paramètres sont à mesurer sur macOS 27.2 Apple Silicon et Windows 11 26H2 x64 (OD-5/OD-15). |
| **EXEC-BUDGETS** | 5 s / 64 Kio par contrôle ; 30 s / 1 Mio par module. | Bornes configurables via `POLICY` ; refus si absentes en production. |
| **Configuration de référence — v2.9** | macOS **27.2.1 (26B131)** Apple Silicon + Windows 11 **26H2 x64** (OD-18 ; macOS 15/26 et Windows 25H2/24H2/23H2 restent catalogue commercial). | Deux cibles ; builds de référence figés dans `inputs/v1-complete/od3-builds.toml` ; le catalogue est enregistré à l'acceptance (H-12 B). Windows 26H2 reste `TQ`/`BLOCKED` jusqu'à vérification. |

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
| **OPEN-RETENTION-12M — amendée v2.9** | 12 mois calendaires après validation, même jour/heure l'année suivante, repli sur le dernier jour du mois cible ; jamais 365 jours silencieux. | Date de validation issue de `TimeConfidence::LocalAnchored` (H-01 B) ; si `Unavailable`, la rétention est bloquée. La purge exige un plan approuvé et un `DeletionRecord` ; pas de legal hold en V1. `B` est client-owned et n'est jamais purgée par AAK. |
| **E4 — destination** | Dossier local qualifié choisi par l'acteur autorisé, écriture puis relecture SHA-256, aucun envoi réseau. | Chemin journalisé sans secret. |
| **E4 — signature** | Ed25519 avec clé logicielle protégée sur `Clé A`, en `TEST` uniquement. | Production bloquée jusqu'à qualification d'un secure element et d'une attestation matérielle ; un digest seul n'est pas une signature. |
| **D4 — EOL/CVE** | Snapshot local daté et versionné (CSV/JSON) fourni par le produit, intégré, haché et versionné. | Tant qu'il manque, H02 et H23 restent `SpecifiedNotDelivered`/`Unknown`. |
| **E1/Q0 — remédiations** | Première campagne EC sur Windows 11 x64 (PC physique, snapshots/rollback, arrêt sûr, rollback) pour REM01/REM02/REM04/REM06 ; macOS 27.2 Apple Silicon reste `AM` jusqu'à qualification. **Précisée v2.1** : cible Windows 11 26H2 (OD-5) ; campagne étendue à REM-03 et REM-05 pour la V1 complète (OD-7). | Laboratoire autorisé pour cette campagne. |

## 6. Décisions consolidées du 9 novembre 2026

### 6.1 Réponses Q1–Q11

| Réf. | Décision | Conséquence |
|---|---|---|
| **Q1 — Windows** | **Révisée en v2.1 par OD-5.** Référence : Windows 11 **26H2 x64**. Décision initiale 23H2 et Windows 11 Pro 25H2 : historiques, non retenues. | Mettre à jour `AGENTS.md`, `PLAN.md`, la note et la fiche Q0 ; builds exactes à figer (OD-3). |
| **Q2 — Point B / Backup B** | **V1 limitée** : point B reporté, Backup B explicitement `SIMULATED`, aucune clôture « complète » sur ce jeton. **V1 complète** : Backup B réelle limitée aux données `TEST`, hors secret, manifeste + SHA-256, relecture et restauration testée ; point B `DEFERRED` et absence de protection déclarée (OD-12). | Le code actuel ne doit plus enregistrer `BackupBState::Verified` sur un digest de 32 octets ; l'UI de la V1 limitée affiche `SIMULATED`. La V1 complète utilise E6. |
| **Q3 — Périmètre V1** | V1 de démonstration **limitée** : H01–H09 macOS réels, rapport/livrables/export local vérifiés ; réseau et H10–H26 simulés et étiquetés. | Le Lot D étend ensuite vers la V1 complète ; aucune promesse de couverture réelle réseau/H10–H26 dans cette démo. |
| **Q4 — Doublures** | Les doublures comptent en `TEST`, mais le rapport distingue **réel vs simulé** et ne prétend jamais « 70 % réel » ; seuls les contrôles réels comptent pour une réception technique. | `compute_global_host_coverage` doit exposer le split réel/simulé ; les seuils de réception utilisent le réel. |
| **Q5 — G-01** | L'ingénierie rédige le registre détaillé contrôle→règle→faits→preuve→résultat→priorité à partir des critères documentés (V1–V3) et ne soumet au produit que les **critères métier nouveaux**. | Retirer la formule de priorité inventée ; aucune priorité non sourcée. Revue de validation avant Lot D. |
| **Q6 — Exécution de référence** | La dernière exécution **terminée** est la référence ; une exécution interrompue/incomplète ne la remplace jamais ; l'historique reste conservé. | Implémenter HST02/HST08 et l'historique des runs ; pas de sélection manuelle implicite. |
| **Q7 — Fin d'expérimentation** | Plan de suppression vérifiée des données/traces après examen/réception, avec recensement des supports, dossiers, sorties, temporaires et limites. | Intégrer au plan de fin de campagne ; aucune suppression silencieuse de journaux système. |
| **Q8 — G-06** | Dossier abandonné/jamais validé : conservation **12 mois après la dernière activité**, puis purge ; exception explicite pour les preuves de recette. | Politique de rétention distincte des 12 mois après validation finale. **Précisée v2.1 (OD-10)** : l'exception ne vaut que pour les dossiers produit non validés. |
| **Q9 — Secret d'export** | **V1 limitée** : cycle simplifié, révélation **60 s**, puis fermeture/destruction. **V1 complète** : cycle Export v2 complet (60 s par révélation, 600 s de fenêtre, 4200 s de durée totale, 600 s d'inactivité). | Le code actuel applique le cycle simplifié ; E5 livre le cycle complet. |
| **Q10 — Inputs** | Fournis : OUI, R-02, R-21, R-22, réseau labo, build macOS 27.2 (26B123). **À fournir** : compatibilité Windows 11 26H2 du Dell Pro Tower QCT1250, tables EOL, base CVE. | H02/H23 restent `SpecifiedNotDelivered`/`Unknown` jusqu'à fourniture ; build Windows 26300.9974, compatibilité 26H2 `NOT_VERIFIED`. |
| **Q11 — Corpus / version** | Copie structurante dans `docs/aak/corpus/` avec index et hashes ; `V2 Audit/` et `OLD_DOCS/` exclus. Registre unique mis à jour en v2.1. | Voir `docs/aak/corpus/README.md` ; les copies sont byte-identiques aux sources. |

### 6.2 Décisions V1 complète (OD-5 à OD-14)

Décisions du responsable produit, prises le 9 novembre 2026 sur la base du plan `AAK_Plan_V1_Complete` v1.1 et v1.2, complétées par l'arbitrage OD-14 du 11 novembre 2026. Elles s'appliquent à la V1 complète ; la V1 limitée de démonstration (Q3) n'est pas modifiée.

| ID | Décision | Conséquence |
|---|---|---|
| **OD-5 — Windows** | Windows 11 **26H2 x64** est la référence Windows. Révise Q1. | D6, F1, E1 et les mesures OPEN-CREDENTIALS se font sur 26H2 ; build exacte 26300.9974 (OD-3). macOS **27.2.1 (26B131)** est la référence macOS (OD-18, remplace OD-15) ; macOS 15/26 restent catalogue. |
| **OD-6 — Parcours** | Parcours utilisateur **V3** conservé ; la V4 est définitivement écartée. | V3 est la seule référence pour les écrans, les transitions et le scénario de réception. |
| **OD-7 — Remédiations EC** | Toutes les EC du catalogue (**REM-01 à REM-06**) sont visées en qualification. | REM-03 et REM-05 exigent d'abord leurs backends exacts (catalogue) ; d'ici là, elles restent `AM`. Les 15 AM restent manuelles, les 6 HV1 hors exécution ; macOS reste `AM` sans adaptateur qualifié. |
| **OD-8 — Alfred / IA** | **Cible** : branchements de l'IA locale à fournir/qualifier ; modèle final pas encore téléchargé. État dépôt au 9 nov. 2026 : Alfred statique. | IA locale `SPECIFIED_NOT_DELIVERED` jusqu'à qualification du modèle final ; mode déterministe garanti ; aucun modèle de substitution. |
| **OD-9 — Langues de l'interface** | Interface **bilingue français/anglais**, y compris les textes d'Alfred. | Décision produit hors corpus normatif ; bilinguisme intégré au périmètre et à la réception. |
| **OD-10 — Exception de recette** | L'exception « preuves de recette » de Q8 vaut uniquement pour les dossiers produit non validés. | Aucune conservation des données d'expérimentation après la campagne (Q7). |
| **OD-11 — Lecteur-vérificateur** | **Cible** : le lecteur-vérificateur T1.1 (Export v2 §4) est à livrer en E4. État dépôt au 9 nov. 2026 : non présent. | Disponible uniquement sur les combinaisons qualifiées (macOS 27.2, Windows 11 26H2). |
| **OD-12 — Backup B — v2** | Backup B réelle de production, **chiffrée de façon autonome** : `K_B = Argon2id(passphrase_B, sel B, 64 MiB, t=3, p=1)`, manifeste signé par la clé organisation, clé organisation certifiée par l'ancre racine (release par organisation ou paquet d'ancre signé), restauration sans `Clé A`. B contient rapport/preuves/clôture, **jamais codes/credentials/secret**, et n'est pas une reprise de mission. | Remplace la limitation aux données `TEST` et l'absence de protection de la v2.8. Point B `DEFERRED`. La passphrase B est distincte de celle de `Clé A` ; la perte est indépendante. OD-12 v2 acté en PR0. |
| **OD-13 — Langue des livrables** | Les livrables (rapport, PDF, JSON, bundle) restent **en français**. | Les tests d'export de référence sont produits en français ; seule l'interface est bilingue. |
| **OD-14 — Réserves H et déclaration H26** | Arbitrage du 11 novembre 2026 : H26 reçoit un **schéma minimal de déclaration attribuée**, sans verdict. H11, H23, H20 macOS et les réserves H02/H03/H09 restent des statuts explicites ; aucune méthode non démontrée, aucune base CVE et aucun seuil ne sont inventés. | H26 : `asset_id`, `backup_ref`, `test_date_utc`, `operator`, `evidence_ref` optionnel, `result`, `scope` ; collecte et UI livrées en P17 (11 novembre 2026). H11 reste `SPECIFIED_NOT_DELIVERED`, H23 est hors produit (OD-17), H20 macOS `UNAVAILABLE(1120)`, H02/H03/H09 non couverts avec réserves. **Amendement v2.9** : H26 reste `DECLARED`, déclaration attribuée sans verdict, **non couverte** ; la cible macOS est **16/22 (72,7 %)** via 10 contrôles `TQ→S`, `H02` `B` pouvant ajouter un point si sa conclusion est prouvée. L'ancien 17/22 (73,9 %) est historique et superseded. |
| **OD-17 — CVE hors produit** | **Décidé le 17 novembre 2026** : les CVE ne sont **jamais** implémentées. H23 devient `OUT_OF_SCOPE_PRODUCT`, exclu du dénominateur de couverture et de toute revendication. Le code CVE et les bases NVD/CVE sont retirés. H02 conserve une table minimale de support OS ; H04-A reste le contrôle de disponibilité des mises à jour. | Aucune conclusion CVE, aucun matching, aucune maintenance NVD. `SUPPORT_ENDED_NO_UPGRADE_PATH` est un constat de cycle de vie P1, pas une CVE. G-01 reste à 50 entrées, H23 non-goal. |
| **OD-16 — Contrôle M01 des mises à jour** | **Décidé le 17 novembre 2026** : M01 exécute H04-A en lecture seule (Windows `Microsoft.Update.Session`, macOS `softwareupdate --list`), budget **120 s / 1 Mio**, sans installation ni redémarrage. L’hôte d’audit peut être connecté pour H04-A ; la clé reste hors ligne ; le cœur AAK reste network-denied ; seul le helper H04-A utilise Internet. H02/H23 restent optionnels sur snapshot local signé et `UNKNOWN` sans données. | Aucune conclusion « à jour » depuis `NO_UPDATES_FOUND` ; H02/H23 restent `UNKNOWN` sans snapshot ; G-01 inchangé. |
| **OD-15 — Référence macOS** | **macOS 27.2 (26B123)** sur MacBook Pro 14 Mac15,6 / Apple M3 Pro / 18 Go devient la référence de qualification V1. macOS 15/26 restent au **catalogue commercial**, sans qualification. | Remplace la référence macOS 15 de OD-5. Les campagnes F1/acceptance production, les mesures OPEN-CREDENTIALS et les tests de collecte se font sur 26B131. Aucune qualification des versions catalogue n'est déduite. **Build remplacée par OD-18.** |
| **OD-18 — Build macOS de référence** | **Décidé le 19 novembre 2026** : macOS **27.2.1 (26B131)** sur Mac15,6 / M3 Pro / 18 Go devient la build de référence, à la place de 27.2 (26B123). | Le modèle et la configuration matérielle d'OD-15 sont conservés. `inputs/v1-complete/od3-builds.toml` porte la build 26B131. Toute mesure F1/acceptance production sur macOS doit être rattachée à 26B131 ; une mesure sur 26B123 n'est pas qualifiante. |

### 6.3 Points ouverts restants et décision OD-1

**OD-1 — Confiance Clé A : décidé le 10 novembre 2026** (addendum, sans rouvrir les autres décisions) : modèle **software d'abord, matériel spécifié**.

| Élément | Décision |
|---|---|
| Profil V1 | `SOFTWARE_KEYSTORE_ONLY` |
| Matériel | `SPECIFIED_NOT_DELIVERED` (secure element/TPM/jeton) |
| Attestation | `NOT_CLAIMED` |
| Perte/vol de A | arrêt sûr, aucune copie hôte, mission non reprenable ; nouvelle mission avec nouvelle A et nouvel Envelope ID |
| Récupération | dernier état confirmé sur A uniquement ; `Backup B` ne restaure ni codes ni credentials |

| ID | Point | Défaut / état |
|---|---|---|
| **OD-2** | **Support OS minimal, sans CVE** (OD-17) : table réduite Windows/macOS, H04-A pour la disponibilité des mises à jour, `SUPPORT_ENDED_NO_UPGRADE_PATH` comme constat de cycle de vie P1. Aucune base CVE, aucun matching CVE. | H02 dispose d’une table minimale et d’un collecteur macOS/Windows ; H23 est un non-goal permanent exclu de la couverture ; l’audit continue après un constat lifecycle. |
| **OD-3** | **Décidé le 16 novembre 2026, build macOS mise à jour par OD-18** : macOS **27.2.1 (26B131)** sur MacBook Pro 14 Mac15,6 / M3 Pro / 18 Go ; Windows 11 26H2 Pro x64 build **26300.9974** sur Dell Pro Tower QCT1250, Intel Core i5, 32 Go DDR5, 512 Go NVMe, `x86_64`, `fr_FR`. | macOS prêt ; compatibilité 26H2 du QCT1250 **`NOT_VERIFIED`** (matrice Dell du 7 octobre 2026 : 24H2/25H2 seulement ; voir `docs/aak/v1-complete/AAK_OD3_Compatibilite_26H2_v1.md`). Acceptance Windows `TQ`/`BLOCKED` jusqu'à vérification ; G-08 retiré au profit de `docs/ACCEPTANCE-PRODUCTION.md`. |
| **OD-4** | **Décidé le 10 novembre 2026, configuré le 16 novembre 2026** : labo isolé `192.168.50.0/24`, routeur TP-Link ER605 WAN physiquement débranché, switch TP-Link TL-SG108E avec port miroir 7, NAS Synology `.30`, quatre imprimantes réseau `.51–.54`, adressage statique, Clonezilla pour Windows, Time Machine pour macOS. | Configuration `inputs/v1-complete/od4-lab.toml` au statut `PLANNED` ; installation physique et vérifications d'isolation à exécuter avant `READY`. Campagnes réseau/EC toujours `TO_RUN` ; aucun résultat déclaré. |

### 6.4 Arbitrage OD-14 — réserves H (11 novembre 2026)

Décisions du responsable produit, sans réouverture des règles G-01 :

| Point | Décision | Effet |
|---|---|---|
| **H26** | Schéma minimal de déclaration attribuée approuvé. Champs : `asset_id`, `backup_ref`, `test_date_utc`, `operator`, `evidence_ref` optionnel, `result`, `scope`. Déclaration stockée sur `Clé A`, attribuée à l'acteur, sans verdict. | H26 reste `DECLARATIF_SANS_VERDICT` ; collecte et UI livrées en P17. |
| **H11** | Maintenir `SPECIFIED_NOT_DELIVERED`. | Aucune lecture de hash ; contradiction shadow/hash non rouverte. |
| **H23** | Non-goal permanent (OD-17) : CVE jamais implémentées. | H23 `OUT_OF_SCOPE_PRODUCT`, exclu de la couverture. |
| **H20 macOS** | Maintenir `UNAVAILABLE(1120)`. | Aucune source native non privilégiée documentée. |
| **H02/H03/H09 macOS** | Maintenir les réserves existantes. | Non couverts ; le seuil 70 % est atteint via les 10 contrôles `TQ→S`, sans H26 et sans les déclarer conformes. |

Conséquence de couverture macOS réelle (amendement v2.9) : H26 reste `DECLARED` et **ne compte pas** ; la cible est **16/22 (72,7 %)** via 10 contrôles `TQ→S`, `H02` `B` pouvant ajouter un point si sa conclusion est prouvée. L'ancien 17/22 (73,9 %) est historique. Aucun seuil n'est modifié ; H02/H03/H09 restent des réserves visibles dans le rapport.

### 6.5 Arbitrages du 19 novembre 2026

Décisions du responsable produit, prises sur la base du plan d'exécution V1 complète. Numérotation attribuée le 19 novembre 2026.

| ID | Décision | Conséquence |
|---|---|---|
| **OD-19 — `R02`** | `R-02` reste **`POLICY_UNRESOLVED`** : aucun registre de couples par défaut autorisés n'est fourni. | La règle 202 reste bloquée ; `R-02` n'est pas couverte et la réserve est écrite. Aucun identifiant par défaut n'est inventé, stocké ou testé. |
| **OD-20 — `R23` — v2.9** | `R-23` devient `NEGOTIATE` SMB2 borné sur TCP/445, dialectes 2.0.2→3.1.1, lecture `SecurityMode`/`SigningRequired`, sans authentification ni montage ; SMB1-only → `UNAVAILABLE(SMB1_ONLY)`. | Preuve SHA-256 ; best-effort, jamais `S` avant acceptance. La couverture réseau reste séparée et sans seuil. |
| **OD-21 — `REM03`/`REM05` — v2.9** | `REM01/REM04/REM05` sont supportées macOS après acceptance ; `REM02/REM03/REM06` sont best-effort et retournent un refus motivé si le mécanisme n'est pas vérifiable. `REM03`/`REM05` ne sont plus `MANUAL_ONLY`. | Les EC restent bornées, avec pré-état, approbation unique, relecture et rollback (OD-23). Aucune commande générique n'est déclarée disponible. |
| **OD-22 — IA locale** | L'IA locale est **hors V1** : Alfred reste déterministe, sans réseau, shell, secrets ni pouvoir de verdict. | Statut `SPECIFIED_NOT_DELIVERED` au manifeste de capacités. Aucun modèle de substitution, aucune licence supposée. |
| **OD-23 — Retour arrière EC** | Le retour arrière des `REM01/02/04/06` **doit être implémenté** à partir de la valeur capturée dans le pré-état, avec consentement explicite et relecture indépendante. | L'état `Rollback` ne compte jamais comme correction réussie. Les cas de retour arrière entrent dans `C-EC`. |
| **OD-27 — Services déclarés — v2.9** | Une cible peut déclarer une liste fermée de services : `smb`, `ssh`, `rdp`, `telnet`, `ftp`, `vnc`, `rtsp`, `nfs`, `printing`, `http`, `https`, **`database`**. Le service `database` porte un champ `protocol` (`postgres`, `mysql`, `mssql`). Chaque service active ses contrôles sur un port standard, ou le premier port déclaré pour `http`/`https`. Un service inconnu est refusé (`TARGET_LIST_INVALID_SERVICE`). | Aucun balayage de ports : seuls les contrôles du service déclaré sont exécutés. Un service déclaré n'est pas une preuve ; la preuve reste la réponse du contrôle. Oracle est `UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)`. |
| **OD-28 — `R03` — v2.9** | `R03` exécute un handshake pré-auth DB : PostgreSQL (`SSLRequest`, verdict `INCERTAIN`), MySQL/MariaDB (greeting), MSSQL (PRELOGIN). Oracle `UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)` ; service inconnu `UNAVAILABLE(R03_DB_PROTOCOL_UNSPECIFIED)`, jamais HTTP. | Aucun contrôle étiqueté à tort. La couverture réseau reste séparée et sans seuil ; les refus sont motivés. |
| **OD-25 — Liste de cibles déclarée** | **Décidé le 19 novembre 2026** : la liste de cibles est un fichier TOML (`version = 1`, `[[asset]]` avec `label`, `ipv4`, `mac`, `ports`, `expected_os`). Bornes : 128 actifs, 256 Kio, adresses obligatoirement dans les CIDR déclarés. | Une cible n'entre dans le périmètre que par import ou confirmation explicite d'un voisin observé. Le parseur refuse avec un code stable et l'index de l'actif ; aucune valeur n'est corrigée. Voir `docs/aak/network/AAK_Liste_Cibles_v1.md`. |
| **OD-26 — Passe réseau bornée** | **Décidé le 19 novembre 2026** : une passe réseau dure 10 minutes au plus, puis l'auditeur choisit explicitement de poursuivre ou de clôturer avec couverture partielle. | Coupure entre deux contrôles ; aucun rejeu d'un couple `(cible, contrôle)` traité ; pas de reprise automatique après fermeture ; une nouvelle passe ne requiert pas une nouvelle approbation du plan, mais ajouter une cible en requiert une. La clôture partielle enregistre `NETWORK_COVERAGE_PARTIAL` ; aucun seuil réseau n'est introduit. |
| **OD-24 — Harnais F1** | Rejeu orchestrateur (mêmes `UiEvent`) sur macOS 27.2.1 et Windows 26H2, `tauri-driver` sur Windows uniquement, passe UI macOS documentée et horodatée. | `tauri-driver` ne fournit pas de pilote macOS ; cette limite est écrite dans le rapport F1. Aucune automatisation UI macOS n'est revendiquée. |

### 6.6 Disposition finale des 7 points ouverts de la V1 limitée

| Point | Disposition | Justification |
|---|---|---|
| `A-09` | **Close** — CVE hors produit (OD-17), H02 sur table minimale locale | Aucun snapshot EOL/CVE n'est requis ; H23 exclu de la couverture |
| `A-12` | **Close avec réserves** — informations manquantes identifiées et nommées | Règles `R-10`/`R-12`/`R-13`/`R-15`, référentiel `R-21`, politique `R-22`, méthode `H-11` : `POLICY_UNRESOLVED`, non couverts |
| `C-10` | **Résolue par OD-3/OD-18** — builds de référence figées | macOS 27.2.1 (26B131) et Windows 26H2 (26300.9974) ; les campagnes restent à exécuter (Phase 5) |
| `C-12` | **Close** — aucun composant n'est bloqué par une information technique absente | Les seuls manques sont des backends nommés (OD-19 à OD-21), pas des prérequis de démarrage |
| `D-05` | **Close** — profils effectivement livrés identifiés | X25519/age en `TEST` (P21), signature Ed25519 `TEST` étiquetée, lecteur T1.1 ; aucun profil déduit du seul format |
| `V-B2` | **Résolue par OD-18** — build macOS et build Windows identifiées | La question portait sur macOS 15 ; la référence est désormais 27.2.1 (26B131) |
| `C-11` | **Close** — opérations réseau et EC déterminées | `R20` séparé, autorisations `NetworkProbeApproval` et `SingleUseEcApproval`, cibles dans un CIDR déclaré ; `R02`/`R23` restent indisponibles par décision |

## 6.7 Décisions production v2.9 (27–28 novembre 2026)

Décisions enregistrées dans `docs/DECISIONS.md` et le plan `docs/PRODUCTION-PLAN.md`.

| ID | Décision |
|---|---|
| H-01 | `PLATFORM_ANCHORED_LOCAL_TIME` ; `K_time` PR2, permissions restrictives, `NON_PRODUCTION` pour l'horodatage critique avant PR6, enveloppe `K_enc` PR6, anti-rollback ; pas d'UTC authentifiée ni TPM/SE. |
| H-02 | `SECRET-SCRYPT-V1` en émission uniquement ; X25519 historique en lecture ; `UNBOUND`. |
| H-03 | Backup B `Argon2id(passphrase_B, sel B)`, manifeste signé, clé organisation certifiée par l'ancre racine, restauration sans `Clé A`, aucun code/credential/secret. |
| H-04 | `R03` DB (`postgres`, `mysql`, `mssql`) ; Oracle `UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)` ; `R23` `NEGOTIATE`. |
| H-05 | EC macOS `REM01/04/05` supportées ; `REM02/03/06` best-effort/refus motivé. |
| H-06 | Multi-missions séquentielles (ratifiée PR0). |
| H-07 | Pas de legal hold V1 ; purge sur plan approuvé + `DeletionRecord` ; limitation signée. |
| H-08 | Windows : VM CI hors LAN + machine réelle/VM bridgée sur VLAN isolé (R01–R19/R23/R24) + VLAN R20 ou réserve + machine réelle jetable EC. |
| H-09 | Ancre racine épinglée + rotation/révocation signées par autorité distincte. |
| H-10 | `test-harness` PR1, dépendance optionnelle, split `aak-runtime`/`aak-test-doubles` PR3 (ratifiée PR0). |
| H-11 | Clé d'export organisationnelle V1, délégation ultérieure (ratifiée PR0). |
| H-12 | Références exactes PR0, catalogue « dernier patch à l'acceptance ». |
| H-13 | EC machine réelle jetable, snapshot/rollback, compte test. |
| H-14 | `R01` session/tree d'abord, SRVSVC ensuite (ratifiée PR0). |
| H-15 | Rétention/purge sur `A` seulement ; `B` client-owned. |
| EP-1–EP-5 | Protection logicielle `Clé A`, implémentation PR6/PR7, validation PR8. |
| T1.1 | CLI portable minimale macOS + Windows, signée, incluse dans l'acceptance. |
| Release | macOS **et** Windows requis ; certificats externes ; SBOM CycloneDX ; Windows 26H2 `TQ`/`BLOCKED` jusqu'à vérification. |

G-08 est retiré et remplacé par `docs/ACCEPTANCE-PRODUCTION.md` ; `docs/QUALIFICATION-STATUS.md`
est supprimé. Les copies du corpus restent inchangées ; l'addendum de travail
`docs/aak/corpus/AAK_Addendum_Production_v2.9.md` porte les précisions.

## 7. Décisions déjà validées, non rouvertes

Les décisions suivantes sont référencées, pas revalidées :

- **V1–V9** (`docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md`) : registre des contrôles, priorisation P1–P4, incertitude vs gravité, couverture V4/V5/V6, rapport partiel, budget de finalisation, dépassement, profil unique.
- **A1–A7** (`docs/aak/corpus/mise-a-jour-section-25-authentification-permissions.md`) : expiration auditeur, révocation, inactivité, déverrouillage dirigeant, élévation, purge, arrêt sûr.
- **Q-012 / Q-019**, **OPEN-72H**, **OPEN-CREDENTIALS**, **EXEC-BUDGETS**, **OPEN-HOST-ONLY**, **O09**, **E6-O08**, **E7-O05**, **H11**, **OPEN-SCHEMAS**, **OPEN-CHANGE**, **OPEN-BYOD**, **OPEN-RETENTION-12M**, **E4 destination/signature**, **27 remédiations/A/M/P**, **modèle métier**, **architecture fonctionnelle**.
- **70 % hôte global**, réseau séparé, pas de seuil par poste.

## 8. Réponses au Questionnaire V1 (74 questions)

### 8.1 R-01 à R-05 — base examinée

| ID | Réponse | Référence / preuve | Couverture |
|---|---|---|---|
| R-01 | Base utilisée : `AAK_Decisions` v1.0 (5 nov.), V1–V9, A1–A7, référence générale du 28 oct., code du 9 nov. Les révisions v1.1 et v2.1 sont intégrées dans ce registre ; v1.0/v1.1/v2.0 restent historiques. | `docs/aak/AAK_Decisions_2026-11-05.md`, `docs/aak/corpus/`, `docs/PLAN.md` | Couvert |
| R-02 | Révision du code : snapshot de travail du 9 nov. 2026, sans git ; binaire `target/release/aak-tauri` du 6 nov. ; 136 tests Rust et 87 tests Vitest déclarés. | Workspace, `cargo test -- --list`, `npm test` | Partiellement couvert |
| R-03 | Périmètre retenu : V1 limitée (Q3) — H01–H09 macOS réels, réseau/H10–H26/EC/export local simulés ou partiels. Le manifeste de capacités ne couvre que H01–H26. | `orchestrator.rs:993`, `m01_to_m03_collectors.rs:686` | Partiellement couvert |
| R-04 | V0 réalisée : parcours TEST 3→8, snapshot/reprise, auth, journal, H01–H09 macOS, JSON/Markdown. V1 limitée : rapport/export local vérifiés, distinction réel/simulé, corrections 1A. V1 complète : réseau, H10–H26, EC, Export v2. | `docs/PLAN.md`, code | Partiellement couvert |
| R-05 | Contradictions restantes : formule de priorité inventée (G-01), budget module 30 s/1 Mio non appliqué, `Partial`→`Valide`, Backup B factice, H11 catalogue vs décision. Windows 25H2/23H2 tranché par Q1 (23H2), puis révisé par OD-5 (26H2) en v2.1 ; `AAK_Decisions` v1.1 est intégrée dans v2.1. | Ce registre, sections 6 et 9 | Partiellement couvert |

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
| A-09 | H02 utilise une table minimale ; H23/CVE est hors produit (OD-17). Aucune base CVE. | `support.rs`, OD-17 | Couvert avec réserve H02 non qualifié |
| A-10 | H11 `SpecifiedNotDelivered`, aucune lecture de hash ; le code ne collecte pas H11. | `m01_to_m03_collectors.rs:710`, décision H11 | Couvert |
| A-11 | Le moteur a 13 tests, l'adaptateur des tests génériques ; pas de tests par contrôle/règle. | `rules_engine.rs`, `sim_ports_and_alfred.rs` | Partiellement couvert |
| A-12 | Manquent : règles H11/H21/H24, R-02/R-21/R-22. CVE hors produit (OD-17) ; H02 table minimale. | G-01, Q5, OD-17 | Partiellement couvert |

### 8.3 B-01 à B-05 — protection / récupération

| ID | Réponse | Référence / preuve | Couverture |
|---|---|---|---|
| B-01 | Le report du point B et la distinction Backup B `SIMULATED` (V1 limitée) / réelle TEST (V1 complète) sont intégrés au registre v2.1, à la note v1.1 et à `PLAN.md`. | `PLAN.md`, ce registre Q2, note v1.1 | Couvert |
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
| C-10 | Aucune campagne d'acceptance production Windows ni macOS 27.2 ; hôte macOS 27.2. Référence Windows 26H2 (OD-5, v2.1) ; build 26300.9974 à tester ; tests à exécuter. | Q1/Q10, `sw_vers` | Manquant (tests) |
| C-11 | Réseau simulé, R20 non séparé, EC non réelles ; méthodes/cibles/autorisations non opérationnelles. | `run_network`, Q3 | Manquant |
| C-12 | H23/CVE hors produit (OD-17) ; H02 table minimale ; R-02/R-21/R-22/OUI/lab/builds fournis (Q10) ; méthodes à qualifier. | Q10, OD-17 | Partiellement couvert |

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
| V-A1 | La note v1.0 et ce registre identifient la cible comme V1 de démonstration en laboratoire, non produit commercialisable. | Note v1.1, Q3 | Partiellement couvert (à finaliser) |
| V-A2 | Réel/simulé/indisponible distingués dans l'UI et les notices ; le manifeste contredit H10–H26 ; Q4 A impose le split réel/simulé. | UI, `capability_manifest`, Q4 | Partiellement couvert |
| V-A3 | Gel documentaire, démarrage et réception sont distingués dans la note v1.0 ; les reports production restent hors blocage du scénario. | Note v1.1 | Couvert |
| V-B1 | Q1 retenait 23H2 x64 ; la référence est désormais **Windows 11 26H2 x64** (OD-5, v2.1). | Q1 B, OD-5 | Décidé (révisé v2.1) |
| V-B2 | Q0 doit préciser les builds exactes ; macOS 27.2 (26B123) fourni ; build Windows 11 26H2 26300.9974 fournie ; compatibilité QCT1250 `NOT_VERIFIED`. | Q10, OD-3/OD-15 | Partiellement couvert |
| V-B3 | Depuis OD-5, 26H2 est la référence ; d'éventuels résultats obtenus sur 23H2 sont historiques et ne valent pas qualification sur 26H2. | Q1 B, OD-5 | Décidé (révisé v2.1) |
| V-E1 | Dernière exécution terminée = référence ; exécution interrompue ne remplace pas ; Q6 A. Non implémenté. | Q6 A | Décidé, non implémenté |
| V-E2 | L'exécution retenue n'est pas identifiable dans un historique de runs ; modèle Session/Run non implémenté. | Modèle métier, code | Manquant |
| V-E3 | L'historique des exécutions n'est pas conservé ; un seul baseline par poste. | `HostCoverageSoA` | Partiellement couvert |
| V-E4 | « Terminée » n'est pas raccordé à HST02/HST08 ; pas de statut d'exécution. | Étape 7, code | Manquant |
| V-G1 | La suppression vérifiée est intégrée à la note v1.1 et au plan v1.3 (Q7 A). | Q7 A, note v1.1 | Couvert |
| V-G2 | Les emplacements à recenser sont listés dans la note (supports, dossiers, sorties, temporaires, copies). | Q7 A, note | Partiellement couvert |
| V-G3 | Moyen de suppression/vérification à définir ; aucune promesse d'effacement absolu. | Note v1.1 | Partiellement couvert |
| V-G4 | Examen/réception avant suppression : séquence prévue dans la note. | Note v1.1 | Partiellement couvert |
| V-G5 | Périmètre expérimentation vs configurations de remédiation : à expliciter avant suppression ; pas d'effacement de journaux système. | Q7 A | Partiellement couvert |
| V-H1 | `AAK_Decisions` v2.1 est le registre unique ; v1.0/v1.1/v2.0 restent dans l'historique. | Ce document | Couvert |
| V-H2 | Le plan `AAK_Plan_V1_Complete.md` v1.3 reprend décisions/travaux/reports ; `PLAN.md` et `AGENTS.md` sont alignés sur 26H2 et v2.1. | `PLAN.md`, plan v1.3 | Couvert |
| V-H3 | `CONTEXT.md`, `DESIGN.md`, `PLAN.md` et `AGENTS.md` sont alignés sur le registre v2.1 et la note v1.1. | Docs projet | Couvert |
| V-H4 | Transmission, réception technique et qualification sont distinguées dans la note v1.0. | Note v1.1 | Couvert |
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
- **Travaux restants** : G-01 à G-07 ; G-08 retiré, corrections 1A, Lot D/E/F, tests de qualification.
- **Inputs** : OUI, R-02, R-21, R-22, réseau labo, macOS 27.2 (26B123) fournis ; Windows 11 26H2 build 26300.9974 fourni, compatibilité QCT1250 `NOT_VERIFIED` ; CVE hors produit, H02 table minimale.
- **Avis** : **démarrage possible avec réserves ciblées** pour la V1 limitée. Les réserves sont G-01 (registre règles/priorités), G-02/acceptance production (adaptateurs et acceptance), corrections 1A. CVE hors produit ; H02 table minimale. (v2.1 : G-02 = adaptateurs multi-OS ; G-04 = crypto/matériel.)
- **V1 complète (v2.1)** : décisions produit OD-5 à OD-13 tranchées (section 6.2) ; points ouverts OD-1 à OD-4 avec défauts (section 6.3).

## 9. Registre des écarts réels

| Écart | Référence | Information absente / contradiction | Fonction impactée | Nature | Suite |
|---|---|---|---|---|---|
| G-01 | `bloc-6-decisions`, `reference-generale` | Registre détaillé règles/priorités non rédigé ; formule de priorité codée en dur non sourcée | Moteur de règles, constats, priorités | Spécification | Ingénierie rédige (Q5 A), revue produit des nouveaux critères |
| G-02 | Catalogue, `reference-generale` | Adaptateurs multi-OS non qualifiés ; Windows 11 26H2/macOS 27.2 non testés ; réseau/EC absents | Collecteurs, réseau, EC | Tests/qualification | Q10 inputs, campagnes labo |
| G-03 | `reference-generale` | Protocole transactionnel de persistance et de récupération (commit, journal, checkpoint, concurrence, restauration) non entièrement instancié | Persistance, reprise | Spécification | Définir le protocole et sa récupération |
| G-04 | `reference-generale` | Chiffrement opérationnel A/B, stockage des vérificateurs et dispositifs exacts non instanciés ; couche cryptographique susceptible de changer (OD-12) | Crypto interne, matériel | Spécification/production | Choix provisoires, qualification ultérieure |
| G-05 | V7–V9, Export v2 | Budget de finalisation non implémenté ; estimations de taille/réservations non toutes chiffrées | Export, stockage | Spécification/développement | Compléter la comptabilité et implémenter les paramètres validés |
| Couverture | V4–V6, `stage8_report_and_closure.rs` | Couverture détaillée non alignée : `origin_sim_mask` ignoré, `Partial`→`Valide` (voir aussi 1A-06) | Couverture, rapport | Développement | Corriger V4/V5, split réel/simulé |
| G-06 | `reference-generale` | Sort des dossiers non validés | Rétention | Décision | Q8 A : 12 mois après dernière activité |
| G-07 | Note, `reference-generale` | Matrice de traçabilité exigences→fonctions/tests incomplète | Gouvernance | Documentation | Compléter avant réception |
| G-08 (retiré) | Acceptance production | Remplacé par `docs/ACCEPTANCE-PRODUCTION.md` | Traverse | Preuves | Exécuter l'acceptance |
| 1A-01 | `volume_store_and_key.rs:376` | Payload snapshot supprimé sur `Unknown` | Reprise, intégrité | Développement | Corriger avant démo |
| 1A-02 | `auth_and_secrets.rs:247` | Record de credentials à SHA-256 non clé | Authentification | Sécurité/production | Décider du modèle de menace ou corriger |
| 1A-03 | `orchestrator.rs:2354` | Backup B = 32 octets, `Verified` sans données | Clôture | Développement | Q2 A : marquer `SIMULATED` |
| 1A-04 | `submit_secret_ui` | Secret d'export écrasable | Export | Développement | Garde de session |
| 1A-05 | `cockpit-app.ts:825` | UI recovery non rafraîchie après erreur | Reprise | Développement | `getProjection()` dans le catch |
| 1A-06 | `sim_ports_and_alfred.rs:223` | `Partial`→`Valide` | Constats | Développement | Mapper `Incomplet` |
| 1A-07 | `orchestrator.rs:1592` | Commit d'activation avant gardes/temps | Activation | Développement | Recheck avant écriture |
| Inputs | Q10/OD-17 | CVE hors produit ; H02 table minimale | H02 | Input | H02 non qualifié ; H23 non-goal |
| Input Windows | OD-5/OD-3 | Compatibilité Windows 11 26H2 du Dell Pro Tower QCT1250 non établie par Dell | D6, F1, E1 | Input/qualification | Confirmation Dell ou test d'installation |
| REM-03/REM-05 | Catalogue des remédiations, OD-7 | Backends exacts non définis | E1 | Développement | Fermer avant campagne ; `AM` d'ici là |
| Modèle IA final | OD-8 | Modèle final non téléchargé ; artefacts non qualifiés | Alfred IA (AL-3/AL-4 du plan) | Input/qualification | Repli déterministe ; `SPECIFIED_NOT_DELIVERED` |

## 10. Statut d'implémentation — Tranche 1A corrigé

| Élément | Statut v2.1 | Preuve / réserve |
|---|---|---|
| C1 — snapshot | Réalisé avec réserve | DTO/enveloppe/relecture ; **payload supprimé sur `Unknown`** (1A-01) ; corriger avant clôture. |
| C5 — open_mission | Réalisé | Commande/UI/reprise ; tests. |
| C2 — horloge hôte | Réalisé TEST / bloqué PRODUCTION | `LabSystemClock`/`Uncertain` ; Stage 3 bloque la production. |
| C3 — journal double slot | Réalisé avec réserve | Double slot, tests ; qualification physique non démontrée. |
| C4 — Argon2id + 72 h D07 | Réalisé avec réserve | Argon2id/Base32/D07/renouvellement ; record de credentials à MAC non clé (1A-02). |
| D1 — preuves persistées | Réalisé | `ArtifactRef` réel, livrables JSON/Markdown ; réseau/H10–H26 non persistés. |
| C6 — incidents | Réalisé avec réserve | Tests journal/reprise/incidents ; UI recovery à corriger (1A-05). |

### 10.1 Note d'intégration au dépôt (9 novembre 2026)

Le dépôt AuditKey ne contient pas encore les branchements IA locaux (Alfred statique), le lecteur-vérificateur T1.1, la Backup B réelle, ni la signature/chiffrement d'export. Ces éléments sont **décidés** dans le plan v1.3 et ce registre, mais restent **à implémenter et qualifier**. Les décisions OD-8 et OD-11 décrivent la cible V1 complète, pas l'état actuel du code. La V1 limitée reste celle de Q3.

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
3. **Couverture, G-05, G-02** : aligner la couverture V4/V5, implémenter le budget de finalisation, qualifier les adaptateurs.
4. **Note de cadrage v1.1** : finaliser avec OD-5 à OD-13, G-01–G-07 ; G-08 retiré et les réserves.
5. **Mettre à jour `CONTEXT.md`, `DESIGN.md`, `PLAN.md`** avec ce registre et la note.
6. **Lot D** : D0/D4a/D5, puis D2a/D3a, D2b/D2c/D3b, D4b/D5/D6.
7. **Lot E/F** : finalisation, réception, bilan de faisabilité.
8. **V1 complète** : appliquer `AAK_Plan_V1_Complete` v1.3 et les décisions OD-5 à OD-14 ; fournir la build Windows 11 26H2 ; livrer P17 (déclaration H26) sur GO explicite.

## 13. Références

- `docs/aak/corpus/` (index et hashes)
- `docs/aak/AAK_Note_Cadrage_Orchestration_Demonstrateur.md` v1.1
- `docs/aak/AAK_Questionnaire_Verification_Implementation_V1_Consolidee.md`
- `docs/aak/corpus/AAK_Catalogue_Commandes_v2.md`
- `docs/aak/corpus/AAK_Catalogue_Remediations_v2.md`
- `docs/aak/corpus/AAK_Export_v2.md`
- `docs/aak/corpus/AAK_Moteur_de_Regles.md`
- `docs/aak/AAK_Plan_V1_Complete.md` v1.3
- `docs/CONTEXT.md`, `docs/DESIGN.md`, `docs/PLAN.md`
- Open-Memex, scope projet AuditKey, décisions du 5 et 9 novembre 2026.
