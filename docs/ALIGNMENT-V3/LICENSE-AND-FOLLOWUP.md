# Licence 365 j et suivi des audits

Statut : **validé par le porteur produit**, 10 décembre 2026.
Références : `DECISIONS-D20-D28.md` (D22, D23, D25), `ORDER-V2-CONTRACT.md`.

> **Implémentation vague 1 (10 décembre 2026)** : `aak/license.json` est écrit de façon
> atomique avec permissions `0600`. La protection `K_mac` au repos est branchée depuis D29
> (11 décembre 2026) ; la release PRODUCTION reste gatée par l'exécution R6. Le fichier est
> relu à chaque projection et l'état affiché est recalculé avec le temps qualifié ; un
> fichier illisible produit `ABSENT` + notice, jamais `ACTIVE`.
>
> **D29 (11 décembre 2026)** : `K_mac` est dérivé de l'enveloppe volume-level
> `aak/volume_protection.bin`, liée à `volume_id` + `key_a_id`. La licence porte une
> HMAC-SHA256 hexadécimale ; `K_time` et `org_signing.seed` sont scellés avec les clés
> volume. Voir `DECISIONS-D29.md`.
>
> **Vague 5 (10 décembre 2026)** : l'écran `cloture` affiche les gates et la couverture.
> L'écriture de `nextAuditDueUtcS` dans le registre v3 reste branchée en vague 6, avec
> l'écran `suivi` et la fenêtre « au plus tard 3 mois ».
>
> **Vague 6 (10 décembre 2026)** : `set_next_audit_due` écrit la date dans le registre v3
> (bornée à trois mois par l'UI) ; `previous_audit_id` est lié à la création.
>
> **Vague 6.1 (10 décembre 2026)** : `RescanView` compare le parc au snapshot précédent et
> expose les exclusions héritées ; la revue `keep`/`lift` est enregistrée dans la nouvelle
> mission. L'application au parc reste une action explicite dans la carte.

---

## 1. Licence volume-level

Une licence par **Clé A**, pas par mission.

```text
aak/volume_protection.bin  # MK_volume enveloppé par la phrase secrète (D29)
aak/volume_id.bin          # identifiant de volume stable
aak/license.json           # enregistrement autoritaire, protégé K_mac
```

```json
{
  "schema": "AAK-LICENSE-V1",
  "licenseId": "…",
  "startedAtUtcS": 1765000000,
  "expiresAtUtcS": 1796536000,
  "graceExpiresAtUtcS": 1797832000,
  "timeSource": "LOCAL_ANCHORED",
  "anchorCounter": 12,
  "status": "ACTIVE",
  "firstAuditId": "…",
  "lastVerifiedAtUtcS": 1765000000,
  "protection": "K_MAC",
  "mac": "…64 hex…"
}
```

> **Protection au repos** : en PRODUCTION, l'enregistrement porte `protection: "K_MAC"` et
> une HMAC-SHA256 hexadécimale calculée avec le `K_mac` volume-level sur tous les autres
> champs (domaine `AAK-LICENSE-MAC-V1`). Une licence `UNPROTECTED`, sans MAC, avec une MAC
> invalide ou calculée par une autre clé est refusée avec
> `LICENSE_UNVERIFIED_PROTECTION` ou `LICENSE_INVALID_RECORD`. En TEST, `UNPROTECTED` reste
> accepté ; si une MAC est présente, elle est vérifiée. Une licence `UNPROTECTED` d'un volume
> TEST n'est jamais promue en PRODUCTION : elle doit être supprimée et l'activation recrée
> une licence `K_MAC`.

### 1.1 Démarrage

- Uniquement sur un temps qualifié `K_time`.
- Si le temps est indisponible : **aucun démarrage**, aucun nouvel audit, pas de
  substitution par l'heure du poste.
- Démarrage à l'activation, pas à la première ouverture de l'application.

### 1.2 États

| État | Signification |
|---|---|
| `ACTIVE` | dans les 365 jours |
| `GRACE` | 365 j dépassés, 15 j de grâce |
| `EXPIRED` | grâce dépassée |
| `TIME_UNAVAILABLE` | temps non qualifié ou rollback détecté |

### 1.3 Règles

- `GRACE` : aucun nouvel audit ; seuls un audit déjà en cours peut être terminé, clôturé et
  produire son rapport.
- `EXPIRED` : plus de nouvel audit ; téléchargement de l'audit complet avec le code
  dirigeant.
- `TIME_UNAVAILABLE` : aucun nouvel audit ; lecture seule ; réconciliation du temps requise.
- Anti-rollback : compteur d'ancrage + MAC ; un recul de temps bloque les nouveaux audits.
- Un volume qui a déjà autorisé un audit ne peut pas repartir sur une nouvelle licence si
  `license.json` disparaît : `LICENSE_RECORD_MISSING` exige une réconciliation. En
  PRODUCTION, le gate de création utilise le temps qualifié `K_time`, jamais l'horloge brute.
- Le registre de missions ne conserve qu'un lien `licenseId` et un statut d'affichage non
  autoritaire.

---

## 2. Registre de missions v3

```text
MissionEntry
  auditId
  assetId
  state
  createdAtUtcS
  lastActivityUtcS
  closedAtUtcS
  displayName
  auditSequence: u32
  previousAuditId: Option<AuditId>
  licenseId: Option<LicenseId>
  nextAuditDueUtcS: Option<u64>
  reportDigest: Option<[u8;32]>
  closureProfile
```

Règles :

- `auditSequence` est monotone, attribué sous le verrou logique du registre (mono-écrivain),
  jamais réutilisé ;
- une purge laisse un **tombstone** `PURGED` pour conserver la séquence ;
- le registre est autoritaire pour la séquence et le cycle de vie ;
- le snapshot de mission est autoritaire pour les faits d'audit ;
- les écritures sont atomiques (tmp + fsync + rename) mais **non verrouillées entre
  processus** : un seul écrivain est supposé.
- la licence est autoritaire pour la licence ;
- migration v2 → v3 idempotente, avec sauvegarde et test de reprise.

---

## 3. Cadence de suivi

- Un nouvel audit est attendu **au plus tard 3 mois après la clôture** du précédent.
- À la clôture, la date du prochain audit est obligatoire et doit tomber **au plus tard à
  3 mois** ; aucun minimum n'est imposé par la V1.
- Le suivi affiche : licence, prochain audit, audits réalisés, retard éventuel.
- Un audit en retard est signalé, mais ne prolonge jamais la licence.
- Un nouvel audit exige :
  - audit précédent clôturé ;
  - licence **`ACTIVE`** ; `GRACE` ne permet que de terminer un audit déjà en cours, et
    `EXPIRED`/`TIME_UNAVAILABLE` n'ouvrent aucun nouvel audit ;
  - nouvelle mission avec `previousAuditId` et `auditSequence` suivant.

---

## 4. Rescan et exclusions

- Le rescan compare la nouvelle découverte à l'audit précédent : `nouveau`, `disparu`,
  `modifie`.
- Aucune exclusion n'est reconduite d'office.
- Chaque exclusion est proposée avec `keep` ou `lift` ; la décision est enregistrée dans la
  nouvelle mission.
- L'historique d'exclusion est append-only par appareil :
  `{ auditSequence, origin, comment, liftedAtSequence? }`.
- La mission précédente n'est jamais modifiée.

---

## 5. Gates d'écran

`ScreenGateDto { screen, allowed, reasonCode, reasonText }` est calculé en Rust.

Exemples :

| Écran | Condition |
|---|---|
| `nouvelAudit` | audit précédent clôturé + licence active/grâce + séquence suivante |
| `suivi` | licence lisible et registre disponible |
| `expired` | licence `EXPIRED` ou `TIME_UNAVAILABLE` |
| `rapport` | rapport validé et U11 disponible |

L'UI désactive et affiche le motif ; le backend revalide toute commande.

---

## 6. Tests

- licence démarre sur `K_time`, refuse un temps indisponible ;
- 365 j, 15 j de grâce, bornes exactes ;
- `GRACE` refuse un nouvel audit mais autorise la clôture d'un audit en cours ;
- `EXPIRED` refuse un nouvel audit et autorise le téléchargement avec code dirigeant ;
- rollback de temps → `TIME_UNAVAILABLE` ;
- séquence monotone, pas de réutilisation après purge ;
- migration v2 → v3 idempotente ;
- rescan `nouveau`/`disparu`/`modifie` ;
- exclusions non reconduites ;
- gate `nouvelAudit` refuse sans clôture ou sans licence.
