# Contrat d'envoi de la clé publique de commande

Statut : **H3 — contrat validé pour l'implémentation**. Le site doit implémenter
l'endpoint ; le helper desktop et le CLI sont livrés côté AAK.

## 1. Objet

Le client génère localement une identité X25519 et une identité chiffrée. Le helper envoie
au site **uniquement** :

- l'identifiant de commande ;
- la clé publique `age1…` ;
- l'identité chiffrée en base64 ;
- la version du helper.

Le mot de passe, la clé privée et le JSON de commande ne sont **jamais** transmis.

## 2. Endpoint

```text
POST https://<site>/api/order-key-upload
Authorization: Bearer <one_time_token>
Content-Type: application/json
```

L'URL exacte est fixée à la compilation du helper via `AAK_ORDER_UPLOAD_URL` (ou à
l'exécution pour les tests). Aucun domaine de production n'est codé en dur dans le dépôt.

## 3. Requête

```json
{
  "orderId": "AAK-2026-0001",
  "publicKey": "age1…",
  "encryptedIdentityB64": "…",
  "helperVersion": "0.1.0"
}
```

Contraintes :

| Champ | Contrainte |
|---|---|
| `orderId` | 1–128 caractères, `[A-Za-z0-9._-]` |
| `publicKey` | `age1…`, ≤ 128 caractères, bech32 minuscule |
| `encryptedIdentityB64` | base64 standard, ≤ 4096 caractères, non vide |
| `helperVersion` | chaîne ≤ 32 caractères |
| Corps total | ≤ 8 KiB |

Le serveur rejette les champs inconnus ou les types incorrects.

## 4. Réponses

| Code | Signification |
|---|---|
| `204` | Clé acceptée et stockée |
| `200`/`201` | Variante acceptée (compatibilité) |
| `400` | JSON ou champ invalide |
| `401`/`403` | Token absent, invalide, expiré ou déjà utilisé avec un autre payload |
| `409` | Commande incohérente avec le token |
| `413` | Corps trop volumineux |
| `415` | Content-Type incorrect |
| `429` | Trop de tentatives |
| `5xx` | Erreur serveur ; le client peut réessayer avec le même token si le payload est identique |

## 5. Token one-time

- Généré par le site, 32 octets CSPRNG, base64url sans bourrage (43 caractères) ou opaque
  jusqu'à 512 caractères.
- Lié au compte et à la commande.
- TTL : **15 minutes**.
- Usage unique.
- Stocké **haché** (SHA-256) côté serveur ; jamais en clair dans les logs.
- Comparaison en temps constant.
- Transmis uniquement dans l'en-tête `Authorization`, jamais dans l'URL.

### 5.1 Idempotence après incident

Le serveur doit passer le token à `USED` dans la même transaction que le stockage de la clé.

- Même token + même payload après succès → `200`/`204` (idempotent).
- Même token + payload différent → `409`.
- Token expiré → `401`.
- Token inconnu → `401`.

Cela évite qu'une coupure réseau après stockage produise un `UNKNOWN` irréversible côté
client.

## 6. Sécurité serveur

- HTTPS obligatoire, HSTS.
- Limite de taille avant parsing complet.
- Rate limiting par compte, commande et IP.
- Aucun token, mot de passe ou clé privée dans les logs.
- La clé publique et l'identité chiffrée peuvent être journalisées sous forme de hash ou
  d'identifiant, pas en clair si les journaux sont exportés.
- Le serveur ne peut pas déchiffrer l'identité : il ne reçoit pas le mot de passe.
- Le stockage associe `orderId`, `publicKey`, `encryptedIdentityB64`, `helperVersion`,
  `receivedAt`, `tokenHash`.

## 7. Côté helper

- Champ « Code d'envoi ».
- Bouton « Envoyer au site ».
- Message de succès ou d'erreur explicite.
- En cas d'échec : la clé publique reste copiable pour un collage manuel.
- Aucun mot de passe dans la requête.
- URL non configurée → message « Envoi non configuré ; copiez la clé publique ».

## 8. Tests d'acceptance

- [ ] Token valide → `204`, clé stockée.
- [ ] Token expiré → `401`.
- [ ] Token réutilisé avec le même payload → `200`/`204`.
- [ ] Token réutilisé avec un payload différent → `409`.
- [ ] Mauvais `orderId` → `409`.
- [ ] Corps > 8 KiB → `413`.
- [ ] `publicKey` malformée → `400`.
- [ ] `encryptedIdentityB64` invalide → `400`.
- [ ] Requête HTTP → refusée.
- [ ] Aucun mot de passe/clé privée dans les logs.
- [ ] Le helper affiche un message clair dans chaque cas.

## 9. Hors périmètre

- Génération du token côté site (UI/API compte).
- Stockage de la clé côté base de données.
- Réémission d'une Clé A.
- Rotation d'identité.
