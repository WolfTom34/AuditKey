# Acceptance H6 — pré-acceptance macOS (provisoire)

Statut : **provisoire, build non signé — ne constitue pas l'acceptance H6 finale.**
Date : 9 décembre 2026.
Machine : macOS 27.2.1 (26B131), Apple Silicon.

## 1. Périmètre couvert

- Gates automatisés : `./scripts/check-all.sh` vert.
- Suite Rust : `aak-tauri` 180 tests, `aak-core`, `aak-export` 27+13+2+1.
- UI cockpit : 140 tests ; UI helper : 9 tests.
- Kit de commande Desktop : round-trip octet pour octet.
- Publication U11 : packages interne/shareable, absence de sidecars clairs, remise
  shareable-only, Backup B v2, lecteur interne et CLI.
- Validation visuelle H2 du helper : acceptée le 8 décembre 2026 (build dev non signé).
- CI helper `release-order-helper` run `48356728044` : macOS et Windows verts, DMG macOS, MSI + NSIS Windows, SBOM portable et gate `--prepare` OK. Artefacts **non signés**, donc preuve de packaging seulement.

## 2. Preuves

```text
check-all=OK
order-kit-roundtrip=OK
commande.age      SHA-256 8367f27f76c49347d535cf0f993b9b8a5bbfd4197835e6417373931e8b344b56
order-identity.age SHA-256 dbd536a40cb15920e6a30677863e27bc96591b5d5efd2fd72a3d78e5f5d8a49e
commande.json     SHA-256 2c7c7523ea5e2dd5048b905fd7fd419ed19a2d38b3a3df5a4208ef1645f425a4
helper DMG (dev)  SHA-256 04f936fa0369b00dcf73b3e6580d24596af1f33db668f487e95fd505e64d0e99
```

## 3. Non couvert

- Site, endpoint H3, pipeline de commande réel.
- Navigateur et fallback WASM.
- Build signé/notarié Apple et Authenticode.
- Windows 11 26H2 `26300.9974` : le build CI Windows n’est pas une acceptance sur machine de référence.
- Parcours GUI manuel complet de l'application AAK sur une Clé A réelle.

## 4. Conditions pour l'acceptance H6 finale

1. H3 et le pipeline disponibles.
2. H4 macOS terminé : signature Developer ID, notarisation, `signature-proof.json`.
3. H4 Windows terminé : MSI + NSIS Authenticode.
4. Machine/VM Windows `26300.9974`.
5. Rejeu du parcours navigateur/helper → site → pipeline → Clé A → activation →
   rapport → export → Backup B → clôture.
6. Preuves `macos-27.2.1.json`, `windows-26h2.json`, `certificates.json`,
   `signature-proof.json`, `ci-proof.json`, hashes et ancre de release.

Tant que ces conditions ne sont pas réunies, ce document reste une **pré-acceptance
provisoire** et ne doit pas être présenté comme une preuve de release.
