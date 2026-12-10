# Kit de conformité — upload de clé publique de commande

Statut : **prêt pour l'implémentation du site** (H3). Aucun serveur n'est fourni ici.
Contrat de référence : `ORDER-KEY-UPLOAD-CONTRACT.md`.

## 1. But

Permettre au site d'être testé contre des requêtes et des attentes explicites, sans
inventer de comportement côté client. Les fixtures sont fictives : aucune clé réelle,
aucun mot de passe, aucune identité client.

## 2. Fixtures

```text
inputs/order-key-upload/
  valid.json
  unknown-field.json
  bad-public-key.json
  bad-identity.json
  wrong-order.json
  README.md
```

| Fixture | Requête | Attente |
|---|---|---|
| `valid.json` | token valide, `orderId` lié | `204` (ou `200`/`201`) |
| `unknown-field.json` | champ `password` en plus | `400`, refus avant stockage |
| `bad-public-key.json` | clé `AGE1…` majuscule | `400` |
| `bad-identity.json` | base64 invalide | `400` |
| `wrong-order.json` | `orderId` non lié au token | `409` |
| corps > 8 KiB | généré par le test | `413` |
| `Content-Type: text/plain` | — | `415` |
| HTTP au lieu de HTTPS | — | refus / redirection interdite |
| token expiré | — | `401` |
| token réutilisé, payload identique | — | `200`/`204` idempotent |
| token réutilisé, payload différent | — | `409` |

## 3. Validateur local

```bash
python3 scripts/check-order-key-upload-fixtures.py
```

Le script vérifie uniquement la forme des fixtures contre le contrat (taille, schéma,
publicKey, base64, champs inconnus) ; il ne remplace pas les tests HTTP du site.

## 4. Tests HTTP manuels

Avec un token neuf fourni par le site :

```bash
curl -i -X POST "https://<site>/api/order-key-upload" \
  -H "Authorization: Bearer $TOKEN" \
  -H "Content-Type: application/json" \
  --data @inputs/order-key-upload/valid.json
```

Attendu : `204`, puis le même token et le même payload → `200`/`204`.

Avec un token neuf, `password` ajouté → `400`. Avec un token neuf lié à une autre
commande, `wrong-order.json` → `409`.

## 5. Contrôles de sécurité

- HTTPS/HSTS obligatoire ; pas de token dans l'URL.
- Token 32 octets CSPRNG, TTL 15 min, stocké haché, comparaison en temps constant.
- Token consommé dans la même transaction que le stockage de la clé.
- Corps limité avant parsing complet ; champs inconnus refusés.
- Aucun mot de passe, clé privée, token ou identité en clair dans les logs exportés.
- Le serveur ne peut jamais déchiffrer `encryptedIdentityB64`.

## 6. Ce qui reste côté site

- Endpoint, stockage, émission des tokens, rate limiting, journalisation.
- Pipeline qui chiffre `commande.json` vers la clé publique et écrit
  `order/commande.age` + `order/order-identity.age` sur la Clé A.
- Tests d'acceptance listés dans `ORDER-KEY-UPLOAD-CONTRACT.md` §8.
