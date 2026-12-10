# R6 — Modèle de preuves de campagne

Statut : modèle. À remplir sur la campagne réelle, sans secret, sans PDF clair et sans
artefact de démonstration.

Cible : **V24.6.5** activée par `?ui=v2465` (16 écrans + `missions`/`expired`), commande
`AAK-ORDER-V2`, licence volume-level 365 j + 15 j.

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
  "uiV2465": true,
  "uiFlag": "?ui=v2465",
  "orderSchema": "AAK-ORDER-V2",
  "macos": { "version": "27.2.1", "build": "26B131", "model": "Mac15,6" },
  "windows": { "version": "11 26H2", "build": "26300.9974" },
  "lan": { "cidr": "192.168.50.0/24", "wan": false, "vlanR20": true },
  "hosts": [
    { "slot": 1, "assetId": "32 hex", "hostname": "…", "hardwareId": "…", "h26": true }
  ],
  "licence": {
    "startedAtUtcS": 0,
    "expiresAtUtcS": 0,
    "graceExpiresAtUtcS": 0,
    "state": "ACTIVE | GRACE | EXPIRED | TIME_UNAVAILABLE"
  }
}
```

## 2. Parcours des 16 écrans

`reports/v1/pilot/ui-v2465/screens.json`

```json
{
  "screens": [
    { "screen": "commande", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "activation", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "entreprise", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "auditeur", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "login", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "declaration", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "scan", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "carte", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "securite", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "postes", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "poste", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "remediation", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "cloture", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "rapport", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "suivi", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "nouvelAudit", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "missions", "status": "PASS | FAIL", "evidence": "capture + note" },
    { "screen": "expired", "status": "PASS | FAIL", "evidence": "capture + note" }
  ]
}
```

Vérifier aussi : FR/EN, focus sur le titre, lien d'évitement, rail guidé, gates avec motif,
`SECRET_UI`, aucun code dans la page, aucun PDF clair.

## 3. Couverture et décisions

`reports/v1/pilot/coverage.json`

```json
{
  "hostNumerator": 0,
  "hostDenominator": 0,
  "hostThresholdMet": false,
  "thresholdRule": "10 * numerator >= 7 * denominator",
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
      "hostAssetId": "32 hex",
      "findingRuleIds": [1],
      "decision": "FIX_NOW | LATER | DO_NOT_FIX",
      "justification": "obligatoire pour LATER / DO_NOT_FIX",
      "evidenceRef": "sha256"
    }
  ],
  "ec": [
    {
      "remediation": "REM01..REM06",
      "steps": ["proposed", "approved", "executed", "verified", "rolled_back"],
      "preStateDigest": "sha256",
      "verificationRef": "sha256"
    }
  ]
}
```

## 4. Licence et suivi

`reports/v1/pilot/license.json` et `reports/v1/pilot/followup.json`

```json
{
  "licenseId": "…",
  "state": "ACTIVE | GRACE | EXPIRED | TIME_UNAVAILABLE",
  "startedAtUtcS": 0,
  "expiresAtUtcS": 0,
  "graceExpiresAtUtcS": 0,
  "anchorCounter": 0
}
```

```json
{
  "auditSequence": 1,
  "previousAuditId": null,
  "nextAuditDueUtcS": 0,
  "rescan": {
    "available": true,
    "changes": [
      { "kind": "nouveau | disparu | modifie", "name": "…", "detail": "…" }
    ],
    "exclusions": [
      { "name": "…", "reason": "…", "matched": true, "review": "keep | lift" }
    ]
  }
}
```

## 5. Rapport U11

`reports/v1/pilot/report/` contient uniquement les paquets chiffrés et les preuves de
relecture :

```text
report.internal.aakp
report.shareable.aakp
report.readback.json
report.readback.sig.json
report.manifest.json
```

Aucun `report.pdf`, `report.json` ou `report.md` en clair. Le lecteur U11 est le seul chemin
de lecture interne.

## 6. Hashes

`reports/v1/pilot/evidence-hashes.json`

```json
{
  "files": [
    { "path": "report.internal.aakp", "sha256": "64 hex" },
    { "path": "report.shareable.aakp", "sha256": "64 hex" },
    { "path": "report.readback.json", "sha256": "64 hex" },
    { "path": "license.json", "sha256": "64 hex" }
  ]
}
```

## 7. Accessibilité

Voir `ACCESSIBILITY-MANUAL-R6.md`. Les fichiers sous
`reports/v1/pilot/accessibility/ui-v2465/` sont obligatoires :

- `voiceover-macos.md`, `nvda-windows.md`, `keyboard.md` ;
- `zoom-200.md`, `zoom-400.md` ;
- `contrast-light.csv`, `contrast-dark.csv` ;
- `language-en.md`, `secret-ui.md`.

## 8. Sign-off et gates

```json
{
  "r6A_technical": "PASS | FAIL",
  "r6B_ux_product": "PASS | FAIL",
  "r6C_security": "PASS | FAIL",
  "productOwner": "date + décision",
  "security": "date + décision",
  "reserves": ["…"],
  "goNoGo": "GO | NO_GO"
}
```

Un Go technique ne compense jamais un No-Go UX ou sécurité.

## 9. Preuves interdites

- PDF clair, `window.print()`, `report.pdf/json/md` sur données réelles ;
- code, secret, hash OS brut, chemin interne dans un journal ou un rapport ;
- `commande.json` en clair en PRODUCTION ;
- artefact `demoHints`, `sampleFile`, `applyAction`, `FileSaver`, `report-pdf` ou
  `print-report` dans le build ;
- rejeu automatique après `UNKNOWN`.
