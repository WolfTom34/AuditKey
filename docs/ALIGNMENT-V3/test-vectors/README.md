# Vecteurs de test — commande signée (legacy O2)

> Ces vecteurs ne concernent que le format clair TEST. B1 est le chemin PRODUCTION
> (`commande.age`), sans signature Alliance.

Clé TEST : `test-order-2026-01`
Clé publique : `1358e2ce6a33ec7e7198a5cbb2d423a9db6ade6c8535b2d22c0ace9b436f145d`

## Cas

| Dossier | Attendu |
|---|---|
| `valid/` | signature valide |
| `tampered/` | `INVALID_SIGNATURE` |
| `unknown-key/` | clé inconnue rejetée |

## Vérification manuelle

```bash
printf 'AAK-ORDER-V1\0test-order-2026-01\0' > msg.bin
cat valid/commande.json >> msg.bin
python3 - <<'PY2'
import base64, json
sig = json.load(open('valid/commande.sig.json'))['signature_b64']
open('sig.bin', 'wb').write(base64.b64decode(sig))
PY2
openssl pkeyutl -verify -pubin -inkey test-order-2026-01.pub.pem \
  -rawin -in msg.bin -sigfile sig.bin
```

La clé privée TEST a été détruite après génération ; ces vecteurs sont statiques.
