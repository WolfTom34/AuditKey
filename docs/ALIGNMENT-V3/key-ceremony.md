# Cérémonie de clé — commande signée Alliance (legacy O2)

Statut : **legacy O2 optionnel**. B1 est le chemin PRODUCTION (`commande.age` +
`order-identity.age`) et ne nécessite aucune clé Alliance. Cette procédure ne s'applique
que si O2 est explicitement réactivé pour le format clair TEST/legacy ; elle n'est pas
un prérequis de R6 ni de la release B1.

## 1. Génération

- HSM dédié, ou poste hors ligne dédié avec chiffrement disque.
- Algorithme : Ed25519.
- `key_id` : `alliance-order-<année>-<séquence>`.
- Aucune clé privée sur un laptop, dans le dépôt, dans un ticket ou dans un chat.

## 2. Enregistrement de la clé publique

```bash
openssl pkey -in order-key.pem -pubout -outform DER | tail -c 32 | xxd -p -c 32
```

Ajouter la valeur dans `order-keys.toml` avec `environment = "PRODUCTION"`,
`status = "ACTIVE"`, `not_before`, `not_after`, puis vérifier la cohérence :

```bash
./scripts/check-order-keys.sh --require-production
```

## 3. Signature d’une commande

1. Valider la commande et produire `commande.json` (octets exacts).
2. Construire le message :
   `AAK-ORDER-V1\0<key_id>\0<commande.json>`.
3. Signer avec la clé privée.
4. Produire `commande.sig.json` avec `key_id`, `algorithm`, `signature_b64`.
5. Hasher les deux fichiers et consigner le journal de signature.

## 4. Test

- Utiliser la clé `test-order-2026-01` et les vecteurs de `test-vectors/`.
- Vérifier le vecteur valide, l’altéré et la clé inconnue.
- Ne jamais utiliser la clé TEST en PRODUCTION.

## 5. Rotation

- Annuelle ou sur compromission.
- Nouvelle clé publiée dans une release qui contient l’ancienne et la nouvelle.
- Les commandes signées avant la rotation restent vérifiables avec l’ancienne clé
  pendant sa période de validité.

## 6. Révocation / compromission

- Retirer la clé de la liste active dans la release suivante.
- Publier une note de sécurité et une nouvelle clé.
- Ne pas réécrire les commandes historiques ; signaler les vérifications ambiguës.

## 7. Ce qui n’est jamais dans le dépôt

- Clé privée, seed, `.p12`, `.pfx`, mot de passe HSM.
- Le dépôt ne contient que les clés publiques, les vecteurs et les procédures.
