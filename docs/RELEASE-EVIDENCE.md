# AAK — Preuves de release (PR8)

Statut : gate `scripts/check-production.sh --release` fail-closed. Tant que les fichiers
ci-dessous manquent, la release est refusée. Aucun de ces fichiers ne contient de secret,
de certificat privé ou de code.

> **État au 11 décembre 2026 (Lot 5)** : SBOM, checksums, `check-release` et vérification
> statique du packaging sont verts. `build-release.sh` et `package-release.sh` sont
> refusés par D16 tant que `qualification/macos.json` manque ; les acceptances
> macOS/Windows, certificats et preuve de signature restent externes. Détail et matrice :
> `docs/ALIGNMENT-V3/LOT5-RELEASE-READINESS.md`.

## 1. SBOM

```bash
./scripts/generate-sbom.sh
```

Produit :

- `artifacts/sbom/rust/aak-release.cdx.json` (graphe du binaire release, sans
  `aak-test-doubles` ni `aak-testkit`)
- `artifacts/sbom/npm/aak-ui.cdx.json`

Les SBOM sont générés avec CycloneDX 1.5. `check-production --release` exige les trois
fichiers non vides.

## 2. Acceptation macOS

`inputs/acceptance/macos-27.2.1.json` :

```json
{
  "build": "macOS 27.2.1 (26B131)",
  "acceptedAtUtcS": 0,
  "evidenceSha256": "64 hex characters"
}
```

Le build doit correspondre à la référence PR0. La preuve couvre le parcours 3 → 8, la
couverture hôte ≥ 70 %, les EC macOS qualifiées et les exports T1.1. La gate exige
`acceptedAtUtcS > 0`, un `evidenceSha256` de 64 hex et le build exact `27.2.1 (26B131)`.

## 3. Acceptation Windows

`inputs/acceptance/windows-26h2.json` :

```json
{
  "build": "Windows 11 26H2 26300.9974",
  "acceptedAtUtcS": 0,
  "evidenceSha256": "64 hex characters"
}
```

Windows reste `TQ`/`BLOCKED` tant que ce fichier n'est pas produit sur la build exacte. Une
build différente ne peut pas satisfaire la gate.

## 4. Certificats

`inputs/acceptance/certificates.json` :

```json
{
  "apple": { "fingerprintSha256": "64 hex characters", "expiresAtUtcS": 0 },
  "windows": { "fingerprintSha256": "64 hex characters", "expiresAtUtcS": 0 }
}
```

Aucune clé privée, aucun `.p12`/`.pfx` : seuls le fingerprint public et l'expiration sont
enregistrés. Les certificats et la notarisation restent externes au dépôt.

## 5. CI

`inputs/acceptance/ci-proof.json` :

```json
{ "runUrls": ["https://github.com/.../actions/runs/..."] }
```

Le dépôt est public : les workflows GitHub Actions sont gratuits. La preuve CI reste
obligatoire ; une exécution locale ne la remplace pas. Preuve actuelle :
`inputs/acceptance/ci-proof.json` (runs macOS `48900921779`, Windows `48900921686` sur le
candidat `e6945dc`).

## 6. Qualification EC

La qualification est une **propriété de build** (D16). Il n'y a plus de clé de qualification
dédiée ni de fichier chargé à l'exécution. E5 produit `qualification/<os>.json`
(`macos.json` ou `windows.json`) ; `crates/aak-ports/build.rs` valide ce manifeste et compile dans le
candidat la liste des actions `PASS`, le SHA-256 exact du manifeste et le build de référence.
La signature de l'application couvre l'ensemble.

Exemple **non validant** (digest et artefact placeholders) :

```json
{
  "os": "macos",
  "build": "26B131",
  "actions": [
    {
      "id": "REM03",
      "result": "PASS",
      "evidenceSha256": "64 hex characters",
      "artifact": "reports/qualification/macos/REM03.json"
    }
  ]
}
```

Chaque entrée est indépendante : une action absente, `FAIL` ou `SKIP` reste
`IMPLEMENTED_UNTESTED` et n'est pas embarquée. Le build doit être exactement `26B131` (macOS)
ou `26300.9974` (Windows). Sans manifeste, la liste compilée est vide et tous les adaptateurs
réels restent `Refused` en PRODUCTION. Le helper privilégié macOS applique la même liste et
refuse toute action absente (`EC_UNQUALIFIED_IN_PRODUCTION`).

`scripts/check-ec-qualification.sh` vérifie chaque `evidenceSha256` contre l'artefact
correspondant, et `scripts/build-release.sh` enregistre le SHA-256 du manifeste dans
`qualificationEvidenceSha256` du manifeste de release.

Protocole détaillé : `docs/ALIGNMENT-V3/QUALIFICATION-PROTOCOL.md`.

Kit macOS :

```bash
./scripts/ec-macos-acceptance.sh pre-state   # lecture seule
AAK_EC_ACCEPTANCE_CONFIRM=I_UNDERSTAND ./scripts/ec-macos-acceptance.sh apply
```

Le kit refuse un build/modèle différent de macOS 27.2.1 `26B131` / Mac15,6. `apply` exige la
confirmation explicite, exécute `REM01/04/05`, vérifie, puis restaure le pré-état.

Le lecteur T1.1 reçoit l'ancre publique via `--anchor` ; le paquet contient
`trust-anchor.json` mais le lecteur ne s'auto-ancre jamais.

## 7. Dépôt public

Avant le passage public : `./scripts/check-history-secrets.sh` doit être vert. Le dépôt
`WolfTom34/AuditKey` est public ; les workflows CI peuvent produire `ci-proof.json`.

## 8. Ancre de release

`./scripts/pin-release-anchor.sh <package-dir> artifacts/release` copie l'ancre publique
et son SHA-256. Le paquet contient `trust-anchor.json` pour distribution, mais le lecteur
exige toujours `--anchor` : aucune auto-ancre.

## 9. Preuve de signature

`inputs/acceptance/signature-proof.json` :

```json
{
  "macos": { "fingerprintSha256": "64 hex", "verified": true },
  "windows": { "fingerprintSha256": "64 hex", "verified": true }
}
```

Produit après `scripts/verify-signatures.sh` sur les binaires signés/notariés.

## 10. Manifest de release

`scripts/build-release.sh` produit `artifacts/release/manifest.json` et `SHA256SUMS`.
`scripts/package-release.sh` produit les bundles et `artifacts/release/bundles/manifest.json`.
`check-production --release` vérifie leur présence et l’intégrité des SBOM.

## 11. Préflight C1

```bash
./scripts/c1-preflight.sh
```

Le préflight est en lecture seule. Il vérifie le worktree, le build/modèle macOS, les
artefacts release, le SBOM release, les preuves d'acceptance, la qualification EC et la gate.
Il écrit `reports/generated/c1-preflight/c1-readiness.json`; `--fail-on-blocked` retourne 1
tant qu'un prérequis manque. Un préflight `READY` ne remplace jamais l'acceptance C1.
