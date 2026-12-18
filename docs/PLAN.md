# PLAN — Alliance Audit Key (AAK) — Démonstrateur intégré V0 (Étapes 3 à 8)
Status: Validated
Sources: docs/CONTEXT.md, docs/DESIGN.md (Validated)

> **Plan production** : `docs/PRODUCTION-PLAN.md` (`Validated`) est la référence PR0 → PR8.
> G-08 est retiré et remplacé par `docs/ACCEPTANCE-PRODUCTION.md`. Les mentions G-08 de ce
> journal sont **historiques** ; elles ne sont plus une gate active.

> **Lecture actuelle (14 décembre 2026)** : les entrées datées de ce document sont des
> instantanés. Les statuts courants sont dans `capabilities/v1/manifest.json`,
> `docs/PRODUCTION-SCOPE.md`, `docs/ACCEPTANCE-PRODUCTION.md`,
> `docs/ALIGNMENT-V3/QUALIFICATION-STATUS.md` et
> `docs/ALIGNMENT-V3/LOT5-RELEASE-READINESS.md`. F1–F3 ont notamment aligné `R01` Windows,
> `NET00/NET01`, `H09/H11` et `R13` sur le code réel.

| Phase | Scope | Files (3–5 max) | Acceptance tests | Done? |
|-------|-------|-----------------|------------------|-------|
| **1** | **Lot A.1 — Workspace & Contrats des 10 Ports (`aak-ports`)** : Identifiants fixes (`AuditId`, `KeyId`, `AssetId`, `Revision`, `ScopeVersion`, `CredentialEpoch`, `ArtifactRef`, `EvidenceRef`), `CommitOutcome<T>`, `AuthorityContext`, `EnvironmentMode` (`Production` \| `Test`), `EvidenceOrigin` (`Real` \| `Simulated`), registre des réserves (`Q-012`, `Q-019`, `OPEN-*`, `O08`, `O05`) et traits des 10 ports bornés. | `Cargo.toml`<br>`crates/aak-ports/Cargo.toml`<br>`crates/aak-ports/src/ids_and_outcomes.rs`<br>`crates/aak-ports/src/lib.rs` | `cargo test -p aak-ports` | [x] |
| **2** | **Lot A.2 — Noyau déterministe Étapes 3, 4 et 5 (`aak-core`)** : En-tête `MissionHeaderHot` (64 octets), Étape 3 (Activation, normalisation `Envelope ID` `U+0020` extérieurs + casse ASCII, reprise pré-code vs post-code), Étape 4 (`S01`–`S07`, mode `REVIEW` ancré, `confirmed_mode`, handoff idempotent) et Étape 5 (`D01`–`D07`, bootstrap pré-code limité à `D01`–`D04`, blocage persistant à 3 échecs, verrou 10 min dirigeant seul, code auditeur 72 h, invalidations en cascade). | `crates/aak-core/Cargo.toml`<br>`crates/aak-core/src/stage3_activation.rs`<br>`crates/aak-core/src/stage4_and_5.rs`<br>`crates/aak-core/src/lib.rs` | `cargo test -p aak-core stage3_`<br>`cargo test -p aak-core stage4_`<br>`cargo test -p aak-core stage5_` | [x] |
| **3** | **Lot A.3 — Noyau déterministe Étapes 6 et 7 (`aak-core`)** : Étape 6 (`NetworkAssetSoA`, 13 gardes `ScopeGuard`, `NET07` passif vs `R20` actif, auto-rattachement hostname+HW, nommage `NOM-PC-V1` sans renommage OS, gel/clôture et voie `HOST_ONLY` avec réserves) et Étape 7 (`HostCoverageSoA` en masques `[u32; 64]` pour `H01`–`H26`, 8 modules `M01`–`M08`, gardes `P1` baseline clos, `P2` baseline immuable, `P3` approbation à usage unique des 6 `EC` `REM01`–`REM06` et vérification séparée). | `crates/aak-core/src/stage6_network.rs`<br>`crates/aak-core/src/stage7_hosts.rs`<br>`crates/aak-core/src/lib.rs` | `cargo test -p aak-core stage6_`<br>`cargo test -p aak-core stage7_` | [x] |
| **4** | **Lot A.4 — Moteur de règles (`AAK_Moteur_de_Regles`) & Étape 8 (`aak-core`)** : **[STOP préalable : demander le document `AAK_Moteur_de_Regles` à l'utilisateur]**. Implémentation du moteur de règles déterministe versionné et de l'Étape 8 (calcul de couverture `POPCNT` $10 \times \text{num} \ge 7 \times \text{den}$ sur les couples applicables sans compensation réseau ni seuil par poste, validation dirigeant + rétention 12 mois, plan de livrables + approbation unique, `PUBLISHED_VERIFIED`, secret éphémère 60 s, sauvegarde `B` vérifiée, clôture V1 lecture seule et réconciliation `ReconcileStep8`). | `crates/aak-core/src/rules_engine.rs`<br>`crates/aak-core/src/stage8_report_and_closure.rs`<br>`crates/aak-core/src/lib.rs` | `cargo test -p aak-core rules_`<br>`cargo test -p aak-core stage8_` | [x] |
| **5** | **Lot B/C — Stockage transactionnel sur volumes `A`/`B`, Doublures `TEST` & Incidents (`aak-adapters-sim`)** : Détection des volumes montés `Clé A` et `Clé B`, journal transactionnel fichier à 2 phases (`intent` → `fsync` → `commit` → relecture SHA-256) sur `Clé A` sans copie hôte, slab de 4 `SecretHandle` opaques zeroizés, doublures `TEST` (`NET*`, `R01`–`R24`, `H01`–`H26`, `REM01`–`REM06`, catalogues pédagogiques d'Alfred) et injecteur d'incidents (`KEY_REMOVED`, `COMMIT_UNKNOWN`, `INACTIVITY_10M`, `NETWORK_REFUSED`, `ELEVATION_REFUSED`, `BACKUP_B_FAILED`). | `crates/aak-adapters-sim/Cargo.toml`<br>`crates/aak-adapters-sim/src/volume_store_and_key.rs`<br>`crates/aak-adapters-sim/src/auth_and_secrets.rs`<br>`crates/aak-adapters-sim/src/sim_ports_and_alfred.rs`<br>`crates/aak-adapters-sim/src/lib.rs` | `cargo test -p aak-adapters-sim` | [x] |
| **6** | **Lot D — Collecteurs locaux réels en lecture seule macOS & Windows (`aak-collectors-real`)** : Collecteurs bornés (`timeout` + `max_bytes`, zéro shell libre, chemins absolus) pour l'identification minimale du poste (`HST01`) et les modules `M01` (Système/OS/mises à jour `H01`–`H04`), `M02` (Pare-feu/Protections `H05`–`H07`) et `M03` (Chiffrement FileVault/BitLocker & démarrage sécurisé `H08`–`H09`), reliés au moteur de règles via `control_record_to_normalized_fact` et produisant un livrable JSON/Markdown par poste, à intégrité SHA-256 vérifiée par relecture sur `Clé A` (signature cryptographique non arbitrée : `signature_policy = UNRESOLVED_IN_CORPUS`). | `crates/aak-collectors-real/Cargo.toml`<br>`crates/aak-collectors-real/src/local_identity.rs`<br>`crates/aak-collectors-real/src/m01_to_m03_collectors.rs`<br>`crates/aak-collectors-real/src/verified_deliverable.rs`<br>`crates/aak-collectors-real/src/lib.rs` | `cargo test -p aak-collectors-real` | [x] |
| **7** | **Lot B — Orchestrateur & Pont IPC Tauri (`src-tauri`)** : Assemblage de `MissionOrchestrator` et du superviseur (retrait de `Clé A`, verrou 10 min, expiration 72 h, masquage 60 s), commandes IPC typées (`dispatch_ui_event`, `submit_secret_ui`, `ask_alfred`, `inject_lab_incident`, `get_capability_manifest`) et garantie zéro secret dans les projections UI/Alfred. | `src-tauri/Cargo.toml`<br>`src-tauri/src/orchestrator/mod.rs`<br>`src-tauri/src/ipc_commands.rs`<br>`src-tauri/src/lib.rs` | `cargo test -p aak-tauri` | [x] |
| **8** | **Lot B — Interface Cockpit Tauri/TypeScript (`src-ui/`)** : **[STOP préalable : demander la maquette HTML à l'utilisateur]**. Intégration de la maquette `docs/ui/audit-key-v20.html` dans `src-ui/` (Tauri 2 + TypeScript + Vite), rail de 6 étapes AAK, câblage des étapes 3 → 8, composant isolé `SECRET_UI`, panneau Alfred (`PAS_A_PAS`, `COMPRENDRE`, `DETAILS` + « Aide Alfred »), bandeau `REAL` / `SIMULATED (TEST)`, console d'injection d'incidents, manifeste de capacités et formulaire « Nouvelle mission ». | `src-ui/index.html`<br>`src-ui/package.json`<br>`src-ui/src/types.ts`<br>`src-ui/src/cockpit-app.ts`<br>`src-ui/src/secret-ui.ts`<br>`src-ui/src/tauri-bridge.ts`<br>`src-ui/src/styles.css`<br>`src-tauri/src/commands.rs`<br>`src-tauri/src/ipc_dto.rs`<br>`src-tauri/tauri.conf.json` | `npm --prefix src-ui run test`<br>`npm --prefix src-ui run build`<br>`npx tauri build --no-bundle` | [x] |

## P0 — Socle de vérité (V1 complète)

Statut: `[x]` réalisé et vérifié le 10 novembre 2026 (GO explicite, revue `Test` + `Review`). Cette phase ne modifie ni les lots D/E/F ni les règles métier.

| Livrable | Fichiers | Test / preuve |
|---|---|---|
| Provenance obligatoire des événements | `crates/aak-ports/src/origin.rs` | `crates/aak-ports/tests/event_origin_required.rs` |
| Manifeste de capacités par fonction/OS/version/arch | `crates/aak-ports/src/capability.rs`, `capabilities/v1/manifest.json` | `crates/aak-ports/tests/capability_manifest_complete.rs` |
| Table de transitions unique | `crates/aak-core/src/transition.rs` | `crates/aak-core/tests/mission_transitions.rs` |
| Règles de commit gate | `crates/aak-core/src/commit.rs` | tests unitaires `commit::` |
| Testkit dev-only | `crates/aak-testkit/src/{lib,builders,faults,golden}.rs` | `cargo test -p aak-testkit` |
| Scanner secrets | `scripts/scan-secrets.sh` | exécution + `src-tauri/tests/secrets_never_serialized.rs` |
| Badge SIMULATED/TEST | `src-ui/` (déjà présent ; vérification) | `npm --prefix src-ui test` |

Critère de sortie : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo doc --workspace --no-deps`, `scripts/scan-secrets.sh`, puis revue `Test` + `Review` sans `[BLOCKING]`/`[IMPORTANT]`.

## P1 — Corrections 1A (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. Les sept corrections sont soldées sans modifier les lots D/E/F ni les règles métier au-delà de 1A-06.

| ID | Correction | Fichiers principaux | Preuve |
|---|---|---|---|
| **1A-01** | Snapshot : payload conservé sur `UNKNOWN` ; `StateSnapshot` exige un payload ; réconciliation `InconsistentBlocked` si absent. | `volume_store_and_key.rs`, `snapshot.rs` | `snapshot_unknown_payload_preserved.rs`, `latest_snapshot_requires_payload.rs` |
| **1A-02** | Intégrité credentials : SHA-256 non clé explicitement limité à la détection de corruption ; authenticité production renvoyée à OD-1. | `auth_and_secrets.rs`, `DESIGN.md` | `credential_record_integrity_limitation_is_explicit_and_tamper_evident` |
| **1A-03** | Backup B : état `SIMULATED`, plus de `VERIFIED` sur un dépôt de 32 octets ; clôture démo explicite, clôture stricte refusée. | `stage8_report_and_closure.rs`, `orchestrator.rs`, UI | `stage8_simulated_backup_is_labeled_and_only_demo_closure_accepts_it` |
| **1A-04** | Secret d'export : un handle noyau actif ne peut plus être écrasé par `SECRET_UI`. | `orchestrator.rs` | `export_secret_staging_cannot_overwrite_the_core_generated_handle` |
| **1A-05** | UI recovery : rafraîchissement de la projection après erreur avant affichage du bandeau. | `cockpit-app.ts` | `recovery_banner_after_error.spec.ts` |
| **1A-06** | `Partial` → `Incomplet` ; formule de priorité inventée supprimée, priorité `None` jusqu'à G-01. | `sim_ports_and_alfred.rs`, `rules_engine.rs` | `partial_not_valide.rs`, `no_invented_priority_formula.rs` |
| **1A-07** | Activation : préflight temps/gardes avant le commit ; aucun enregistrement d'activation si bloqué. | `orchestrator.rs`, `stage3_activation.rs` | `activation_guards_before_commit_refuse_any_write`, test production |

Durcissements issus de la revue : `Clé B` distincte par volume canonique + sonde d'écriture ; collecteur simulé en `SIMULATED_TEST_ONLY` ; préflight d'activation réel (temps, intégrité, capacité, état) ; règles liées aux vrais identifiants ; jeton de rafraîchissement UI ; notice d'intégrité non clé.

Réserves P1 : Backup B réelle en E6 ; MAC clé/secure element en OD-1 ; politique de priorité G-01 ; interface bilingue et lecteur en P5/P10 ; états de session du secret d'export à durcir en P5.

Critère de sortie : fmt, clippy `-D warnings`, `cargo test --workspace`, `npm --prefix src-ui test`, `cargo doc`, `scan-secrets.sh`, puis revue.

## P2 — G-01 : registre des 50 contrôles (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. Le registre est honnête : aucune priorité ni règle complète n'est inventée.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Registre humain des 50 contrôles | `docs/aak/g01/AAK_G01_Registre_v1.md` | 50/50 entrées, 22 partielles, 17 informatives, 11 `POLICY_UNRESOLVED` |
| Registre machine-readable | `rules/v1/g01.toml`, `rules/v1/manifest.toml`, `rules/v1/MANIFEST.sha256` | SHA-256 vérifié par `rules_registry.rs` |
| Loader pur | `crates/aak-core/src/rules_registry.rs` | parse/validate sans I/O |
| Complétude | `crates/aak-core/tests/g01_every_control_has_rule_or_na.rs` | R-01..R-24 + H-01..H-26 |
| Priorités | `crates/aak-core/tests/g01_priority_derivation.rs` | Table P1–P4 `SOURCE:G01-ARB-2026-11-10` (17/14/12/7), aucun score numérique |
| Littéraux | `scripts/check-rule-literals.sh` | Aucun ID de contrôle en dur hors `rules/v1` |

Arbitrage du 10 novembre 2026 (`G01-ARB-2026-11-10`) : table P1–P4 complète (17 P1, 14 P2, 12 P3, 7 P4), seuils proposés pour R-01/R-03/R-12/R-13/H-07/H-12/H-14, mapping d'états documenté. Les 9 contrôles bloqués (R-02, R-10, R-12, R-13, R-15, R-21, R-22, H-02, H-11) restent `POLICY_UNRESOLVED` avec motif et priorité par défaut ; R-17 et H-23 sont `OUT_OF_SCOPE_PRODUCT` (CVE hors produit).

## P3 — G-02 : adaptateurs multi-OS (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. Chaque adaptateur réel ou simulé déclare un statut OS/version.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Matrice des adaptateurs | `docs/aak/g02/AAK_G02_Adaptateurs_v1.md` | HST01, H-01..H-26, réseau, EC, budgets et arrêt sûr |
| Statuts réels | `crates/aak-collectors-real` | H-01..H-09 `IMPLEMENTED_UNTESTED`/`UNAVAILABLE`/`SND` ; aucun `AVAILABLE_VERIFIED` |
| Statuts simulés | `crates/aak-adapters-sim` | Hôte et EC en `SIMULATED_TEST_ONLY` ; REM-03/05 `SND` |
| Matrice OS | `crates/aak-collectors-real/tests/g02_os_matrix.rs` | 26 contrôles × macOS/Windows + réseau/EC |
| Parseurs | `crates/aak-collectors-real/tests/g02_parser_fixtures.rs` | Fixtures macOS/Windows, inconnu refusé |
| Arrêt sûr | même test | Budget zéro et `CancelToken` |

Gaps conservés à la date P3 : H-10..H-26 réels non livrés ; P16 les a depuis livrés (voir P16). H-02 utilise une table minimale, H-23 est hors produit, aucun test Windows 26H2/macOS 27.2, réseau et EC réels absents. Ces gaps sont des statuts, pas des succès implicites.

## P4 — G-03 : persistance et récupération (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. Le protocole est documenté et testé sur les points de crash et la concurrence.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Protocole et points de crash | `docs/aak/g03/AAK_G03_Persistance_v1.md` | C0–C6, séquence intent→commit→slot, limites |
| Verrou d'écriture | `crates/aak-adapters-sim/src/volume_store_and_key.rs` | `fs2` verrou exclusif, libéré au drop |
| Crashs | `crates/aak-adapters-sim/tests/g03_crash_points.rs` | intent sans commit, commit sans slot, snapshot orphelin |
| Concurrence | `crates/aak-adapters-sim/tests/g03_concurrency.rs` | second adaptateur refusé, reprise après drop |
| Snapshot/payload | `latest_snapshot_requires_payload.rs`, `snapshot_unknown_payload_preserved.rs` | payload conservé/refusé |

Limites : SHA-256 non clé (OD-1), pas de qualification matérielle de coupure (Q-019), verrou consultatif non sécurité, `Backup B` distincte.

## P5 — G-04 : crypto interne/matériel (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. OD-1 tranché : software d'abord, matériel spécifié.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Décision et modèle de menace | `docs/aak/g04/AAK_G04_Crypto_v1.md` | OD-1, primitives, perte de A, limites |
| Profil logiciel exposé | `crates/aak-adapters-sim/src/auth_and_secrets.rs` | `SOFTWARE_KEYSTORE_ONLY`, matériel `SND`, attestation `NOT_CLAIMED` |
| Vérificateur Argon2id | `g04_verifier_integrity.rs` | record 156 octets, code brut absent, tamper détecté |
| Récupération | G-04 §4 | dernier état confirmé sur A ; perte = nouvelle mission |

Limites : SHA-256 non clé (OD-1), pas de secure element/TPM/jeton, pas d'attestation, pas de qualification side-channel/FIPS, signature d'export en E4.

## P6 — G-05 : budget de finalisation (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. Aucune troncature silencieuse.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Politique budget/réservations | `docs/aak/g05/AAK_G05_Budget_v1.md` | R=2 Gio, W=2S+256 Mio, 70/90 %, destination +64 Mio |
| Calculateur pur | `crates/aak-core/src/budget.rs` | checked arithmetic, `BudgetError`, gate, réservation atomique |
| Tests | `crates/aak-core/tests/g05_size_accounting.rs` | bornes inclusives, destination, anti-troncature |
| Intégration future | E4/E6/collecteurs | S/C à instancier (OD-3), réservation journalisée |

Limites : `S`/`C` non instanciés sur build de référence, réservation logique non sécurité, budget mémoire backend non mesuré.

## P7 — G-06 : rétention et exception recette (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. Politique calculée, purge simulée.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Politique de rétention | `docs/aak/g06/AAK_G06_Retention_v1.md` | 12 mois validation / dernière activité, exception OD-10 |
| Calculateur pur | `crates/aak-core/src/retention.rs` | calendrier, `RetentionAction`, `PurgePlan` simulé |
| Durée non validée | `retention_12_months_last_activity.rs` | 29 février, échéance exacte, validation vs activité |
| Exception recette | `recette_exception.rs` | produit non validé uniquement, purge expérimentation |

Limites : aucune suppression réelle, aucune promesse d'effacement absolu ; l'exception de recette impose une revue manuelle, sans nouvelle échéance inventée.

## P8 — G-07 : matrice de traçabilité (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. Toutes les exigences ont un lien documentation/code/test.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Matrice humaine | `docs/aak/g07/AAK_G07_Tracabilite_v1.md` | 161 exigences, familles Q/OD/V/A/1A/G/AP/P/H/R |
| Matrice machine | `docs/aak/g07/traceability.toml` | liens docs/code/tests et statuts |
| Générateur | `scripts/generate-g07.py` | régénération après chaque phase |
| Validation | `crates/aak-core/tests/g07_requirement_links.rs` | liens existants, unicité, statuts, 50 contrôles |

Statuts : 69 `IMPLEMENTED`, 62 `PARTIAL`, 17 `DECIDED`, 13 `DEFERRED`, 0 `OPEN`. Les statuts `PARTIAL`/`DEFERRED`/`OPEN` ne sont pas des succès.

## P9 — Acceptance production (remplace G-08, 28 novembre 2026)

Statut: `[ ]` préparé. G-08 est retiré ; l'acceptance production est définie dans
`docs/ACCEPTANCE-PRODUCTION.md`. L'exécution reste bloquée par la compatibilité Windows 26H2
du Dell Pro Tower QCT1250 (`NOT_VERIFIED`), l'environnement d'acceptance Windows et les
certificats/SBOM de release.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Plan production | `docs/PRODUCTION-PLAN.md` | PR0 → PR8, décisions et gates |
| Périmètre | `docs/PRODUCTION-SCOPE.md` | builds, statuts, non-goals |
| Acceptance | `docs/ACCEPTANCE-PRODUCTION.md` | matrices H/R/EC, arithmétique 70 %, No-Go |
| Décisions | `docs/DECISIONS.md` | H-01 à H-15, EP-1–EP-5 |
| Gate | `scripts/check-production.sh` | squelette `--dry-run` ; `check-all` reste actif |
| Validation | `crates/aak-collectors-real/tests/acceptance_production.rs` | contrôles, seuil, retrait G-08 |

Bloquants avant exécution : Windows 26H2 `26300.9974` non vérifié, machine réelle jetable EC,
VLAN R20 ou réserve signée, certificats Apple/Windows et SBOM CycloneDX.

## P10 — D4 : règles versionnées au runtime (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. Le moteur consomme G-01, plus aucun littéral métier.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Catalogue runtime | `crates/aak-core/src/rules_runtime.rs` | `RuleCatalog`, index O(1), mapping 50 contrôles |
| Chargement/hash | `crates/aak-core/src/rules_registry.rs` | `verify_and_parse`, manifest + SHA-256 |
| Branchement moteur | `crates/aak-adapters-sim/src/sim_ports_and_alfred.rs` | `DeterministicCatalogRulesAdapter` → `RuleCatalog` |
| IDs de règle | `rules/v1/g01.toml` | `rule_id` 101–126 / 201–224, version 1 |
| Tests | `rules_hash.rs`, `rules_registry.rs` | hash, tamper, catalogue, priorités |
| Littéraux | `scripts/rule_literals_clean.sh` | aucun ID métier hors `rules/v1` |

Les contrôles `INFORMATIVE` comptent comme couverts si l'observation est exploitable (Valid/Partial), sans constat défavorable. Les `POLICY_UNRESOLVED` restent non couverts. Les priorités P1–P4 viennent de G-01, pas d'une formule.

## P11 — D2/D3 : plans et contrôles réseau (10 novembre 2026)

Statut: `[x]` réalisé et vérifié au niveau plans/garde-fous et catalogue ; capture réseau réelle non livrée.

| Livrable | Fichiers | Preuve |
|---|---|---|
| ScopeGuard | `crates/aak-core/src/stage6_network.rs` | privé, autorisé, non ambigu, scope courant |
| Plan de découverte | même fichier | non vide + approuvé ; NET07 strictement passif |
| Plan de contrôles | même fichier | 24 contrôles, R20 séparé |
| Intégration orchestrateur | `src-tauri/src/orchestrator/mod.rs` | découverte approuvée, 23 contrôles, R20 non exécuté |
| Statut doublure | `crates/aak-adapters-sim/src/sim_ports_and_alfred.rs` | `SIMULATED_TEST_ONLY` |
| Tests | `scope_guard_*`, `net07_zero_packets`, `discovery_plan_approval`, `r20_separate_approval`, `auto_attach_*`, `ambiguous_candidate_human`, `display_name_unique` | gardes, plans, R20, auto-rattachement, NOM-PC-V1 |

Limite : aucun adaptateur de capture réseau réelle ; G-08 `C-NETWORK` reste `TO_RUN`.

## P12 — E3 : rapport réel (10 novembre 2026)

Statut: `[x]` réalisé et vérifié. Candidat lié au ruleset et à la couverture, non validable sous 70 %.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Candidat canonique | `crates/aak-core/src/report.rs` | règles, findings, réserves, décisions, digest |
| Digest ruleset | `ReportCandidate::digest` | version + SHA-256 G-01 inclus |
| Couverture gelée | `Stage8Context` + orchestrateur | soumission/validation refusées si couverture ou ruleset change |
| Rapport sous seuil | `report_blocked_below_70.rs` | `ProgressOnly`, aucune soumission |
| Ruleset lié | `candidate_ruleset_digest.rs` | version/digest modifiés ⇒ digest différent |
| Couverture recalculée | `coverage_recomputed.rs` | `CandidateCoverageChanged` |

Notes : les décisions humaines (`ReportDecision`) restent vides jusqu'à E2 ; les réserves R20/H02 sont explicites ; H23 est hors produit. L'UI affiche déjà le digest candidat et la couverture.

## P13 — E4a : cœur export T1–T7 (10 novembre 2026)

Statut: `[x]` cœur bibliothèque livré et testé ; intégration Stage8/Tauri en E4b.

| Livrable | Fichiers | Preuve |
|---|---|---|
| Crate export | `crates/aak-export/src/lib.rs` | manifeste T1–T7, signature TEST, chiffrement TEST, lecteur |
| Manifeste | même crate | catégories fermées, hashes/tailles, digest |
| Signature TEST | même crate | Ed25519 `AAK-ED25519-SHA256-TEST-V1` |
| Remise chiffrée | même crate | profil TEST historique ; E4/P21 utilise `PK-X25519-V1`, aucun clair |
| Lecteur T1.1 | même crate | axes séparés, refus code auditeur/portable/OS non qualifié |
| Tests | `crates/aak-export/tests/export_pipeline.rs` | 11 tests de pipeline |

Non livré en E4a : branchement Stage8, PDF complet, lecteur UI, remise réelle, X25519/age.

## P14 — E4b : intégration export Stage8

Statut: `[x]` réalisé et vérifié. Le paquet E4a est branché dans `stage8_publish` en `TEST` : PDF statique, manifeste, signature, chiffrement, écriture/relecture, plan/aperçu/publication liés.

Limite : le lecteur T1.1 UI, la remise réelle et les E2E restent E4c.

## P15 — E4c : lecteur UI et remise TEST locale

Statut: `[x]` réalisé et vérifié en `TEST` local. Lecteur T1.1 dans l'UI, commandes Tauri `verify_export_axes`/`deliver_export_package`, copie locale vers `export_delivery/` avec relecture, test E2E nominal et test UI mock.

Limites à la date P15 : remise locale TEST, pas de destinataire externe réel, PDF minimal. Levées par P21 pour X25519/age et le PDF complet ; le reçu et la qualification production restent absents.

## P16 — H10–H26 : collecteurs réels (11 novembre 2026)

Statut: `[x]` réalisé et vérifié sur l'hôte macOS de développement. Modules `m04..m08` : H10, H12–H22, H24 et H25 réels (H15/H19/H20/H21 selon l’OS) (`IMPLEMENTED_UNTESTED`), parsers stricts, budgets et annulation. H11 reste `SPECIFIED_NOT_DELIVERED` ; H23 est hors produit ; H26 est livré en P17 comme `Declared` ; H15/H19/H21 sont `N/A` sur macOS ; H20 macOS est `UNAVAILABLE(1120)`.

Routage : V1 limitée (`TEST`) conserve H01–H09 réels et H10–H26 simulés ; V1 complète (`PRODUCTION`) utilise H10–H26 réels ou leur statut déclaré, jamais une simulation.

Vérification : 269 tests Rust (dont `g02_host_m04_m08.rs` et collecteurs réels macOS), 89 tests Vitest, `fmt`/`clippy`/`doc`/scan secrets/rule-literals verts.

Limites : aucun test macOS 27.2 / Windows 11 26H2. Avant P17, la couverture réelle macOS est 16/22 (69,6 %) ; après P17 (H26, OD-14), elle passe à 17/22 (73,9 %). H02/H03/H09/H11/H20 restent des réserves visibles ; H23 est hors produit ; aucun seuil n'est abaissé.

## P17 — H26 : déclaration attribuée (11 novembre 2026)

Statut: `[x]` réalisé et vérifié. Schéma OD-14 : `asset_id`, `backup_ref`, `test_date_utc`, `operator`, `evidence_ref` optionnel, `result`, `scope`. La déclaration est validée, attribuée à l'auditeur, stockée sur `Clé A` avec SHA-256 et relecture, restaurée depuis le snapshot, et exposée dans l'UI avant la baseline. H26 reste `DECLARATIF_SANS_VERDICT` : aucune restauration n'est lancée et aucun verdict de conformité n'est produit.

Le statut `CapabilitySupport::Declared` et `ArtifactKind::Declaration` sont ajoutés ; `record_baseline_control` couvre H26 si la déclaration est structurellement valide et attribuée. En `TEST`, H26 garde la doublure identifiée et la déclaration n'est pas comptée dans la couverture.

Vérification : 278 tests Rust, 91 tests Vitest, `fmt`/`clippy`/`doc`/scan/rule-literals verts. Effet de couverture macOS : cible 16/22 avant P17, 17/22 (73,9 %) lorsque la déclaration est présente ; non mesuré sur macOS 27.2/Windows 26H2, et baseline PRODUCTION suspendue à l'horloge authentifiée Q-012. Aucune autre réserve H n'est rouverte.

## P18 — E5 : cycle complet du secret (12 novembre 2026)

Statut: `[x]` réalisé et vérifié en `TEST`. `SecretLifecycle` dans `Stage8Context` : 60 s par révélation, 600 s après publication, 4200 s depuis création, 600 s d'inactivité, fin explicite sur fermeture, retrait de `Clé A`, verrou, changement de rôle et redémarrage. Le masquage à 60 s ne détruit plus le buffer ; seule la fin de session le détruit. Tests de bornes, de redémarrage et de non-sérialisation.

Limites : la sémantique exacte de l'inactivité reste un paramètre de politique ; le défaut conservateur est qu'une révélation explicite compte comme activité et ne prolonge jamais la fenêtre de 60 s. Acceptance production suspendue à Q-012 et à l'acceptance.

## P19 — E6 : Backup B réelle limitée TEST (12 novembre 2026)

Statut: `[x]` réalisé et vérifié en `TEST`. `BackupManifest` v1, package `AAKB1` déterministe, écriture sur `Clé B`, relecture SHA-256, exclusion des secrets, `protection_status = NONE_DECLARED`, `point_b_status = DEFERRED`, `restore_check = READBACK_RECONSTRUCTED`. Mode opt-in `backupBRealTest` ; la V1 limitée conserve `SIMULATED` par défaut.

Limites : la restauration réelle reste G-08 `C-BACKUP` ; point B différé ; aucune qualification macOS 27.2/Windows 26H2 ; mode réel interdit en `PRODUCTION`.

Vérification : 284 tests Rust, 91 tests Vitest, `fmt`/`clippy`/`doc`/scan/rule-literals verts.

## P20 — E2 : décisions et plan d'action (12 novembre 2026)

Statut: `[x]` réalisé et vérifié en `TEST`. ``ActionRecord` (type, mode, statut, constats liés, justifications séparées proposition/décision, confirmation), garde constat existant, confirmation explicite, refus/report avec justification, acceptation de risque réservée au dirigeant avec **re-vérification fraîche du code dirigeant**, `EC` refusée sans adaptateur qualifié, plan figé après soumission, re-validation des actions restaurées et snapshot schéma 2. Le digest du candidat passe à `AAKREPORT3` et inclut le plan trié.

UI : sélection d'un constat, ajout d'une action, confirmation/refus/report, statuts visibles. Actions restaurées depuis le snapshot.

Vérification : 297 tests Rust, 93 tests Vitest, `fmt`/`clippy`/`doc`/scan/rule-literals verts.

Limites : aucune exécution `EC` réelle (E1 requis) ; pas de suivi post-audit (étape 9 hors V1) ; qualification macOS 27.2 / Windows 26H2 absente.

## P21 — E4 : age/X25519, PDF complet et lecteur (12 novembre 2026)

Statut: `[x]` réalisé et vérifié en `TEST`. Profils age v1 `PK-X25519-V1` et `SECRET-SCRYPT-V1` (scrypt N=2^18, r=8, p=1, secret 32 octets base64url 43 caractères), PDF 1.7 statique multi-page avec sections et empreinte SHA-256 du JSON, signature Ed25519 TEST liée au manifeste, lecteur T1.1 à axes séparés. Stage8 utilise X25519 en TEST ; la remise copie le PDF, le ciphertext, la signature et le descripteur.

Vérification : 300 tests Rust, 93 tests Vitest, `fmt`/`clippy`/`doc`/scan/rule-literals verts ; tests `aak-export` (manifeste, age X25519/scrypt, PDF complet, redaction, lecteur) et E2E nominal.

Limites : destinataire externe réel/T3 et reçu d'ouverture distante absents ; `SECRET-SCRYPT-V1` non branché au cycle de remise E5 ; signature/chiffrement non qualifiés production ; OS/build du lecteur non qualifiés.

## P22 — i18n FR/EN + AL-1 EN + AL-2 (12 novembre 2026)

Statut: `[x]` réalisé et vérifié en `TEST`. Sélecteur de langue FR/EN, dictionnaire runtime avec restauration DOM, messages backend connus traduits, Alfred déterministe bilingue (`summary_fr`/`summary_en`, limites FR/EN) sur toutes les sections et les trois modes, aide critique bilingue. Tests AL-2 : inconnus refusés, aucune autorisation d'exécution, source sans shell/réseau/secret.

Vérification : 304 tests Rust, 97 tests Vitest, `fmt`/`clippy`/`doc`/scan/rule-literals verts.

Limites : dictionnaire runtime FR→EN, fallback français visible pour un texte dynamique non répertorié ; IA locale AL-3/AL-4 non livrée ; livrables toujours en français (OD-13).

## P23 — F2 : matrice d'incidents (13 novembre 2026)

Statut: `[x]` réalisé et vérifié par tests. 13 incidents documentés (retrait A, UNKNOWN, 3 échecs, 10 min, 72 h, export interrompu, Backup B échouée/inconnue, réseau refusé, élévation refusée, secret hors bornes, H26 invalide, IA indisponible) avec état attendu, non-rejeu et réconciliation. Test `f2_incident_matrix` et refus des incidents de laboratoire en `PRODUCTION`.

Limites : incidents réseau/EC réels simulés ; pannes physiques non qualifiées ; IA non livrée.

## P24 — F3 : bilan de faisabilité (13 novembre 2026)

Statut: `[x]` réalisé. `docs/aak/f3/AAK_F3_Bilan_v1.md` et `reports/v1/acceptance/F3-bilan.md` classent chaque fonction (implémentée non testée, simulée, bloquée, indisponible), listent les réserves et concluent que la V1 complète n'est pas réceptionnable. `scripts/check-capabilities.sh` vérifie les 136 entrées et l'absence d'`AVAILABLE_VERIFIED` sans preuve.

Vérification : 306 tests Rust, 97 tests Vitest, `fmt`/`clippy`/`doc`/scan/rule-literals/check-capabilities verts.

## P25 — E7 : checklist de clôture et `ClosureRecord` (13 novembre 2026)

Statut: `[x]` réalisé. `ClosureRecord` versionné (schéma 1), gates `DEMO`/`COMPLETE`, codes de réserve 801–808, écriture fsync/relecture sur `Clé A`, relecture obligatoire à la réouverture d'une mission close (`CLOSURE_RECORD_MISSING` sinon). La clôture `COMPLETE` est pré-vérifiée avant `Backup B` et refuse toute gate différée. Plan de suppression documenté séparément.

Vérification : tests `closure_checklist_is_explicit_and_demo_closure_persists_a_record`, `complete_closure_is_refused_before_backup_when_a_gate_is_deferred`, `reopened_closed_mission_requires_a_valid_closure_record`, `demo_accepts_deferred_gates_and_complete_refuses_them`, `duplicate_gates_are_refused`. Baseline : 311 tests Rust, 97 tests Vitest, `fmt`/`clippy`/`doc`/scan/rule-literals/check-capabilities verts.

Limites : F1 et G-08 non exécutés ; rétention réelle fournie par `POLICY` ; aucune signature cryptographique externe ; aucune suppression exécutée.

## P26 — T3 : signature, confiance et destinataire (13 novembre 2026)

Statut: `[~]` partiel. `trust.rs` fournit `SigningAuthority`, `SigningIdentity`, `TrustAnchor`, `TrustStore`, `RecipientIdentity`, expiration 12 mois calendaires, horizon 168 h, anti-rollback, révocation et refus de repli logiciel en production. Stage8 signe via le port T3, `manifest.sig.json` et `descriptor.json` portent les identités, le lecteur expose les axes séparés. T3-HW (composant sécurisé, attestation organisationnelle) reste bloqué par OD-1.

Vérification : tests `trust::tests::*`, `t3_identity_bound_package_exposes_separate_trust_axes_and_recipient_binding`, `delivery_refuses_an_unbound_recipient`.

Limites : aucun adaptateur matériel, aucune attestation organisationnelle, import d’ancrage non exposé en UI.

## P27 — Clôture définitive V1 limitée avec réserves (13 novembre 2026)

Statut: `[x]` clôturée avec réserves ciblées. Baseline 247 fichiers SHA-256, vérification complète verte, 407 tests Rust, 103 tests Vitest, dossier `CLOTURE-V1-LIMITEE.md`, périmètre et runbook. Vérification des 74 questions : 67 confirmées, 6 partielles, 1 reportée. Les corrections internes R-05, C-05, V-E2 et V-G1/G2/G3 sont intégrées ; les 6 réserves externes (OD-1/OD-2/OD-3/OD-4) sont acceptées.

Limites : T3-HW, builds et topologie réseau restent ouverts ; H02 non qualifié ; H23 hors produit ; suppression réelle non exécutée.

## P28 — Alignement macOS 27.2 (16 novembre 2026)

Statut: `[x]` réalisé. OD-15 remplace macOS 15 par macOS 27.2 (26B123) sur Mac15,6 comme référence V1 ; macOS 15/26 et Windows 25H2 restent au catalogue commercial. OD-3 fixe le Mac15,6, le Dell Pro Tower QCT1250 et le build Windows 26300.9974 ; la compatibilité 26H2 du QCT1250 reste `NOT_VERIFIED` selon la matrice Dell du 7 octobre 2026 (24H2/25H2 seulement). OD-4 est configurée en `PLANNED` (LAN isolé, ER605, TL-SG108E, NAS Synology, 4 imprimantes, Clonezilla/Time Machine). Capacités, manifeste, G-08, G-07 et documents de clôture sont alignés.

Vérification : `cargo test -p aak-core --test g07_requirement_links`, `cargo test -p aak-collectors-real --test acceptance_production`, `scripts/check-capabilities.sh`.

Limites : campagne Windows 26H2 bloquée jusqu’à confirmation Dell ou test d’installation ; G-08 non exécuté.

## P29 — Préparation des entrées restantes et gabarits d'acceptance (16 novembre 2026)

Statut: `[x]` réalisé. `od1-key-profile.toml` fixe `SOFTWARE_KEYSTORE_ONLY` avec attestation non revendiquée. `retention.toml` conserve la rétention V1 limitée (`SIMULATED`) jusqu'à PR3. `od2-support.toml` fixe la table minimale sans CVE. Les gabarits d'acceptance sont remplacés par `docs/ACCEPTANCE-PRODUCTION.md` (PR0, 28 novembre 2026).

Vérification : `scripts/check-v1-complete-inputs.sh` (legacy V1 limitée), `cargo test -p aak-core --test g07_requirement_links`, `cargo test -p aak-collectors-real --test acceptance_production`.

Limites : OD-2 est couvert par la table minimale ; OD-3 et OD-4 restent bloqués par le test 26H2 et l’installation du labo.

## P30 — Support OS minimal et CVE hors produit (17 novembre 2026)

Statut: `[x]` réalisé. `aak-core::support` porte la table minimale Windows/macOS, le collecteur H02, `SUPPORT_ENDED_NO_UPGRADE_PATH` P1, et l’exclusion permanente H23/R-17 `OUT_OF_SCOPE_PRODUCT` (OD-17). Aucune base CVE, aucun matching, aucune revendication CVE.

Vérification : `cargo test -p aak-core --lib support::tests`, `cargo test -p aak-core --lib h02_support_codes`, `cargo test -p aak-collectors-real support_check`, `cargo test -p aak-core --test g01_every_control_has_rule_or_na`.

Limites : H02 non qualifié sur les builds cibles ; H23/R-17 jamais implémentés.

## P31 — M01 H04-A : implémentation (décision OD-16, à venir)

Statut: `[x]` réalisé. Helper H04-A, parseurs Windows/macOS, budget 120 s/1 Mio, event Tauri, projection, UI et tests fixtures sont livrés. L’hôte peut être connecté pour H04-A ; la clé reste hors ligne ; le cœur AAK reste network-denied.

Limites : aucune commande live exécutée ; dépend de la source Microsoft Update/WSUS ou Apple Software Update ; G-08 à exécuter.

## P32 — Adaptateurs réseau et EC réels, première tranche (18 novembre 2026)

Statut: `[~]` partiel. `RealNetworkAdapter` implémente le contexte local et `NET00`–`NET08` (NET07 macOS), `R01`, `R03`–`R13`, `R15`, `R16`, `R24` ; `R02`, `R14`, `R18`–`R23` restent `UNAVAILABLE`. `RealRemediationAdapter` fournit les plans de commandes `REM01/02/04/06` et refuse toute exécution non qualifiée. Aucun test live.

Vérification : `cargo test -p aak-collectors-real --lib network_real`, `cargo test -p aak-collectors-real --lib remediation_real`.

Limites : `R02`, `R10`, `R14`, `R18`–`R23` restent à implémenter ; exécution EC non qualifiée ; aucun test live.

## P33 — Couverture réseau restante et exécution EC réelle (18 novembre 2026)

Statut: `[x]` réalisé, non qualifié.

Réseau : `R10` (TCP 9100 + HTTP d’administration), `R14` (écoute SSDP strictement passive), `R18`
(classification probable par port, confiance faible), `R19` (`UNKNOWN` sans inventaire déclaré),
`R20` (LLMNR sur nom aléatoire), `R21` (requête DNS de test, `UNKNOWN` sans référentiel), `R22`
(test TCP source→cible, `UNKNOWN` sans politique). `R20`/`R21`/`R22` exigent un
`NetworkProbeApproval` lié à la version de périmètre et ne sont accessibles que par
`execute_network_control_approved_on`.

EC : `ec_exec` fournit le contrat de relecture JSON, l’encodage `-EncodedCommand` et l’enveloppe
d’élévation bornée. `RealRemediationAdapter` exécute `REM01/02/04/06` sous
`EcExecutionProfile::LabUnqualified` (`TEST` seulement), avec lecture pré-état, comparaison de
digest, écriture élevée pour une seule opération, relecture indépendante et preuve
`AAK-EC-EVIDENCE-V1`. `REM03`/`REM05` restent `UNAVAILABLE` : le corpus interdit de déclarer une
commande générique non qualifiée.

Vérification : `cargo test -p aak-collectors-real --lib`, `cargo clippy --workspace --all-targets -- -D warnings`.

Limites : aucun test live réseau ou EC ; `R02`, `R23`, `R17` restent `UNAVAILABLE` ; `R20` ne couvre
que LLMNR ; `R21`/`R22` ne produisent aucun verdict ; les adaptateurs réels ne sont pas branchés
dans l’orchestrateur Tauri.

## P34 — OD-18, arbitrages V1 complète et contrats manquants (19 novembre 2026)

Statut: `[x]` réalisé.

Phase 0 : **OD-18** fige macOS **27.2.1 (26B131)**. Le registre v2.6 consigne les arbitrages OD-19 à OD-24 (`R02` `POLICY_UNRESOLVED`, `R23` `UNAVAILABLE`, `REM03`/`REM05` `MANUAL_ONLY`, IA locale hors V1, retour arrière EC requis, harnais F1) et donne une disposition finale aux 7 points ouverts de la V1 limitée. Note de cadrage v1.6, gabarits G-08, questionnaire, `od3-builds.toml`, `CONTEXT.md` et `DESIGN.md` sont alignés ; la clôture V1 limitée porte un erratum daté.

Phase 1 : `RemediationPort::read_pre_state` et `rollback_ec_remediation` ; retour arrière `REM01/02/04/06` par commande inverse et relecture comparée au pré-état ; `NetworkEvidence` et `execute_network_control_evidence_on` pour la preuve brute ; parseurs `parse_arp_neighbors`, `parse_windows_neighbor_entries`, `parse_mac_address` ; CIDR déclarés bornés dans `Stage5State` et le snapshot.

Vérification : `cargo test --workspace` (374), `cargo clippy --workspace --all-targets -- -D warnings`.

Limites : aucun test live ; adaptateurs réels toujours non branchés dans l'orchestrateur ; `C-EC` devra couvrir le retour arrière.

## P35 — Mode réseau explicite dans l'orchestrateur (19 novembre 2026)

Statut: `[~]` partiel.

`NetworkMode { Simulated, Real }` est porté par `MissionConfig`, `MissionConfigDto` (`networkMode`, défaut `SIMULATED`) et le formulaire de mission. Le backend réel est refusé hors `TEST` (`NETWORK_REAL_REQUIRES_TEST`). `RealNetworkAdapter` expose `read_neighbors` (cache ARP/voisinage en IP+MAC explicites) et `catalogue_port`.

Vérification : `cargo test -p aak-tauri --lib network_mode`, `cargo test -p aak-collectors-real --lib network_real`, Vitest 99.

Limites : le mode `Real` ne pilote pas encore l'étape 6. Une passe par voisin serait non bornée (20 contrôles × N voisins × 5 s) ; la suite exige une **liste de cibles choisie par l'opérateur** et une persistance de preuve réseau avant toute exécution réelle.

## P36 — Liste de cibles déclarée et passe réseau bornée (19 novembre 2026)

Statut: `[x]` modèle et contrat ; import UI et exécution réelle à suivre.

`aak-core::target_list` fournit `TargetList`, `TargetEntry`, `TargetSource`, `ExpectedOs`, `parse_target_list` et `digest`. Le format TOML est borné (128 actifs, 256 Kio), validé contre les CIDR déclarés, et refuse chaque entrée avec un code stable et son index. `parse_mac_address` est déplacé dans `aak-ports`. OD-25 et OD-26 sont consignées au registre v2.7 ; le contrat est documenté dans `docs/aak/network/AAK_Liste_Cibles_v1.md`.

Vérification : `cargo test -p aak-core --test target_list_contract`.

Limites : aucun import depuis l'interface, aucune persistance snapshot, aucune exécution réelle ; `R19` reste `UNKNOWN` tant que la fusion déclaré/observé n'est pas câblée.

## P37 — Import de la liste de cibles et persistance (19 novembre 2026)

Statut: `[x]` réalisé.

L’événement `Stage6ImportTargets` importe le fichier TOML sous contrôle de l’auditeur authentifié, en phase réseau uniquement, avant tout démarrage. Le fichier est borné (256 Kio), doit être UTF-8, et chaque adresse doit appartenir à un CIDR déclaré au D03 ; sans CIDR déclaré, l’import est refusé (`TARGET_LIST_NO_DECLARED_SCOPE`). La liste acceptée est conservée telle quelle en cas d’import refusé.

La liste et le SHA-256 du fichier sont persistés dans le snapshot (`targetList`, `targetFileDigest`), restaurés à la réouverture, et exposés par `networkTargets` / `targetListDigest`. L’interface propose un champ de chemin et un bouton d’import dans l’étape 6.

Vérification : `cargo test -p aak-tauri --lib declared_targets`, `cargo test -p aak-tauri --lib snapshot::tests`, Vitest 99.

Limites : aucune exécution réelle, aucun affichage détaillé des cibles, `R19` toujours `UNKNOWN`.

## P38 — Voisins observés, confirmation et R19 (19 novembre 2026)

Statut: `[x]` réalisé.

`Stage6ObserveTargets` lit le cache ARP/voisinage en mode `Real` uniquement, filtre les adresses hors périmètre, conserve les confirmations existantes et expose les lignes `R19`. `Stage6ConfirmTargets` ajoute une cible seulement pour une adresse réellement observée ; une adresse inconnue est refusée (`TARGET_NOT_OBSERVED`) et une observation non confirmée reste `TO_IDENTIFY`.

Statuts `R19` : `CONFIRMED` (déclaré + observé, MAC concordante), `CONFLICT` (MAC divergente), `TO_QUALIFY` (déclaré non observé, ou déclaré sans MAC), `OBSERVED_CONFIRMED` (ajouté par confirmation), `TO_IDENTIFY` (observé non confirmé). Une observation ne crée jamais une inclusion.

Persistance : `observed_peers` dans le snapshot, restauré à la réouverture.

Vérification : `cargo test -p aak-core --test target_list_contract`, `cargo test -p aak-tauri --lib observed_peers`.

Limites : `R19` n’est pas encore produit comme `ControlRecord` ni preuve persistée ; l’observation réelle n’est exercée qu’en mode `Real` sur la machine.

## P39 — Exécution réseau réelle bornée (19 novembre 2026)

Statut: `[~]` partiel — exécution réelle non testée en laboratoire.

`persist_network_evidence` écrit les preuves réseau dans un espace de noms distinct (`0x80 | index du contrôle`), sans collision avec les contrôles hôte. En mode `Real`, `Stage6RunNetwork` construit une file déterministe `(cible confirmée × contrôle à port catalogue)`, traite au plus 16 couples par appel, applique l’échéance de 10 minutes (OD-26) et ne rejoue jamais un couple déjà traité. `Stage6CloseNetworkPartial` clôture la phase avec la réserve `NETWORK_COVERAGE_PARTIAL`.

Les masques `r_applicable_mask` et `r_covered_mask` sont alimentés par cible ; le rapport réseau porte passes, couples traités, total, indicateur partiel et origine `REAL`.

Vérification : `cargo test -p aak-tauri --lib partial_network_close`, `real_network_run`, `network_evidence_uses`.

Limites : aucun test live ; seuls les contrôles à port catalogue sont exécutés (`R01`, `R04`–`R12`, `R10`) ; `R03`, `R13`, `R15` et `R16` exigent un port ou protocole déclaré et restent hors passe ; `R19` n’est pas encore un constat persisté.

## P40 — R19 complet : exclusion, conflits, preuve et couverture (19 novembre 2026)

Statut: `[x]` implémenté, non qualifié.

`R19` produit désormais les quatre classements du corpus, dont `exclu`. L’exclusion est un acte explicite (`Stage6ExcludeTargets`) qui ne supprime aucune preuve et retire l’actif de l’exécution. Un conflit MAC ne peut être levé que par `Stage6ResolveMacConflict` : adopter la MAC observée, ou exclure ; il n’existe pas de résolution silencieuse.

Chaque cible produit une preuve `AAK-R19-V1` persistée via `persist_network_evidence` (contrôle `R19`), et les masques `r_applicable_mask` / `r_covered_mask` sont renseignés. Le rapport réseau porte les comptes par classement et la réserve `R19_CACHE_PARTIAL` quand aucun voisin n’a été observé alors que des cibles existent. `R19` reste `INFORMATIF_UNIQUEMENT`, priorité `P3`, sans verdict.

Vérification : `cargo test -p aak-core --test target_list_contract`, `cargo test -p aak-tauri --lib exclusion_and_conflict`.

Limites : la preuve est un artefact par actif + couverture, pas un `ControlRecord` hôte (ce type ne peut pas porter un contrôle réseau) ; aucun test live ; la qualification reste `C-NETWORK`.

## P41 — Interface bilingue complète et empaquetage (19 novembre 2026)

Statut: `[x]` réalisé.

Les 65 affectations de texte du cockpit passent par `t()` et le dictionnaire FR/EN est complété (55 entrées ajoutées, 262 au total). Trois tests verrouillent la parité : valeur anglaise non vide pour chaque message, aucune affectation `textContent` brute, traduction effective des chaînes extraites.

L'empaquetage est activé : `bundle.active = true`, icônes `icns`/`ico`/PNG générées depuis la source disponible, CSP conservée. `scripts/verify-package.sh` vérifie la configuration, les icônes et l'absence de fichiers de secrets. La procédure est documentée dans `docs/aak/packaging/AAK_Packaging_v1.md`.

Vérification : `npm test --prefix src-ui` (102), `./scripts/verify-package.sh` → `packaging=OK`.

Limites : icône source 128 px interpolée, aucune signature ni notarisation, aucun paquet produit ni installé sur Windows.

## P42 — Harnais de rejeu F1 (19 novembre 2026)

Statut: `[~]` squelette livré ; gate F1 non satisfaite.

`src-tauri/src/f1_replay.rs` rejoue le parcours 3 → 8 par les mêmes `UiEvent` que l’interface : activation, S01–S07, D01–D07, plan réseau, réseau, baseline, rapport, validation dirigeant, clôture. Le mode `Real` exige un fichier de cibles TOML (OD-25) et clôture partiellement si la passe atteint la pause de 10 minutes. Le harnais refuse `PRODUCTION`, vérifie chaque phase et produit une trace JSON `AAK-F1-REPLAY-V1` sans secret.

Vérification : `cargo test -p aak-tauri --lib f1_replay` (2 tests).

Limites : le squelette ne remplace pas la gate F1 ; celle-ci exige un rejeu réel sur macOS 27.2.1 et Windows 26H2 avec réseau et EC réels, plus la passe UI macOS documentée.

## P43 — i18n résiduel et services déclarés (19 novembre 2026)

Statut: `[x]` réalisé.

I1 : l’écran de création de mission est traduit après injection (`translateDocument`) et les libellés de terminal passent par `t()`. Le test de non-régression refuse désormais toute chaîne française dans `innerHTML`, entre guillemets comme entre accents graves. Vitest : 103 tests.

I2 : `ServiceKind` (liste fermée, OD-27) est ajouté à `TargetEntry`, au schéma TOML, au digest et au snapshot. `service_controls` mappe chaque service vers ses contrôles et son port (standard, ou premier port déclaré pour `http`/`https`). La file de passe utilise les services déclarés, sinon les contrôles à port catalogue. `R03` est retiré de la passe et déclaré `UNAVAILABLE` (`R03_DB_PROTOCOL_ABSENT`, OD-28) au lieu d’être sondé en HTTP.

Vérification : `cargo test -p aak-core --test target_list_contract`, `cargo test -p aak-collectors-real --lib service`, `cargo test -p aak-tauri --lib network_pairs`.

Limites : un seul port par contrôle ; `R23` reste sans backend ; aucun test live.

## P44 — Branchement EC et boucle corrective (19 novembre 2026)

Statut: `[~]` implémenté en laboratoire, non qualifié.

L’étape 7 expose `Stage7ProposeEc`, `Stage7ApproveEc`, `Stage7ExecuteEc` et `Stage7RollbackEc`. La proposition lit le pré-état, l’approbation à usage unique est liée à la cible et au digest, l’exécution évalue les 14 gardes via `is_ec_executable_with_profile` (exception de laboratoire sur `adapter_qualified`, consignée), la relecture indépendante décide du succès, et le retour arrière utilise le brut du pré-état sans jamais compter comme correction. Le backend est la doublure hors Windows, l’adaptateur réel en laboratoire Windows.

Vérification : `cargo test -p aak-tauri --lib ec_proposal`, `cargo test -p aak-tauri --lib ec_refuses`.

Limites : aucune exécution réelle (macOS) ; `REM03`/`REM05` refusées ; pas d’`ActionRecord` de stage 8 (les résultats sont conservés dans `ecOutcomes` et le snapshot) ; qualification `C-EC` à faire.

## P45 — Voie dégradée HOST_ONLY (19 novembre 2026)

Statut: `[x]` réalisé, non qualifié.

`Stage6DeclareHostOnly` permet de poursuivre en audit local quand la phase réseau est bloquée. La politique `OpenHostOnlyFallbackPolicy` doit autoriser la voie ; non résolue en production, elle refuse. Le cœur marque la phase bloquée, vérifie l’enregistrement bloqué, autorise la voie dégradée, route vers l’étape 7 et conserve la réserve de couverture réseau. Aucune inclusion réseau n’est créée.

Vérification : `cargo test -p aak-tauri --lib host_only`.

Limites : aucun test réel de réseau bloqué ; la réserve n’est pas encore reprise dans le rapport final.

## P46 — R19 dans le rapport final (19 novembre 2026)

Statut: `[x]` réalisé.

`R19Summary` porte les six comptes (`confirmé`, `conflit`, `à qualifier`, `confirmé par observation`, `à identifier`, `exclu`) et la réserve `cache_partial`. Il est intégré à `ReportCandidate`, au digest (`AAKREPORT4`) et à une section PDF « Inventaire réseau (R19) ». La section rappelle que `R19` reste informatif (`P3`) et ne produit aucun verdict.

Vérification : `cargo test -p aak-core --test candidate_ruleset_digest`, `cargo test -p aak-core --lib report_digest`.

Limites : aucun verdict de conformité ; la réserve `R19_CACHE_PARTIAL` est informative ; la qualification reste `C-NETWORK`.

## P47 — Manifeste de capacités aligné (19 novembre 2026)

Statut: `[x]` réalisé.

Les statuts du manifeste suivent désormais le code : contrôles réseau réels en `IMPLEMENTED_UNTESTED`, `R02`/`R03`/`R17`/`R23` en `UNAVAILABLE` motivé (`17`, `26`, `25`, `18`), `R01` non applicable sous Windows (`13`), `NET07` indisponible sous Windows (`15`). Les EC sont `IMPLEMENTED_UNTESTED` sous Windows pour `REM01/02/04/06`, `UNAVAILABLE` pour `REM03/REM05`, et `NOT_APPLICABLE_WITH_REASON` sous macOS. Le squelette Rust et le JSON restent strictement identiques.

Vérification : `cargo test -p aak-ports --test capability_manifest_complete`, `./scripts/check-capabilities.sh` → 136 entrées, aucune `AVAILABLE_VERIFIED` sans preuve.

Limites : aucune entrée `TESTED_ON_IDENTIFIED_CONFIG` ; la qualification reste `C-NETWORK` et `C-EC`.

> **Mise à jour F1/F2/F3 (12–13 décembre 2026)** : R01 Windows et NET00/NET01 passent à
> `IMPLEMENTED_UNTESTED` ; H09 macOS rejoint les collecteurs réels ; H11 devient une règle
> metadata-only et R13 une règle TLS avec sonde native Windows. Les statuts ci-dessus
> restent l'instantané du 19 novembre.

## P48 — Hygiène du dépôt, porte de qualité et export (20 novembre 2026)

Statut: `[x]` réalisé.

Le dépôt reçoit `.gitignore`, `rust-toolchain.toml` (1.100.0), `rustfmt.toml`, `clippy.toml`, `.editorconfig`, `LICENSE` propriétaire, `README.md`, `docs/README.md` (index), `Makefile` et `scripts/check-all.sh` qui enchaîne format, clippy, tests Rust, typecheck et tests Vitest, paquet, manifeste de capacités, littéraux de règles, scan de secrets et `cargo audit`.

`cargo audit` a révélé `RUSTSEC-2026-0387` (`crypto-bigint` via `age` → `p256`) : non corrigeable en amont aujourd'hui, chemin `p256` non exercé, risque accepté et documenté dans `SECURITY.md` et `.cargo/audit.toml`. Les avis Linux/GTK et les dépendances non maintenues sont également consignés.

`scripts/export-source.sh` produit un export reproductible avec manifeste SHA-256 et rapport : **280 fichiers, 5,4 Mo**, sans artefact ni chemin personnel.

Vérification : `./scripts/check-all.sh` → `check-all=OK`, `./scripts/export-source.sh`, `cargo metadata` valide dans l'export.

`src-tauri/src/orchestrator.rs` est converti en module `orchestrator/mod.rs` ; le module de tests (2 530 lignes) est extrait dans `orchestrator/tests.rs`, ramenant le fichier principal à 5 297 lignes.

Limites : la décomposition par étages de `orchestrator/mod.rs` (5 297 lignes) et des autres gros fichiers reste à faire ; aucune CI ajoutée (dépendances système Tauri) ; couverture non mesurée.

## P49 — Lot 0 : capacités réelles, garde-fous et hygiène (20 novembre 2026)

Statut: `[x]` réalisé.

`resolve_program` autorise désormais `arp`, `route`, `ping`, `dscacheutil`, `networksetup`, `tcpdump`, `smbutil`, `showmount` et `openssl`, avec chemins absolus. Un test parcourt les sources des collecteurs et échoue si un `run_probe` littéral référence un programme non résoluble ; un second test vérifie la résolution des neuf binaires réseau ; un troisième exécute réellement `arp -an` sur macOS. L'interpolation PowerShell du hostname est bloquée par `is_safe_hostname` (alphanumérique, `-`, `.`).

Hygiène : `.DS_Store`, `__pycache__`, `.ruff_cache` et `dist/` supprimés ; le journal de vérification est assaini (`<repo>` au lieu du chemin personnel) ; l'export sort du dépôt (`$AAK_EXPORT_DIR`, défaut `$HOME/aak-export`).

Vérification : `cargo test -p aak-collectors-real --lib network_real`, `./scripts/verify-v1-limitee.sh` → `verification=OK`, 0 chemin personnel dans le journal.

Limites : le lot 1 (`collector_mode`, test intermittent) reste à faire ; l'export n'a pas encore été régénéré hors dépôt.

## P50 — Lot 1 : mode de collecte et test intermittent (20 novembre 2026)

Statut: `[x]` réalisé.

`CollectorMode { Auto, Simulated, Real }` est ajouté à `MissionConfig` et au DTO (`collectorMode`, défaut `AUTO`) : `Auto` conserve le comportement produit, `Simulated` force les doublures et est refusé en `PRODUCTION` (`COLLECTORS_SIMULATED_IN_PRODUCTION`), `Real` force les collecteurs réels. Les tests d'orchestrateur et le harnais F1 utilisent `Simulated`, ce qui supprime l'exécution de sous-processus réels dans 51 tests et stabilise l'assertion de couverture. Le délai de drainage des pipes passe de 250 ms à 2 s.

Vérification : `cargo test --workspace` (407), `cargo test -p aak-tauri --lib` (92).

Limites : la cause exacte de l'échec intermittent observé n'a pas été reproduite ; la correction supprime le mécanisme le plus probable.

## P51 — Lot 2 : réduction de la surface morte (20 novembre 2026)

Statut: `[~]` partiel.

Supprimés : `src-tauri/src/ipc_commands.rs` (97 lignes, jamais appelé, doublon de `commands.rs`), son module et son bloc de réexport ; `RealNetworkAdapter::catalogue_port` (zéro référence) ; `MountedVolumeAdapter::key_a_dir` (zéro appel).

Restent sept fonctions publiques à référence unique (`is_success`, `secret_reveal_remaining_ms`, `destroy_ephemeral_secret_now`, `render_static_pdf`, `key_id`, `has_entry_for_version`, `for_target`) : suppression différée, car elle exige une extraction de bloc vérifiée.

Vérification : `check-all=OK`, 407 tests Rust.

Limites : les sept fonctions restantes et la déduplication (lot 3) restent à faire.

## P52 — Fin du code mort et première déduplication (20 novembre 2026)

Statut: `[~]` partiel.

Les sept fonctions publiques à référence unique sont supprimées (`is_success`, `secret_reveal_remaining_ms`, `destroy_ephemeral_secret_now`, `render_static_pdf`, `key_id`, `has_entry_for_version`, `for_target`). Le parseur MAC des collecteurs délègue à `aak_ports::parse_mac_address` ; le bloc préfixe-audit/actif du stockage est extrait en `id_prefix` (4 copies supprimées) ; la dépendance directe `scrypt` de `aak-export` est retirée.

Vérification : 407 tests Rust, `check-all=OK`.

Limites : la déduplication hexadécimale (15+ copies) et les bijections enum↔code (4 fonctions) restent à faire.

## P53 — Blocages F1/EC, déduplication et décomposition (23 novembre 2026)

Statut: `[x]` réalisé.

La porte était rouge : `cargo audit` signalait deux avis nouveaux avec correctif (`cookie 0.18.2` → `0.18.3`, `url 2.5.8` → `2.5.9`, tous deux transitifs via Tauri). Le lockfile est mis à jour sans changement de source, puis `check-all=OK`.

**Lot A — blocages fonctionnels.** La commande `run_f1_replay` est ajoutée en `#[cfg(debug_assertions)]`, refuse `PRODUCTION`, exige une mission fraîche (`ACTIVATION` + aucune révision/activation), n'accepte que `SIMULATED` via IPC (`REAL` réservé aux campagnes en processus), produit la trace `AAK-F1-REPLAY-V1` (`environment: TEST`, `qualification: NONE`) et la persiste sur `Clé A` dans `f1_replay_<audit>.json` avec fsync, relecture, SHA-256 et refus d'écrasement. L'interface EC expose `REM04` (SID) et `REM06` (nom de règle), valide les deux champs, et suit l'état proposer → approuver → exécuter → retour arrière. Durcissements : validation SID/règle côté backend (`EcTargetParams::is_valid`, compte invité `-501` uniquement), SID mis entre quotes dans PowerShell, approbation consommée **avant** l'exécution, retour arrière refusé tant que l'EC n'a pas été exécutée, `ec_proposal_consumed` exposé à l'UI.

**Lot B — déduplication.** `hex_encode`, `hex_decode` et `format_mac_address` sont centralisés dans `aak-ports` ; les 17 copies de l'idiome hexadécimal ont disparu de `aak-core`, `aak-export`, `aak-collectors-real`, `aak-adapters-sim`, `ipc_dto` et de l'orchestrateur. Les quatre bijections enum↔code sont remplacées par `TryFrom<u8>`/`From<enum> for u8` (`EcRemediationId` 1–6, `RemediationLifecycleStatus` 1–10). La restauration de snapshot échoue désormais sur un code inconnu au lieu d'effacer silencieusement l'issue EC.

**Lot C — décomposition.** Les 12 modules de `docs/DECOMPOSITION.md` sont extraits dans l'ordre (`closure`, `export`, `ec`, `stage7`, `targets`, `report`, `network`, `stages`, `supervisor`, `dispatch`, `projection`, `lifecycle`). Chaque étape a un snapshot tar, un `comm -23` vide sur le déplacement pur, `check-all` et une baseline. `orchestrator/mod.rs` passe de 5 262 à **943 lignes** ; `tests.rs` reste un module enfant, aucun champ privé n'est élargi et aucun test n'est déplacé sous `/tests/`.

Vérification : `./scripts/check-all.sh` → `check-all=OK` ; **417 tests Rust**, **107 tests Vitest**, baseline **260 fichiers**. Revue `Review` et vérification `Security` demandées après le lot ; corrections intégrées : `consumed`/`applied` séparés, intention durable sur exécution/rollback, garde `SIMULATED` stricte côté F1, buffer du code auditeur remis à zéro.

Limites : aucune capacité n'est qualifiée (`TESTED_ON_IDENTIFIED_CONFIG` absent) ; les campagnes G-08, Windows 26H2 et le labo OD-4 restent à exécuter ; les lots 5 à 8 (fichiers restants, tests hors production, dépendances, couverture/CI/export) restent ouverts.

## P54 — Lots 5 à 8 : décomposition, tests, dépendances, couverture/CI (23 novembre 2026)

Statut: `[x]` réalisé.

**Lot 5 — décomposition.** `network_real.rs` (1 714 l.) est éclaté en `network_real/{mod,ports,parsers,tests}.rs` (835 / 225 / 267 / 399), avec mise à jour de la traceabilité G-07 et des sources scannées par `local_identity`. `aak-ports/src/lib.rs` (1 715 l.) est éclaté en `host_controls.rs`, `network.rs`, `ports.rs`, `remediation.rs` et une façade de 797 lignes ; tous les noms publics restent réexportés à l'identique et `comm -23` est vide. `cockpit-app.ts` (1 529 l.) est ramené à 1 265 lignes avec `cockpit-data.ts`, `dom.ts`, `cockpit-render.ts` ; `i18n.test.ts` scanne les quatre fichiers.

**Lot 6 — tests hors production.** Les tests inline de `stage8_report_and_closure.rs` (2 097 l.) et de `aak-adapters-sim/src/lib.rs` (1 418 l.) sont extraits vers des modules enfants (`stage8_report_and_closure_tests.rs` 879 l., `lib_tests.rs` 1 390 l.) via `#[path] mod tests;`. Aucun test n'est placé sous un dossier `/tests/` ; les scans de littéraux continuent de les couvrir.

**Lot 7 — dépendances.** `argon2`, `fs2`, `getrandom`, `serde`, `serde_json` sont centralisés dans `[workspace.dependencies]`. Les doublons `base64` (0.21/0.22/0.23), `getrandom` (0.2/0.3/0.4) et `syn` (2/3) restent exclusivement transitifs (Tauri, age, plist, proc-macros) et sont documentés dans `docs/DEPENDENCIES.md` ; aucune feature `sim` n'est introduite, les doublures restant nécessaires au mode `TEST`.

**Lot 8 — couverture et CI.** `scripts/coverage.sh` mesure la couverture workspace : **78,66 % lignes**, 79,58 % fonctions, 79,00 % régions (`docs/COVERAGE.md`). `.github/workflows/ci-macos.yml` et `.github/workflows/ci-windows.yml` exécutent `check-all` sur les deux OS ; le workflow macOS exécute aussi la couverture. Export source final : 313 fichiers, 5,6 Mo.

**Acceptance.** G-08 est retiré ; `docs/ACCEPTANCE-PRODUCTION.md` porte la matrice et les prérequis. Windows 11 26H2 et le labo OD-4 restent bloqués par le matériel. Aucune acceptance n'est déclarée `PASS` ou `QUALIFIED`.

Vérification : `check-all=OK`, 418 tests Rust, 107 tests Vitest, `docs/COVERAGE.md` mesuré, `cargo doc --workspace --no-deps` OK.

## P55 — Audits §11, résidus et dépôt git (24 novembre 2026)

Statut: `[x]` réalisé ; remote connecté, `main` poussé, CI macOS et Windows verte.

**Audits §11.** `deliver_export_package` confine désormais la livraison sous `Clé A` (canonicalisation, refus de symlink, `create_new`) et vérifie la copie livrée par SHA-256 et T1.1 ; un test refuse un répertoire de livraison symlinké. `retention.rs`/`deletion.rs` sont des modèles purs sans suppression réelle, `closure.rs` ne supprime rien. Les sinks frontend n'exposent aucun secret via `innerHTML` ; les buffers de saisie sont remis à zéro. `glib` et `proc-macro-error` sont absents de l'arbre macOS, `p256` est compilé via `age` mais non exercé. Cinq exécutions Rust et cinq exécutions Vitest consécutives sont vertes.

**Résidus.** `required_evidence_present` est branché, les gardes EC restantes sont documentées, la trace EC est poussée avant vérification indépendante, `Stage8ValidateDirector` passe par une intention durable, `ecProposalApproved` est exposé, les compteurs EC sont dédupliqués par remédiation, le token EC rejette les espaces de bord et l'UI avertit sur les règles Windows homonymes.

**Dépôt.** `git init -b main`, commits `d7716b5`, `007c2de`, `935434f`, `8b852f7`, `b764379`, `3532ec6`, workflow CI macOS/Windows et script de couverture. Remote `git@github.com:WolfTom34/AuditKey.git` connecté et `main` poussé ; CI macOS (`45442104529`) et Windows (`45442104317`) verte sur `d5acaca`.

Vérification : `check-all=OK`, 418 tests Rust, 107 tests Vitest, couverture 78,66 %, 5+5 runs de stabilité, `cargo doc` OK.

## P56 — Sécurité P0/P1 (24 novembre 2026)

Statut: `[~]` réalisé ; résidus P2/P3 ouverts.

Corrections : gates de clôture exhaustifs (14), autorisation de livraison, vérification du manifeste livré, approbation réseau liée au digest, ACL Tauri par commande, CI en lecture seule avec actions épinglées, preuve de réconciliation portée par un artifact, deletion confirmée, `SystemRoot` figé, approbation EC consommée dans l'adaptateur, Backup B revérifiée. L'export `TEST` reste explicitement non confidentiel/non authentique (`CLEAR_REPORT`), production refusée.

P2 : `Clé A` revérifiée avant chaque paire réseau et chaque contrôle hôte ; superviseur en `try_lock`. L'annulation en vol reste bornée par le budget de sonde, refactor complet différé.

P3 : indexation réseau bornée, R19 non couvert sans observation, hostname validé, chemins de programmes arbitraires refusés, `NotApplicable` réservé, espace libre réel en production. Résidus : R18/R19 informatifs, réconciliation non câblée au store, annulation en vol, parsers DNS/LLMNR, racines navigateurs, Windows runtime non vérifié.

Vérification : `check-all=OK`, tests ciblés gates/livraison/réseau/EC/deletion, `check-tauri-permissions.sh` OK. Résidus : SEC-05/07/08/09/10/11/12/15, P3 audit de complétion.

## P57 — Résidus de sécurité P4 (25 novembre 2026)

Statut: `Validated (auto — self-checked)`.

| ID | Correction | Preuve |
|---|---|---|
| SEC-05 | Le code dirigeant est consommé par génération ; les décisions Stage 8 exigent un staging neuf et le slot 0 est zeroizé après D06 et après chaque décision. | tests `a_consumed_director_handle_cannot_be_replayed`, `d06_cannot_be_replayed_without_a_fresh_director_code` |
| SEC-07 | Les secrets IPC sont retournés dans `Zeroizing<Vec<u8>>` et les buffers de soumission sont zeroizés après staging ; la copie JSON Tauri et la chaîne JS restent hors contrôle (partiel). | `read_secret_for_ui` + `SecretBytes` |
| SEC-08 | Unix testé : `O_NOFOLLOW`, permissions `0600`, probe `Clé B` en `create_new`, répertoires canonisés. Windows : reparse point ouvert sans suivi puis refusé sur attribut, runtime non exécuté. | test symlink volume Unix |
| SEC-09 | `ROLLBACK_FAILED` distinct, proposition conservée si le pré-état n'est pas restauré, bit de vérification effacé ; seul un rollback relu et vérifié est compté. | `failed_rollback_keeps_the_proposal_and_clears_the_verified_bit` |
| SEC-11 | Longueur minimale du code dirigeant via `POLICY` (`HYP-DIRECTOR-CODE-MIN-12` en `TEST`, non résolu en production). | test code court refusé |
| SEC-15 | Secret d'export à lecture unique ; slot 3 zeroizé, handle effacé et session de remise terminée après la première lecture. | `granular_publish_reveal_is_one_shot_and_destroys_the_secret_session` |
| SEC-12/18 | Filtre de secrets toujours heuristique (résidu) ; import de cibles limité aux fichiers réguliers non symlinkés, chemin encore arbitraire. | `SECURITY.md` |

Vérification : `check-all=OK`, tests ciblés, CI macOS/Windows.

## P58–P68 — Remédiation des résidus P4 (25 novembre 2026)

Statut: `Validated`. Exécution : P58–P69 réalisées ; P67 reste une preuve runtime Windows à exécuter.

| Phase | Objet | Critère de sortie |
|---|---|---|
| **P58** | `CancelToken` partagé `Arc<AtomicBool>`, superviseur non bloquant, points de contrôle avant/après effet de bord. | annulation visible en vol ; relecture post-EC non sautée ; `ABORTED_BY_SUPERVISOR` distinct. |
| **P59** | Persistance de la proposition EC et du pré-état borné ; approbation invalidée au redémarrage. | rollback possible après réouverture ; aucun rejeu ; snapshot sans secret. |
| **P60** | Réconciliation Stage 8 pilotée par `store.reconcile_unknown_intent` ; publication interrompue réconciliable. | `ResolvedCommitted`/`ResolvedNoEffect`/bloqué ; pas de republication. |
| **P61** | Scanner de fuite déterministe : secret actif, tokens/clés, entropie avec allowlist. | aucun secret actif/token/clé dans les livrables ; faux positifs contrôlés. |
| **P62** | Seul `DataQuality::Valid` couvre ; R18/R19 restent applicables, hors numérateur, mentionnés. | couverture réseau ne peut pas augmenter pour les mêmes données. |
| **P63** | Import de cibles : dialogue natif, copie sous `Clé A/imports`, import depuis la copie. | plus de lecture de chemin arbitraire ; erreurs génériques. |
| **P64** | IPC binaire des secrets (`tauri::ipc::Response`), buffer `ArrayBuffer`. | plus de tableau JSON de nombres. |
| **P65** | Fenêtre `SECRET_UI` dédiée pour la lecture et la saisie, capability limitée aux commandes de secret. | fenêtre principale sans `read_*`/`submit_secret_ui` ; fenêtre ouverte par commande Rust fixe. |
| **P66** | `CODE_STRENGTH_V1` : règles dures + score consultatif ; production `POLICY_UNRESOLVED`. | codes triviaux refusés ; hypothèse TEST visible. |
| **P67** | Preuve Windows symlink/junction, cible non tronquée, marqueur `NOT_EXERCISED_PRIVILEGE`. | preuve explicite ou absence déclarée. |
| **P68** | SEC-05 : garde process-locale documentée et testée. | aucun handle après `open_existing`. |

Limites assumées : chaînes JS non zeroizables, copies Tauri/webview/OS, symlinks parents hors modèle, crypto export `TEST`, `1A-02`, `p256`, classifieur R18, SEC-05 sans nonce persistant, CI/labo/G-08 externes.

## P69 — Réconciliation `Backup B` après `UNKNOWN` (25 novembre 2026)

Statut: `Validated (auto — self-checked)`.

Une sauvegarde `B` `UNKNOWN` persiste désormais l'intention exacte (`expected_revision`, digest, taille, format) dans le snapshot. `ReconcileDispatch` vérifie le fichier `Clé B` en lecture seule :
- `Confirmed` → `BackupBState::Verified` ou `Simulated`, `pending_uncertainty` effacé ;
- `NoEffect` → `BackupBState::Failed`, nouvelle sauvegarde possible ;
- `Inconsistent` → mission bloquée.
La clôture est rejouable sans rejeu de la sauvegarde (état `Verified`/`Simulated` détecté).

Preuves : `unknown_backup_b_is_reconciled_from_the_read_only_file`, tests store `reconcile_backup_b`.

## Tranche 1A — Socle Lot C (décisions du 5 novembre 2026)

| Élément | État | Preuve |
|---|---|---|
| **C1 — snapshot de mission** | [x] avec réserve | DTO `SnapshotDto` versionné, enveloppe `AAKSNAP1` + SHA-256, commit journal, relecture au redémarrage. Réserve : `write_snapshot` supprime le payload sur `Unknown` (correction 1A-01). |
| **C5 — `open_mission`** | [x] | `MissionOrchestrator::open_existing`, commande Tauri `open_mission`, UI « Ouvrir une mission existante », reprise sans re-provisionnement. Vérifie Envelope ID, environnement et credentials ; restaure `BOOTSTRAP` avant D04 puis impose `ResumeDirector` / `ResumeAuditor` après réouverture. |
| **C2 — horloge hôte** | [x] `TEST` / gate `PRODUCTION` | `TimePort` hôte (`Uncertain`) en production ; `LabSystemClock` en TEST ; Stage 3 refuse une horloge non `AuthenticatedHardware` en production. |
| **C3 — journal double slot** | [x] avec réserve | `journal_slot_0/1.rec` (séquence, MAC, SHA-256), récupération par slot, tests de coupure et de réconciliation. Qualification physique non démontrée. |
| **C4 — Argon2id + 72 h D07** | [x] avec réserve | Codes Base32 Crockford 12, vérificateur Argon2id 64 MiB/t=3/p=1, sel par mission ; fenêtre 72 h démarrée à la première authentification D07. Réserve : record de credentials à SHA-256 non clé (1A-02). |
| **D1 — preuves persistées** | [x] | `persist_evidence` écrit/relit les sorties brutes sur `Clé A` et retourne un `ArtifactRef` avec révision réelle. `ControlRecord` conserve la référence ; les livrables JSON/Markdown exposent la révision et le type de preuve. |
| **C6 — incidents Lot C** | [x] avec réserve | Tests `KEY_REMOVED`, `COMMIT_UNKNOWN`, intent sans commit, commit sans fichier legacy, slot corrompu, snapshot orphelin/corrompu, horloge incertaine en production, absence de secret dans le snapshot et réconciliation sans rejeu. Réserve : UI recovery à rafraîchir après erreur (1A-05). |
| **D2/D3/E/F** | **historique** | Ligne du plan initial 1A, reprise par les phases P10+ ; ne plus lire comme un reste fonctionnel. |

### Corrections 1A avant clôture définitive

> Les sept corrections ci-dessous sont soldées par P1 (10 novembre 2026) ; la liste est conservée comme historique.

1. **1A-01** — ne pas supprimer le payload snapshot sur `Unknown` ; exiger le payload pour un commit `StateSnapshot` et retourner `InconsistentBlocked` si absent.
2. **1A-02** — record de credentials : SHA-256 non clé ; décider du modèle de menace Clé A ou corriger l'authenticité.
3. **1A-03** — Backup B (V1 limitée) : marquer `SIMULATED` et interdire toute clôture « complète » sur un digest de 32 octets. La V1 complète utilise E6 pour une Backup B réelle limitée aux données `TEST` (OD-12).
4. **1A-04** — secret d'export : empêcher `submit_secret_ui` d'écraser un handle généré par le noyau.
5. **1A-05** — UI recovery : rafraîchir la projection après une erreur de réconciliation.
6. **1A-06** — règles : `Partial` → `Incomplet` sauf faits suffisants ; retirer la formule de priorité inventée.
7. **1A-07** — activation : recheck des gardes/temps avant le commit d'activation.

### V1 limitée — prochaines phases

| Jalon | Contenu |
|---|---|
| **D0** | Cadrage, G-01 (50 contrôles), G-02/G-03, inputs Q10, note v1.1 et registre v2.1. |
| **D4a/D5** | Schéma/loader du catalogue de règles et squelette du manifeste de capacités. |
| **D2a/D3a** | ScopeGuard passif + H10–H26 macOS. |
| **D2b/D2c/D3b** | Découverte/contrôles réseau + H10–H26 Windows (code). |
| **D4b/D5/D6** | Branchement des règles, manifeste complet, validation Windows 11 26H2 (OD-3 : build 26300.9974, compatibilité QCT1250 `NOT_VERIFIED`). |
| **E/F** | Finalisation, réception, bilan de faisabilité. |

Fichiers ajoutés : `src-tauri/src/snapshot.rs`, `crates/aak-core/src/calendar.rs`, `src-tauri/src/commands.rs` (`open_mission`), `src-ui` (bouton « Ouvrir une mission existante »).

Décisions détaillées : `docs/aak/AAK_Decisions_2026-11-05.md` v2.1 (9 novembre 2026) et `docs/aak/corpus/README.md`. Note de cadrage : `docs/aak/AAK_Note_Cadrage_Orchestration_Demonstrateur.md` v1.1. Plan V1 complète : `docs/aak/AAK_Plan_V1_Complete.md` v1.3. Windows de référence : 11 **26H2 x64** (OD-5 ; 23H2 historique).

## Séquence V1 complète (plan v1.3)

Le plan `docs/aak/AAK_Plan_V1_Complete.md` v1.3 reste la référence de la V1 complète. Aucun travail de code P0 n'est lancé avant le GO explicite de l'ingénieur. La séquence prévue est : P0 « Socle de vérité » (registre unique, 50 contrôles, manifeste de capacités, registre des écarts), puis corrections 1A-01 à 1A-07, G-01, puis Lot D, E et F. La V1 complète ajoute l'interface bilingue FR/EN (livrables en français, OD-9/OD-13), les 6 EC visées (OD-7), le lecteur-vérificateur T1.1 en E4 (OD-11) et l'IA locale supervisée si le modèle final est qualifié (OD-8). Les décisions OD-1 à OD-4 restent ouvertes avec leurs défauts ; OD-8 et OD-11 décrivent une cible, pas l'état actuel du dépôt.

## Critères de complétude par phase (Done Criteria)
Chaque phase Rust (1 à 7) doit obligatoirement passer `rust-verify.sh` avant de cocher `[x]` :
1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `cargo doc --workspace --no-deps`
5. Revue par les sous-agents `Test` et `Review` (zéro `[BLOCKING]` ou `[IMPORTANT]` ouvert).

## Gate
- `$AGENTS_SKILLS/rust-plan/scripts/check-plan-gate.sh` exige `Status: Validated` dans ce fichier `docs/PLAN.md` avant tout appel à `/r-impl`.

## Retour partenaire du 15 décembre 2026 — décisions P0 et plan de correction

Statut : **Validated (auto — décisions par défaut appliquées ; à confirmer par le porteur produit)**.

Décisions enregistrées pour cette itération :

- **B-01** : le DTO IPC `UiEventDto` couvre tous les événements `UiEventDto` TypeScript ; un test de parité TS/Rust bloque toute dérive.
- **B-02 / réseau privé** : D03 porte une liste bornée (1..=16) de CIDR canoniques privés ou lien local (RFC1918 `10/8`, `172.16/12`, `192.168/16` et `169.254/16`). Un D03 invalide ne modifie aucun état. `run_network_real` applique `ScopeGuard` avec l'adresse locale qualifiée.
- **B-07** : `KEY_PASSPHRASE` est ajouté à `SECRET_UI` (fenêtre isolée) et routé vers `submit_key_passphrase` ; la création/ouverture d'une mission `PRODUCTION` exige cette saisie. `TEST` reste sans phrase de passe.
- **B-12** : la politique production résout `OPEN-72H` (259 200 s) et `OPEN-RETENTION-12M` (12 mois calendaires) ; les autres paramètres ouverts restent `PolicyUnresolved`.
- **E-12** : le backend retourne des codes d'erreur stables sans `Debug` Rust ; l'UI les traduit en FR/EN avec un fallback générique.
- **C-10** : les contrôles réseau `R01..R24` produisent des constats évalués par G-01 (`control_code` 201..=224), persistés dans le snapshot et fusionnés avec les constats hôtes.
- **Découverte réelle** : `run_network_real` appelle NET02..NET08 (NET07 passif) une fois par mission ; `tcpdump` est retiré de la liste blanche puisqu'aucune sonde ne l'utilise.
- **Parc** : `ParcDeviceType` est ajouté avec `UNKNOWN` = « Je ne sais pas » ; snapshot v13, migration par défaut `UNKNOWN`.
- **Actions manuelles** : `ActionRecord` porte `manual_declared_at_utc_s` / `manual_verified_at_utc_s` ; états `MANUAL_DECLARED_UNVERIFIED` et `MANUAL_VERIFIED_DISTINCT` ; le recontrôle est indépendant et ne promeut jamais une simple déclaration.
- **Pause sûre** : événement dédié, état persisté, blocage des opérations hors reprise, annulation du jeton d'exécution et bouton UI global (à implémenter dans P6).
- **S01–S07** : portage dans la nouvelle UI avec les contenus approuvés existants, sans invention (à implémenter dans P6).
- **V25 / défaut** : libellés visibles renommés V25 ; la nouvelle UI est le défaut, `?ui=legacy` et `localStorage["aak.ui"]="legacy"` ramènent le cockpit historique ; `?ui=v2465` reste un alias.
- **B-05, B-06, B-09, B-10, B-11, B-13** : identifiants non définis dans le dépôt ; en attente du rapport du partenaire, aucune correction inventée.


## Retour partenaire du 18 décembre 2026 — B-05, B-06, B-09, B-10, B-11, B-13

Statut : **Validated (auto — tests verts ; décisions déjà actées)**.

- **B-05** : `finish_network_real` dérive l'origine (`REAL`/`SIMULATED`) du mode réseau et persiste les preuves R19 avec la même origine ; le bouton « Clôturer avec couverture partielle » n'est proposé qu'en mode réel.
- **B-06** : `network_progress` exclut les cibles exclues du numérateur et du dénominateur, pour la projection comme pour le rapport réseau final.
- **B-09** : en production, toute sauvegarde simulée est refusée avant écriture ; la phrase de passe est zéroïsée dans tous les chemins ; `Stage8Context` refuse `Simulated` hors TEST ; la gate `BackupVerified` passe à `Failed` en production.
- **B-10** : les emplacements de cibles sont créés/résolus à la demande ; R20 est disponible en `Network`, `Hosts` et `Report`, y compris après un scan d'une cible terminé en un lot ; accès Sécurité depuis les postes.
- **B-11** : `target_build` est obligatoire et non `TEST*` en production, propagé dans les descripteurs d'export (`os_build`) et les axes T1.1 ; le rapport affiche le build cible.
- **B-13** : `R20ApprovalRecord` persistant (`approval_id`, cible, `scope_version`, dates), créé sans émission de paquet, consommé et persisté avant la sonde, lié à la cible/périmètre, rejeu refusé ; UI en deux boutons.
- **Validation** : `check-all=OK` — 790 tests Rust, 205 tests UI, 9 helper, 158 capacités, 27 permissions.
