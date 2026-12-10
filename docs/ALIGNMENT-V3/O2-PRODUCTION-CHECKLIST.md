# O2 — Checklist de passage en PRODUCTION (format signé legacy)

Statut : **legacy TEST — n'est plus une condition de release B1**. Conservée uniquement
pour une éventuelle signature Alliance future. Le chemin PRODUCTION retenu est B1 :
`order/commande.age` + `order/order-identity.age`, sans signature Alliance.

> **Clarification du 9 décembre 2026** — O2 désigne ici le vérificateur signé
> `commande.json` + `commande.sig.json`. Le point ouvert `O2` de `UX-COMMANDE.md`
> (« format de récupération ») est distinct et déjà tranché : un seul `recovery.json`.
> En PRODUCTION B1, le format clair est refusé avant toute vérification de clé ; les
> statuts `TEST_KEY_IN_PRODUCTION` et `PRODUCTION_KEY_MISSING` restent définis comme
> défense en profondeur mais ne sont plus atteignables.

## 1. Cérémonie Alliance

- [ ] Clé Ed25519 générée dans le HSM ou le poste hors ligne.
- [ ] `key_id` PRODUCTION attribué.
- [ ] Clé publique extraite, 64 hex.
- [ ] Clé privée sauvegardée selon `key-ceremony.md`, jamais dans le dépôt.
- [ ] Double contrôle et journal de cérémonie signés.

## 2. Provisionnement AAK

```bash
./scripts/provision-order-key.sh alliance-order-2026-01 <64-hex>
```

Cela met à jour `src-tauri/src/order_keys.rs`. Rebuild obligatoire.

## 3. Échantillon PRODUCTION

- [ ] `order/commande.json` réel, données client réelles.
- [ ] `order/commande.sig.json` signé avec la clé PRODUCTION.
- [ ] `audit_id`, `envelope_id`, `key_a_id` concordent avec la mission.
- [ ] Le fichier n'est pas un exemple TEST.

## 4. Vérification

- [ ] L'application affiche `VERIFIED` et le récapitulatif entreprise.
- [ ] Un fichier altéré affiche `INVALID_SIGNATURE`.
- [ ] Une clé TEST en PRODUCTION affiche `TEST_KEY_IN_PRODUCTION`.
- [ ] Une clé absente affiche `PRODUCTION_KEY_MISSING`.
- [ ] L'activation est bloquée pour tout statut non `VERIFIED`.

## 5. Release

- [ ] `order-keys.toml` et `order_keys.rs` cohérents.
- [ ] `./scripts/check-order-keys.sh --require-production` vert.
- [ ] `./scripts/r6-preflight.sh` sans `BLOCKED`.
- [ ] SBOM et gate release incluent le binaire reconstruit.
- [ ] Aucune clé privée dans le dépôt.
- [ ] Preuve de signature Alliance archivée.

## 6. Rollback

- [ ] Ancienne clé conservée pour les commandes historiques.
- [ ] Nouvelle release avec l'ancienne et la nouvelle clé si rotation.
- [ ] Procédure de révocation testée.
