# AAK — Addendum au catalogue de commandes : M01 mises à jour

Version : 1.0 — 17 novembre 2026
Statut : complément de travail au corpus ; ne remplace pas `AAK_Catalogue_Commandes_v2.md`.
Référence : OD-16, addendum M01.

## 1. Portée

Ajout des commandes read-only de vérification de disponibilité des mises à jour pour `H04-A`.

Aucune commande d’installation, de redémarrage, de configuration ou de remédiation n’est ajoutée.

## 2. Windows 11 26H2

### Commande

```powershell
powershell.exe -NoProfile -NonInteractive -Command "
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$result = $searcher.Search('IsInstalled=0 and IsHidden=0')
if ($result.ResultCode -ne 2) { exit 2 }
$updates = @($result.Updates | ForEach-Object {
  [pscustomobject]@{
    title = $_.Title
    kb = ($_.KBArticleIDs -join ',')
    severity = $_.MsrcSeverity
    reboot_required = $_.RebootRequired
  }
})
[pscustomobject]@{
  count = $updates.Count
  updates = $updates
} | ConvertTo-Json -Depth 4
"
```

### Sortie normalisée

```json
{
  "source": "WINDOWS_UPDATE_OR_WSUS",
  "count": 0,
  "updates": []
}
```

### Erreurs

- `ResultCode != 2` → `ERROR`.
- source injoignable → `SOURCE_UNREACHABLE`.
- commande impossible → `ERROR`.

## 3. macOS 27.2

### Commande

```bash
LC_ALL=C softwareupdate --list
```

### Sortie normalisée

```json
{
  "source": "APPLE_SOFTWARE_UPDATE",
  "count": 0,
  "updates": []
}
```

### Erreurs

- catalogue injoignable → `SOURCE_UNREACHABLE`.
- commande impossible → `ERROR`.
- sortie non parsable → `ERROR`.

## 4. Budgets

| Élément | Valeur |
|---|---|
| Timeout H04-A | **120 s** |
| Sortie maximale | **1 Mio** |
| Élévation | aucune élévation permanente ; scan standard |
| Redémarrage | interdit |
| Installation | interdite |

Les 5 s / 64 Kio des contrôles locaux ne s’appliquent pas à H04-A.

## 5. Privilèges

- Windows : le scan standard ne doit pas nécessiter d’élévation. Si la politique WSUS l’exige, l’opération est cataloguée et l’élévation est temporaire.
- macOS : `softwareupdate --list` ne doit pas nécessiter `sudo`. Si c’est le cas, l’opération est refusée ou cataloguée explicitement.

## 6. Source et réseau

- Windows : Microsoft Update ou WSUS selon la politique de l’hôte.
- macOS : Apple Software Update ou cache local.
- La source réellement utilisée doit être enregistrée.
- La clé reste hors ligne ; le cœur AAK reste network-denied ; seul H04-A utilise la connexion de l’hôte.

## 7. Preuves

- commande exacte ;
- OS, build et architecture ;
- source ;
- date UTC ;
- résultat ;
- liste des mises à jour ;
- budget consommé ;
- SHA-256 de la sortie normalisée.

## 8. Interdits

- `Install-WindowsUpdate`, `UsoClient StartInstall`, `softwareupdate --install`.
- Redémarrage automatique.
- Conclusion « à jour » ou « conforme » à partir de `NO_UPDATES_FOUND`.
- Accès Internet depuis le cœur AAK.
