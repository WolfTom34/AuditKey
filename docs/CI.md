# AAK — CI et dépôt distant

## Workflows

Le workflow `release-order-helper.yml` prépare les bundles **non signés** du helper
(site-only) : DMG macOS, MSI + NSIS Windows, SBOM et gate `--prepare`. Il ne publie
aucune GitHub Release et ne signe rien ; la signature reste H4.

Deux workflows indépendants s'exécutent sur `push`, `pull_request` et `workflow_dispatch` :

| Workflow | Runner | Contenu |
|---|---|---|
| `ci-macos.yml` | `macos-latest` | `check-all` ; couverture `cargo llvm-cov` sur `main`, tags et dispatch manuel |
| `ci-windows.yml` | `windows-latest` | `check-all` |

Chaque workflow est en `permissions: contents: read`, ne persiste pas les credentials de
checkout, épingle les actions par SHA et exécute `npm ci --ignore-scripts`. Il installe Rust
1.100.0 (`rustfmt`, `clippy`), `cargo-audit` et Node 22, puis exécute `./scripts/check-all.sh`
(format, clippy, tests Rust, typecheck et
tests UI, audit npm production, paquet, manifeste de capacités, littéraux de règles, scan de
secrets, `cargo audit`). Le workflow macOS installe aussi `llvm-tools-preview` et
`cargo-llvm-cov` pour `./scripts/coverage.sh`.

Le cache Rust `Swatinem/rust-cache` (épinglé par SHA) couvre `target`, le registre Cargo et
`~/.cargo/bin`. Sans lui, chaque run recompilait ~546 dépendances à froid : 38 min de
`check-all` et 34 min de couverture sur macOS, 41 min de `check-all` sur Windows. La
couverture n'est plus exécutée sur chaque push de branche ; elle reste disponible par
`workflow_dispatch` ou sur `main`/tag. Une concurrence par ref annule proprement les runs
remplacés.

Sous Windows, `cargo-audit` est compilé avec `cargo install --locked --version 0.23.0` :
l'image `windows-latest` ne fournit plus `unzip`, ce qui faisait échouer l'action
précompilée avant même `check-all`.

Le profil Cargo `test` passe à `opt-level = 2` (`Cargo.toml`). Les chemins Argon2/scrypt
dominaient les tests en debug : un parcours complet `aak-tauri` prenait 90 s et la suite
`aak-tauri` 431 s. Avec `opt-level = 2`, le même parcours tombe à 3,5 s et la suite
`aak-tauri` à 41 s ; les 779 tests passent en ~43 s avec `cargo-nextest` et `check-all`
local en 79 s. Les assertions de debug restent actives. La clé de cache
`profile-test-opt2` sépare ces artefacts de l'ancien `target` non optimisé.

La séparation évite qu'un échec Windows n'annule le job macOS resté en file d'attente.

## État actuel (15 décembre 2026)

- Dépôt **public** ; GitHub Actions est gratuit.
- CI V3 verte sur `4bc1114` (dispatch, cache `profile-test-opt2` chaud) : macOS
  `49518352067` (`check-all` 5 min 03, couverture 8 min 49), Windows `49518346864`
  (`check-all` 6 min 49).
- CI V3 verte sur `01833ee` : macOS `49511471422` (`check-all` 9 min 26, couverture
  ignorée sur branche), Windows `49511471399` (`check-all` 9 min 42). Premier run avec
  `profile.test opt-level=2` ; il a restauré l'ancien cache non optimisé et recompilé.
- CI V3 verte sur `81e2bd7` : macOS `49412799086` (couverture ignorée sur branche),
  Windows `49412799198`.
- Cache Rust effectif sur Windows `49412799198` : compilation `check-all` en 52 s après
  restauration, mais 33 min de tests avant le profil optimisé.
- CI V3 verte sur `d74708a` : macOS `49310935892`, Windows `49310936031`.
- **Runners macOS arm64 (incident GitHub, novembre–décembre 2026)** : un job
  `macos-latest` peut rester en file ~15 min sans jamais obtenir de machine
  (`runner_name` vide, 0 étape, aucun log), puis être annulé. Ce n'est pas un échec de code
  ni de configuration du workflow. Remède : relancer le job
  (`gh run rerun <run> --job <job-id>`) et vérifier que `runner_name` est renseigné. Cas
  observés : `49328389376` (commit `1100363`) et `49335911426` (commit `eaaa67b`).
- Windows : `cargo-audit` compilé localement ; le premier run après ce correctif a révélé
  un échec de compilation latent (`macos_helper` gated macOS), corrigé par un stub
  non-macOS et des dépendances ciblées.
- `.github/workflows/release.yml` est sur `main`, déclenché par tag `v*` ou manuellement.
- Le workflow release est fail-closed : il exige les acceptances, certificats, preuve de
  signature et preuve CI.
- Le blocage de facturation ci-dessous est **historique**.

## Blocage de facturation (25 novembre 2026)

Les workflows des commits `d736715`, `33c121b` et `f1f989a` **n'ont pas démarré** : GitHub
renvoie « The job was not started because recent account payments have failed or your spending
limit needs to be increased ». Ce n'est pas un échec de code. À cette date, la dernière CI
réellement verte restait `9963022` (macOS `45512213818`, Windows `45512213736`). La gate
locale `check-all` et la
compilation croisée Windows de `aak-adapters-sim` servent de preuve provisoire ; elles ne
remplacent pas la CI.
Aucun workflow ne publie de binaire ni ne déclare de qualification.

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
`935434f`, `8b852f7`, `b764379`, `3532ec6`). Le dépôt est public ; l'accès en écriture aux
Actions nécessite toujours une authentification GitHub (`gh` ou jeton API). L'upgrade Vite 8.3.8 /
Vitest 5.1.1 / jsdom 31.0.1 est inclus ; `npm audit` est à 0.

## Première CI verte

Les deux workflows ont passé le 24 novembre 2026 sur le commit `d5acaca` :

| Workflow | Run | Durée | Résultat |
|---|---|---|---|
| `ci-macos` | `45442104529` | 8 min 12 | **success** (`check-all` + couverture) |
| `ci-windows` | `45442104317` | 16 min 31 | **success** (`check-all`) |

Vérifier dans l'onglet **Actions** :

- `ci-macos` / `check (macos-latest)` et son étape de couverture ;
- `ci-windows` / `check (windows-latest)` ;
- l'absence de secret dans les logs.

## Prérequis runners

- macOS : Xcode/Command Line Tools pour Tauri.
- Windows : WebView2 et Build Tools (les runners GitHub les fournissent).
- Aucun secret de mission n'est requis : les tests utilisent `TEST` et des répertoires
  temporaires.

## SBOM et dépôt public (PR8)

- `scripts/generate-sbom.sh` produit les CycloneDX Rust/npm.
- Les workflows macOS/Windows exécutent le script.
- Le dépôt public permet l'exécution gratuite des workflows.
- `scripts/check-history-secrets.sh` scanne tout l'historique avant publication.

Dernière preuve CI (1er décembre 2026) :

- macOS : https://github.com/WolfTom34/AuditKey/actions/runs/46615397035
- Windows : https://github.com/WolfTom34/AuditKey/actions/runs/46615397008

## Workflow de release

`.github/workflows/release.yml` est sur `main`, avec les étapes SBOM dans les workflows CI.
Le workflow release est fail-closed : il exige les acceptances, certificats, preuve de
signature et preuve CI avant `check-production --release`. Il se déclenche sur tag `v*` ou
manuellement.
