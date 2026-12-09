# Scripts AAK

Les scripts restent à plat dans `scripts/` pour préserver les chemins référencés par
`docs/aak/g07/traceability.toml`, la baseline et les workflows CI. Ce README sert d'index.

## Porte de qualité et CI

| Script | Rôle |
|---|---|
| `check-all.sh` | porte complète : fmt, clippy, tests Rust, typecheck/tests UI, npm audit production, paquet, capacités, littéraux, secrets, `cargo audit` — **gate active jusqu'à PR8** |
| `check-production.sh` | squelette de la gate production (PR0, `--dry-run`) ; ne remplace pas `check-all` |
| `check-release.sh` | build release sans `test-harness`, contrôle `cargo tree` et symboles de test |
| `coverage.sh` | couverture workspace `cargo llvm-cov` (sans seuil) |
| `check-capabilities.sh` | vérifie le manifeste de capacités |
| `check-tauri-permissions.sh` | vérifie que chaque commande Tauri a son `allow-*` et qu'aucune permission applicative n'est orpheline |
| `check-rule-literals.sh` | refuse les identifiants `R-xx`/`H-xx` en dur hors tests |
| `scan-secrets.sh` | scan de secrets à haute confiance |
| `verify-package.sh` | vérifie les entrées d'empaquetage Tauri |
| `rule_literals_clean.sh` | alias historique de `check-rule-literals.sh` |

## Vérification et acceptance

| Script | Rôle |
|---|---|
| `verify-v1-limitee.sh` | vérification V1 limitée + journal assaini (historique) |
| `make-baseline.sh` | baseline SHA-256 des sources (historique V1 limitée) |
| `check-v1-complete-inputs.sh` | vérifie les inputs `inputs/v1-complete/` (legacy V1 limitée) |
| `verify-windows.ps1` | smoke + acceptance Windows |
| `ec-qualification.py` | enregistre une preuve E5 et génère `qualification/<os>.json` |

## Release et générateurs

| Script | Rôle |
|---|---|
| `export-source.sh` | export source hors dépôt (`$AAK_EXPORT_DIR`) |
| `generate-g01.py` | régénère le registre G-01 et les règles versionnées |
| `generate-g07.py` | régénère la matrice de traçabilité G-07 |

## Commandes usuelles

```bash
./scripts/check-all.sh
./scripts/check-production.sh --dry-run
./scripts/check-release.sh
./scripts/coverage.sh
./scripts/verify-v1-limitee.sh
./scripts/make-baseline.sh
./scripts/export-source.sh
```
