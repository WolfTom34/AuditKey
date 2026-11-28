# AGENTS.md — Alliance Audit Key (AAK)

Instructions spécifiques au dépôt **AuditKey** (démonstrateur intégré couvrant les étapes 3 à 8).

## 1. État du dépôt et sources de vérité

- **Corpus local (`docs/aak/`)** : Le dépôt contient :
  - `docs/aak/AAK_Decisions_2026-11-05.md` **v2.9** : registre unique des décisions (Q1–Q11, OD-1 à OD-28, H-01 à H-15, EP-1–EP-5, OD-1 tranchée le 10 novembre 2026, 74 réponses au Questionnaire V1).
  - `docs/PRODUCTION-PLAN.md` **Validated** : plan de production PR0 → PR8 ; `docs/PRODUCTION-SCOPE.md` et `docs/ACCEPTANCE-PRODUCTION.md` fixent le périmètre et l'acceptance. G-08 est retiré.
  - `docs/aak/AAK_Note_Cadrage_Orchestration_Demonstrateur.md` **v1.6** : gouvernance, jalons (Lots A → F), politique de simulation et critères de réception V1 limitée / V1 complète.
  - `docs/aak/AAK_Plan_V1_Complete.md` **v1.6** : plan de la V1 complète (P0 « Socle de vérité », G-01 à G-07, G-08 retiré, Lots D/E/F, Alfred, lecteur T1.1).
  - `docs/aak/AAK_Questionnaire_Verification_Implementation_V1_Consolidee.md` : 74 questions de vérification.
  - Les six pseudocodes consolidés (`v0.1`, 29–30 oct. 2026), dans `docs/aak/` :
    - `AAK_Etape_3_Activation_Pseudocode_et_Verification.md` : activation initiale vs reprise, rapprochement `Envelope ID`, contrats matériels/temps `RC-A-01*`.
    - `AAK_Etape_4_Pseudocode_Consolide_Verifie.md` : présentation pédagogique (`S01`–`S07`), mode d'accompagnement, transition vers l'étape 5.
    - `AAK_Etape_5_Pseudocode_Consolide_et_Verification.md` : déclarations (`D01`–`D07`), bootstrap pré-code, codes dirigeant/auditeur, entrée auditeur.
    - `AAK_Etape_6_Pseudocode_Complet_Consolide_Verification.md` : audit réseau interne (`N01`–`N10`), verrou réseau, découverte/contrôles `R01`–`R24`, nommage `NOM-PC-V1`.
    - `AAK_Etape_7_Pseudocode_Complet_Faisabilite_Verification.md` : audit local des postes (`HST01`–`HST08`), 8 modules (`M01`–`M08` / `H01`–`H26`), 27 actions dont 6 `EC` (`REM01`–`REM06`).
    - `AAK_Etape_8_Pseudocode_et_verification_edition_travail.md` : couverture globale, rapport, validation dirigeant, exports vérifiés, secret de remise, sauvegarde `B`, clôture V1.
  - `docs/aak/corpus/` : corpus structurant copié avec `README.md` (index et SHA-256), dont `reference-generale-v1-edition-travail.md`, `AAK_Parcours_Utilisateur_v3.md`, les catalogues commandes/remédiations, `AAK_Export_v2.md`, `AAK_Moteur_de_Regles.md`, `AAK_Modele_Donnees_Metier.md`, `AAK_Architecture_Fonctionnelle.md` et `bloc-6-decisions-v1-v9-validees.md`.
  - `docs/aak/g01/AAK_G01_Registre_v1.md` et `rules/v1/` : registre G-01 des 50 contrôles, manifeste et empreinte SHA-256 ; le registre expose explicitement les règles partielles, informatives et `POLICY_UNRESOLVED`, sans priorité inventée.
- **Références exclues** : `V2 Audit/` et `OLD_DOCS/` ne sont ni copiés ni utilisés comme référence. Les documents cités par les pseudocodes sont dans `docs/aak/corpus/` ; les ancres `[file:XX]` non résolues ou les paramètres absents doivent être signalés explicitement, sans invention ni arbitrage silencieux.
- **Immuabilité du corpus** : Ne pas modifier les pseudocodes sources ni les copies de `docs/aak/corpus/` sauf demande explicite. Le registre, la note et le plan sont mis à jour sur décision explicite, avec archivage de la version précédente.

## 2. Stack cible, OS de référence et séquencement des travaux

- **Stack technique** :
  - **Backend / Moteur / Services** : **Rust** (soumis au cycle obligatoire `/r-ctx` → `/r-design` → `/r-plan` → `/r-impl`, vérifié par `check-plan-gate.sh` et `rust-verify.sh`).
  - **Application / UI** : **Tauri + TypeScript** (événements d'interface strictement typés ; aucune logique d'autorisation ou de qualification dans le frontend).
- **OS de référence (1re tranche réelle)** : **macOS 27.2 (26B123) Apple Silicon** sur MacBook Pro 14 Mac15,6 / M3 Pro / 18 Go et **Windows 11 26H2 x64 build 26300.9974** sur Dell Pro Tower QCT1250 (OD-15/OD-3, 16 novembre 2026). macOS 15/26 et Windows 25H2 restent au catalogue commercial, sans qualification. Les builds exactes et le matériel/VM restent à figer pour les autres configurations (OD-3).
  - Tout collecteur (`H01`–`H26`), adaptateur réseau (`NET*`, `R01`–`R24`) ou remédiation (`REM01`–`REM06`) doit déclarer explicitement son support par OS/version/architecture (`AVAILABLE_VERIFIED`, `SPECIFIED_NOT_DELIVERED`, `UNAVAILABLE`, `NOT_APPLICABLE_WITH_REASON`).
  - Par exemple, `H15` (UAC) est non applicable hors Windows ; `H03` sur macOS ou `H04` hors-ligne produisent des états `PARTIAL`/`UNKNOWN` documentés, jamais un succès ou échec inventé.
- **Unicité de l'application** : Ne jamais créer 6 applications ou 6 implémentations séparées pour les étapes 3 à 8. Construire **un seul modèle global d'état de mission** (`audit_id`, `operational_key_A_id`, `asset_id`, `scope_version`, `credential_epoch`) et des ports partagés (`DEP-KEY`, `STORE`/`RECOVERY`, `AUTH`, `TIME`, `POLICY`, `RULES`, `EXECUTOR`, `SUPERVISOR`). Harmoniser par un mapping explicite les variantes de nommage entre les pseudocodes des étapes 3 à 8.
- **Ordre d'orchestration obligatoire (Lots A → F)** : pour la V1 complète, il est précédé de **P0 « Socle de vérité »** (registre unique, 50 contrôles, manifeste de capacités, registre des écarts, transitions/commit, testkit). Aucun code P0 ne démarre sans GO explicite de l'utilisateur.
  1. **Lot A (Contrats communs)** : Figer types partagés, identifiants, états globaux, résultats de commit et table de transitions **avant** de multiplier les écrans.
  2. **Lot B (Parcours intégré 3 → 8)** : Traverser les étapes 3 à 8 de bout en bout sur une même mission avec doublures `TEST` identifiées, sans modification manuelle de fichiers pour débloquer le flux.
  3. **Lot C (Services critiques réels)** : Démarrer dès le début (en parallèle du Lot B) les essais de stockage protégé, reprise, contrôle d'accès, reconnaissance de `A` et temps.
  4. **Lot D (Collectes & règles)** : Remplacer progressivement les doublures par des opérations cataloguées bornées et des règles déterministes versionnées.
  5. **Lot E (Traitements & finalisation)** : Décisions, remédiations `EC` qualifiées en laboratoire, vérification indépendante, export et sauvegarde `B`.
  6. **Lot F (Réception)** : Rejeu nominal + incidents prioritaires + manifeste de faisabilité par fonction.

## 3. Invariants transverses non négociables

- **Séparation des pouvoirs** :
  - **Alfred** explique uniquement (hors-ligne, contenus locaux approuvés, repli statique sans LLM). Il n'a **aucun** accès au shell, au réseau, aux secrets, ni aucun pouvoir de mutation, de verdict, de score ou d'autorisation.
  - **Le moteur déterministe** qualifie les faits, calcule les couvertures et dérive les priorités à partir de preuves persistées et de règles versionnées.
  - **L'acteur autorisé** (`DIRECTOR` ou `AUDITOR` authentifié, ou autorité `BOOTSTRAP` limitée pré-code) confirme via des événements UI typés.
  - **Les composants bornés** exécutent uniquement des opérations cataloguées, sous contrôle d'un `SUPERVISOR` indépendant capable d'arrêt sûr.
- **Persistance et incertitude (`UNKNOWN` / `COMMIT_UNKNOWN`)** :
  - Toute écriture d'état critique distingue `CONFIRMED`, `ALREADY_CONFIRMED`, `NO_EFFECT`, `UNKNOWN` (`COMMIT_UNKNOWN`) et `CONFLICT`.
  - Un résultat `UNKNOWN` **ne vaut ni succès ni absence d'effet**. Il bloque immédiatement toute nouvelle mutation ou exécution dépendante et impose une **réconciliation explicite** (`RECOVERY`) avant toute poursuite.
  - **Zéro rejeu automatique** d'opérations réseau, de remédiations OS, de générations de secrets ou de publications après une incertitude ou un crash.
  - L'absence d'un fichier d'état ne prouve jamais une première utilisation (`NEVER_ACTIVATED`) ni l'absence légitime d'un code (`ABSENT_VERIFIED`).
- **Clé opérationnelle `A`, Hôte et Hors-ligne** :
  - **Clé `A` hors ligne** : aucun accès réseau. Le **cœur AAK** est network-denied (aucun HTTP/DNS/socket/télémétrie). L’**hôte d’audit** peut être connecté à Internet **uniquement** pour le contrôle M01 `H04-A` de disponibilité des mises à jour, via un helper borné en lecture seule ; aucune autre requête Internet pendant la mission, aucune vérification DocuSign en ligne, aucune requête CVE/update distante hors H04-A. L’audit réseau reste limité au LAN isolé autorisé.
  - Aucune installation persistante d'agent/pilote ni copie de travail en clair volontaire sur l'hôte.
  - **Perte ou retrait de `A`** : arrêt sûr immédiat des opérations en cours, masquage des secrets en mémoire, **aucune sauvegarde de secours sur le disque hôte**, reprise ultérieure depuis le dernier état confirmé sur `A`.
- **Secrets, Codes et Sessions** :
  - Aucun secret, code, hash OS ou saisie brute ne doit apparaître dans les snapshots d'état, les journaux, les rapports, la sauvegarde `B` ou le contexte d'Alfred. Les saisies de codes passent par un composant dédié (`SECRET_UI`).
  - **3 échecs consécutifs** bloquent le code concerné ; le compteur d'échecs est persisté *avant* d'annoncer le résultat et survit au redémarrage.
  - **Inactivité de 10 minutes** : verrouille la session. Après création du code dirigeant, **seul le code dirigeant déverrouille** (le code auditeur ne contourne jamais ce verrou). Ne jamais extrapoler ce délai de 10 min comme exigence de verrouillage de session OS (`H12`/`REM03`).
  - **Code auditeur (72 h)** : durée fixe rattachée à l'époque de délégation (`credential_epoch`) et démarrant à la **première authentification D07 réussie**, jamais prolongée à la connexion ou au déverrouillage ; le renouvellement par le dirigeant invalide l'ancien code.
  - **Cumul `SELF` (Dirigeant = Auditeur)** : les rôles `DIRECTOR` et `AUDITOR` restent distincts. Le rôle `DIRECTOR` seul n'autorise ni scan réseau ni collecte/remédiation de poste.

## 4. Garde-fous métier par étape (3 → 8)

- **Étape 3 (Activation)** :
  - Une seule mission préparée courante sur `A` (0 ou >1 bloque l'entrée).
  - Le `DocuSign Envelope ID` est normalisé uniquement par retrait des espaces ASCII `U+0020` aux deux extrémités et mise en minuscule ASCII (aucune suppression d'espaces internes, tabulations ou tirets ; pas de blocage définitif après erreurs de saisie).
  - L'`Envelope ID` est un rapprochement contractuel : il **n'authentifie pas personnellement le dirigeant et ne sert jamais à dériver une clé de déchiffrement**.
  - Tant que le code dirigeant n'est pas créé, la reprise (`BOOTSTRAP_RESUME`) est restreinte à l'accueil et aux déclarations inachevées (`ONBOARDING_ONLY`). Dès que le code dirigeant existe (`PRESENT`), l'`Envelope ID` ne permet plus aucun retour au bootstrap.
- **Étape 4 (Présentation)** :
  - Purement pédagogique (`S01`–`S07`) ; aucune mutation métier hors progression de lecture et mode d'accompagnement (`PAS_A_PAS`, `COMPRENDRE`, `DETAILS`).
  - Les quiz sont facultatifs et sans score. Un brouillon de mode (`selected_mode_draft`) ne remplace pas le mode confirmé (`confirmed_mode`).
  - « Passer aux déclarations » requiert un mode confirmé à `S07` et effectue un handoff idempotent vers l'étape 5, sans valider de périmètre ni ouvrir de droits techniques.
- **Étape 5 (Déclarations & Entrée Auditeur)** :
  - Ordre strict : `D01` (entreprise & risque perçu *avant* toute restitution technique) → `D02` (désignation auditeur) → `D03` (périmètre, BYOD exclu par défaut) → `D04` (création code dirigeant) → `D05` (confirmation d'information signée avec code dirigeant) → `D06` (génération et remise séparée du code auditeur) → `D07` (authentification auditeur et confirmation d'entrée liée à la version exacte du périmètre).
  - Sortir de l'étape 5 route vers la préparation réseau avec `network_lock = NOT_PERFORMED` et `scan_started = FALSE`.
- **Étape 6 (Audit Réseau — Phase 1)** :
  - Aucune émission active avant qualification du contexte local (`NET00`/`NET01`), verrou de périmètre (`ScopeGuard` : réseau privé autorisé, ni public/partagé/ambigu) et journal préalable confirmé.
  - Deux plans distincts soumis à accord : plan de découverte (`NET02`–`NET08`), puis plan de contrôles (`R01`–`R24`). `NET07` est strictement passif (zéro paquet émis) ; `R20` actif est séparé.
  - Une observation réseau ou une annonce de service ne crée aucune inclusion automatique au périmètre.
  - **Auto-rattachement** : exige hostname + identifiant matériel concordants, candidat unique et absence de contradiction (le préfixe OUI ou le type probable ne suffisent jamais). Sinon, confirmation physique humaine obligatoire.
  - **Nommage `NOM-PC-V1`** : attribue un `display_name` unique dans la mission après rapprochement, sans renommer l'OS hôte ni modifier `asset_id`.
  - Si la phase réseau est bloquée/refusée, la voie dégradée « poste seul » (`HOST_ONLY`) n'est ouverte que si la politique l'autorise explicitement et avec enregistrement des réserves de couverture.
- **Étape 7 (Audit Local des Postes — Phase 2)** :
  - Collecte strictement locale sur le poste physique où `A` est exécutée (aucun audit distant d'un autre poste).
  - Élévation de privilèges demandée uniquement par opération cataloguée, sans maintien de processus privilégié permanent ni conservation de mot de passe OS.
  - **Garde P1** : la collecte initiale (`M01`–`M08`, 26 contrôles `H01`–`H26`) de ce poste doit être clôturée et persistée (`BASELINE_CLOSED`) avant toute exécution corrective.
  - **Garde P2 & P3** : l'état initial (baseline) n'est jamais écrasé. Seules les 6 actions `EC` (`REM01` à `REM06`) sont exécutables par l'outil (les 15 `AM` sont manuelles et les 6 `HV1` sont des recommandations hors V1), uniquement avec adaptateur qualifié, approbation à usage unique liée au digest de pré-état, et vérification indépendante post-exécution (`SUCCESS_VERIFIED` exige la relecture de la condition, pas le seul code retour de la commande).
- **Étape 8 (Rapport, Livrables, Sauvegarde B et Clôture V1)** :
  - **Seuil d'admissibilité du rapport final** : couverture d'au moins **70 % des couples `(poste inclus, contrôle H01..H26 applicable)`** (`10 * numerator >= 7 * denominator`). Les refus, échecs, inconnus et collecteurs absents restent au dénominateur ; un constat défavorable suffisamment prouvé compte comme *couvert* (pas comme *conforme*) ; la couverture réseau est calculée séparément et ne compense jamais la couverture hôte ; il n'existe pas de seuil de 70 % par poste individuel.
  - **Cycles distincts** : Préparation/brouillon → Validation finale par le dirigeant (fige le candidat et démarre la conservation de 12 mois) → Plan de livrables + aperçu exact → Approbation à usage unique → Génération + publication vérifiée par relecture (`PUBLISHED_VERIFIED` ≠ réception/ouverture par le destinataire) → Remise séparée du secret (révélation max 60 s, jamais sérialisé ni inclus dans `B`) → Sauvegarde `B` vérifiée (V1 limitée : `SIMULATED` ; V1 complète : réelle limitée aux données `TEST`, point B `DEFERRED`, OD-12) → Clôture V1.
  - Le module de suivi interactif post-audit (étape 9) est **hors V1**.

## 5. Politique de simulation (`TEST` vs `PRODUCTION`) et points ouverts

- **Doublures `TEST`** : Chaque doublure respecte l'interface du port cible et porte un marquage explicite `origin: SIMULATED` / `environment: TEST` visible dans l'interface, les journaux et les livrables. En `PRODUCTION`, tout composant ou résultat `SIMULATED` est refusé.
- **Points ouverts (`Q-012`, `Q-019`, `G01`–`G08`, `O-*`, `OPEN-*`)** :
  - Ne jamais inventer de valeur (timeout, taille maximale, point de départ des 72 h, règle de complétude `Complet`/`À terminer`, algorithme cryptographique) pour présenter une règle métier comme acquise.
  - Isoler ces paramètres dans le port `POLICY` : retourner `POLICY_UNRESOLVED` en production tant qu'ils ne sont pas arbitrés, ou injecter une hypothèse de test explicitement nommée en mode `TEST`.
  - Tenir à jour le manifeste des capacités par fonction : `spécifiée` | `simulée` | `implémentée non testée` | `testée sur configuration identifiée` | `indisponible` | `bloquée`.
