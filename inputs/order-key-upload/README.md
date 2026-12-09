# Fixtures H3 — upload de clé publique

Ces fichiers sont fictifs et ne contiennent aucune clé réelle, aucun mot de passe et
aucune identité client. Ils servent à tester l'endpoint `POST /api/order-key-upload`.

- `valid.json` : requête valide.
- `unknown-field.json` : champ interdit `password` → `400`.
- `bad-public-key.json` : clé en majuscules → `400`.
- `bad-identity.json` : base64 invalide → `400`.
- `wrong-order.json` : forme valide mais `orderId` non lié au token → `409` avec un token
  émis pour `AAK-2026-0001`.

Le validateur local est `scripts/check-order-key-upload-fixtures.py`.
