# Revue finale R1b — 10 décembre 2026

Statut : **revue partielle assistée, correctifs appliqués**. Les agents `Review` et `Security`
ont atteint leur limite d'étapes avant la lecture exhaustive ; leurs constats vérifiés ont été
corrigés ou documentés. Aucun GO PRODUCTION n'est prononcé.

Périmètre : `c5c95b5..ed02c92` sur `feature/alignement-v3`, puis correctifs de revue.
Base de revue : `ed02c92`. Correctifs : commit de revue à venir.

## 1. Constats et traitement

| # | Sévérité | Constat | Traitement |
|---|---|---|---|
| 1 | HIGH | `create_mission` ne vérifiait pas la licence pour un audit de suivi | **Corrigé** : licence `ACTIVE` exigée pour un audit avec `previous_audit_id` ; le premier audit reste autorisé car la licence démarre à l'activation |
| 2 | HIGH | `aak/license.json` forgeable, `K_mac` non branché, PRODUCTION non gatée au runtime | **Corrigé (D29, 11 déc. 2026)** : enveloppe volume-level `volume_protection.bin` + `volume_id`, HMAC-SHA256 `K_mac` sur la licence, vérification en PRODUCTION et à chaque projection ; `K_time` et `org_signing.seed` passent sous les clés volume |
| 3 | MEDIUM | `create_mission` acceptait un `audit_id` existant (tombstone `PURGED`, réécriture de chaîne) | **Corrigé** : `AUDIT_ID_ALREADY_EXISTS`, audit précédent existant/clôturé/non purgé, auto-référence refusée, lien de licence vérifié |
| 4 | MEDIUM | Rescan sur snapshot non identifié (audit/clé) | **Corrigé** : `dto.audit_id == previous_id` et `dto.key_a_id == key_a_id` exigés ; snapshot > 64 Mio refusé ; `same_device` n'accepte plus un libellé si asset/MAC divergent |
| 5 | MEDIUM | Écritures `license.json`/`index.json` suivaient un symlink (TOCTOU) | **Corrigé** : `O_NOFOLLOW` sur macOS, fsync du répertoire après rename |
| 6 | MEDIUM | Lectures non bornées (`license.json`, `index.json`, snapshots, legacy) | **Corrigé** : 16 Kio licence, 4 Mio index/volume, 64 Mio snapshot ; répertoires et gros fichiers legacy déplacés sans lecture |
| 7 | LOW | `set_next_audit_due` ne bornait pas à 3 mois côté backend | **Corrigé** : mission clôturée, date future, borne `closed_at + 3 mois` |
| 8 | LOW | `Stage6ReviewExclusion` sans acteur/phase/borne, non persisté | **Corrigé** : acteur authentifié, phase Network/Hosts/Report, capacité 256, persistance dans le snapshot |
| 9 | LOW | `next_sequence_available` codé en dur à `true` | **Corrigé** : calcul depuis le registre |
| 10 | LOW | Détail `OrderV2` reflétant des valeurs d'entrée | **Corrigé** : `InvalidJson` générique ; le détail de champ reste borné |
| 11 | LOW | `migrate_legacy` échouait sur un répertoire `exports/` | **Corrigé** : répertoires renommés sans lecture ; gros fichiers déplacés |
| 12 | MINOR | UI activait `ABSENT` en PRODUCTION | **Corrigé** : `ABSENT` activable seulement en TEST (`simulated`) |
| 13 | MINOR | Textes obsolètes « vague 2/3/6 » | **Corrigé** : renvois vers les écrans réels et le suivi |
| 14 | MINOR | Focus perdu lors d'un re-rendu de langue/thème | **Réserve** : le focus titre est conservé au changement d'écran ; la saisie en cours peut perdre le focus |
| 15 | MINOR | `carte` sans coordonnées/tone/alertCount ; `remediation` sans historique détaillé ; `missions` sans archivage/purge | **Réserve** : écarts partiels documentés dans `R1B-CONFORMITY-MATRIX.md` |
| 16 | NIT | Numérotation D22 | **Corrigé** |
| 17 | NIT | Verrou du registre | **Documenté** : mono-écrivain, écritures atomiques non verrouillées entre processus |
| 18 | NIT | Enregistrement de liaison de commande | **Documenté** : liaison portée par le snapshot (`audit_id`, `key_a_id`, digest) |

## 2. Réserves maintenues

- **`K_mac`** : la protection authentifiée de `aak/license.json` est branchée depuis D29
  (enveloppe volume-level, HMAC-SHA256, relecture d'audit de suivi testée). La validation
  reste à rejouer sur la configuration R6 réelle.
- **Authenticité des snapshots** : l'intégrité est un SHA-256 de corruption, pas une MAC
  adversariale. Le rescan vérifie l'identité de mission/clé, pas l'authenticité cryptographique.
- **Focus en cours de saisie** : perdu lors d'un changement de langue/thème ; à corriger avant
  R6-B.
- **Écrans partiels** : `carte` (coordonnées/tone/alertes), `remediation` (historique),
  `missions` (archivage/purge).
- **Revue incomplète** : `Review` et `Security` n'ont pas lu tous les tests, `i18n.ts` en
  entier, `app.ts` en entier, `theme.css`, ni exécuté `check-all` eux-mêmes. La revue restante
  est à refaire avec une allocation d'étapes suffisante.

## 3. Vérifications après correctifs

- `cargo test -p aak-tauri --features test-harness` : **222 tests OK**.
- `cargo clippy -p aak-tauri --features test-harness --all-targets -- -D warnings` : OK.
- `npm --prefix src-ui test` : **195 tests OK**.
- `./scripts/check-all.sh` : **OK** (222 tests Rust, 195 tests UI, 9 tests helper, 158 capacités,
  21 permissions, scan de secrets et `cargo audit`).

## 4. Verdict

- **TEST / pilote** : **GO avec réserves**, `check-all` vert ; les preuves C1 restent à produire.
- **PRODUCTION** : **NO-GO** tant que les builds macOS/Windows, les certificats, la
  campagne a11y et les gates R6-A/B/C ne sont pas exécutés. `K_mac` est branché (D29) mais
  doit être rejoué dans la preuve R6.
