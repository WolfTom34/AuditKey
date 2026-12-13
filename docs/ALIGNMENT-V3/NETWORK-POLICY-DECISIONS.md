# Décisions de politique réseau et collecte — Lot 4

Statut : **appliqué**, 11 décembre 2026.
Références : G-01, OD-27/OD-28 v2, `ACCEPTANCE-PRODUCTION.md` §3, retour partenaire.

## 1. R02 — identifiants par défaut

`UNAVAILABLE(POLICY_UNRESOLVED)` : aucun couple fabricant/modèle autorisé n’est livré, aucune
source de credentials n’est approuvée. Aucun essai n’est effectué. Ce contrôle reste au
dénominateur et ne compte jamais comme couvert.

## 2. R06 / R07 — FTP anonyme et VNC non protégé

- `R06` exécute `USER anonymous`, puis `PASS anonymous@` seulement si le serveur demande un
  mot de passe. Aucun listage, transfert ou écriture.
- `R07` négocie RFB 3.8 et vérifie la présence du type de sécurité `None` (`1`). Aucune
  session graphique n’est ouverte.
- Statut : `IMPLEMENTED_UNTESTED` jusqu’à acceptance.

## 3. R08 — SNMP et service `snmp`

- `R08` est **SNMPv1 GetRequest UDP/161**, communauté `public`, OID `sysDescr.0`.
- Le service déclaré `snmp` active uniquement `R08` sur UDP/161.
- Le service `ssh` n’active plus que `R12` ; il n’active jamais `R08`.
- Toute réponse BER valide à cette requête exacte est une exposition ; aucun parcours MIB,
  aucune écriture.

## 4. R11 / R12 / R13 sous Windows

- `R11` (NFS) reste `UNAVAILABLE(28)` : `showmount` est absent du Windows de référence.
- `R13` (TLS) dispose désormais d'une sonde native Windows `SslStream` (sans `openssl`) :
  `IMPLEMENTED_UNTESTED`, `TQ`. La règle F3 est définie au § 9.
- `R12` est limité au banner SSH. SSHv2 seul ne prouve pas une mauvaise configuration :
  `IMPLEMENTED_UNTESTED` + `PARTIAL`, jamais un verdict favorable inventé.

## 5. R24 — Wi-Fi

- macOS : `system_profiler SPAirPortDataType`, qui expose le type de sécurité.
- Windows : `netsh wlan show interfaces`, qui expose `Authentication`.
- Le SSID seul n’est plus considéré comme une observation de chiffrement.

## 6. R03 — six protocoles (OD-28 v2)

PostgreSQL, MySQL/MariaDB, MSSQL, MongoDB (`listDatabases`), Redis (`PING`) et
Elasticsearch/OpenSearch (`GET /`). Oracle reste `UNAVAILABLE(DEFERRED)`. Aucun HTTP
générique n’est substitué à un protocole de base de données.

## 7. R01 — profondeur SRVSVC

H-14 est ratifié : `NEGOTIATE`, `SESSION_SETUP` anonyme et `TREE_CONNECT IPC$` d’abord.
SRVSVC reste hors de cette tranche ; aucune revendication d’énumération de partages.

## 8. Élévation en lecture seule

Décision : la collecte reste **non élevée par défaut**. L’opérateur peut relancer
l’application avec les droits administrateur lorsque la politique locale l’autorise ; la
projection expose `elevated` et l’UI avertit que les contrôles concernés resteront
`UNAVAILABLE`/`PARTIAL`. Aucun processus privilégié permanent n’est maintenu et aucun UAC
par contrôle n’est déclenché. L’élévation est donc un choix d’exécution visible, pas une
autorisation implicite.

## 9. Décisions F3 (13 décembre 2026)

### H11 — comptes sans mot de passe

- Périmètre : comptes locaux **interactifs activés** ; hors système, service, invité et
  désactivés.
- « Sans mot de passe » : aucun `ShadowHash` et aucun mécanisme passwordless approuvé
  (`PKINIT`, `SmartCard`, SSO/Kerberos).
- Sources : macOS `dscl` (`UniqueID`, `UserShell`, `AuthenticationAuthority`) et Windows
  `Get-LocalUser` (`Name`, `Enabled`, `PasswordRequired`), **métadonnées seules, aucun hash**.
- Verdict : `NON_CONFORME` si un compte activé est sans mot de passe et sans exception ;
  `UNKNOWN`/`INCERTAIN` si la métadonnée est incomplète.
- Noms en preuve interne, redacted shareable ; aucune remédiation V1.

### R02 — identifiants par défaut

- **Reste hors V1 / `POLICY_UNRESOLVED`** tant qu’une allowlist signée n’existe pas.
- Conditions d’une activation future : registre signé par le responsable sécurité,
  HTTP/HTTPS + SSH, secrets via `SECRET_UI`/`POLICY`, une seule tentative par couple/cible,
  preuve auth + banner/page read-only, LAN isolé, autorisation écrite, opt-in par cible.

### R13 — TLS

- TLS < 1.2 : `NON_CONFORME`.
- Certificat expiré/non encore valide : `NON_CONFORME` seulement si le temps est
  `LocalAnchored` ; sinon `UNKNOWN`/`PARTIAL`.
- Self-signed/hostname mismatch/cipher faible : `INCERTAIN` tant que la politique cipher
  n’est pas définie.
- Services TLS déclarés uniquement, pas de balayage ; handshake borné, sans auth client,
  aucune donnée applicative.

## 10. Décisions encore ouvertes

- `R02` : activation future conditionnée à l’allowlist signée ci-dessus.
- `SRVSVC`/R01 : hors tranche H-14, à planifier après la session/tree.
