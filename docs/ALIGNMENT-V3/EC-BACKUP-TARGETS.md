# Catalogue des cibles de sauvegarde — REM21

Statut : contrat final, 6 décembre 2026.
Portée : résolution d’une cible Time Machine approuvée pour REM21 sur macOS.

---

## 1. Emplacement

```
<racine de la mission sur Clé A>/
  ec-backup-targets.json
```

Le catalogue est préparé hors mission et n’est jamais modifié par l’application.

---

## 2. Schéma

```json
{
  "targets": [
    {
      "targetRef": "sauvegarde-aak",
      "os": "MACOS",
      "path": "/Volumes/AAK-BACKUP"
    }
  ]
}
```

| Champ | Règle |
|---|---|
| `targetRef` | Identifiant unique, `[A-Za-z0-9._/-]`, ≤ 128, sans `..` ni `/` initial |
| `os` | `MACOS` (REM21 Windows est `UNAVAILABLE:7`) |
| `path` | Répertoire existant sous `/Volumes/`, sans `..` ni métacaractère |

Le chemin est résolu par l’orchestrateur à partir du `targetRef`. L’UI ne fournit **jamais** de
chemin libre : elle envoie uniquement la référence catalogue.

---

## 3. Contrôles

1. Le `targetRef` est résolu dans le catalogue de la mission.
2. L’OS doit être `MACOS`.
3. Le chemin doit commencer par `/Volumes/`, être un répertoire existant et ne contenir ni `..`
   ni caractère de shell.
4. Le chemin résolu est lié à l’approbation par le digest de cible.
5. L’adaptateur revalide le préfixe `/Volumes/` avant `tmutil setdestination`.

---

## 4. Refus explicites

| Code | Signification |
|---|---|
| `EC_BACKUP_REF_INVALID` | Référence hors vocabulaire |
| `EC_BACKUP_CATALOG_ABSENT` | Catalogue absent |
| `EC_BACKUP_CATALOG_INVALID` | JSON invalide ou > 64 Kio |
| `EC_BACKUP_NOT_FOUND` | Référence inconnue |
| `EC_BACKUP_OS_MISMATCH` | Cible non macOS |
| `EC_BACKUP_PATH_INVALID` | Chemin hors `/Volumes/` ou non répertoire |
| `EC_BACKUP_PATH_ABSENT` | Volume non monté |

---

## 5. Limites

- La cible doit être un volume monté au moment de la proposition et de l’exécution.
- Le test de restauration reste **AM** (REM25) ; REM21 ne fait que configurer la destination et
  vérifier sa présence dans `tmutil destinationinfo`.
- Sous Windows 11 client, aucun backend natif : REM21 est `UNAVAILABLE:7` et le repli est AM.
