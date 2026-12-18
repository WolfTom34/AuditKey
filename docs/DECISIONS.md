# AAK — Décisions de production

Statut : `Validated`
Date : 28 novembre 2026
Source : `AAK_Production_Decisions.md` (entretien du 27 novembre 2026) et revues
`@Architect` / `@Review`.

Ce document enregistre les décisions de périmètre production et les hypothèses ratifiées pour
PR0. Il ne remplace pas le registre complet `docs/aak/AAK_Decisions_2026-11-05.md` (v2.9) ni
les décisions V1–V9/A1–A7.

## 1. Décisions validées

| ID | Décision | Statut |
|---|---|---|
| H-01 | `PLATFORM_ANCHORED_LOCAL_TIME` ; `K_time` dédiée en PR2, enveloppe `K_enc` en PR6, anti-rollback ; aucune UTC authentifiée ni TPM/SE. | Validée (B) |
| H-02 | `SECRET-SCRYPT-V1` en émission uniquement ; X25519 historique en lecture ; `UNBOUND`. | Validée (B) |
| H-03 | Backup B chiffrée standalone : `Argon2id(passphrase_B, sel B)`, manifeste signé, clé organisation certifiée par l'ancre racine, restauration sans `Clé A`, aucun code/credential/secret. | Validée (B) |
| H-04 | `R03` : service `database` + `protocol` (`postgres`, `mysql`, `mssql`) ; Oracle `UNAVAILABLE(DEFERRED)` ; MongoDB/Redis/Elasticsearch `UNAVAILABLE(PROTOCOL_UNSUPPORTED)` ; `R23` = `NEGOTIATE` seul. | Validée |
| H-05 | EC macOS : `REM01/04/05` supportées ; `REM02/03/06` best-effort/refus motivé. | Validée (A) |
| H-06 | Multi-missions séquentielles. | **Ratifiée PR0** |
| H-07 | Pas de legal hold en V1 ; purge sur plan approuvé + `DeletionRecord` ; limitation documentée/signée. | Validée (A) |
| H-08 | Réseau Windows : VM CI hors LAN + machine réelle/VM bridgée sur VLAN isolé (R01–R19/R23/R24) + VLAN R20 ou réserve signée + machine réelle jetable EC. | Validée (A) |
| H-09 | Ancre racine épinglée + rotation/révocation signées par autorité distincte. | Validée (C) |
| H-10 | Feature `test-harness` en PR1 ; dépendance `aak-adapters-sim` optionnelle ; split `aak-runtime`/`aak-test-doubles` en PR3. | **Ratifiée PR0** |
| H-11 | Clé d'export organisationnelle V1 ; délégation ultérieure. | **Ratifiée PR0** |
| H-12 | Builds de référence exacts figés en PR0 ; catalogue « dernier patch à l'acceptance ». | Validée (B) |
| H-13 | EC sur machine réelle jetable, snapshot/rollback, compte test. | Validée (A) |
| H-14 | `R01` : session/tree d'abord, SRVSVC ensuite. | **Ratifiée PR0** |
| H-15 | Rétention/purge sur `A` seulement ; `B` client-owned. | Validée |
| EP-1–EP-5 | Protection logicielle `Clé A` (passphrase + Argon2id, RAM-only, MAC logiciel) ; implémentation PR6/PR7, validation PR8. | Validée |
| OPEN-CREDENTIALS / `CODE_STRENGTH_V1` | Minimum du code dirigeant fixé à **12** en production (format CSPRNG 12 caractères, règles de classes/séquences/mots faibles inchangées). | Validée PR6 |
| PR6 passphrase | Minimum de passphrase fixé à **16 octets** et `CODE_STRENGTH_V1` obligatoire ; valeur d'ingénierie PR6, révisable sur décision explicite. | Validée PR6.1 |
| OD-4 minimal | Le laboratoire complet (NAS, quatre imprimantes) est retiré ; petit LAN isolé, couverture réseau `BEST_EFFORT` avec réserves, pas de seuil réseau. | Validée PR8 |
| PR3.1 minimal | `aak-test-doubles` porte le vocabulaire d'incidents et les doubles réseau/host/rémédiation ; dépendance optionnelle `test-harness`, absente du graphe release. Le runtime garde volume/auth/time/policy/Alfred. | Validée PR8 |

## 2. Décisions de release

| Sujet | Décision |
|---|---|
| OS | macOS **et** Windows requis ; pas de release macOS-only. |
| Windows 26H2 | `26300.9974` ; `TQ`/`BLOCKED` tant que non vérifié ; jamais converti en `S`. |
| T1.1 | CLI portable minimale macOS + Windows, signée, incluse dans l'acceptance. |
| Certificats | Apple/Windows externes, hors dépôt ; propriétaire, expiration et rotation documentés. |
| SBOM | CycloneDX (`cargo cyclonedx` + `npm sbom`/`cyclonedx-npm`), signé/hashé et archivé. |
| Gate | `check-all` conservé jusqu'à PR8, puis remplacé par `check-production` après gate verte. |

## 3. Amendements corpus

Le paquet v2.9 est décidé et publié en PR0 : OD-12/18/20/21/27/28, OD-14 (comptage H26),
Q-012, OPEN-RETENTION, Export v2/DESIGN. Les copies source du corpus ne sont pas modifiées ;
un addendum de travail est ajouté dans `docs/aak/corpus/`.

## 4. Conditions PR0

- Matrice finale par contrôle/OS et arithmétique macOS **et** Windows dans
  `docs/ACCEPTANCE-PRODUCTION.md`.
- No-Go si la couverture 70 % n'est pas atteignable.
- Ratification H-06/H-10/H-11/H-14 consignée ci-dessus.

## 5. Décision PR1 — `test-harness`

`aak-adapters-sim` reste une dépendance de production en PR1 car elle porte aussi le stockage
transactionnel réel (`MountedVolumeAdapter`, `VolumeAuthSecretAdapter`) et l'horloge hôte.
Les **doublures, incidents et commandes de laboratoire** sont gatés par la feature
`test-harness` ; le binaire release ne contient ni `f1_replay`, ni `run_f1_replay`, ni
`inject_lab_incident`, ni les permissions ACL correspondantes. Le split
`aak-runtime` / `aak-test-doubles` reste planifié en PR3.

## 6. Décision PR2 — temps plateforme

`PLATFORM_ANCHORED_LOCAL_TIME` est implémenté dans `aak-adapters-sim::platform_time` :

- `K_time` 32 octets CSPRNG dans `aak/time.key` sur `A`, permissions `0600` (Unix).
- Ancre `aak/time_anchor.bin` : HMAC-SHA256 de `(utc, boot_id, counter)` avec `K_time`.
- UTC en recul, ancre altérée ou ancre absente après création de la clé ⇒ `Unavailable` et
  refus des opérations `TIME_REQUIRED`.
- `MONOTONIC_ONLY` reste utilisé pour le verrou 10 min et le secret 60 s.
- PR2 ne chiffre pas encore `K_time` ; la release production reste gatée par PR6
  (`K_enc`). Le risque de saut avant est documenté.

## 7. Décision PR3 — multi-missions

Layout `A` v2 : `aak/volume.json`, `aak/index.json`, `aak/missions/<audit>/`, `aak/legacy/`.
La migration v1→v2 déplace les fichiers plats vers la mission identifiée par le snapshot ; les
fichiers non classifiables sont conservés dans `legacy/`. `archive` ne supprime rien ; `purge`
exige Directeur + temps `LocalAnchored` + plan approuvé, supprime uniquement le répertoire de
la mission, vérifie l'absence et écrit un `DeletionRecord` hors de ce répertoire. La rétention
est de 12 mois calendaires (base `LAST_ACTIVITY` en PR3). Aucun legal hold en V1.

Le split `aak-runtime` / `aak-test-doubles` est **différé à PR3.1** : les modules réels
(stockage, auth, temps) restent dans `aak-adapters-sim`, mais les doublures/incidents/commandes
de laboratoire sont déjà gatés par `test-harness` en PR1. Aucun code réel n'est déplacé dans
cette phase pour ne pas mélanger le refactor de crates avec la migration de stockage.

## 8. Décisions F3 — H11/R02/R13 (13 décembre 2026)

- **H11** : règle metadata-only sur les comptes locaux interactifs activés ; aucun hash
  lu. Un compte sans `ShadowHash` et sans `PKINIT`/`SmartCard`/SSO est non conforme ;
  métadonnée incomplète ⇒ `UNKNOWN`/`INCERTAIN`. Noms internes, redacted shareable ; aucune
  remédiation V1.
- **R02** : reste hors V1 / `POLICY_UNRESOLVED` tant qu'une allowlist signée n'existe pas.
  Une activation future exigera un registre signé par le responsable sécurité, HTTP/HTTPS
  + SSH, `SECRET_UI`/`POLICY`, une tentative par couple/cible, LAN isolé, autorisation
  écrite et preuve read-only.
- **R13** : TLS < 1.2 non conforme ; certificat expiré/non encore valide non conforme
  seulement avec temps `LocalAnchored` ; self-signed/hostname mismatch/cipher faible
  incertain. Services TLS déclarés uniquement, handshake borné sans donnée applicative.
  macOS `openssl s_client`, Windows sonde native `SslStream`.

## 9. Retour partenaire du 15 décembre 2026 — décisions V25 (P0)

- Décisions par défaut appliquées : V25 visible, nouvelle UI par défaut avec repli `?ui=legacy` ; plages privées RFC1918 + lien local ; type d'appareil `UNKNOWN` = « Je ne sais pas » ; pause sûre mission ; S01–S07 dans la nouvelle UI avec contenus approuvés existants.
- Décisions déjà tranchées appliquées : `OPEN-72H` = 72 h à partir de la première authentification D07 ; `OPEN-RETENTION-12M` = 12 mois calendaires ; le reste des paramètres `POLICY` non tranchés demeure `PolicyUnresolved`.
- Les demandes B-05, B-06, B-09, B-10, B-11 et B-13 ont reçu leurs définitions le 18 décembre 2026 et sont traitées : origine réseau non codée en dur, progression hors cibles exclues, refus production de la sauvegarde simulée, R20 disponible avec accord persistant à usage unique, `target_build` exigé et exporté.
