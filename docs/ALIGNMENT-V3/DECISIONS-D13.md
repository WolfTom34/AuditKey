# Décision D13 — Politique de signature Alliance (legacy O2)

Statut : **legacy O2** — validée pour l'ancien format clair signé ; remplacée en
PRODUCTION par B1 (`ORDER-PROTECTION-CONTRACT.md`), qui ne vérifie aucune signature
Alliance. Conservée pour les vecteurs TEST et une éventuelle réactivation O2 explicite.

| Sujet | Décision |
|---|---|
| Algorithme | Ed25519 détaché, `key_id`, domaine `AAK-ORDER-V1` |
| Ancre | Clés publiques épinglées dans le binaire, TEST/PROD séparées |
| Rotation | Annuelle ou sur compromission ; anciennes clés vérifiantes pendant leur validité |
| Absence | Bloquante uniquement si O2 legacy est réactivé ; B1 ne vérifie pas de signature (`ABSENT` legacy/TEST) |
| Format politique | Markdown + `order-keys.toml` + PDF signé pour approbation |
| Livraison | `order/commande.json` + `order/commande.sig.json` sur Clé A |
| Clé privée | Jamais dans le dépôt ; HSM ou poste hors ligne, double contrôle |

Références : `ORDER-SIGNING-POLICY.md`, `ORDER-FILE-CONTRACT.md`, `key-ceremony.md`.
