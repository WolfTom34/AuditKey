# Contrat `AAK-ORDER-V2` — commande B1 avec profil entreprise

Statut : **validé par le porteur produit**, 10 décembre 2026.
Références : `DECISIONS-D20-D28.md` (D24), `ORDER-PROTECTION-CONTRACT.md`,
`AAK_Maquette_et_documents_2026-12-04/AAK_Formulaire_Entreprise_2026-12-02.md`.

---

## 1. Principe

`AAK-ORDER-V2` remplace `AAK-ORDER-V1` en PRODUCTION. Il conserve le chiffrement B1
(`commande.age` + `order-identity.age`) et ajoute un bloc `company` obligatoire.

> **Implémentation wave 2 (10 décembre 2026)** : le bloc `company` est exposé en lecture seule
> dans `UiProjectionDto.company` (`CompanyProfile`), avec l'identité, le dirigeant,
> l'organisation, l'informatique, l'activité, le ressenti et les données de commande. Aucun
> champ n'est modifiable depuis l'UI.

- Aucun fichier entreprise séparé, non signé, n'est importé en PRODUCTION.
- Le site ne connaît pas `audit_id` ni `key_a_id` : la clé les génère et les lie localement.
- Le contenu est chiffré vers la clé publique AAK ; le digest est conservé et lié au snapshot.
- V1 reste lisible en TEST pour les vecteurs ; V1 est refusé en PRODUCTION.

---

## 2. Enveloppe

```json
{
  "schema": "AAK-ORDER-V2",
  "preparedAt": "2026-12-10T10:00:00Z",
  "order": {
    "reference": "CMD-2026-001",
    "envelopeIdExpected": "abc123...",
    "contractSignedAt": "2026-12-09T15:00:00Z",
    "termsVersion": "2026-12",
    "termsAcceptedAt": "2026-12-09T15:00:00Z"
  },
  "company": {
    "legalName": "Exemple SAS",
    "siret": "12345678900012",
    "sector": "Industrie"
  },
  "director": {
    "firstName": "Camille",
    "lastName": "Martin",
    "role": "GERANT",
    "roleOther": null,
    "email": "camille@example.fr",
    "phone": "+33612345678"
  },
  "organisation": {
    "employees": 24,
    "sites": [
      { "name": "Siège", "city": "Lyon" }
    ]
  },
  "it": {
    "estimatedWorkstations": 18,
    "management": "MIXTE"
  },
  "activity": "Atelier de fabrication",
  "perceivedRisk": {
    "level": "MODERE",
    "note": "Vigilance sur les accès distants"
  },
  "offer": {
    "product": "CLE-V1",
    "licenseDays": 365
  }
}
```

---

## 3. Champs et validation

| Champ | Règle |
|---|---|
| `schema` | exactement `AAK-ORDER-V2` |
| `preparedAt` | RFC 3339 UTC |
| `order.reference` | token borné, non vide |
| `order.envelopeIdExpected` | non vide, normalisé par retrait des espaces ASCII aux extrémités et minuscules ASCII |
| `order.contractSignedAt` | RFC 3339 UTC |
| `order.termsVersion` | token borné |
| `order.termsAcceptedAt` | RFC 3339 UTC |
| `company.legalName` | 2–120 caractères |
| `company.siret` | 14 chiffres après retrait des espaces ; Luhn ; exception La Poste nommée |
| `company.sector` | 2–80 caractères |
| `director.firstName` | 1–60 caractères |
| `director.lastName` | 1–60 caractères |
| `director.role` | `GERANT`, `PRESIDENT`, `DIRECTEUR_GENERAL`, `AUTRE` |
| `director.roleOther` | 2–60 si `AUTRE`, sinon `null` |
| `director.email` | ≤ 254, adresse valide |
| `director.phone` | facultatif, E.164 |
| `organisation.employees` | 0–9999 |
| `organisation.sites` | 1–10 ; `name` 2–40, `city` 2–60 ; premier = siège |
| `it.estimatedWorkstations` | 1–999 ou `null` |
| `it.management` | `INTERNE`, `PRESTATAIRE`, `MIXTE`, `AUCUNE` |
| `activity` | 20–600 caractères |
| `perceivedRisk.level` | `FAIBLE`, `MODERE`, `ELEVE`, `TRES_ELEVE`, `NE_SAIT_PAS` |
| `perceivedRisk.note` | ≤ 300, facultatif |
| `offer.product` | token borné |
| `offer.licenseDays` | exactement `365` pour la V1 |

Règles globales :

- taille maximale 64 Kio ;
- JSON valide ;
- version connue ;
- **aucun champ inconnu** ;
- tous les champs obligatoires présents ;
- refus en entier, jamais d'import partiel ;
- aucune donnée de paiement, facturation ou livraison ;
- aucun secret, code ou hash OS ;
- les valeurs sont affichées comme du texte, jamais interprétées comme du HTML.

> Les erreurs de champ sont mappées sur `INVALID_SCHEMA` avec un détail ; le code précis
> (`ORDER_V2_INVALID_SIRET`, `ORDER_V2_INVALID_FIELD`, etc.) reste disponible dans
> `OrderV2ErrorCode` pour les tests et le diagnostic.

---

## 4. Liaison côté clé

Le site ne fournit pas `audit_id` ni `key_a_id`. À l'import/activation :

1. la clé génère `audit_id` si la mission n'en a pas ;
2. elle utilise son `key_a_id` local ;
3. la liaison est portée par le snapshot de mission : `audit_id`, `key_a_id` et
   `order_digest_at_activation` ; aucun fichier de liaison séparé n'est créé ;
4. elle stocke le digest de la commande dans le snapshot ;
5. toute modification ultérieure de `commande.age` produit `ORDER_CHANGED_AFTER_ACTIVATION`.

Le digest lie le contenu, pas les identifiants du site.

---

## 5. Migration V1

- V1 (`commande.json` + `commande.sig.json`) : lisible en TEST pour les vecteurs.
- V1 en PRODUCTION : refusé avant toute vérification de clé.
- Aucune migration automatique V1 → V2 ; une commande V2 doit être réémise.
- Les missions TEST existantes ne sont pas converties.

---

## 6. Tests d'acceptation

- V2 valide → `VERIFIED` après déchiffrement et contrôle.
- V1 en PRODUCTION → refus explicite.
- V1 en TEST → lisible.
- champ inconnu → refus, champ nommé.
- SIRET invalide / Luhn faux → refus.
- `role=AUTRE` sans `roleOther` → refus.
- sites vides ou > 10 → refus.
- téléphone invalide → refus.
- fichier > 64 Kio → refus.
- JSON invalide → refus.
- digest modifié après activation → `ORDER_CHANGED_AFTER_ACTIVATION`.
- liaison `audit_id`/`key_a_id` absente → mission incomplète, pas de succès inventé.
