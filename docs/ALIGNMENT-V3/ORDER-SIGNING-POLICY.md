# Politique de signature des fichiers de commande

Statut : **héritée — s'applique uniquement au format TEST `commande.json` +
`commande.sig.json`**. Pour la V1 PRODUCTION, voir
`ORDER-PROTECTION-CONTRACT.md` (B1 : confidentialité age/X25519, sans signature).
Version : `AAK-ORDER-SIGNING-POLICY-V1`.

## 1. Objet

Définir qui signe le récapitulatif de commande, avec quelle clé, comment la conserver,
la révoquer et la renouveler, et comment l’application vérifie le fichier hors ligne.

## 2. Rôles

| Rôle | Responsabilité |
|---|---|
| Signataire Alliance | Exécute la signature après validation de la commande |
| Custodian clé Alliance | Conserve la clé privée (HSM ou poste hors ligne) |
| Security Officer AAK | Approuve l’ancre, la rotation et les révocations |
| Release Manager AAK | Épingle les clés publiques dans la release |
| Responsable produit | Approuve la politique |

## 3. Objet signé

- `order/commande.json`, octets exacts, schéma `AAK-ORDER-V1`.
- Signature détachée sur :
  `"AAK-ORDER-V1\0" || key_id || "\0" || payload`.
- Aucune canonicalisation JSON : le fichier livré est signé tel quel.

## 4. Profil de signature

- **Ed25519** détaché, encodage base64 dans `order/commande.sig.json`.
- `key_id` obligatoire, `algorithm = "ED25519"`.
- Une clé inconnue, TEST en PRODUCTION, expirée ou révoquée est refusée.

## 5. Ancre de confiance

- Les clés publiques sont **épinglées dans le binaire** via `order-keys.toml`.
- L’application ne lit jamais une clé publique depuis Clé A.
- Séparation stricte TEST / PRODUCTION.
- La politique elle-même peut être signée pour approbation, mais elle ne sert pas
  d’ancre à l’exécution.

## 6. Cycle de vie des clés

- Génération hors ligne ou dans un HSM, jamais sur un poste de développement.
- Double contrôle pour l’usage de la clé PRODUCTION.
- Sauvegarde chiffrée ou HSM redondant ; jamais dans le dépôt.
- Rotation annuelle ou sur compromission.
- Révocation par release ou paquet signé ; les anciennes clés restent vérifiantes
  pour les commandes historiques selon leur période de validité.
- Compromission : révocation immédiate, nouvelle clé, communication Alliance.

## 7. Livraison

```text
order/commande.json
order/commande.sig.json
```

Les deux fichiers sont livrés ensemble sur Clé A. Un seul fichier ⇒ `INCOMPLETE`.

## 8. Vérification et activation

| Statut | Effet |
|---|---|
| `VERIFIED` | récapitulatif affiché |
| `ABSENT` | bloqué en PRODUCTION ; toléré en TEST |
| `INCOMPLETE` | bloqué |
| `INVALID_SIGNATURE` | bloqué |
| `INVALID_SCHEMA` | bloqué |
| `MISMATCH` | bloqué |
| `UNREADABLE` | bloqué avec reprise manuelle |

Après activation, un changement de fichier produit
`ORDER_CHANGED_AFTER_ACTIVATION` et une réserve ; les données modifiées ne sont jamais
affichées.

## 9. Données

- Identité entreprise, dirigeant (nom/fonction), contrat, documents, offre.
- Pas d’e-mail/téléphone du dirigeant dans le payload V1.
- Stockage sur Clé A ; Backup B chiffrée ; purge avec la mission.
- Aucun secret, code ou hash OS dans le fichier.
- Journalisation : `order_id`, digest, statut, `key_id` ; jamais le payload complet.

## 10. Preuves

- Journal de signature Alliance (qui, quand, `key_id`, digest).
- Vecteurs de test : valide, altéré, clé inconnue.
- Digest du fichier et statut dans le rapport 9 sections.

## 11. Approbation et changements

Toute modification de cette politique passe par une nouvelle version datée, approuvée par
le responsable produit, le Security Officer AAK et Alliance. Les clés publiques sont
versionnées dans `order-keys.toml`.

## 12. Annexes

- `ORDER-FILE-CONTRACT.md` — schéma et enveloppe.
- `order-keys.toml` — clés publiques.
- `key-ceremony.md` — cérémonie et rotation.
- `test-vectors/` — jeux de test.
