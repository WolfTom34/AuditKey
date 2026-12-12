# Lot 5 — Dry-run PR8 macOS 27.2.1 (26B131)

> **NON_ACCEPTANCE** — ce dry-run ne remplace pas les preuves C1, les certificats ou
> l'acceptance Windows. Aucun fichier `inputs/acceptance/*.json` n'a été produit et aucun
> `qualification/*.json` n'a été inventé.

## 1. Contexte

| Élément | Valeur |
|---|---|
| Date UTC | 2026-12-11T23:02:56Z |
| Candidat de départ | `f086e3d14f94ef524f2c6dce4c92124368aefef3` |
| Commit Lot 5 | `e6945dc6d5a2c6ce826aa3d4a1f240ef56afb180` |
| Branche | `feature/alignement-v3` |
| Machine | Mac15,6, Apple Silicon arm64, 18 Go |
| OS | macOS 27.2.1, build 26B131 |
| Nature | Dry-run PR8 local, hors acceptance |

## 2. Résultats

| Vérification | Résultat | Code |
|---|---|---:|
| `check-production.sh --dry-run` | `SKELETON_OK` | 0 |
| `verify-package.sh` | `packaging=OK` | 0 |
| `generate-sbom.sh` | `generate-sbom=OK` | 0 |
| `check-release.sh` | `check-release=OK` | 0 |
| `build-release.sh` | `FAIL` D16 : `qualification/macos.json` absent | 1 |
| `package-release.sh` | `FAIL` D16 : `qualification/macos.json` absent | 1 |
| `check-production.sh --release` | `RELEASE_BLOCKED` attendu | 1 |
| `check-history-secrets.sh` | 224 commits, aucun secret | 0 |
| `ec-macos-acceptance.sh pre-state` | 11 `PRE_STATE`, aucune mutation | 0 |
| `check-all.sh` | 765 Rust, 198 UI, 9 helper, 158 capacités, 27 permissions | 0 |
| `c1-preflight.sh` | `BLOCKED` attendu | 0 |
| `r6-preflight.sh` | `BLOCKED` attendu | 0 |
| `cargo check`/`clippy --target x86_64-pc-windows-msvc` | OK après correctif Windows | 0 |

Le détail des sorties est dans les journaux listés en section 7. Après les correctifs
Windows, `check-all` a été rejoué : même résultat, journal
`check-all-after-windows-fix.log`.

## 3. Artefacts

### SBOM

| Fichier | SHA-256 |
|---|---|
| `rust/aak-release.cdx.json` (CycloneDX 1.5, 364 composants) | `a2263c9b4c7948b122e614b486393615324c11814f3fff334fb8e88014a6e8c8` |
| `rust/aak-order-helper.cdx.json` | `984f2a4ee3be11fa0539fdaa19b9bbf3ff313763d51d99da083974377cead5d3` |
| `rust/aak-order-keygen.cdx.json` | `885272b595ac25e87f7f6691e0d6a5559b5715ecd24eac505e7603929a9a8c8e` |
| `npm/aak-ui.cdx.json` | `15b1e9cd769c0805b78d9a80c425d822f178ae462d950b4503797d05ad9281eb` |

`aak-release.cdx.json` ne contient ni `aak-test-doubles` ni `aak-testkit`.

### Binaires de profil release

| Binaire | SHA-256 | Taille |
|---|---|---:|
| `target/release/aak-tauri` | `7bd9afed20677a9385b8c39a2820c7a65f638344d493f150ca81289055b30533` | 14 722 208 o |
| `target/release/aak-verify` | `577da1e3e7964ed850de300191abcaf100507ef14ba949895a9f0eb9728fd079` | 1 544 912 o |

Ces binaires ne sont ni signés, ni notariés, ni copiés dans `artifacts/release/`.

## 4. Gate release

`build-release.sh` et `package-release.sh` s'arrêtent avant toute compilation release :

```text
FAIL: qualification manifest missing: qualification/macos.json (D16 requires E5 evidence before release)
```

`check-production.sh --release` retourne :

```text
check-production: manifest v2 metadata OK (158 entries)
MISSING: artifacts/release/manifest.json
MISSING: artifacts/release/SHA256SUMS
MISSING: artifacts/release/bundles/manifest.json
MISSING: inputs/acceptance/macos-27.2.1.json
MISSING: inputs/acceptance/windows-26h2.json
MISSING: inputs/acceptance/certificates.json
MISSING: inputs/acceptance/signature-proof.json
check-production=RELEASE_BLOCKED
```

## 5. Pré-état EC macOS

11 enregistrements `PRE_STATE` : `Rem01`, `Rem03`, `Rem04`, `Rem05`, `Rem11`, `Rem12`,
`Rem14` (deux entrées), `Rem16`, `Rem20`, `Rem21`. Aucun `apply`, aucune remédiation.
Le pré-état confirme que le kit reconnaît macOS 27.2.1 `26B131` / Mac15,6.

## 6. CI

Le run Windows V3 échouait avant `check-all` car `taiki-e/install-action` ne trouve pas
`unzip` sur `windows-latest`. Le workflow installe maintenant `cargo-audit 0.23.0` avec
`cargo install --locked --version 0.23.0`. Le premier run avec ce correctif a ensuite
révélé un échec de compilation Windows latent (`macos_helper` gated macOS) ; un stub
non-macOS et des dépendances ciblées ont été ajoutés. La vérification croisée locale
`cargo check`/`clippy --target x86_64-pc-windows-msvc -- -D warnings` passe. Sur `e6945dc`,
le run Windows `48900921686` (45 min) et le run macOS `48900921779` (1 h 20) sont verts.
La preuve est enregistrée dans `inputs/acceptance/ci-proof.json`.

## 7. Preuves

- `environment.txt`, `exit-codes.txt`
- `check-all.log`, `check-all-after-windows-fix.log`, `check-production-dry-run.log`,
  `check-production-release.log`
- `verify-package.log`, `generate-sbom.log`, `check-release.log`
- `build-release.log`, `package-release.log`
- `check-history-secrets.log`, `ec-pre-state.jsonl`, `ec-pre-state.err`
- `c1-preflight.log`, `c1-readiness.json`, `r6-preflight.log`, `r6-readiness.json`
- `windows-target-check.log`, `ci-windows-ab45edf-failure.txt`
- `ci-windows-green.txt`, `ci-macos-green.txt`
- `SHA256SUMS`

Matrice des blocages externes et prochaines actions :
`docs/ALIGNMENT-V3/LOT5-RELEASE-READINESS.md`.
