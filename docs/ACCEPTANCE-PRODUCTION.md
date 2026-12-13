# AAK — Acceptance production

Statut : `Validated` (cadre PR0)
Date : 28 novembre 2026
Sources : `docs/PRODUCTION-PLAN.md`, `docs/PRODUCTION-SCOPE.md`, `docs/DECISIONS.md`

Ce document remplace G-08 et l'ancien statut de qualification. Il définit la matrice
d'acceptance, le seuil de couverture hôte et les preuves attendues avant release.

## 1. Critères d'acceptance

1. 50 contrôles (H01–H26, R01–R24), 17 EC cataloguées (16 Windows, 12 macOS livrées), 8 modules : statut + preuve ou refus motivé.
2. Parcours 3 → 8 sur macOS 27.2.1 `26B131` et Windows 26H2 `26300.9974` ; Windows reste
   `TQ` jusqu'à build vérifiée.
3. Réseau R01–R24 avec verdicts honnêtes, R20 séparé et câblé par cible, R03/R23 selon
   protocole ; R01 prouve ou refuse le null-session SMB2, l'absence de preuve reste `PARTIAL`.
   Le petit LAN OD-4 minimal couvre SMB/DB/R20/R23 ; NAS, imprimantes et Wi-Fi
   d'infrastructure restent `BEST_EFFORT` avec réserves signées.
4. Hôte H01–H26 : couverture ≥ 70 % des couples applicables, sans compensation réseau.
5. EC : 16 actions Windows et 12 actions macOS livrées avec relecture, ou refus documenté ;
   macOS `REM01/03/04/05/07/11/12/14/16/20/21/22` avec relecture, `REM02/06/09/19` refusés,
   REM17 `N/A` ; Windows seul REM21 est `UNAVAILABLE:7` ; `SUCCESS_VERIFIED` après relecture ;
   rollback ; acceptance EC sur machine réelle jetable. Aucun identifiant EC ne reste `SPECIFIED`.
6. Export signé/ancré, chiffré `SECRET-SCRYPT-V1`, relu ; CLI T1.1 portable `UNBOUND` ;
   cycle 60/600/4200/600 ; Backup B chiffrée standalone, écrite/relue/restaurée sans `A`,
   excluant codes/credentials/secret, signature vérifiée contre l'ancre racine.
7. Résilience : retrait A, UNKNOWN, réconciliation, redémarrage, reprise sans rejeu.
8. Multi-missions, rétention, purge confinée, `DeletionRecord`.
9. Sécurité : audits, scan secrets, pas de secret dans les artefacts, menace validée.
10. Release : binaire sans `test-harness`, paquets signés/notariés, smoke, SBOM CycloneDX,
    checksums, pas d'auto-update ; macOS **et** Windows requis.
11. F1/F2/F3 et E7 : rejeu F1 macOS/Windows, matrice d'incidents F2, bilan F3 signé, clôture
    E7 en lecture seule ; preuves signées et hashées.
12. Legal hold / rétention B : absence de legal hold documentée et signée en V1 ; purge
    uniquement sur plan approuvé + `DeletionRecord` ; `B` client-owned, jamais purgée par AAK.
13. Temps plateforme : `K_time` sur `A` (`0600`), ancre HMAC `(utc, boot_id, counter)`,
    anti-rollback ; `TIME_REQUIRED` refusé si `Unavailable` ; verrou 10 min et secret 60 s en
    `MONOTONIC_ONLY` ; enveloppe `K_enc` de `K_time` avant release (PR6).
14. Multi-missions : layout `A` v2, migration v1→v2 sans perte, registre, archive sans
    suppression, purge confinée avec Directeur + temps + plan + `DeletionRecord`, deux missions
    dont une purgée sans altérer l'autre, rétention 12 mois calendaires.

## 2. Matrice hôte H01–H26

Statuts : `S` supporté après acceptance ; `B` best-effort ; `R` refusé avec motif ; `TQ→S`
à qualifier, cible `S` ; `PU` policy unresolved ; `DECLARED` déclaration sans verdict ;
`N/A` non applicable ; `hors` hors dénominateur.

| Contrôle | macOS 27.2.1 | Windows 26H2 | Catalogue macOS/Windows |
|---|---|---|---|
| H01 | S | TQ→S | B |
| H02 | B | TQ→S | B |
| H03 | R (UNAVAILABLE) | TQ→S | B |
| H04 | S | TQ→S | B |
| H05 | S | TQ→S | B |
| H06 | S | TQ→S | B |
| H07 | S | TQ→S | B |
| H08 | S | TQ→S | B |
| H09 | B | TQ→S | B |
| H10 | TQ→S | TQ→S | B |
| H11 | TQ→S | TQ→S | B |
| H12 | TQ→S | TQ→S | B |
| H13 | TQ→S | TQ→S | B |
| H14 | TQ→S | TQ→S | B |
| H15 | N/A | TQ→S | B |
| H16 | TQ→S | TQ→S | B |
| H17 | TQ→S | TQ→S | B |
| H18 | TQ→S | TQ→S | B |
| H19 | N/A | TQ→S | B |
| H20 | R (UNAVAILABLE) | TQ→S | B |
| H21 | N/A | TQ→S | B |
| H22 | TQ→S | TQ→S | B |
| H23 | hors (produit) | hors (produit) | hors |
| H24 | TQ→S | TQ→S | B |
| H25 | TQ→S | TQ→S | B |
| H26 | DECLARED | DECLARED | DECLARED |

Rappels : `H03`/`H20` macOS sont `UNAVAILABLE` ; `H09` macOS est informatif et désormais
collecté (`IMPLEMENTED_UNTESTED`, sans verdict) ; `H11` est une règle metadata-only
(`TQ→S`, aucune lecture de hash) ; `H15`/`H19`/`H21` macOS sont
`NOT_APPLICABLE_WITH_REASON` ; `H26` est une déclaration attribuée sans verdict,
collecte/UI livrées.

## 3. Matrice réseau R01–R24

| Contrôle | macOS 27.2.1 | Windows 26H2 | Catalogue |
|---|---|---|---|
| R01 | B | TQ | B |
| R02 | PU | PU | PU |
| R03 | B (6 protocoles) | TQ | B |
| R04 | B | TQ | B |
| R05 | B | TQ | B |
| R06 | B | TQ | B |
| R07 | B | TQ | B |
| R08 | B | TQ | B |
| R09 | B | TQ | B |
| R10 | B | TQ | B |
| R11 | B | `UNAVAILABLE:28` | B |
| R12 | B (`PARTIAL`) | TQ | B |
| R13 | B | TQ | B |
| R14 | B | TQ | B |
| R15 | B | TQ | B |
| R16 | B | TQ | B |
| R17 | hors (produit) | hors (produit) | hors |
| R18 | B | TQ | B |
| R19 | B | TQ | B |
| R20 | S | TQ | B |
| R21 | B | TQ | B |
| R22 | B | TQ | B |
| R23 | B (`NEGOTIATE`) | TQ | B |
| R24 | B | TQ | B |

`R01` est `IMPLEMENTED_UNTESTED` sur macOS et Windows ; la qualification réelle reste `TQ`.
`R03` : PostgreSQL/MySQL/MSSQL/MongoDB (`listDatabases`)/Redis (`PING`)/Elasticsearch-OpenSearch
(`GET /`) ; Oracle `UNAVAILABLE(DEFERRED)`. `R08` est **SNMP UDP/161** (le service `ssh`
n’active que `R12`). `R06` envoie `USER anonymous`/`PASS anonymous@` ; `R07` négocie RFB ;
`R12` est limité au banner SSHv2 et retourne `PARTIAL` faute de preuve de configuration.
`R11` reste `UNAVAILABLE:28` sous Windows (outil natif absent) ; `R13` dispose désormais
d'une sonde native Windows et reste `TQ` avant qualification. `R24` lit le chiffrement
Wi-Fi (`system_profiler SPAirPortDataType` / `netsh wlan show interfaces`), pas seulement le
SSID. `R23` est limité à
`NEGOTIATE`, sans authentification ni montage. `R20` est actif et séparé. `R17` est hors
produit.

## 4. EC — état qualifié et livraison D14

> **Note D14/D15 (4 décembre 2026)** : la cible de classification est **17 EC / 10 AM / 0 HV1**
> (`docs/ALIGNMENT-V3/REMEDIATION-CLASSIFICATION-V3.md`). Le tableau ci-dessous reste l'état
> **qualifié** des six EC historiques. Le tableau de livraison qui suit donne l'état réel du
> manifeste : une action `IMPLEMENTED_UNTESTED` est livrée en TEST mais **non qualifiée** ; une
> action `SPECIFIED` n'a pas d'adaptateur livré.

| EC | macOS 27.2.1 | Windows 26H2 | Catalogue |
|---|---|---|---|
| REM01 | S | TQ | B |
| REM02 | B/R | TQ | B |
| REM03 | B/R | TQ | B |
| REM04 | S | TQ | B |
| REM05 | S | TQ | B |
| REM06 | B/R | TQ | B |

`REM01/04/05` sont supportées macOS ; `REM02/03/06` sont best-effort et retournent un refus
motivé si le mécanisme n'est pas vérifiable. `SUCCESS_VERIFIED` exige la relecture de la
condition, pas le seul code retour.

### 4.1 Livraison réelle des 17 EC

| EC | macOS 27.2.1 | Windows 26H2 | Preuve / limite |
|---|---|---|---|
| REM01 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | Historique, à rejouer |
| REM02 | `UNAVAILABLE:138` | `IMPLEMENTED_UNTESTED` | Pas de backend macOS vérifiable |
| REM03 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | Verrouillage de session |
| REM04 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | Historique |
| REM05 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | RDP Windows / partage d’écran macOS |
| REM06 | `UNAVAILABLE:138` | `IMPLEMENTED_UNTESTED` | — |
| REM07 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | Catalogue + signature |
| REM09 | `UNAVAILABLE:138` + AM | `IMPLEMENTED_UNTESTED` | BitLocker + RecoveryKey |
| REM11 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | Garde dernier admin |
| REM12 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | ACL Windows / flags macOS limités |
| REM14 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | macOS : SNMP/imprimante |
| REM16 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | macOS : signature SMB |
| REM17 | `NOT_APPLICABLE_WITH_REASON:16` | `IMPLEMENTED_UNTESTED` | Pas d’UPnP hôte macOS |
| REM19 | `UNAVAILABLE:138` | `IMPLEMENTED_UNTESTED` | Pas de politique USB macOS |
| REM20 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | Chrome/Edge/Firefox, renommage réversible |
| REM21 | `IMPLEMENTED_UNTESTED` | `UNAVAILABLE:7` | Destination Time Machine + relecture ; restauration AM |
| REM22 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | Catalogue + signature |
| REM23 | — | — | **AM** (D15) : firmware constructeur |

Aucune entrée `TESTED_ON_IDENTIFIED_CONFIG` n'existe encore : la qualification de laboratoire
reste à exécuter sur les builds de référence.

## 5. Couverture 70 %

### macOS 27.2.1

- Dénominateur : **22** couples (26 − H23 hors produit − H15/H19/H21 `N/A`).
- Base `S` : **6** (H01/H04–H08).
- `TQ→S` : **11** (H10, H11, H12–H14, H16–H18, H22, H24, H25).
- Cible : **16/22 = 72,7 %** si les candidats passent.
- H02 `B` peut ajouter un couple couvert si sa conclusion est prouvée.
- H03/H09/H20/H26 restent au dénominateur, jamais au numérateur ; H11 est un candidat
  `TQ→S` metadata-only.
- Si moins de 16 couples sont couverts : **No-Go** ou remédiation PR0.

### Windows 26H2

- Dénominateur : **25** couples (26 − H23 hors produit).
- Candidats `TQ→S` : **24** (H01–H11, H12–H22, H24–H25), dont H03/H15/H19/H20/H21.
- Cible : **18/25 = 72,0 %**.
- H11 est un candidat metadata-only ; H26 `DECLARED` ne compte pas.
- Si moins de 18 couples sont couverts : **No-Go** ou remédiation PR0.

Le build Windows 26H2 reste `TQ`/`BLOCKED` tant que `26300.9974` n'est pas vérifié ; cette
arithmétique est une cible, pas une déclaration de qualification.

## 6. Mapping G-08 → acceptance

G-08 est retiré. Les campagnes historiques sont remplacées par les critères suivants :

| Campagne G-08 (historique) | Acceptance production |
|---|---|
| C-HOST-MACOS | H01–H26 macOS, matrice §2 |
| C-HOST-WINDOWS | H01–H26 Windows, matrice §2 |
| C-NETWORK | NET00–NET08, R01–R24, matrice §3 |
| C-EC | 17 EC catalogue, matrice §4 et §4.1 |
| C-EXPORT | Export signé/ancré, T1.1 CLI, §1.6 |
| C-BACKUP | Backup B chiffrée standalone, §1.6 |
| C-CRYPTO | EP-1–EP-5, protection `Clé A` |
| C-RETENTION | Rétention/purge, §1.8 et §1.12 |
| C-OFFLINE | Hors-ligne, retrait A, réseau-denied |
| C-AUDIT | Audits, secrets, menace, §1.9 |

## 7. Signataires

- Responsable produit : périmètre, acceptance, réserves.
- Responsable sécurité : menace, audit, secrets, release.
- Responsable ingénierie : preuves techniques, gate, SBOM (preuve, pas acceptance).

## 8. Checklist de release

1. `check-production` vert macOS + Windows ; facturation GitHub Actions opérationnelle.
2. Build release sans `test-harness`, scan symboles vide.
3. Tests avec feature verts, comptage consigné.
4. SBOM CycloneDX, audits, scan secrets.
5. Paquets signés/notariés vérifiés ; certificats Apple/Windows valides.
6. Smoke installation/désinstallation.
7. Acceptance signée, matrice remplie, preuves hashées ; CLI T1.1 incluse.
8. Céremonie clé/ancre, paquet d'ancre signé ou release par organisation, rotation testée,
   aucun secret versionné.
9. Aucun `[BLOCKING]`/`[CRITICAL]` ouvert ; Windows 26H2 vérifié.
10. Docs/release notes/support/rollback, pas d'auto-update.
11. Missions `TEST` archivées, aucune donnée de test dans la release.
12. Builds/artefacts figés SHA-256, release taguée.

## 9. Preuves PR0

Exécuté le 28 novembre 2026 :

| Vérification | Résultat |
|---|---|
| `./scripts/check-all.sh` | **OK** — fmt, clippy, tests Rust, 107 Vitest, npm audit 0, packaging, capacités, permissions, littéraux, secrets, cargo audit (2 warnings autorisés) |
| Tests Rust | **453 exécutés / 454 attributs `#[test]`** |
| `cargo test -p aak-core --test g07_requirement_links` | **4/4 OK** — 161 exigences, `AP-01` |
| `cargo test -p aak-collectors-real --test acceptance_production` | **4/4 OK** |
| `./scripts/check-capabilities.sh` | **OK** — 158 entrées, aucune `AVAILABLE_VERIFIED` sans preuve |
| `./scripts/check-production.sh --dry-run` | **SKELETON_OK** — `check-all` reste la gate de développement ; `--release` est fail-closed |
| `cargo fmt --all -- --check` | **OK** |

Le build Windows 26H2 et l'acceptance matérielle restent `TQ`/`BLOCKED` ; ces résultats sont
des preuves de développement, pas une qualification.
