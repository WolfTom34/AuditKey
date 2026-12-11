# AAK — Liste de cibles réseau déclarée et confirmée

Version : 1.0 — 19 novembre 2026
Statut : contrat d'entrée validé (OD-25) ; import, persistance, exécution bornée et `R19` complets. Qualification labo à venir.

## 1. Objet

Une cible n'entre dans le périmètre que par un **acte explicite** : import d'une liste déclarée,
ou confirmation d'un voisin observé. Une observation, une annonce mDNS/SSDP ou une réponse ARP ne
crée jamais une inclusion.

## 2. Format TOML

```toml
# AAK — liste de cibles déclarées (D03 → étape 6)
version = 1

[[asset]]
label = "NAS-SYNOLOGY"
ipv4 = "192.168.50.30"
mac = "00:11:32:AA:BB:CC"      # optionnel
ports = [139, 445, 2049]        # optionnel
services = ["smb", "nfs"]       # optionnel, liste fermée
expected_os = "UNKNOWN"         # optionnel : MACOS | WINDOWS | UNKNOWN
```

### Champs

| Champ | Obligatoire | Règle |
|---|---|---|
| `version` | oui | doit valoir `1` |
| `asset[].label` | oui | 1 à 64 caractères, aucun caractère de contrôle |
| `asset[].ipv4` | oui | adresse pointée valide, unique dans le fichier |
| `asset[].mac` | non | `:` ou `-` comme séparateur, 6 octets |
| `asset[].ports` | non | `1..=65535`, doublons supprimés, ordre normalisé |
| `asset[].services` | non | liste fermée (voir §4) |
| `asset[].expected_os` | non | `MACOS`, `WINDOWS` ou `UNKNOWN` |

### Bornes

- 128 actifs maximum ;
- 256 Kio maximum pour le fichier ;
- toute adresse doit appartenir à un CIDR déclaré au D03.

### Refus

Le parseur refuse le fichier entier ou l'entrée fautive, avec un code stable et l'index de
l'actif. Aucune valeur n'est corrigée, complétée ou déduite.

| Code | Cause |
|---|---|
| `TARGET_LIST_INVALID_VERSION` | version absente ou inconnue |
| `TARGET_LIST_EMPTY` | aucun actif |
| `TARGET_LIST_TOO_MANY` | plus de 128 actifs |
| `TARGET_LIST_INVALID_LABEL` | libellé vide, trop long ou avec caractère de contrôle |
| `TARGET_LIST_INVALID_IPV4` | adresse malformée |
| `TARGET_LIST_DUPLICATE_IPV4` | adresse répétée |
| `TARGET_LIST_INVALID_MAC` | MAC malformée |
| `TARGET_LIST_INVALID_PORT` | port hors `1..=65535` |
| `TARGET_LIST_INVALID_EXPECTED_OS` | OS déclaré inconnu |
| `TARGET_LIST_INVALID_SERVICE` | service hors vocabulaire |
| `TARGET_LIST_OUT_OF_SCOPE` | adresse hors des CIDR déclarés |
| `TARGET_LIST_NO_DECLARED_SCOPE` | aucun CIDR déclaré |

## 3. Fusion avec l'observation (implémentée)

| Déclaré | Observé | État `R19` |
|---|---|---|
| oui | oui, MAC identique | `confirmé` |
| oui | oui, MAC différente | `CONFLIT` — résolution explicite obligatoire |
| oui | non observé | `à qualifier` |
| non | oui, confirmé par l'auditeur | `observé confirmé` (ajouté à la liste) |
| non | oui, non confirmé | `à identifier`, jamais inclus |
| tout | tout | `exclu` sur acte explicite ; les preuves sont conservées |

## 4. Ports, services et contrôles

Les ports et services déclarés ne déclenchent aucun balayage : seuls les contrôles du service
déclaré sont exécutés.

| Service | Contrôles | Port |
|---|---|---|
| `smb` | `R01`, `R23` | 445 |
| `ssh` | `R12` | 22 |
| `rdp` | `R04` | 3389 |
| `telnet` | `R05` | 23 |
| `ftp` | `R06` | 21 |
| `vnc` | `R07` | 5900 |
| `rtsp` | `R09` | 554 |
| `nfs` | `R11` | 2049 |
| `printing` | `R10` | 9100 |
| `snmp` | `R08` | 161/UDP |
| `http` | `R15`, `R16` | 80 ou premier port déclaré |
| `https` | `R13`, `R15`, `R16` | 443 ou premier port déclaré |
| `database` | `R03` | 3306/1433/5432/27017/6379/9200 selon `protocol` |

Sans `services`, les contrôles à port catalogue sont exécutés par défaut.

`R03` est **dans la passe** depuis OD-28 v2 : PostgreSQL, MySQL/MariaDB, MSSQL, MongoDB
(`listDatabases`), Redis (`PING`) et Elasticsearch/OpenSearch (`GET /`). Oracle reste
`UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch non déclarés restent
`UNAVAILABLE(PROTOCOL_UNSUPPORTED)`. Aucun HTTP générique n’est substitué à un protocole
de base de données.

## 5. Passe réseau de 10 minutes (OD-26)

- Une passe dure **10 minutes** au plus, mesurées sur l'horloge monotone du processus.
- La coupure intervient **entre deux contrôles** ; le dépassement est borné par un contrôle.
- À l'échéance, l'auditeur choisit explicitement : **poursuivre** une nouvelle passe, ou
  **clôturer avec couverture partielle**.
- Aucun rejeu : un couple `(cible, contrôle)` traité n'est jamais réexécuté.
- Aucune reprise automatique après fermeture de l'application : la passe devient `INTERRUPTED`.
- Une nouvelle passe ne requiert pas une nouvelle approbation du plan ; **ajouter une cible** en
  requiert une.
- La clôture partielle est autorisée et enregistre la réserve `NETWORK_COVERAGE_PARTIAL`.

## 6. Preuves

Chaque contrôle conserve : adresse, port ou protocole, réponse minimale, règle déclenchée,
horodatage, niveau de confiance, limite d'interprétation. Aucun contenu métier, flux ou secret.
