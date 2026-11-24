# AAK G-03 — Persistance et récupération

Version : 1.0 — 10 novembre 2026
Statut : protocole transactionnel vérifié en laboratoire ; aucune qualification matérielle de résistance aux coupures n'est revendiquée (Q-019).
Périmètre : volume `Clé A`, journal transactionnel, snapshots, réconciliation, verrou d'écriture.

## 1. Format et invariants

| Élément | Rôle |
|---|---|
| `.aak_store.lock` | Verrou exclusif consultatif du volume ; libéré à la fermeture ou à la mort du processus. |
| `key_a_manifest.bin` | Identité `operational_key_A_id` (16 octets) ; vérifiée à l'ouverture. |
| `intent_<rev>.rec` | Intention durable de commit (64 octets + MAC SHA-256). |
| `commit_<rev>.rec` | Commit durable (96 octets, en-tête + SHA-256). |
| `journal_slot_0/1.rec` | Journal double slot avec séquence et digest. |
| `snapshot_<rev>.bin` | `AAKSNAP1` + digest du corps + corps ; obligatoire pour un `StateSnapshot`. |
| `evidence_*` / `backup_b_*` | Charges bornées, hors secret. |

Invariants :
1. Un commit est `CONFIRMED` seulement après écriture `fsync`, relecture et vérification SHA-256.
2. Un `UNKNOWN` n'est ni un succès ni une absence d'effet : aucune nouvelle mutation avant réconciliation.
3. Aucun rejeu automatique d'une opération réseau, d'une remédiation, d'un secret ou d'une publication.
4. Un payload `StateSnapshot` absent bloque la réconciliation (`InconsistentBlocked`).
5. Un seul écrivain par volume ; le second adaptateur est refusé.
6. Aucune copie de secours n'est créée sur l'hôte.

## 2. Séquence nominale

```text
ouvrir volume + verrou exclusif
  -> vérifier key_a_manifest
  -> lire slots + commits + intents
  -> current_revision = max(commit, slot vérifié)
  -> pour chaque commit :
       écrire intent_<rev>.rec + fsync + relecture
       écrire commit_<rev>.rec + fsync + relecture
       écrire journal_slot_<rev % 2>.rec + fsync + relecture
       supprimer intent_<rev>.rec
       current_revision = rev
```

Le slot est une seconde source de vérité : si le fichier `commit_<rev>.rec` disparaît après un crash, le slot vérifié permet de récupérer le commit.

## 3. Points de crash

| Point | État possible | Récupération |
|---|---|---|
| **C0** avant intent | Aucun effet. | Réessai normal. |
| **C1** après intent, avant commit | `intent_<rev>.rec` seul. | `reconcile_unknown_intent` → `ResolvedNoEffect` ; aucune reprise de l'événement. |
| **C2** après commit, avant slot | `commit_<rev>.rec` présent, slot absent. | Commit autoritatif ; `ResolvedCommitted`. |
| **C3** après slot, avant suppression intent | Commit + slot + intent. | Commit/slot vérifiés ; intent supprimé à la réconciliation. |
| **C4** pendant l'écriture snapshot | Payload orphelin ou incomplet. | `latest_snapshot` ignore l'orphelin ; aucun parse. |
| **C5** retrait de `Clé A` | Écriture interrompue. | `Unknown`, blocage, reprise depuis le dernier état confirmé. |
| **C6** second écrivain | Verrou déjà tenu. | Refus explicite ; aucune écriture concurrente. |

Le protocole ne promet pas la résistance physique aux coupures d'alimentation ; il garantit qu'un état non prouvé n'est jamais présenté comme confirmé.

## 4. Concurrence

- `MountedVolumeAdapter::new` ouvre `.aak_store.lock` et appelle `try_lock_exclusive` (advisory lock OS).
- Un second adaptateur sur le même volume échoue avec `IntegrityOrStorageFailure` tant que le premier vit.
- Le verrou est libéré au `drop`, y compris à la mort du processus ; aucun fichier de verrou périmé ne bloque indéfiniment.
- Le verrou n'est pas une frontière de sécurité contre un acteur hostile ; il protège la cohérence des écrivains coopératifs.
- Aucun multi-writer, aucun merge, aucun last-write-wins.

## 5. Limites explicites

- SHA-256 non clé pour les records/MAC locaux : tamper-evident seulement, pas d'authenticité contre un acteur qui écrit sur `Clé A` (OD-1).
- Pas de secure element, pas d'horloge matérielle authentifiée, pas de qualification de coupure physique (Q-012/Q-019).
- Le journal double slot n'est pas un RAID ni un backup ; `Backup B` reste distincte.
- Le verrou est consultatif et local au volume ; il ne couvre pas un accès hors application.

## 6. Preuves de test

- `crates/aak-adapters-sim/tests/g03_crash_points.rs` : intent sans commit, commit sans slot, snapshot orphelin.
- `crates/aak-adapters-sim/tests/g03_concurrency.rs` : second adaptateur refusé, verrou libéré au drop.
- Tests existants : reconciliation `ResolvedNoEffect`/`ResolvedCommitted`/`InconsistentBlocked`, slot corrompu, commit legacy, `KEY_REMOVED`, `COMMIT_UNKNOWN`.
- `crates/aak-adapters-sim/tests/latest_snapshot_requires_payload.rs` : snapshot sans payload refusé.

## 7. Références

- `docs/aak/corpus/AAK_Export_v2.md` (persistance/publication).
- `docs/aak/AAK_Decisions_2026-11-05.md` Q-012/Q-019.
- `crates/aak-adapters-sim/src/volume_store_and_key.rs`.
- `crates/aak-core/src/commit.rs`.
