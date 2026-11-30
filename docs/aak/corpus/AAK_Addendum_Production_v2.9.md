# AAK — Addendum de travail production v2.9

Statut : document de travail (ne remplace pas les copies source)
Date : 28 novembre 2026
Référence : `docs/aak/AAK_Decisions_2026-11-05.md` v2.9 et `docs/PRODUCTION-PLAN.md`

## 1. Règle de provenance

Cet addendum précise l'application production des documents du corpus sans modifier les
copies source ni leurs hashes. Les documents `reference-generale-v1-edition-travail.md`,
`AAK_Export_v2.md`, `AAK_Moteur_de_Regles.md`, `AAK_Modele_Donnees_Metier.md`,
`AAK_Architecture_Fonctionnelle.md`, les catalogues et les pseudocodes restent inchangés.
Toute divergence est portée par le registre v2.9 et par ce document.

## 2. Temps et rétention (Q-012, OPEN-RETENTION-12M)

- Modèle retenu : `PLATFORM_ANCHORED_LOCAL_TIME`.
- L'application lit l'UTC local, enregistre `(utc, boot_id, compteur monotone)` et ancre avec
  `K_time` (PR2), puis enveloppe `K_time` sous `K_enc` en PR6.
- `K_time` est un secret de 32 octets dans `aak/time.key` sur `A` (permissions `0600` Unix) ;
  l'ancre `aak/time_anchor.bin` est un HMAC-SHA256 de `(utc, boot_id, compteur)`.
- `TimeConfidence::{LocalAnchored, Unavailable}`. Aucune UTC authentifiée, aucun TPM/Secure
  Enclave ; un saut avant est un risque documenté. Un recul, une ancre altérée ou une ancre
  absente après création de la clé retourne `Unavailable` et bloque `TIME_REQUIRED`.
- PR2 reste `NON_PRODUCTION` pour la release tant que PR6 n'a pas enveloppé `K_time` sous
  `K_enc` ; la release est gatée par PR6.
- La rétention de 12 mois et l'expiration 72 h utilisent `LocalAnchored` ; si `Unavailable`,
  l'opération dépendante est bloquée.
- Pas de legal hold en V1. La purge exige un plan approuvé, un `DeletionRecord` et une
  vérification d'absence. `B` est client-owned et n'est jamais purgée par AAK.

## 3. Export et secret (H-02, Export v2, T1.1)

- Profil d'émission unique : `SECRET-SCRYPT-V1`, secret 32 octets CSPRNG base64url, scrypt
  N=2^18 ; le secret est l'unique clé de déchiffrement ; `recipient_binding = UNBOUND`.
- Aucune émission `PK-X25519-V1` ; la lecture et la validation des exports X25519 historiques
  restent supportées.
- Cycle de vie : 60 s / 600 s / 4200 s / 600 s ; remise séparée, secret jamais sérialisé.
- T1.1 expose `signature`, `trust`, `time`, `freshness`, `disclosure=ENCRYPTED`, `os_build`,
  `encryption_profile=SECRET-SCRYPT-V1` ; le lecteur est une CLI portable macOS + Windows,
  signée, sans réseau ni code auditeur.
- Les champs `recipient_binding`, `os_build`, `encryption_profile` sont ajoutés au schéma
  T1.1 ; toute valeur absente est refusée, jamais déduite.

## 4. Backup B (H-03, OD-12 v2)

- `K_B = Argon2id(passphrase_B, sel B, 64 MiB, t=3, p=1)`.
- `passphrase_B` est distincte de la passphrase de `Clé A` ; la perte est indépendante.
- Le manifeste est signé par la clé organisation. La clé organisation est certifiée par
  l'ancre racine épinglée dans la release (release par organisation ou paquet d'ancre signé) ;
  elle n'est jamais contenue dans B.
- B contient rapport/preuves/clôture, **jamais codes/credentials/secret**, et n'est pas une
  reprise de mission. La restauration est possible sans `Clé A`.
- Point B `DEFERRED`.

## 5. Remédiations et réseau (H-04, H-05)

- `R23` : SMB2 `NEGOTIATE` borné sur TCP/445, dialectes 2.0.2→3.1.1, lecture
  `SecurityMode`/`SigningRequired`, sans authentification ni montage ; SMB1-only →
  `UNAVAILABLE(SMB1_ONLY)`.
- `R03` : handshake pré-auth PostgreSQL (`SSLRequest`, `INCERTAIN`), MySQL/MariaDB
  (greeting), MSSQL (PRELOGIN). Oracle `UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch
  `UNAVAILABLE(PROTOCOL_UNSUPPORTED)` ; service inconnu
  `UNAVAILABLE(R03_DB_PROTOCOL_UNSPECIFIED)`, jamais HTTP.
- `R20` : probe actif séparé, `NetworkProbeApproval` à usage unique.
- EC macOS : `REM01/REM04/REM05` supportées après acceptance ; `REM02/REM03/REM06`
  best-effort/refus motivé si le mécanisme n'est pas vérifiable. Toutes les EC ont un statut,
  aucune n'est déclarée disponible sans preuve.

## 6. Builds et acceptance (H-12)

- Références exactes : macOS 27.2.1 `26B131` ; Windows 11 26H2 `26300.9974`.
- Catalogue : dernier patch disponible à l'acceptance, enregistré dans la preuve ; un build
  hors matrice est `UNSUPPORTED_BUILD`.
- macOS 27.2/26/15 et Windows 25H2/24H2/23H2 sont best-effort, non qualifiants.
- Windows 26H2 reste `TQ`/`BLOCKED` jusqu'à vérification ; jamais converti en `S`.
- Coverage 70 % : `B` avec conclusion bornée compte comme couvert (pas conforme) ; `PU`,
  `SND`, `DECLARED`, `R` et `B` sans conclusion restent au dénominateur ; `N/A` et
  `H23`/`R17` sortent du dénominateur. Voir `docs/ACCEPTANCE-PRODUCTION.md`.

## 7. G-08

G-08 est retiré. Les campagnes historiques sont remplacées par les critères de
`docs/ACCEPTANCE-PRODUCTION.md` ; `docs/QUALIFICATION-STATUS.md` est supprimé. Aucune
référence G-08 n'est une gate active.

## 8. Multi-missions et suppression (PR3)

- Layout `A` v2 : `aak/volume.json`, `aak/index.json`, `aak/missions/<audit>/`,
  `aak/legacy/`.
- La migration v1→v2 est idempotente : les fichiers plats identifiables par le snapshot sont
  déplacés dans la mission ; les fichiers non classifiables restent dans `legacy/`.
- `archive` conserve les données ; `purge` exige Directeur + temps `LocalAnchored` + plan
  approuvé, supprime uniquement le répertoire de la mission, vérifie l'absence et écrit un
  `DeletionRecord` hors de ce répertoire.
- Rétention : 12 mois calendaires, base `LAST_ACTIVITY` en PR3 ; la base `VALIDATED_AT` sera
  branchée avec la clôture validée.
- Pas de legal hold en V1 ; `B` client-owned n'est jamais purgée par AAK.

## 9. Réseau R01–R24 (PR4)

- `R01`/`R23` : SMB2 `NEGOTIATE` borné, `SESSION_SETUP` anonyme et `TREE_CONNECT IPC$` pour
  `R01`, lecture de `SecurityMode` pour `R23` ; SMB1-only refusé. Un refus protocolaire est
  prouvé ; un échange incomplet reste `PARTIAL`, jamais une conformité.
- `R03` : PostgreSQL `SSLRequest`, MySQL greeting, MSSQL `PRELOGIN` ; `database_protocol`
  obligatoire (`postgres`, `mysql`, `mssql`) ; Oracle `UNAVAILABLE(DEFERRED)` ;
  MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)`.
- `R20` : LLMNR + NBT-NS + mDNS à nom aléatoire sous approbation séparée par cible, câblée
  dans l'UI et le backend.
- `R24` : Wi-Fi macOS/Windows en lecture seule, une fois sur le poste hôte (`PC-01`) avec
  l'interface réelle macOS ; jamais généralisé à tout le Wi-Fi.
- `R18`/`R19` restent hors couverture hôte ; la couverture réseau est séparée.

## 10. Remédiations EC (PR5)

- H-05 A : macOS `REM01` (`socketfilterfw`), `REM04` (`sysadminctl -guestAccount`), `REM05`
  (`launchctl` partage d'écran) avec lecture bornée, commande fixe, relecture indépendante et
  élévation ponctuelle. `REM02`/`REM03`/`REM06` macOS sont refusés
  (`EC_MACOS_NOT_VERIFIABLE`) ; aucune commande Windows n'est transposée.
- Windows : les plans `REM01`/`REM02`/`REM04`/`REM06` restent disponibles en laboratoire ;
  `REM03`/`REM05` restent `SPECIFIED_NOT_DELIVERED` (AM) jusqu'à fermeture de leurs backends.
- Le profil réel reste refusé par défaut ; `LabUnqualified` est limité à `TEST` et ne vaut
  jamais qualification.

## 11. Protection logicielle `Clé A` (PR6, socle)

- `KEK = Argon2id(passphrase, sel 16 o, 64 MiB, t=3, p=1)` ; `MK` aléatoire 32 o enveloppée
  par XChaCha20-Poly1305 ; l'en-tête (coûts, `audit_id`, `key_a_id`, sel, nonce) est l'AAD.
- HKDF-SHA256 : `K_mac`, `K_enc`, `K_sign`, `K_export`, avec domaines distincts.
- `K_time` scellée sous `K_enc` (`aak/time_key.sealed`) ; migration de `aak/time.key` avec
  suppression de la clé en clair après readback.
- Credentials v2 HMAC-SHA256(`K_mac`) ; v1 accepté une fois puis migré ; mauvaise clé refusée.
- La graine d'export 32 o est scellée sous `K_export` ; la remise et la signature restent PR7.
- Session PR6.1 : `submit_key_passphrase` (slab dédié), initialisation par `create_mission`,
  déverrouillage par `open_mission` avant construction de l'orchestrateur ; aucune mission de
  production n'est créée ou ouverte sans enveloppe déverrouillée. Minimum 16 octets +
  `CODE_STRENGTH_V1`.
- Migration PR6.2 : credentials v1 migrés à l'ouverture ; enveloppe absente avec record v2 ou
  `time_key.sealed` refusée.
- Release PR8 : gate `check-production.sh --release` fail-closed sur SBOM, acceptances
  macOS/Windows, certificats et preuve CI.
- Qualification EC : `AAK_EC_QUALIFICATION_FILE` requis pour `ProductionQualified` ; sans
  preuve, tous les adaptateurs réels restent refusés. Aucune capacité n'est déclarée qualifiée.

## 12. Petit LAN OD-4 minimal (PR8)

- Le laboratoire OD-4 complet est retiré ; `od4-lab-minimal.toml` décrit un switch isolé sans
  WAN, le Mac de référence, une machine Windows 26H2 x64 et un hôte Linux
  Samba/PostgreSQL/MySQL/responders. Une imprimante réseau est optionnelle.
- La couverture réseau est `BEST_EFFORT` avec réserves explicites : NAS Synology, quatre
  imprimantes, Wi-Fi d'infrastructure et actifs inconnus ne sont pas revendiqués.
- Aucun seuil 70 % réseau ; le seuil hôte reste inchangé. Les refus et inconnus restent
  visibles, jamais convertis en conformité.

## 13. Export production et Backup B v2 (socle PR7)

- `SECRET-SCRYPT-V1` est le profil d'émission : scrypt `N=2^18`, `recipient_binding=UNBOUND`,
  `os_build` explicite, signature organisation et ancre T3. X25519 reste lisible pour
  l'historique mais n'est plus émis.
- Le lecteur `aak-verify` est portable macOS/Windows, sans réseau et sans `Clé A` ; la
  passphrase est lue dans une variable d'environnement.
- `Backup B` v2 : `K_B = Argon2id(passphrase_B, sel, 64 MiB, t=3, p=1)` et
  XChaCha20-Poly1305 ; manifeste signé, ancre vérifiée hors B, aucun code/credential/secret.
- `stage8_publish` vérifie le contenu avant masquage, puis `content-proof.json` permet la
  vérification d'enveloppe après masquage. `PUBLISHED_VERIFIED` exige les deux preuves.
- `stage8_backup_and_close` accepte une passphrase `Backup B` dédiée et écrit le paquet v2
  chiffré/signé. La clé organisation est dérivée de `K_export` (`ORGANIZATION_SOFTWARE`),
  l'ancre publique est `trust-anchor.json` et l'UI propose la passphrase v2.
- PR7.4 : runbook d'acceptance, pin d'ancre de release, contrôle du build Windows exact et
  test anti-auto-ancre T1.1. L'acceptance réelle macOS/Windows et les certificats restent PR8.

## 14. Release engineering (PR8, socle)

- `build-release.sh` produit les binaires release, `manifest.json` et `SHA256SUMS`.
- `generate-sbom.sh` produit les SBOM CycloneDX et leurs hashes.
- `verify-signatures.sh` vérifie codesign/spctl ou signtool et refuse un binaire non signé.
- `check-production.sh --release` est fail-closed sur SBOM, manifest release, acceptances
  macOS/Windows, certificats, preuve de signature et preuve CI.
- `pin-release-anchor.sh` distribue l'ancre publique ; le lecteur T1.1 exige `--anchor`.
- Les preuves réelles macOS/Windows et les certificats restent externes.
