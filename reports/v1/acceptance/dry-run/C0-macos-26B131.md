# C0 — Dry-run macOS 27.2.1 (26B131)

> **NON_ACCEPTANCE** — ce dry-run ne remplace pas les preuves C1 et ne peut pas servir
> de base à une release. Aucun fichier `inputs/acceptance/*.json` n’a été produit,
> aucun tag `v1.0-rc` n’a été créé.

## 1. Contexte

| Élément | Valeur |
|---|---|
| Date UTC | 2026-12-01T19:58:05Z |
| Candidat C | `7e3170d6f546fcccb9fbc67629b57173dd93220a` |
| Worktree | `AuditKey-c0`, branche `release/phase-c` |
| Machine | Mac15,6, Apple Silicon arm64, 18 Go |
| OS | macOS 27.2.1, build 26B131 |
| Nature | Dry-run de la procédure C1 sur la machine de travail, hors acceptance |

Le worktree est séparé de `feature/alignement-v3`. Aucun code V3 n’a été exécuté ici.

## 2. Résultats

| Vérification | Résultat | Code |
|---|---|---|
| `check-all.sh` | **OK** | 0 |
| `check-production.sh --dry-run` | **SKELETON_OK** | 0 |
| `check-production.sh --release` (avant artefacts) | **RELEASE_BLOCKED** attendu | 1 |
| `check-release.sh` | **OK** | 0 |
| `build-release.sh` | **OK** | 0 |
| `generate-sbom.sh` | **OK** | 0 |
| `package-release.sh` | **OK** — 1 DMG | 0 |
| `ec-macos-acceptance.sh pre-state` | **OK** — lecture seule | 0 |
| `check-history-secrets.sh` | **OK** — 72 commits, aucun secret | 0 |
| `check-production.sh --release` (après artefacts) | **RELEASE_BLOCKED** attendu | 1 |

### Tests

- Rust : **510 tests passés**, 0 échec.
- UI : **108 tests Vitest passés**, 9 fichiers.
- `npm audit --omit=dev` : **0 vulnérabilité**.
- Capacités : **136 entrées**, aucune `AVAILABLE_VERIFIED` sans preuve.
- Permissions Tauri : **17 commandes**.
- Scan secrets : **OK**.
- `cargo audit` : 2 avertissements « unmaintained » déjà autorisés (`basic-toml`, `chrono`).

### Build et artefacts

| Artefact | SHA-256 | Taille |
|---|---|---|
| `aak-tauri` | `e32aeede5f78b95e8203ce5f6026c1b8d725f8eeabac229dc25b279f321522f4` | 13 299 120 o |
| `aak-verify` | `635717c801ae3194a7e64ef59b2109f400c1e9959c95fcfe26f7cd47386f97df` | 1 272 352 o |
| DMG | `1698fa18a468797ca40e9bd84050355f68958a3766d259d65d7e26979b70954e` | 4 049 020 o |
| `artifacts/release/manifest.json` | `0a53a6a7b20f59d6f1200472722485a8f96d1921019b8e3da2703c224f3cd6e3` | — |
| `artifacts/release/bundles/manifest.json` | `5d523396bc8850788f43bb774b443f9ff39410838545a05f46c83999a0ec3dc5` | — |

Le DMG et les binaires ne sont **pas signés ni notariés** : les certificats ne sont pas encore
émis. Les SBOM CycloneDX sont générés dans `artifacts/sbom/`.

## 3. EC macOS — pré-état lecture seule

| EC | État avant | Digest |
|---|---|---|
| `REM01` pare-feu | `{"Enabled":true}` | `b0b73e234fb26f096291241ba66a9a9e964b5aefb952660de1d5bcd860aa5618` |
| `REM04` compte invité | `{"Enabled":false}` | `fb93a9e022dd8c388e7fa5ffd4cf559d37e71906cd9ecf2c15fc0016f79d3aba` |
| `REM05` partage d’écran | `{"Enabled":true}` | `b0b73e234fb26f096291241ba66a9a9e964b5aefb952660de1d5bcd860aa5618` |

`apply` n’a **pas** été exécuté : la machine de travail n’est pas jetable. Le pré-état confirme
que le kit de référence reconnaît bien macOS 27.2.1 `26B131` / Mac15,6.

## 4. Gate release après génération des artefacts

Après `build-release`, `generate-sbom` et `package-release`, la gate ne bloque plus que sur les
preuves externes :

```text
MISSING: inputs/acceptance/macos-27.2.1.json
MISSING: inputs/acceptance/windows-26h2.json
MISSING: inputs/acceptance/certificates.json
MISSING: inputs/acceptance/signature-proof.json
check-production=RELEASE_BLOCKED
```

C’est le résultat attendu : ces fichiers ne peuvent être produits que sur les machines de
référence, avec les certificats et la signature.

## 5. Écarts et prérequis C1

| Prérequis | État |
|---|---|
| Deuxième Mac identique `Mac15,6` / `26B131` | annoncé, en attente |
| Windows 11 26H2 `26300.9974` | absent |
| Certificats Apple Developer ID + notarisation | procédure à lancer |
| Certificat Authenticode Windows | procédure à lancer |
| `signature-proof.json` | dépend des certificats |
| LAN isolé OD-4 / VLAN R20 | à préparer |
| Machine EC jetable macOS/Windows | à préparer |
| Parcours GUI 3 → 8 sur machine de référence | à exécuter en C1 |
| `inputs/acceptance/*.json` | non produits, volontairement |

## 6. Points d’attention

- Le SBOM couvre tout le workspace et inclut `aak-test-doubles` ; le graphe du binaire release
  ne l’inclut pas (`check-release=OK`). À clarifier avant C1 si le SBOM de release doit être
  restreint au graphe release.
- Le DMG et les binaires sont non signés : la preuve de signature reste à produire.
- Le pré-état EC montre le partage d’écran activé sur la machine de travail ; aucune
  remédiation n’a été exécutée.
- `cargo audit` conserve deux avertissements « unmaintained » déjà autorisés.

## 7. Conclusion

Le dry-run C0 est **vert** pour tout ce qui peut être vérifié sans les machines et certificats
de référence : gate de développement, build release sans `test-harness`, SBOM, bundle DMG,
lecture EC en pré-état, scan secrets et historique.

La Phase C1 reste **bloquée** par le deuxième Mac, Windows, les certificats et les preuves
externes. Aucun tag, aucune acceptance et aucune donnée simulée n’ont été produits.

## 8. Fichiers de preuve locaux

- `environment.txt`, `exit-codes.txt`
- `check-all.log`, `check-production-*.log`
- `check-release.log`, `build-release.log`, `generate-sbom.log`, `package-release.log`
- `ec-pre-state.jsonl`
- `check-history-secrets.log`

SHA-256 : `environment.txt` `2cfefec0…`, `check-all.log` `c1c53777…`,
`ec-pre-state.jsonl` `95fd2d2b…`.
