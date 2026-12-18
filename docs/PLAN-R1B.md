# PLAN R1b — Design system V24.6.5 et contrats backend

Status: Validated
Sources: `DECISIONS-D20-D28.md`, `R1B-PLAN.md`, `R1B-CONFORMITY-MATRIX.md`,
`ORDER-V2-CONTRACT.md`, `LICENSE-AND-FOLLOWUP.md`, `RISK-POLICY-D21.md`.

> Validation : GO du porteur produit du 10 décembre 2026 (« Oui, lancer ») pour R1b-01
> (design system) et les contrats backend. Ce plan ne couvre ni l'intégration des écrans,
> ni le remplacement du cockpit, ni le moteur complet : chaque phase reste derrière un flag.

## Périmètre

- Phase C1 : design system namespacé, composants typés, shell squelette, registre des écrans.
- Phase C2 : contrat `AAK-ORDER-V2` (Rust + miroir TS), validation pure, aucun I/O.
- Phase C3 : licence 365 j + 15 j et gates d'écran (Rust + miroir TS), état pur.
- Phase C4 : registre de missions v3 (séquence, lien licence, tombstones) + miroirs TS.
- Phase C5 : adaptateur `CockpitEngineAdapter` (mapping seul, allowlist de commandes).
- Hors périmètre : câblage des 16 écrans, migration réelle des données, calcul D21 dans le
  moteur, U11, EC 4 étapes. Ces travaux suivent dans les vagues R1b-02 à R1b-04.

## Phases

| Phase | Contenu | Fichiers (max 5) | Tests d'acceptance | État |
|---|---|---|---|---|
| **C1** | Design system : tokens, base, `h`/`patch`, composants, shell, registre des 16 écrans + `missions`/`expired` | `src-ui/src/v2465/dom.ts`<br>`src-ui/src/v2465/theme.css`<br>`src-ui/src/v2465/components.ts`<br>`src-ui/src/v2465/shell.ts`<br>`src-ui/src/v2465/design-system.test.ts` | `npm --prefix src-ui run typecheck`<br>`npm --prefix src-ui test -- v2465` | [x] |
| **C2** | `AAK-ORDER-V2` : enveloppe, `company`, validation (taille, champs inconnus, SIRET/Luhn, rôles, sites), digest, refus V1 en PRODUCTION | `src-tauri/src/order_v2.rs`<br>`src-tauri/src/lib.rs`<br>`src-ui/src/v2465/order-v2.ts`<br>`src-ui/src/v2465/order-v2.test.ts` | `cargo test -p aak-tauri --features test-harness order_v2_`<br>`npm --prefix src-ui test -- order-v2` | [x] |
| **C3** | Licence : états `ACTIVE`/`GRACE`/`EXPIRED`/`TIME_UNAVAILABLE`, bornes 365/15 j, gates `missions`/`expired`/`nouvelAudit`/`suivi` | `src-tauri/src/license.rs`<br>`src-tauri/src/lib.rs`<br>`src-ui/src/v2465/license.ts`<br>`src-ui/src/v2465/license.test.ts` | `cargo test -p aak-tauri --features test-harness 'license::'`<br>`npm --prefix src-ui test -- license` | [x] |
| **C4** | Registre v3 : `auditSequence`, `previousAuditId`, `licenseId`, `nextAuditDueUtcS`, `reportDigest`, `closureProfile`, tombstone `PURGED` | `src-tauri/src/mission_registry.rs`<br>`src-tauri/src/ipc_dto.rs`<br>`src-tauri/src/lib.rs`<br>`src-ui/src/types.ts` | `cargo test -p aak-tauri --features test-harness 'mission_registry::'`<br>`npm --prefix src-ui run typecheck` | [x] |
| **C5** | Adaptateur : `UiProjectionDto` → `CockpitView`, `CockpitCommand` → `UiEventDto`, refus `NOT_IMPLEMENTED`, secrets `SECRET_REQUIRED`, zéro secret | `src-ui/src/v2465/contracts.ts`<br>`src-ui/src/v2465/adapter.ts`<br>`src-ui/src/v2465/adapter.test.ts` | `npm --prefix src-ui test -- adapter` | [x] |

## Journal

- **C1–C4 réalisés le 10 décembre 2026** : `cargo test -p aak-tauri --features test-harness`
  → 213 tests, `cargo clippy -D warnings` et `cargo fmt --check` verts ;
  `npm --prefix src-ui test` → 154 tests, `tsc --noEmit` vert.
- **C5 réalisé le 10 décembre 2026** : `toView` ne calcule ni risque, ni score, ni licence ;
  les champs absents sont nommés dans `unavailable`. `toUiEvent` refuse `NOT_IMPLEMENTED`
  (démo, `applyAction`, import direct) et `SECRET_REQUIRED` (reprise, déverrouillage,
  validation dirigeant, backup avec phrase secrète). 6 tests.
- **Vague 1 réalisée le 10 décembre 2026** :
  - `AAK-ORDER-V2` branché dans le chemin chiffré B1 ; V1 refusée en PRODUCTION, V2 liée
    par l'Envelope ID et le digest.
  - Licence démarrée à l'activation, stockée dans `aak/license.json` (atomique, `0600`),
    relue dans la projection avec l'état recalculé et les gates.
  - `UiProjectionDto` expose `license` et `gates` ; l'adaptateur les mappe sans calcul.
  - Nouvelle entrée V24.6.5 derrière `?ui=v2465` / `localStorage["aak.ui"]`, avec
    `commande`, `missions` (liste en lecture seule) et `expired`.
  - Tests : 216 tests Rust, 169 tests UI, 27 tests `v2465`.
- **`./scripts/check-all.sh` → `check-all=OK`** (vague 1) : 216 tests Rust, 169 tests UI,
  9 tests helper, 158 capacités, permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **`./scripts/check-all.sh` → `check-all=OK`** (après C5) : 213 tests Rust, 160 tests UI,
  9 tests helper, 158 capacités, permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **Vague 2 réalisée le 10 décembre 2026** :
  - `CompanyProfile` V2 exposé en lecture seule dans `UiProjectionDto.company` (identité,
    dirigeant, organisation, informatique, activité, ressenti, commande).
  - `activation` : Envelope ID, déverrouillage de commande par `SECRET_UI`, démarrage licence.
  - `entreprise` : profil complet en lecture seule, sans mutation.
  - `auditeur` : D02, D04, D05, D06 et D07 dans l'ordre strict ; D04 et D07 passent par
    `SECRET_UI` ; D03 reste dans le cockpit classique jusqu'à la vague 3.
  - `login` : entrée auditeur, session 72 h, renouvellement par code dirigeant.
  - `missions` : ouverture d'une mission avec `auditId`/`assetId` préremplis et configuration
    explicite (`keyAId`, `keyBDir`, Envelope, environnement, OS, réseau).
  - Tests : 217 tests Rust, 173 tests UI, 31 tests `v2465`.
- **`./scripts/check-all.sh` → `check-all=OK`** (vague 2) : 217 tests Rust, 173 tests UI,
  9 tests helper, 158 capacités, permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **Vague 3 réalisée le 10 décembre 2026** :
  - `app.ts` découpé en modules `screens/` (order, auditor, missions, network, expired,
    context) ; le contrôleur ne rend plus que le shell, l'état et les actions.
  - `declaration` : D03, import TOML, ajout de pièces et de postes, synchronisation du parc.
  - `scan` : approbation du plan, observation des voisins, confirmation des cibles,
    progression des couples, clôture partielle et voie poste seul avec réserve.
  - `carte` : pièces et postes, confirmer, renommer, déplacer, exclure, synchroniser.
  - `securite` : constats réseau, couverture hôte, R20 en sonde active séparée, réserve
    poste seul.
  - Tests : 176 tests UI, 34 tests `v2465` ; Rust inchangé à 217.
- **`./scripts/check-all.sh` → `check-all=OK`** (vague 3) : 217 tests Rust, 176 tests UI,
  9 tests helper, 158 capacités, permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **Vague 4 réalisée le 10 décembre 2026** :
  - `postes` : liste des sessions, inclusion d'un poste (asset, nom, hostname, identifiant
    matériel), vérification des mises à jour.
  - `poste` : baseline P1, 8 modules, checkpoints, décisions Corriger / Plus tard / Ne pas
    corriger avec justification, revue des modules.
  - `remediation` : EC en 4 étapes (proposer, approuver, exécuter et vérifier, rollback),
    codes qualifiés, cible non secrète, aucun `applyAction` en un clic.
  - Tests : 181 tests UI, 39 tests `v2465` ; Rust inchangé à 217.
- **`./scripts/check-all.sh` → `check-all=OK`** (vague 4) : 217 tests Rust, 181 tests UI,
  9 tests helper, 158 capacités, permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **Vague 5 réalisée le 10 décembre 2026** :
  - `cloture` : couverture, checklist des gates, réserves, préparation du rapport,
    soumission du candidat, validation dirigeant, livrables, secret 60 s, Backup B et clôture.
  - `rapport` : 9 sections publiques, lecteur U11 après publication vérifiée, aucun PDF clair
    ni impression navigateur.
  - `secret` : révélation bornée à 60 s via la fenêtre sécurisée, fermeture/destruction,
    vérification des axes T1.1 et remise TEST.
  - Tests : 186 tests UI, 44 tests `v2465` ; Rust inchangé à 217.
- **`./scripts/check-all.sh` → `check-all=OK`** (vague 5) : 217 tests Rust, 186 tests UI,
  9 tests helper, 158 capacités, permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **Vague 6 réalisée le 10 décembre 2026** :
  - `suivi` : licence, missions, séquence, date du prochain audit et signalement du retard.
  - `nouvelAudit` : audit précédent clôturé, licence `ACTIVE`, séquence suivante, nouveaux
    identifiants, Envelope ID et création liée à l'audit précédent.
  - Commande Tauri `set_next_audit_due` : écriture dans le registre v3, date bornée à trois
    mois par l'UI.
  - `previous_audit_id` : lié à la création de mission dans le registre v3.
  - Rescan comparatif et exclusions `keep`/`lift` : non exposés par le backend, notice
    explicite dans les écrans ; à brancher en vague 6.1.
  - Tests : 217 tests Rust, 189 tests UI, 47 tests `v2465`.
- **`./scripts/check-all.sh` → `check-all=OK`** (vague 6) : 217 tests Rust, 189 tests UI,
  9 tests helper, 158 capacités, 21 permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **Vague 6.1 réalisée le 10 décembre 2026** :
  - `RescanView` Rust : comparaison du parc courant avec le snapshot de l'audit précédent,
    changements `nouveau` / `disparu` / `modifie` et exclusions héritées.
  - Revue `keep` / `lift` enregistrée par `stage6ReviewExclusion` et affichée dans la carte.
  - L'écran `carte` affiche le rescan uniquement si un audit précédent lisible est lié.
  - Tests : 190 tests UI, 48 tests `v2465` ; Rust complet en cours de vérification.
- **`./scripts/check-all.sh` → `check-all=OK`** (vague 6.1) : 217 tests Rust, 190 tests UI,
  9 tests helper, 158 capacités, 21 permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **Vague 7 — validation en cours (10 décembre 2026)** :
  - FR/EN : les titres, libellés, boutons, messages, placeholders, noms de modules et
    motifs dynamiques des 16 écrans sont traduits ; les statuts techniques restent des codes.
  - Accessibilité : focus sur le titre à chaque changement d'écran, lien d'évitement
    « Aller au contenu », styles de focus existants.
  - No-demo : test de source `v2465` sans `demoHints`, `sampleFile`, `FileSaver`,
    `report-pdf`, `print-report`, `window.print` ; les écrans n'appellent pas `applyAction`.
  - Reste : audit clavier/contraste/zoom, VoiceOver/NVDA, builds macOS/Windows,
    gates R6-A/B/C.
  - Tests : 195 tests UI, 52 tests `v2465`.
- **`./scripts/check-all.sh` → `check-all=OK`** (wave 7 i18n) : 217 tests Rust, 195 tests UI,
  9 tests helper, 158 capacités, 21 permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **`./scripts/check-all.sh` → `check-all=OK`** (base vague 7) : 217 tests Rust, 194 tests UI,
  9 tests helper, 158 capacités, 21 permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **Dette de découpage résorbée le 14 décembre 2026** : `app.ts` 1 191 → 449 lignes
  (`app/navigation`, `focus`, `actions`, `alfred`, `content`, `workflow`, `missions`) ;
  `network.ts`, `hosts.ts` et `report.ts` éclatés en modules d'écran (max 266 lignes),
  barrels d'export inchangés. Tests : 201 UI.
- **Revue finale (10 décembre 2026)** : correctifs de sécurité appliqués — licence PRODUCTION
  non authentifiée refusée, `audit_id` existant refusé, audit précédent clôturé/non purgé et
  licence ACTIVE vérifiés, rescan limité à l'audit précédent identifié et snapshot borné,
  écritures `O_NOFOLLOW`, lectures bornées, revue d'exclusion avec acteur/phase et persistée,
  `same_device` à identifiants forts, `next_sequence_available` calculé. Tests : 222 Rust,
  195 UI. Points ouverts : focus en cours de saisie, `K_mac` PR6, builds macOS/Windows,
  campagne a11y manuelle. Détail : `REVIEW-FINAL-2026-12-10.md`.
- **`./scripts/check-all.sh` → `check-all=OK`** (revue finale) : 222 tests Rust, 195 tests UI,
  9 tests helper, 158 capacités, 21 permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **D29 — `K_mac` volume-level (11 décembre 2026)** : enveloppe
  `aak/volume_protection.bin` liée à `volume_id` + `key_a_id`, dérivation HKDF séparée des
  clés de mission, licence HMAC-SHA256 (`protection: K_MAC`), `K_time` et
  `org_signing.seed` scellés sous les clés volume, migration des sceaux mission. Un audit
  de suivi peut rouvrir licence et temps avec la seule phrase secrète de `Clé A`.
  Tests : 226 Rust (dont séparation de domaine sur le même MK, migration, altération de
  licence, reset de temps refusé, projection PRODUCTION), 195 UI. Détail :
  `DECISIONS-D29.md`.
- **`./scripts/check-all.sh` → `check-all=OK`** (D29) : 226 tests Rust, 195 tests UI,
  9 tests helper, 158 capacités, 21 permissions Tauri, scan de secrets et `cargo audit`
  (2 avertissements `unmaintained` autorisés : `basic-toml`, `chrono`).
- **D30–D35 et Lot 2 (11 décembre 2026)** :
  - verrou d’inactivité persistant MACé, EC gelées après soumission, conflits de politique
    fail-closed, snapshots `AAKSNAP2` avec `K_snapshot`, kit de récupération volume,
    restauration/rotation de phrase, liaison `volume_id`/`key_a_id` ;
  - focus conservé au changement de langue/thème, archivage/purge des missions, disposition
    des pièces (coordonnées/étage/ton/alertes), historique EC persistant, i18n des nouveaux
    libellés ;
  - tests : 237 Rust, 198 UI, `check-all=OK` ;
  - **reste avant clôture Lot 2** : campagne a11y manuelle macOS (VoiceOver, zoom 200/400 %,
    contrastes) et dette de découpage des gros écrans. Aucune validation manuelle n’est
    revendiquée par l’agent.
- **Lot 3 — PR0 (11 décembre 2026)** : ratification H-06/H-10/H-11/H-14
  (`RATIFICATION-H06-H14.md`), D21 déclarée validée, décisions restantes de `R1B-PLAN`
  closes, audit G-08/`QUALIFICATION-STATUS` (`G08-CLEANUP-AUDIT.md`), arithmétique Windows
  vérifiée contre le manifeste (26 contrôles, H23 hors produit, 25 au dénominateur,
  23 candidats, cible 18/25) et cohérence manifeste/code via `check-capabilities`.
- **Lot 4 — réseau et collecte (11 décembre 2026)** : R08 devient SNMP UDP/161 et le service
  `snmp` est ajouté ; R06 fait `USER anonymous`/`PASS`, R07 négocie RFB, R12 est borné au
  banner SSH et marqué `PARTIAL` ; R11/R13 Windows sont `UNAVAILABLE:28` ; R24 lit le
  chiffrement Wi-Fi ; H07 lit l’âge des signatures ; les parsers H05/H08/H13 utilisent des
  sorties PowerShell typées indépendantes de la langue ; REM06 cible `-Name` ; NET07 utilise
  des sockets passifs natifs sans `tcpdump` ; R03 couvre MongoDB/Redis/Elasticsearch en plus
  des trois bases existantes. Détail : `NETWORK-POLICY-DECISIONS.md`.
  Reste d’acceptance : élévation en lecture seule qualifiée, SRVSVC/R01 et PU R02/H11.
- **Lot 5 — PR8 dry-run (11 décembre 2026)** : `check-production --dry-run` réparé pour le
  manifeste v7/158 entrées, SBOM CycloneDX du graphe release (364 composants, sans
  doublures), `check-release=OK`, `check-production --release` fail-closed, pré-état EC
  macOS en lecture seule (11 `PRE_STATE`, aucun `apply`), scan d’historique OK (224
  commits), `check-all=OK` (765 Rust, 198 UI, 9 helper), CI Windows corrigée
  (`cargo-audit` compilé sans dépendre d’`unzip`) et échec de compilation Windows latent
  corrigé (stub non-macOS pour `macos_helper`, dépendances `base64`/`getrandom` limitées à
  macOS, `path` consommé hors Unix) ; cross-check
  `cargo check`/`clippy --target x86_64-pc-windows-msvc` OK ; CI macOS `48900921779` et
  Windows `48900921686` vertes sur `e6945dc`. Blocages
  externes consignés : `qualification/macos.json`/`windows.json`, acceptances C1
  macOS/Windows, certificats et preuve de signature. Aucune preuve d’acceptance fabriquée.
  Détail : `LOT5-RELEASE-READINESS.md`.
- **F1/F2 — statuts et H09 macOS (12 décembre 2026)** : R01 Windows et NET00/NET01 passent
  de `UNAVAILABLE`/`SIMULATED` à `IMPLEMENTED_UNTESTED` (le code réel était déjà branché) ;
  H09 macOS reçoit un collecteur informatif `system_profiler` (Secure Boot + puce), sans
  verdict ; H03/H20 macOS restent refusés faute de source locale fiable. Manifeste 158
  entrées aligné, tests `aak-ports`/`aak-collectors-real`.
- **C1/a11y local (14 décembre 2026)** : `c1-preflight` toujours bloqué sur les preuves
  externes ; UI `typecheck`, **201 tests Vitest** et build verts, test DOM a11y 18 écrans. Revue
  `web-design-guidelines` : label du champ de justification, phases du rail actionnables,
  bug `disabled="false"` corrigé, cartes en `h2`, captions de tables, journal `role="log"`,
  `autocomplete`/`spellcheck` sur les champs code, contraste `muted` clair porté à 5,08:1.
  CI `4bc1114` macOS `49518352067` et Windows `49518346864` vertes. Détail :
  `reports/v1/pilot/accessibility/ui-v2465/local-a11y.md`.
- **Order helper / protection local (14 décembre 2026)** : 7 tests keygen, 6 tests helper
  (dont mapping HTTP H3), 9 tests UI helper, 30 tests ordre `aak-tauri`, fixtures upload OK ;
  DMG macOS non signé produit (`13278ae1…`),
  `check-order-helper-release --prepare=PREPARED_UNSIGNED`, `--release` bloqué sur la
  signature. H4/H5/H6 et D4 restent externes. Détail :
  `reports/v1/acceptance/ORDER-HELPER-PROTECTION-LOCAL.md` ; CI `4bc1114` verte.
- **F3 — décisions H11/R02/R13 (13 décembre 2026)** : H11 implémenté en métadonnées seules
  (macOS `dscl`, Windows `Get-LocalUser`, aucun hash) ; R13 doté de la règle TLS F3 et
  d'une sonde native Windows `SslStream`, avec promotion certificat expiré seulement en
  temps `LocalAnchored` ; R02 reste hors V1/`POLICY_UNRESOLVED` avec conditions
  d'activation documentées. Manifeste : 138 `IMPLEMENTED_UNTESTED`, 14 `UNAVAILABLE`,
  0 `SPECIFIED`, 0 `SIMULATED` ; `check-all` 778 Rust, 198 UI, 9 helper.
  Détail : `DECISIONS-F3-H11-R02-R13.md`.

## Règles

1. Aucun calcul de verdict, priorité, risque, score, gate ou autorisation dans l'UI.
2. Toute donnée absente produit `UNAVAILABLE` ou `POLICY_UNRESOLVED`, jamais une valeur
   favorable.
3. Aucun secret dans les types, le DOM, les logs ou les tests.
4. Chaque phase est indépendante et `cargo`/`vitest`-vérifiable seule.
5. Le cockpit actuel reste le chemin par défaut ; le nouveau shell n'est pas monté par
   `main.ts` avant la vague 1 et son flag.
6. Toute modification de ce plan passe par un avenant daté.

## Critère de sortie global

`scripts/check-all.sh` vert, `cargo clippy -D warnings`, `cargo test --workspace`,
`npm --prefix src-ui run typecheck`, `npm --prefix src-ui test`, `cargo doc`, puis revue
`Test` + `Review` sans `[BLOCKING]`/`[IMPORTANT]`.


## Retour partenaire du 15 décembre 2026 — V25

- **B-01** : parité `UiEventDto` TS/Rust (11 événements ajoutés, test de parité).
- **B-02 / réseau privé** : plages CIDR privées ou lien local en D03, `ScopeGuard` appliqué en mode réel, `tcpdump` retiré de la liste blanche.
- **B-07 / B-12** : `KEY_PASSPHRASE` dans `SECRET_UI` pour les missions production ; politique production 72 h / 12 mois résolue.
- **C-10** : constats réseau G-01 (`Rxx`) persistés et intégrés au rapport ; découverte réelle NET02–NET08 appelée.
- **E-12** : codes d'erreur stables + traduction FR/EN.
- **UX** : type d'appareil (`UNKNOWN` = « Je ne sais pas »), comparaison déclaré/découvert, actions manuelles + recontrôle, pause sûre, S01–S07 dans la nouvelle UI, V25 par défaut avec repli `?ui=legacy`.
- **Validation locale** : `check-all=OK` — 784 tests Rust, 205 tests UI, 9 tests helper, 158 capacités, 27 permissions.
- **B-09** : refus précoce de la sauvegarde simulée en production avant toute écriture, zéroisation de la phrase de passe, garde `Stage8Context` et gate de clôture en production.
- **B-05 / B-06** : origine réseau dérivée du mode réellement utilisé, preuves R19 et rapport cohérents ; progression réseau filtrée des cibles exclues (numérateur et dénominateur).
- **B-10 / B-13** : R20 accessible avant et après le scan (slots de cibles créés à la demande), accord `R20ApprovalRecord` persistant à usage unique lié à la cible et au périmètre, consommé et persisté avant envoi, UI en deux boutons.
- **B-11** : `target_build` obligatoire et exact en production (refus vide/`TEST_UNSPECIFIED`), propagé dans les descripteurs d'export et les axes T1.1 ; ligne « Build cible » dans le rapport.
- **Validation** : `check-all=OK` — 790 Rust, 205 UI, 9 helper, 158 capacités, 27 permissions.
