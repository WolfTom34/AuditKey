# C1 — Préflight local et a11y

Statut : **préflight local**, 14 décembre 2026. Aucune acceptance C1 n'est revendiquée.

## 1. C1 preflight

`./scripts/c1-preflight.sh` : **BLOCKED** attendu.

| Prérequis | État |
|---|---|
| Worktree | propre au moment du run |
| macOS 27.2.1 `26B131` / Mac15,6 | PASS |
| SBOM release | PASS |
| Manifest release / bundles | **BLOQUÉ** (D16) |
| Acceptance macOS/Windows | **BLOQUÉ** |
| Certificats + preuve de signature | **BLOQUÉ** |
| Qualification EC | **BLOQUÉ** |
| Gate release | `RELEASE_BLOCKED` attendu |

## 2. UI locale

| Vérification | Résultat |
|---|---|
| `npm --prefix src-ui run typecheck` | OK |
| `npm --prefix src-ui test` | **201 tests OK** (17 fichiers, dont a11y DOM) |
| `npm --prefix src-ui run build` | OK |
| `./scripts/check-all.sh` | **OK** — 779 Rust, 201 UI, 9 helper, 158 capacités, 27 permissions |
| Revue a11y locale | `reports/v1/pilot/accessibility/ui-v2465/local-a11y.md` |

## 2.1 CI

| Workflow | Run | Résultat |
|---|---|---|
| `ci-macos` | `49518352067` | **success** (14 min 55, avec couverture) |
| `ci-windows` | `49518346864` | **success** (8 min 06) |

Les deux workflows sont verts sur `4bc1114`, qui contient le découpage `app.ts`, les
correctifs a11y, le test DOM, le mapping H3 et l'optimisation du profil de test. `check-all`
prend 5 min 03 sur macOS et 6 min 49 sur Windows ; la couverture macOS prend 8 min 49.

## 3. Ce qui reste pour C1 réel

- Second Mac `Mac15,6` / `26B131` pour le parcours 3 → 8, la couverture ≥ 70 % et T1.1.
- Windows 11 26H2 `26300.9974` x64.
- Certificats Apple/Windows et preuve de signature.
- Manifeste EC `qualification/macos.json` / `windows.json`.
- Validation manuelle a11y (VoiceOver, NVDA, zoom, contrastes, clavier, FR/EN).

## 4. Décision

C1 local est **vert pour l'UI automatisée** ; C1 réel reste bloqué par le matériel, les
certificats et les preuves externes. Aucune acceptance n'est déclarée.
