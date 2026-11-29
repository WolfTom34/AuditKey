# AAK — Entrées requises pour la V1 complète

Version : 1.0 — 15 novembre 2026
Statut : pack de collecte ; aucun test V1 complète exécuté.

## 1. Principe

La V1 complète ne démarre pas sur des valeurs supposées. Chaque entrée ci-dessous doit être fournie dans `inputs/v1-complete/`, datée, versionnée et rattachée à une preuve. Un fichier absent ou incomplet produit `BLOCKED`, jamais un succès implicite.

Aucun secret, mot de passe ou clé privée ne doit figurer dans ces fichiers. Les credentials sont référencés par un identifiant de coffre ou un chemin de labouratoire, jamais recopiés.

## 2. `od3-builds.toml`

```toml
[macos]
version = "15.x.y"
build = "24x..."
model = "Mac..."
arch = "aarch64"
source_ref = "..."

[windows]
version = "11 26H2 Pro x64"
build = "26H2...."
model_or_vm = "..."
arch = "x86_64"
source_ref = "..."
```

Champs obligatoires : version, build, modèle/VM, architecture, référence de preuve. Les valeurs 25H2/23H2 sont refusées comme référence de qualification.

## 3. `od4-lab-minimal.toml`

```toml
lab_id = "..."
isolated = true
internet_access = false
subnets = ["192.0.2.0/24"]
gateway = "192.0.2.1"
dhcp = "static|dhcp"
assets = ["..."]
credentials_ref = "vault://..."
elevation_model = "..."
snapshot_rollback = true
evidence_path = "reports/v1/complete/g08/network"
```

Champs obligatoires : isolation, absence d’Internet, sous-réseaux privés autorisés, passation des credentials par référence, modèle d’élévation, snapshots/rollback.

## 4. `od2-support.toml`

```toml
[policy]
cve = "OUT_OF_SCOPE_PRODUCT"
support_source = "BUILT_IN_MINIMAL_TABLE"
lifecycle_finding = "SUPPORT_ENDED_NO_UPGRADE_PATH"
lifecycle_priority = "P1"
status = "READY_FOR_V1"

[windows]
"11 26H2" = "2028-10-10T13:59:59Z"
"11 25H2" = "2027-10-13T13:59:59Z"

[macos]
"27.2" = "ACTIVE_SECURITY_UPDATES"
```

Politique fixée le 17 novembre 2026 :

- CVE **hors produit**, jamais implémentées (OD-17) ; H23/R-17 `OUT_OF_SCOPE_PRODUCT` ;
- H02 utilise une table minimale Windows/macOS ;
- macOS sans date EOL inventée : `ACTIVE_SECURITY_UPDATES` ;
- H04-A vérifie la disponibilité des mises à jour ;
- `SUPPORT_ENDED_NO_UPGRADE_PATH` est un constat de cycle de vie P1, pas une CVE ;
- aucune installation automatique.

## 5. `od1-key-profile.toml`

```toml
profile = "SOFTWARE_KEYSTORE_ONLY" # ou SECURE_ELEMENT
hardware_ref = "..."
attestation_ref = "..."
non_exportability_proof = "..."
```

Pour `SOFTWARE_KEYSTORE_ONLY`, `hardware_ref` et `attestation_ref` restent vides et aucune attestation n’est revendiquée. Pour `SECURE_ELEMENT`, les trois références sont obligatoires.

## 6. `od8-ai.toml` — optionnel

```toml
in_scope = false
model = "..."
license = "..."
sha256 = "..."
packaging = "..."
```

Si `in_scope = false`, Alfred reste déterministe et AL-3/AL-4 sont hors périmètre.

## 7. `retention.toml`

```toml
months = 12
start_event = "FINAL_VALIDATION"
deletion_authorized_by = "..."
deletion_mode = "SIMULATED" # ou REAL
```

La valeur 12 est la règle existante. Toute autre valeur exige une décision explicite.

## 8. Vérification

```bash
./scripts/check-v1-complete-inputs.sh
```

Le script ne lit jamais de secret : il vérifie la présence des fichiers et des clés obligatoires, puis affiche `READY` ou la liste des blocages.

## 9. Ce que ce pack ne fait pas

- Il ne choisit pas les builds, la topologie, les tables EOL/CVE ni le profil matériel.
- Il ne qualifie aucun OS.
- Il ne remplace pas les campagnes F1/G-08.
- Il ne prononce aucune réception.
