# Contrat de protection de la commande dans l'application AAK

Statut : **D1–D3 implémentés le 7 décembre 2026** ; acceptance manuelle et build Windows
à faire. Remplace `ORDER-FILE-CONTRACT.md` pour les commandes chiffrées ; l'ancien contrat
signé reste lisible en TEST.

> **D24 (10 décembre 2026)** : le schéma PRODUCTION devient `AAK-ORDER-V2` avec un bloc
> `company` obligatoire. Voir `ORDER-V2-CONTRACT.md`. V1 reste TEST uniquement.

## 1. Fichiers sur la Clé A

```text
order/
  commande.age             # commande chiffrée vers la clé publique AAK
  order-identity.age       # identité AAK chiffrée par le mot de passe
```

Aucun `commande.json` en clair n'est requis en PRODUCTION.

### 1.1 Provenance (B1)

La protection B1 assure la **confidentialité**, pas la provenance :

- aucune signature Alliance, aucune clé de signature épinglée pour `commande.age` ;
- toute personne possédant la clé publique peut produire un `commande.age` valide ;
- `order-identity.age` est l'ancre de confiance locale, mais elle peut être remplacée
  par un adversaire capable d'écrire sur la Clé A ;
- le digest détecte une modification après activation, pas une falsification
  antérieure à l'activation ;
- la chaîne de build et la Clé A livrée sont supposées de confiance
  (`UX-COMMANDE.md` §1 et §9).

`ORDER-SIGNING-POLICY.md` et `ORDER-FILE-CONTRACT.md` décrivent uniquement le format
TEST hérité, conservé pour compatibilité.

## 2. Chargement dans l'application

À l'ouverture, l'application :

1. détecte `order/commande.age` ;
2. vérifie la présence de `order/order-identity.age` ;
3. retourne `ORDER_PASSPHRASE_REQUIRED` sans tenter de déchiffrer ;
4. n'autorise pas l'activation.

L'utilisateur saisit le mot de passe dans `SECRET_UI` (purpose `ORDER_PASSPHRASE`,
1 à 64 octets). Le noyau :

1. vérifie que la commande est chiffrée et n'est pas déjà `VERIFIED` ;
2. lit le handle une seule fois dans le slab ;
3. déchiffre l'identité avec age/scrypt ;
4. déchiffre `commande.age` ;
5. parse `AAK-ORDER-V1` ;
6. vérifie `audit_id`, `envelope_id`, `key_a_id` ;
7. zéroïse le slot et le JSON clair ;
8. remplace l'état par `VERIFIED` ou l'erreur explicite, puis compare le digest
   conservé à l'activation.

Le déverrouillage reste possible après l'activation, jusqu'à la clôture. Le bandeau
« Déverrouiller la commande » est visible dans toutes les phases concernées ; il permet
de restaurer le récapitulatif et de rejouer le contrôle `ORDER_CHANGED_AFTER_ACTIVATION`
après un redémarrage.

## 3. Statuts

| Statut émis | Signification |
|---|---|
| `VERIFIED` | Déchiffrement et liaison valides |
| `ABSENT` | Aucun fichier de commande |
| `INCOMPLETE` | Paire legacy incomplète |
| `INVALID_SIGNATURE` | Signature legacy invalide |
| `INVALID_SCHEMA` | JSON déchiffré invalide |
| `MISMATCH` | IDs mission/enveloppe/clé incohérents |
| `UNREADABLE` | Fichier illisible, trop volumineux ou non régulier |
| `UNKNOWN_KEY` | `key_id` legacy inconnu |
| `PRODUCTION_KEY_MISSING` | Aucune clé PRODUCTION legacy épinglée |
| `TEST_KEY_IN_PRODUCTION` | Clé TEST legacy refusée en PRODUCTION |
| `ORDER_CHANGED_AFTER_ACTIVATION` | Ciphertext ou identité modifié après activation |
| `ORDER_PASSPHRASE_REQUIRED` | Fichiers chiffrés présents, mot de passe demandé |
| `ORDER_IDENTITY_MISSING` | `order-identity.age` absent |
| `ORDER_DECRYPT_FAILED` | Mot de passe incorrect ou ciphertext altéré |
| `ORDER_PLAINTEXT_REFUSED` | Format clair refusé en PRODUCTION |

`PRODUCTION_KEY_MISSING` et `TEST_KEY_IN_PRODUCTION` ne sont plus atteignables :
le format clair est refusé avant toute vérification de clé. Ils restent définis comme
défense en profondeur du vérificateur legacy.

L'activation exige `VERIFIED`. `ABSENT` reste toléré en TEST uniquement.

## 4. Mode de protection

`OrderProtectionMode` :

- `NONE` : aucun fichier ;
- `SIGNED_LEGACY` : ancien format signé, TEST seulement ;
- `ENCRYPTED_AGE` : commande chiffrée.

## 5. Persistance et secrets

- Le mot de passe n'est jamais écrit dans le snapshot, les logs ou le rapport.
- Le JSON clair n'est jamais écrit sur disque par l'application.
- La saisie est limitée à 64 octets par le slab ; le mot de passe généré fait
  43 caractères base64url.
- L'identité et le clair sont zéroïsés après usage ; la garantie zeroize de
  `x25519-dalek` est épinglée dans `aak-order-keygen`.
- Un handle est à usage unique : le relancer après consommation échoue avec
  `InvalidSecretHandle`.
- Le digest de suivi combine le ciphertext et l'identité chiffrée.
- Le snapshot ne contient ni le nom du dirigeant ni le contenu de la commande.

## 6. Compatibilité

- **TEST** : l'ancien `commande.json` + `commande.sig.json` reste accepté.
- **PRODUCTION** : seul `commande.age` est accepté. Un ordre en clair produit
  `ORDER_PLAINTEXT_REFUSED`.
- Le chemin chiffré est prioritaire si les deux formats coexistent.
- Aucune signature n'est vérifiée sur le chemin chiffré : voir §1.1.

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
- [x] IDs incohérents → `MISMATCH`.
- [x] Format clair en PRODUCTION → `ORDER_PLAINTEXT_REFUSED`.
- [x] Commande chiffrée acceptée en PRODUCTION → `ORDER_PASSPHRASE_REQUIRED` puis `VERIFIED`.
- [x] Redémarrage avant activation : mot de passe redemandé, déchiffrement réussi.
- [x] Redémarrage après activation : déverrouillage possible, `VERIFIED`, digest inchangé.
- [x] Ciphertext remplacé après activation → `ORDER_CHANGED_AFTER_ACTIVATION`.
- [x] Handle réutilisé → `InvalidSecretHandle`.
- [x] Snapshot sans nom du dirigeant ni mot de passe.
- [x] UI : bouton « Déverrouiller la commande », erreurs, absence d'activation,
      bandeau de déverrouillage après activation.
- [ ] Acceptance manuelle macOS/Windows.
- [ ] Build Windows.

## 9. Hors périmètre

- Site web et endpoint d'upload (H3 côté site).
- Signature/notarisation du helper (H4).
- Protection du rapport et des sidecars PDF/JSON/MD.
- Clé Alliance de production.
