# AAK Order Helper

Petite application Tauri qui protège une commande côté client :

- génère une identité X25519 AAK ;
- génère un mot de passe de commande (43 caractères base64url) ;
- chiffre l'identité avec ce mot de passe (age/scrypt) ;
- écrit `recovery.json`, `order-public.age` et `order-identity.age` ;
- affiche la clé publique et le kit de récupération.

Aucune clé privée ni mot de passe n'est transmis au réseau.

## Construire

```bash
cargo build -p aak-order-helper
```

## Lancer

```bash
cargo run -p aak-order-helper
```

Le helper écrit dans :

```text
~/Downloads/AAK-Order-<order_id>/
  recovery.json
  order-public.age
  order-identity.age
```

Sous macOS, le dossier `Téléchargements` est utilisé ; sous Windows, le dossier
`Downloads` de l'utilisateur.

## Sécurité

- `recovery.json` contient le mot de passe : permissions `0600`, à conserver hors de la
  Clé A.
- `order-identity.age` est chiffré ; permissions `0600`.
- `order-public.age` est public (`0644`).
- Aucun réseau, aucune télémétrie, aucun auto-update.
- Le mot de passe n'est jamais journalisé.

## État

H2 : GUI minimale livrée ; `cargo build` et bundles `.app`/DMG (debug et release) construits.
Les bundles sont **non signés** : signature/notarisation, packaging de release et upload
one-time token restent en H3/H4 (voir `docs/PLAN-ORDER-HELPER.md`). Les tests UI automatisés
et la validation visuelle restent à faire.
