# Sécurité — état des dépendances et des risques acceptés

Dernière revue : 25 novembre 2026 (`cargo audit` + revue ciblée §11, consolidation P58–P69).

## Revue ciblée du 24 novembre 2026

| Point | Constat |
|---|---|
| `deliver_export_package` | répertoire de livraison confiné sous `Clé A` (canonicalisation + refus de symlink), fichiers créés en `create_new`, relecture SHA-256 et vérification T1.1 de la copie livrée |
| Rétention / suppression | `retention.rs` et `deletion.rs` sont des modèles purs : aucun `fs::remove`, purge uniquement `Simulated` ; `closure.rs` valide des gates, sans suppression |
| Sinks frontend | aucun `innerHTML` avec un secret ; codes et secrets écrits via `textContent` ; erreurs échappées ; buffers de saisie remis à zéro après `submitSecret` |
| `RUSTSEC-2024-0429` (`glib`) | absent de l'arbre macOS de référence (`cargo tree -i glib` vide) ; Linux/GTK uniquement |
| `RUSTSEC-2024-0370` (`proc-macro-error`) | absent de l'arbre résolu actuel ; build-only s'il réapparaît |
| `RUSTSEC-2026-0387` (`p256`) | compilé via `age`, aucun appel AAK à `p256` ; `aak-export` utilise `x25519`/`scrypt` |
| `cargo audit` | 0 vulnérabilité, 2 avertissements autorisés (`basic-toml`, `chrono` non maintenus) |
| `npm audit` | 16 alertes Dependabot, toutes **dev-only** (Vite/Vitest/tinypool/esbuild) ; upgrade Vite 8.3.8 + Vitest 5.1.1 + jsdom 31.0.1 ; **0 vulnérabilité** après upgrade |
| `npm audit --omit=dev` | 0 vulnérabilité ; étape ajoutée à `check-all.sh` |
| Dependabot | 16 alertes dev-only initiales, ramenées à **1 alerte modérée** après upgrade ; l'alerte restante correspond à `RUSTSEC-2026-0387` (`crypto-bigint` via `age`/`p256`), déjà acceptée dans `.cargo/audit.toml`. Dependabot ne lit pas cette configuration : à dismisser comme risque accepté après revue. |

## Vulnérabilités et avertissements

| Avis | Crate | Nature | Décision |
|---|---|---|---|
| `RUSTSEC-2026-0387` | `crypto-bigint` 0.5.5 | variabilité temporelle d'opérations censées être constant-time | **risque accepté, documenté** |
| `RUSTSEC-2024-0429` | `glib` | *unsoundness* de `VariantStrIter` | non expédié (Linux/GTK uniquement) |
| `RUSTSEC-2024-0370` | `proc-macro-error` | non maintenu, aucune vulnérabilité | dépendance de build transitive |
| `RUSTSEC-2026-0374` | `basic-toml` | non maintenu | dépendance de build transitive |
| `RUSTSEC-2026-0543` | `chrono` | non maintenu | à remplacer lors d'une montée de version |

## Export `TEST` — limites explicites (24 novembre 2026)

L'export est **refusé en `PRODUCTION`** (`EXPORT_CRYPTO_NOT_QUALIFIED_FOR_PRODUCTION`).
En `TEST`, les limites suivantes sont assumées et affichées par l'axe T1.1 :

- les clés Ed25519/x25519 sont dérivées de `audit_id` pour le déterminisme des tests ; elles ne
  fournissent **aucune authenticité** face à un tiers qui connaît l'identifiant ;
- le `TrustStore` est auto-ancré sur la clé de test ; l'axe `trust` ne prouve rien ;
- `report.pdf` est livré **en clair** ; seul le manifeste est chiffré ;
- le secret de remise de 60 s n'est **pas** une clé de déchiffrement ;
- `disclosure` vaut `CLEAR_REPORT`, pas `REDACTED`.

Une version qualifiée exigera une clé protégée hors ligne/secure element, une ancre de confiance
externe et le chiffrement de tous les livrables.

## Corrections du 24 novembre 2026 (P0/P1)

| Constat | État |
|---|---|
| SEC-19 gates de clôture exhaustifs | **corrigé** : `ClosureRecord::validate` exige les 14 gates, y compris pour `Complete` |
| SEC-03 autorisation livraison | **corrigé** : `verify_export_axes`/`deliver_export_package` exigent `auditor`, phase Report/Closed, commit gate et `PublishedVerified` |
| SEC-06 manifeste vs copie livrée | **corrigé** : `report.json`/`report.md` écrits et copiés ; chaque entrée est vérifiée (taille + SHA-256) ; fichiers inattendus refusés |
| SEC-04 approbation réseau | **corrigé** : digest de liste lié à l'approbation, mutations verrouillées après approbation, indexation via `get()` |
| SEC-25 ACL Tauri | **corrigé** : permissions `allow-*` par commande, capability `default` limitée, gate `check-tauri-permissions.sh` |
| SEC-26 CI | **corrigé** : `permissions: contents: read`, credentials non persistés, actions épinglées par SHA, `npm ci --ignore-scripts` |
| SEC-01/02 export TEST | **documenté, non corrigé** : clés déterministes, PDF en clair, secret 60 s non déchiffrant, axe `CLEAR_REPORT` ; production refusée |
| SEC-20 réconciliation Step 8 | **corrigé** : `ReconciliationProof` porte un `ArtifactRef` non vide (sha256/revision/len) |
| SEC-21 deletion confirmée | **corrigé** : `DeletionRecord` non exhaustif, `confirmed()` vérifie le plan et l'ensemble exact des emplacements |
| SEC-22 `SystemRoot` | **corrigé** : chemins `C:\Windows\System32` fixes, PowerShell dans `WindowsPowerShell\v1.0` |
| SEC-23 approbation EC | **corrigé** : `execute_ec_remediation` prend `&mut SingleUseEcApproval` et la consomme dans l'adaptateur |
| SEC-24 Backup B | **corrigé** : le paquet publié est revérifié (manifeste + T1.1) avant packaging |
| SEC-17 superviseur | **corrigé par P58** (voir plus bas) : `CancelToken` partagé, checkpoints avant chaque paire/contrôle, reset contrôlé ; l'annulation d'un sous-processus reste bornée par son budget |
| SEC-05/07/08/09/10/11/12/15 | **historique** : ces points sont repris dans P3, P4 et P58–P69 ; ne pas lire cette ligne comme l'état final |

## Corrections P3 (25 novembre 2026)

| Constat | État |
|---|---|
| Indexation des masques réseau | **corrigé** : `r_applicable_mask`/`r_covered_mask` accédés via `get_mut`, slot invalide refusé |
| R19 compté couvert sans observation | **corrigé** : R19 reste applicable mais n'est plus marqué couvert sans preuve indépendante |
| Injection d'en-tête HTTP/RTSP par hostname | **corrigé** : `is_safe_hostname` refuse `-` initial et CR/LF ; HTTP/RTSP/NET05 valident avant interpolation |
| `resolve_program` acceptait un chemin arbitraire | **corrigé** : seuls les programmes catalogués sont résolus |
| `NotApplicable` en profil Demo sans réserve | **corrigé** : réserve obligatoire comme `Deferred`/`PassedWithReserve` |
| Espace libre simulé en production | **corrigé** : `fs2::available_space` utilisé pour l'origine réelle |
| R18/R19, réconciliation publication/`Backup B`, annulation en vol | **corrigés par P58/P60/P62/P69** ; les parsers DNS/LLMNR et les racines navigateurs restent des résidus documentés. Windows runtime non vérifié |

## Corrections P4 (25 novembre 2026)

| Constat | État |
|---|---|
| SEC-05 code dirigeant rejouable | **corrigé dans le processus** : génération consommée par décision, slot 0 zeroizé après D06 et après chaque validation/confirmation Stage 8 ; D06 exige un code frais. Le compteur n'est pas persisté et repart à zéro à la réouverture (les handles ne survivent pas au redémarrage) |
| SEC-07 copies de secrets IPC | **partiellement corrigé, réduit par P64/P65** : `Zeroizing` côté noyau, IPC binaire (`Response`/corps brut), fenêtre dédiée ; la copie Tauri/webview et la chaîne JS d’affichage restent hors du contrôle du cœur |
| SEC-08 symlinks/permissions volume | **corrigé sur Unix (testé)** : `O_NOFOLLOW`, permissions `0600`, probe `Clé B` en `create_new`, racine canonisée, lectures sensibles refusant les symlinks. Windows : reparse point ouvert sans suivi puis refusé sur attribut, **runtime non vérifié** |
| SEC-09 rollback surévalué | **corrigé par P59** : `ROLLBACK_FAILED` distinct, proposition et pré-état persistés (schéma v4), approbation invalidée au redémarrage, bit `ec_verified_mask` effacé, rollback relu et vérifié |
| SEC-11 code dirigeant faible | **corrigé par P66** : longueur minimale via `POLICY` (`HYP-DIRECTOR-CODE-MIN-12` en `TEST`), puis `CODE_STRENGTH_V1` (uniforme, séquences, mots faibles, classes) et score consultatif ; la valeur métier de production reste `POLICY_UNRESOLVED` par conception |
| SEC-15 secret d'export relisible | **corrigé** : lecture unique, slot 3 zeroizé, handle effacé et session de remise terminée ; une seconde lecture renvoie `EXPORT_SECRET_ALREADY_REVEALED` |
| SEC-12 filtre de secrets | **corrigé par P61** : scanner déterministe (marqueurs, entropie non-hex, allowlist) + secret actif brut/hex ; l'allowlist et les faux positifs restent à maintenir |
| SEC-18 import de cibles | **corrigé par P63** : fichier sélectionné, contenu copié sous `Clé A/imports/<sha256>.toml`, parsing de la copie ; plus de chemin arbitraire ni de lecture directe de l'original |
| Réconciliation `ReconciliationProof` | **corrigé par P60/P69** : publication et `Backup B` ont des chemins de production (`reconcile_publication`, `reconcile_backup_from_store`) ; `reconcile_step8` reste l'helper de publication/test, plus un chemin de production pour `Backup B` |

## Corrections P58–P69 (25 novembre 2026)

| Phase | État |
|---|---|
| P58 annulation coopérative | **corrigé** : `CancelToken` partagé `Arc<AtomicBool>`, checkpoints superviseur avant chaque paire/contrôle, reset au déverrouillage/reprise, relecture EC post-effet avec jeton neuf |
| P59 EC après redémarrage | **corrigé** : proposition et pré-état borné persistés (schéma v4), approbation invalidée, `EC_APPROVAL_INVALIDATED_BY_RESTART`, rollback possible, snapshot sans secret |
| P60 publication interrompue | **corrigé** : écriture interrompue marquée, réconciliation en lecture seule (manifeste + SHA-256), `PublishedVerified` ou partiel avec nouveau plan, pas de republication après succès |
| P61 fuite de secrets | **corrigé** : scanner déterministe (marqueurs, entropie non-hex, allowlist) + secret actif brut/hex sans exposition ; export bloqué avec code de champ |
| P62 R18/R19 | **corrigé** : seul `DataQuality::Valid` couvre ; R18/R19 applicables, hors numérateur, mentionnés dans le rapport |
| P63 import de cibles | **corrigé** : sélection native par fichier, contenu envoyé au backend, copie sous `Clé A/imports/<sha256>.toml`, parsing de la copie, répertoire symlinké refusé |
| P64 IPC secret | **corrigé** : réponses `tauri::ipc::Response` (`ArrayBuffer`), soumission en corps brut préfixé ; plus de tableau JSON de nombres |
| P65 fenêtre SECRET_UI | **corrigé** : lecture et saisie isolées dans une fenêtre ouverte par commande Rust à label/URL fixes ; la fenêtre principale ne peut plus appeler `read_*` ni `submit_secret_ui` |
| P66 force du code | **corrigé** : `CODE_STRENGTH_V1` (uniforme, séquences, mots faibles, classes) + score consultatif ; longueur minimale via `POLICY` |
| P67 Windows reparse | **partiel** : test Windows ajouté (symlink fichier, marqueur `NOT_EXERCISED_PRIVILEGE` si privilège absent) ; runtime Windows réel non exécuté |
| P68 SEC-05 | **documenté et testé** : aucun handle dirigeant après `open_existing`, garde process-locale |
| P69 `Backup B` UNKNOWN | **corrigé** : intention de sauvegarde persistée, vérification en lecture seule de `Clé B`, `ResolvedCommitted`/`ResolvedNoEffect`/bloqué, clôture après réconciliation sans rejeu |

Limites maintenues : chaînes JS non zeroizables, copies Tauri/webview/OS, symlinks parents hors modèle, export `TEST` (`CLEAR_REPORT`), `1A-02`, `p256`, classifieur R18, runtime Windows non exécuté, acceptance production/OD-4, CI GitHub bloquée par la facturation.

**État consolidé au 1er décembre 2026** : aucun constat `[BLOCKING]`/`[CRITICAL]` connu non traité. Les constats `[IMPORTANT]` des audits P0–P3 sont corrigés ou explicitement convertis en limites assumées ci-dessus. La gate locale est verte (510 tests Rust, 511 attributs, 108 Vitest, baseline 295 fichiers historique) ; `check-release` confirme l'absence de `test-harness` et des commandes de laboratoire dans le binaire release ; `K_time` est stockée avec permissions `0600` sur `A` et protégée par une ancre HMAC, et son enveloppe `K_enc` est livrée (`time_key.sealed`) avec déverrouillage de session obligatoire avant ouverture en production ; la CI GitHub macOS/Windows est verte (runs `46615397035` et `46615397008`). Risque dépendance suivi : `RUSTSEC-2026-0620` (`curve25519-dalek 4.1.3` via `age`/`x25519-dalek 2`) ; X25519 n'est plus émis en production, la lecture historique reste limitée aux paquets approuvés. Aucune capacité n'est qualifiée ; la protection `Clé A` est livrée au niveau primitives, fichiers et déverrouillage de session.

## Analyse de `RUSTSEC-2026-0387`

- Chaîne : `aak-export` → `age` → `p256` → `elliptic-curve` → `crypto-bigint 0.5.5`.
- `p256` n'est pas optionnel dans `age` 0.12 : il ne peut pas être retiré par une
  fonctionnalité Cargo.
- Le produit utilise `age::x25519` et `age::scrypt` uniquement ; le chemin `p256` est compilé
  mais **jamais exécuté** par le code AAK.
- Aucune version corrigée n'est disponible en amont : `crypto-bigint >= 0.7.6` exige
  `elliptic-curve 0.14`, non publié par `age` à cette date.

**Réexamen obligatoire** : dès qu'`age` met à jour sa pile de courbes, retirer l'exception de
`.cargo/audit.toml` et vérifier `cargo audit` sans ignore.

## Ce que le dépôt ne contient pas

- aucun secret, clé privée ou certificat ;
- aucune donnée client ou de mission réelle ;
- aucune preuve de qualification revendiquée.

## Bonnes pratiques appliquées

- `cargo audit` exécuté par `make check` ;
- `scripts/scan-secrets.sh` exécuté par `make check` ;
- permissions Tauri limitées aux commandes réellement exposées ;
- aucun `unwrap()` dans le code de production des bibliothèques.

## Signalement

Toute vulnérabilité doit être consignée dans ce fichier avec : avis, chaîne de dépendance,
chemin d'exécution réel, décision et condition de réexamen.
