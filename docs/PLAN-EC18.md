# PLAN-EC18 — Extension des remédiations exécutables (18 EC / 9 AM / 0 HV1)

Status: Draft
Sources: `docs/ALIGNMENT-V3/REMEDIATION-CLASSIFICATION-V3.md` (Q0 validé),
`docs/ALIGNMENT-V3/DECISIONS-D14.md`, `docs/CONTEXT.md`, `docs/DESIGN.md` (Validated).

> **Gate** : aucun fichier `.rs` de production n'est modifié avant le passage de ce document
> à `Status: Validated` et l'exécution de
> `scripts/check-plan-gate.sh docs/PLAN-EC18.md`.

---

## 0. Objectif et périmètre

Étendre le moteur EC de 6 à 18 actions, sans dégrader les invariants existants :

- 18 EC : REM01–REM07, REM09, REM11, REM12, REM14, REM16, REM17, REM19, REM20, REM21,
  REM22, REM23.
- 9 AM guidées : REM08, REM10, REM13, REM15, REM18, REM24–REM27.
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
| T4 | `RemediationPort::verify_remediation_independently` reçoit `target: &EcTargetParams` | REM14/REM16/REM20 ont plusieurs cibles ; vérifier sans cible est ambigu |
| T5 | Dispatch interne par familles (`EcFamilyAdapter`) sous le port public inchangé | Évite un fichier de 3 000 lignes ; respecte 300–400 lignes/fichier |
| T6 | Nouveaux adaptateurs : `Command::new(exe).args([...])` uniquement, aucun `sh -c`, aucun `format!` de script | Supprime l'injection et les erreurs de quoting |
| T7 | `package_ref`, `target_ref`, `volume_id`, `profile` sont des **identifiants catalogués**, jamais des chemins libres | Aucune cible arbitraire depuis l'UI |
| T8 | `EcRiskClass` (`REVERSIBLE` / `MAINTENANCE` / `IRREVERSIBLE`) exposé dans le DTO et le rapport | Confirmations et rollback adaptés |
| T9 | Les 9 AM sont un catalogue statique de procédures, sans IPC d'exécution | Aucun chemin produit ne peut les exécuter |
| T10 | Toute nouvelle EC reste `Refused` par défaut ; `LabUnqualified` seulement en TEST | Aucune activation silencieuse en PRODUCTION |

---

## 2. Impact map (état HEAD `ed85357`)

| Couche | Fichier | Impact |
|---|---|---|
| Ports | `crates/aak-ports/src/remediation.rs` | Enum 18, codes, `bit() -> u32`, 12 variantes de cible, `EcRiskClass`, signature `verify` |
| Core | `crates/aak-core/src/stage7_hosts.rs` | Masque `u32`, taille SoA 2 752 B, tests de bits 0–17 |
| Snapshot | `src-tauri/src/snapshot.rs` | Schéma 10, `Vec<u32>`, mapping SoA, test de version |
| IPC | `src-tauri/src/ipc_dto.rs` | Codes, classes, paramètres, `ec_verified_count` |
| Orchestrateur | `src-tauri/src/orchestrator/ec.rs` | 18 branches de cible, lecture pré-état, vérification avec cible |
| Projection | `src-tauri/src/orchestrator/projection.rs` | `count_ones()` sur `u32` |
| Adaptateurs | `crates/aak-collectors-real/src/remediation_real.rs` (689 l.) | Dispatch + familles Windows |
| Adaptateurs | `crates/aak-collectors-real/src/remediation_macos.rs` (582 l.) | Dispatch + familles macOS |
| Simulation | `crates/aak-adapters-sim/src/sim_ports_and_alfred.rs` | Doublure des 18 actions |
| UI | `src-ui/src/**` (panneau remédiation, types IPC) | Badges, paramètres, confirmations, AM guidées |
| Manifeste | `capabilities/v1/manifest.json` | 27 entrées, mode/classe/statut |
| Docs | `docs/ACCEPTANCE-PRODUCTION.md`, `docs/ALIGNMENT-V3/*` | Matrice 18/9/0 et preuves |

Points de rupture identifiés :

- `HostCoverageSoA` a une assertion `size_of == 2_560` (`stage7_hosts.rs:556`) et un padding
  explicite de 62 B : le passage à `u32` donne 2 752 B, toujours multiple de 64.
- `SNAPSHOT_SCHEMA_VERSION = 9` (`snapshot.rs:27`) et test `snapshot_v9_is_the_current_schema`
  (`snapshot.rs:2145`) : à passer à 10.
- `verify_remediation_independently` ne prend pas la cible : REM14 multi-services serait
  invérifiable correctement.
- `plan_for`/`plan_for_macos` construisent des scripts par `format!` : interdit pour les
  nouveaux adaptateurs (T6).

---

## 3. Phases

Chaque phase est séquentielle, `cargo`-vérifiable, et limitée à 3–5 fichiers.

### P1 — Contrats 18 EC

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-ports/src/remediation.rs`, `crates/aak-core/src/stage7_hosts.rs` |
| Contenu | Enum 18 + codes + `bit() -> u32` ; `EcRiskClass` ; 12 variantes `EcTargetParams` ; validation typée ; `verify(..., target, ...)` ; masque `u32` |
| Tests | `cargo test -p aak-ports` ; `cargo test -p aak-core stage7` ; bits 0–17 ; taille SoA 2 752 |
| Sortie | Contrats compilent, aucun adaptateur branché |

### P2 — Persistance et projection v10

| Élément | Détail |
|---|---|
| Fichiers | `src-tauri/src/snapshot.rs`, `src-tauri/src/ipc_dto.rs`, `src-tauri/src/orchestrator/projection.rs`, `src-tauri/src/orchestrator/ec.rs` |
| Contenu | Schéma 10, `Vec<u32>`, mapping SoA, comptage `u32`, 18 branches de cible, DTO classe/paramètre |
| Tests | snapshot v9→v10 lisible ; projection 18 bits ; `cargo test -p aak-tauri` |
| Sortie | Un snapshot v9 existant s'ouvre ; le nouveau écrit v10 |

### P3 — Dispatch interne par familles

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-collectors-real/src/ec_dispatch.rs` (nouveau), `remediation_real.rs`, `remediation_macos.rs`, `lib.rs` |
| Contenu | Trait `EcFamilyAdapter` ; dispatcher ; les 6 actions existantes passent derrière les familles, comportement inchangé |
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
| Fichiers | `remediation_windows_encryption.rs` (REM09), `remediation_windows_firmware.rs` (REM23), `remediation_macos_encryption.rs`, `remediation_macos_firmware.rs` |
| Contenu | FileVault/BitLocker + clé de récupération via `SECRET_UI` ; firmware constructeur signé + modèle exact ; double confirmation |
| Tests | Refus sans clé confirmée ; refus modèle inconnu ; refus alimentation ; `IRREVERSIBLE` annoncé |
| Sortie | 2 EC irréversibles par OS, jamais activées en PRODUCTION sans preuve |

### P9 — UI, AM guidées et rapport

| Élément | Détail |
|---|---|
| Fichiers | `src-ui/src/types.ts`, `src-ui/src/cockpit-render.ts`, `src-ui/src/cockpit-app.ts`, `src-ui/src/i18n.ts` + catalogue AM |
| Contenu | Badge de classe, paramètre exact, confirmation liée au digest, avertissements, `SECRET_UI`, 9 fiches AM sans bouton |
| Tests | Vitest : badges, refus AM, confirmations, expurgation |
| Sortie | L'UI ne peut exécuter que les EC livrées |

### P10 — Manifeste, acceptance et docs

| Élément | Détail |
|---|---|
| Fichiers | `capabilities/v1/manifest.json`, `docs/ACCEPTANCE-PRODUCTION.md`, `docs/ALIGNMENT-V3/REMEDIATION-CLASSIFICATION-V3.md`, `docs/COVERAGE.md` |
| Contenu | 27 entrées, statut par OS/build, preuves, matrice 18/9/0 |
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
| REM23 | vendor/model/version, alimentation | version après reboot | non promis | modèle non concordant, alimentation absente |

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

---

## 6. Critères de sortie globaux

- [ ] `scripts/check-plan-gate.sh docs/PLAN-EC18.md` : OK.
- [ ] `scripts/rust-verify.sh` : fmt + clippy `-D warnings` + tests + doc.
- [ ] `npm --prefix src-ui test` et `tsc` verts.
- [ ] Aucun `AvailableVerified` sans preuve de laboratoire par OS/build.
- [ ] Aucun bouton AM ; aucun chemin IPC pour les 9 AM.
- [ ] Aucun secret dans les logs, snapshots, rapports ou `B`.
- [ ] Revue Security et Review passées sur P4–P8.

---

## 7. Ordre de livraison recommandé

1. **P1 + P2** : socle de contrats et de persistance (débloque tout le reste).
2. **P3** : dispatch, sans changement fonctionnel.
3. **P4** : REM16, REM17, REM19 (Windows).
4. **P5** : REM14, REM12, REM11, REM20 (Windows).
5. **P9 partiel** : UI des premières EC.
6. **P6** : équivalents macOS.
7. **P7**, puis **P8**.
8. **P9 complet**, puis **P10**.

Les phases P4–P8 peuvent être testées sur VM/machine jetable ; aucune ne doit être activée
en PRODUCTION avant la campagne de qualification correspondante.
