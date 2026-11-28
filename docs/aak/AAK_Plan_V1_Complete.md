# AAK — Plan de mise en œuvre finale vers une V1 complète

> **Note production (28 novembre 2026)** : G-08 est retiré et remplacé par
> `docs/ACCEPTANCE-PRODUCTION.md`. Les références G-08 de ce plan sont **historiques** ;
> le plan de référence pour la production est `docs/PRODUCTION-PLAN.md`.

Version: 1.6 — 17 novembre 2026
Statut: Plan d'architecture v1.6, décisions produit closes (OD-5 à OD-15, registre v2.4) ; OD-1 tranchée (software d'abord, matériel spécifié) ; OD-2 reste ouverte, OD-4 décidée, OD-3 fixée le 16 novembre 2026. À valider par l'ingénieur avant `/r-ctx` / `/r-design` / `/r-plan`.
Sources: `docs/aak/AAK_Decisions_2026-11-05.md` v2.4, note de cadrage v1.5, `docs/aak/corpus/` (dont `reference-generale-v1-edition-travail.md`, `AAK_Export_v2.md`, `AAK_Catalogue_Remediations_v2.md`), code existant.
Cadre: démonstration fiable en laboratoire, pas qualification de production. Ce plan constitue l'étape 1 du chemin vers une version commercialisable ; les sujets propres à la production sont renvoyés à la section 10.

> **Note d'alignement.** Le premier passage de l'Architect a proposé une structure utile mais a normalisé certains identifiants par invariant. Ce plan rétablit les **IDs officiels** du registre V2 et de `docs/PLAN.md` : 1A-01 à 1A-07, G-01 à G-08, D0/D2/D3/D4/D5/D6, E1 à E7, F1 à F3, ainsi que REM-01 à REM-27 pour les remédiations. Aucune décision V1–V9/A1–A7/Q1–Q11 n'est rouverte sans être signalée comme telle. Q1 est révisée par OD-5 (Windows 26H2) et la référence macOS par OD-15 (macOS 27.2).

> **Note d'intégration au dépôt (9 novembre 2026).** Le registre v2.1 et ce plan sont intégrés dans `docs/aak`. L'état du code reste toutefois en retard sur plusieurs cibles : Alfred est statique (aucun branchement IA local visible), le lecteur-vérificateur T1.1 n'est pas présent, la Backup B est encore factice, et l'export n'est ni signé ni chiffré. Les exigences de livraison des décisions OD-8/OD-11 et du workstream AL-3 décrivent la **cible V1 complète**, pas l'état actuel. Les statuts d'implémentation doivent être tenus dans `capabilities/v1/manifest.json` et le registre des écarts.

## 0. Historique des modifications

### 0.0 v1.2 → v1.3

| # | Objet | Sections modifiées | Effet dans le plan |
|---|---|---|---|
| M-19 | OD-13 : livrables en français | 1.1, 2.7, 5 | Rapport, PDF, JSON et bundle en français ; seule l'interface est bilingue. |
| M-20 | Registre des décisions v2.1 publié | En-tête, 4.1, 4.4, 5, 9 | Les décisions OD-5 à OD-13 y sont inscrites ; Q1 y est révisée ; la numérotation G-01 à G-08 du registre est réalignée sur le corpus, identique à celle de ce plan. |

### 0.1 v1.1 → v1.2 (décisions produit du 9 novembre 2026)

| # | Décision | Sections modifiées | Effet dans le plan |
|---|---|---|---|
| M-11 | OD-5 : Windows 11 26H2 x64 | 1.1, 1.3, 3.3 D6, 3.5 F1, 4, 5, 6, 7 | Remplace la 23H2 de Q1 ; D6 et F1 ne sont plus suspendus à un arbitrage. |
| M-12 | OD-6 : parcours V3 conservé, V4 définitivement écartée | 1.1, 2.9, 4, 6 | Les réserves liées à une refonte V4 sont retirées. |
| M-13 | OD-7 : toutes les EC du catalogue (REM-01 à REM-06) | 1.1, 2.8, 3.4 E1, 4.2, 6, 7 | Campagne E1 étendue à REM-03 et REM-05, après fermeture de leurs backends exacts. |
| M-14 | OD-8 : branchements IA à fournir/qualifier, modèle final non téléchargé | 1.1, 1.3, 3.6, 4, 6, 7 | IA locale `SPECIFIED_NOT_DELIVERED` jusqu'à l'arrivée et la qualification du modèle ; mode déterministe garanti. |
| M-15 | OD-9 : interface bilingue français/anglais | 1.1, 2.2, 2.9, 3.6, 7, 8.2 | Bilinguisme intégré au périmètre, bien qu'absent du corpus normatif. |
| M-16 | OD-10 : exception de recette limitée aux dossiers produit non validés | 3.2 G-06, 3.4 E7 | Aucune conservation des données d'expérimentation après la campagne. |
| M-17 | OD-11 : lecteur-vérificateur T1.1 à livrer en E4 | 1.1, 2.7, 3.4 E4, 7, 8.2 | Le lecteur entre dans le périmètre E4. |
| M-18 | OD-12 : Backup B réelle limitée aux données `TEST`, couche cryptographique susceptible de changer | 1.1, 3.2 G-04, 3.4 E6, 6, 10 | Absence de protection déclarée ; format de B indépendant de la couche cryptographique. |

### 0.2 v1.0 → v1.1

| # | Section | Modification | Fondement | Nature |
|---|---|---|---|---|
| M-01 | 1.1, 2.7, 3.4 E6, 7 | Backup B réelle (snapshot + livrables, hors secret, manifeste + SHA-256) au lieu de `SIMULATED` ; le point B (protection/récupération matérielle) reste différé. | Registre v2.1, Q2 : « Un Backup B réel […] est requis avant réception technique. » | Application d'une décision existante |
| M-02 | 1.1, 2.7, 3.4 E5, 7 | Cycle complet du secret d'export (Export v2 §8) au lieu du cycle simplifié 60 s. | Registre v2.1, Q9 : cycle Export v2 complet réservé à la V1 complète. | Application d'une décision existante |
| M-03 | 2.5, 3.2 G-01, 4.1 M2, 7 | G-01 couvre les **50 contrôles** (R-01–R-24 et H-01–H-26), et non 26. | Référence générale, G01 ; D3 dépend de G-01 pour R-01–R-24. | Correction de cohérence |
| M-04 | 1.1, 3.6 (nouveau), 4, 5, 7 | Ajout du workstream Alfred (AL-1 à AL-4). | Référence générale §14 et §29 ; note de cadrage, scénario étape 2. | Ajout d'un oubli |
| M-05 | 2.7, 3.4 E4 | Signature et chiffrement des exports explicités : Ed25519 logiciel en `TEST`, chiffrement de toute remise externe, signature matérielle `SPECIFIED_NOT_DELIVERED`. | Registre v2.1, E4 signature ; Export v2, E3/E4 et §6–§7. | Ajout d'un oubli |
| M-06 | 1.1, 3.3 D6, 3.5 F1, 7 | « Windows 11 23H2 x64 » remplacé par « Windows de référence (OD-5) ». | Fin de service Microsoft de la 23H2 (voir OD-5). | Révision de Q1 confirmée par OD-5 |
| M-07 | 1.3 | Colonne « Production » retirée ; elle contenait des éléments non sourcés ou contraires au corpus (« publication réelle multi-canaux », « audit externe », « HSM »). | OPEN-DELIVERY et E4 destination : remise locale, aucun envoi réseau. | Correction |
| M-08 | 2.8, 3.4 E1 | EC01–EC06 remplacés par les IDs officiels REM-01 à REM-06. | Catalogue des remédiations v2, §5. | Correction d'identifiants |
| M-09 | 5 | Ajout des décisions produit manquantes OD-5 à OD-12. | Analyse du 9 novembre 2026. | Ajout |
| M-10 | 10 (nouveau) | Section « Après la V1 complète » listant les sujets du passage en production, sans les intégrer à ce plan. | Registre v2.1 §2–§5 ; référence générale §10, §12, §13, §24, §28 ; obligations externes. | Ajout |

## 1. Définition de la V1 complète

### 1.1 Inclus

| Domaine | Contenu |
|---|---|
| Parcours | Étapes 3 → 8 sur une mission unique, sans édition manuelle. Parcours de référence : V3 ; la V4 est définitivement écartée (OD-6). |
| Activation / reprise | Envelope ID, bootstrap D01–D04 (hypothèse `TEST`), code dirigeant, code auditeur 72 h depuis D07. |
| Présentation et Alfred | S01–S07, modes « guide-moi pas à pas » / « je veux comprendre » / « donne-moi les détails » ; Alfred non autoritaire ; mode déterministe garanti ; IA locale prévue (branchements à fournir/qualifier), activée seulement après réception et qualification du modèle final (OD-8). |
| Langues | Interface bilingue français/anglais, y compris les textes déterministes d'Alfred (OD-9) ; livrables (rapport, PDF, JSON, bundle) en français (OD-13). |
| Déclarations | D01 → D07, rôles distincts, cumul SELF sans fusion. |
| Réseau | ScopeGuard, plans découverte/contrôles séparés, NET07 passif, R20 actif séparé, auto-rattachement strict, NOM-PC-V1, HOST_ONLY si policy. |
| Hôte | Phase 2 locale, M01–M08, H-01–H-26, P1 baseline close, baseline immuable. |
| Remédiations | Les 6 EC du catalogue (REM-01 à REM-06) visées en qualification sous Windows 11 26H2 (OD-7), exécutables uniquement sur une combinaison qualifiée, AM ailleurs ; 15 AM manuelles ; 6 HV1 hors exécution V1 ; pré-état, approbation unique, vérification indépendante. |
| Règles | G-01 complet sur les 50 contrôles, règles versionnées/hashées, résultats traçables. |
| Couverture | 70 % des couples (poste inclus, contrôle applicable) ; formule entière ; réseau séparé. |
| Rapport / export | Candidat figé, validation dirigeant, plan T1–T7, aperçu, approbation unique, publication relue ; signature Ed25519 logicielle `TEST` ; remise externe toujours chiffrée ; cycle complet du secret Export v2 ; lecteur-vérificateur T1.1 à livrer en E4 (OD-11). |
| Backup B | **Réelle** : snapshot + livrables, hors secret, manifeste + SHA-256, relecture et restauration testée. Limitée aux données de laboratoire `TEST` ; protection cryptographique A/B et récupération matérielle (point B) **différées**, absence de protection déclarée (OD-12). |
| Capacités | Manifeste par fonction/OS/version/arch : AVAILABLE_VERIFIED, SPECIFIED_NOT_DELIVERED, UNAVAILABLE, NOT_APPLICABLE_WITH_REASON, SIMULATED_TEST_ONLY. |
| OS | macOS 27.2 (26B123) Apple Silicon sur Mac15,6 + Windows 11 26H2 x64 build 26300.9974 sur Dell Pro Tower QCT1250 (OD-15/OD-3), smoke test, manifeste. |
| Sécurité | Zéro secret sérialisé ; 3 échecs persistants ; 10 min ; 72 h ; séparation des pouvoirs. |
| Incertitude | CONFIRMED, ALREADY_CONFIRMED, NO_EFFECT, UNKNOWN, CONFLICT ; blocage et réconciliation. |
| Réception | Rejeu nominal, incidents, bilan de faisabilité, manifeste, preuves. |

### 1.2 Exclus

Étape 9 ; Internet/DocuSign/CVE/EOL distants ; agent persistant ; audit distant ; BYOD ; point B réel (protection et récupération matérielle) ; AM/HV1 automatiques ; qualification production ; multi-missions simultanées ; plateforme de commande et licence (parcours V3, étapes 1–2). H02 utilise une table minimale ; H23/R-17 sont hors produit ; aucune table CVE n’est maintenue.

### 1.3 V1 limitée vs V1 complète

| Critère | V1 limitée | V1 complète |
|---|---|---|
| Parcours 3 → 8 | Oui, majoritairement simulé | Oui, capacités déclarées |
| Alfred | Non spécifié | Mode déterministe garanti ; IA branchée, active après qualification du modèle final |
| Règles | Codées en dur | Versionnées, hashées, testées, 50 contrôles |
| Couverture 70 % | Indicative | Exacte et bloquante |
| Export T1–T7 | Partiel/absent | Pipeline complet vérifié, signature `TEST`, remise chiffrée |
| Secret d'export | Cycle simplifié 60 s (Q9) | Cycle complet Export v2 |
| Backup B | Factice | Réelle, hors secret, point B différé |
| Secrets | Partiels | Scanner + tests + zéro sérialisation |
| Windows | Non validé | Build + smoke + manifeste sur Windows 11 26H2 x64 |
| Incertitude | Partielle | Blocage/réconciliation testés |

Les exigences propres à la production sont traitées à la section 10 ; elles ne sont pas des critères de cette V1 complète.

## 2. Architecture cible

### 2.1 Principe

Réutiliser le workspace existant : `aak-ports`, `aak-core`, `aak-adapters-sim`, `aak-collectors-real`, `src-tauri`, `src-ui`. Ajouter seulement :
- `aak-export` pour T1–T7 ;
- `aak-testkit` (dev-only) pour fautes/goldens/builders ;
- `rules/v1/` et `capabilities/v1/` pour les données versionnées.

L'emplacement du code d'Alfred (module existant `sim_ports_and_alfred.rs` ou crate dédiée) est laissé au choix de l'ingénieur, à justifier dans `DESIGN.md`.

Pas de microservices, pas de base externe. Une application Tauri locale, une mission à la fois.

### 2.2 Crates et responsabilités

| Crate / dossier | Rôle |
|---|---|
| `aak-ports` | Traits, types, erreurs, événements ; aucune logique métier. |
| `aak-core` | Domaine, transitions, commit/recovery, règles pures, couverture, rapport, plan d'export, EC. |
| `aak-export` | Rendu T1–T7, manifeste, hash, signature `TEST`, chiffrement de remise, vérification, redaction. |
| `aak-adapters-sim` | Doublures TEST : clé, store, auth, temps, policy, réseau, export, exécuteur, superviseur. |
| `aak-collectors-real` | macOS/Windows bornés, catalogue, statuts. |
| `aak-testkit` | Builders, injecteurs de fautes, goldens, horloge de test. |
| Alfred (emplacement à décider) | Mode déterministe, fournisseur IA local supervisé, frontières d'autorité et de secrets. |
| `src-tauri` | Commandes fines, wiring, événements ; aucune règle métier. |
| `src-ui` | Écrans 3→8, capacités, recovery, export, révélation du secret, textes français/anglais ; aucune autorisation métier. |
| `rules/v1/` | Règles + `manifest.toml` + `MANIFEST.sha256`. |
| `capabilities/v1/` | Manifeste de capacités généré/vérifié. |
| `scripts/` | `check-plan-gate.sh`, `rust-verify.sh`, `verify-windows.ps1`, `scan-secrets.sh`, `check-rule-literals.sh`, `check-capabilities.sh`. |

### 2.3 Ports

`KeyPort`, `StorePort`, `RecoveryPort`, `AuthPort`, `ClockPort`, `PolicyPort`, `RulesPort`, `ExecutorPort`, `SupervisorPort`, `CapabilityPort`, `ExportPort`.

Invariants :
- `ClockPort` injecte 10 min / 72 h / bornes du secret d'export (60 s par révélation, 600 s, 4200 s) / 12 mois.
- `PolicyPort` retourne `POLICY_UNRESOLVED` si absent.
- `RulesPort` charge un ruleset hashé et versionné.
- `ExecutorPort` retourne un brut ; le code retour ne vaut jamais succès.
- `SupervisorPort` peut arrêter sûrement.

### 2.4 Modèle de données

| Métier | Type | Invariants |
|---|---|---|
| Audit / mission | `Mission` | Une mission courante, `scope_version`, `key_a_id`, `credential_epoch`. |
| Session | `Session` | Rôle, idle deadline, lock, époque. |
| Acteur | `Actor` | Bootstrap limité, Director, Auditor ; rôles distincts. |
| Actif | `Asset` | `asset_id` immuable, `display_name` unique, OS/arch, inclusion, confiance. |
| Preuve | `Evidence` | Append-only, digest + ref, origin/environment, zéro secret. |
| Constat | `Finding` | Preuves + `rule_id` + `rule_version` ; jamais hors règle. |
| Priorité | `Priority` | Dérivée uniquement par règle. |
| Action | `Action` | AM manuelle, HV1 hors exécution V1, EC avec pré-état/approbation/vérification. |
| Rapport | `Report` | Candidat figé, ruleset version/digest, couverture, zéro secret. |
| Commit | `CommitOutcome` | 5 états, `UNKNOWN` bloquant. |
| Capacité | `CapabilityEntry` | fonction, OS, arch, statut, preuve, limites. |
| Export | `ExportArtifact` | T1–T7, sha256, taille, profil, audience, statut de signature (`TEST_SOFTWARE`). |
| Backup | `BackupManifest` | fichiers + hashes + ruleset/report + `secret_excluded` + `point_b_status = DEFERRED` + `protection_status`. |

**Transitions** : conserver la table existante `MissionPhase` / `Stage5State` / `Stage8Context`. Ne pas créer une seconde machine à états parallèle. Toute transition absente est refusée par `aak-core::transition`.

**Structures** : conserver `HostCoverageSoA` et `NetworkAssetSoA` validées (bitmasks, POPCNT) pour la couverture ; utiliser AoS/Vec pour le domaine hétérogène. Ne pas remplacer les SoA par AoS sans mesure.

### 2.5 Règles versionnées — G-01

- Périmètre : **50 contrôles**, R-01 à R-24 et H-01 à H-26 ; chacun a une règle ou un statut N/A motivé.
- Format `rules/v1/g01.toml` : `id`, `version`, `control`, `facts_required`, `predicate`, `outcome`, `priority_derivation`, `rationale`, `source_ref`.
- `manifest.toml` : `ruleset_version`, `effective_date`, `source_refs`, `sha256` ; `MANIFEST.sha256` vérifié au chargement.
- Moteur pur : `aak-core::rules::evaluate`, aucune I/O, aucun LLM, aucun réseau.
- Fait manquant → `Indeterminate` ; policy absente → `PolicyUnresolved`.
- Aucune priorité non sourcée (Q5) : seuls les critères métier nouveaux sont soumis au produit.
- Rapport : `ruleset_version` + digest ; validation refusée si le ruleset a changé.

Tests : `rules_registry.rs`, `rules_engine.rs`, `check-rule-literals.sh`.

### 2.6 Couverture

- Dénominateur = couples (poste inclus, H-01–H-26 applicable).
- Numérateur = preuve suffisante (conforme ou défavorable prouvé).
- Refus/échec/inconnu/collecteur absent : dénominateur.
- Réseau séparé ; pas de seuil par poste.
- `10 * covered >= 7 * applicable` en `u64`.
- Split réel/simulé conservé dans le rapport (Q4).

Tests : `coverage_threshold.rs` (70 %, 69,9, 0/0, refus, inconnu, défavorable, réseau séparé, pas de seuil par poste).

### 2.7 Export T1–T7

Source normative : `docs/aak/corpus/AAK_Export_v2.md` (présent). Pipeline :
`rapport figé → ExportPlan → aperçu + digest → approbation unique → staging → signature Ed25519 TEST → chiffrement si remise externe → publication → relecture → PUBLISHED_VERIFIED → cycle du secret → Backup B réelle`.

Livrables de base (Export v2) : PDF 1.7 statique, JSON signé, bundle complet chiffré/signé ; profils INTERNE_DETAILLE, PARTAGEABLE, DOSSIER_COMPLET. Le format ne détermine pas le profil.

Protection :
- signature Ed25519 avec clé logicielle protégée sur `Clé A`, en `TEST` uniquement (décision E4) ; la signature matérielle reste `SPECIFIED_NOT_DELIVERED` ;
- toute remise externe chiffrée, aucun repli en clair (Export v2, E3) ;
- un digest seul n'est pas une signature.

Cycle du secret (Export v2 §8, Q9) : révélation masquée par défaut, au plus 60 s par demande, réaffichage seulement en session active ; fin au plus tôt de 600 s après publication, 4200 s depuis création, 600 s d'inactivité ou événement de fin ; aucun copier, QR, impression, téléchargement ou presse-papiers.

Types : `ExportKind::{T1..T7}`, `ExportSpec`, `ExportPlan`, `ExportArtifact`, `PublishReceipt`, `PublishVerification`.
`PUBLISHED_VERIFIED` = publié et relu, jamais reçu/ouvert.

Langue des livrables : français (OD-13) ; les tests d'export de référence sont produits en français.

Lecteur-vérificateur T1.1 (cible OD-11 ; Export v2 §4 ; état dépôt au 9 nov. 2026 : non présent, à livrer en E4) :
- portable signé, distinct des fonctions d'audit et de modification ; ne requiert ni code auditeur, ni scan, ni remédiation ;
- affiche séparément déchiffrement, intégrité, identité, temps et fraîcheur ; aucun succès complet avant fin authentifiée ;
- disponible uniquement sur les combinaisons OS/build/architecture qualifiées (T1.2) ; dans la V1 complète, macOS 27.2 (26B123) Apple Silicon et Windows 11 26H2 x64 build 26300.9974 ;
- poste interdisant le portable : remise assistée ou différée, sans contournement de politique ni clair (EXP-Q-072).

Tests : `t1_t7_manifest.rs`, `preview_equals_published.rs`, `publish_verification.rs`, `redaction.rs`, `approval.rs`, `signature_test_only_labeled.rs`, `external_delivery_always_encrypted.rs`, `no_clear_fallback.rs`, `pdf_static_no_active_content.rs`, `reader_axes_displayed_separately.rs`, `reader_no_auditor_code.rs`, `reader_portable_forbidden_assisted.rs`, `reader_unqualified_os_unavailable.rs`, E2E export.

### 2.8 Remédiations EC

- Catalogue REM-01 à REM-06 (mode EC) avec support OS/version/arch ; chaque combinaison non qualifiée reste AM.
- `pre_state_digest`, `ApprovalToken` single-use, `VerificationPredicate` relu.
- `SUCCESS_VERIFIED` seulement après relecture ; `UNKNOWN` → réconciliation, zéro rejeu.
- 15 AM manuelles (REM-07 à REM-21), 6 HV1 sans chemin d'exécution (REM-22 à REM-27).
- Périmètre (OD-7) : les 6 EC du catalogue sous Windows 11 26H2. La campagne initialement prévue (REM-01, REM-02, REM-04, REM-06) est étendue à REM-03 et REM-05.
- Préalable REM-03/REM-05 : le catalogue impose de fermer d'abord leurs backends exacts (verrouillage et réauthentification pour REM-03, méthode RDP locale et effet sur les sessions pour REM-05), sans commande improvisée. Tant que ce n'est pas fait, elles restent AM et sont déclarées non qualifiées.
- macOS : AM tant qu'aucun adaptateur natif n'est qualifié (catalogue, M3). Les 15 AM et 6 HV1 conservent leur mode.

Tests : `remediation_guard.rs`, `ec_simulated_labeled.rs`, `unqualified_os_falls_back_to_am.rs`.

### 2.9 UI / Tauri

- Commandes fines ; aucune autorisation/qualification dans `src-tauri`.
- `MissionEvent` typé, origin/environment.
- Écrans : `CapabilityBadge`, `CommitUnknownBanner`, `ReconciliationPanel`, `CoverageGauge`, `RuleProvenancePanel`, `ExportApproval`, `SecretReveal`, `BackupStatus`, écrans de présentation S01–S07 et panneau Alfred.
- Parcours de référence V3 (OD-6).
- Interface bilingue français/anglais (OD-9) : toutes les chaînes d'interface et les textes déterministes d'Alfred existent dans les deux langues ; aucun texte en dur. Test `i18n_keys_complete_fr_en.spec.ts`.
- E2E `parcours-3-8.spec.ts` via tauri-driver/WebdriverIO, fallback mock IPC.

### 2.10 Sécurité / incertitude

- `SecretString` zeroize, pas de Debug/Serialize/Clone gratuit ; seul `SecretRef` circule.
- `SECRET_UI` isolé ; compteur d'échecs persisté avant annonce.
- 10 min : `ClockPort`, `SessionLock`, Director seul après code.
- 72 h : `credential_epoch` + `first_auth_at` ; pas de prolongation ; renouvellement invalide.
- `UNKNOWN` : `ReconciliationRequired`, mutations bloquées, reprise depuis dernier état confirmé.
- Alfred ne reçoit aucune valeur de secret et n'autorise aucune opération.
- Journaux append-only, scellés, redacted ; pas de télémétrie.

## 3. Workstreams

### 3.1 Corrections 1A (IDs officiels)

| ID | Objectif | Fichiers | Tests | Gate | Effort |
|---|---|---|---|---|---|
| **1A-01** | Snapshot : ne pas supprimer le payload sur `Unknown` ; exiger le payload pour `StateSnapshot` ; `InconsistentBlocked` si absent. | `volume_store_and_key.rs`, `snapshot.rs` | `snapshot_unknown_payload_preserved.rs`, `latest_snapshot_requires_payload.rs` | Aucun rollback silencieux | M |
| **1A-02** | Clé A trusted : documenter la limite de l'intégrité non clé ; correction cryptographique production/secure element. | `auth_and_secrets.rs`, `docs/DESIGN.md` | `credential_record_integrity_limitation.rs` | Statut explicite, pas de revendication matérielle | M |
| **1A-03** | Backup B : plus de `Verified` sur 32 octets ; état `SIMULATED` jusqu'à livraison d'E6, puis Backup B réelle. | `orchestrator.rs`, Stage 8, UI | `backup_b_simulated_labeled.rs`, `closure_refuses_fake_backup.rs` | UI/rapport sans fausse vérification | M |
| **1A-04** | Secret d'export : empêcher l'écrasement du handle généré. | `submit_secret_ui`, `auth_and_secrets.rs` | `export_secret_staging_guard.rs` | Aucun remplacement silencieux | S |
| **1A-05** | UI recovery : rafraîchir la projection après erreur. | `cockpit-app.ts`, tests | `recovery_banner_after_error.spec.ts` | Écran recovery visible | S |
| **1A-06** | `Partial` → `Incomplet` ; retirer la formule de priorité inventée. | `sim_ports_and_alfred.rs`, `rules_engine.rs` | `partial_not_valide.rs`, `no_invented_priority_formula.rs` | Conforme V1–V3 | M |
| **1A-07** | Activation : recheck gardes/temps avant commit. | `orchestrator.rs`, `stage3_activation.rs` | `activation_guards_before_commit.rs` | Aucun commit si bloqué | M |

### 3.2 G-01 à G-08 (IDs officiels)

| ID | Contenu | Livrable | Tests | Gate | Effort |
|---|---|---|---|---|---|
| **G-01** | Registre détaillé contrôle→règle→faits→preuve→résultat→priorité pour les 50 contrôles. | `docs/aak/g01/AAK_G01_Registre_v1.md`, `rules/v1/g01.toml` | `g01_every_control_has_rule_or_na.rs`, `g01_priority_derivation.rs` | 50 contrôles couverts ou N/A motivé | XL |
| **G-02** | Adaptateurs multi-OS : commandes/API, parseurs, délais, arrêt sûr. | `docs/aak/g02/AAK_G02_Adaptateurs_v1.md`, `aak-collectors-real` | `g02_os_matrix.rs`, `g02_parser_fixtures.rs` | Chaque adaptateur a un statut | L |
| **G-03** | Persistance/récupération : protocole transactionnel complet, crash/concurrence. | `docs/aak/g03/AAK_G03_Persistance_v1.md` | `g03_crash_points.rs`, `g03_concurrency.rs` | Aucun commit perdu, zéro rejeu | L |
| **G-04** | Crypto interne/matériel : vérificateurs, A/B, composants. Choix cryptographiques provisoires, la couche pouvant changer (OD-12). | `docs/aak/g04/AAK_G04_Crypto_v1.md` | `g04_verifier_integrity.rs` | Décision production/1A-02 | M |
| **G-05** | Budget de finalisation : estimations/réservations. | `docs/aak/g05/AAK_G05_Budget_v1.md` | `g05_size_accounting.rs` | Aucune troncature silencieuse | M |
| **G-06** | Dossiers non validés : 12 mois après dernière activité, exception recette limitée aux dossiers produit non validés ; aucune conservation des données d'expérimentation après la campagne (OD-10). | `docs/aak/g06/AAK_G06_Retention_v1.md` | `retention_12_months_last_activity.rs`, `recette_exception.rs` | Politique calculée, purge simulée | M |
| **G-07** | Matrice de traçabilité exigences→fonctions/tests. | `docs/aak/g07/AAK_G07_Tracabilite_v1.md` | `g07_requirement_links.rs` | Toutes les exigences mappées | M |
| **G-08** | Qualification : plans/campagnes matérielles/crypto/métier. | `docs/aak/g08/AAK_G08_Qualification_v1.md`, `reports/v1/acceptance` | `g08_campaign_results.rs` | Résultats exécutés et revus | L |

### 3.3 Lot D (IDs officiels)

| ID | Objectif | Dépend de | Fichiers | Tests | Gate | Effort |
|---|---|---|---|---|---|---|
| **D0** | Cadrage/contrats : catalogue d'opérations, IDs, statuts OS, aucun littéral métier hors catalogue. | 1A-07, G-02 | `aak-ports/operation.rs`, `aak-collectors-real/catalog.rs` | `catalog_ids_unique.rs`, `collector_os_matrix.rs` | Tout collecteur déclare son statut | M |
| **D2** | Réseau : NET00–NET08, ScopeGuard, plans séparés, NET07 passif. | D0 | `aak-adapters-sim/network/*`, `aak-core/network/*` | `scope_guard_rejects_public_or_ambiguous.rs`, `net07_zero_packets.rs`, `discovery_plan_approval.rs` | Aucune émission avant verrou | L |
| **D3** | Contrôles R-01–R-24, R-20 séparé, auto-rattachement, NOM-PC-V1. | D2, G-01 | `aak-adapters-sim/network/controls.rs`, `aak-core/asset/*` | `auto_attach_requires_hostname_hwid.rs`, `ambiguous_candidate_human.rs`, `display_name_unique.rs`, `r20_separate_approval.rs` | Aucune inclusion automatique | XL |
| **D4** | Catalogue de règles versionné, chargement/hash, branchement D5. | G-01, 1A-06 | `aak-core/rules/*`, `rules/v1/*` | `rules_registry.rs`, `rules_hash.rs`, `rule_literals_clean.sh` | Aucun résultat métier hors règles | L |
| **D5** | Manifeste de capacités par fonction/OS/version/arch. | D0, 1A-07 | `aak-ports/capability.rs`, `capabilities/v1/manifest.json` | `capability_manifest_complete.rs`, `no_available_verified_without_evidence.rs` | Manifeste honnête | M |
| **D6** | Validation sur Windows 11 26H2 x64 (OD-5) : build, smoke, H-01–H-26, réseau/EC selon scope. | D3, D4, D5 | `scripts/verify-windows.ps1`, `reports/v1/windows/*` | `windows_smoke.ps1`, `windows_collectors.rs` | Résultats sur build identifiée | L |

### 3.4 Lot E (IDs officiels)

| ID | Objectif | Dépend de | Fichiers | Tests | Gate | Effort |
|---|---|---|---|---|---|---|
| **E1** | Remédiations EC réelles (REM-01 à REM-06, OD-7) : E1a qualification, E1b exécution, E1c vérification. | D6, G-02/G-08, backends exacts REM-03/REM-05 | `aak-core/remediation/*`, `aak-adapters-sim/executor.rs` | `ec_qualification.rs`, `prestate_digest.rs`, `approval_single_use.rs`, `success_requires_reread.rs` | EC bornées, relecture obligatoire | L |
| **E2** | Décisions/plan d'action : constats→actions, acceptation risque, refus/report. | E1, G-01 | `aak-core/action/*`, UI E7 | `action_requires_confirmation.rs`, `risk_acceptance_director_only.rs` | Traçabilité acteur/motif | M |
| **E3** | Rapport réel : candidat figé, couverture, réserves, règles, décisions. | D3/D4, G-01 | `aak-core/report/*`, UI E8 | `report_blocked_below_70.rs`, `candidate_ruleset_digest.rs`, `coverage_recomputed.rs` | Rapport non validable sous seuil | L |
| **E4** | Export T1–T7 : plan, aperçu, approbation, génération, signature Ed25519 `TEST`, chiffrement des remises externes, publication, relecture ; lecteur-vérificateur T1.1. | E3 | `aak-export/*`, `aak-core/export/*` | `t1_t7_manifest.rs`, `preview_equals_published.rs`, `published_verified_reread.rs`, `redaction.rs`, `signature_test_only_labeled.rs`, `external_delivery_always_encrypted.rs`, `no_clear_fallback.rs`, tests lecteur (2.7) | Publication vérifiée ou échec explicite ; aucune remise externe en clair ; lecteur vérifié sur les combinaisons qualifiées | XL |
| **E5** | Secret de remise : cycle complet Export v2 (60 s par révélation, 600 s, 4200 s, inactivité 600 s), canal séparé, jamais sérialisé. | E4 | `aak-core/secret_reveal.rs`, UI | `secret_reveal_max_60s.rs`, `secret_end_bounds_600_4200.rs`, `secret_inactivity_600s.rs`, `secret_never_serialized.rs` | Secret jamais dans B ni dans les journaux | M |
| **E6** | Backup B réelle : snapshot + livrables, hors secret, manifeste + SHA-256, écriture puis relecture, test de restauration ; données `TEST` uniquement ; point B différé et absence de protection déclarée (OD-12). Format de B versionné, avec champ `protection_status`, pour qu'un changement de couche cryptographique n'impose pas de migration implicite. | E5, 1A-03 | `aak-core/backup.rs`, adaptateur de support B | `backup_manifest_roundtrip.rs`, `backup_excludes_secrets.rs`, `backup_reread_sha256.rs`, `backup_restore_test.rs`, `backup_point_b_deferred_labeled.rs` | B vérifiée par relecture ; aucune protection non livrée annoncée | M |
| **E7** | Clôture V1 : gates, conservation G-06, plan de suppression vérifiée des données d'expérimentation (OD-10). | E6, G-06 | `aak-core/closure.rs`, `docs/aak/v1/*` | `closure_requires_all_gates.rs`, `retention_starts_last_activity.rs` | Clôture bloquée si gate manquant | M |

### 3.5 Lot F (IDs officiels)

| ID | Objectif | Tests/preuves | Gate | Effort |
|---|---|---|---|---|
| **F1** | Rejeu nominal macOS 27.2 + Windows 11 26H2 x64. | E2E `parcours-3-8.spec.ts`, rapport F1 | Parcours 3→8 rejoué | L |
| **F2** | Incidents prioritaires : UNKNOWN, retrait A, 3 échecs, 10 min, 72 h, export/backup interrompus, réseau refusé, IA locale indisponible. | `faults.rs`, rapport F2 | Chaque incident couvert | L |
| **F3** | Bilan de faisabilité + manifeste de capacités + plan de suppression. | `F3-bilan.md`, `capabilities/v1/manifest.json` | Chaque fonction classée | M |

### 3.6 Alfred (nouveau workstream)

Les identifiants AL-1 à AL-4 sont propres à ce plan ; le registre v2.1 les cite dans l'écart « Modèle IA final » sans en faire des identifiants de registre.

Références : référence générale §14 (boucle conversationnelle, collecte déclarative, explication de blocage réseau) et §29 (Alfred local et mode dégradé) ; `pseudocode-alfred-consolide-validations-conversation.md`. Décisions projet rappelées par la référence générale : moteur de règles déterministe + Laya local + LLM local, contrôleur Rust indépendant ; Laya avec poids signés sous ONNX Runtime ; LLM Gemma 4 E2B IT QAT, GGUF Q4_0, via llama.cpp embarqué ; texte seul en V1 ; repli déterministe si IA indisponible ou pression mémoire. Ces désignations ne prouvent ni la disponibilité des artefacts, ni leur licence, ni leur compatibilité.

| ID | Objectif | Dépend de | Tests | Gate | Effort |
|---|---|---|---|---|---|
| **AL-1** | Mode déterministe : présentation S01–S07, trois modes d'accompagnement, explications d'étape, de blocage et de résultat, sans IA, en français et en anglais. | P0 | `alfred_deterministic_all_stages.rs`, `presentation_modes.spec.ts` | Parcours complet utilisable sans IA | M |
| **AL-2** | Frontières : Alfred non autoritaire, aucune exécution libre, aucune valeur de secret, IPC local sans port exposé, aucun réseau. | AL-1, 2.10 | `alfred_never_receives_secret.rs`, `alfred_cannot_authorize.rs`, `alfred_offline_boundary.rs` | Zéro violation au scanner et aux tests | M |
| **AL-3** | IA locale supervisée : manifeste d'artefacts signé, vérification au démarrage, budget mémoire adaptatif, supervision, repli déterministe automatique. Branchements IA à fournir/qualifier (OD-8) ; état dépôt au 9 nov. 2026 : Alfred statique, aucun branchement IA local visible. Les tests ci-contre s'exécutent sans le modèle. | AL-2 | `ai_manifest_signature_required.rs`, `ai_unavailable_falls_back.rs`, `ai_memory_pressure_falls_back.rs` | Aucune substitution de modèle non qualifiée | L |
| **AL-4** | Qualification des artefacts IA, à partir de la réception du modèle final : empreintes, provenance, versions, licences, performances sur les configurations de référence ; statut dans le manifeste de capacités. Aucun autre modèle n'est substitué pour avancer. | AL-3, G-08, modèle final | `capability_manifest_ai_entries.rs`, rapport AL-4 | IA `AVAILABLE_VERIFIED` seulement avec preuve | M |

État au 9 novembre 2026 (OD-8) : branchements IA à fournir/qualifier, modèle final non téléchargé ; état dépôt : Alfred statique. L'IA locale reste `SPECIFIED_NOT_DELIVERED` jusqu'à la sortie d'AL-4 ; la V1 complète peut être réceptionnée en mode déterministe si le modèle n'est pas qualifié à temps.

## 4. Séquencement

### 4.1 Jalons

| Jalon | Contenu | Critère de sortie |
|---|---|---|
| **M0 — Socle de vérité** | CONTEXT v2, ADR, contrats, testkit, scanner secrets, manifeste squelette ; mise à jour de `AGENTS.md`, `PLAN.md`, de la note et de la fiche Q0 selon le registre v2.1. | CONTEXT validé ; contrats figés ; scanner OK ; documents alignés sur le registre v2.1. |
| **M1 — Durcissement 1A** | 1A-01 à 1A-07, AL-1. | Tests 1A verts ; plus de fausse vérification de B ; UI recovery ; Alfred déterministe. |
| **M2 — Règles & couverture** | G-01 v1, G-02/G-03, D4, couverture, AL-2. | 50 contrôles tracés ; 70 % bloquant ; zéro littéral ; frontières d'Alfred testées. |
| **M3 — Collectes & réseau** | D0, D2, D3, D5, D6. | Matrice OS ; ScopeGuard ; NOM-PC-V1. |
| **M4 — Remédiations** | E1a/b/c (dont backends REM-03/REM-05), G-04, AL-3. | EC bornées ; relecture ; UNKNOWN ; branchements IA testés, repli déterministe vérifié. |
| **M5 — Finalisation** | E2–E7, G-05/G-06/G-07. | Rapport/export signé `TEST`/cycle du secret/B réelle/clôture. |
| **M6 — Réception** | F1–F3, G-08, AL-4 si le modèle final est disponible, 1A-02 si tranché. | Rejeu + incidents + bilan. |
| **M7 — Packaging démo** | Docs, ADR, PLAN, scénario. | Démo reproductible. |

### 4.2 Chemin critique

`M0 → M1 → M2 (G-01) → M4 (EC) → M5 (E4 export) → M6 → M7`.

- G-01 est le chemin critique n°1 : sans registre des 50 contrôles, D3/D4/E3 ne sont pas fiables.
- E4 (export T1–T7) est le chemin critique n°2 : convergence rapport/règles/redaction/approbation/signature/chiffrement/B.
- D3/D4 sont un chemin secondaire ; HOST_ONLY peut débloquer la démo si policy, avec réserves déclarées.
- La fermeture des backends REM-03 et REM-05 conditionne la campagne E1 complète ; un retard les maintient en AM sans bloquer les autres EC.
- La réception du modèle final conditionne AL-4, sans bloquer la réception en mode déterministe.

### 4.3 Parallélisation

| Piste | Contenu | Démarrage |
|---|---|---|
| A — Domaine/sécurité | 1A-01..07, contrats, testkit | Immédiat |
| B — Règles/couverture | G-01 → G-02/G-03, D4 | Immédiat (G-01 v0.1) |
| C — Collectes/réseau | D0 → D2 → D3 → D5 → D6 | D0 immédiat ; D6 sur Windows 11 26H2 |
| D — Finalisation | E3–E7 | E3 maquette dès G-01 v0.9 |
| E — UI/E2E | événements, écrans, Playwright, textes FR/EN | Immédiat sur mock |
| F — Réception/docs | F1–F3, ADR, manifeste | F1 préparé dès M1 |
| G — Alfred | AL-1 → AL-2 → AL-3 → AL-4 | AL-1 immédiat ; AL-4 à réception du modèle |

### 4.4 Premier incrément — P0 « Socle de vérité »

Livrables :
- `docs/CONTEXT.md` v2 (périmètre V1 complète, statuts, décisions OD-5 à OD-13, points ouverts OD-1 à OD-4).
- `aak-ports/src/{origin.rs,capability.rs}`.
- `aak-core/src/{transition.rs,commit.rs}`.
- `aak-testkit/src/{builders.rs,faults.rs,golden.rs}`.
- `scripts/scan-secrets.sh`.
- Tests `mission_transitions.rs`, `secrets_never_serialized.rs`, `event_origin_required.rs`, `capability_manifest_complete.rs`.
- UI : badge SIMULATED/TEST.

Valeur : la démo actuelle continue, mais chaque résultat devient traçable et les manques sont déclarés.

## 5. Décisions et points ouverts

### 5.1 Points techniques encore ouverts

| ID | Point | Impact | Défaut si non tranché |
|---|---|---|---|
| **OD-1** | 1A-02 Clé A trusted : software/hardware/token, présence, récupération. **Tranchée le 10 novembre 2026 : software d'abord, matériel spécifié.** | Affirmations de sécurité, manifeste. | `SOFTWARE_KEYSTORE_ONLY` / `SPECIFIED_NOT_DELIVERED` matériel ; `NOT_CLAIMED` attestation ; perte de A = nouvelle mission. |
| **OD-2** | Support OS minimal (H02), CVE hors produit (H23/R-17), H04-A pour les mises à jour, `SUPPORT_ENDED_NO_UPGRADE_PATH` P1. | H-02, H-04-A, cycle de vie. | Aucune base CVE ; H02 table minimale ; H23/R-17 non-goals exclus de la couverture. |
| **OD-3** | Builds exactes macOS 27.2 (26B123) / Windows 11 26H2 26300.9974, matériel physique ; compatibilité Windows 26H2 du Dell Pro Tower QCT1250 `NOT_VERIFIED`. | Manifeste « testée sur config identifiée ». | Déclarer la config réellement utilisée ; pas de statut non identifié ; campagne Windows bloquée jusqu’à vérification. |
| **OD-4** | Campagnes labo EC/réseau : labo isolé `192.168.50.0/24`, ER605 WAN down, TL-SG108E SPAN 7, NAS Synology, 4 imprimantes, Clonezilla/Time Machine. | E1/F2, statuts AVAILABLE_VERIFIED. | Configuration `PLANNED` ; installation/vérification avant campagne ; EC non labellisées restent SIMULATED_TEST_ONLY/SPECIFIED_NOT_DELIVERED. |

> `docs/aak/corpus/AAK_Export_v2.md` est présent et sert de source T1–T7 ; ce n'est pas un point ouvert.

### 5.2 Décisions produit du 9 novembre 2026 (registre v2.1, section 6.2)

| ID | Décision | Conséquences dans le plan |
|---|---|---|
| **OD-5** | Windows de référence : **Windows 11 26H2 x64**. Révise Q1 (23H2). | Version disponible depuis le 29 septembre 2026 ; fin des mises à jour le 10 octobre 2028 pour Home/Pro et le 9 octobre 2029 pour Enterprise/Education ([Microsoft — Windows 11 release information](https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information)). D6, F1 et la campagne E1 se font sur 26H2. macOS 27.2 (26B123) est la référence macOS (OD-15) ; macOS 15/26 restent au catalogue commercial, sans qualification. |
| **OD-6** | Parcours : **V3 conservé, V4 définitivement écartée**. | V3 est la seule référence pour les écrans, les transitions et le scénario de réception. |
| **OD-7** | Remédiations : **toutes les EC du catalogue** (REM-01 à REM-06). | Campagne E1 étendue à REM-03 et REM-05 après fermeture de leurs backends exacts. Les 15 AM restent manuelles et les 6 HV1 hors exécution ; macOS reste AM sans adaptateur qualifié. |
| **OD-8** | Alfred : **cible de branchements IA à fournir/qualifier**, modèle final non encore téléchargé. État dépôt au 9 nov. 2026 : Alfred statique. | IA `SPECIFIED_NOT_DELIVERED` jusqu'à AL-4 ; mode déterministe garanti ; aucun modèle de substitution. |
| **OD-9** | Interface **bilingue français/anglais**, bien qu'absente du corpus normatif. | Bilinguisme dans le périmètre et dans les critères de réception. À inscrire au registre comme décision produit. |
| **OD-10** | L'exception « preuves de recette » de Q8 vaut **uniquement pour les dossiers produit non validés**. | Aucune conservation des données d'expérimentation après la campagne (Q7, CV1-G). |
| **OD-11** | Lecteur-vérificateur T1.1 : **cible de la V1 complète** ; état dépôt au 9 nov. 2026 : non présent, à livrer en E4. | Intégré à E4, tests lecteur, disponibilité limitée aux combinaisons qualifiées. |
| **OD-12** | Backup B réelle **limitée aux données de laboratoire `TEST`**, absence de protection déclarée ; la couche cryptographique pourrait changer. | Format de B indépendant de la couche cryptographique ; choix de G-04 provisoires ; requalification ciblée en cas de changement (Export v2, qualification). |
| **OD-13** | Livrables (rapport, PDF, JSON, bundle) **en français**. | Seule l'interface est bilingue ; tests d'export de référence en français. |

### 5.3 Points restants

OD-1 est tranchée (software d'abord, matériel spécifié). OD-2 reste ouverte, OD-4 décidée, OD-3 fixée le 16 novembre 2026 ; suivi dans le registre v2.4, section 6.3. Inputs à fournir : compatibilité Windows 11 26H2 du Dell Pro Tower QCT1250, modèle IA final. Aucune table EOL/CVE.

## 6. Risques et mitigations

| Risque | Mitigation | Gate |
|---|---|---|
| G-01 retard/ambigu | Tranche verticale 3 contrôles, revue ingénierie ; extension aux 50 contrôles. | G-01 v0.9 avant M2 |
| Couverture gonflée | Formule entière, recomputation, tests 69,9/70, refus/inconnu au dénominateur. | `coverage_threshold.rs` |
| Backup B présentée comme protégée | B réelle vérifiée par relecture ; point B `DEFERRED` et limite de protection affichés (OD-12). | `backup_point_b_deferred_labeled.rs` |
| Export non conforme/fuite | Aperçu=publié, digest, relecture, approbation, redaction, chiffrement des remises externes, scanner. | `preview_equals_published.rs`, `redaction.rs`, `external_delivery_always_encrypted.rs` |
| Signature `TEST` prise pour une signature qualifiée | Statut `TEST_SOFTWARE` dans l'artefact, le rapport et le manifeste. | `signature_test_only_labeled.rs` |
| Windows divergent | Matrice OS, smoke, aucun AVAILABLE_VERIFIED sans preuve. | `capability_manifest_complete.rs` |
| Backends REM-03/REM-05 non fermés | Ces EC restent AM et sont déclarées non qualifiées ; aucune commande improvisée. | `unqualified_os_falls_back_to_am.rs`, manifeste |
| Fuite secrets | SecretString non sérialisable, SECRET_UI, compteurs, scanner ; Alfred hors secrets. | `scan-secrets.sh`, `alfred_never_receives_secret.rs` |
| Modèle IA final non disponible ou non qualifié à la réception | IA `SPECIFIED_NOT_DELIVERED`, repli déterministe automatique, aucune substitution de modèle ; réception possible en mode déterministe. | `ai_unavailable_falls_back.rs`, AL-4 |
| Changement de couche cryptographique | Format de B et des exports versionné ; requalification ciblée des tests crypto, signature et lecteur. | ADR crypto, G-04 |
| Textes non traduits | Test de complétude des clés français/anglais, aucun texte en dur. | `i18n_keys_complete_fr_en.spec.ts` |
| Régression TEST | Golden E2E, snapshots, flags. | `parcours-3-8.spec.ts` |
| UNKNOWN/rejeu | Machine à états, fautes, no-replay. | `no_replay_after_unknown.rs` |
| Règles en dur | Scan littéraux, résultats via moteur. | `check-rule-literals.sh` |
| 1A-02 non tranché | Statut explicite, pas de revendication. | Manifeste/ADR |

## 7. Critères de réception V1

- Parcours V3, étapes 3→8, sur macOS 27.2 + Windows 11 26H2 x64, sans édition manuelle.
- Interface complète en français et en anglais.
- Présentation S01–S07 et Alfred utilisables en mode déterministe ; branchements IA testés ; IA locale classée selon AL-4, `SPECIFIED_NOT_DELIVERED` si le modèle final n'est pas qualifié.
- Reprise après crash : dernier état confirmé, zéro rejeu.
- HOST_ONLY seulement si policy, réserves enregistrées.
- 50 contrôles : règle G-01 ou N/A motivé ; constat = rule_id + version.
- Rapport : ruleset version/digest ; seuil 70 % entier, réseau séparé, split réel/simulé.
- Scanner secrets propre sur snapshots/journaux/projections/rapport/exports/B.
- 3 échecs persistants ; 10 min ; 72 h non prolongées ; retrait A sûr.
- EC : REM-01 à REM-06 qualifiées sous Windows 11 26H2, ou déclarées non qualifiées avec motif ; exécution uniquement sur combinaisons qualifiées ; pré-état, approbation unique, relecture.
- T1–T7 : manifeste, digest, aperçu, publication relue ; signature Ed25519 `TEST` étiquetée ; remise externe chiffrée ; PUBLISHED_VERIFIED ≠ réception ; lecteur-vérificateur T1.1 livré et vérifié sur macOS 27.2 et Windows 11 26H2.
- Secret : cycle complet Export v2 (60 s par révélation, 600 s, 4200 s, inactivité 600 s).
- Backup B réelle : données `TEST` uniquement, manifeste + SHA-256, relecture, restauration testée, secrets exclus ; point B `DEFERRED` et absence de protection déclarés.
- Données d'expérimentation supprimées et suppression vérifiée en fin de campagne, sans exception de recette.
- F1/F2/F3 + manifeste de capacités + bilan.

La réception de la V1 complète ne vaut pas qualification de production ni autorisation de commercialisation.

## 8. Plan DOD

### 8.1 Ordre des documents

1. `docs/CONTEXT.md` v2 — Draft → Validated.
2. ADR-001..009 : capacités, règles, export (signature `TEST` et chiffrement), UNKNOWN/recovery, Windows 11 26H2, Backup B/point B, confiance Clé A, Alfred (déterministe/IA), cycle du secret.
3. `docs/DESIGN.md` — architecture, modèle, ports, règles, couverture, export, EC, Alfred, UI, DOD.
4. `docs/PLAN.md` — phases P0..P11, 3–5 fichiers, tests nommés, Draft → Validated.
5. `rules/v1/`, `capabilities/v1/`, `reports/v1/acceptance/` — données/preuves.
6. `check-plan-gate.sh` avant chaque phase.

### 8.2 Phases Rust

| Phase | Contenu | Fichiers | Tests |
|---|---|---|---|
| P0 | Contrats/provenance/capability/testkit | `aak-ports/{origin,capability}.rs`, `aak-core/{transition,commit}.rs`, `aak-testkit/lib.rs` | `mission_transitions.rs`, `event_origin_required.rs` |
| P1 | 1A-01..07 | `volume_store_and_key.rs`, `auth_and_secrets.rs`, `orchestrator.rs`, `cockpit-app.ts` | tests 1A |
| P2 | G-01 règles (50 contrôles) | `aak-core/rules/*`, `rules/v1/*` | `rules_registry.rs`, `rules_engine.rs` |
| P3 | Couverture | `aak-core/coverage.rs`, `report/coverage.rs` | `coverage_threshold.rs` |
| P4 | UNKNOWN/recovery | `aak-core/{commit,recovery}.rs`, `testkit/faults.rs` | `commit_outcomes.rs`, `no_replay_after_unknown.rs` |
| P5 | Export T1–T7, signature `TEST`, chiffrement, cycle du secret, lecteur T1.1 | `aak-export/*`, `aak-core/secret_reveal.rs`, lecteur (emplacement à décider) | `t1_t7_manifest.rs`, `preview_equals_published.rs`, `external_delivery_always_encrypted.rs`, `secret_end_bounds_600_4200.rs`, `reader_axes_displayed_separately.rs` |
| P6 | EC | `aak-core/remediation/*`, `adapters-sim/executor.rs` | `remediation_guard.rs` |
| P7 | B réelle/rétention/clôture | `aak-core/{backup,retention,closure}.rs` | `backup_manifest_roundtrip.rs`, `backup_restore_test.rs`, `retention_12_months_last_activity.rs` |
| P8 | Windows/capacités | `collectors-real/windows/*`, `capabilities/v1/*`, `verify-windows.ps1` | `capability_manifest.rs` |
| P9 | Alfred (AL-1 à AL-3) | emplacement à décider (2.1) | `alfred_deterministic_all_stages.rs`, `alfred_never_receives_secret.rs`, `ai_unavailable_falls_back.rs` |
| P10 | UI/E2E, bilinguisme | `src-tauri/events.rs`, `src-ui/e2e/*` | E2E nominal, `i18n_keys_complete_fr_en.spec.ts` |
| P11 | F1–F3, AL-4 si modèle disponible, docs | `reports/v1/acceptance/*` | F1/F2/F3 |

### 8.3 Gates

1. `check-plan-gate.sh` (`Status: Validated`, phase visée).
2. `rust-verify.sh` (fmt, clippy -D warnings, test, doc).
3. `scan-secrets.sh`.
4. `check-rule-literals.sh`.
5. `check-capabilities.sh`.
6. Review : zéro BLOCKING/IMPORTANT.
7. Mise à jour F1/F2/F3 et PLAN avant phase suivante.

### 8.4 Choix DOD

- Conserver les SoA validées pour couverture/réseau ; AoS/Vec pour le domaine hétérogène.
- Zéro-copy : `&[Evidence]`, `&str`, `Arc<str>` ; rendu d'export sur `Report` figé.
- Ordre déterministe : `BTreeMap` pour manifestes/rapport ; `Vec` trié ailleurs.
- Pas de structure custom sans mesure ; justifier toute déviation dans DESIGN.
- Pas de `#[repr(C)]` sans FFI critique.
- Hot/cold split : session/index en mémoire ; payloads de preuves dans le vault froid.

## 9. Conclusion

La V1 complète n'est pas « plus de simulations » : c'est le même parcours avec **chaque affirmation vérifiable**. Les deux leviers décisifs restent **G-01** (registre des 50 contrôles) et **E4** (pipeline export T1–T7, signé et chiffré). Le premier pas est **P0 « Socle de vérité »**. Les arbitrages produit sont rendus : Windows 11 26H2, parcours V3, toutes les EC du catalogue, IA locale à qualifier en attente du modèle final, interface bilingue, lecteur T1.1 à livrer en E4. Les livrables restent en français, et les décisions sont inscrites au registre v2.1.

## 10. Après la V1 complète — sujets du passage en production

Cette section ne fait pas partie du périmètre du plan. Elle rend explicite le lien entre la V1 complète et une version commercialisable, sans ajouter de décision. Chaque sujet devra être traité dans un dossier de transition distinct.

### 10.1 Blocages de production déjà identifiés dans le corpus

| Sujet | Référence |
|---|---|
| Contrat de bootstrap de production | Registre v2.1, OPEN-BOOTSTRAP / OPEN-PRECODE |
| Point B réel : chiffrement interne A/B, récupération matérielle ; choix de la couche cryptographique définitive (OD-12) | Registre v2.1, Q2 ; référence générale §12 et §22 ; G-04 |
| Temps qualifié (`AuthenticatedHardware`) pour 72 h, horodatages et rétention | Registre v2.1, Q-012 et OPEN-RETENTION-12M |
| Signature matérielle Ed25519 et attestation de A | Registre v2.1, E4 signature ; référence générale §12 |
| Qualification physique du journal et du stockage flash | Registre v2.1, Q-019 |
| Matériel A/B : fournisseurs, modèles, firmwares, anti-rollback | Export v2 §13 ; référence générale §28 |
| Bases EOL, CVE et OUI, et leur mise à jour hors ligne | Registre v2.1, D4 et Q10 ; référence générale §28 |
| Plateforme de commande, CGU/CGV, signature électronique, licence embarquée | Parcours V3, étapes 1 et 2 ; référence générale §10 |
| Infrastructure éditeur : signature des mises à jour et rotation des clés, paquets de confiance, attestations, autorisations signées de réinitialisation du code dirigeant | Référence générale §11 (25.9), §12 et §13 (22) |
| Reconditionnement : retour, chaîne de possession, reset constructeur qualifié | Référence générale §24 |
| Qualification complète et manifeste de la configuration livrée (binaires, modèles IA, bibliothèques, SBOM) | Référence générale §27 et §28 ; G-08 |

### 10.2 Obligations externes non couvertes par le corpus

À confirmer par un juriste ; aucune analyse n'existe à ce jour dans le projet.

- **Cyber Resilience Act (règlement (UE) 2024/2847)** : depuis le 11 septembre 2026, le fabricant d'un produit comportant des éléments numériques doit signaler les vulnérabilités activement exploitées et les incidents graves (alerte sous 24 h, notification sous 72 h, rapport final) ; les exigences essentielles, l'évaluation de conformité et le marquage CE s'appliquent à partir du 11 décembre 2027 ([Commission européenne — CRA summary](https://digital-strategy.ec.europa.eu/en/policies/cra-summary)). L'applicabilité au produit AAK (logiciel et clé physique) et sa classification restent à confirmer.
- **RGPD** : qualification des rôles et analyse d'impact pour les données collectées sur les postes et le réseau des clients.
- **Contrats** : CGU/CGV, responsabilité liée aux remédiations, assurance responsabilité civile professionnelle, licences des dépendances et des modèles d'IA.
- **Exploitation** : support, logistique des clés, mise à jour des bases, traitement des vulnérabilités du produit.
