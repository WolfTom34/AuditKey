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

## Remote connecté

Le dépôt distant est configuré :

```text
origin  git@github.com:WolfTom34/AuditKey.git
```

La branche `main` a été poussée le 24 novembre 2026 (commits `d7716b5`, `007c2de`,
`935434f`, `8b852f7`, `b764379`, `3532ec6`). Le dépôt est privé ; l'accès aux Actions
nécessite une authentification GitHub (`gh` ou jeton API). L'upgrade Vite 8.3.8 /
Vitest 5.1.1 / jsdom 31.0.1 est inclus ; `npm audit` est à 0.

La première exécution du workflow se déclenche au push. Vérifier dans l'onglet **Actions** :

- les deux jobs `check (macos-latest)` et `check (windows-latest)` ;
- l'étape `Coverage summary (macOS)` ;
- l'absence de secret dans les logs.

## Prérequis runners

- macOS : Xcode/Command Line Tools pour Tauri.
- Windows : WebView2 et Build Tools (les runners GitHub les fournissent).
- Aucun secret de mission n'est requis : les tests utilisent `TEST` et des répertoires
  temporaires.
