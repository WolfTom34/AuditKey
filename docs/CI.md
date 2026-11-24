# AAK — CI et dépôt distant

## Workflow

`.github/workflows/ci.yml` s'exécute sur `push` et `pull_request` :

- `macos-latest` et `windows-latest` ;
- Rust 1.100.0 avec `rustfmt`, `clippy` et `llvm-tools-preview` ;
- `cargo-audit` installé par `taiki-e/install-action` ;
- Node 22 + `npm ci` dans `src-ui` ;
- `./scripts/check-all.sh` (format, clippy, tests Rust, typecheck et tests UI, paquet,
  manifeste de capacités, littéraux de règles, scan de secrets, `cargo audit`) ;
- couverture `cargo llvm-cov` sur macOS via `./scripts/coverage.sh`.

Le workflow ne publie aucun binaire et ne déclare aucune qualification.

## Dépôt local

Le dépôt est initialisé sur `main` avec un commit initial :

```bash
git log --oneline -1
```

## Remote à connecter

Aucun remote GitHub n'est configuré et `gh` n'est pas installé sur cette machine.
Pour activer la première CI, fournir l'URL du dépôt (privé de préférence) puis :

```bash
git remote add origin <URL>
git push -u origin main
```

La première exécution du workflow se déclenche au push. Vérifier ensuite :

- les deux jobs `check (macos-latest)` et `check (windows-latest)` ;
- l'étape `Coverage summary (macOS)` ;
- l'absence de secret dans les logs.

## Prérequis runners

- macOS : Xcode/Command Line Tools pour Tauri.
- Windows : WebView2 et Build Tools (les runners GitHub les fournissent).
- Aucun secret de mission n'est requis : les tests utilisent `TEST` et des répertoires
  temporaires.
