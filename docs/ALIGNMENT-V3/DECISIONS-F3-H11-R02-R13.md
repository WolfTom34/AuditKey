# Décisions F3 — H11 / R02 / R13

Statut : **décisions actées**, 13 décembre 2026.
Références : `NETWORK-POLICY-DECISIONS.md`, `ACCEPTANCE-PRODUCTION.md`,
`AAK_G01_Registre_v1.md`.

## H11 — Comptes sans mot de passe

- Périmètre : comptes locaux **interactifs activés** ; hors comptes système, service,
  invité et désactivés.
- « Sans mot de passe » : aucun `ShadowHash` et aucun mécanisme passwordless approuvé
  (`PKINIT`, `SmartCard`, SSO/Kerberos).
- Sources : macOS `dscl` (`UniqueID`, `UserShell`, `AuthenticationAuthority`) et Windows
  `Get-LocalUser` (`Name`, `Enabled`, `PasswordRequired`), **métadonnées seulement, aucun
  hash**.
- Verdict : `NON_CONFORME` si un compte activé est sans mot de passe et sans exception ;
  `UNKNOWN`/`INCERTAIN` si la métadonnée est incomplète.
- Noms en preuve interne, redacted en shareable ; aucune remédiation V1.
- Implémentation : `probe_h11` macOS/Windows, manifeste `IMPLEMENTED_UNTESTED`.

## R02 — Identifiants par défaut

- **Reste hors V1 / `POLICY_UNRESOLVED`** tant qu’une allowlist signée n’existe pas.
- Conditions d’une activation future : registre signé par le responsable sécurité,
  HTTP/HTTPS + SSH, secrets via `SECRET_UI`/`POLICY`, une seule tentative par couple/cible,
  preuve auth + banner/page read-only, LAN isolé, autorisation écrite, opt-in par cible.
- Implémentation V1 : aucune ; le statut reste `UNAVAILABLE:17`.

## R13 — TLS faible ou certificat expiré

- TLS < 1.2 : `NON_CONFORME`.
- Certificat expiré/non encore valide : `NON_CONFORME` seulement si le temps est
  `LocalAnchored` ; sinon `UNKNOWN`/`PARTIAL`.
- Self-signed/hostname mismatch/cipher faible : `INCERTAIN` tant que la politique cipher
  n’est pas définie.
- Services TLS déclarés uniquement, pas de balayage ; handshake borné, sans auth client,
  aucune donnée applicative.
- Implémentation : macOS `openssl s_client -brief`, Windows `SslStream`, manifeste
  `IMPLEMENTED_UNTESTED` macOS/Windows.
