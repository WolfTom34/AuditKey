# Décision D13 — Politique de signature Alliance

Statut : **validée par le porteur produit le 2 décembre 2026**, en attente de
signature/approbation Alliance.

| Sujet | Décision |
|---|---|
| Algorithme | Ed25519 détaché, `key_id`, domaine `AAK-ORDER-V1` |
| Ancre | Clés publiques épinglées dans le binaire, TEST/PROD séparées |
| Rotation | Annuelle ou sur compromission ; anciennes clés vérifiantes pendant leur validité |
| Absence | Bloquante en PRODUCTION, tolérée en TEST (`ABSENT`) |
| Format politique | Markdown + `order-keys.toml` + PDF signé pour approbation |
| Livraison | `order/commande.json` + `order/commande.sig.json` sur Clé A |
| Clé privée | Jamais dans le dépôt ; HSM ou poste hors ligne, double contrôle |

Références : `ORDER-SIGNING-POLICY.md`, `ORDER-FILE-CONTRACT.md`, `key-ceremony.md`.
