# CONTEXT — Alliance Audit Key (AAK) — Démonstrateur intégré V0 (Étapes 3 à 8)
Version: 2.0 — 10 novembre 2026
Status: Validated
Périmètre: V1 limitée (démonstration) + V1 complète (laboratoire, plan v1.3)

> **Note production (28 novembre 2026)** : G-08 est retiré et remplacé par
> `docs/ACCEPTANCE-PRODUCTION.md`. Les références G-08 de ce document sont **historiques** ;
> le plan de référence est `docs/PRODUCTION-PLAN.md`.

> **Lecture actuelle (14 décembre 2026)** : les entrées datées de ce document sont des
> instantanés. Les statuts courants sont dans `capabilities/v1/manifest.json`,
> `docs/PRODUCTION-SCOPE.md`, `docs/ACCEPTANCE-PRODUCTION.md`,
> `docs/ALIGNMENT-V3/QUALIFICATION-STATUS.md` et
> `docs/ALIGNMENT-V3/LOT5-RELEASE-READINESS.md`. F1–F3 ont notamment aligné `R01` Windows,
> `NET00/NET01`, `H09/H11` et `R13` sur le code réel.

## 0. Statut du socle P0 (10 novembre 2026)

Le P0 « Socle de vérité » est réalisé et vérifié :

- provenance obligatoire des événements (`aak-ports::origin`) ; un événement `SIMULATED` est refusé avant toute transition en `PRODUCTION` ;
- manifeste de capacités par fonction/OS/architecture (`aak-ports::capability`, `capabilities/v1/manifest.json`) de 158 entrées couvrant les 50 contrôles, `NET00/NET01`, `NET02..NET08`, les 17 EC cataloguées et les fonctions transverses ; aucune capacité `TESTED_ON_IDENTIFIED_CONFIG` sans preuve ; la matrice UI expose `IMPLEMENTED_UNTESTED` pour les collecteurs non qualifiés ;
- table de transitions globale fermée (`aak-core::transition`) et règles de commit gate (`aak-core::commit`) ;
- testkit dev-only (`aak-testkit`) et scanner de secrets (`scripts/scan-secrets.sh`) ;
- badge `SIMULATED (TEST)` / `REAL` déjà exposé par le cockpit et couvert par les tests UI.

Les statuts `TESTED_ON_IDENTIFIED_CONFIG` restent interdits jusqu'aux campagnes macOS 27.2 et Windows 11 26H2 (OD-3/OD-4). Le P0 ne qualifie aucune capacité réelle supplémentaire.

## 0.1 Statut P1 — corrections 1A (10 novembre 2026)

Les sept corrections 1A sont soldées :

- **1A-01** : le payload snapshot est conservé sur `UNKNOWN` ; un `StateSnapshot` sans payload est refusé (`InconsistentBlocked`), et l'activation utilise désormais `ActivationRecord`.
- **1A-02** : l'intégrité du record de credentials est explicitement limitée à un SHA-256 non clé, tamper-evident seulement ; l'authenticité production reste liée à OD-1.
- **1A-03** : Backup B est en état `SIMULATED` jusqu'à E6, y compris si l'adaptateur marque l'artefact `Real` ; la clôture démo est explicite et la clôture stricte refuse une backup non réellement vérifiée.
- **1A-04** : `SECRET_UI` ne peut plus écraser un handle d'export généré par le noyau.
- **1A-05** : l'UI rafraîchit la projection avant d'afficher le bandeau de récupération.
- **1A-06** : `Partial` devient `Incomplet` ; aucune priorité n'est inventée avant G-01 (`priority = None`).
- **1A-07** : l'activation vérifie temps, intégrité/capacité de `Clé A` et état d'activation avant le commit ; aucun enregistrement d'activation n'est écrit si le préflight échoue.

Durcissements issus de la revue P1 : `Clé B` ne peut pas être une alias de `Clé A` ; le collecteur simulé expose `SIMULATED_TEST_ONLY` et non `AVAILABLE_VERIFIED` ; les règles sont liées aux vrais identifiants mission/session/actif ; la limite d'intégrité non clé est affichée en notice. Réserves maintenues : Backup B réelle en E6, authentification clé/secure element en OD-1, priorité G-01 et interface bilingue en P10.

## 0.2 Statut P2 — G-01 (10 novembre 2026)

Le registre des 50 contrôles est figé dans `docs/aak/g01/AAK_G01_Registre_v1.md` et `rules/v1/g01.toml` :

- 22 contrôles `DOCUMENTED_PARTIAL` (prédicat documenté ou attendu implicite, sans seuil/priorité inventé) ;
- 17 contrôles `INFORMATIVE` (inventaire/observation, aucun constat défavorable automatique) ;
- 9 contrôles `POLICY_UNRESOLVED` motivés : R-02, R-10, R-12, R-13, R-15, R-21, R-22, H-02, H-11 ; R-17 et H-23 sont `OUT_OF_SCOPE_PRODUCT` (CVE hors produit).
- table P1–P4 complète arbitrée (`G01-ARB-2026-11-10`) : 17 P1, 14 P2, 12 P3, 7 P4 ;
- seuils arbitrés pour R-01, R-03, R-12, R-13, H-07, H-12, H-14 ; les intrants absents restent hors exécution V1 ;
- H-15 est explicitement non applicable sur macOS.

Le registre ne transforme pas une lacune en règle : les contrôles bloqués gardent une priorité par défaut mais ne produisent aucun verdict tant que leur règle ou intrant manque.

## 0.3 Statut P3 — G-02 (10 novembre 2026)

La matrice des adaptateurs est figée dans `docs/aak/g02/AAK_G02_Adaptateurs_v1.md` :

- HST01 et H-01..H-09 réels : `IMPLEMENTED_UNTESTED` sur macOS/Windows, avec `UNAVAILABLE`/`N/A`/`SND` motivés ;
- H-10..H-26 réels : livrés en P16 (`IMPLEMENTED_UNTESTED`), H26 livré en P17 comme `Declared` ; H11 reste bloqué, H23 est hors produit, H15/H19/H21 N/A macOS et H20 macOS indisponible ;
- doublures hôte, réseau et EC : `SIMULATED_TEST_ONLY` (REM-03/05 `SND`) ;
- budgets 5 s/64 Kio par contrôle, `CancelToken`, commandes absolues, aucun shell libre ;
- aucun test Windows 26H2 ni macOS 27.2 à ce stade ; aucune capacité `AVAILABLE_VERIFIED` revendiquée.

## 0.4 Statut P4 — G-03 (10 novembre 2026)

Le protocole de persistance/récupération est figé dans `docs/aak/g03/AAK_G03_Persistance_v1.md` :

- séquence `intent → commit → slot → suppression intent`, avec `fsync` et relecture SHA-256 ;
- points de crash C0–C6 : `ResolvedNoEffect`, `ResolvedCommitted`, `InconsistentBlocked`, aucun rejeu ;
- verrou exclusif `.aak_store.lock` (advisory lock OS) : un seul adaptateur par `Clé A`, libéré au drop ;
- snapshot orphelin ignoré ; `StateSnapshot` sans payload refusé ;
- limites : SHA-256 non clé (OD-1), pas de qualification physique de coupure (Q-019), verrou non sécurité, `Backup B` distincte.

## 0.5 Statut P5 — G-04 (10 novembre 2026)

OD-1 est tranché : **software d'abord, matériel spécifié** (`SOFTWARE_KEYSTORE_ONLY`, matériel `SPECIFIED_NOT_DELIVERED`, attestation `NOT_CLAIMED`). Le profil est documenté dans `docs/aak/g04/AAK_G04_Crypto_v1.md` :

- Argon2id 64 MiB/t=3/p=1, sel par mission, domaines `DIRECTOR-V1`/époque auditeur ;
- record de credentials 156 octets, code brut jamais stocké, SHA-256 non clé tamper-evident seulement ;
- 3 échecs persistants, 72 h auditeur, verrou 10 min, secret d'export 60 s ;
- perte/vol de A : arrêt sûr, aucune copie hôte, mission non reprenable ; nouvelle mission avec nouvelle A ;
- matériel/attestation non revendiqués ; signature d'export en E4.

## 0.6 Statut P6 — G-05 (10 novembre 2026)

La politique de budget de finalisation est figée dans `docs/aak/g05/AAK_G05_Budget_v1.md` et `aak-core::budget` :

- réserve `R = 2 Gio` non consommable ;
- workspace `W = 2×S + 256 Mio` ; condition `F − W ≥ R` sur `Clé A` ;
- destination : ciphertexts + descripteur/signature + 64 Mio + `R` ;
- seuils 70 % (avertissement) et 90 % (blocage nouvelle collecte) ;
- réservation atomique et anti-troncature (`WouldTruncate`, jamais `min`).

`S` et `C` restent à instancier avant recette E4/E6 ; la réservation logique n'est pas une frontière de sécurité.

## 0.7 Statut P7 — G-06 (10 novembre 2026)

La rétention est figée dans `docs/aak/g06/AAK_G06_Retention_v1.md` et `aak-core::retention` :

- dossier validé : 12 mois calendaires après validation finale ;
- dossier non validé : 12 mois calendaires après dernière activité, puis purge ;
- exception recette : uniquement dossier produit non validé, avec preuves de recette et sans données d'expérimentation ; revue manuelle, aucune durée inventée ;
- données d'expérimentation : purge obligatoire après fin de campagne (Q7) ;
- purge simulée (`PurgePlan`, `simulated = true`), aucune suppression réelle ni effacement absolu.

## 0.8 Statut P8 — G-07 (10 novembre 2026)

La matrice de traçabilité est figée dans `docs/aak/g07/AAK_G07_Tracabilite_v1.md` et `docs/aak/g07/traceability.toml` :

- 161 exigences : Q1–Q11, OD-1–OD-16, V1–V9, A1–A7, 1A-01–1A-07, G-01–G-07, AP-01, P0–P33, H-01–H-26, R-01–R-24 ;
- chaque entrée a au moins un lien documentation/code/test ;
- 57 `IMPLEMENTED`, 54 `PARTIAL`, 15 `DECIDED`, 15 `DEFERRED`, 0 `OPEN` ;
- les liens sont vérifiés par `g07_requirement_links.rs` ; les 50 contrôles pointent vers `rules/v1/g01.toml` et les tests G-01 ;
- la matrice est régénérable par `scripts/generate-g07.py`.

## 0.9 Statut P9 — G-08 (10 novembre 2026)

G-08 est **préparé mais non exécuté** :

- OD-3 fixée pour macOS : macOS **27.2 (26B123)** sur MacBook Pro 14 Mac15,6 / M3 Pro / 18 Go ; Windows 11 26H2 Pro x64 build **26300.9974** sur Dell Pro Tower QCT1250 ; compatibilité 26H2 `NOT_VERIFIED` côté Windows ;
- OD-4 décidée : labo isolé sans Internet, snapshots/rollback, preuves horodatées SHA-256, signataire responsable produit ;
- plan de 10 campagnes (`C-HOST-MACOS`, `C-HOST-WINDOWS`, `C-NETWORK`, `C-EC`, `C-EXPORT`, `C-BACKUP`, `C-CRYPTO`, `C-RETENTION`, `C-OFFLINE`, `C-AUDIT`) ;
- `C-EC` reste `PARTIAL` (REM-03/05) ; toutes les autres `TO_RUN` ;
- aucun `PASS`/`QUALIFIED` déclaré ; le test G-08 refuse toute campagne non exécutée marquée comme réussie.

## 0.10 Statut P10 — D4 (10 novembre 2026)

Le moteur consomme désormais le registre G-01 versionné :

- `RuleCatalog` charge le TOML embarqué, vérifie `manifest.toml` + `MANIFEST.sha256`, puis valide les 50 entrées ;
- chaque contrôle a un `rule_id` stable (H 101–126, R 201–224) et une priorité P1–P4 issue de G-01 ;
- `INFORMATIVE` compte si l'observation est exploitable (Valid/Partial), sans constat défavorable ;
- `POLICY_UNRESOLVED` reste non couvert ;
- l'adaptateur de règles ne contient plus de formule de priorité ni de seuil métier.

## 0.11 Statut P11 — D2/D3 (10 novembre 2026)

Le réseau est structuré par des garde-fous et plans déterministes :

- `ScopeGuard` refuse public, partagé/ambigu, non autorisé ou périmètre obsolète ;
- `DiscoveryPlan` exige une approbation et un plan non vide ; NET07 est strictement passif ;
- `NetworkControlPlan` couvre R01–R24 et exige une approbation séparée pour R20 ;
- l'orchestrateur exécute la découverte approuvée puis 23 contrôles, R20 restant non exécuté sans accord dédié ;
- auto-rattachement : hostname + hardware ID + candidat unique + zéro contradiction, sinon revue humaine ;
- `NOM-PC-V1` reste unique et ne modifie ni `asset_id` ni hostname ;
- doublures réseau en `SIMULATED_TEST_ONLY`.

La capture réseau réelle n'est pas livrée ; G-08 `C-NETWORK` reste `TO_RUN`.

## 0.12 Statut P12 — E3 (10 novembre 2026)

Le rapport réel est structuré par `aak-core::report::ReportCandidate` :

- digest canonique incluant `audit_id`, version et SHA-256 du ruleset G-01, couverture gelée, findings, réserves et décisions ;
- findings triés par `rule_id`/contrôle, réserves R20/H02 explicites ; H23 hors produit ;
- `stage8_prepare` refuse un candidat sous 70 % (`ProgressOnly`) ;
- `stage8_submit` et `stage8_validate` refusent un candidat dont le digest a changé (ruleset ou couverture) ;
- `CandidateCoverageChanged` si la couverture live diffère de la couverture gelée ;
- décisions humaines vides jusqu'à E2.

## 0.13 Statut P13 — E4a (10 novembre 2026)

Le cœur du pipeline export est livré dans `aak-export` :

- manifeste T1–T7, catégories fermées, hashes/tailles, digest ;
- signature Ed25519 **TEST** et statement lié au manifeste ;
- chiffrement de remise historique **TEST** (`SECRET-SCRYPT-V1-TEST`), remplacé par `PK-X25519-V1` en E4/P21 ; aucun mode clair ;
- descripteur de ciphertext et fingerprint signataire ;
- garde PDF statique (refus JavaScript/OpenAction/Launch/URI/EmbeddedFile) ;
- lecteur T1.1 : axes séparés, refus du code auditeur, du portable installé et des OS non qualifiés ;
- redaction des marqueurs de secrets.

E4b/E4c sont livrés en TEST : `stage8_publish` construit le manifeste, signe, chiffre, écrit les fichiers export, vérifie la relecture et lie plan/aperçu/publication. Le lecteur T1.1 est exposé dans l'UI via `verify_export_axes`, et la remise TEST locale copie les fichiers vers `export_delivery/` avec relecture. Limites à la date E4c : pas de destinataire externe réel, PDF minimal. P21 a depuis livré les profils X25519/age et le PDF complet ; la réception/ouverture distante reste absente. U11 (P2, 8 décembre 2026) remplace ce flux par deux conteneurs `AAKRP1` (`report.internal.aakp` avec `K_report`, `report.shareable.aakp` avec le secret d'export), des descripteurs, `publication.sig.json`, `readback.json`, un index d'artefacts approuvé avant écriture et une remise limitée au shareable ; aucun sidecar clair `report.pdf/json/md` n'est écrit, et Backup B v2 relit le rapport interne déchiffré.

## 0.10 Statut P16 — H10–H26 réels (11 novembre 2026)

Les modules `M04..M08` sont livrés : H10, H12–H22, H24 et H25 disposent d'un collecteur réel borné, sans shell libre, avec parsers stricts et provenance `REAL`. H11 reste bloqué par sa décision (`POLICY_UNRESOLVED`), H23 est hors produit, H26 est livré en P17 comme déclaration attribuée (`Declared`), H15/H19/H21 sont non applicables sur macOS et H20 macOS n'a pas de source de politique USB non privilégiée documentée.

Le routage conserve la séparation V1 limitée / V1 complète : en `TEST`, `H01..H09` restent réels et `H10..H26` gardent la doublure identifiée ; en `PRODUCTION`, `H10..H26` utilisent le collecteur réel ou son statut déclaré, jamais une simulation. Les statuts restent `IMPLEMENTED_UNTESTED` : aucun test macOS 27.2 / Windows 11 26H2 n'a été exécuté. La couverture réelle macOS est 16/22 (69,6 %) sans déclaration H26 et 17/22 (73,9 %) avec la déclaration P17 ; H02/H03/H09 restent des réserves visibles. Aucun seuil n'est abaissé.

## 0.11 Arbitrage OD-14 — réserves H (11 novembre 2026)

Le registre v2.2 enregistre l'arbitrage du responsable produit : H26 reçoit un schéma minimal de déclaration attribuée (`asset_id`, `backup_ref`, `test_date_utc`, `operator`, `evidence_ref` optionnel, `result`, `scope`), stocké sur `Clé A`, sans verdict. H11 reste `SPECIFIED_NOT_DELIVERED` (aucune lecture de hash), H23 est hors produit (OD-17), H20 macOS reste `UNAVAILABLE(1120)`, et H02/H03/H09 macOS restent des réserves explicites.

P17 est livré le 11 novembre 2026 : la déclaration H26 est persistée sur `Clé A`, relue, restaurée depuis le snapshot et couverte comme `Declared`. La couverture cible macOS est 17/22 (73,9 %) lorsque la déclaration est présente ; elle n'est pas mesurée sur macOS 27.2/Windows 26H2. La baseline PRODUCTION reste de plus suspendue à l'horloge authentifiée Q-012, absente aujourd'hui. Aucun seuil n'est abaissé ; les réserves restent visibles dans le rapport.

## 0.12 Statut E5/E6 — secret et Backup B (12 novembre 2026)

E5 est livré : `SecretLifecycle` applique 60 s par révélation, 600 s après publication, 4200 s depuis création et 600 s d'inactivité. Le masquage à 60 s ne détruit plus le buffer ; la fin de session seulement. Le secret reste non sérialisé et absent de `Backup B`.

E6 est livré en mode opt-in `backupBRealTest` : `BackupManifest` v1, package `AAKB1` déterministe, écriture/relecture SHA-256 sur `Clé B`, exclusion des secrets, `NONE_DECLARED`, point B `DEFERRED`. La V1 limitée conserve `SIMULATED` par défaut. La restauration réelle reste G-08 `C-BACKUP` ; aucune qualification macOS 27.2/Windows 26H2.

## 0.13 Statut E2 — plan d'action (12 novembre 2026)

E2 est livré en `TEST` : `ActionRecord` relie une action à un ou plusieurs constats G-01, exige une confirmation explicite, impose une justification pour refus/report/échec, réserve l'acceptation de risque au Dirigeant avec re-vérification fraîche du code dirigeant, refuse `EC` sans adaptateur qualifié et `HV1` hors V1, re-valide les actions restaurées et gèle le plan après soumission du candidat. Le digest du rapport passe à `AAKREPORT3` et inclut le plan trié ; les actions sont restaurées depuis le snapshot et exposées dans l'UI de rapport.

Aucune remédiation réelle n'est exécutée ; E1 reste requis. Le suivi post-audit (étape 9) reste hors V1.

## 0.14 Statut E4 — export age et PDF complet (12 novembre 2026)

E4 est livré en `TEST` : enveloppes age v1 `PK-X25519-V1` et `SECRET-SCRYPT-V1` (scrypt N=2^18, r=8, p=1), PDF 1.7 statique multi-page avec périmètre, couverture, constats, plan d'action, réserves, limites et empreinte SHA-256 du JSON, signature Ed25519 TEST liée au manifeste, lecteur T1.1 à six axes. Stage8 utilise X25519 avec une identité TEST dérivée de la mission ; la remise TEST copie le PDF et les artefacts vérifiés.

Limites : destinataire externe réel et preuve de rattachement T3 absents (`trust = NOT_QUALIFIED`), `SECRET-SCRYPT-V1` non branché au cycle E5, aucune qualification production ou OS/build du lecteur.

## 0.15 Statut AL-1/AL-2 — Alfred bilingue et frontières (12 novembre 2026)

Le cockpit dispose d'un sélecteur FR/EN et d'un dictionnaire runtime avec restauration DOM. Les messages backend connus sont traduits ; un texte non répertorié reste visible en français. Alfred expose `summary_fr`/`summary_en` et les limites FR/EN pour toutes les sections et les trois modes, y compris `CRIT-HELP`. AL-2 est vérifié par tests : inconnus refusés, aucune autorisation d'exécution, source sans shell/réseau/secret.

Limites : traduction runtime à compléter pour les nouveaux messages ; IA locale AL-3/AL-4 non livrée ; livrables en français (OD-13).

## 0.16 Statut F2/F3 — incidents et bilan (13 novembre 2026)

F2 est établi : 13 incidents documentés avec déclencheur, état attendu, non-rejeu et réconciliation ; les incidents de laboratoire sont refusés en `PRODUCTION`. F3 est établi : `docs/aak/f3/AAK_F3_Bilan_v1.md` et `reports/v1/acceptance/F3-bilan.md` classent les fonctions, listent les réserves et concluent que la V1 complète n'est pas réceptionnable. `scripts/check-capabilities.sh` vérifie les 158 entrées du manifeste et l'absence d'`AVAILABLE_VERIFIED` sans preuve.

Limites : F1 macOS 27.2/Windows 26H2 non exécuté, G-08 non exécuté, réseau/EC/IA non qualifiés.

## 0.17 Statut E7 — clôture et `ClosureRecord` (13 novembre 2026)

E7 est implémenté : checklist à 14 gates, profil `DEMO` (réserves explicites obligatoires) ou `COMPLETE` (toutes les gates `PASSED`), record versionné persisté sur `Clé A` avec fsync/relecture. Une mission close ne peut être rouverte sans son record valide. La clôture `COMPLETE` refuse avant toute opération `Backup B` tant que F1/G-08 sont différés. Le plan de suppression est documenté mais aucune suppression n'est exécutée.

## 0.18 Statut T3 et clôture définitive V1 limitée (13 novembre 2026)

T3-CORE et T3-R sont livrés en `TEST` : port de signature sans export privé, identité, ancrage, expiration 12 mois calendaires, horizon 168 h, anti-rollback, révocation, identité destinataire et preuve de rattachement. T3-HW reste bloqué par OD-1. E7 est durci : record vérifié contre le journal, refus de clôture sans horloge qualifiée en production, statuts de gates corrigés.

La clôture V1 limitée est **prononcée avec réserves ciblées** : baseline 247 fichiers, 407 tests Rust, 103 tests Vitest, vérification complète verte. La vérification des 74 questions donne 67 confirmées, 6 partielles, 1 reportée. Les corrections internes R-05, C-05, V-E2 et V-G1/G2/G3 sont intégrées ; les réserves externes OD-1/OD-2/OD-3/OD-4 sont acceptées.

## 0.19 Alignement macOS 27.2 (16 novembre 2026)

OD-15 remplace macOS 15 par **macOS 27.2 (26B123)** sur MacBook Pro 14 Mac15,6 / M3 Pro / 18 Go comme référence de qualification V1. macOS 15/26 et Windows 25H2 restent au catalogue commercial, sans qualification. OD-3 fixe Windows 11 26H2 Pro x64 build **26300.9974** sur Dell Pro Tower QCT1250 ; la compatibilité 26H2 est `NOT_VERIFIED` selon la matrice Dell du 7 octobre 2026 (24H2/25H2 seulement). OD-4 est configurée en `PLANNED` : labo isolé `192.168.50.0/24`, ER605 WAN down, TL-SG108E SPAN 7, NAS Synology, 4 imprimantes, Clonezilla/Time Machine. Le manifeste de capacités expose `MACOS_27`. G-07 passe à 149 exigences ; `inputs/v1-complete/od3-builds.toml` reste `BLOCKED` jusqu'à vérification 26H2 et complétion d'OD-4.

## 0.20 Support OS minimal et CVE hors produit (17 novembre 2026)

`aak-core::support` porte la table minimale de support OS : Windows 26H2/25H2/24H2/23H2 et macOS 27.2/26.7.3/15.8.3. H02 en dérive `Supported`/`SupportEnded`/`ActiveSecurityUpdates`/`Unknown`. H23 et R-17 sont des non-goals permanents `OUT_OF_SCOPE_PRODUCT` (OD-17), exclus de la couverture. `SUPPORT_ENDED_NO_UPGRADE_PATH` est un constat de cycle de vie P1. Aucune base CVE, aucun matching CVE.

## 0.21 M01 et contrôle de disponibilité des mises à jour (17 novembre 2026)

OD-16 ajoute H04-A à M01 : contrôle read-only de disponibilité des mises à jour, implémenté dans `aak-collectors-real::update_check`, l’orchestrateur et l’UI. L’hôte d’audit peut être connecté pour ce contrôle ; la clé reste hors ligne ; le cœur AAK reste network-denied ; seul le helper H04-A utilise Internet. Windows utilise `Microsoft.Update.Session`, macOS `softwareupdate --list`. Budget **120 s / 1 Mio**, aucune installation, aucun redémarrage, `NO_UPDATES_FOUND` n’est pas une conformité. H02 utilise la table minimale ; H23 est hors produit.

## 0.22 Adaptateurs réels réseau et EC (18 novembre 2026)

Tranche réelle : `RealNetworkAdapter` couvre `NET00`–`NET08` (NET07 macOS), `R01`, `R03`–`R16`, `R18`–`R22`, `R24` ; `R02`, `R17` et `R23` restent `UNAVAILABLE` avec motif. `R20`/`R21`/`R22` exigent un `NetworkProbeApproval` lié au périmètre. `RealRemediationAdapter` exécute `REM01/02/04/06` sous `EcExecutionProfile::LabUnqualified` (`TEST` seulement) avec lecture pré-état, relecture indépendante et preuve `AAK-EC-EVIDENCE-V1` ; `REM03`/`REM05` restent sans backend nommé. Aucun test live, aucune qualification labo, adaptateurs réels non branchés dans l’orchestrateur. Voir `docs/aak/adapters/AAK_Real_Adapters_v1.md`.

## 0.23 OD-18 et arbitrages de la V1 complète (19 novembre 2026)

**OD-18** : macOS **27.2.1 (26B131)** sur Mac15,6 / M3 Pro / 18 Go devient la build de référence, à la place de 27.2 (26B123). `inputs/v1-complete/od3-builds.toml`, la note de cadrage v1.6, les gabarits G-08, le questionnaire et `DESIGN.md` sont alignés. Toute mesure macOS non rattachée à 26B131 n’est pas qualifiante.

Six arbitrages sont consignés dans le registre v2.6 (section 6.5) et la section 6.6 donne une disposition finale aux 7 points ouverts de la V1 limitée :

- `R02` reste `POLICY_UNRESOLVED` (OD-19) ; `R23` reste `UNAVAILABLE` (OD-20) ;
- `REM03`/`REM05` restent `MANUAL_ONLY` (OD-21) et `C-EC` reste `PARTIAL` avec motif ;
- l’IA locale est hors V1 (OD-22) : Alfred reste déterministe, `SPECIFIED_NOT_DELIVERED` ;
- le retour arrière des `REM01/02/04/06` est requis (OD-23) et entre dans `C-EC` ;
- le harnais F1 est le rejeu orchestrateur sur les deux OS avec `tauri-driver` sur Windows seulement (OD-24), la passe UI macOS restant manuelle et documentée.

La clôture `COMPLETE` reste conditionnée par OD-3 (Windows 26H2 `NOT_VERIFIED`), OD-4 (labo `PLANNED`) et l'acceptance production non exécutée. Aucun seuil n’est modifié.

## 0.24 Contrats manquants pour la V1 complète (19 novembre 2026)

Phase 1 du plan d’exécution : les adaptateurs réels deviennent utilisables par tout appelant.

- `RemediationPort::read_pre_state` lit l’état avant remédiation et retourne `(digest, brut)` ; l’approbation à usage unique peut désormais être créée sans dupliquer la commande de lecture.
- `RemediationPort::rollback_ec_remediation` restaure la valeur capturée pour `REM01/02/04/06` ; un pré-état illisible est refusé, jamais remplacé par un défaut, et un retour arrière ne compte pas comme correction réussie.
- `NetworkEvidence` et `execute_network_control_evidence_on` exposent le payload brut à persister sur `Clé A`, en plus de la sortie structurée.
- `parse_arp_neighbors`, `parse_windows_neighbor_entries` et `parse_mac_address` produisent des voisins explicites (IP + MAC) au lieu d’un simple booléen.
- `Stage5State` porte les CIDR autorisés déclarés au D03 (16 maximum), persistés dans le snapshot ; aucun CIDR n’est déduit de l’adresse de l’hôte.

Vérification : 407 tests Rust, `clippy -D warnings` vert. Aucun test live ; le branchement Tauri reste la Phase 2.

## 0.25 Mode réseau explicite (19 novembre 2026)

`NetworkMode { Simulated, Real }` est ajouté à `MissionConfig`, au DTO (`networkMode`, défaut `SIMULATED`) et au formulaire de mission. `Real` est refusé hors `TEST` par `validate_network_mode` (`NETWORK_REAL_REQUIRES_TEST`) : aucune mission de production ne peut activer le réseau réel avant qualification.

`RealNetworkAdapter::read_neighbors` lit le cache ARP/voisinage et retourne des couples IP+MAC explicites ; `catalogue_port` expose le port attendu par contrôle.

Limite structurante : le mode `Real` ne pilote pas encore l’étape 6. Une exécution par voisin découvert serait non bornée (20 contrôles × N voisins × 5 s) et produirait des preuves sans cible validée. La suite exige une liste de cibles choisie par l’opérateur, puis la persistance de preuve réseau sur `Clé A`.

## 0.26 Liste de cibles déclarée et passe bornée (19 novembre 2026)

OD-25 fige un contrat TOML de liste de cibles : `version = 1`, `[[asset]]` avec `label`, `ipv4`, `mac`, `ports`, `expected_os` ; bornes 128 actifs et 256 Kio ; toute adresse doit appartenir à un CIDR déclaré. `aak-core::target_list` implémente le parseur, la validation avec index d’actif et un digest canonique indépendant de l’ordre.

OD-26 fige la passe réseau : 10 minutes au plus sur l’horloge monotone, coupure entre deux contrôles, décision explicite de l’auditeur (poursuivre ou clôturer), aucun rejeu, aucune reprise automatique, clôture partielle avec réserve `NETWORK_COVERAGE_PARTIAL`. Une nouvelle passe ne redemande pas l’approbation du plan ; ajouter une cible la redemande.

Limites : le contrat n’est pas encore branché (import UI, snapshot, exécution) et `R19` reste `UNKNOWN` tant que la fusion déclaré/observé n’est pas câblée.

## 0.27 Import de la liste de cibles (19 novembre 2026)

L’événement `Stage6ImportTargets` lit un fichier TOML borné (256 Kio, UTF-8) sous contrôle de l’auditeur, uniquement en phase réseau et avant tout démarrage. Sans CIDR déclaré, l’import est refusé avec `TARGET_LIST_NO_DECLARED_SCOPE` ; chaque entrée doit être dans le périmètre. Un import refusé ne remplace jamais la liste acceptée.

La liste et le SHA-256 du fichier sont persistés dans le snapshot et restaurés à la réouverture. La projection expose `network_targets` et `target_list_digest`, et l’interface propose le champ de chemin et le bouton d’import.

Limites : pas d’exécution réelle ni d’affichage détaillé ; `R19` reste `UNKNOWN`.

## 0.28 Voisins observés et confirmation (19 novembre 2026)

`Stage6ObserveTargets` (mode `Real` seulement) lit le cache ARP, filtre les adresses hors périmètre et conserve les confirmations déjà données. `Stage6ConfirmTargets` n’accepte qu’une adresse réellement observée ; une adresse inconnue est refusée et une observation non confirmée reste `TO_IDENTIFY`.

`classify_targets` produit les cinq états `R19` : `CONFIRMED`, `CONFLICT`, `TO_QUALIFY`, `OBSERVED_CONFIRMED`, `TO_IDENTIFY`. Une MAC déclarée différente de la MAC observée donne `CONFLICT` et n’écrase jamais la déclaration ; une entrée déclarée sans MAC reste `TO_QUALIFY`, car voir une adresse ne prouve pas l’identité.

Les voisins observés sont persistés dans le snapshot et restaurés à la réouverture.

Limites : `R19` n’est pas encore enregistré comme preuve/`ControlRecord`, et l’observation n’est pas testée en conditions réelles.

## 0.29 Exécution réseau réelle bornée (19 novembre 2026)

`persist_network_evidence` persiste les preuves réseau avec un code `0x80 | index`, distinct des contrôles hôte. En mode `Real`, la phase réseau construit une file `(cible confirmée × contrôle à port catalogue)`, traite 16 couples par appel, coupe à 10 minutes et ne rejoue jamais un couple traité. La clôture partielle est explicite et porte `NETWORK_COVERAGE_PARTIAL`.

Les masques de couverture réseau sont alimentés par cible et le rapport porte passes, couples, total, partiel et origine `REAL`.

Limites : aucun test live, contrôles limités aux ports catalogue, `R19` non encore persisté.

## 0.30 R19 complet (19 novembre 2026)

`R19` couvre les quatre classements : `à identifier`, `à qualifier`, `confirmé`, `exclu`. L’exclusion est un acte explicite qui conserve les preuves et retire l’actif de l’exécution. Un conflit MAC se résout uniquement en adoptant la MAC observée ou en excluant l’actif.

Chaque cible produit une preuve `AAK-R19-V1` sur `Clé A` et alimente `r_applicable_mask` / `r_covered_mask`. Le rapport porte les comptes par classement et `R19_CACHE_PARTIAL` lorsque l’observation est vide alors que des cibles existent. `R19` reste informatif, priorité `P3`, sans verdict.

Limite : la preuve est un artefact par actif et une couverture SOA, pas un `ControlRecord` hôte ; la qualification relève de `C-NETWORK`.

## 0.31 Interface bilingue complète et empaquetage (19 novembre 2026)

Les 65 affectations de texte du cockpit passent désormais par `t()` ; le dictionnaire FR/EN compte 262 entrées. Trois tests verrouillent la parité : aucune valeur anglaise vide, aucune affectation `textContent` brute, traduction effective des chaînes extraites.

L'empaquetage Tauri est activé (`bundle.active = true`) avec icônes `icns`/`ico`/PNG et CSP restrictive ; `scripts/verify-package.sh` refuse une configuration incomplète, une icône absente ou un fichier de secret dans l'arbre d'empaquetage. La procédure est dans `docs/aak/packaging/AAK_Packaging_v1.md`.

Limites : icône source 128 px interpolée, aucune signature ni notarisation, aucun paquet produit ni installé sur Windows 26H2.

## 0.32 Harnais de rejeu F1 (19 novembre 2026)

`f1_replay` rejoue le parcours 3 → 8 avec les mêmes événements typés que l’interface, sans édition manuelle : activation, présentation, D01–D07, plan réseau, réseau, baseline, rapport, validation dirigeant et clôture. Le mode `Real` exige une liste TOML de cibles et clôture partiellement si la passe atteint la pause de 10 minutes. Le harnais refuse `PRODUCTION`, vérifie chaque transition et produit une trace JSON sans secret.

Limites : squelette seulement. La gate F1 exige le rejeu réel sur macOS 27.2.1 et Windows 26H2, réseau et EC réels, plus la passe UI macOS documentée.

## 0.33 i18n résiduel et services déclarés (19 novembre 2026)

L’écran de création de mission est traduit après injection et les libellés de terminal passent par `t()` ; le test de non-régression interdit toute chaîne française dans `innerHTML` (guillemets et accents graves). Vitest : 103 tests.

OD-27 introduit une liste fermée de services par cible (`smb`, `ssh`, `rdp`, `telnet`, `ftp`, `vnc`, `rtsp`, `nfs`, `printing`, `http`, `https`). Chaque service active ses contrôles sur un port : standard, ou premier port déclaré pour `http`/`https`. Sans service déclaré, les contrôles à port catalogue restent la valeur par défaut. Aucun balayage de ports.

OD-28 retire `R03` de la passe réelle : le corpus attend un handshake de base de données, pas du HTTP. Il est déclaré `UNAVAILABLE` (`R03_DB_PROTOCOL_ABSENT`).

Limites : un seul port par contrôle, `R23` sans backend, aucun test live.

## 0.34 Boucle corrective EC (19 novembre 2026)

L’étape 7 expose quatre événements : proposition, approbation, exécution, retour arrière. La proposition lit le pré-état ; l’approbation est à usage unique et liée à la cible et au digest ; l’exécution évalue les 14 gardes via `is_ec_executable_with_profile`, qui n’exige `adapter_qualified` qu’en profil qualifié (l’exception de laboratoire est consignée) ; la relecture indépendante seule décide du succès ; le retour arrière restaure le pré-état et ne compte jamais comme correction.

Le backend est la doublure hors Windows et l’adaptateur réel en laboratoire Windows ; les résultats sont conservés dans `ecOutcomes` et le snapshot.

Limites : aucune exécution réelle, `REM03`/`REM05` refusées, pas d’`ActionRecord` de stage 8, qualification `C-EC` à faire.

## 0.35 Voie dégradée HOST_ONLY (19 novembre 2026)

`Stage6DeclareHostOnly` autorise la poursuite en audit local lorsque la phase réseau est bloquée. La politique `OpenHostOnlyFallbackPolicy` doit autoriser la voie ; elle est résolue en `TEST` et refuse en production. Le cœur marque la phase bloquée, vérifie l’enregistrement bloqué, route vers l’étape 7 et conserve la réserve de couverture réseau. Aucune inclusion réseau n’est créée.

Limite : la réserve n’est pas encore reprise dans le rapport final.

## 0.36 R19 dans le rapport (19 novembre 2026)

`R19Summary` ajoute au candidat de rapport les six comptes d’inventaire et la réserve `cache_partial`. Le digest passe en `AAKREPORT4` et une section PDF « Inventaire réseau (R19) » expose les comptes en rappelant que `R19` reste informatif (`P3`), sans verdict.

Limite : la réserve est informative ; la qualification reste `C-NETWORK`.

## 0.37 Manifeste de capacités aligné (19 novembre 2026)

Le manifeste reflète le code : contrôles réseau réels en `IMPLEMENTED_UNTESTED`, `R02`/`R03`/`R17`/`R23` en `UNAVAILABLE` motivé, `R01` non applicable sous Windows, `NET07` indisponible sous Windows. Les EC sont `IMPLEMENTED_UNTESTED` sous Windows pour `REM01/02/04/06`, `UNAVAILABLE` pour `REM03/REM05`, `NOT_APPLICABLE_WITH_REASON` sous macOS. Le squelette Rust et le JSON restent identiques.

Aucune entrée `TESTED_ON_IDENTIFIED_CONFIG` : la qualification reste `C-NETWORK` et `C-EC`.

> **Mise à jour F1/F2/F3 (12–13 décembre 2026)** : R01 Windows et NET00/NET01 sont passés
> à `IMPLEMENTED_UNTESTED` ; H09 macOS dispose d'un collecteur informatif ; H11 devient une
> règle metadata-only et R13 une règle TLS avec sonde native Windows. Cette entrée 0.37
> reste l'instantané du 19 novembre.

## 0.38 Hygiène, porte de qualité et export (20 novembre 2026)

Le dépôt est outillé : toolchain épinglée, format et lints configurés, `Makefile`, `README` racine, index documentaire, `LICENSE` propriétaire, `.gitignore` et `scripts/check-all.sh` (format, clippy, tests, UI, paquet, capacités, secrets, audit).

`cargo audit` a identifié `RUSTSEC-2026-0387` (`crypto-bigint` via `age`/`p256`) : aucune version corrigée disponible, chemin `p256` non exercé, risque accepté et documenté dans `SECURITY.md`. Les avis Linux/GTK et non maintenus sont consignés.

`scripts/export-source.sh` produit un export de **280 fichiers, 5,4 Mo**, avec manifeste SHA-256, sans artefact ni chemin personnel.

Limites : décomposition des gros fichiers non faite, pas de CI, couverture non mesurée.

## 0.39 Lot 0 : capacités réelles et hygiène (20 novembre 2026)

Les binaires réseau réellement utilisés sont autorisés (`arp`, `route`, `ping`, `dscacheutil`, `networksetup`, `tcpdump`, `smbutil`, `showmount`, `openssl`). Trois tests empêchent la régression : résolution de chaque programme littéral des collecteurs, résolution des neuf binaires, exécution réelle de `arp -an` sur macOS. L'interpolation PowerShell du hostname est restreinte par `is_safe_hostname`.

Les artefacts locaux sont purgés, le journal de vérification est assaini et l'export est déplacé hors du dépôt (`$AAK_EXPORT_DIR`).

Limite : le test intermittent et `collector_mode` restent à traiter (lot 1).

## 0.40 Mode de collecte et stabilisation des tests (20 novembre 2026)

`CollectorMode` (`AUTO`, `SIMULATED`, `REAL`) est exposé dans `MissionConfig` et le DTO. `AUTO` conserve le comportement produit ; `SIMULATED` est refusé en production ; `REAL` force le réel. Les tests d'orchestrateur et le harnais F1 passent en `SIMULATED`, ce qui élimine les sous-processus réels de 51 tests et rend la couverture déterministe. Le délai de drainage des pipes passe à 2 s.

Limite : l'échec intermittent n'a pas été reproduit ; le mécanisme le plus probable est supprimé.

## 0.41 Réduction de la surface morte (20 novembre 2026)

`ipc_commands.rs` est supprimé : c'était une seconde surface de commandes, jamais appelée, alors que `commands.rs` appelle l'orchestrateur directement. `catalogue_port` et `MountedVolumeAdapter::key_a_dir` sont retirés faute de référence. Sept fonctions publiques à référence unique restent à supprimer après extraction vérifiée.

## 0.42 Fin du code mort et déduplication initiale (20 novembre 2026)

Les sept dernières fonctions publiques sans usage sont retirées, le parseur MAC des collecteurs réutilise celui de `aak-ports`, et la dépendance directe `scrypt` disparaît de `aak-export`. La déduplication hexadécimale, du bloc préfixe-audit/actif et des bijections enum↔code reste à faire.

## 0.43 Blocages F1/EC, déduplication et décomposition (23 novembre 2026)

Les deux blocages du handoff §12 sont soldés. `run_f1_replay` est une commande debug-only, `TEST` uniquement, qui exige une mission fraîche, trace le parcours 3 → 8 (`AAK-F1-REPLAY-V1`, `environment: TEST`, `qualification: NONE`) et écrit une preuve non écrasable sur `Clé A` (`f1_replay_<audit>.json`, SHA-256). L'interface EC couvre `REM04` (SID du compte invité `-501`) et `REM06` (nom de règle), avec validation backend (`EcTargetParams::is_valid`), SID entre quotes, approbation consommée avant exécution et retour arrière réservé aux EC exécutées.

L'hexadécimal est centralisé dans `aak-ports` (`hex_encode`, `hex_decode`, `format_mac_address`) et les bijections enum↔code sont remplacées par `TryFrom<u8>`/`From`. La décomposition 12/12 de `orchestrator/mod.rs` est terminée : le fichier passe de 5 262 à 943 lignes, chaque extraction est prouvée par `comm -23` vide, `check-all` vert et baseline. Les événements d'exécution/rollback EC passent par une intention durable, et l'état `applied` est distinct de l'approbation `consumed`.

Vérification : 453 tests Rust (454 attributs), 107 tests Vitest, baseline 295 fichiers historique. Aucune capacité n'est qualifiée : l'acceptance reste portée par `docs/ACCEPTANCE-PRODUCTION.md` et le labo OD-4.

## 0.44 Lots 5 à 8 et statut de qualification (23 novembre 2026)

`network_real.rs`, `aak-ports/src/lib.rs` et `cockpit-app.ts` sont décomposés en modules cohérents ; les tailles de production passent respectivement à 835/225/267/399 lignes, 797 lignes de façade et 1 265 lignes de classe. Les tests inline de `stage8_report_and_closure.rs` et de `aak-adapters-sim/src/lib.rs` sont sortis dans des modules enfants dédiés, jamais sous `/tests/`.

Les dépendances directes partagées sont centralisées dans `[workspace.dependencies]` ; les doublons `base64`, `getrandom` et `syn` restent transitifs et sont documentés. La couverture workspace est mesurée à **78,66 % lignes** et une CI macOS/Windows exécute `check-all` puis la couverture sur macOS.

L'acceptance production n'est pas exécutée : Windows 11 26H2 et le labo OD-4 sont bloqués par le matériel. Aucune acceptance n'est `PASS`/`QUALIFIED` ; `docs/ACCEPTANCE-PRODUCTION.md` en donne l'état et les prérequis.

## 0.45 Audits §11, résidus et dépôt git (24 novembre 2026)

La livraison d'export est confinée sous `Clé A` et vérifiée sur la copie livrée ; la rétention et la suppression restent des modèles purs sans suppression réelle ; les sinks frontend n'exposent pas de secret et les buffers de saisie sont remis à zéro. Les avis RustSec ignorés sont justifiés par l'absence de `glib`/`proc-macro-error` dans l'arbre macOS et par le non-exercice de `p256`. Cinq exécutions Rust et cinq exécutions Vitest consécutives sont stables.

Les résidus EC sont traités : trace avant vérification, intention durable sur la validation dirigeant, gardes documentées, `ecProposalApproved`, compteurs dédupliqués et validation stricte des tokens. Le dépôt est initialisé sur `main` avec un commit initial et une CI macOS/Windows ; le remote GitHub reste à connecter.

## 0.46 Sécurité P0/P1 (24 novembre 2026)

La clôture exige les 14 gates, la livraison vérifie chaque entrée du manifeste et exige un auditeur en phase Report/Closed, l'approbation réseau est liée au digest de la liste, et Tauri n'expose que les commandes explicitement autorisées. La CI est en lecture seule avec actions épinglées SHA. Les preuves de réconciliation et de suppression sont portées par des artefacts, Backup B revérifie le paquet publié, `SystemRoot` est figé et l'approbation EC est consommée dans l'adaptateur.

L'export `TEST` reste explicitement limité : clés de test, PDF en clair, secret non déchiffrant, axe `CLEAR_REPORT` ; aucune confidentialité/authenticité n'est revendiquée et la production est refusée. Le superviseur vérifie `Clé A` avant chaque paire/contrôle et ne bloque plus sur le mutex (`try_lock`) ; l'annulation en vol d'une sonde reste bornée par son budget. P3 borne l'indexation des masques réseau, ne compte plus R19 couvert sans observation, valide les hostnames HTTP/RTSP/NET05 et refuse les chemins de programmes arbitraires. Les résidus SEC-05/07/08/09/10/11/12/15, R18/R19 informatifs, la réconciliation non câblée au store et Windows runtime restent ouverts.

## 0.47 Résidus de sécurité P4 (25 novembre 2026)

Le code dirigeant est consommé par génération : une décision Stage 8 exige un staging neuf, le slot 0 est zeroizé après D06 et après chaque validation/confirmation, et une nouvelle génération est refusée si elle a déjà servi. Le renouvellement D06 exige un code dirigeant frais. Les secrets IPC sont retournés en `Zeroizing<Vec<u8>>` et les buffers de soumission sont zeroizés après staging.

Les écritures du volume refusent les symlinks sur Unix (`O_NOFOLLOW`, `0600`), canonisent la racine et utilisent `create_new` pour la sonde `Clé B` ; sur Windows, le reparse point est ouvert sans suivi puis refusé sur attribut, mais le runtime n'est pas exécuté. Le rollback EC distingue `ROLLBACK_FAILED`, conserve la proposition si le pré-état n'est pas restauré et efface le bit de vérification ; il n'est compté que si la relecture confirme le pré-état. La longueur minimale du code dirigeant passe par `POLICY` (`HYP-DIRECTOR-CODE-MIN-12` en `TEST`, non résolu en production). Le secret d'export est à lecture unique et la session de remise se termine après lecture.

Résidus : filtre de secrets heuristique (SEC-12), import de cibles non confiné à un dialogue natif (SEC-18), preuve de réconciliation cœur non câblée, rollback après redémarrage, R18/R19 informatifs, Windows runtime non vérifié. Aucune qualification n'est revendiquée.

## 0.48 Remédiation P58–P68 (25 novembre 2026)

L'annulation est coopérative et partagée (`Arc<AtomicBool>`), avec des checkpoints superviseur avant chaque paire/contrôle et une relecture EC post-effet qui ne saute jamais la vérification. La proposition EC et son pré-état borné sont persistés ; une approbation d'avant redémarrage est invalidée et le rollback reste possible. Une publication interrompue est réconciliée en lecture seule : `PublishedVerified` si le manifeste et les SHA-256 concordent, sinon partiel avec nouveau plan, sans republication après succès.

Un scanner de fuite déterministe (marqueurs, entropie non-hex, allowlist, secret actif brut/hex) bloque l'export. Seul `DataQuality::Valid` compte désormais comme couvert ; R18/R19 restent informatifs et hors numérateur. L'import de cibles passe par un fichier sélectionné, copié sous `Clé A/imports`, et n'accepte plus de chemin arbitraire. Les secrets utilisent l'IPC binaire et une fenêtre dédiée pour la lecture et la saisie ; la fenêtre principale n'a plus `read_*` ni `submit_secret_ui`. La force du code dirigeant suit `CODE_STRENGTH_V1` avec score consultatif. La preuve Windows reparse est outillée mais le runtime reste non exécuté. SEC-05 est documenté et testé. Une sauvegarde `B` `UNKNOWN` est réconciliée par relecture de `Clé B`, avec intention persistée et clôture après reprise sans rejeu.

Limites : Windows runtime, acceptance production/OD-4, CI GitHub bloquée par la facturation. Aucune qualification n'est revendiquée.

## 1. Business problem

Construire le démonstrateur intégré de faisabilité d’**Alliance Audit Key (AAK)** couvrant de bout en bout les étapes **3 à 8** d’une mission d’audit de cybersécurité locale :
**Activation (Étape 3) → Présentation (Étape 4) → Déclarations et accès (Étape 5) → Audit du réseau interne (Étape 6 / Phase 1) → Audit local des postes (Étape 7 / Phase 2) → Rapport, livrables, sauvegarde B et clôture (Étape 8 / Phase 3)**.

Le démonstrateur doit prouver qu’une **même mission** traverse l’application d’un bout à l’autre avec une cohérence stricte des identifiants, des autorisations, des preuves, des décisions, des réserves de couverture et des états de reprise, tout en :
1. Distinguant visiblement ce qui est **réellement exécuté** (`REAL`), ce qui est **simulé par doublure de test** (`SIMULATED` / `TEST`), ce qui est **indisponible** et ce qui reste **bloqué** par un contrat ouvert (`POLICY_UNRESOLVED`).
2. Garantissant qu’une incertitude d’écriture ou d’exécution (`UNKNOWN` / `COMMIT_UNKNOWN`) ne produit jamais un faux succès ni un rejeu automatique dangereux, mais impose une réconciliation préalable.
3. Assurant la séparation stricte des responsabilités : **Alfred** explique sans aucun pouvoir opérationnel ni accès aux secrets ; le **moteur déterministe** qualifie et calcule la couverture ; l’**acteur autorisé** (Dirigeant ou Auditeur) confirme ; les **composants bornés** exécutent sous supervision.
4. Établissant une chaîne réelle minimale (**collecte locale en lecture seule → preuve persistée sur la clé A → évaluation par règle versionnée → constat → rapport → livrable vérifié**) sur **macOS et Windows**, avec matérialisation des supports `Clé A` et `Clé B` par deux volumes/dossiers dédiés montés localement.

## 2. Users / actors

1. **Le Dirigeant (`DIRECTOR`)** :
   - Active la mission préparée sur la `Clé A` à l’aide de la référence contractuelle (`DocuSign Envelope ID`).
   - Découvre le fonctionnement du produit et choisit le niveau d’accompagnement d’Alfred à l’étape 4 (`PAS_A_PAS`, `COMPRENDRE`, `DETAILS`).
   - Déclare le contexte de l’entreprise et le risque perçu avant toute restitution technique (`D01`), désigne l’auditeur (`D02` : `SELF` ou `OTHER`), valide le périmètre et les exclusions (`D03`), crée son code dirigeant (`D04`), confirme l’information préalable du personnel avec son code (`D05`), et génère/renouvelle le code auditeur temporaire de 72 heures (`D06`).
   - Seul habilité à déverrouiller une session verrouillée après 10 minutes d’inactivité et à valider le rapport final d’audit (`Étape 8`).
2. **L’Auditeur de sécurité (`AUDITOR`)** :
   - Peut être une personne distincte (`OTHER`) ou la même personne physique que le dirigeant (`SELF`), mais agit toujours sous un rôle et une session `AUDITOR` séparés (le rôle `DIRECTOR` seul ne confère aucun droit de scan ou de collecte).
   - Confirme son entrée en mission avec son code auditeur sur la version exacte du périmètre (`D07`).
   - Conduit la Phase 1 (Audit du réseau interne, étape 6 : description du parc connu, contrôle du verrou réseau, découverte, rapprochement physique ou automatique, nommage `NOM-PC-V1`, contrôles `R01`–`R24`, clôture et rapport intermédiaire).
   - Conduit la Phase 2 sur chaque poste physique inclus (Audit local des postes, étape 7 : identification du poste, collecte initiale des 8 modules `M01`–`M08` / `H01`–`H26`, clôture du baseline, décisions de traitement, exécution encadrée des corrections `EC` ou déclaration manuelle `AM`, vérification indépendante et synthèse du poste).
   - Prépare le rapport global à l’étape 8, soumet le candidat au dirigeant, configure et publie les livrables vérifiés, gère la remise séparée du secret d’export, exécute la sauvegarde sur la `Clé B` et demande la clôture.
3. **L’Autorité de Bootstrap pré-code (`BOOTSTRAP`)** :
   - Contexte transitoire limité issu du rapprochement de l’`Envelope ID` avant la création du code dirigeant (`Étape 3` → `Étape 4` → `Étape 5` séquences `D01` à `D04`).
   - N’accorde aucun droit d’audit technique et devient définitivement inutilisable dès que le code dirigeant est créé (`PRESENT`).
4. **Alfred (Accompagnant pédagogique local)** :
   - Explique les étapes, les résultats, les limites et les décisions critiques (notamment via l’« Aide Alfred » sur les failles critiques) à partir de contenus locaux approuvés.
   - Ne possède ni accès au système/shell/réseau, ni accès aux secrets, ni pouvoir de décision, de verdict ou de mutation.

## 3. Usage sequence (numbered step-by-step)

1. **Étape 3 — Activation et reprise** :
   - Insertion/montage du volume `Clé A`, vérification de la présence et de l’intégrité du produit et d’une unique mission préparée rattachée à `Clé A`.
   - Si première utilisation (`NEVER_ACTIVATED`) : saisie et rapprochement du `DocuSign Envelope ID` (retrait des espaces `U+0020` aux extrémités, insensible à la casse ASCII, sans correction interne), horodatage qualifié, enregistrement durable unique de l’activation et ouverture en mode `INITIAL_SETUP` (`ONBOARDING_ONLY`) vers l’étape 4.
   - Si déjà activée (`ACTIVATED`) : reprise pré-code limitée par `Envelope ID` tant que le code dirigeant est absent, ou authentification par code existant (`DIRECTOR` ou `AUDITOR`) vers le dernier point de reprise autorisé.
2. **Étape 4 — Présentation et mise en confiance (`S01` → `S07`)** :
   - Parcours pédagogique hors-ligne : accueil et repérage du cockpit (`S01`), rôles (`S02`), déroulement en 9 étapes avec étape 9 marquée hors V1 (`S03`), nature des informations (`S04`), couverture et limites (`S05`), choix et confirmation explicite du mode d’accompagnement (`S06`), synthèse et relectures ancrées (`S07`).
   - Transition explicite et idempotente vers les déclarations (étape 5) sans créer d’autorisation technique.
3. **Étape 5 — Déclarations du dirigeant et entrée de l’auditeur (`D01` → `D07`)** :
   - `D01` : Identité de l’organisation, activité et niveau de risque perçu *avant* toute restitution technique.
   - `D02` : Désignation de l’auditeur (`SELF` ou `OTHER`).
   - `D03` : Validation du périmètre déclaré (inclusions, exclusions explicites, équipements personnels BYOD exclus par défaut).
   - `D04` : Création initiale du code dirigeant via le composant sécurisé dédié (`SECRET_UI`).
   - `D05` : Confirmation par le dirigeant (authentifié par son code) de l’information préalable des personnes concernées.
   - `D06` : Génération du code auditeur temporaire (72 h) et enregistrement séparé de sa remise (`DECLARED_DELIVERED` ou `SELF_ACCESS_PREPARED`).
   - `D07` : Authentification de l’auditeur avec son code, relecture du récapitulatif et confirmation explicite d’entrée liée aux versions exactes du périmètre, de la désignation et de l’époque de délégation.
   - Clôture déclarative et routage vers la préparation de la phase réseau (aucun scan lancé).
4. **Étape 6 — Phase 1 : Audit du réseau interne (`N01` → `N10`)** :
   - Vérification de la session auditeur et description du parc connu (`N01`–`N02`, sans scan).
   - Lecture locale de l’interface active (`NET00`/`NET01`) et validation du verrou réseau (`ScopeGuard` : réseau privé autorisé, refus si public, partagé ou ambigu) avec journalisation préalable (`N03`). Si le réseau est refusé ou bloqué, possibilité d’ouvrir la voie dégradée « poste seul » (`HOST_ONLY`) avec réserves explicites.
   - Construction, confirmation et exécution bornée du plan de découverte (`N04` : ARP/ICMP bornés, écoute passive `NET07` sans aucune émission).
   - Examen des observations (`N05`), rapprochement automatique (si hostname + identifiant matériel concordent sur un candidat unique sans contradiction) ou confirmation physique devant le poste (`N06`), et attribution du nom d’audit unique `NOM-PC-V1` sans renommer l’OS (`N06`/§17).
   - Traitement des écarts/équipements non déclarés (« à qualifier ») et amendements éventuels de périmètre (`N07`).
   - Planification et exécution des contrôles complémentaires applicables `R01`–`R24` (`N08`–`N09`, avec `R20` actif séparé de `NET07`).
   - Validation de fin de phase par l’auditeur, gel du snapshot, calcul de la couverture réseau, génération vérifiée du rapport intermédiaire de phase 1 et transition vers la phase postes (`N10`).
5. **Étape 7 — Phase 2 : Audit local des postes (`HST01` → `HST08`)** :
   - Sur chaque machine physique incluse où la `Clé A` est branchée : vérification de l’identité minimale locale du poste (`HST01`), détection d’un éventuel réseau secondaire sans lancer de scan, authentification de l’auditeur, consultation facultative du rapport de phase 1, et choix du mode (`FIRST`, `RESUME`, `NEW` conservant l’historique) (`HST02`).
   - Préparation des 8 modules (`M01` Système et mises à jour, `M02` Protections, `M03` Chiffrement et démarrage, `M04` Comptes et accès, `M05` Exposition locale, `M06` Supports externes USB, `M07` Logiciels, `M08` Sauvegarde) et gestion des privilèges par opération (passage en mode dégradé visible en cas de refus d’élévation) (`HST03`).
   - Exécution en lecture seule des 26 contrôles (`H01`–`H25` + recueil déclaratif/preuve `H26` de sauvegarde) et clôture enregistrée de la collecte initiale de ce poste (`HST04` — **Garde P1**).
   - Consultation des constats qualifiés (avec bouton « Aide Alfred » sur les failles critiques, signalement « Importante » sans réparation pendant l’audit pour les mises à jour exigeant un achat de licence) et enregistrement des décisions de traitement (`HST05`).
   - Pour les 6 actions exécutables (`EC` : `REM01` à `REM06`, uniquement en laboratoire autorisé ou via doublure `TEST` identifiée) : confirmation exacte à usage unique liée à l’état préalable, exécution sous supervision, puis vérification indépendante (`HST06`–`HST07` — **Gardes P2 & P3** : le constat initial reste immuable). Pour les 15 actions manuelles (`AM`) : déclaration distinguée d’une vérification effective. Pour les 6 actions hors V1 (`HV1`) : recommandation seule.
   - Génération de la synthèse du poste (`Complet` ou `À terminer` selon la politique applicable) et choix entre pause sûre, passage au poste physique suivant ou passage à la préparation du rapport global (`HST08`).
6. **Étape 8 — Phase 3 : Rapport, livrables, sauvegarde B et clôture V1** :
   - Vérification de l’admissibilité globale : couverture d’au moins **70 % des couples `(poste inclus, contrôle H01..H26 applicable)`** (sans compensation par la couverture réseau ni seuil de 70 % par poste individuel ; refus et inconnus maintenus au dénominateur ; résultats défavorables prouvés comptés comme couverts). Si $< 70\%$, seule une vue interne d’avancement est produite.
   - Consolidation déterministe des sources versionnées, revue des priorités/actions et prévisualisation protégée du rapport de travail (profils interne détaillé vs partageable expurgé, marqués « VERSION DE TRAVAIL — NON VALIDÉE »).
   - Gel du candidat et **validation finale par le Dirigeant** authentifié par son code dans le composant sécurisé (démarre la durée de conservation de 12 mois).
   - Préparation du plan de livrables (interne ou externe chiffré), aperçu exact, confirmation à usage unique, génération dans un espace protégé sur `Clé A`, contrôle de parité PDF/JSON/annexes et signatures, écriture puis **relecture de vérification** (`PUBLISHED_VERIFIED`).
   - Si protection par secret dédié : révélation temporaire (max 60 s) dans une vue sécurisée pour remise par canal séparé, puis destruction du secret en mémoire.
   - Préparation, confirmation et exécution vérifiée de la sauvegarde sur le support client `Clé B` (distincte des exports externes et sans secret de remise).
   - Clôture V1 du dossier (`CLOSED`, consultation en lecture seule, sans ouverture d’un module de suivi interactif).

## 4. Data lifecycle (create -> transform -> store -> delete)

1. **Création / Entrée** :
   - **Mission préparée** (pré-existante sur `Clé A` au démarrage de l’étape 3) : identifiant de mission (`audit_id`), organisation, identifiant de clé (`operational_key_A_id`), référence `envelope_id_expected` et révision vérifiée.
   - **Événements utilisateur et preuves collectées** : saisies déclaratives, observations réseau, faits locaux des postes (`H01`–`H26`), décisions de traitement et confirmations d’acteurs, chacun horodaté et étiqueté `REAL` ou `SIMULATED`.
2. **Transformation** :
   - Normalisation stricte des entrées (ex. `Envelope ID`, assertions protocolaires et sorties de collecteurs bornées).
   - Qualification déterministe par le moteur de règles versionné : transformation des faits et preuves en constats, niveaux de priorité, couvertures et plans d’actions, en préservant intégralement les lacunes de preuve et contradictions.
   - Projection selon la politique de divulgation (version interne complète vs version partageable expurgée) avec parité garantie entre formats.
3. **Stockage (Persistance sur `Clé A` et sauvegarde sur `Clé B`)** :
   - Toute mutation d’état ou d’artefact s’effectue exclusivement sur le volume `Clé A` via un contrat transactionnel à révision attendue (`CONFIRMED`, `ALREADY_CONFIRMED`, `NO_EFFECT`, `UNKNOWN`, `CONFLICT`) suivi d’une relecture de vérification.
   - **Immuabilité historique** : les actes passés (déclarations remplacées, baseline initial d’un poste avant remédiation `P2`, rapport validé par le dirigeant) ne sont jamais écrasés ; les nouvelles exécutions ou révisions créent de nouvelles versions référencées.
   - **Zéro copie de travail en clair sur l’hôte** et **zéro sauvegarde de secours sur le poste hôte** en cas de retrait de `Clé A`.
   - Aucun secret (code dirigeant, code auditeur, secret de remise d’export, hash OS) n’est stocké en clair dans les snapshots, les journaux, les rapports ou la `Clé B` ; seuls des vérificateurs protégés sont persistés sur `Clé A`.
4. **Destruction / Rétention** :
   - Les secrets éphémères de remise d’export ne sont jamais sérialisés sur disque, sont masqués dès perte d’autorisation ou expiration du délai de 60 s, et leurs tampons mémoire sont détruits à la fermeture de la session de secret.
   - Les brouillons non confirmés (ex. sélection de mode d’accompagnement quittée sans confirmation) sont purgés en mémoire.
   - À compter de la validation finale du rapport par le dirigeant, le dossier clôturé est conservé 12 mois selon la politique de rétention (sans purge automatique immédiate à la clôture).

## 5. Constraints (perf, latency, memory, no_std, threads, I/O)

- **Environnements cibles du démonstrateur V0** : Application desktop **Tauri (Backend Rust + Frontend TypeScript)** fonctionnant sur **macOS et Windows**.
- **Clé A hors ligne** ; cœur AAK network-denied. L’hôte peut être connecté uniquement pour H04-A (Windows Update/Apple Software Update). Aucun autre appel distant, aucune télémétrie, aucune base CVE.
- **Supervision et réactivité aux incidents matériels** :
  - Un superviseur indépendant surveille en continu la présence du volume `Clé A`, l’inactivité de session (verrouillage automatique à **10 minutes**), la validité de la délégation auditeur (**72 heures**) et les opérations bornées en cours.
  - Le retrait de `Clé A` ou la perte d’autorisation pendant une opération déclenche immédiatement l’arrêt sûr des tâches en cours et le masquage des secrets, sans bloquer l’interface.
- **Bornage strict des entrées/sorties et collectes** :
  - Chaque collecteur local ou opération réseau possède un budget d’exécution (délai d’attente, taille maximale de sortie lue) et s’exécute sans shell libre.
  - Les vérifications de capacité de stockage sur `Clé A` précèdent l’ajout de preuves ou la génération des livrables (aucune troncature ni suppression automatique d’une preuve valide pour libérer de l’espace).
- **Isolation des secrets** : Les codes et secrets transitent uniquement par des handles opaques dédiés (`SECRET_UI`), jamais par le fil de conversation d’Alfred ni par les journaux d’audit.

## 6. Explicit out-of-scope (what we will NOT do — Occam's Razor)

- **Pas de plateforme e-commerce ni de préparation amont (Étapes 1 et 2)** : La mission préparée est fournie en entrée sur le volume `Clé A` selon son contrat ; aucun site de commande ou d’intégration DocuSign en ligne n’est développé.
- **Pas de module interactif de suivi post-audit (Étape 9)** : Le suivi interactif relève de la V1.5 ; en V1/V0, l’étape 9 apparaît uniquement comme repère informatif (« Hors V1 ») dans la frise de présentation et le plan d’action reste intégré au rapport final de l’étape 8.
- **Décisions V0 `Q-012` / `Q-019` (5 nov. 2026)** : Le composant sécurisé matériel `RC-A-01` et l’horloge matérielle autonome `H1` restent non qualifiés ; la V0 utilise l’horloge UTC/monotone du poste hôte (`LabSystemClock` en TEST, `Uncertain` en PRODUCTION). Le stockage utilise un journal fichier à double slot avec séquences, checksums, `fsync` et relecture SHA-256 ; la résistance physique aux coupures reste à démontrer. Ces choix sont des hypothèses de laboratoire (`HYP-Q012-HOST-CLOCK`, `HYP-Q019-DOUBLE-SLOT`) et ne constituent pas une qualification de production.
- **Pas d’audit distant ni d’agent résident sur les postes** : L’étape 7 n’audite jamais un poste à distance par le réseau ; la clé doit être présentée sur le poste audité, sans installation de service ou pilote persistant.
- **Pas d’exécution réelle non qualifiée de modifications système ou réseau dangereuses** : Aucune exploitation offensive, aucun bruteforce, aucune modification distante issue d’un constat réseau, et aucune exécution automatique des actions manuelles (`AM`) ou hors V1 (`HV1`). En V0, la chaîne réelle porte sur les **collectes locales en lecture seule** ; les 6 remédiations `EC` restent en doublure `TEST` identifiée (ou bloquées en mode production).
- **Pas d’arbitrage silencieux des règles métier ouvertes** : Aucune règle, durée ou priorité absente des documents sources n’est inventée comme règle de production acquise.

## 7. Décisions consolidées et réserves

Les décisions produit sont consolidées dans `docs/aak/AAK_Decisions_2026-11-05.md` v2.1 et la note de cadrage v1.1, avec le plan V1 complète v1.3. Les questions Q1–Q11 sont tranchées : Windows 11 **26H2 x64** (Q1 révisée par OD-5 ; 23H2 historique), point B reporté, split réel/simulé, G-01 rédigé par l’ingénierie, dernière exécution terminée comme référence, suppression vérifiée de fin d’expérimentation, G-06 à 12 mois après dernière activité, support OS minimal, CVE hors produit, corpus dans `docs/aak/corpus/`.

La V1 limitée conserve Backup B `SIMULATED` et le secret d’export à 60 s. La V1 complète vise en plus : Backup B réelle limitée aux données `TEST` (point B `DEFERRED`, OD-12), cycle Export v2 complet (60 s / 600 s / 4200 s, Q9 précisée en v2.1), interface bilingue FR/EN (OD-9), livrables en français (OD-13), parcours V3 (OD-6), 50 contrôles R-01–R-24 + H-01–H-26 couverts par G-01, toutes les EC REM-01–REM-06 visées (OD-7 ; REM-03/REM-05 après fermeture de leurs backends), lecteur-vérificateur T1.1 en E4 (OD-11) et IA locale supervisée si le modèle final est qualifié (OD-8).

Il ne reste pas de décision produit ouverte pour la V1 limitée. Les points suivants sont des travaux, inputs ou qualifications tracés : G-01 (registre des 50 contrôles → règles/faits/preuves/priorités), G-02 (adaptateurs multi-OS et tests Windows 26H2/macOS 27.2), G-03 (persistance/récupération), G-04 (crypto/matériel), G-05 (budget de finalisation), G-06 (rétention), G-07 (matrice de traçabilité), G-08 retiré (acceptance production), ainsi que les corrections 1A (snapshot payload, record de credentials, Backup B, secret d’export, UI recovery, `Partial`→`Incomplet`, activation avant gardes). Voir le registre des écarts de `AAK_Decisions_2026-11-05.md` v2.1.

## 8. R2 — Extension audit multi-postes (1 décembre 2026)

Status: **Validated** (extension R2 ; le socle §1–§7 reste `Validated`).

### 8.1 Business problem

Le pilote P1 doit auditer **au moins trois postes** dans une même mission. Le démonstrateur
actuel audite un seul poste local par mission et refuse une seconde baseline. Sans extension
multi-postes, R3 (parc/carte), R4 (bilan par poste), R5 (rapport 3 postes) et R6 (essai réel)
ne peuvent pas être livrés.

### 8.2 Users / actors

- **Auditeur** : inclut les postes, lance la baseline, revoit les modules, enregistre les
  décisions, passe la clé d'un poste à l'autre.
- **Dirigeant** : valide les décisions sensibles, les réserves et le rapport final.
- **Superviseur** : surveille la présence de `Clé A`, l'inactivité et l'arrêt sûr.
- **Clé A** : stocke l'état de mission, les baselines, les preuves et les décisions.

### 8.3 Usage sequence

1. La mission est ouverte et le périmètre est déclaré.
2. L'auditeur inclut les postes du périmètre, avec identité confirmée.
3. Pour chaque poste, dans l'ordre choisi :
   1. la clé est présentée sur le poste ;
   2. l'auditeur s'authentifie et vérifie l'identité locale ;
   3. la baseline H01–H26 est collectée puis clôturée ;
   4. les 8 modules sont revus ;
   5. les décisions `Corriger` / `Plus tard` / `Ne pas corriger` sont enregistrées ;
   6. le poste reçoit son statut.
4. La clé est retirée proprement ; la reprise se fait sur le poste suivant.
5. La couverture globale est agrégée ; le rapport est préparé puis validé par le dirigeant.

### 8.4 Data lifecycle

- **Création** : inclusion d'un poste → `HostSession` avec `asset_id`, slot, état initial.
- **Transformation** : baseline → preuves → constats ; modules → décisions ; EC → vérification.
- **Stockage** : un enregistrement par poste sur `Clé A` ; baseline immuable après clôture.
- **Agrégation** : couverture globale des postes inclus ; réseau calculé séparément.
- **Suppression** : purge de mission selon la rétention ; Backup B conservée séparément.

### 8.5 Constraints

- Un seul poste actif à la fois ; pas de baseline parallèle.
- 64 postes inclus maximum (limite existante).
- Aucun rejeu après `UNKNOWN` ; aucune réécriture de baseline clôturée.
- Aucune collecte distante ; la clé est présentée sur chaque poste.
- Aucun secret dans les enregistrements de poste, les logs ou le rapport.
- Seuil de couverture global 70 % ; pas de seuil par poste.
- `O05` reste `POLICY_UNRESOLVED` : `Complet` n'est pas revendiqué.
- H23 reste hors produit ; le réseau ne compense jamais l'hôte.

### 8.6 Explicit out-of-scope

- Audit distant ou agent persistant sur les postes.
- Baseline parallèle sur plusieurs postes.
- Ré-audit d'un poste dans la même mission avec écrasement de baseline.
- Seuil de couverture par poste.
- Carte/parc R3, UI modules R4, rapport 9 sections R5 : chantiers séparés.
- Remédiation automatique non qualifiée.

### 8.7 Open questions / hypothèses

- **H26 par poste** : hypothèse retenue — une déclaration H26 par poste, avant clôture de sa
  baseline. À valider.
- **Exclusion après inclusion** : hypothèse — événement explicite avec motif et réserve ;
  jamais de suppression silencieuse. À valider.
- **Ré-audit** : hypothèse — nouvelle mission ou nouvel audit explicite ; pas d'écrasement.
- **Passage de clé** : l'app guide le retrait/rebranchement ; aucun secret persistant.
- **Identité locale** : `asset_id` + nom d'usage ; vérification avant baseline.

## 9. R3 — Parc, pièces et carte (2 décembre 2026)

Status: **Validated** (extension R3 ; le socle §1–§8 reste `Validated`).

### 9.1 Business problem

Le pilote doit déclarer le parc par pièce, distinguer déclaré/observé/confirmé/à qualifier
et retrouver ces éléments dans une carte. Le réseau fournit des cibles, mais aucun modèle
de pièce ni de carte n'existe.

### 9.2 Users / actors

- **Auditeur** : crée les pièces, déclare les appareils, confirme les observations, déplace
  et exclut avec motif.
- **Dirigeant** : consulte la carte et les écarts ; ne modifie pas le parc.
- **Réseau R19** : fournit les observations ; aucune inclusion automatique.

### 9.3 Usage sequence

1. L'auditeur crée les pièces.
2. Il déclare les appareils connus par pièce.
3. Le scan fournit des observations ; le produit les rapproche.
4. L'auditeur confirme, renomme, déplace ou exclut avec motif.
5. Les écarts déclaré/observé restent visibles et alimentent le rapport.

### 9.4 Data lifecycle

- Création : pièce, appareil déclaré ou observé.
- Transformation : confirmation, renommage, déplacement, exclusion motivée.
- Stockage : snapshot de mission, Backup B, purge avec la mission.
- Aucun appareil observé n'entre dans le périmètre sans acte explicite.

### 9.5 Constraints

- 64 pièces, 256 appareils.
- Aucun code interne aux niveaux 1–2.
- MAC = interface, jamais identité du PC entier.
- Auto-rattachement seulement si hostname + identifiant matériel concordent, candidat
  unique, aucune contradiction.
- Aucune inclusion automatique, aucune suppression silencieuse.

### 9.6 Explicit out-of-scope

- Scan réseau réel (R4/PR4).
- Audit distant d'un poste.
- Carte 3D.
- Rapport R5.

### 9.7 Open questions / hypothèses

- Une pièce supprimée avec des appareils est refusée ; les appareils doivent être déplacés
  ou exclus d'abord. Hypothèse retenue.
- Un appareil exclu reste dans l'historique avec motif. Hypothèse retenue.

## 10. Retour partenaire du 15 décembre 2026 — contexte de correction V25

- La cible visible devient **V25** (ex-V24.6.5) et la nouvelle UI est le chemin par défaut ; le cockpit historique reste accessible par `?ui=legacy`.
- D03 déclare les plages réseau privées/lien local (max 16, CIDR canoniques) ; aucune plage n'est dérivée de l'hôte.
- Les événements UI sont alignés sur le pont Tauri ; les constats réseau sont évalués par G-01 et persistés ; la découverte réelle exécute NET02–NET08 (NET07 passif).
- Une mission `PRODUCTION` exige la phrase de passe Clé A dans `SECRET_UI` ; la politique production résout 72 h et 12 mois conformément aux décisions existantes.
- Le parc porte un type d'appareil explicite (`UNKNOWN` = « Je ne sais pas ») ; les actions manuelles ont un état déclaré non vérifié distinct d'un état vérifié après recontrôle indépendant.
- Les erreurs backend sont exposées sous forme de codes stables traduits côté UI.
