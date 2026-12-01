# AAK — Handoff de reprise

Date : 29 novembre 2026
Objet : permettre à une nouvelle session — ou à un associé — de reprendre le travail sans
reconstituer l'historique de la session précédente (5 002 messages, ~26 Mo).

---

## 1. Où en est le produit

| Jalon | État |
|---|---|
| V1 limitée | **close** avec réserves ciblées (`DEMO`) |
| V1 complète | **implémentée**, **non qualifiée** : acceptance production non exécutée |
| Réseau réel | implémenté, `TEST` uniquement, aucun test live |
| EC `REM01/02` | interface complète ; `REM04/06` moteur seulement |
| Windows 11 26H2 | référence figée, build `26300.9974` **non vérifiée** sur le matériel cible |
| Labo OD-4 | retiré ; `AAK-LAB-MINIMAL-01` `PLANNED`, couverture réseau `BEST_EFFORT` |
| Clôture `COMPLETE` | impossible avant Phases 3 à 7 |

Aucune capacité n'est `TESTED_ON_IDENTIFIED_CONFIG`. Le manifeste
`capabilities/v1/manifest.json` fait foi.

## 2. État mesuré

| Élément | Valeur |
|---|---|
| Tests Rust | **510** (511 attributs `#[test]`) |
| Tests Vitest | **107** |
| Baseline | **295 fichiers** |
| G-07 | **161 exigences** — 69 `IMPLEMENTED`, 62 `PARTIAL`, 17 `DECIDED`, 13 `DEFERRED` |
| Export source | `~/aak-export` — dernière mesure 313 fichiers, 5,6 Mo (24 nov. ; non régénérée depuis P58–P69) |
| Couverture | **78,66 % lignes** (`cargo llvm-cov`, 24 nov. 2026 ; non remesurée depuis P58–P69) |
| Toolchain | Rust **1.100.0** (épinglée) |
| Dernier commit code | `6b7ca73` |
| `./scripts/check-all.sh` | vert en local et en CI GitHub macOS/Windows |

### PR0 — socle de vérité production (28 novembre 2026)

| Livrable | État |
|---|---|
| `docs/PRODUCTION-PLAN.md` | importé, `Validated` (PR0 → PR8) |
| `docs/PRODUCTION-SCOPE.md` / `docs/ACCEPTANCE-PRODUCTION.md` | créés ; matrice H/R/EC, arithmétique macOS 16/22 et Windows 18/25, No-Go |
| `docs/DECISIONS.md` | H-01 à H-15, EP-1–EP-5, H-06/H-10/H-11/H-14 ratifiées |
| Registre v2.9 + addendum corpus | publiés ; archive v2.8 dans `docs/aak/archive/` |
| G-08 | retiré ; `QUALIFICATION-STATUS.md`, gabarits et test G-08 supprimés ; `AP-01` dans G-07 |
| Manifeste v2 | métadonnées `builds`/`families`/`refusalCodes` ; `schemaVersion` 1 conservé |
| `inputs/v1-complete/od3-builds.toml` | références + catalogue + acceptance ; Windows `TQ_BLOCKED` |
| `scripts/check-production.sh` | `--dry-run` pour le développement ; `--release` fail-closed sur les preuves |
| `check-all` | **OK** (453 tests Rust, 454 attributs, 108 Vitest, npm audit 0, cargo audit 2 warnings autorisés) |
| `check-production --dry-run` | **SKELETON_OK** ; `--release` `RELEASE_BLOCKED` tant que les preuves manquent |
| G-07 / acceptance | tests verts ; 161 exigences, `AP-01` |

### PR1 — `test-harness` et binaire production (29 novembre 2026)

| Livrable | État |
|---|---|
| Feature `test-harness` | Ajoutée à `aak-tauri` ; tests et clippy exécutés avec la feature |
| Modules/commandes de test | `f1_replay`, `run_f1_replay`, `inject_lab_incident` gatés par `#[cfg(feature = "test-harness")]` |
| Profil runtime | Commande `runtime_profile` ; release retourne `production` |
| UI production | Sélecteurs TEST/SIMULATED et console d'incidents masqués hors test-harness ; `MockBridge` conserve le harnais de développement |
| DTO production | `MissionConfigDto::into_config` refuse TEST, réseau simulé, collecteurs simulés et Backup B TEST hors feature |
| ACL Tauri | Permissions de test retirées du profil par défaut ; `check-tauri-permissions.sh` adapté |
| Release scan | `scripts/check-release.sh` : build release sans feature, `cargo tree` sans `test-harness`, aucun symbole de test |
| `check-all` | **OK** — 453 tests Rust / 454 attributs au moment de PR1, 108 Vitest, npm audit 0, cargo audit 2 warnings autorisés |
| `check-release` | **OK** — binaire release sans `run_f1_replay`, `F1_REPLAY`, `LAB_INCIDENTS_TEST_ONLY`, `inject_lab_incident` |

### PR2 — temps plateforme (29 novembre 2026)

| Livrable | État |
|---|---|
| `K_time` | 32 octets CSPRNG dans `aak/time.key` sur `A`, permissions `0600` (Unix), zéroisation |
| Ancre | `aak/time_anchor.bin`, HMAC-SHA256 `(utc, boot_id, counter)` |
| Modèle | `TimeConfidence::{LocalAnchored, Unavailable}` ; `is_usable()` |
| Anti-rollback | UTC en recul, ancre altérée ou absente ⇒ `Unavailable` |
| Gates | `TIME_REQUIRED` (activation, 72 h, rétention, preuves, clôture) ; `MONOTONIC_ONLY` (10 min, 60 s) |
| UI | notice source/qualité dans la projection |
| PR6 | enveloppe `K_enc` livrée (`time_key.sealed`) ; migration et déverrouillage de session en PR6.1 |
| `check-all` | **OK** — 457 tests Rust / 458 attributs, 108 Vitest |
| `check-release` | **OK** |

### PR3 — multi-missions, reprise, rétention, suppression (29 novembre 2026)

| Livrable | État |
|---|---|
| Layout `A` v2 | `aak/volume.json`, `aak/index.json`, `aak/missions/<audit>/`, `aak/legacy/` |
| Registre | create/list/open/archive ; une mission active à la fois |
| Migration v1→v2 | idempotente ; fichiers plats déplacés vers la mission du snapshot ; inclassables conservés dans `legacy/` |
| Purge | Directeur + temps `LocalAnchored` + plan approuvé ; répertoire mission uniquement ; `DeletionRecord` hors répertoire |
| Rétention | 12 mois calendaires, base `LAST_ACTIVITY` en PR3 ; `VALIDATED_AT` branché avec la clôture validée |
| UI | liste des missions, ouvrir/archiver/purger |
| Split crates | `aak-test-doubles` (incidents + doubles réseau/host/rémédiation) exclu de la release ; runtime sans dépendance test |
| `check-all` | **OK** — 464 tests Rust / 465 attributs, 108 Vitest |
| `check-release` | **OK** |

### PR7 — export production et Backup B v2 (socle, 29 novembre 2026)

| Livrable | État |
|---|---|
| Export `SECRET-SCRYPT-V1` | scrypt `N=2^18`, `UNBOUND`, `os_build`, signature organisation, ancre T3, câblé Stage 8 |
| Vérification | contenu en RAM avant masquage ; `content-proof.json` + enveloppe après masquage |
| Lecteur T1.1 | `aak-verify` portable, sans réseau, passphrase par variable d'environnement |
| Backup B v2 | Argon2id 64 MiB/t=3/p=1 + XChaCha20-Poly1305, manifeste signé, ancre hors B, câblé dans la clôture avec passphrase dédiée |
| Clé organisation | dérivée de `K_export` (`ORGANIZATION_SOFTWARE`), ancre publique `trust-anchor.json` |
| UI | passphrase Backup B dédiée, bouton v2, vérification T1.1 existante |
| X25519 | lecture historique conservée ; pas d'émission par le nouveau chemin |
| PR7.4 | runbook, pin d'ancre, contrôle build Windows exact, test anti-auto-ancre T1.1 |
| PR8 socle | build-release, SBOM + hashes, verify-signatures, gate release fail-closed |
| PR8.1 | build exact, clé organisation scellée, champs T1.1 UI, bundles DMG/MSI/NSIS |
| Reste acceptance | macOS/Windows réels, certificats, preuve de signature, preuve T1.1 |
| `check-all` | **OK** — 510 tests Rust / 511 attributs, 108 Vitest |
| `check-release` | **OK** |

### PR6 — protection logicielle `Clé A` (socle, 29 novembre 2026)

| Livrable | État |
|---|---|
| Hiérarchie | Argon2id `KEK`, `MK` 32 o, XChaCha20-Poly1305, HKDF `K_mac`/`K_enc`/`K_sign`/`K_export` |
| `K_time` | scellement `time_key.sealed`, migration `time.key` sans clé en clair résiduelle |
| Credentials | records v2 HMAC-SHA256, migration v1 → v2, refus d'une mauvaise clé |
| Export | scellement de la graine 32 o sous `K_export` |
| Politique | `CODE_STRENGTH_V1` + minimum dirigeant 12 en production |
| Session PR6.1 | `submit_key_passphrase`, initialisation/déverrouillage avant ouverture, refus production sans enveloppe |
| Migration PR6.2 | credentials v1 migrés à l'ouverture ; enveloppe absente + record v2/`K_time` scellée refusée |
| `check-all` | **OK** — 502 tests Rust / 503 attributs, 108 Vitest |
| `check-release` | **OK** |

### PR5 — remédiations EC macOS (29 novembre 2026)

| Livrable | État |
|---|---|
| `REM01` macOS | `socketfilterfw --getglobalstate` / `--setglobalstate on` / rollback `off` |
| `REM04` macOS | `sysadminctl -guestAccount status/off/on` |
| `REM05` macOS | `launchctl disable/enable system/com.apple.screensharing` |
| `REM02/03/06` macOS | refus `UNAVAILABLE(EC_MACOS_NOT_VERIFIABLE)` |
| Windows | `REM03/05` restent `SPECIFIED_NOT_DELIVERED` (AM) |
| Profils | réel refusé par défaut ; lab `TEST` seulement ; qualification non revendiquée |
| `check-all` | **OK** — 481 tests Rust / 482 attributs, 108 Vitest |
| `check-release` | **OK** |

### PR4 — réseau R01–R24 (29 novembre 2026)

| Livrable | État |
|---|---|
| `R01`/`R23` SMB2 | `NEGOTIATE`, `SESSION_SETUP` anonyme, `TREE_CONNECT IPC$` ; SMB1 refusé ; échange incomplet = `PARTIAL` |
| `R03` base de données | PostgreSQL `SSLRequest`, MySQL greeting, MSSQL `PRELOGIN` ; protocole obligatoire |
| `R20` | LLMNR + NBT-NS + mDNS à nom aléatoire ; approbation séparée par cible, UI + backend |
| `R24` | Wi-Fi macOS/Windows exécuté une fois sur `PC-01` ; interface réelle macOS |
| Couverture | `R18`/`R19` hors couverture hôte ; réseau séparé |
| Limite | échange SMB2 malformé = `PARTIAL`, jamais converti en conformité |
| `check-all` | **OK** — 474 tests Rust / 475 attributs, 108 Vitest |
| `check-release` | **OK** |

## 3. Travaux récents (P49 → P69)

### Lot 0 — capacités réelles et hygiène

- `resolve_program` autorise enfin les binaires réellement utilisés : `arp`, `route`, `ping`,
  `dscacheutil`, `networksetup`, `tcpdump`, `smbutil`, `showmount`, `openssl`.
  Sans cela, les sondes réseau réelles retournaient `UNAVAILABLE(7)`.
- Trois garde-fous : scan des littéraux `run_probe`, résolution des neuf binaires, exécution
  réelle de `arp -an` sur macOS.
- `is_safe_hostname` bloque l'interpolation PowerShell du hostname.
- Artefacts purgés, journal de vérification assaini (`<repo>`), export sorti du dépôt.

### Lot 1 — test intermittent

- `CollectorMode { Auto, Simulated, Real }` dans `MissionConfig` et le DTO
  (`collectorMode`, défaut `AUTO`).
- `Simulated` est **refusé en `PRODUCTION`** (`COLLECTORS_SIMULATED_IN_PRODUCTION`).
- Les tests d'orchestrateur et le harnais F1 passent en `Simulated` : plus de sous-processus
  réels dans 51 tests, couverture déterministe.
- Drainage des pipes : 250 ms → 2 s.

### Lot 2 — code mort

- Supprimés : `ipc_commands.rs` (97 lignes, jamais appelé), `catalogue_port`, `key_a_dir`.
- Sept fonctions publiques sans usage supprimées : `is_success`,
  `secret_reveal_remaining_ms`, `destroy_ephemeral_secret_now`, `render_static_pdf`, `key_id`,
  `has_entry_for_version`, `for_target`.

### Lot 3 — déduplication (5/5)

- Parseur MAC unifié dans `aak-ports`.
- Bloc préfixe-audit/actif extrait en `id_prefix` (4 copies supprimées).
- Dépendance directe `scrypt` retirée de `aak-export`.
- Hexadécimal centralisé dans `aak-ports` (`hex_encode`, `hex_decode`, `format_mac_address`) ; les copies de `format!("{byte:02x}")` et les décodeurs manuels ont disparu de `aak-core`, `aak-export`, `aak-collectors-real`, `aak-adapters-sim`, `ipc_dto` et de l'orchestrateur. `hex_decode` ne trim pas ; les messages de longueur de `ipc_dto` sont conservés.
- Bijections enum↔code remplacées par `TryFrom<u8>` / `From<enum> for u8` : `EcRemediationId` dans `aak-ports` (codes persistés 1–6, distincts des index `repr(u8)`) et `RemediationLifecycleStatus` dans `aak-core` (1–10). La restauration de snapshot échoue désormais sur un code inconnu au lieu d'effacer silencieusement l'issue EC.

### Lot A — blocages fonctionnels soldés (23 novembre 2026)

- **F1** : commande `run_f1_replay` `#[cfg(debug_assertions)]`, utilisable uniquement sur une mission fraîche (`ACTIVATION`) en `TEST`. Elle rejoue le parcours 3 → 8, refuse `PRODUCTION`, produit la trace `AAK-F1-REPLAY-V1` et la persiste sur `Clé A` dans `f1_replay_<audit>.json` (écriture + relecture + SHA-256). Quatre tests dédiés couvrent le succès, le refus `PRODUCTION`, la fraîcheur et la cohérence du mode `REAL`.
- **EC** : l'interface propose `REM04` (SID) et `REM06` (nom de règle) avec validation locale alignée sur `is_safe_ec_token`, ainsi que les quatre actions proposer / approuver / exécuter / retour arrière. Un test Vitest et un test moteur Rust couvrent les deux cibles.
- Durcissement associé : le SID est validé côté backend (`-501`, compte invité uniquement) avant toute lecture de pré-état et par l'adaptateur réel ; le SID est mis entre quotes dans les commandes PowerShell ; l'approbation est consommée **avant** l'exécution (`consumed`) et l'écriture n'est marquée appliquée qu'après acceptation de l'exécuteur (`applied`) ; le retour arrière exige `applied` et conserve le pré-état si le backend échoue. Les événements `Stage7ExecuteEc` et `Stage7RollbackEc` passent par une intention durable.
- F1 est compilé uniquement en `debug_assertions`, la commande IPC n'accepte que `SIMULATED` et exige alors un réseau et des collecteurs simulés (le mode `REAL` reste réservé aux campagnes en processus), la preuve existante n'est jamais écrasée, le buffer du code auditeur est remis à zéro après usage et la trace porte `environment: TEST` / `qualification: NONE`.
- Aucune capacité n'est déclarée qualifiée : `capabilities/v1/manifest.json` reste inchangé.

### Lot 4 — décomposition (en cours)

- `closure.rs` extrait (7 méthodes + `closure_timestamp`), `comm -23` vide, `check-all` vert,
  baseline régénérée. `mod.rs` passe de 5 262 à 4 961 lignes.
- `export.rs` extrait (9 méthodes), `comm -23` vide, `check-all` vert. `mod.rs` passe à
  4 450 lignes ; `closure.rs` appelle les trois étapes de publication via `pub(super)`.
- `ec.rs` extrait (proposition, approbation, exécution, retour arrière), `comm -23` vide,
  `check-all` vert. `mod.rs` passe à 4 217 lignes.
- `stage7.rs` extrait (H26, baseline, H04-A, helpers de budget), `comm -23` vide,
  `check-all` vert. `mod.rs` passe à 3 913 lignes ; `tests.rs` importe explicitement
  `module_budget_exceeded`.
- `targets.rs` extrait (import, exclusion, observation, confirmation, conflit MAC),
  `comm -23` vide, `check-all` vert. `mod.rs` passe à 3 674 lignes.
- `report.rs` extrait (candidat, plan d'actions, validation dirigeant), `comm -23` vide,
  `check-all` vert. `mod.rs` passe à 3 385 lignes.
- `network.rs` extrait (passe réelle, HOST_ONLY, clôture partielle), `comm -23` vide,
  `check-all` vert. `mod.rs` passe à 2 920 lignes ; `r19_label` reste dans le noyau.
- `stages.rs` extrait (activation, S04, D04/D06/D07, reprises), `comm -23` vide,
  `check-all` vert. `mod.rs` passe à 2 490 lignes.
- `supervisor.rs` extrait (ticks, incidents, masquage), `comm -23` vide, `check-all` vert.
  `mod.rs` passe à 2 343 lignes.
- `dispatch.rs` extrait (routeur, intention durable, réconciliation), `comm -23` vide,
  `check-all` vert. `mod.rs` passe à 1 967 lignes.
- `projection.rs` extrait (`UiProjection`, `CapabilityEntry`, `CapabilityManifest`, vues),
  `comm -23` vide, `check-all` vert. `mod.rs` passe à 1 578 lignes ; les trois types restent
  réexportés à l'identique depuis `orchestrator`.
- `lifecycle.rs` extrait (constructeurs, restauration, snapshot, backends), `comm -23` vide,
  `check-all` vert. `mod.rs` termine à **943 lignes** ; la décomposition 12/12 est complète.

### Lot 5 — décomposition des fichiers restants (23 novembre 2026)

- `network_real.rs` (1 714 l.) → `network_real/{mod,ports,parsers,tests}.rs`
  (835 / 225 / 267 / 399). Traceabilité G-07 mise à jour ; `check-all` vert.
- `aak-ports/src/lib.rs` (1 715 l.) → `host_controls.rs`, `network.rs`, `ports.rs`,
  `remediation.rs` + façade de 797 lignes. `comm -23` vide ; tous les noms publics restent
  réexportés à l'identique.
- `cockpit-app.ts` (1 529 l.) → `cockpit-data.ts`, `dom.ts`, `cockpit-render.ts` ;
  la classe termine à **1 265 lignes**. `i18n.test.ts` scanne désormais les quatre fichiers ;
  107 tests Vitest verts.

### Lot 6 — tests hors fichiers de production (23 novembre 2026)

- `stage8_report_and_closure.rs` : tests extraits vers
  `stage8_report_and_closure_tests.rs` (879 l.), production ramenée à 1 219 l.
- `aak-adapters-sim/src/lib.rs` : tests extraits vers `lib_tests.rs` (1 390 l.),
  production ramenée à 26 l.
- Les deux fichiers de tests restent des modules enfants (`#[path] mod tests;`), jamais
  sous un dossier `/tests/`. `check-all` vert.

### Lot 7 — dépendances (23 novembre 2026)

- `argon2`, `fs2`, `getrandom`, `serde`, `serde_json` centralisés dans
  `[workspace.dependencies]` et consommés via `.workspace = true`.
- Les doublons `base64` (0.21/0.22/0.23), `getrandom` (0.2/0.3/0.4) et `syn` (2/3) sont
  exclusivement transitifs ; aucune unification possible sans montée amont. Détail et
  décision sur la feature `sim` : `docs/DEPENDENCIES.md`.

### Lot 8 — couverture, CI et export (23 novembre 2026)

- `scripts/coverage.sh` mesure la couverture workspace avec le toolchain rustup
  (`llvm-tools-preview`) : **78,66 % lignes**, 79,58 % fonctions, 79,00 % régions.
  Détail et zones faibles : `docs/COVERAGE.md`.
- `.github/workflows/ci-macos.yml` et `.github/workflows/ci-windows.yml` exécutent
  `check-all` sur les deux OS ; le workflow macOS exécute aussi la couverture. Aucun seuil
  de couverture n'est imposé.
- Export source final : 313 fichiers, 5,6 Mo ; baseline 277 fichiers.

### Audits §11 et résidus (24 novembre 2026)

- **Livraison d'export** : répertoire confiné sous `Clé A` (canonicalisation + refus de
  symlink), fichiers créés en `create_new`, relecture SHA-256 et vérification T1.1 de la
  **copie livrée**. Test de refus d'un répertoire de livraison symlinké.
- **Rétention / suppression / clôture** : `retention.rs` et `deletion.rs` sont des modèles
  purs (aucun `fs::remove`, purge `Simulated`) ; `closure.rs` valide des gates sans
  suppression. Constat consigné dans `SECURITY.md`.
- **Sinks frontend** : aucun secret dans `innerHTML` ; codes et secrets via `textContent`,
  erreurs échappées, buffers de saisie remis à zéro après `submitSecret`. Tests adaptés.
- **RustSec** : `glib` et `proc-macro-error` absents de l'arbre macOS de référence ; `p256`
  compilé via `age` mais jamais exercé par AAK. `cargo audit` : 0 vulnérabilité.
- **Test intermittent** : 5 exécutions consécutives de `aak-tauri --lib` et 5 de Vitest,
  toutes vertes. La cause historique n'est pas reproduite ; le mécanisme le plus probable
  reste supprimé (collecteurs simulés).
- **Résidus** : gardes EC documentées et `required_evidence_present` branché ; trace EC
  poussée avant vérification indépendante ; `Stage8ValidateDirector` en intention durable ;
  `ecProposalApproved` exposé ; compteurs EC dédupliqués ; token EC sans espace de bord ;
  avertissement sur les règles Windows homonymes.
- **Dépendances frontend** : 16 alertes Dependabot étaient exclusivement dev-only
  (Vite/Vitest/tinypool/esbuild). Upgrade vers Vite 8.3.8, Vitest 5.1.1 et jsdom 31.0.1 ;
  `npm audit` et `npm audit --omit=dev` à 0. L'audit production est ajouté à
  `check-all.sh`, et `tsconfig` inclut les types Node.
- **Dépôt** : `git init -b main`, commits `d7716b5`, `007c2de`, `935434f`, `8b852f7`,
  `b764379` (Vite/Vitest/jsdom), `3532ec6` (baseline), remote
  `git@github.com:WolfTom34/AuditKey.git` et push de `main`. **CI macOS et Windows verte**
  sur `d5acaca` (runs `45442104529` et `45442104317`).

### Sécurité P0/P1 (24 novembre 2026)

- Clôture : les 14 gates sont obligatoires (`ClosureRecord::validate`), y compris en `Complete`.
- Livraison : autorisation auditeur/phase/commit gate, copie de `report.json`/`report.md`, vérification taille + SHA-256 de chaque entrée du manifeste.
- Réseau : digest de liste lié à l'approbation, mutations verrouillées après approbation, indexation sûre.
- Tauri/CI : permissions `allow-*` par commande, gate `check-tauri-permissions.sh`, CI en `contents: read`, credentials non persistés, actions épinglées SHA.
- Intégrité : preuve de réconciliation portée par un `ArtifactRef`, deletion confirmée avec vérification exacte, Backup B revérifiée, `SystemRoot` figé, approbation EC consommée dans l'adaptateur.
- Export `TEST` : limites documentées dans `SECURITY.md`, axe T1.1 `CLEAR_REPORT` (pas de confidentialité/authenticité revendiquée).
- Superviseur : `Clé A` revérifiée avant chaque paire réseau et chaque contrôle hôte ; le thread superviseur utilise `try_lock` au lieu de bloquer. L'annulation en vol d'une sonde reste bornée par son budget (refactor complet différé).
- P3 : indexation des masques réseau bornée, R19 non compté couvert sans observation, hostname HTTP/RTSP/NET05 validé (pas de `-` initial ni CR/LF), chemins de programmes arbitraires refusés, `NotApplicable` demo réservé, espace libre réel en production. Résidus : R18/R19 informatifs, réconciliation non câblée au store, annulation en vol, parsers DNS/LLMNR, racines navigateurs, Windows runtime non vérifié.
- P4 : code dirigeant consommé par génération et zeroizé après D06/décision ; D06 renouvelé exige un code frais ; secrets IPC en `Zeroizing` (copie JSON/JS hors contrôle) ; écritures volume sans suivi de symlink et permissions 0600 (Unix testé, Windows non exécuté) ; `ROLLBACK_FAILED` distinct avec proposition conservée et bit de vérification effacé ; longueur minimale du code dirigeant via `POLICY` (`HYP-DIRECTOR-CODE-MIN-12` en `TEST`) ; secret d'export à lecture unique avec fin de session. Résidus : filtre de secrets heuristique, import de cibles non confiné à un dialogue natif, preuve de réconciliation cœur non câblée, rollback après redémarrage, Windows runtime.
### Sécurité P58–P69 (25 novembre 2026)

- P58–P68 : jeton d'annulation partagé et checkpoints superviseur ; proposition EC persistée avec approbation invalidée au redémarrage ; publication interrompue réconciliée en lecture seule avec reprise partielle ; scanner de fuite (marqueurs, entropie, secret actif) ; R18/R19 hors numérateur ; import de cibles par fichier + copie sous `Clé A/imports` ; IPC binaire des secrets ; fenêtre SECRET_UI dédiée pour la lecture **et la saisie** (fenêtre principale sans `read_*`/`submit_secret_ui`) ; `CODE_STRENGTH_V1` + score consultatif ; test Windows reparse avec marqueur de privilège ; SEC-05 documenté et testé.
- P69 : réconciliation `Backup B` après `UNKNOWN` (intention persistée, vérification `Clé B`, clôture après reprise, aucun rejeu).
- Limites : runtime Windows non exécuté, CI GitHub bloquée par la facturation Actions.

### Nettoyage du dépôt (24 novembre 2026, commité `bcd1abb`)

- `src-tauri/gen/schemas/*` retiré du suivi Git ; `src-tauri/gen/` ignoré ; `gen` exclu de
  `make-baseline.sh`. Les schémas sont régénérés par Tauri. La baseline existante reste la
  preuve historique et contient encore les cinq entrées `gen/schemas` ; elle n'a pas été
  rescellée (voir `reports/README.md`).
- Index ajoutés : `docs/aak/README.md`, `scripts/README.md`, `reports/README.md`,
  `docs/ui/README.md` ; carte de l'arborescence dans `docs/README.md`.
- Versions AGENTS corrigées (décisions v2.8, note v1.6, plan v1.6) et références CI
  obsolètes remplacées par `ci-macos.yml` / `ci-windows.yml`.
- Aucun déplacement de `docs/`, `scripts/`, `docs/aak`, `reports/` ou `docs/ui` : chemins
  contractuels G-07, `include_str!`, baseline et protocole Rust. Aucun commit effectué.

---

## 4. Décisions actives

| Sujet | Décision |
|---|---|
| Services déclarés | **OD-27** : liste fermée (`smb`, `ssh`, `rdp`, `telnet`, `ftp`, `vnc`, `rtsp`, `nfs`, `printing`, `http`, `https`), un port par contrôle |
| `R03` | **OD-28** : retiré de la passe réelle, `UNAVAILABLE` (`R03_DB_PROTOCOL_ABSENT`) |
| `R02`, `R23`, `REM03`, `REM05` | indisponibles ou manuels par décision |
| IA locale | hors V1 |
| Harnais F1 | commande de diagnostic **debug uniquement**, `TEST`, mission fraîche, `SIMULATED` via IPC, preuve sur `Clé A` ; `REAL` réservé aux campagnes en processus |
| Export | hors dépôt, `$AAK_EXPORT_DIR`, défaut `~/aak-export` |
| Licence | propriétaire, voir `LICENSE` |

## 5. Ce qui reste

### Blocages fonctionnels

Aucun. Les deux points du §12 sont soldés (commande F1 et interface `REM04`/`REM06`).

### Lot 4 — décomposition de l'orchestrateur

**Terminé** : 12/12 modules extraits (`closure`, `export`, `ec`, `stage7`, `targets`,
`report`, `network`, `stages`, `supervisor`, `dispatch`, `projection`, `lifecycle`).
`comm -23` vide à chaque étape, `check-all` vert, baseline régénérée. `mod.rs` passe de
5 262 à 943 lignes ; les seuls éléments restants sont le noyau partagé, les types publics et
les déclarations de modules.

### Lots 5 à 8

| Lot | Contenu |
|---|---|
| 5 | **terminé** : `network_real.rs`, `aak-ports`, `cockpit-app.ts` |
| 6 | **terminé** : tests sortis de `stage8_report_and_closure.rs` et `aak-adapters-sim/src/lib.rs` |
| 7 | **terminé** : dépendances directes centralisées ; doublons transitifs documentés |
| 8 | **terminé** : couverture 78,66 %, CI macOS/Windows, export final |

### Qualification et preuves externes

Phases 3 à 7 du plan : labo OD-4, Windows 26H2, D6, acceptance production, F1/F2/F3, clôture.
Tout est bloqué par le matériel et la facturation CI, pas par le code :
- CI GitHub Actions : jobs non démarrés (`payments failed / spending limit`) ; aucune preuve distante pour `d736715`, `33c121b`, `f1f989a` ;
- P67 : test Windows reparse compilé, runtime réel non exécuté ;
- petit LAN OD-4 minimal et Windows 11 26H2 `26300.9974` non disponibles.

État détaillé et prérequis : `docs/ACCEPTANCE-PRODUCTION.md`. Aucune acceptance n'est déclarée `PASS`/`QUALIFIED`.

## 6. Blueprint de décomposition (résumé)

> Appliqué le 23 novembre 2026. Les mesures ci-dessous décrivent l'état **de départ** ;
> l'arbre cible est réalisé et `mod.rs` fait 943 lignes. Preuves mesurées par étape :
> `docs/DECOMPOSITION-EVIDENCE.md`.

- `orchestrator/mod.rs` = 5 297 lignes, un seul `impl` de 4 352 lignes, 91 méthodes.
- Les modules **enfants** accèdent aux champs et méthodes privés du parent : pas de cascade de
  visibilité. Environ **45 `pub(super)`** pour les appels parent → enfant et frère → frère.
- `mod.rs` conserve le noyau partagé : `EcOutcome`, `EcProposal`, `network_pairs`,
  `advance_phase`, `ensure_commit_gate`, `auditor`, `now_utc`, `policy_u64`, `projection`.
- **Preuve de mouvement pur** après chaque extraction :

```bash
grep -v '^[[:space:]]*$' /tmp/before/mod.rs | sed 's/^[[:space:]]*//' | sort > /tmp/a
cat src-tauri/src/orchestrator/*.rs | grep -v '^[[:space:]]*$' | sed 's/^[[:space:]]*//' | sort > /tmp/b
comm -23 /tmp/a /tmp/b     # doit être VIDE
```

- Snapshot tar avant chaque étape (pas de git).
- Ne jamais placer les tests sous un dossier `/tests/` : `check-rule-literals.sh` les ignorerait.
- `orchestrator/tests.rs` (2 530 lignes) reste un module enfant ; ne pas le déplacer.

## 7. Pièges connus

| Piège | Conséquence |
|---|---|
| Éditer un corps pendant un déplacement | la preuve `comm` échoue, rollback obligatoire |
| Élargir un champ en `pub(crate)` | le module est mal découpé ; remettre le type dans le parent |
| `use stages::*` dans `mod.rs` | collisions de noms tardives et confuses |
| Tests sous `src-tauri/tests/` | exclus silencieusement du scan des littéraux |
| `cargo fmt` après déplacement | doit être idempotent ; sinon indentation modifiée |
| `dist/` dans le dépôt | fausse toutes les mesures de taille |
| `RUSTSEC-2026-0387` | risque accepté, documenté dans `SECURITY.md` ; réexaminer à la montée d'`age` |

## 8. Commandes utiles

```bash
make check                     # porte complète
./scripts/verify-v1-limitee.sh # vérification + journal assaini
./scripts/make-baseline.sh     # baseline SHA-256
./scripts/export-source.sh     # export hors dépôt
cargo test -p aak-tauri --lib  # suite orchestrateur
npm --prefix src-ui test       # Vitest
```

## 9. Reprise dans une nouvelle session

Message d'ouverture recommandé :

> Lis `docs/HANDOFF.md`, puis `docs/PLAN.md` sections P49 à P52 et `docs/CONTEXT.md`
> sections 0.39 à 0.42. Termine le lot 3 (hexadécimal, bijections), puis exécute le lot 4
> selon le blueprint du handoff, une extraction à la fois avec `make check` après chacune.

## 10. Sources de vérité

| Sujet | Fichier |
|---|---|
| Décisions | `docs/aak/AAK_Decisions_2026-11-05.md` (v2.8) |
| Journal des phases | `docs/PLAN.md` |
| État consolidé | `docs/CONTEXT.md` |
| Architecture | `docs/DESIGN.md` |
| Blueprint de décomposition | `docs/DECOMPOSITION.md` |
| Preuves de décomposition | `docs/DECOMPOSITION-EVIDENCE.md` |
| Dépendances | `docs/DEPENDENCIES.md` |
| Acceptance production | `docs/ACCEPTANCE-PRODUCTION.md` |
| Couverture | `docs/COVERAGE.md` |
| CI et remote | `docs/CI.md` |
| Sécurité | `SECURITY.md` |
| Traçabilité | `docs/aak/g07/traceability.toml` |
| Plan V1 complète | `docs/aak/AAK_Plan_V1_Complete.md` |
| Plan d'exécution (hors dépôt) | `~/.opencode/plan/AAK_V1_Complete_Plan_Execution.md` |
| Sept chantiers (hors dépôt) | `~/.opencode/plan/AAK_Chantiers_7_Plan_Implementation.md` |

Archive de session recommandée avant de tourner la page :

```bash
opencode session export <id> > ~/aak-session-2026-11-23.json
```

Ne pas réimporter cette archive pour « repartir propre » : elle recrée 5 002 messages (~26 Mo)
et sature immédiatement le contexte. Elle sert d'archive, pas de reprise.

## 11. Audits non vérifiés

Ces points n'ont pas été tranchés par `@Security` (budget d'étapes épuisé) et doivent être
traités avant de qualifier quoi que ce soit :

| Point | État |
|---|---|
| Confinement de `deliver_export_package` (répertoire de livraison) | **vérifié le 24 nov.** : canonicalisation, refus symlink, `create_new`, relecture SHA-256, package livré vérifié |
| Rétention et suppression (`retention.rs`, `deletion.rs`, `closure.rs`) | **vérifié le 24 nov.** : modèles purs, aucune suppression réelle, purge `Simulated` |
| Sinks frontend (`bridge.ts`, `tauri-bridge.ts`, `secret-ui.ts`) | **vérifié le 24 nov.** : secrets via `textContent`, erreurs échappées, buffers remis à zéro |
| Accessibilité réelle des avis RustSec ignorés | **vérifié le 24 nov.** : `glib`/`proc-macro-error` absents de l'arbre macOS ; `p256` compilé mais non exercé |
| Couverture de tests | mesurée : 78,66 % lignes (`docs/COVERAGE.md`) ; `commands.rs` non couvert |
| Test intermittent | **stable sur 5 runs Rust + 5 runs Vitest** ; cause historique non reproduite |

## 12. Blocages fonctionnels avant clôture

Les deux capacités ci-dessous, décidées mais non implémentées au 20 novembre, sont **soldées le
23 novembre 2026** (voir §3, Lot A). Le tableau reste comme historique.

| # | Capacité | État | Preuve | Critère de sortie |
|---|---|---|---|---|
| 1 | Commande de diagnostic F1 (`run_f1_replay`) | **[x] livrée** | commande `#[cfg(debug_assertions)]` dans `commands.rs` et `lib.rs` ; trace + preuve `f1_replay_<audit>.json` sur `Clé A` ; quatre tests dans `f1_replay.rs` | satisfait |
| 2 | Interface EC `REM04`/`REM06` | **[x] livrée** | formulaire EC avec SID et nom de règle, validation, quatre actions ; test Vitest et test moteur Rust | satisfait |

Ces deux points ne bloquent pas les campagnes existantes : `C-EC` peut rester `PARTIAL`.
Ils bloquent la revendication « V1 complète implémentée ».
