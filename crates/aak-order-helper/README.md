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

## Envoi au site

Le helper peut envoyer la clé publique et l'identité chiffrée au site avec un code
d'envoi à usage unique. L'URL est configurée à la compilation :

```bash
AAK_ORDER_UPLOAD_URL="https://<site>/api/order-key-upload" \
  cargo build -p aak-order-helper --release
```

Ou à l'exécution pour un test :

```bash
AAK_ORDER_UPLOAD_URL="https://<site>/api/order-key-upload" \
  ./target/release/aak-order-helper
```

Sans URL configurée, le bouton affiche un message et la clé publique reste copiable pour
un collage manuel. Contrat : `docs/ALIGNMENT-V3/ORDER-KEY-UPLOAD-CONTRACT.md`.

## Release

```bash
./scripts/build-order-helper.sh
./scripts/generate-sbom.sh
./scripts/check-order-helper-release.sh --prepare
```

Le bundle produit est **non signé** (`UNSIGNED_DEV`) et destiné à la distribution par le
site uniquement. Le gate `--release` exige une signature vérifiée et échoue tant que les
certificats Apple/Windows ne sont pas disponibles.

## Tests UI

```bash
npm --prefix crates/aak-order-helper/ui-tests ci --ignore-scripts
npm --prefix crates/aak-order-helper/ui-tests test
```

## État

H2 : GUI minimale livrée, 9 tests UI verts, bundle release dev reconstruit.
H3 : client d'envoi et contrat livrés ; l'endpoint site reste à implémenter.
Les bundles sont **non signés** : signature/notarisation, packaging de release et acceptance
restent en H4/H6. La validation visuelle reste à faire.
