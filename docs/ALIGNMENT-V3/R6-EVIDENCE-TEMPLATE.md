# R6 — Modèle de preuves de campagne

Statut : modèle. À remplir sur la campagne réelle, sans secret.

## 1. Environnement

`reports/v1/pilot/environment.json`

```json
{
  "campaign": "R6",
  "startedAtUtcS": 0,
  "finishedAtUtcS": 0,
  "operator": "non nominatif ou identifiant interne",
  "c1Build": "7e3170d",
  "v3Build": "commit V3 épinglé",
  "macos": { "version": "27.2.1", "build": "26B131", "model": "Mac15,6" },
  "windows": { "version": "11 26H2", "build": "26300.9974" },
  "lan": { "cidr": "192.168.50.0/24", "wan": false, "vlanR20": true },
  "hosts": [
    { "slot": 1, "assetId": "32 hex", "hostname": "…", "hardwareId": "…", "h26": true }
  ]
}
```

## 2. Couverture et décisions

`reports/v1/pilot/coverage.json`

```json
{
  "hostNumerator": 0,
  "hostDenominator": 0,
  "hostThresholdMet": false,
  "networkCoverage": { "numerator": 0, "denominator": 0 },
  "reserves": ["O05", "POLICY_UNRESOLVED"],
  "perHost": [
    { "slot": 1, "covered": 0, "applicable": 0, "status": "UNDETERMINED" }
  ]
}
```

`reports/v1/pilot/decisions.json`

```json
{
  "actions": [
    {
      "findingRuleIds": [1],
      "decision": "FIX_NOW | LATER | DO_NOT_FIX",
      "justification": "obligatoire pour LATER / DO_NOT_FIX",
      "evidenceRef": "sha256"
    }
  ]
}
```

## 3. Hashes

`reports/v1/pilot/evidence-hashes.json`

```json
{
  "files": [
    { "path": "p1-report.pdf", "sha256": "64 hex" },
    { "path": "report-9-sections.pdf", "sha256": "64 hex" }
  ]
}
```

## 4. Accessibilité

Voir `ACCESSIBILITY-MANUAL-R6.md`. Les fichiers `voiceover-macos.md`, `nvda-windows.md`,
`keyboard.md`, `zoom-200.md`, `zoom-400.md`, `contrast.csv` sont obligatoires avant le Go.

## 5. Sign-off

```json
{
  "productOwner": "date + décision",
  "security": "date + décision",
  "reserves": ["…"],
  "goNoGo": "GO | NO_GO"
}
```
