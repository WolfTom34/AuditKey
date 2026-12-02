# O0 — Contrat du fichier de commande signé

Statut : **provisoire**. La politique de signature est dans `ORDER-SIGNING-POLICY.md` ;
l’exemple de production Alliance reste à fournir.
Aucun vérificateur de production n'est implémenté tant que le format réel n'est pas connu.

## 1. Livraison

Sur Clé A, à la racine :

```text
order/commande.json
order/commande.sig.json
```

Les deux fichiers sont livrés ensemble. Un seul fichier présent ⇒ `INCOMPLETE`.

## 2. Enveloppe de signature (provisoire)

```json
{
  "schema": "AAK-ORDER-SIG-V1",
  "key_id": "alliance-order-2026-01",
  "algorithm": "ED25519",
  "signature_b64": "…"
}
```

Signature sur :

```text
"AAK-ORDER-V1\0" || key_id || "\0" || commande.json (octets exacts)
```

La clé publique est épinglée dans le binaire. Une clé inconnue est refusée.
Le profil exact (algorithme, encodage, clé publique) sera remplacé par le mécanisme
Alliance dès qu'un exemple signé sera fourni.

## 3. Payload

| Bloc | Champs |
|---|---|
| Commande | `order_id`, `audit_id`, `envelope_id`, `key_a_id`, `issued_at` |
| Entreprise | `legal_name`, `siret`, `sector`, `activity`, `sites[]`, `headcount_band` |
| Dirigeant | `name`, `role` |
| Contrat | `reference`, `signed_at`, `cgu_cgv_at`, `documents[]` |
| Offre | `product`, `license_days` |

## 4. États

`VERIFIED`, `ABSENT`, `INCOMPLETE`, `INVALID_SIGNATURE`, `INVALID_SCHEMA`,
`MISMATCH`, `UNREADABLE`.

- `INVALID_SIGNATURE`, `INVALID_SCHEMA`, `MISMATCH` ⇒ activation bloquée.
- `ABSENT` ⇒ bloqué en PRODUCTION, toléré en TEST.
- Un changement après activation produit `ORDER_CHANGED_AFTER_ACTIVATION` et une réserve.

## 5. Tâches O0/O2

| ID | Tâche | État |
|---|---|---|
| O0-01 | Contrat de fichier | **fait (provisoire)** |
| O0-02 | Format de signature Alliance | bloqué |
| O0-03 | Clé publique / rotation | bloqué |
| O2-01 | Parseur + vérificateur | bloqué par O0-02 |
| O2-02 | Snapshot `OrderRecapState` | à faire |
| O2-03 | Garde d'activation | à faire |
| O3-01 | Écrans « Votre commande / entreprise » | à faire |
