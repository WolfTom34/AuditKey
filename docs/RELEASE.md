# AAK — Release runbook

> **Helper de commande** : voir la section « Release » de
> `crates/aak-order-helper/README.md` et `.github/workflows/release-order-helper.yml`.
> Sa distribution est **site-only** ; aucun binaire helper n’est publié sur GitHub Releases.

Statut : fail-closed. Une release n'est déclarée que si `scripts/check-production.sh --release`
est vert sur les preuves réelles.

## 1. Préparer

```bash
./scripts/check-all.sh
./scripts/generate-sbom.sh
./scripts/build-release.sh
```

`build-release.sh` produit :

- `artifacts/release/bin/aak-tauri` (ou `.exe`) ;
- `artifacts/release/bin/aak-verify` (CLI T1.1) ;
- `artifacts/release/manifest.json` et `SHA256SUMS`.

Le SBOM Rust est généré depuis `src-tauri/Cargo.toml` : il couvre le graphe du binaire release
et ne contient ni `aak-test-doubles` ni `aak-testkit`.

`package-release.sh` produit ensuite les bundles Tauri :

- macOS : `.dmg` ;
- Windows : `.msi` et `-setup.exe` NSIS ;
- `artifacts/release/bundles/manifest.json`.

## 2. Signer et notariser

- macOS :

```bash
APPLE_SIGN_IDENTITY="Developer ID Application: …" \
NOTARY_PROFILE="aak-notary" \
./scripts/sign-macos.sh
```

- Windows :

```powershell
.\scripts\sign-windows.ps1 -Thumbprint <CERT_SHA1>
```

Puis :

```bash
./scripts/verify-signatures.sh --proof inputs/acceptance/signature-proof.json
```

Le script échoue si un binaire n'est pas signé/notarié. Aucune clé privée n'entre dans le
dépôt.

## 3. Preuves d'acceptance

Voir `docs/ACCEPTANCE-RUNBOOK.md`. Déposer :

- `inputs/acceptance/macos-27.2.1.json` ;
- `inputs/acceptance/windows-26h2.json` ;
- `inputs/acceptance/certificates.json` ;
- `inputs/acceptance/signature-proof.json` ;
- `inputs/acceptance/ci-proof.json`.

`signature-proof.json` :

```json
{
  "macos": { "fingerprintSha256": "64 hex", "verified": true },
  "windows": { "fingerprintSha256": "64 hex", "verified": true }
}
```

## 4. Ancre de release

```bash
./scripts/pin-release-anchor.sh <package-dir> artifacts/release
```

Le lecteur T1.1 exige `--anchor`; il n'utilise jamais l'ancre incluse dans le paquet.

## 5. Gate

```bash
./scripts/check-production.sh --release
```

La gate vérifie : manifest de capacités, SBOM + hashes, manifest release + hashes, acceptances
macOS/Windows, certificats, preuve de signature, preuve CI, puis `check-all` et
`check-release`. Tant qu'un élément manque, la release est refusée.

Préflight C1 (lecture seule) :

```bash
./scripts/c1-preflight.sh --fail-on-blocked
```

## 6. Publier

- taguer la version (`vX.Y.Z`) ;
- conserver les artefacts, SBOM, manifest, hashes et preuves signées ;
- ne jamais inclure `test-harness`, codes, credentials, secret d'export ou clé privée ;
- aucune mise à jour automatique.

## Installation locale de développement

Après un build local :

```bash
./scripts/package-release.sh --install-local
```

L’app est copiée vers `~/Applications/Alliance Audit Key (DEV).app`. Elle est signée ad-hoc,
non notariée, et ne doit jamais être distribuée. Le script refuse de remplacer une app en
cours d’exécution. `--install-system` cible `/Applications` si le dossier est inscriptible.

Cette installation n’est jamais utilisée par le workflow de release.
