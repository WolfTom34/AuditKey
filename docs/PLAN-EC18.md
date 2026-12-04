# PLAN-EC18 — Extension des remédiations exécutables (17 EC / 10 AM / 0 HV1)

> **Amendement D15 (4 décembre 2026)** : REM23 est reclassée AM. La cible devient
> 17 EC / 10 AM / 0 HV1 ; le plan P8 ne couvre plus que REM09.

Status: Validated
Sources: `docs/ALIGNMENT-V3/REMEDIATION-CLASSIFICATION-V3.md` (Q0 validé),
`docs/ALIGNMENT-V3/DECISIONS-D14.md`, `docs/CONTEXT.md`, `docs/DESIGN.md` (Validated).

> **Gate** : aucun fichier `.rs` de production n'est modifié avant le passage de ce document
> à `Status: Validated` et l'exécution de
> `scripts/check-plan-gate.sh docs/PLAN-EC18.md`.

---

## 0. Objectif et périmètre

Étendre le moteur EC de 6 à 18 actions, sans dégrader les invariants existants :

- 17 EC : REM01–REM07, REM09, REM11, REM12, REM14, REM16, REM17, REM19, REM20, REM21,
  REM22.
- 10 AM guidées : REM08, REM10, REM13, REM15, REM18, REM23, REM24–REM27.
- 0 HV1.

La classification est faite (Q0). Ce plan couvre la livraison technique. **Classer n'est pas
qualifier** : chaque adaptateur reste `LabUnqualified` en TEST et `SD`
(`SPECIFIED_NOT_DELIVERED`) tant qu'aucune preuve de laboratoire n'existe.

Hors périmètre : POST-PILOTE, étape 9, licence, chiffrement au repos, H04-A, Alfred complet,
règles R02/H11/R10/R24, rétention, refonte UX R1b.

---

## 1. Décisions techniques à valider

| Réf. | Décision | Raison |
|---|---|---|
| T1 | `EcRemediationId` : 18 variantes, discriminants denses `0..=17`, code persisté = numéro REM (1,2,…,7,9,11,…) | Le masque a besoin d'index denses ; le snapshot garde les codes métier stables |
| T2 | `HostCoverageSoA::ec_verified_mask` passe de `[u8; 64]` à `[u32; 64]` ; taille 2 752 B (multiple de 64) | 18 bits > 8 ; `u32` est la plus petite largeur sûre |
| T3 | Snapshot **v10** : `ec_verified_mask: Vec<u32>` ; les fichiers v9 restent lisibles (nombres JSON compatibles) | Évite une migration parallèle ; la version signale le changement |
| T4 | `RemediationPort::verify_remediation_independently` reçoit `target: &EcTargetParams` ; `post_condition`/`readback` deviennent target-aware | REM14/REM16/REM20 ont plusieurs cibles ; REM09/21/23 ont plusieurs conditions |
| T5 | Dispatch interne par familles (`EcFamilyAdapter`) sous le port public inchangé | Évite un fichier de 3 000 lignes ; respecte 300–400 lignes/fichier |
| T6 | Nouveaux adaptateurs : `Command::new(exe).args([...])` uniquement, aucun `sh -c`, aucun `format!` de script | Supprime l'injection et les erreurs de quoting |
| T7 | `package_ref`, `target_ref`, `volume_id`, `profile` sont des **identifiants catalogués**, jamais des chemins libres | Aucune cible arbitraire depuis l'UI |
| T8 | `EcRiskClass` (`REVERSIBLE` / `MAINTENANCE` / `IRREVERSIBLE`) exposé dans le DTO et le rapport | Confirmations et rollback adaptés |
| T9 | Les 9 AM sont un catalogue statique de procédures, sans IPC d'exécution | Aucun chemin produit ne peut les exécuter |
| T10 | Toute nouvelle EC reste `Refused` par défaut ; `LabUnqualified` seulement en TEST | Aucune activation silencieuse en PRODUCTION |
| T11 | Discriminants denses `0..=17` conservés ; le code persisté et l'affichage passent par `u8::from`/`TryFrom`, jamais par `discriminant + 1` | `AAK-EC-EVIDENCE-V1` et les snapshots existants ne changent pas ; `capability.rs:92` est à corriger |
| T12 | La whitelist de restauration des `ec_outcomes` est dérivée de `TryFrom<u8>`, plus une liste codée en dur | `lifecycle.rs:526` rejette déjà REM05 et rejetterait les 12 nouvelles EC |
| T13 | `adapter_qualified` reflète la capacité réelle de l'adaptateur, plus `false` codé en dur | `ec.rs:195` empêche aujourd'hui toute exécution `ProductionQualified` |

---

## 2. Impact map (état HEAD `ed85357`)

| Couche | Fichier | Impact |
|---|---|---|
| Ports | `crates/aak-ports/src/remediation.rs` | Enum 18, codes, `bit() -> u32`, 12 variantes de cible, `EcRiskClass`, signature `verify` |
| Ports | `crates/aak-ports/src/capability.rs` | `Display` REM (ligne 92) et `is_v1_complete()` (6 → 17) ; capacité 136 → 158 |
| Core | `crates/aak-core/src/stage7_hosts.rs` | Masque `u32`, taille SoA 2 752 B, tests de bits 0–17 |
| Core | `crates/aak-core/src/action.rs` | `ActionRecord` sans `remediation_id` : la traçabilité EC/AM du rapport manque |
| Core | `crates/aak-core/src/stage8_report_and_closure.rs` | Projection de couverture sans volet EC |
| Snapshot | `src-tauri/src/snapshot.rs` | Schéma 10, `Vec<u32>`, mapping SoA, test de version |
| IPC | `src-tauri/src/ipc_dto.rs` | Codes, classes, paramètres, `ec_verified_count` |
| Orchestrateur | `src-tauri/src/orchestrator/ec.rs` | 18 branches de cible, `adapter_qualified` réel (ligne 195) |
| Orchestrateur | `src-tauri/src/orchestrator/lifecycle.rs` | `ec_target_to/from_dto`, whitelist de restauration (ligne 526), qualification |
| Projection | `src-tauri/src/orchestrator/projection.rs` | `count_ones()` sur `u32` |
| Rapport | `src-tauri/src/orchestrator/presentation.rs` | `EC vérifiée` ≠ `AM déclarée` non représenté |
| Adaptateurs | `crates/aak-collectors-real/src/ec_exec.rs` | `post_condition` mono-booléen et sans cible ; digest de preuve à préserver |
| Adaptateurs | `crates/aak-collectors-real/src/remediation_real.rs` (689 l.) | Dispatch + familles Windows |
| Adaptateurs | `crates/aak-collectors-real/src/remediation_macos.rs` (582 l.) | Dispatch + familles macOS |
| Simulation | `crates/aak-test-doubles/src/sim_network.rs` | `remediated_ec_mask: u8` → `u32` |
| UI | `src-ui/src/**` (panneau remédiation, types IPC) | Badges, paramètres, confirmations, AM guidées |
| Manifeste | `capabilities/v1/manifest.json` | 27 entrées, mode/classe/statut ; capacité 158 |
| Docs | `docs/ACCEPTANCE-PRODUCTION.md`, `docs/ALIGNMENT-V3/*`, `docs/CONTEXT.md`, `docs/DESIGN.md`, `docs/PLAN.md` | Matrice 17/10/0, masque, preuves |

Points de rupture identifiés :

- `HostCoverageSoA` a une assertion `size_of == 2_560` (`stage7_hosts.rs:556`) et un padding
  explicite de 62 B : le passage à `u32` donne 2 752 B, toujours multiple de 64.
- `SNAPSHOT_SCHEMA_VERSION = 9` (`snapshot.rs:27`) et test `snapshot_v9_is_the_current_schema`
  (`snapshot.rs:2145`) : à passer à 10.
- `verify_remediation_independently` ne prend pas la cible : REM14 multi-services serait
  invérifiable correctement ; `post_condition` ne prend que l'identifiant.
- `plan_for`/`plan_for_macos` construisent des scripts par `format!` : interdit pour les
  nouveaux adaptateurs (T6).
- **Bug latent** : `lifecycle.rs:526-534` ne restaure que `REM01/02/04/06` ; `REM05` est déjà
  rejeté. Toute mission avec une EC REM05 ne peut pas être rouverte.
- **Verrou production** : `orchestrator/ec.rs:194-195` force `adapter_qualified: false`, donc
  `ProductionQualified` ne peut jamais exécuter.
- `capability.rs:92` affiche `REM{discriminant + 1}` : avec 18 variantes, les codes 7/9/11…
  seraient mal affichés.
- `capability.rs:198-257` et `capability_manifest_complete.rs` figent 6 REM et 136 entrées.
- `ActionRecord` n'a pas de `remediation_id` : le rapport ne peut pas distinguer une EC
  vérifiée d'une AM déclarée.
- Les modes `Hv1` restent dans les enums pour la compatibilité de lecture ; aucun nouvel
  enregistrement HV1 ne doit être accepté.

---

## 3. Phases

Chaque phase est séquentielle, `cargo`-vérifiable, et limitée à 3–5 fichiers (P0 : 1).

### P0 — Correctif préalable de restauration

| Élément | Détail |
|---|---|
| Fichiers | `src-tauri/src/orchestrator/lifecycle.rs` |
| Contenu | Remplacer la whitelist `REM01/02/04/06` par `EcRemediationId::try_from` ; `REM05` redevient restaurable |
| Tests | Régression : mission avec `EcOutcome` REM05 rouverte ; code AM rejeté |
| Sortie | Bug latent corrigé avant toute extension |

### P1 — Contrats ports

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-ports/src/remediation.rs`, `crates/aak-ports/src/capability.rs`, `crates/aak-ports/src/lib.rs` |
| Contenu | Enum 18 + codes + `bit() -> u32` ; `EcRiskClass` ; 12 variantes `EcTargetParams` ; validation typée ; `verify(..., target, ...)` ; `Display` REM via `u8::from` |
| Tests | `cargo test -p aak-ports` ; bits 0–17 ; bijection des 18 codes ; codes AM rejetés ; `REM09` s'affiche `REM09` |
| Sortie | Contrats ports compilent ; la capacité 136 n'est pas encore modifiée |

### P1b — Masque core et doublures

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-core/src/stage7_hosts.rs`, `crates/aak-test-doubles/src/sim_network.rs`, `crates/aak-adapters-sim/src/sim_ports_and_alfred.rs` |
| Contenu | Masque `[u32; 64]`, taille SoA 2 752 B, padding, doublure `u32`, textes Alfred |
| Tests | `cargo test -p aak-core stage7` ; `cargo test -p aak-test-doubles` ; `cargo test -p aak-adapters-sim` |
| Sortie | Workspace hors Tauri compile avec le masque élargi |

### P2 — Persistance et projection v10

| Élément | Détail |
|---|---|
| Fichiers | `src-tauri/src/snapshot.rs`, `src-tauri/src/ipc_dto.rs`, `src-tauri/src/orchestrator/projection.rs`, `src-tauri/src/orchestrator/ec.rs`, `src-tauri/src/orchestrator/lifecycle.rs` |
| Contenu | Schéma 10, `Vec<u32>`, mapping SoA, comptage `u32`, 18 branches de cible, DTO classe/paramètre, `adapter_qualified` réel, mapping cible↔DTO |
| Tests | snapshot v9→v10 lisible ; projection 18 bits ; `REM09` accepté comme EC ; `cargo test -p aak-tauri` |
| Sortie | Un snapshot v9 existant s'ouvre ; le nouveau écrit v10 |

### P3 — Dispatch interne et relecture target-aware

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-collectors-real/src/ec_dispatch.rs` (nouveau), `ec_exec.rs`, `remediation_real.rs`, `remediation_macos.rs`, `lib.rs` |
| Contenu | Trait `EcFamilyAdapter` ; dispatcher ; `post_condition`/readback reçoivent la cible ; les 6 actions existantes passent derrière les familles, comportement inchangé ; digest de preuve `AAK-EC-EVIDENCE-V1` préservé |
| Tests | Parité des 6 actions ; `cargo test -p aak-collectors-real` |
| Sortie | Aucun changement fonctionnel, base prête pour les nouvelles familles |

### P4 — Windows réversibles I

| Élément | Détail |
|---|---|
| Fichiers | `remediation_windows_network.rs` (REM16, REM17), `remediation_windows_usb.rs` (REM19), `lib.rs` |
| Contenu | LLMNR/NBT-NS/mDNS/signature SMB ; UPnP hôte ; USB BLOCK/READ_ONLY ; pré-état, relecture, rollback |
| Tests | Succès, déjà conforme, cible absente, politique centrale, timeout, rollback |
| Sortie | 3 EC Windows `LabUnqualified` |

### P5 — Windows réversibles II

| Élément | Détail |
|---|---|
| Fichiers | `remediation_windows_services.rs` (REM14), `remediation_windows_shares.rs` (REM12), `remediation_windows_identity.rs` (REM11), `remediation_windows_browser.rs` (REM20) |
| Contenu | Un service nommé ; partage nommé + ACL ; admin local nommé + garde dernier admin ; extension nommée |
| Tests | Refus partage système/session ouverte ; refus dernier admin ; refus extension forcée |
| Sortie | 4 EC Windows `LabUnqualified` |

### P6 — macOS réversibles

| Élément | Détail |
|---|---|
| Fichiers | `remediation_macos_network.rs` (REM16), `remediation_macos_services.rs` (REM14), `remediation_macos_shares.rs` (REM12), `remediation_macos_identity.rs` (REM11), `remediation_macos_browser.rs` (REM20) |
| Contenu | Équivalents macOS ; REM17/REM19 restent `NOT_APPLICABLE`/`UNAVAILABLE` avec motif |
| Tests | Mêmes cas ; refus explicite si l'API native n'existe pas |
| Sortie | 5 EC macOS `LabUnqualified` |

### P7 — Maintenance

| Élément | Détail |
|---|---|
| Fichiers | `remediation_windows_maintenance.rs` (REM07, REM21, REM22), `remediation_macos_maintenance.rs`, `ec_dispatch.rs` |
| Contenu | Paquet signé pré-positionné, sauvegarde vérifiée, AV/EDR ; redémarrage différé, `VERIFICATION_DEFERRED` |
| Tests | Paquet absent/altéré, redémarrage requis, artefact de sauvegarde, rollback disponible ou annoncé impossible |
| Sortie | 3 EC maintenance par OS |

### P8 — Irréversibles

| Élément | Détail |
|---|---|
| Fichiers | `remediation_windows_encryption.rs` (REM09 Windows) |
| Contenu | BitLocker + clé de récupération via `SECRET_UI` ; macOS FileVault `UNAVAILABLE` (secure token/MDM) avec repli AM ; REM23 reclassée AM (D15) ; double confirmation ; garde de classe dans l'orchestrateur, sans modifier l'oracle des 14 gardes |
| Tests | Clé révélée une fois, expirée à 60 s, jamais sérialisée ; chiffrement en cours → `VERIFICATION_DEFERRED` ; rollback non promis ; macOS refusé avec motif |
| Sortie | 1 EC irréversible Windows (REM09) ; macOS `UNAVAILABLE` + AM ; REM23 AM |

### P9 — UI et AM guidées

| Élément | Détail |
|---|---|
| Fichiers | `src-ui/src/types.ts`, `src-ui/src/cockpit-render.ts`, `src-ui/src/cockpit-app.ts`, `src-ui/src/i18n.ts` + catalogue AM |
| Contenu | Badge de classe, paramètre exact, confirmation liée au digest, avertissements, `SECRET_UI`, 9 fiches AM sans bouton |
| Tests | Vitest : badges, refus AM, confirmations, expurgation |
| Sortie | L'UI ne peut exécuter que les EC livrées |

### P9b — Traçabilité du rapport

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-core/src/action.rs`, `src-tauri/src/orchestrator/presentation.rs`, `crates/aak-core/src/stage8_report_and_closure.rs` |
| Contenu | `ActionRecord.remediation_id: Option<u8>` (None = AM) ; section rapport distinguant `EC vérifiée`, `AM déclarée`, `non retenue` |
| Tests | Rapport avec EC vérifiée + AM déclarée ; absence de `remediation_id` = AM |
| Sortie | Le rapport ne confond plus EC et AM |

### P10 — Manifeste, acceptance et docs

| Élément | Détail |
|---|---|
| Fichiers | `capabilities/v1/manifest.json`, `crates/aak-ports/src/capability.rs`, `crates/aak-ports/tests/capability_manifest_complete.rs`, `docs/ACCEPTANCE-PRODUCTION.md`, `docs/ALIGNMENT-V3/REMEDIATION-CLASSIFICATION-V3.md` |
| Contenu | 27 entrées, statut par OS/build, capacité 136 → 158, matrice 17/10/0, docs CONTEXT/DESIGN/PLAN alignés |
| Tests | `scripts/check-capabilities.sh` ; `scripts/rust-verify.sh` |
| Sortie | Rapport honnête : `EC vérifiée` ≠ `AM déclarée` |

---

## 4. Matrice de vérification minimale par action

| Action | Pré-état | Relecture | Rollback | Cas de refus obligatoires |
|---|---|---|---|---|
| REM07 | version, espace, reboot pending, digest | version/KB ou différé | désinstallation si supportée | paquet altéré, OS non listé |
| REM09 | chiffrement, volume, escrow | état + clé exportée | non promis | volume non système, clé non confirmée |
| REM11 | compte, groupe, nb admins, politique | compte désactivé | réactivation | dernier admin, compte intégré, GPO |
| REM12 | partage, ACL, sessions | partage absent | recréation ACL | partage système, session ouverte |
| REM14 | service, démarrage, socket | arrêté + port fermé | état initial | service inconnu, dépendance métier |
| REM16 | valeur registre/sysctl/plist | valeur effective | valeur initiale | valeur illisible, politique centrale |
| REM17 | services UPnP/SSDP | services arrêtés | état initial | service absent |
| REM19 | politique, périphériques | politique active | politique initiale | politique centrale, périphérique système |
| REM20 | extension, version, profil | extension absente | réinstallation approuvée | extension forcée, navigateur ouvert |
| REM21 | config, espace, dernier backup | tâche + artefact + digest | suppression config | cible système, espace insuffisant |
| REM22 | AV présent, version, compatibilité | service + version + temps réel | désinstallation | paquet non signé, AV concurrent |

---

## 5. Risques et parades

| Risque | Parade |
|---|---|
| Masque `u32` et snapshot v10 cassent les fixtures | Test de lecture v9 explicite ; migration par type JSON ; assertion de taille |
| Un adaptateur « générique » réintroduit l'injection | T6 : argv typé, revue Security, test de rejet des caractères |
| Une EC irréversible est lancée sans secours | T8 + double confirmation + clé/recovery path obligatoire |
| Qualification revendiquée sans preuve | `LabUnqualified` par défaut ; manifeste `SD` ; aucun `AvailableVerified` sans rapport de lab |
| Dérive des fichiers au-delà de 400 lignes | Découpage par famille ; revue Review à chaque phase |
| Régression des 6 EC existantes | P3 parité ; P10 rejeu de la matrice §4 |
| Bug de restauration REM05 | P0 : whitelist dérivée de `TryFrom` + test de réouverture |
| Digest de preuve `AAK-EC-EVIDENCE-V1` modifié | T11 : discriminants denses conservés ; test de non-régression sur REM01–06 |
| `Display` REM faux pour les codes > 6 | P1 : affichage via `u8::from`, test `REM09` |
| Nouvel enregistrement HV1 accepté | Conserver la lecture, refuser toute nouvelle écriture HV1 en P9b/P10 |

---

## 6. Critères de sortie globaux

- [ ] `scripts/check-plan-gate.sh docs/PLAN-EC18.md` : OK.
- [ ] `scripts/rust-verify.sh` : fmt + clippy `-D warnings` + tests + doc.
- [ ] `npm --prefix src-ui test` et `tsc` verts.
- [ ] Aucun `AvailableVerified` sans preuve de laboratoire par OS/build.
- [ ] Aucun bouton AM ; aucun chemin IPC pour les 9 AM.
- [ ] Aucun secret dans les logs, snapshots, rapports ou `B`.
- [ ] Aucun nouvel enregistrement HV1 accepté.
- [ ] Mission avec `EcOutcome` REM05 rouverte sans erreur.
- [ ] Digest `AAK-EC-EVIDENCE-V1` des REM01–06 inchangé.
- [ ] Revue Security et Review passées sur P4–P8.

---

## 7. Ordre de livraison recommandé

1. **P0** : correctif de restauration REM05.
2. **P1 + P1b + P2** : contrats, masque et persistance (débloque tout le reste).
3. **P3** : dispatch et relecture target-aware, sans changement fonctionnel.
4. **P4** : REM16, REM17, REM19 (Windows).
5. **P5** : REM14, REM12, REM11, REM20 (Windows).
6. **P9 partiel** : UI des premières EC.
7. **P6** : équivalents macOS.
8. **P7**, puis **P8**.
9. **P9 complet**, **P9b**, puis **P10**.

Les phases P4–P8 peuvent être testées sur VM/machine jetable ; aucune ne doit être activée
en PRODUCTION avant la campagne de qualification correspondante.
