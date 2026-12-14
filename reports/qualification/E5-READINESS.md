# E5 — Préflight de qualification EC

Statut : **préflight exécuté**, 14 décembre 2026.
Candidat `C_lab` : `9c015479259f9a2f1c28e43015260d93ddf658f0`.
Machine : Mac15,6, macOS 27.2.1 `26B131`, Apple Silicon arm64, 18 Go.

## 1. Résultat

**E5 n'est pas exécutable sur la machine de travail.** Aucune action n'est qualifiée
`TESTED_ON_IDENTIFIED_CONFIG` ; `qualification/macos.json` et `qualification/windows.json`
restent absents. `0 / 17` actions qualifiées.

Le préflight en lecture seule a été rafraîchi :
`reports/qualification/macos/pre-state-2026-12-14.jsonl` (11 `PRE_STATE`, aucun `apply`),
SHA-256 `5521acc4ecabdc511d69b4e6becda583df13a6f9f63192c732165f8a9ab1b851`.

## 2. C_lab

| Binaire | SHA-256 | Taille |
|---|---|---|
| `target/release/aak-tauri` | `fd38cacf9390b47d2b794fc5b025bade3f0a3307826fa53a9ff0ca9e8c452bf2` | 14 740 176 o |
| `target/release/aak-verify` | `577da1e3e7964ed850de300191abcaf100507ef14ba949895a9f0eb9728fd079` | 1 544 912 o |

`check-release=OK` : le graphe release ne contient ni `test-harness` ni `aak-test-doubles`.
Ces binaires sont un `C_lab` non qualifié, non signé.

## 3. Blocages

| Prérequis E5 | État | Conséquence |
|---|---|---|
| Mac de référence **jetable** `Mac15,6` / `26B131` | **Absent** | `apply` REM01/04/05 interdit sur la machine de travail |
| Windows 11 26H2 `26300.9974` (x64) | **Absent** | aucune action Windows qualifiable |
| VM/outillage de virtualisation | **Absent** (VirtualBox cassé, aucun UTM/tart/VMware) | pas de repli VM |
| Paquets signés REM07/REM22 + `ec-packages/catalog.json` | **Absents** | REM07/REM22 non exécutables |
| Ressources REM12/REM20/REM21/REM14/REM16 | **Absentes** | scénarios de relecture/rollback non disponibles |
| Certificats Apple/Windows | **Absents** | tests positifs signés du helper et packaging différés |

## 4. Ce qui a été exécuté

- `./scripts/ec-macos-acceptance.sh pre-state` : lecture seule, 11 actions, aucune mutation.
- `./scripts/check-release.sh` : `C_lab` construit et vérifié sans feature de test.
- Aucun `apply`, aucun `record` `PASS`, aucun manifeste généré.

## 5. Prochaines commandes sur les machines de référence

macOS jetable :

```bash
./scripts/ec-macos-acceptance.sh pre-state
AAK_EC_ACCEPTANCE_CONFIRM=I_UNDERSTAND ./scripts/ec-macos-acceptance.sh apply
scripts/ec-qualification.py record macos REM01 PASS reports/qualification/macos/REM01/evidence.json
# ... cinq contrôles par action, puis :
scripts/ec-qualification.py manifest macos
scripts/check-ec-qualification.sh qualification/macos.json
```

Windows 26H2 :

```powershell
.\scripts\ec-windows-pre-state.ps1 -RuleName "<règle REM06>"
# exécuter les cinq contrôles par action, puis enregistrer les preuves
scripts/ec-qualification.py manifest windows
scripts/check-ec-qualification.sh qualification/windows.json
```

REM07/REM22 : provisionner les paquets signés et `ec-packages/catalog.json` sur `Clé A`
selon `EC-PACKAGE-CATALOG.md`, puis qualifier les probes de relecture.

## 6. Décision

E5 reste **bloqué par le matériel et les paquets**, pas par le code. Aucune preuve de
qualification n'est revendiquée. La gate release reste `RELEASE_BLOCKED`.
