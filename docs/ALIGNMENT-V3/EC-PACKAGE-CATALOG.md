# Catalogue de paquets EC — REM07 / REM22

Statut : contrat P7, 4 décembre 2026.
Portée : installation d’un paquet signé pré-positionné sur la Clé A, sans Internet.

---

## 1. Emplacement

```
<racine de la mission sur Clé A>/
  ec-packages/
    catalog.json
    <fichier paquet 1>
    <fichier paquet 2>
```

Le catalogue est créé lors de la préparation de la mission. Il n’est jamais modifié par
l’application.

---

## 2. Schéma

```json
{
  "packages": [
    {
      "packageRef": "win-update-kb5031234",
      "os": "WINDOWS",
      "arch": "X86_64",
      "kind": "UPDATE",
      "filename": "windows11.0-kb5031234-x64.msu",
      "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
      "version": "10.0.26300.1234",
      "verify": { "kind": "KB_INSTALLED", "value": "KB5031234" }
    },
    {
      "packageRef": "mac-av-contoso",
      "os": "MACOS",
      "arch": "AARCH64",
      "kind": "AV",
      "filename": "contoso-agent.pkg",
      "sha256": "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210",
      "version": "5.2.1",
      "verify": { "kind": "PROCESS_RUNNING", "value": "ContosoAgent" }
    }
  ]
}
```

| Champ | Règle |
|---|---|
| `packageRef` | Identifiant unique, `[A-Za-z0-9._/-]`, ≤ 128, sans `..` ni `/` initial |
| `os` | `WINDOWS` ou `MACOS`, doit correspondre à l’OS cible |
| `arch` | `X86_64` (Windows) ou `AARCH64` (macOS) |
| `kind` | `UPDATE` (REM07) ou `AV` (REM22) |
| `filename` | Nom de fichier simple, sans `/`, `\`, `..` ; ≤ 128 |
| `sha256` | 64 hexadécimaux ; recalculé sur le fichier avant toute proposition |
| `version` | Version attendue après installation, token borné |
| `verify.kind` | Vocabulaire fermé ci-dessous |
| `verify.value` | Valeur du probe, token borné |

---

## 3. Probes de vérification

| OS | `verify.kind` | `verify.value` | Relecture |
|---|---|---|---|
| Windows | `KB_INSTALLED` | `KB5031234` | `Get-HotFix -Id` |
| Windows | `SERVICE_RUNNING` | `ContosoAgent` | `Get-Service` |
| macOS | `PKG_RECEIPT` | `com.contoso.agent` | `pkgutil --pkg-info` |
| macOS | `PROCESS_RUNNING` | `ContosoAgent` | `pgrep -x` |

Aucune commande n’est lue depuis le catalogue. Le probe est un enum, pas un script.

---

## 4. Contrôles avant écriture

1. Le `packageRef` est résolu dans le catalogue de la mission.
2. L’OS, l’architecture et le `kind` doivent correspondre.
3. Le fichier doit être un fichier simple sous `ec-packages/`, taille > 0 et ≤ 2 Gio.
4. Le SHA-256 du fichier est recalculé et comparé à `sha256`.
5. L’adaptateur vérifie la signature du paquet :
   - Windows : `Get-AuthenticodeSignature` doit retourner `Valid` ;
   - macOS : `pkgutil --check-signature` doit réussir.
6. Le SHA-256 est revérifié **immédiatement avant l’installation** (`Get-FileHash` /
   `shasum -a 256`) pour fermer la fenêtre TOCTOU entre proposition et exécution.
7. Le paquet, le chemin, le digest, la version et le probe sont liés à l’approbation à usage
   unique par le digest de cible.

---

## 5. Refus explicites

| Code | Signification |
|---|---|
| `EC_PACKAGE_REF_INVALID` | Référence hors vocabulaire |
| `EC_PACKAGE_CATALOG_ABSENT` | Catalogue absent |
| `EC_PACKAGE_CATALOG_INVALID` | JSON invalide ou > 64 Kio |
| `EC_PACKAGE_NOT_FOUND` | Référence inconnue |
| `EC_PACKAGE_OS_MISMATCH` | OS/architecture incompatibles |
| `EC_PACKAGE_KIND_MISMATCH` | `UPDATE` vs `AV` incompatible |
| `EC_PACKAGE_FILENAME_INVALID` | Nom de fichier non simple |
| `EC_PACKAGE_FILE_ABSENT` | Fichier absent |
| `EC_PACKAGE_FILE_INVALID` | Taille nulle ou > 2 Gio |
| `EC_PACKAGE_DIGEST_INVALID` | SHA-256 mal formé |
| `EC_PACKAGE_DIGEST_MISMATCH` | Fichier altéré |
| `EC_PACKAGE_VERIFY_INVALID` | Probe hors vocabulaire |
| `EC_PACKAGE_VERIFY_MISMATCH` | Probe incompatible avec l’OS |

---

## 6. Redémarrage et rollback

- Aucun redémarrage automatique.
- Windows : un état `RebootPending` produit `VERIFICATION_DEFERRED`, jamais un succès.
- macOS : le probe de receipt/processus est la seule preuve ; aucun redémarrage n’est lancé.
- Windows `.msu` : rollback par `wusa /uninstall /kb:<KB>`.
- Windows `.msi` : rollback par `msiexec /x <paquet>`.
- macOS `.pkg` : **rollback non générique** ; la commande échoue explicitement et l’UI annonce
  qu’un désinstalleur éditeur est requis.

---

## 7. Provisionnement

Le catalogue et les paquets sont préparés hors mission, puis copiés sur la Clé A avant
l’activation. Les paquets doivent être signés par leur éditeur. Aucun téléchargement n’est
effectué pendant la mission.
