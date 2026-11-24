# AAK — Preuves de décomposition (23 novembre 2026)

Objet : consigner les mesures de chaque extraction de `src-tauri/src/orchestrator/mod.rs`
vers les modules enfants, conformément à `docs/DECOMPOSITION.md`.

Méthode, à chaque étape :

1. marqueurs `pub(super)` appliqués **avant** le snapshot, puis `cargo fmt` et `cargo check` ;
2. snapshot tar hors dépôt (`$TMPDIR/opencode/aak-decomp/cN-before.tgz`) ;
3. snapshot texte de `mod.rs` avant déplacement ;
4. déplacement verbatim des blocs (doc comments inclus), `mod x;` ajouté ;
5. preuve :

```bash
LC_ALL=C comm -23 <avant> <après>   # doit être vide
```

6. `cargo fmt --all -- --check`, `./scripts/check-all.sh`, `./scripts/make-baseline.sh`.

## Résultats

| # | Module | `mod.rs` avant | `mod.rs` après | Module (lignes) | `comm -23` | `check-all` | Baseline |
|---|---|---:|---:|---:|---|---|---:|
| 1 | `closure.rs` | 5 262 | 4 961 | 341 | vide | OK | 248 |
| 2 | `export.rs` | 4 961 | 4 450 | 511 | vide | OK | 249 |
| 3 | `ec.rs` | 4 450 | 4 217 | 228 | vide | OK | 250 |
| 4 | `stage7.rs` | 4 217 | 3 913 | 313 | vide | OK | 251 |
| 5 | `targets.rs` | 3 913 | 3 674 | 241 | vide | OK | 252 |
| 6 | `report.rs` | 3 674 | 3 385 | 288 | vide | OK | 253 |
| 7 | `network.rs` | 3 385 | 2 920 | 471 | vide | OK | 254 |
| 8 | `stages.rs` | 2 920 | 2 490 | 437 | vide | OK | 255 |
| 9 | `supervisor.rs` | 2 490 | 2 343 | 151 | vide | OK | 256 |
| 10 | `dispatch.rs` | 2 343 | 1 967 | 382 | vide | OK | 257 |
| 11 | `projection.rs` | 1 967 | 1 578 | 395 | vide | OK | 258 |
| 12 | `lifecycle.rs` | 1 578 | 943 | 635 | vide | OK | 259 |

Total : `orchestrator/` = 7 961 lignes, `mod.rs` = 943 lignes. Les seuls ajouts au
`mod.rs` sont les déclarations `mod x;`, les `pub use` de réexport et les marqueurs
`pub(super)` pré-appliqués. Aucun champ privé n'a été élargi ; `tests.rs` est resté un
module enfant.

## Limites

- Les snapshots tar et les fichiers `comm` sont conservés hors dépôt ; ce document en
  consigne les résultats mesurés, pas les artefacts binaires.
- Les corrections de sécurité postérieures à l'extraction `ec.rs` (séparation
  `consumed`/`applied`, intention durable) ont modifié `ec.rs` après sa preuve de
  mouvement ; la preuve atteste le déplacement, pas l'état final du module.
