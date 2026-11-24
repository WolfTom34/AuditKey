# AAK — Blueprint de décomposition

Version : 1.0 — 23 novembre 2026
Source : rapport `@Architect`, mesuré sur l'arbre du 20 novembre 2026.
Objet : découper les gros fichiers sans changer le comportement ni l'API publique.

---

## 1. Mesures de départ

| Fichier | Lignes | Production | Tests |
|---|---:|---:|---:|
| `src-tauri/src/orchestrator/mod.rs` | 5 297 | 5 296 | `mod tests;` |
| `src-tauri/src/orchestrator/tests.rs` | 2 529 | — | 81 `#[test]` |
| `crates/aak-collectors-real/src/network_real.rs` | 1 684 | 1 309 | 376 |
| `crates/aak-ports/src/lib.rs` | 1 525 | 1 297 | 229 |
| `src-ui/src/cockpit-app.ts` | 1 473 | 1 473 | 0 (33 tests externes) |

Faits structurants :

- un seul `impl MissionOrchestrator` couvre les lignes 819–5170 (4 352 lignes) ;
- 56 champs `UiProjection` sur 56 sont `pub` ;
- seuls `EcOutcome`, `EcProposal` et `NetworkPassState` ont des champs privés ;
- `tests.rs:1` fait `use super::*;` et atteint 7 éléments privés ;
- consommateurs externes : `CapabilityEntry`, `CapabilityManifest`, `MissionConfig`,
  `MissionOrchestrator`, `MissionPhase`, `OrchestratorError`, `SecretPurpose`,
  `SupervisorSignal`, `UiEvent`, `UiProjection`.

## 2. Arbre cible

```
src-tauri/src/orchestrator/
├── mod.rs           ~780   types publics, struct, noyau partagé, réexports
├── projection.rs    ~570   UiEvent/UiProjection et construction
├── lifecycle.rs     ~610   constructeurs, restauration, snapshot
├── dispatch.rs      ~390   routeur d'événements, intention, commit, réconciliation
├── supervisor.rs    ~145   tick, retrait de clé, inactivité, incidents labo
├── stages.rs        ~440   étapes 3 à 5
├── targets.rs       ~235   import, exclusion, observation, confirmation, conflit MAC
├── network.rs       ~480   étape 6, passe réelle/simulée, HOST_ONLY
├── stage7.rs        ~310   H04-A, H26, baseline
├── ec.rs            ~275   proposition, approbation, exécution, rollback
├── report.rs        ~290   constats, candidat, validation, actions
├── export.rs        ~530   paquet, publication, relecture, secret
├── closure.rs       ~345   gates, Backup B, finalisation
└── tests.rs        2 529   inchangé
```

## 3. Regroupement des méthodes

Chemins : `orchestrator/mod.rs`, sauf mention. Les plages sont inclusives.

| Module | Éléments |
|---|---|
| `mod.rs` (noyau) | imports 1–54 ; `EcOutcome` 55–73 ; `remediation_status_code` 74–90 ; codecs 104–145 ; `MissionConfig` 155–184 ; `REAL_NETWORK_CONTROLS` 185–198 ; `network_pairs` 199–214 ; constantes et `NetworkPassState` 215–246 ; contrat public 247–475 ; erreurs 645–712 ; struct 713–774 ; `map_trust_error` 815–818 ; `advance_phase`/`ensure_commit_gate` 1866–1881 ; autorité 2376–2436 ; stockage 2447–2554 ; `current_findings` 4167–4192 ; `map_commit_block` 5182–5190 ; `actor_label` 5236–5245 |
| `projection.rs` | `UiProjection` 476–624 ; `CapabilityEntry` 625–635 ; `CapabilityManifest` 636–644 ; `projection` 1376–1560 ; `stage8_view` 1561–1566 ; `header` 1740–1747 ; `capability_manifest` 1846–1865 |
| `lifecycle.rs` | `validate_network_mode` 146–154 ; `signing_setup` 775–814 ; `new` 824–945 ; `open_existing` 946–1269 ; `validate_restored_actions` 1270–1291 ; `snapshot_dto` 1292–1348 ; `persist_snapshot` 1349–1370 ; `environment` 1371–1375 ; `ec_backend` 91–103 ; `time_adapter` 5210–5217 |
| `dispatch.rs` | `dispatch_tagged` 1882–1895 ; `dispatch` 1896–1952 ; `persist_dispatch_intent` 1953–1975 ; `reconcile_dispatch` 1976–2030 ; `dispatch_inner` 2031–2240 ; `dispatch_requires_intent` 5191–5209 |
| `supervisor.rs` | `supervisor_tick_now` 2241–2253 ; `supervisor_tick` 2254–2321 ; `inject_lab_incident` 2322–2375 ; `mask_secrets_and_forget_handles` 2437–2446 |
| `stages.rs` | `activate` 2555–2687 ; `stage4_event` 2688–2699 ; `stage5_d04` 2700–2748 ; `stage5_d06_issue` 2749–2795 ; `resume_director` 2796–2845 ; `resume_auditor` 2846–2914 ; `stage5_d07` 2915–2994 |
| `targets.rs` | `import_targets` 2995–3040 ; `exclude_targets` 3041–3077 ; `resolve_mac_conflict` 3078–3129 ; `observe_targets` 3130–3178 ; `confirm_targets` 3179–3229 |
| `network.rs` | `run_network_real` 3230–3405 ; `declare_host_only` 3406–3432 ; `close_network_partial` 3433–3444 ; `finish_network_real` 3445–3552 ; `run_network` 3553–3691 ; `r19_label` 5218–5228 ; `mac_text` 5229–5235 |
| `stage7.rs` | `submit_h26_declaration` 3692–3744 ; `refresh_lifecycle_finding` 3745–3763 ; `stage7_check_updates` 3764–3798 ; `run_host_baseline` 4016–4166 ; helpers 5246–5298 |
| `ec.rs` | `propose_ec` 3799–3863 ; `approve_ec` 3864–3883 ; `execute_ec` 3884–3983 ; `rollback_ec` 3984–4015 |
| `report.rs` | `build_report_candidate` 4193–4248 ; `actor_code` 4249–4256 ; `ensure_actions_mutable` 4257–4269 ; `record_action` 4270–4316 ; `action_index` 4317–4323 ; `confirm_action` 4324–4335 ; `director_confirm_action` 4336–4352 ; `refuse_action` 4353–4369 ; `defer_action` 4370–4386 ; `stage8_prepare` 4387–4431 ; `stage8_submit` 4432–4447 ; `stage8_validate` 4448–4483 |
| `export.rs` | `write_export_file` 4484–4510 ; `hex_bytes` 4511–4514 ; `export_test_identity` 4515–4525 ; `export_dir` 4526–4529 ; `decode_hex_bytes` 4530–4543 ; `verify_export_package` 4544–4648 ; `deliver_export_package` 4649–4682 ; `stage8_publish` 4683–4976 ; `stage8_reveal_secret` 4977–4997 ; `stage8_close_secret` 4998–5011 |
| `closure.rs` | `closure_record` 1567–1574 ; `closure_checklist` 1575–1583 ; `build_closure_record` 1584–1607 ; `closure_gate_results` 1608–1739 ; `build_backup_b_package` 5012–5069 ; `stage8_backup_and_close` 5070–5162 ; `stage8_finalize` 5163–5170 ; `closure_timestamp` 5171–5181 |

## 4. Mécanique de visibilité

La confidentialité Rust est **descendante** : un élément privé de `orchestrator` est visible dans
`orchestrator` et tous ses descendants.

| Direction | Verdict |
|---|---|
| enfant lit un champ privé du parent | ✅ aucun changement |
| enfant construit la struct du parent | ✅ |
| enfant appelle une méthode privée du parent | ✅ |
| parent appelle une méthode privée d'un enfant | ❌ `pub(super)` |
| frère appelle un frère | ❌ `pub(super)` |
| deux modules définissent la même méthode | ❌ E0592 |

- Surface publique : **zéro changement**.
- Marqueurs `pub(super)` attendus : **~45**, tous internes au sous-arbre.
- Ne jamais imbriquer plus d'un niveau.
- `mod.rs` doit conserver le noyau partagé (voir §3).

## 5. Ordre de migration

Snapshot tar avant chaque étape (pas de git). Vérification identique après chaque étape.

| # | Module | Risque | Nouveaux `pub(super)` |
|---|---|---|---|
| 1 | `closure.rs` | faible | 2 |
| 2 | `export.rs` | faible | 3 |
| 3 | `ec.rs` | faible | 4 |
| 4 | `stage7.rs` | faible | 3 |
| 5 | `targets.rs` | faible | 5 |
| 6 | `report.rs` | moyen | 9 |
| 7 | `network.rs` | moyen | 5 |
| 8 | `stages.rs` | moyen | 7 |
| 9 | `supervisor.rs` | faible | 0 |
| 10 | `dispatch.rs` | élevé | 2 |
| 11 | `projection.rs` | élevé | 2 |
| 12 | `lifecycle.rs` | élevé | 2 |

## 6. Preuve de mouvement pur

```bash
# avant
grep -v '^[[:space:]]*$' /tmp/before/mod.rs | sed 's/^[[:space:]]*//' | sort > /tmp/a
# après
cat src-tauri/src/orchestrator/*.rs | grep -v '^[[:space:]]*$' \
  | sed 's/^[[:space:]]*//' | sort > /tmp/b
comm -23 /tmp/a /tmp/b   # doit être VIDE
comm -13 /tmp/a /tmp/b   # uniquement mod x; / pub use / //!
```

Puis :

```bash
cargo fmt --all && cargo fmt --all -- --check
./scripts/check-all.sh
```

## 7. Risques

1. **Collisions de noms** : E0592 pour deux méthodes identiques ; E0428 pour deux fonctions
   libres importées globalement. Ne jamais faire `use stages::*;` dans `mod.rs`.
2. **`#[cfg(test)]`** : `tests.rs` atteint 7 éléments privés. Choix minimal :
   garder `network_pairs`, `REAL_NETWORK_CONTROLS`, `now_utc`, `digest_label` dans `mod.rs` ;
   `pub(super)` pour `dispatch_inner` et `persist_dispatch_intent` ; `closure_timestamp` et
   `module_budget_exceeded` reçoivent `pub(super)` s'ils sont déplacés.
3. **Cohérence des `impl`** : plusieurs blocs inhérents sont légaux. Ne pas réordonner les
   méthodes dans un bloc déplacé.
4. **Docs** : chaque `///` voyage avec son élément ; chaque nouveau fichier reçoit un `//!`.
5. **Scans** : `check-rule-literals.sh` exclut les chemins `/tests/` ; ne pas y déplacer de test.
6. **Taille** : si un module dépasse ~700 lignes, s'arrêter et planifier une extraction
   intra-fonction séparée (`stage8_publish` fait 292 lignes, `open_existing` 321).

## 8. Conditions d'arrêt (rollback)

- `comm -23` non vide ;
- un champ doit être élargi en `pub(crate)` ;
- un corps doit être édité, même d'une ligne ;
- deux modules deviennent bidirectionnels ;
- plus de 5 `pub(super)` pour un module ;
- clippy exige un `#[allow]` ;
- `cargo fmt` reformate l'intérieur d'un bloc déplacé ;
- un test échoue pour une raison autre que les 7 éléments listés.

## 9. Autres fichiers

### `network_real.rs` (1 684)

Convertir en module + enfants. **Zéro** changement de visibilité.

| Cible | Source | Lignes |
|---|---|---|
| `network_real/mod.rs` | 1–32, 33–822, réexports | ~830 |
| `network_real/ports.rs` | 823–1046 | ~230 |
| `network_real/parsers.rs` | 1047–1309 | ~265 |
| `network_real/tests.rs` | 1310–1685 | ~376 |

Ne pas séparer les probes des builders d'évidence : dépendance bidirectionnelle.

### `aak-ports/src/lib.rs` (1 525)

Modules `network`, `host_controls`, `remediation`, `ports`, plus la façade. Chaque nom public
reste réexporté à l'identique. Chaque nouveau fichier exige un `//!` (`#![deny(missing_docs)]`).
Les assertions de taille/alignement restent valides : la disposition ne dépend pas du module.

### `cockpit-app.ts` (1 473)

Extraire `cockpit-data.ts`, `dom.ts`, `cockpit-render.ts` ; la classe reste (~1 180 lignes).
Ne pas extraire `renderTui`, `renderDeclarations`, `renderReport` : ils dépendent de 29 champs
d'éléments privés.

**Prérequis** : `i18n.test.ts` lit `cockpit-app.ts` comme texte. Il doit scanner une **liste de
fichiers**, sinon il devient aveugle au code déplacé.
