# AAK — Protocole de vérification Windows 11 26H2

Version : 1.0 — 16 novembre 2026
Machine : Dell Pro Tower QCT1250, Intel Core i5, 32 Go DDR5, 512 Go NVMe.
Cible : Windows 11 26H2 Pro x64 build **26300.9974**.
Statut initial : `NOT_VERIFIED`.

## 1. Préconditions

- Machine dédiée, autorisation labo `AAK-LAB-AUTH-2026-11-16`.
- Windows 11 Pro **25H2** d'usine, activé.
- Image d'usine ou support de récupération créé avant modification.
- TPM 2.0 et Secure Boot disponibles.
- Aucun secret, code ou donnée de mission dans les preuves.

## 2. Relevé avant upgrade

Exécuter et archiver :

```powershell
winver
Get-ComputerInfo | Select-Object WindowsProductName, WindowsVersion, OsBuildNumber, OsArchitecture
Get-CimInstance Win32_Processor | Select-Object Name, NumberOfCores, NumberOfLogicalProcessors
Get-CimInstance Win32_ComputerSystem | Select-Object Manufacturer, Model, TotalPhysicalMemory
Get-Tpm | Select-Object TpmPresent, TpmReady, TpmEnabled, TpmActivated
Confirm-SecureBootUEFI
Get-BitLockerVolume | Select-Object MountPoint, VolumeStatus, ProtectionStatus
```

Consigner le modèle CPU exact, la build d'usine et l'état TPM/Secure Boot.

## 3. Installation de 26H2

1. Mettre à jour vers Windows 11 26H2 via Windows Update ou média officiel.
2. Vérifier la build **26300.9974**.
3. Redémarrer deux fois.
4. Ne pas installer d'outil non nécessaire avant les contrôles.

## 4. Contrôles après upgrade

```powershell
winver
Get-ComputerInfo | Select-Object WindowsProductName, WindowsVersion, OsBuildNumber
Get-PnpDevice -Status Error
Get-Tpm | Select-Object TpmPresent, TpmReady, TpmEnabled, TpmActivated
Confirm-SecureBootUEFI
Get-WinEvent -LogName System -MaxEvents 100 | Where-Object LevelDisplayName -in @('Error','Critical')
```

Vérifier :

- démarrage stable ;
- aucun pilote en erreur bloquant ;
- TPM 2.0 prêt ;
- Secure Boot actif ;
- pas d'erreur critique répétée.

## 5. Contrôle AAK

1. Lancer les collecteurs `H01`–`H26` en mode `TEST`.
2. Vérifier les statuts, qualités et preuves.
3. Relever les réserves explicites (`H02`, `H03`, `H09`, `H11`, `H20`, `H23`).
4. Vérifier qu'aucun secret n'apparaît dans les preuves.
5. Exécuter un parcours 3 → 8 ou le test de fumée AAK prévu.

## 6. Preuves à archiver

| Élément | Contenu |
|---|---|
| `01-avant-upgrade.txt` | versions, CPU, TPM, Secure Boot, BitLocker |
| `02-upgrade-26h2.txt` | build obtenue, journal de mise à jour |
| `03-apres-upgrade.txt` | versions, pilotes en erreur, TPM, Secure Boot, événements |
| `04-aak-collecte.json` | résultats AAK, statuts et réserves |
| `05-verdict.md` | `VERIFIED_BY_AAK_TEST`, `FAILED`, `BLOCKED` ou `NEEDS_DRIVER` |

Chaque fichier reçoit un SHA-256.

## 7. Verdict

- **`VERIFIED_BY_AAK_TEST`** : 26H2 démarre, pilotes critiques OK, TPM/Secure Boot OK, collecte AAK reproductible.
- **`NEEDS_DRIVER`** : 26H2 démarre mais un pilote nécessaire manque ; documenter le pilote et le contournement, sans qualifier.
- **`FAILED`** : 26H2 ne démarre pas ou casse une fonction critique ; restaurer l'image d'usine.
- **`BLOCKED`** : précondition manquante.

## 8. Interdits

- Déclarer `VERIFIED` sans preuve sur la build 26300.9974.
- Utiliser une VM ou une autre machine pour le verdict.
- Modifier les règles, seuils ou périmètre pour faire passer le test.
- Conserver des secrets ou données de mission dans les preuves.
