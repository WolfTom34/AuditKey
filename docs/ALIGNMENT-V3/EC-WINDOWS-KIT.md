# Kit EC Windows — acceptance

Statut : lecture seule automatisée ; `apply` manuel sur machine jetable uniquement.

## 1. Pré-état

```powershell
.\scripts\ec-windows-pre-state.ps1 -RuleName "<nom exact de la règle REM06>"
```

Produit `reports/v1/acceptance/ec-windows-pre-state.json` : profils pare-feu, Defender
temps réel, compte invité, règle entrante. Le script ne modifie rien.

## 2. Application (machine jetable)

Sur une machine réelle dédiée, avec snapshot/rollback et compte test :

| EC | Action | Relecture |
|---|---|---|
| REM01 | Activer les profils pare-feu | `Get-NetFirewallProfile` |
| REM02 | Activer Defender temps réel | `Get-MpComputerStatus` |
| REM04 | Désactiver le compte invité | `Get-LocalUser Guest` |
| REM06 | Désactiver la règle entrante nommée | `Get-NetFirewallRule` |

- Une seule opération à la fois.
- Capture du pré-état avant.
- Relecture indépendante après.
- Rollback immédiat si la relecture diverge.
- Aucun `apply` sur la machine de travail.

## 3. Preuves

- pré-état JSON ;
- post-état JSON ;
- rollback vérifié ;
- build exact `26300.9974` ;
- hashes via `scripts/hash-acceptance-evidence.sh`.

## 4. Limites

- REM03/REM05 Windows restent `AM` / non qualifiées.
- Aucun verdict de conformité n'est produit.
- Le kit ne remplace pas la campagne F1/F2/F3.
