# AAK — Périmètre de production (PR0)

Statut : `Validated` (cadre PR0)
Date : 28 novembre 2026
Sources : `docs/PRODUCTION-PLAN.md`, `docs/DECISIONS.md`, `docs/aak/AAK_Decisions_2026-11-05.md` (v2.9), `docs/ACCEPTANCE-PRODUCTION.md`

> **Addendum D20 (10 décembre 2026)** : pour R6, le périmètre inclut les 16 écrans, la 5e
> phase et la licence 365 j. Les non-goals « étape 9 » et « licence post-pilote » sont
> remplacés pour R6 par `DECISIONS-D20-D28.md`. Les autres non-goals restent inchangés.

## 1. Objet

Ce document fixe le périmètre de la production AAK, les statuts autorisés, les builds de
référence et les non-goals. Il remplace G-08 et l'ancien statut de qualification comme source
de vérité pour l'acceptance.

## 2. Périmètre OS et builds

| Famille | Build | Statut |
|---|---|---|
| macOS 27.2.1 | `26B131` | Référence, acceptance complète |
| macOS 27.2 / 26 / 15 | dernier patch à l'acceptance | Catalogue, best-effort, non qualifiante |
| Windows 11 26H2 | `26300.9974` | Cible d'acceptance, `TQ` (bloquée tant que non vérifiée) |
| Windows 11 25H2 / 24H2 / 23H2 | dernier patch à l'acceptance | Catalogue, best-effort, non qualifiante |

Un build hors matrice est `UNSUPPORTED_BUILD` avec motif. Les builds de référence sont figés
dans `inputs/v1-complete/od3-builds.toml` ; les builds du catalogue sont enregistrés à
l'acceptance (dernier patch disponible), jamais figés à l'avance.

## 3. Statuts autorisés

| Statut | Sens |
|---|---|
| `S` | Production supporté après acceptance. |
| `B` | Best-effort ; couvert si une conclusion bornée est produite (conforme ou défavorable), jamais conforme par défaut. |
| `R` | Refusé avec motif. |
| `TQ` | À qualifier, non couvert avant preuve. |
| `TQ→S` | À qualifier, cible `S` après acceptance. |
| `PU` | `POLICY_UNRESOLVED` visible. |
| `SND` | Spécifié non livré. |
| `DECLARED` | Déclaration attribuée sans verdict, collecte/UI livrées ; non couverte. |
| `N/A` | Non applicable avec motif. |

`PU`, `SND`, `DECLARED`, `R` et `B` sans conclusion restent au dénominateur et ne sont jamais
couverts. `N/A` et les exclusions explicites (`H23`, `R17`) sortent du dénominateur.

## 4. Décisions structurantes

| Sujet | Décision |
|---|---|
| H-01 — temps | `PLATFORM_ANCHORED_LOCAL_TIME`, clé `K_time` dédiée en PR2, permissions restrictives, PR2 `NON_PRODUCTION` pour l'horodatage critique, enveloppe `K_enc` en PR6, anti-rollback. |
| H-02 — secret export | `SECRET-SCRYPT-V1` en émission uniquement ; X25519 historique en lecture ; `UNBOUND`. |
| H-03 — Backup B | `Argon2id(passphrase_B, sel B)`, manifeste signé, clé organisation certifiée par l'ancre racine (release par organisation ou paquet d'ancre signé), restauration sans `Clé A`, aucun code/credential/secret. |
| H-04 — réseau | `R23` = `NEGOTIATE` seul ; `R03` = PostgreSQL/MySQL/MSSQL ; Oracle `UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)`. |
| H-05 — EC macOS | `REM01/04/05` supportées ; `REM02/03/06` best-effort/refus motivé. |
| H-07 — legal hold | Pas de legal hold en V1 ; purge sur plan approuvé + `DeletionRecord` ; limitation signée. |
| H-08 — réseau Windows | VM CI hors LAN + machine réelle/VM bridgée sur VLAN isolé (R01–R19/R23/R24) + VLAN R20 ou réserve signée + machine réelle jetable EC. |
| H-09 — ancre | Racine épinglée + rotation/révocation signées par autorité distincte. |
| H-12 — builds | Références exactes figées en PR0 ; catalogue enregistré à l'acceptance. |
| H-13 — EC | Machine réelle jetable, snapshot/rollback, compte test. |
| H-15 — rétention B | Rétention/purge sur `A` seulement ; `B` client-owned. |
| EP-1–EP-5 | Protection logicielle `Clé A`, implémentation PR6/PR7, validation PR8. |
| T1.1 | CLI portable minimale macOS + Windows, signée, incluse dans l'acceptance. |
| Release | macOS **et** Windows requis ; pas de release macOS-only. Certificats Apple/Windows externes ; SBOM CycloneDX. |

Les hypothèses H-06, H-10, H-11 et H-14 sont ratifiées dans `docs/DECISIONS.md`.

## 5. Hôte H01–H26

Statuts issus du manifeste de capacités (PR0) :

- `IMPLEMENTED_UNTESTED` : H01, H02, H04–H14, H16–H18, H22, H24, H25 (macOS) ; H01–H14, H16–H22, H24, H25 (Windows).
- `SPECIFIED` : aucun.
- `UNAVAILABLE` : H03 (macOS), H20 (macOS), H23 (macOS et Windows).
- `NOT_APPLICABLE_WITH_REASON` : H15, H19, H21 (macOS).
- `DECLARED` : H26 (macOS et Windows) — déclaration attribuée sans verdict, collecte/UI livrées.

Synthèse des 158 entrées après F3 : **138 `IMPLEMENTED_UNTESTED`**, 14 `UNAVAILABLE`,
0 `SPECIFIED`, 4 `NOT_APPLICABLE_WITH_REASON`, 2 `DECLARED`, 0 `SIMULATED` ; aucune
`TESTED_ON_IDENTIFIED_CONFIG`.

H23 est hors produit et `R17` hors produit ; ils sortent du dénominateur. H15/H19/H21
sortent du dénominateur macOS. H03/H09/H20/H26 restent au dénominateur, jamais au
numérateur ; H11 est un candidat `TQ→S` metadata-only.

## 6. Réseau et remédiations

- `R01`–`R24` intégrés, avec `R03`, `R23`, `R20` séparé ; `R17` hors produit.
- `R01` est `IMPLEMENTED_UNTESTED` sur macOS **et** Windows ; la qualification reste `TQ`.
- `R13` est `IMPLEMENTED_UNTESTED` sur macOS et Windows ; la règle F3 est
  TLS < 1.2 = non conforme, certificat expiré + temps `LocalAnchored` = non conforme,
  self-signed/hostname mismatch/cipher faible = incertain.
- `NET00/NET01` utilise `RealNetworkAdapter` en production ; le manifeste le porte en
  `IMPLEMENTED_UNTESTED`, plus en `SIMULATED`.
- `R20` : probe actif séparé, `NetworkProbeApproval` à usage unique.
- EC : `REM01`–`REM06` statuées macOS et Windows ; `SUCCESS_VERIFIED` exige la relecture de la
  condition, pas le seul code retour.
- Aucune observation réseau ou annonce de service ne crée une inclusion automatique.

## 7. Manifeste de capacités

`capabilities/v1/manifest.json` porte les métadonnées de builds, familles, refus et
politique de qualification ; le `manifestVersion` courant est **7** et le `schemaVersion`
runtime reste `1`. Les 158 entrées sont maintenues ; les corrections F1/F2 du 12 décembre
2026 alignent R01 Windows, NET00/NET01 et H09 macOS sur le code réel.

## 8. Non-goals

- Étape 9, cloud, télémétrie, auto-update silencieux.
- IA locale/LLM, base CVE/matching.
- Secure element, attestation TPM revendiquée, signature matérielle.
- Oracle `R03`, BYOD, Linux, mobile, multi-utilisateur concurrent.
- `PK-X25519-V1` en émission et export lié à une clé destinataire.
- Effacement absolu / garantie physique.
- « Tous les builds passent tous les contrôles » : la production est une matrice de builds et
  de statuts, pas une promesse universelle.

## 9. Temps plateforme (PR2)

`PLATFORM_ANCHORED_LOCAL_TIME` est implémenté avec une clé `K_time` dédiée :

- `K_time` : 32 octets CSPRNG, fichier `aak/time.key` sur `A`, permissions `0600` (Unix).
- Ancre : `aak/time_anchor.bin`, HMAC-SHA256 avec `K_time` sur `(utc, boot_id, counter)`.
- Une ancre absente après création de la clé, altérée, ou un UTC en recul retourne
  `TimeConfidence::Unavailable` ; l'opération `TIME_REQUIRED` est refusée.
- La clé et l'ancre restent sur `A`, aucune copie hôte. PR2 ne chiffre pas encore `K_time` :
  la release production reste gatée par PR6, qui l'enveloppe sous `K_enc`.

| Opération | Exigence |
|---|---|
| Activation / D01–D07 | `TIME_REQUIRED` (`LocalAnchored`) |
| Expiration auditeur 72 h | `TIME_REQUIRED` |
| Rétention 12 mois | `TIME_REQUIRED` |
| Horodatage de preuve / clôture | `TIME_REQUIRED` |
| Verrou d'inactivité 10 min | `MONOTONIC_ONLY` |
| Secret d'export 60 s | `MONOTONIC_ONLY` |
| Export/fraîcheur T1.1 | `TIME_REQUIRED` |

Une source `Unavailable` ne vaut ni succès ni absence d'effet : les opérations `TIME_REQUIRED`
sont bloquées et l'UI affiche la source/qualité. Un saut avant de l'UTC local est un risque
documenté ; l'anti-rollback refuse un recul.

## 10. Layout A v2 et multi-missions (PR3)

- `aak/volume.json` : métadonnées du volume.
- `aak/index.json` : registre des missions.
- `aak/missions/<audit-hex>/` : stockage, snapshots, preuves et exports de la mission.
- `aak/legacy/` : fichiers plats non classifiables, conservés sans perte.
- Migration v1→v2 idempotente : snapshots/commits/journaux plats déplacés dans la mission
  identifiée par le snapshot ; un fichier inclassable va dans `legacy/`, jamais supprimé.
- Une mission active à la fois ; plusieurs missions sont conservées séquentiellement.
- `archive` ne supprime rien ; `purge` exige Directeur + temps `LocalAnchored` + plan approuvé,
  supprime uniquement `aak/missions/<audit>/`, vérifie l'absence et écrit un
  `DeletionRecord` hors du répertoire supprimé.
- Rétention : 12 mois calendaires ; PR3 utilise `LAST_ACTIVITY` (base conservatrice), la base
  `VALIDATED_AT` sera branchée avec la clôture validée.
- Pas de legal hold en V1 ; matrice des emplacements : A, temporaires, exports, copies
  client/B. `B` client-owned n'est jamais purgée par AAK.

## 11. Réseau (PR4)

- `R01` : `NEGOTIATE` puis `SESSION_SETUP` anonyme borné et `TREE_CONNECT IPC$`. Un refus
  protocolaire explicite est prouvé (`Valid`, non favorable si session acceptée) ; un échange
  incomplet ou malformé reste `PARTIAL`/non couvert, jamais interprété comme conformité.
- `R23` : même `NEGOTIATE`, lecture seule de `SecurityMode` (`signing_enabled`,
  `signing_required`) ; SMB1-only ⇒ `UNAVAILABLE(SMB1_ONLY)`.
- `R03` : handshake pré-auth PostgreSQL (`SSLRequest`), MySQL/MariaDB (greeting), MSSQL
  (`PRELOGIN`) ; protocole obligatoire dans la liste de cibles ; Oracle différé ;
  MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)` ;
  protocole absent ⇒ `R03_DB_PROTOCOL_UNSPECIFIED`.
- `R20` : probe LLMNR + NBT-NS + mDNS à nom aléatoire, sous `NetworkProbeApproval` séparée,
  déclenchée par cible depuis l'UI (`Stage6ApproveR20Probe`) et exécutée hors du plan groupé.
- `R24` : Wi-Fi macOS/Windows en lecture seule, exécuté une fois sur le poste hôte
  (`PC-01`) avant les lots de cibles ; sur macOS l'interface réelle est lue par `HST01`,
  sur Windows `netsh wlan show interfaces` ; sortie bornée.
- `R18`/`R19` restent hors couverture hôte (couverture réseau séparée).

## 12. Remédiations EC (PR5)

- macOS (H-05 A) : `REM01` via `socketfilterfw`, `REM04` via `sysadminctl -guestAccount`,
  `REM05` via `launchctl disable system/com.apple.screensharing`. Chaque plan lit un état JSON
  borné, applique une commande fixe, puis relit indépendamment ; l'élévation est ponctuelle
  (`osascript ... with administrator privileges`) et aucun processus privilégié n'est maintenu.
- macOS `REM02`/`REM03`/`REM06` : refus explicite `UNAVAILABLE(EC_MACOS_NOT_VERIFIABLE)` ;
  aucune commande Windows n'est transposée.
- Windows : `REM01`/`REM02`/`REM04`/`REM06` conservent leurs plans PowerShell ; `REM03`/`REM05`
  restent `SPECIFIED_NOT_DELIVERED` (AM) jusqu'à fermeture de leurs backends exacts.
- Les profils réels restent refusés par défaut (`EcExecutionProfile::Refused`) ; le profil
  `LabUnqualified` est limité à `TEST` et ne vaut jamais qualification.

## 13. Protection logicielle de `Clé A` (PR6)

- `KEK = Argon2id(passphrase, sel 16 o, 64 MiB, t=3, p=1)` ; `MK` aléatoire 32 o enveloppée
  par XChaCha20-Poly1305. L'en-tête (magic, version, coûts Argon2, `audit_id`, `key_a_id`,
  sel, nonce) est l'AAD : toute modification est refusée.
- HKDF-SHA256 dérive `K_mac`, `K_enc`, `K_sign`, `K_export` avec séparation de domaine.
- `K_time` est scellée sous `K_enc` (`time_key.sealed`) ; la migration depuis `time.key`
  supprime la clé en clair après readback vérifié.
- Les records de credentials v2 utilisent HMAC-SHA256(`K_mac`) ; les records v1 sont acceptés
  une fois puis migrés, et un record v2 avec une autre clé est refusé.
- Aucune clé, passphrase ou sous-clé n'est écrite sur l'hôte. La perte de la passphrase rend
  la mission irrécupérable : aucune récupération silencieuse.
- Déverrouillage (PR6.1) : la passphrase est saisie dans un slab dédié
  (`submit_key_passphrase`), puis `create_mission` initialise l'enveloppe et `open_mission` la
  déverrouille avant de construire l'orchestrateur. En production, aucune mission n'est créée
  ou ouverte sans enveloppe déverrouillée (`KEY_PROTECTION_REQUIRED` /
  `KEY_PASSPHRASE_REQUIRED`). Le minimum est 16 octets + `CODE_STRENGTH_V1`. Une mission de production antérieure sans enveloppe est refusée ; sa migration reste PR6.2.

## 14. Petit LAN isolé OD-4 minimal (PR8)

- Le laboratoire OD-4 complet est retiré (`od4-lab.toml` → `RETIRED`).
- `od4-lab-minimal.toml` (`AAK-LAB-MINIMAL-01`) décrit un switch isolé, sans WAN, avec le
  Mac de référence, une machine Windows 26H2 x64 et un hôte Linux (Samba/PostgreSQL/MySQL/
  responders LLMNR/NBT-NS/mDNS). Une imprimante réseau est optionnelle.
- La couverture réseau est **BEST_EFFORT** avec réserves explicites : NAS Synology, quatre
  imprimantes, Wi-Fi d'infrastructure et actifs inconnus ne sont pas revendiqués.
- Aucun seuil 70 % réseau ; le seuil hôte reste inchangé. Les refus/inconnus restent visibles.

## 15. Export production et Backup B v2 (socle PR7)

- `SECRET-SCRYPT-V1` est le profil d'émission : scrypt `N=2^18`, `recipient_binding=UNBOUND`,
  `os_build` explicite, signature organisation et ancre T3.
- Le lecteur portable `aak-verify` vérifie un paquet sans réseau, sans `Clé A` et sans code
  auditeur ; la passphrase est lue dans une variable d'environnement.
- X25519 reste lisible pour l'historique, mais n'est pas émis par le nouveau chemin production.
- `Backup B` v2 : `K_B = Argon2id(passphrase_B, sel, 64 MiB, t=3, p=1)`, XChaCha20-Poly1305,
  manifeste signé, vérification d'ancre hors B, aucun code/credential/secret. Point B `DEFERRED`.
- `stage8_publish` génère une passphrase 32 o, construit le paquet scrypt, vérifie le contenu
  avant masquage, puis persiste `content-proof.json` pour la vérification d'enveloppe après
  masquage. `PUBLISHED_VERIFIED` exige les deux preuves.
- `stage8_backup_and_close` accepte une passphrase `Backup B` dédiée (16 o min +
  `CODE_STRENGTH_V1`), écrit le paquet v2 chiffré/signé et restaure les fichiers sans `A`.
- La clé organisation est dérivée de `K_export` (profil `ORGANIZATION_SOFTWARE`), l'ancre
  publique est écrite dans `trust-anchor.json` et l'UI propose la passphrase Backup B dédiée.
  La livraison scrypt `UNBOUND` est distincte du binding X25519 historique.
- L'ancre publique est extraite du paquet par `pin-release-anchor.sh` ; le lecteur exige
  toujours `--anchor` et refuse une auto-ancre du paquet.
- Limite : acceptance réelle macOS/Windows et certificats restent PR8.

## 16. Release engineering (PR8)

- `build-release.sh` produit les binaires release et `artifacts/release/manifest.json` +
  `SHA256SUMS`.
- `generate-sbom.sh` produit les SBOM CycloneDX et `artifacts/sbom/SHA256SUMS`.
- `verify-signatures.sh` vérifie codesign/spctl (macOS) ou signtool (Windows) et échoue si un
  binaire n'est pas signé/notarié.
- `check-production.sh --release` exige SBOM + hashes, manifest release + hashes, acceptances
  macOS/Windows, certificats, preuve de signature et preuve CI ; puis `check-all` et
  `check-release`.
- `pin-release-anchor.sh` extrait l'ancre publique ; le lecteur T1.1 ne s'auto-ancre jamais.
- `package-release.sh` produit les bundles Tauri DMG/MSI/NSIS ; `verify-signatures.sh` les
  vérifie aussi.
- La clé organisation est un seed séparé scellé sous `K_enc` (`aak/org_signing.seed`), avec
  rotation explicite.
- L'export production exige un `target_build` exact ; `TEST_UNSPECIFIED` est refusé.

## 17. Gates

- `check-all` reste la gate active jusqu'à PR8.
- `scripts/check-production.sh` est le squelette de la gate production ; il est en `--dry-run`
  en PR0 et ne remplace pas `check-all`.
- L'acceptance est définie dans `docs/ACCEPTANCE-PRODUCTION.md` ; le seuil hôte est de 70 %
  des couples applicables, sans compensation réseau.
