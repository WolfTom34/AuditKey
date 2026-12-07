# Cérémonie de clé — qualification EC

Statut : procédure, 7 décembre 2026.
Portée : signature Ed25519 des fichiers `qualification/<os>.json`.

---

## 1. Autorités

| Élément | Règle |
|---|---|
| Algorithme | Ed25519 détaché |
| Domaine | `AAK-EC-QUALIFICATION-V1` |
| Clé privée | Hors ligne, jamais dans le dépôt, support chiffré |
| Clé publique | Épinglée dans `src-tauri/src/qualification_keys.rs` |
| Environnements | TEST et PRODUCTION séparés |
| Rotation | Annuelle ou sur compromission ; anciennes clés conservées pour vérifier l’historique |

---

## 2. Génération

```bash
scripts/ec-qualification-key-ceremony.sh generate \
  alliance-qualification-2026-01 PRODUCTION \
  /secure/offline/alliance-qualification-2026-01.pem
```

La commande :

1. génère la clé privée Ed25519 hors ligne (`0600`) ;
2. calcule la clé publique ;
3. ajoute une entrée à `docs/ALIGNMENT-V3/qualification-keys.toml`.

Puis épingler la clé publique :

```bash
scripts/provision-ec-qualification-key.sh \
  alliance-qualification-2026-01 <64-hex>
```

Rebuilder le binaire : la clé est désormais dans `qualification_keys.rs`.

---

## 3. Signature

```bash
scripts/ec-qualification-key-ceremony.sh sign \
  alliance-qualification-2026-01 \
  /secure/offline/alliance-qualification-2026-01.pem \
  macos qualification/macos.json
```

Produit `qualification/macos.sig.json` :

```json
{
  "keyId": "alliance-qualification-2026-01",
  "domain": "AAK-EC-QUALIFICATION-V1",
  "signature": "<base64>",
  "sha256": "<64 hex>"
}
```

Le JSON et la signature sont copiés sur la Clé A dans `qualification/`.

---

## 4. Vérification runtime

1. la clé `keyId` doit être épinglée et active ;
2. le domaine doit être exact ;
3. le SHA-256 déclaré doit correspondre aux octets du JSON ;
4. la signature Ed25519 doit être valide ;
5. le JSON doit respecter le schéma par action ;
6. le digest SHA-256 est stocké dans le snapshot v12 et doit être identique à la réouverture.

Un seul de ces contrôles en échec ⇒ toutes les EC sont refusées en PRODUCTION.

---

## 5. Rotation et révocation

- Ajouter la nouvelle clé, conserver l’ancienne pendant sa période de validité.
- Une clé compromise est retirée du registre épinglé ; les qualifications signées avec
  elle sont refusées.
- Toute rotation exige une nouvelle signature des fichiers de qualification et un nouveau
  digest de mission.
