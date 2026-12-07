# Contrat de protection de la commande dans l'application AAK

Statut : **D1–D3 implémentés le 7 décembre 2026** ; acceptance manuelle et build Windows
à faire. Remplace `ORDER-FILE-CONTRACT.md` pour les commandes chiffrées ; l'ancien contrat
signé reste lisible en TEST.

## 1. Fichiers sur la Clé A

```text
order/
  commande.age             # commande chiffrée vers la clé publique AAK
  order-identity.age       # identité AAK chiffrée par le mot de passe
```

Aucun `commande.json` en clair n'est requis en PRODUCTION.

## 2. Chargement dans l'application

À l'ouverture, l'application :

1. détecte `order/commande.age` ;
2. vérifie la présence de `order/order-identity.age` ;
3. retourne `ORDER_PASSPHRASE_REQUIRED` sans tenter de déchiffrer ;
4. n'autorise pas l'activation.

L'utilisateur saisit le mot de passe dans `SECRET_UI` (purpose `ORDER_PASSPHRASE`). Le
noyau :

1. lit le handle une seule fois dans le slab ;
2. déchiffre l'identité avec age/scrypt ;
3. déchiffre `commande.age` ;
4. parse `AAK-ORDER-V1` ;
5. vérifie `audit_id`, `envelope_id`, `key_a_id` ;
6. zéroïse le slot et le JSON clair ;
7. remplace l'état par `VERIFIED` ou l'erreur explicite.

## 3. Statuts

| Statut | Signification |
|---|---|
| `ORDER_PASSPHRASE_REQUIRED` | Fichiers chiffrés présents, mot de passe demandé |
| `ORDER_IDENTITY_MISSING` | `order-identity.age` absent |
| `ORDER_DECRYPT_FAILED` | Mot de passe incorrect ou ciphertext altéré |
| `ORDER_INVALID_SCHEMA` | JSON déchiffré invalide |
| `ORDER_MISMATCH` | IDs mission/enveloppe/clé incohérents |
| `ORDER_PLAINTEXT_REFUSED` | Format clair refusé en PRODUCTION |
| `ORDER_CHANGED_AFTER_ACTIVATION` | Ciphertext ou identité modifié après activation |

L'activation exige `VERIFIED`. `ABSENT` reste toléré en TEST uniquement.

## 4. Mode de protection

`OrderProtectionMode` :

- `NONE` : aucun fichier ;
- `SIGNED_LEGACY` : ancien format signé, TEST seulement ;
- `ENCRYPTED_AGE` : commande chiffrée.

## 5. Persistance et secrets

- Le mot de passe n'est jamais écrit dans le snapshot, les logs ou le rapport.
- Le JSON clair n'est jamais écrit sur disque par l'application.
- L'identité et le clair sont zéroïsés après usage.
- Le digest de suivi combine le ciphertext et l'identité chiffrée.
- Le snapshot ne contient ni le nom du dirigeant ni le contenu de la commande.

## 6. Compatibilité

- **TEST** : l'ancien `commande.json` + `commande.sig.json` reste accepté.
- **PRODUCTION** : seul `commande.age` est accepté. Un ordre en clair produit
  `ORDER_PLAINTEXT_REFUSED`.
- Le chemin chiffré est prioritaire si les deux formats coexistent.

## 7. Lien avec le helper et le site

```text
Helper / navigateur
  └─ génère order-public.age + order-identity.age + recovery.json
       └─ le site chiffre commande.json vers order-public.age
            └─ Clé A : commande.age + order-identity.age
                 └─ application AAK : déchiffrement à l'activation
```

Le helper et le contrat d'upload sont décrits dans `UX-COMMANDE.md` et
`ORDER-KEY-UPLOAD-CONTRACT.md`.

## 8. Tests

- [x] Commande chiffrée → `ORDER_PASSPHRASE_REQUIRED`.
- [x] Bon mot de passe → `VERIFIED` + récapitulatif.
- [x] Mauvais mot de passe → `ORDER_DECRYPT_FAILED`.
- [x] Identité absente → `ORDER_IDENTITY_MISSING`.
- [x] Ciphertext altéré → `ORDER_DECRYPT_FAILED`.
- [x] IDs incohérents → `ORDER_MISMATCH`.
- [x] Format clair en PRODUCTION → `ORDER_PLAINTEXT_REFUSED`.
- [x] Redémarrage : le mot de passe est redemandé, puis le déchiffrement réussit.
- [x] Snapshot sans nom du dirigeant ni mot de passe.
- [x] UI : bouton « Déverrouiller la commande », erreurs, absence d'activation.
- [ ] Acceptance manuelle macOS/Windows.
- [ ] Build Windows.

## 9. Hors périmètre

- Site web et endpoint d'upload (H3 côté site).
- Signature/notarisation du helper (H4).
- Protection du rapport et des sidecars PDF/JSON/MD.
- Clé Alliance de production.
