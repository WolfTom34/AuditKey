# Décision D19 — B1 remplace O2 en PRODUCTION

Statut : **validée par le porteur produit**, 10 décembre 2026.
Références : `ORDER-PROTECTION-CONTRACT.md`, `DECISIONS-D9-D12.md` (avenant B1),
`R6-PILOT-RUNBOOK.md`.

## Décision

1. Le chemin PRODUCTION de la commande est **B1** :
   - `order/commande.age` chiffré vers la clé publique AAK ;
   - `order/order-identity.age` chiffré par le mot de passe de la Clé A ;
   - le format clair `commande.json` + `commande.sig.json` est refusé en PRODUCTION.
2. **Aucune clé Alliance n'est requise** pour B1 : pas de cérémonie, pas de
   `provision-order-key.sh`, pas de clé épinglée PRODUCTION, pas de vérification de
   signature à l'activation.
3. O2 et sa clé Ed25519 sont **legacy TEST** : conservés pour les vecteurs de test et une
   éventuelle réactivation explicite, hors gate B1/R6.
4. Les statuts `PRODUCTION_KEY_MISSING` et `TEST_KEY_IN_PRODUCTION` restent de la défense
   en profondeur, mais ne sont pas atteignables dans le flux B1 puisque le format clair est
   refusé avant toute vérification de clé.

## Modèle de confiance

B1 assure la **confidentialité** et l'intégrité locale, pas la provenance cryptographique.
La confiance repose sur :

- le site/upload authentifié qui remet la clé publique de manière one-time ;
- la Clé A livrée de confiance et son identité `order-identity.age` ;
- la liaison `audit_id` / `envelope_id` / `key_a_id` et le digest conservé après activation.

Le contrat B1 documente explicitement qu'une personne possédant la clé publique peut
produire un `commande.age` valide, et que le digest détecte une modification après activation
mais pas une falsification antérieure. Ce résidu est **accepté** pour la V1.

## Conséquences

- `scripts/r6-preflight.sh` ne contrôle plus de clé Alliance ; il vérifie la présence de la
  commande B1 (ou marque la confirmation manuelle).
- `O2-PRODUCTION-CHECKLIST.md`, `key-ceremony.md`, `ORDER-SIGNING-POLICY.md`,
  `ORDER-FILE-CONTRACT.md`, `DECISIONS-D13.md` sont marqués legacy O2.
- `order_keys.rs` et `order-keys.toml` restent avec la clé TEST uniquement ; une clé
  PRODUCTION vide est correcte.
- Une réactivation O2 exigerait une nouvelle décision, une cérémonie et un rebuild.
