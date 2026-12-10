# AAK — Runbook d'acceptance PR7.4 / PR8

Statut : procédure fail-closed. Les preuves sont produites sur les machines de référence,
jamais fabriquées localement.

## 0. Préflight C1 (lecture seule)

Sur la machine de travail, avant de déplacer les preuves :

```bash
./scripts/c1-preflight.sh
```

Le script vérifie le worktree, le build/modèle macOS, les artefacts release, le SBOM release,
les fichiers d'acceptance, la qualification EC et la gate `check-production --release`. Il
écrit `reports/generated/c1-preflight/c1-readiness.json` et n'accède à aucun secret.
`--fail-on-blocked` retourne 1 tant qu'un prérequis manque. Un préflight `READY` ne remplace
jamais l'acceptance C1 sur les machines de référence.

## 1. macOS 27.2.1 (26B131)

Sur le deuxième Mac identique, hors de la machine de travail :

```bash
git pull
./scripts/check-all.sh
./scripts/ec-macos-acceptance.sh pre-state
AAK_EC_ACCEPTANCE_CONFIRM=I_UNDERSTAND ./scripts/ec-macos-acceptance.sh apply
```

Puis parcourir le flux 3 → 8, publier un export `SECRET-SCRYPT-V1`, vérifier le paquet avec
`aak-verify`, exécuter Backup B v2 et clôturer. Conserver les JSON et hashes sous
`reports/v1/acceptance/`. Produire :

```json
{
  "build": "macOS 27.2.1 (26B131)",
  "acceptedAtUtcS": 1760000000,
  "evidenceSha256": "64 hex characters"
}
```

dans `inputs/acceptance/macos-27.2.1.json`. `acceptedAtUtcS` doit être un timestamp UTC réel
strictement positif ; la gate vérifie aussi le build exact et les hashes des preuves.

## 2. Windows 11 26H2 x64 `26300.9974`

Sur la machine x64 réelle ou VM x64 de référence :

```powershell
git pull
.\scripts\verify-windows.ps1
cargo test --workspace --features test-harness
cargo build --release -p aak-export --bin aak-verify
```

Collecter les preuves :

```powershell
.\scripts\acceptance-windows.ps1
```

Le script refuse une build différente de `26300.9974`, exécute `check-all`,
`check-release`, le lecteur T1.1 et le smoke, puis écrit
`reports/v1/acceptance/windows-acceptance-raw.json`.

Hasher les preuves :

```bash
./scripts/hash-acceptance-evidence.sh reports/v1/acceptance/windows-evidence.json \
  reports/v1/acceptance/windows-acceptance-raw.json
```

Produire ensuite `inputs/acceptance/windows-26h2.json` après revue, avec le build exact
et le SHA-256 des preuves. Le script de collecte ne crée pas de certificat d'acceptance.

### EC Windows

```powershell
.\scripts\ec-windows-pre-state.ps1 -RuleName "<règle REM06>"
```

Voir `docs/ALIGNMENT-V3/EC-WINDOWS-KIT.md`. Aucun `apply` sur la machine de travail.

## 3. Certificats

- Apple Developer ID + notarisation.
- Authenticode Windows.
- Renseigner uniquement fingerprints publics et expirations dans
  `inputs/acceptance/certificates.json`. Aucune clé privée dans le dépôt.

## 4. Ancre de release

Extraire l'ancre publique du paquet :

```bash
./scripts/pin-release-anchor.sh <package-dir> artifacts/release
```

Le lecteur T1.1 reçoit cette ancre via `--anchor`; il n'utilise jamais
`trust-anchor.json` du paquet comme ancre implicite.

## 5. T1.1

```bash
AAK_EXPORT_PASSPHRASE='...' target/release/aak-verify \
  --dir <package-dir> \
  --anchor artifacts/release/anchor.json \
  --verifying-key <64 hex> \
  --now <utc-seconds>
```

Attendu : `integrity=VERIFIED`, `disclosure=ENCRYPTED_SECRET`, trust/identité explicites.

## 6. Gate

```bash
./scripts/generate-sbom.sh
./scripts/check-production.sh --release
```

Valider les cinq fichiers avant la gate :

```bash
./scripts/validate-acceptance-evidence.py --dir inputs/acceptance
```

La gate reste `RELEASE_BLOCKED` tant que les acceptances, certificats, SBOM ou preuve CI
manquent. Elle vérifie également les hashes SHA-256 des binaires et des SBOM, les builds
exacts macOS/Windows et l'expiration des certificats.
