# AAK — Plan d’implémentation production

**Statut** : `Validated` — `@Architect` et `@Review` ont validé le 27 novembre 2026 ; aucun `[BLOCKING]` ouvert. Conditions PR0 : arithmétique Windows 26H2, matrice finale par contrôle/OS, No-Go si la couverture 70 % n’est pas atteignable. Les décisions EP-1–EP-5 sont acceptées ; leur implémentation en PR6/PR7 et leur validation en PR8 gatent la release.
**Date** : 27 novembre 2026 ; import dépôt le 28 novembre 2026.
**Source de décisions** : `docs/DECISIONS.md`, `docs/aak/AAK_Decisions_2026-11-05.md` (v2.9), `docs/PRODUCTION-SCOPE.md`.
**Dépôt** : `/Users/tomwolf/Alfred/AuditKey`.

> **Addendum D20 (10 décembre 2026)** : le périmètre R6 inclut les 16 écrans, la 5e phase
> et la licence 365 j. Les mentions « étape 9 » et « licence » en non-goals/post-pilote sont
> remplacées pour R6 par `DECISIONS-D20-D28.md` et `R1B-PLAN.md`. Les autres phases PR0–PR8
> restent le cadre de productionnalisation.

> Ce document est le **plan de référence importé** dans le dépôt. Il ne modifie pas le code ; il décrit l’implémentation production, les phases, les ADR, les preuves attendues et les conditions d’exécution. Il est distinct du plan démonstrateur `docs/PLAN.md` (P0–P69).
>
> **Identifiants** : les phases sont `PR0`–`PR8` (distinctes des P0–P69 du dépôt). Les workstreams officiels restent `D0/D2–D6`, `E1`–`E7` et `F1`–`F3` : E1 EC, E2 actions, E3 rapport, E4 export/T1.1, E5 secret, E6 Backup B, E7 clôture. La protection `Clé A` est `EP-1`–`EP-5` ; les réponses du questionnaire sont `Q-*` et ne réutilisent pas les identifiants officiels.

---

## 1. Résumé exécutif

Le code existant couvre déjà le parcours 3 → 8, les ports, le noyau déterministe, le journal transactionnel, les règles versionnées et une partie de l’export/T1.1. Le **lecteur portable T1.1 CLI reste absent** (OD-11) et doit être livré en PR7, signé et inclus dans l’acceptance. Le programme restant est une **productionnalisation en 9 phases**, estimée **18–24 mois-ingénieur**. Le calendrier calendaire sera recalculé après PR0 en fonction des effectifs et des dépendances matérielles.

Le travail restant n’est pas l’UI : ce sont les **adaptateurs difficiles** (SMB2/RPC, handshakes DB, SMB signing, EC macOS), la **vérité de production** (temps plateforme, protection logicielle de `Clé A`, ancre de confiance, Backup B réelle, multi-missions/suppression) et la **preuve de release** (`check-production`, paquets signés, acceptance production).

### Définitions

- **`PRODUCTION_SUPPORTED`** : adaptateur réel borné, preuve sur un build identifié, acceptance passée, inclus dans le paquet signé. Un échec est un défaut.
- **`BEST_EFFORT`** : méthode bornée, mais peut retourner `UNAVAILABLE`, `INCERTAIN` ou `PARTIAL` selon OS/build/configuration. Le refus est explicite, motivé, visible. Jamais de simulation silencieuse ni de verdict inventé. Une **conclusion bornée**, même défavorable, compte comme **couverte** (pas conforme) ; un `UNAVAILABLE`/`INCERTAIN` sans conclusion ne compte pas.
- **`REFUSED_WITH_REASON`** : fonction délibérément non livrée (CVE, secure element, attestation matérielle, effacement absolu, auto-update silencieux). Oracle `R03` est `UNAVAILABLE(DEFERRED)`, pas un refus définitif.

### Chemin critique

```
PR0 Vérité production
  └─ PR1 test-harness
       ├─ PR2 Temps plateforme
       │    └─ PR3 Multi-missions / rétention / suppression
       ├─ PR4 Réseau R01–R24
       ├─ PR5 EC macOS + Windows
       └─ PR6 Protection Clé A (EP-1–EP-5)
            └─ PR7 Export / ancre / Backup B
                 └─ PR8 Release / acceptance
```

Chemin critique : **PR0 → PR1 → PR2 → PR3 → PR6 → PR7 → PR8**. PR4/PR5 peuvent se paralléliser avec PR3 ; PR6/PR7 restent sous un seul propriétaire (hiérarchie de clés et céremonie). PR6 intervient **après PR3** pour ajouter la couche de chiffrement.

---

## 2. Périmètre et non-goals

### In scope

- Parcours 3 → 8 sur une mission, sans édition manuelle.
- Catalogue hôte `H01`–`H26` (8 modules), macOS et Windows, best-effort.
- Réseau `R01`–`R24`, dont `R03`, `R23`, `R20` séparé.
- EC `REM01`–`REM06` **statuées** macOS et Windows : automatisées quand le mécanisme est vérifiable, refus motivé sinon (H-05 A).
- Export production, lecteur portable **T1.1 CLI minimal** (macOS + Windows), Backup B réelle, ancre de confiance externe.
- Multi-missions séquentielles, reprise, rétention 12 mois, suppression vérifiée.
- Protection logicielle `Clé A` (passphrase + Argon2id, RAM-only), MAC logiciel 1A-02.
- `test-harness` compile-time ; binaire production sans `TEST`/doublures/IPC de test.
- `check-production`, paquets macOS + Windows signés/notariés, acceptance production.
- Alfred statique local, sans LLM/réseau/shell/secrets.

### Hôte H01–H26

Les collecteurs `H01`–`H26` existent dans le dépôt avec des statuts **hétérogènes** : `IMPLEMENTED_UNTESTED` (dont H09 macOS depuis F2, 12 décembre 2026), `SPECIFIED` (`H11`), `UNAVAILABLE` (`H03` macOS, `H20` macOS, `H23`), `NOT_APPLICABLE_WITH_REASON` (`H15`, `H19`, `H21` macOS) ou `DECLARED` (`H26` : déclaration attribuée sans verdict, collecte/UI livrées) ; `H23` est hors produit. Le plan ne prévoit pas de réécriture complète : PR0 fige leurs statuts et refus, PR8 exécute l’acceptance. Les gaps Windows `H10`–`H26` et les réserves `H02/H03/H09/H11/H20` doivent être budgétés comme remédiation/acceptance.

### Non-goals

- Étape 9, cloud, télémétrie, auto-update silencieux.
- IA locale/LLM (OD-22), base CVE/matching (OD-17).
- Secure element, attestation TPM revendiquée, signature matérielle.
- Oracle `R03` (`UNAVAILABLE(DEFERRED)`), BYOD, Linux, mobile, multi-utilisateur concurrent.
- `PK-X25519-V1` **en émission** et l’export lié à une clé destinataire : hors périmètre production (H-02 B) ; la lecture/validation historique X25519 reste supportée, et Stage8 doit migrer explicitement vers `SECRET-SCRYPT-V1`.
- Effacement absolu / garantie physique.
- « Tous les builds passent tous les contrôles » : le périmètre est une **matrice de builds + statuts**, pas une promesse universelle.

### Interprétation de « tout le catalogue »

Chaque contrôle a : une entrée G-01/manifeste, une méthode bornée **ou** un refus motivé, une preuve persistée **ou** un statut explicite. La couverture 70 % s’applique aux couples `(poste inclus, contrôle applicable)` ; les refus/échecs/inconnus restent au dénominateur ; **un constat défavorable suffisamment prouvé compte comme couvert (pas comme conforme)** ; la couverture réseau est séparée et ne compense jamais.

### Matrice de builds

| Famille | Build de référence | Statut |
|---|---|---|
| macOS 27.2.1 | `26B131` | Référence, acceptance complète |
| macOS 27.2 | `26B123` | Catalogue, best-effort, non qualifiante (OD-18) |
| macOS 26 / 15 | build enregistré à l’acceptance | Catalogue, best-effort, non qualifiante |
| Windows 11 26H2 | `26300.9974` | **Cible d’acceptance, `TQ`** (build bloquée tant que non vérifiée) |
| Windows 11 25H2 / 24H2 / 23H2 | build enregistré à l’acceptance | Catalogue, best-effort, non qualifiante |

Un build hors matrice est `UNSUPPORTED_BUILD` avec motif. PR0 fige les **builds de référence** et la politique H-12 B ; les builds du catalogue sont enregistrés **à l’acceptance** (dernier patch disponible), pas figés à l’avance.

---

## 3. ADR et architectures clés

### ADR-001 — Modèle de production global

**Décision** : profils de build **compile-time**. Le profil `release` est compilé sans `test-harness` et force `EnvironmentMode::Production`, `CollectorMode::Real` (ou `Auto` résolu en réel), `NetworkMode::Real` ; il n’expose ni `inject_lab_incident`, ni `run_f1_replay`, ni les adaptateurs simulés. Le profil `test` active `test-harness` et conserve les tests Rust + 107 Vitest (comptage à réconcilier en PR0 : 451 exécutés, 452 attributs `#[test]`).

**Conséquences** : `aak-adapters-sim` doit être scindé ou module-gated ; `EnvironmentMode::Test` reste lisible dans les snapshots mais est refusé au boundary en release ; chaque gate de production est inventorié (PR0).

### ADR-002 — `test-harness`

**Décision** : feature `test-harness` en PR1, avec dépendance `aak-adapters-sim` **optionnelle** dans `src-tauri` (ou crate `aak-runtime` séparé) pour que le binaire release ne tire pas les doublures ; engagement de split `aak-runtime` / `aak-test-doubles` en PR3. En PR1 : modules de simulation et commandes de test `#[cfg(feature = "test-harness")]`, scan CI des symboles/chaînes interdits. En PR3 : extraction si le calendrier le permet.

**Commandes** : `cargo test --workspace --features test-harness` ; `cargo build --release` sans feature ; `cargo tree -e features` doit montrer l’absence de `test-harness` sur le binaire release.

### ADR-003 — Protection logicielle de `Clé A` (phase finale bloquante)

**Décision** : hiérarchie de clés.
- `KEK = Argon2id(passphrase, salt_mission, 64 MiB, t=3, p=1)` ; sel sur `A` (non secret).
- `MK` aléatoire 32 octets, enveloppée par `KEK` en XChaCha20-Poly1305, stockée sur `A`.
- Sous-clés HKDF : `K_mac`, `K_enc`, `K_sign`, `K_export`.
- `MK`/sous-clés en `Zeroizing`, `mlock` best-effort, zéroisation sur verrou/retrait/changement de rôle/exit.
- Aucun fichier de clé sur l’hôte, aucun Keychain/DPAPI, aucun cache de passphrase.
- 1A-02 : `HMAC-SHA256(K_mac, canonical_record)`.
- Limite : attaquant root/kernel, mémoire physique/cold boot non couverts ; revendication « protégée au repos et zeroizée en RAM », pas « inviolable ».

### ADR-004 — Horloge plateforme (H-01 validé — option B)

**Constat** : le TPM fournit un compteur anti-retour, pas une heure UTC signée ; Secure Enclave n’expose pas d’heure. Une attestation UTC stricte bloquerait macOS.

**Décision validée le 27 novembre 2026** : **option B**, `PLATFORM_ANCHORED_LOCAL_TIME` — l’app lit l’UTC **local**, enregistre `(utc, boot_id, compteur monotone)` et l’ancre avec une clé dédiée `K_time`, générée en PR2 et stockée sur `A` avec permissions restrictives, sans enveloppe cryptographique dédiée ; PR2 est `NON_PRODUCTION` pour les décisions d’horodatage critiques tant que PR6 n’a pas enveloppé `K_time` sous `K_enc` (migration sans rejeu). Vérification de continuité et d’anti-rollback. Aucune revendication d’UTC authentifiée ni d’attestation TPM/Secure Enclave. L’attestation stricte (option A) est écartée car elle bloquerait macOS.

**Conséquences** : `TimeConfidence::{LocalAnchored, Unavailable}` ; `Uncertain` n’est plus accepté en production ; si l’ancre ne peut être établie, `Unavailable` et refus des opérations `TIME_REQUIRED` ; matrice `TIME_REQUIRED` / `MONOTONIC_ONLY` ; un saut avant (72 h raccourci, rétention prolongée) est un risque documenté.

### ADR-005 — Export production, ancre, T1.1, Backup B

**Décision** : clé de signature organisationnelle Ed25519 par organisation, enveloppée par `K_enc`. **H-09 C** : ancre racine épinglée dans la release + paquets de rotation/révocation signés par une **autorité d’ancre distincte** de la clé d’export ; `TrustStore` ne s’auto-ancre plus. **H-02 B** : profil unique `SECRET-SCRYPT-V1` en émission — secret 32 octets CSPRNG base64url, scrypt N=2^18, le secret est l’unique clé de déchiffrement ; **pas d’émission** `PK-X25519-V1`, lecture/validation historique conservée ; `recipient_binding = UNBOUND`. T1.1 expose `signature`, `trust`, `time`, `freshness`, `disclosure=ENCRYPTED`, `os_build`, `encryption_profile=SECRET-SCRYPT-V1`. **H-03 B** : Backup B chiffrée de façon autonome — `K_B = Argon2id(passphrase_B, salt_B, 64 MiB, t=3, p=1)`, **passphrase B distincte de celle de `Clé A`** (perte indépendante documentée) ; manifeste signé par la clé organisation ; la clé organisation est **certifiée par l’ancre racine épinglée** dans la release (release par organisation ou paquet d’ancre signé), jamais auto-contenue dans B ; restauration sans `Clé A` ; B contient rapport/preuves/clôture, **jamais codes/credentials/secret**, et n’est pas une reprise de mission ; OD-12 v2 **décidé, publication PR0** ; point B `DEFERRED`.

### ADR-006 — EC macOS (H-05 validé — option A)

**Décision validée (H-05 A)** : commandes natives macOS, élévation ponctuelle, relecture indépendante ; `REM02/03/06` best-effort/refus si non vérifiable.
- `REM01` : `socketfilterfw` PF.
- `REM02` : XProtect/Gatekeeper best-effort ; refus si non configurable.
- `REM03` : `screensaver`/`sysadminctl`, alignement H14.
- `REM04` : `sysadminctl -GuestAccount off` / loginwindow.
- `REM05` : ARD `kickstart`, partage d’écran `launchctl`.
- `REM06` : ALF `--blockapp` ; PF refusé si non vérifiable.

**Décision validée le 27 novembre 2026** : **option A**. `REM01`/`REM04`/`REM05` sont `PRODUCTION_SUPPORTED` après acceptance macOS 27.2.1 ; `REM02`/`REM03`/`REM06` sont best-effort et retournent un refus motivé si le mécanisme n’est pas vérifiable. La promesse « toutes les EC automatisées sur les deux OS » est donc nuancée : toutes ont un statut, certaines sont refusées avec preuve.

### ADR-007 — `R03` et `R23` (H-04 validé — amendements OD-20/OD-27/OD-28 nécessaires)

- `R23` : codec SMB2 minimal `NEGOTIATE`, dialectes 2.0.2→3.1.1, parse `SecurityMode` (signing enabled/required), preuve SHA-256 ; SMB1-only → `UNAVAILABLE(SMB1_ONLY)`.
- `R03` : handshakes pré-auth MySQL/MariaDB (greeting), MSSQL (PRELOGIN), PostgreSQL (SSLRequest, verdict `INCERTAIN`), Oracle `UNAVAILABLE(DEFERRED)`, service inconnu `UNAVAILABLE`, jamais HTTP.
- `R20` : LLMNR + NBT-NS + mDNS, approbation séparée.
- **Décision validée le 27 novembre 2026 (H-04)** : ajout du service `database` et du champ `protocol` (`postgres`, `mysql`, `mssql`) ; Oracle `UNAVAILABLE(DEFERRED)` ; service inconnu refusé. Les amendements OD-20/OD-27/OD-28 et la mise à jour registre/manifeste/traçabilité restent à exécuter en PR0/PR4.

### ADR-008 — Gate release et acceptance

**Décision** : deux niveaux.
- `check-production` : fmt, clippy `-D warnings`, tests avec `test-harness`, build release sans feature, scan de symboles interdits, npm typecheck/test/audit, scan secrets, capacités, permissions Tauri, littéraux, `cargo audit`, SBOM.
- `check-release` : signatures macOS (`codesign`, `spctl`, `notarytool`, `stapler`), Windows (`signtool`), **CLI T1.1 signée/notariée**, smoke install/désinstall (app + CLI), checksums, absence de secrets.
- Acceptance production remplace G-08 : `docs/ACCEPTANCE-PRODUCTION.md`, preuves `reports/production/`, signataires Produit + Sécurité. Aucun `QUALIFIED` sans preuve.

### ADR-009 — Multi-missions

**Décision** : multi-missions **séquentielles**.
- Layout `A` v2 : `aak/volume.json`, `aak/index.json`, `aak/missions/<audit>/`, `aak/legacy/`.
- Une seule mission active ; 0 ou >1 mission préparée bloque l’entrée.
- Migration v1→v2 : intention, copie/fsync/relecture, quarantaine, reprise sans rejeu.
- Suppression confinée à `aak/missions/<audit>/`, plan approuvé, `DeletionRecord`, absence vérifiée ; jamais `volume.json`/`index.json`/autre mission.
- Missions `TEST` migrées = `TEST_ARCHIVED`, jamais ouvertes en production.

---

## 4. Phases PR0 → PR8

### PR0 — Socle de vérité production

**Objectif** : remplacer la vérité démonstrateur/G-08 par une vérité production/acceptance ; inventorier les gates.

**Livrables** : `docs/PRODUCTION-PLAN.md`, `docs/PRODUCTION-SCOPE.md`, `docs/ACCEPTANCE-PRODUCTION.md`, `docs/DECISIONS.md`, **manifeste capacités v2** (métadonnées build/famille/statut/refus ; migration runtime `capability.rs` en PR1), `scripts/check-production.sh` squelette, **registre v2.9** (amendements OD-12/14/18/20/21/27/28, Q-012/OPEN-RETENTION, Export v2/DESIGN pour H-02/H-03 et champs T1.1 `recipient_binding`/`os_build`/`encryption_profile`), **addendum de travail corpus** + mise à jour `docs/aak/corpus/README.md`/hashes (pas d’édition de la copie source), suppression/archivage **G-08 et `QUALIFICATION-STATUS.md`** avec mapping campagne → acceptance et mise à jour générateur/traçabilité/test d’acceptance, `inputs/v1-complete/od3-builds.toml` v2 (H-12), inventaire fichier/ligne des gates de production, **ratification signée des hypothèses H-06/H-10/H-11/H-14**, **matrice de couverture 70 % par contrôle/OS avec arithmétique macOS et Windows**.

**Fichiers** : docs production, `capabilities/v1/manifest.json` (métadonnées v2 ; `crates/aak-ports/src/capability.rs` en PR1), `scripts/check-production.sh`, `docs/PLAN.md`/`HANDOFF.md`/`CI.md`/`SECURITY.md`/`COVERAGE.md`/`DESIGN.md`/`QUALIFICATION-STATUS.md`, `docs/aak/AAK_Decisions_2026-11-05.md`, `AGENTS.md`, catalogues `AAK_Catalogue_Commandes_v2.md`/`AAK_Catalogue_Remediations_v2.md` **via addendum**, **addendum de travail corpus + mise à jour `docs/aak/corpus/README.md`/hashes** (ne pas éditer la copie source), `docs/aak/g07/traceability.toml` + `scripts/generate-g07.py` + `crates/aak-collectors-real/tests/acceptance_production.rs`, `inputs/...`.

**Dépendances** : aucune.
**Tests/sortie** : plan production importé et reconnu par le gate ; manifeste v2 valide ; `g07_requirement_links` passe avec acceptance ; **zéro référence active G-08/QUALIFICATION** (hors archive/historique) ; registre v2.9 + addendum corpus publiés ; `check-production` dry-run explicite ; builds de référence exacts et politique catalogue H-12 enregistrés ; conditions d’exécution H-07/H-08/H-13 documentées ; ratification H-06/H-10/H-11/H-14 consignée ; couverture 70 % calculée par OS, avec **No-Go** si le seuil n’est pas atteignable ; `check-all` conservé comme gate active jusqu’à PR8.
**Effort** : M.
**Risques** : taxonomie, builds introuvables, références G-08 résiduelles.

### PR1 — `test-harness` et binaire production

**Objectif** : exclure `TEST`, doublures, IPC de test et le rejeu F1 du binaire release ; conserver tous les tests.

**Livrables** : feature `test-harness` ; modules/commandes `#[cfg]` ; release force Production/Real ; UI sans sélecteur `TEST` ; CI build release sans feature + scan symboles ; décision split PR3.

**Fichiers** : workspace/Cargo, `aak-adapters-sim`, `src-tauri/Cargo.toml`, `lib.rs`, `commands.rs`, UI types/render.

**Dépendances** : PR0.
**Tests/sortie** : release build OK ; tests avec feature OK ; `strings`/`cargo tree` sans symboles de test ; mission production refuse `Simulated`.
**Effort** : L.
**Risques** : features Cargo, tests dépendants de `Simulated`, commande oubliée.

**Décision PR1** : `aak-adapters-sim` reste une dépendance de production car elle porte le
stockage réel et l'horloge hôte ; les doublures, incidents et commandes de laboratoire sont
gatés par `test-harness`. Le split `aak-runtime` / `aak-test-doubles` est livré : `aak-test-doubles` porte le
vocabulaire d'incidents et les doubles réseau/host/rémédiation ; il est absent du graphe
release, et `src-tauri` cfg-gate le champ réseau simulé. Le runtime garde volume, auth,
temps, policy et Alfred.

### PR2 — Temps plateforme

**Objectif** : temps de production explicite, attesté ou refusé ; plus d’horloge hôte silencieuse.

**Livrables** : modèle `TimeAttestation`/`TimeConfidence` ; clé dédiée `K_time` stockée sur `A` avec permissions restrictives (pas de TPM/SE requis) ; PR2 `NON_PRODUCTION` pour l’horodatage critique tant que PR6 n’est pas livré ; matrice `TIME_REQUIRED`/`MONOTONIC_ONLY` ; gates ; UI source/qualité ; migration `K_time` sous `K_enc` en PR6.

**Fichiers** : `crates/aak-ports/src/time.rs`, `sim_ports_and_alfred.rs`, `platform_time.rs` (nouveau), `stages.rs`, `stage7.rs`, `closure.rs`/`lifecycle.rs`.

**Dépendances** : PR1 + ADR-004 validé (H-01, option B).
**Tests/sortie** : refus `Unavailable` si `TIME_REQUIRED` ; anti-rollback et discontinuité ; risque de saut avant documenté ; permissions `K_time` sur `A`, aucune copie hôte ; verrou 10 min/secret 60 s sans UTC ; sonde macOS/Windows avec raison ; migration `K_time` sous `K_enc` testée en PR6.
**Effort** : M.
**Risques** : ancre logicielle non matérielle, saut avant, Q-012/OPEN-RETENTION à amender.

**Implémentation PR2** : `aak-adapters-sim/src/platform_time.rs` ; `K_time` dans `aak/time.key` (`0600`), ancre `aak/time_anchor.bin` HMAC-SHA256, `TimeConfidence::LocalAnchored`/`Unavailable`, refus des opérations `TIME_REQUIRED` sur ancre absente/altérée/recul. La release reste gatée par l'enveloppe `K_enc` en PR6.

### PR3 — Multi-missions, reprise, rétention, suppression

**Objectif** : A5 complet sans casser `Clé A`.

**Livrables** : layout A v2, registre missions, migration v1→v2, commandes list/open/archive/purge, UI, rétention 12 mois, purge confinée, **matrice des emplacements** (A, temporaires, exports, copies client/B), **absence de legal hold en V1** (limitation documentée/signée), **split `aak-runtime`/`aak-test-doubles` si non réalisé en PR1**, reprise sans rejeu ; **activation production de la rétention/purge gatée par PR6** (ancre `K_time` protégée).

**Fichiers** : `volume_store_and_key.rs`, `mission_registry.rs` (nouveau), `lifecycle.rs`, `missions.rs` (nouveau), `commands.rs`/`ipc_dto.rs`, `deletion.rs`/`retention.rs`.

**Dépendances** : PR2 ; PR6 intervient après PR3 pour ajouter le chiffrement (pas de dépendance circulaire).
**Tests/sortie** : migration deux crash points, zéro perte ; deux missions, purge de l’une, l’autre intacte ; refus sans Directeur/temps/plan ; activation production refusée avant PR6 ; rétention 29 février ; confinement.
**Effort** : XL.
**Risques** : migration, destruction, verrou, snapshots.

**Implémentation PR3** : `src-tauri/src/mission_registry.rs` (layout v2, index, migration
idempotente, archive), `src-tauri/src/orchestrator/missions.rs` (autorisation de purge
Directeur + temps + plan confiné), commandes `list_missions`/`archive_mission`/`purge_mission`,
liste UI et rétention `LAST_ACTIVITY` + 12 mois. Le split `aak-runtime`/`aak-test-doubles`
est livré en PR3.1 (`aak-test-doubles` hors runtime release).

### PR4 — Réseau R01–R24

**Objectif** : `R01`–`R24` avec preuve, verdict honnête, refus motivé (`R17` hors produit) ; R03/R23/R20/R01.

**Livrables** : `R01` codec SMB2 (`NEGOTIATE`, `SESSION_SETUP` anonyme, `TREE_CONNECT IPC$`) ; `R23` **`NEGOTIATE` seul** ; `R03` DB PostgreSQL/MySQL/MSSQL ; Oracle `UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)` ; R20 LLMNR/NBT-NS/mDNS ; R24 Wi-Fi ; parseurs stricts ; approbations ; couverture.

**Fichiers** : `network_real/mod.rs`, `smb2.rs` (nouveau), `db_handshake.rs` (nouveau), `parsers.rs`, `aak-ports/src/network.rs`, `stage6_network.rs`/`target_list.rs`.

**Dépendances** : PR1, ADR-007 validé (H-04) ; amendements OD-20/OD-27/OD-28 à exécuter en PR0/PR4.
**Tests/sortie** : fixtures SMB2/DB, SMB1 refusé, R20 flags, R03 service inconnu, scope/approval ; R18/R19 restent dans la couverture réseau, jamais dans la couverture hôte.
**Effort** : XL.
**Risques** : SMB2/RPC, faux positifs DB, R01 partiel, Windows sans labo.

**Implémentation PR4** : `network_real/smb2.rs` (`NEGOTIATE`, `SecurityMode`, `SESSION_SETUP`
anonyme et `TREE_CONNECT IPC$`), `network_real/db_handshake.rs`
(PostgreSQL/MySQL/MSSQL), `R23` activé avec `R01`, `R03` activé par le service `database` et
le champ `database_protocol`, `R20` étendu LLMNR/NBT-NS/mDNS, `R24` conservé. Limites : `R01`
teste le null-session via `SESSION_SETUP`/`TREE_CONNECT` et distingue refus protocolaire
prouvé et absence de preuve ; l'approbation `R20` est câblée par cible dans l'UI et le backend.

### PR5 — EC REM01–REM06 macOS/Windows

**Objectif** : statuer et automatiser les 6 EC sur les deux OS quand le mécanisme est vérifiable, avec pré-état, approbation unique, relecture, rollback, preuve ; `REM02/03/06` macOS best-effort/refus.

**Livrables** : split remediation, plans Windows/macOS, élévation ponctuelle, relecture, rollback, alignement H13/H14, `EcTargetParams` macOS, support honnête ; **machine réelle Windows jetable** avec snapshot/rollback et compte test (H-13 A).

**Fichiers** : `remediation_real.rs`, `remediation_macos.rs` (nouveau), `ec_exec.rs`, `aak-ports/src/remediation.rs`, `orchestrator/ec.rs`, `m04_identity_collectors.rs`.

**Dépendances** : PR1/PR2, ADR-006 validé (H-05, option A).
**Tests/sortie** : tokens/cibles refusés, approbation consommée, pré-état divergent refusé, relecture décide, rollback vérifié, élévation refusée sans écriture, fixtures, acceptance machine réelle.
**Effort** : XL.
**Risques** : élévation macOS, REM02/03/06 ambigus, tests destructifs.

**Implémentation PR5** : adaptateur macOS `remediation_macos.rs` (`socketfilterfw` REM01,
`sysadminctl -guestAccount` REM04, `launchctl disable com.apple.screensharing` REM05, lecture
JSON et relecture indépendante) ; cibles `MacOsFirewall`/`MacOsGuestAccount`/
`MacOsRemoteManagement` (kinds 7–9) ; `REM02/03/06` macOS refusés avec
`EC_MACOS_NOT_VERIFIABLE` ; `REM03/05` Windows restent `SPECIFIED_NOT_DELIVERED`/AM.
La production reste refusée tant que le profil qualifié n'est pas activé après acceptance.

### PR6 — Protection logicielle `Clé A` (EP-1..EP-5), 1A-02, code

**Objectif** : implémenter la protection bloquante et le MAC logiciel.

**Livrables** : hiérarchie KEK/MK/sous-clés, **enveloppe de `K_time` sous `K_enc`** (migration PR2), record credentials v2 HMAC, coffre clé export, flux passphrase **distincte du code dirigeant** (entropie minimale, rotation, perte), `CODE_STRENGTH_V1` production, menace B7, migration/refus TEST.

**Fichiers** : `key_a_protection.rs` (nouveau), `auth_and_secrets.rs`, `volume_store_and_key.rs`, `lifecycle.rs`, `commands.rs`/`secret-ui.ts`, `aak-ports/src/ports.rs`/`aak-core/src/policy.rs`.

**Dépendances** : PR3, PR2, ADR-003.
**Tests/sortie** : vecteurs Argon2id, mauvais mot de passe, rotation/re-wrap, migration/enveloppe `K_time` sans perte, HMAC altéré, aucun fichier clé hôte, zéroisation, passphrase après restart, code 12/2/mots faibles, mission TEST refusée en production.
**Effort** : L.
**Risques** : UX passphrase, performance, perte, wrapping export.

**Implémentation PR6 (socle)** : `key_a_protection.rs` avec `KEK = Argon2id(passphrase, sel,
64 MiB, t=3, p=1)`, `MK` aléatoire, enveloppe XChaCha20-Poly1305 liée à `audit_id`/`key_a_id`,
HKDF `K_mac`/`K_enc`/`K_sign`/`K_export`, rotation de passphrase, scellement `K_time` et
graine d'export. `VolumeAuthSecretAdapter` écrit des records v2 HMAC-SHA256 et migre les v1 à
la première lecture. `PlatformTimeAdapter::new_protected` scelle `time_key.sealed` et migre
`time.key`. `OpenDirectorCodeMinimumLength` est résolu à 12 en production.
PR6.1 livre la session de déverrouillage : la passphrase est saisie via `SECRET_UI`
(`submit_key_passphrase`), `create_mission` initialise l'enveloppe et `open_mission` la
déverrouille avant toute construction de l'orchestrateur. En production, aucune mission ne
peut être créée ou ouverte sans enveloppe déverrouillée (`KEY_PROTECTION_REQUIRED` /
`KEY_PASSPHRASE_REQUIRED`). Le minimum de passphrase est fixé à 16 octets + `CODE_STRENGTH_V1`. Les missions de production antérieures à PR6 avec credentials v1 sont migrées à l'ouverture ; une enveloppe absente avec un record v2 ou un `time_key.sealed` est refusée (`KEY_PROTECTION_ENVELOPE_MISSING`) pour ne jamais écraser une clé perdue.

### PR7 — Export production, ancre, T1.1, Backup B

**Objectif** : export signé/chiffré/ancré, T1.1, Backup B réelle.

**Livrables** : clé organisation enveloppée, ancre externe, gates export, chiffrement `SECRET-SCRYPT-V1` uniquement, cycle de vie 60/600/4200/600, **lecteur portable T1.1 CLI minimal** (OD-11, macOS + Windows) avec `UNBOUND`, canal de distribution de l’ancre publique, Backup B v2 chiffrée standalone.

**Fichiers** : `aak-export/src/trust.rs`, `lib.rs`/`age_profile.rs`, `orchestrator/export.rs`, `aak-core/src/backup.rs`, `orchestrator/closure.rs`, **CLI T1.1 portable** (`crates/aak-export/src/bin/aak-verify.rs` ou binaire dédié) + UI T1.1 + schéma T1.1 (`recipient_binding`, `os_build`, `encryption_profile`).

**Dépendances** : PR2, PR6, ADR-005 ; H-02 B et H-03 B validés.
**Tests/sortie** : ancre absente/expirée/rollback/forgée refusée ; signature organisation ; PDF/JSON chiffrés `SECRET-SCRYPT-V1` ; `recipient_binding=UNBOUND` ; cycle 60/600/4200/600 ; mauvais secret/troncature/altération ; **aucune émission X25519** (lecture/validation historique testée) ; lecteur portable T1.1 vérifié ; B écriture/relecture/restauration sans `A` ; **B exclut codes/credentials/secret** ; passphrase B distincte de `Clé A` (perte indépendante) ; signature B vérifiée contre l’ancre racine épinglée hors B, avec certificat organisation (release par organisation ou paquet d’ancre signé) ; clé auto-signée dans B refusée ; budget scrypt export + Argon2id B.
**Effort** : XL.
**Risques** : remise humaine/faiblesse du secret, perte irrécupérable, mémoire scrypt, provisionnement ancre, protection B.

**Implémentation PR7/7.1** : `stage8_publish` construit désormais un paquet
`SECRET-SCRYPT-V1` avec `UNBOUND`, `os_build`, signature organisation et ancre T3 ; le contenu
est déchiffré et vérifié en RAM **avant** masquage, puis `content-proof.json` permet la
vérification d'enveloppe après masquage. Le lecteur portable `aak-verify` est testé de bout en
bout. `backup_v2.rs` fournit Argon2id 64 MiB/t=3/p=1 + XChaCha20-Poly1305, manifeste signé et
ancre hors B. `stage8_backup_and_close` accepte une passphrase `Backup B` dédiée et écrit le paquet v2
chiffré/signé. PR7.3 ajoute la clé organisation dérivée de `K_export`, l'ancre publique
`trust-anchor.json` dans le paquet, l'UI de passphrase Backup B et la livraison scrypt
`UNBOUND`. PR7.4 ajoute le runbook d'acceptance, le pin d'ancre de release
(`scripts/pin-release-anchor.sh`), le contrôle de build Windows exact et la preuve T1.1
anti-auto-ancre. Reste PR8 : acceptance réelle macOS/Windows et certificats.

### PR8 — Release engineering et acceptance

**Objectif** : paquets signés/notariés, gate reproductible, acceptance signée.

**Livrables** : `check-production`, `check-release`, workflows, signatures, packaging, acceptance, runbook, `verify-windows.ps1`, **remplacement de `check-all` par `check-production` après gate verte**, vérification de l’absence de `QUALIFICATION-STATUS` (supprimé en PR0).

**Fichiers** : scripts gate/release, workflows, `docs/RELEASE.md`, `docs/ACCEPTANCE-PRODUCTION.md`, `tauri.conf.json`/icônes.

**Dépendances** : PR0–PR7.
**Tests/sortie** : gate verte macOS/Windows, release sans feature, paquets vérifiés, smoke install/désinstall, acceptance signée, **SBOM CycloneDX** (`cargo cyclonedx` + `npm sbom`/`cyclonedx-npm`) signé/hashé, preuve d’identité de signature (certificat public/fingerprint + test de signature) Apple/Windows, preuves d’environnement Windows (VM CI pour tests hors LAN, machine réelle/VM bridgée sur VLAN isolé pour R01–R19/R23/R24, VLAN R20 ou réserve signée, machine réelle jetable EC), zéro secret.
**Effort** : L.
**Risques** : certificats/notarisation, facturation CI, icône/identité, acceptance hardware.

**Implémentation PR8 (socle)** : `build-release.sh` (binaires + manifest/SHA-256),
`generate-sbom.sh` (SBOM + `SHA256SUMS`), `verify-signatures.sh` (codesign/spctl ou
signtool, fail-closed), `pin-release-anchor.sh`, `check-production.sh --release` exigeant
SBOM, manifest release, acceptances, certificats, preuve de signature et preuve CI.
`docs/RELEASE.md` et `docs/ACCEPTANCE-RUNBOOK.md` documentent la cérémonie. PR8.1 ajoute le
build de référence exact, la clé organisation scellée sous `K_enc`, les champs T1.1 dans
l'UI et `package-release.sh` (DMG/MSI/NSIS). Les preuves réelles macOS/Windows et les
certificats restent externes.

---

## 5. Tracks transverses

- **Sécurité** : menace B7, céremonie de clé, revue avant PR6 et PR8, fuzzing parseurs/SMB/DB/export, `cargo audit`/`deny`, `npm audit`, SBOM, secrets, `SECRET_UI`.
- **Tests** : unités, intégration, E2E, acceptance OS réels, fixtures OS/builds, contract tests, crash tests, couverture informative, tests Rust + 107 Vitest conservés (comptage réconcilié en PR0), tests release sans feature.
- **Documentation** : scope, acceptance, release, ADR, mise à jour CONTEXT/DESIGN/PLAN/HANDOFF/CI/SECURITY/COVERAGE/AGENTS, registre v2.9, G-07 sans G-08, guides céremonie/ancre/installation/support.
- **Migration** : missions `TEST` archivées, layout v1→v2, credentials v1→v2, anciens exports `TEST` non lisibles en production, refus explicite des formats inconnus.
- **CI/release** : GitHub Actions macOS/Windows, `contents: read`, actions SHA, pas de self-hosted, `check-all` conservé jusqu’à PR8 puis `check-production` sans secrets + `check-release` protégé, release tag, paquets signés, pas d’auto-update.
- **Packaging** : icône 1024 px, DMG/MSI/NSIS, **CLI T1.1**, hardened runtime, notarisation, Authenticode, désinstallation, WebView2, zéro secret dans l’artefact.

---

## 6. Traçabilité décision → phase

| Décision | Phase | Preuve |
|---|---|---|
| A1/A1.1/A1.2 catalogue et builds | PR0/PR8 | matrice builds, manifeste |
| A2 LAN via A4.2 | PR4 | ScopeGuard/CIDR |
| A3-INTERNET H04-A | PR0/PR4 | allowlist, test egress |
| A3-CATALOGUE best-effort | PR0 | statuts/acceptance |
| A4/A4.1/A4.2/A4.3 EC et R01–R24 | PR4/PR5 | matrices, tests |
| A5 multi-missions/rétention/suppression | PR3 | migration, purge, rétention |
| A6 Alfred statique | PR0/PR8 | tests AL-2 |
| B1-SE/B1.1 protection | PR6 | ADR-003, tests |
| B1.2 production globale | PR1/PR2/PR6/PR7/PR8 | gates, release |
| B1-ACCEPTANCE Windows VM + machine réelle + VLAN R20 | PR8/PR5 | preuves |
| B2 export + B3-BACKUP | PR7 | paquets, B |
| B3-EC EC Windows machine réelle | PR5/PR8 | preuves EC |
| B4 1A-02 | PR6 | HMAC |
| B5 code | PR6 | tests |
| B6 temps | PR2 | ADR-004 |
| B7 menace | PR0/PR6 | modèle |
| C1-G08/C1.1/C1.2 | PR0/PR8 | suppression, acceptance |
| C1-EC-MACOS/C3-EC-AUTO | PR5 | plans |
| C1.3/C5/C6/C7 gate/CI/couverture | PR8 | check-production |
| C1.4/C2/C3-TEST/C4/Q-D5/Q-D6 test-harness | PR1 | feature, scan |
| Q-D1/Q-D2/Q-D3 release signée | PR8 | artefacts |
| Q-D4 migration/archive | PR3 | tests |
| EP-1–EP-5 protection | PR6/PR7/PR8 | ADR/tests |
| Q-F1–Q-F6 acceptance | PR8 | acceptance signée |
| G1/G2 docs | PR0/PR8 | suppression, script |
| Réseau 1–4 | PR4 | fixtures/protocoles |
| Final 1–8 | toutes | matrice |

Les identifiants `Q-*` désignent les **réponses du questionnaire de décisions** ; ils ne réutilisent pas les workstreams officiels `D0/D2–D6`, `E1–E7`, `F1–F3` de `AAK_Plan_V1_Complete.md`. Les campagnes d’acceptance officielles restent `F1`–`F3` (citées au §8).

---

## 7. Risques et points à figer

Les lignes `H-06`–`H-15` sont des **choix d’architecture du plan** ; ce ne sont pas des décisions produit ouvertes. `H-07` A, `H-08`/`H-13` A et `H-15` sont validés ; `H-06`, `H-10`, `H-11` et `H-14` sont **ratifiés** le 11 décembre 2026 (voir `RATIFICATION-H06-H14.md`).

| ID | Point | Impact | Choix du plan | Phase |
|---|---|---|---|---|
| H-01 | Temps plateforme — **résolu B** | macOS/Windows compatibles | `PLATFORM_ANCHORED_LOCAL_TIME`, anti-rollback ; Q-012/OPEN-RETENTION **à amender en PR0** | PR2 |
| H-02 | Secret 60 s — **résolu B** | Chiffrement par secret uniquement | `SECRET-SCRYPT-V1` en émission ; lecture X25519 historique conservée ; `UNBOUND` | PR7 |
| H-03 | Backup B — **résolu B** | B chiffrée standalone | Argon2id(passphrase_B, sel B) + manifeste signé, clé organisation certifiée par l’ancre racine (release par organisation/paquet d’ancre), restauration sans A ; OD-12 v2 décidé, publication PR0 | PR7 |
| H-04 | `R03` — **résolu** : service `database` + `protocol` | Planification DB | PostgreSQL/MySQL/MSSQL ; Oracle `UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)` | PR4 |
| H-05 | EC macOS `REM02`/`03`/`06` — **résolu A** | EC non complet mais honnête | `REM01/04/05` supportées, `REM02/03/06` best-effort/refus ; OD-21/23 **à amender en PR0** | PR5 |
| H-06 | Multi-missions | Concurrence | séquentielles | PR3 |
| H-07 | Legal hold/suppression — **validé A** | Juridique | pas de legal hold en V1 ; purge sur plan approuvé + `DeletionRecord` ; limitation documentée et signée | PR3 |
| H-08 | Acceptance réseau Windows — **validé A** | Preuve | VM CI pour tests hors LAN + machine réelle/VM bridgée sur VLAN isolé (R01–R19/R23/R24) + VLAN isolé (R20) + machine réelle jetable (EC) ; sans VLAN, R20 Windows `TQ` avec réserve signée | PR4/PR8 |
| H-09 | Ancre — **résolu C** | Provisionnement | racine épinglée + rotation/révocation signées, autorité distincte ; vérifier la signature de l’ancre | PR7 |
| H-10 | Split `aak-adapters-sim` | Audit | feature PR1, split PR3 | PR1/PR3 |
| H-11 | Clé export | Rotation | organisation V1, délégation plus tard | PR7 |
| H-12 | Builds catalogue — **méthode résolue B** | Matrice | références exactes figées en PR0 ; catalogue « dernier patch » enregistré à l’acceptance | PR0 |
| H-13 | EC machine réelle — **validé A** | Destructif | machine réelle jetable, snapshot/rollback, compte test | PR5/PR8 |
| H-14 | Profondeur `R01` | Retard | session/tree d’abord, SRVSVC ensuite | PR4 |
| H-15 | Rétention B — **validé** | Données | rétention/purge sur `A` seulement ; `B` client-owned, jamais purgée par AAK | PR3 |

### Points structurants

1. **B6 — résolu par H-01 option B** : `PLATFORM_ANCHORED_LOCAL_TIME`, anti-rollback ; aucune revendication d’UTC authentifiée.
2. **EC macOS — résolu par H-05 option A** : `REM01/04/05` supportées, `REM02/03/06` best-effort/refus motivé. La promesse « toutes automatisées » est remplacée par « toutes statuées, avec preuve ou refus ».
3. **R03/R23 — H-04 accepté** : service `database` + `protocol`, PostgreSQL/MySQL/MSSQL ; Oracle `UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)` ; les amendements OD-20/OD-27/OD-28 restent à exécuter en PR0/PR4.
4. **« Tout le catalogue »** : best-effort signifie statut + preuve ou refus motivé, pas « tous les contrôles passent partout ».
5. **G-08** : **152 occurrences actives dans 49 fichiers** (241 toutes occurrences) archivées/migrées, avec générateur G-07, traçabilité et test d’acceptance `acceptance_production.rs` ; pas seulement supprimer les fichiers.

---

## 8. Acceptance production

### Critères

1. 50 contrôles, 6 EC, `R01`–`R24` (dont `R17` hors produit), 8 modules : statut + preuve/refus ; `H23`/`R17` exclus du dénominateur 70 % ; `H15`/`H19`/`H21` `N/A` macOS sortent du dénominateur macOS ; `H03`/`H11`/`H20`/`H26` restent au dénominateur, jamais au numérateur ; `B` avec conclusion bornée compte comme couvert (pas conforme).
2. Parcours 3 → 8 sur macOS 27.2.1 26B131 et Windows 26H2 26300.9974 ; Windows reste `TQ` jusqu’à build vérifiée ; acceptance sur VM CI pour tests hors LAN + machine réelle/VM bridgée sur VLAN isolé (R01–R19/R23/R24) + VLAN R20 ou réserve signée + machine réelle jetable (EC).
3. Réseau R01–R24 avec verdicts honnêtes, R20 séparé, R03/R23 selon protocole.
4. Hôte H01–H26, couverture ≥ 70 % sur couples applicables, sans compensation réseau.
5. EC REM01–REM06 macOS/Windows ou refus documenté ; `SUCCESS_VERIFIED` après relecture ; rollback ; acceptance EC sur machine réelle jetable avec snapshot/rollback et compte test.
6. Export signé/ancré, chiffré `SECRET-SCRYPT-V1`, relu ; **CLI T1.1 portable** `UNBOUND` ; cycle 60/600/4200/600 ; Backup B chiffrée standalone, écrite/relue/restaurée sans `A`, **excluant codes/credentials/secret**, signature vérifiée contre l’ancre racine épinglée ; secret jamais sérialisé.
7. Résilience : retrait A, UNKNOWN, réconciliation, redémarrage, reprise sans rejeu.
8. Multi-missions, rétention, purge confinée, `DeletionRecord`.
9. Sécurité : audits, scan secrets, pas de secret dans les artefacts, menace validée.
10. Release : binaire sans test-harness, paquets signés/notariés, smoke, **SBOM CycloneDX**, checksums, pas d’auto-update ; macOS **et** Windows requis.
11. **F1/F2/F3 et E7** (workstreams officiels) : rejeu F1 macOS/Windows, matrice d’incidents F2, bilan F3 signé, clôture E7 en lecture seule ; preuves signées et hashées.
12. **Legal hold / rétention B** : absence de legal hold documentée et signée en V1 ; purge uniquement sur plan approuvé + `DeletionRecord` ; `B` client-owned, jamais purgée par AAK.

### Matrice OS × fonction

Définitions : `S` = production supporté après acceptance ; `B` = best-effort, **couvert si une conclusion bornée est produite (conforme ou défavorable), jamais conforme par défaut** ; `R` = refusé avec motif ; `TQ` = à qualifier, non couvert avant preuve ; `TQ→S` = à qualifier, cible `S` après acceptance ; `PU` = `POLICY_UNRESOLVED` visible ; `SND` = spécifié non livré ; `DECLARED` = déclaration attribuée sans verdict, non couverte ; `N/A` = non applicable avec motif. `PU`, `SND`, `DECLARED`, `R` et `B` sans conclusion restent au dénominateur et ne sont jamais couverts ; `N/A` et les exclusions explicites (`H23`, `R17`) sortent du dénominateur. La matrice définitive est **par contrôle et par OS/build** dans `docs/ACCEPTANCE-PRODUCTION.md` ; les plages ci-dessous sont indicatives.

| Fonction | macOS 27.2.1 | macOS 27.2/26/15 | Windows 26H2 | Windows 25H2/24H2/23H2 |
|---|---|---|---|---|
| Installation/lancement | S | B | TQ (build bloquée) | B |
| Activation/D01–D07 | S | B | TQ | B |
| NET00–NET08 | S | B | TQ | B |
| R01–R19 | B | B | TQ | B |
| R02/R10/R12/R13/R15/R21/R22 | PU | PU | PU | PU |
| R17/H23 | hors dénominateur | hors dénominateur | hors dénominateur | hors dénominateur |
| R20 | S | B | TQ | B |
| R23/R24 | B | B | TQ | B |
| H01/H04–H08 | S | B | TQ | B |
| H02 | B | B | TQ | B |
| H03 | R (UNAVAILABLE) | R | TQ | B |
| H09 | B | B | TQ | B |
| H10–H26 | TQ→S | B | TQ→S | B |
| H11 | PU (POLICY_UNRESOLVED) | PU | TQ | B |
| H15 | N/A | N/A | TQ | B |
| H19/H21 | N/A | N/A | TQ | B |
| H20 | R (UNAVAILABLE) | R | TQ | B |
| H23 | hors dénominateur | hors dénominateur | hors dénominateur | hors dénominateur |
| H26 | DECLARED | DECLARED | TQ | DECLARED |
| REM01/04/05 | S | B | TQ | B |
| REM02/03/06 | B/R | R | TQ | B |
| Rapport/couverture | S | B | TQ | B |
| Export/T1.1 CLI | TQ (CLI PR7) | B | TQ | B |
| Backup B chiffrée | TQ (PR7) | B | TQ | B |
| Rétention/suppression | S | B | TQ | B |
| Reprise/incidents | S | B | TQ | B |
| Build signé | TQ | B | TQ | B |

Les lignes spécifiques `H02/H03/H09/H11/H15/H19/H20/H21/H23/H26` et `R02/R10/R12/R13/R15/R21/R22` prévalent sur les plages générales `H01/H04–H08`, `H10–H26` et `R01–R19`. `TQ` n’est jamais converti en `S` sans preuve d’acceptance.

**Couverture 70 % — démonstration PR0.** Sur macOS 27.2.1, le dénominateur indicatif est **22 couples** (26 − `H23` hors produit − `H15`/`H19`/`H21` `N/A`). La base `S` est **6** (`H01`/`H04–H08`) ; les **10** contrôles `TQ→S` (`H10`, `H12–H14`, `H16–H18`, `H22`, `H24`, `H25`) doivent produire une preuve pour atteindre **16/22 = 72,7 %**. Si moins de 10 passent, la cible échoue : PR0 doit ajouter une remédiation ou déclarer **No-Go**. `H02` en `B` peut ajouter un couple couvert si sa conclusion est prouvée ; `H03`/`H11`/`H20`/`H26` restent au dénominateur, jamais au numérateur. Windows 26H2 est calculé séparément en PR0, avec la même règle et le même **No-Go** si le seuil n’est pas atteignable.

### Signataires

- Responsable produit : périmètre, acceptance, réserves.
- Responsable sécurité : menace, audit, secrets, release.
- Responsable ingénierie : preuves techniques, gate, SBOM (preuve, pas acceptance).

### Checklist de release

1. `check-production` vert macOS + Windows ; facturation GitHub Actions opérationnelle.
2. Build release sans `test-harness`, scan symboles vide.
3. Tests avec feature verts, comptage consigné.
4. SBOM CycloneDX, audits, scan secrets.
5. Paquets signés/notariés vérifiés ; certificats Apple/Windows valides.
6. Smoke installation/désinstallation.
7. Acceptance signée, matrice remplie, preuves hashées ; CLI T1.1 incluse.
8. Céremonie clé/ancre, paquet d’ancre signé ou release par organisation, rotation testée, aucun secret versionné.
9. Aucun `[BLOCKING]`/`[CRITICAL]` ouvert ; Windows 26H2 vérifié.
10. Docs/release notes/support/rollback, pas d’auto-update.
11. Missions `TEST` archivées, aucune donnée de test dans la release.
12. Builds/artefacts figés SHA-256, release taguée.

---

## 9. Séquence, parallélisation, Go/No-Go

### Séquence

1. PR0 vérité production/G-08/matrice/gate.
2. PR1 test-harness/binaire.
3. PR2 temps plateforme (ADR-004 tranché).
4. PR3 multi-missions/rétention/suppression.
5. PR4 réseau.
6. PR5 EC macOS/Windows.
7. PR6 protection Clé A.
8. PR7 export/ancre/B.
9. PR8 release/acceptance.

### Parallélisation

- PR4 et PR5 : deux propriétaires possibles (réseau vs OS/EC), contrat `aak-ports` stable, revues croisées.
- PR3 : propriétaire stockage, pendant PR4/PR5 ; PR6 reprend la main pour la protection.
- PR0/PR8 : architecte + release engineering/QA (signature, packaging, acceptance).
- **Ne pas paralléliser PR6 et PR7** (clés et ancre ensemble).

### Go/No-Go

**Go** si : H-01 validé, builds de référence macOS **et** Windows disponibles, PR0/PR1 verts, matrice acceptance validée, céremonie de clé planifiée, EP-1–EP-5 planifiées (PR6/PR7), certificats et SBOM disponibles, machine réelle Windows jetable disponible pour les EC (H-13 A), environnement réseau Windows LAN-capable défini (machine réelle/VM bridgée sur VLAN isolé pour R01–R19/R23/R24, VLAN R20 ou réserve signée), limitation legal hold V1 documentée.
**No-Go** si : release macOS-only (les deux OS sont requis), Windows 26H2 26300.9974 non vérifié/installable, builds de référence indisponibles, mécanismes EC macOS non exécutables **et** refus non documentés, machine réelle Windows jetable indisponible pour les EC, ancre non provisionnable, certificats/SBOM non disponibles. `TQ`/`BLOCKED` n’est jamais converti en `S`.

---

## 10. Décisions validées et points d’implémentation

**Validés le 27 novembre 2026** : H-01 = B (`PLATFORM_ANCHORED_LOCAL_TIME`, `K_time`) ; H-05 = A (best-effort/refus) ; H-04 = service `database` + `protocol` (PostgreSQL/MySQL/MSSQL, Oracle `UNAVAILABLE(DEFERRED)`).

**Validés le 27 novembre 2026** : H-03 = B (Backup B chiffrée standalone), H-09 = C (racine épinglée + rotation/révocation signées), H-12 = B (méthode : référence exacte + catalogue « dernier patch à l’acceptance »).

**Décisions de périmètre production closes** : H-01 B, H-02 B, H-03 B, H-04 service `database`, H-05 A, H-07 A, H-08 A, H-09 C, H-12 B, H-13 A, H-15.

**Hypothèses de plan ratifiées le 11 décembre 2026** : H-06 (multi-missions séquentielles), H-10 (split `aak-adapters-sim`), H-11 (clé export organisation V1), H-14 (profondeur `R01`). Voir `RATIFICATION-H06-H14.md`.

Restent à implémenter / figer :
1. **EP-1–EP-5** : protection logicielle de `Clé A`, décisions acceptées ; implémentation PR6/PR7 et validation PR8 ; la release est gatée.
2. **Lecteur portable T1.1 CLI** (OD-11) : livrable **obligatoire** PR7, signé et inclus dans l’acceptance.
3. **Builds** : références exactes figées en PR0 ; builds du catalogue enregistrées à l’acceptance (H-12 B).
4. **Amendements corpus/registre** : OD-12/18/20/21/27/28, Q-012/OPEN-RETENTION, Export v2/DESIGN (PR0 avant PR4/PR5/PR7).

**Validé le 27 novembre 2026** par `@Architect` et `@Review`. PR0/PR1 peuvent démarrer ; PR0 doit produire l’arithmétique Windows 26H2, la matrice finale par contrôle/OS et déclarer No-Go si la couverture 70 % n’est pas atteignable. Les gates PR6/PR7/PR8 restent conditionnées par EP-1–EP-5, Windows 26H2, certificats/SBOM et l’acceptance production.
