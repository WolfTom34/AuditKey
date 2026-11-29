# AAK G-04 — Crypto interne et matériel

Version : 1.1 — 29 novembre 2026
Statut : profil logiciel V1 décidé (OD-1) ; matériel spécifié mais non livré ; aucune attestation revendiquée.
Périmètre : Clé A, codes dirigeant/auditeur, secret d'export, intégrité locale, récupération.

## 1. Décision OD-1

**Modèle retenu : software d'abord, matériel spécifié.**

| Élément | Statut V1 |
|---|---|
| `KEY_A_PROTECTION_PROFILE` | `SOFTWARE_KEYSTORE_ONLY` |
| `KEY_A_HARDWARE_STATUS` | `SPECIFIED_NOT_DELIVERED` |
| `KEY_A_ATTESTATION_STATUS` | `NOT_CLAIMED` |
| Secure element / TPM / jeton | non livré, non qualifié |
| Attestation matérielle | aucune revendication |

La Clé A est un volume monté contenant un manifeste d'identité, un record de credentials et le journal transactionnel. La protection repose sur le keystore logiciel de l'OS et sur l'intégrité applicative, pas sur un élément matériel.

## 2. Primitives et paramètres

| Usage | Choix | Limite |
|---|---|---|
| Vérificateur de code | Argon2id, 64 MiB, t=3, p=1, sel aléatoire par mission | Coût mémoire/CPU ; non FIPS ; non mesuré side-channel |
| Encodage des codes | Base32 Crockford, 12 caractères | Lisibilité humaine, pas un secret de haute entropie |
| Intégrité locale | SHA-256 non clé (commit, snapshot) ; credentials v2 HMAC-SHA256(`K_mac`) | Le commit/snapshot restent tamper-evident seulement ; les credentials v2 sont keyés |
| Aléa | `getrandom` OS | Dépend de l'OS hôte |
| Domaine dirigeant | `DIRECTOR-V1` | Séparation de domaine fixe |
| Domaine auditeur | époque de délégation (`credential_epoch`) | Renouvellement = nouvelle époque |
| Secret d'export | 60 s, slab 4 slots, zeroize | Cycle complet Export v2 en E5 |
| Signature d'export | non livrée en V1 limitée | Ed25519 logiciel `TEST` prévu en E4 |
| Protection `Clé A` | `KEK = Argon2id(passphrase, sel, 64 MiB, t=3, p=1)` ; `MK` 32 o ; enveloppe XChaCha20-Poly1305 ; HKDF `K_mac`/`K_enc`/`K_sign`/`K_export` | Coût Argon2id, perte de passphrase, pas de récupération |

Invariants :
- aucun code brut, hash OS ou secret d'export dans les snapshots, journaux, rapports ou `Backup B` ;
- 3 échecs consécutifs bloquent le code concerné ; compteur persisté avant annonce ;
- 72 h auditeur ancrées à la première authentification D07, jamais prolongées par une connexion ;
- 10 min d'inactivité verrouillent la session ; seul le code dirigeant déverrouille ;
- perte/retrait de A : arrêt sûr, zeroize mémoire, aucune copie de secours sur l'hôte.

## 3. Modèle de menace

| Menace | Couverture V1 | Limite |
|---|---|---|
| Copie du volume A | Record Argon2id + journal | Pas de chiffrement de volume intégral ; un attaquant peut copier les fichiers |
| Vol de A | Codes Argon2id, 3 échecs, 72 h | Pas de secure element ; pas d'attestation de présence |
| Écriture malveillante sur A | Credentials v2 keyés HMAC ; commits/snapshots SHA-256 | Un acteur avec écriture peut encore forger les commits/snapshots non keyés |
| Malware hôte | Mémoire zeroizée, aucun secret sérialisé | Un malware avec contrôle du processus peut capturer les saisies |
| Force brute hors ligne | Argon2id 64 MiB/t=3 | Aucune qualification de résistance physique |
| Perte de A | Arrêt sûr, reprise seulement depuis le dernier état confirmé | Pas de récupération de la mission perdue |
| Rejeu d'un commit | Journal + réconciliation | Pas de rejeu automatique |

## 4. Récupération et perte de Clé A

### A présent et intègre

1. Arrêt sûr de toute opération en cours.
2. Masquage/zeroize des secrets en mémoire.
3. Reprise depuis le dernier état confirmé sur A (`latest_snapshot` + journal).
4. Aucune copie de secours sur l'hôte, aucun rejeu automatique.

### A perdu, volé ou corrompu

- La mission en cours **ne peut pas être reprise** depuis l'hôte : aucune copie de travail en clair n'existe.
- `Backup B` ne contient ni codes, ni secrets, ni record de credentials ; elle ne restaure pas l'authentification.
- Toute poursuite exige une **nouvelle mission** avec une nouvelle Clé A, un nouvel `Envelope ID` et une nouvelle cérémonie D04/D06.
- Le dirigeant décide explicitement de la clôture ou de l'abandon ; aucune récupération silencieuse, aucun contournement du code.
- Les preuves déjà publiées restent consultables ; elles ne sont pas re-signées.

### Matériel futur

Un secure element ou un jeton pourra ajouter : présence matérielle, clé non exportable, attestation, wrapping. Ces capacités restent `SPECIFIED_NOT_DELIVERED` jusqu'à qualification (OD-1/OD-3).

## 5. Points ouverts

- **OD-1** : matériel non livré ; le profil logiciel est la décision V1.
- **OD-3** : builds exactes macOS 27.2 / Windows 26H2.
- **G-04 production** : MAC clé, secure element, attestation, side-channel, FIPS éventuel.
- **E4/E5** : signature Ed25519 `TEST`, chiffrement des remises, cycle Export v2.

## 6. Preuves de test

- `crates/aak-adapters-sim/tests/g04_verifier_integrity.rs` : profil logiciel explicite, record 156 octets, code brut absent, tamper détecté.
- `credential_record_integrity_limitation_is_explicit_and_tamper_evident` : limite non clé.
- Tests Stage 5 : 3 échecs, 72 h D07, verrou 10 min, renouvellement, invalidation d'époque.
- Tests Stage 8 : secret 60 s, zeroize, absence dans le snapshot.

## 7. Références

- `docs/aak/AAK_Decisions_2026-11-05.md` OD-1, Q-012, Q-019, H11.
- `docs/aak/corpus/mise-a-jour-section-25-authentification-permissions.md`.
- `crates/aak-adapters-sim/src/auth_and_secrets.rs`.
- `crates/aak-core/src/stage8_report_and_closure.rs`.


## 8. Protection logicielle livrée en PR6 (socle)

- Enveloppe `aak/key_protection.bin` : magic `AAKKP001`, version 1, coûts Argon2, `audit_id`,
  `key_a_id`, sel, nonce et `MK` chiffrée. L'en-tête complet est l'AAD AEAD.
- `K_time` est scellée sous `K_enc` dans `aak/time_key.sealed` ; la migration supprime
  `aak/time.key` après readback vérifié.
- Les records de credentials v2 (`CRE2`) utilisent HMAC-SHA256(`K_mac`) ; les records v1
  (`CRED`) sont acceptés une fois puis migrés. Une clé erronée est refusée.
- La graine de signature d'export 32 o peut être scellée sous `K_export`.
- Session PR6.1 : la passphrase est saisie via `submit_key_passphrase` (slab dédié, zéroisé) ;
  `create_mission` initialise l'enveloppe et `open_mission` la déverrouille avant construction
  de l'orchestrateur. En production, une mission ne peut être créée ou ouverte sans
  déverrouillage. Minimum : 16 octets + `CODE_STRENGTH_V1`.
