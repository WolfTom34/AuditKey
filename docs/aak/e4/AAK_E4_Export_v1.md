# AAK E4 — Export T1–T7, age/X25519, PDF complet et lecteur T1.1

Version : 1.2 — 13 novembre 2026
Statut : **cœur, intégration Stage8, lecteur UI, remise TEST locale, profils age, PDF complet, T3-CORE et T3-R livrés en TEST** ; destinataire externe qualifié, composant sécurisé T3-HW et combinaisons OS/build restent à qualifier.

## 1. Périmètre livré

- `aak-export` : manifeste T1–T7 déterministe, catégories fermées, hashes/tailles, digest.
- Signature **Ed25519 TEST** (`AAK-ED25519-SHA256-TEST-V1`) avec statement lié au manifeste.
- **`PK-X25519-V1`** : enveloppe age v1 binaire vers un destinataire X25519 ; profil par défaut de la remise TEST.
- **`SECRET-SCRYPT-V1`** : enveloppe age v1 scrypt avec secret 32 octets encodé base64url 43 caractères, `N=2^18, r=8, p=1`.
- `SECRET-SCRYPT-V1-TEST` conservé uniquement pour les fixtures historiques ; aucun repli clair.
- Descripteur de ciphertext (ID opaque, profil, hash, taille, fingerprint signataire).
- PDF 1.7 statique multi-page : périmètre, méthode, couverture, constats, plan d'action, réserves, limites, empreinte SHA-256 du JSON ; aucun contenu actif.
- Lecteur T1.1 : axes séparés intégrité / identité / confiance / temps / fraîcheur / divulgation.
- Refus du code auditeur, du lecteur portable installé et des OS non qualifiés.
- Redaction : marqueurs `Dir#`, `Auditor#`, `EXPORT-SECRET`, `PRIVATE KEY` refusés.
- Preview = published et relecture SHA-256 exacts.

## 2. Intégration Stage8

`stage8_publish` en mode `TEST` :

- lit le JSON/Markdown du poste, génère le PDF multi-page complet, construit le manifeste T1–T7 ;
- signe le manifeste en Ed25519 `TEST`, chiffre le paquet en `PK-X25519-V1` avec une identité TEST dérivée de la mission ;
- écrit `report.pdf`, `ciphertext.bin`, `manifest.sig.json` et `descriptor.json` dans `export/export-test-1/` sur `Clé A`, avec fsync + relecture SHA-256 ;
- lie le plan et l'aperçu au digest du manifeste, la publication au digest du ciphertext ;
- refuse toute republication du même répertoire et tout mode `PRODUCTION` non qualifié.

## 3. Lecteur UI et remise TEST locale

- Commandes Tauri `verify_export_axes` et `deliver_export_package`.
- Boutons « Vérifier le paquet T1.1 » et « Remettre le paquet (TEST) » dans Stage 8.
- Le lecteur déchiffre l'enveloppe age X25519, vérifie le manifeste, la signature et les hashes, puis affiche les six axes séparément.
- La remise copie `report.pdf`, `ciphertext.bin`, `manifest.sig.json` et `descriptor.json` vers `export_delivery/export-test-1/` avec relecture SHA-256 et re-vérification du paquet.
- Test E2E nominal : publication, lecteur, remise, fichiers présents.

## 4. Limites

- T3-CORE et T3-R sont livrés en `TEST` : port de signature sans export privé, expiration 12 mois calendaires, horizon 168 h, anti-rollback, révocation, identité destinataire et preuve de rattachement.
- T3-HW reste bloqué par OD-1 : composant sécurisé, attestation organisationnelle et preuve matérielle de non-exportabilité non livrés.
- Destinataire externe réel et reçu d'ouverture distante non livrés ; le lecteur affiche les axes T3 séparés, sans revendiquer une qualification production.
- `SECRET-SCRYPT-V1` est implémenté et testé au niveau bibliothèque, mais le cycle de remise du secret reste celui d'E5.
- Signature/chiffrement qualifiés production non revendiqués ; les profils restent `TEST`.
- Combinaisons OS/build qualifiées pour le lecteur non exécutées.

## 5. Invariants

- Aucune remise externe en clair : `DeliveryMode::Clear` et profil `CLEAR` sont refusés.
- La signature est `TEST_SOFTWARE`, jamais présentée comme qualifiée.
- Le lecteur n'exige ni code auditeur, ni scan, ni remédiation.
- Les axes sont affichés séparément ; aucun succès global n'est déduit d'un seul axe.
- Aucun secret, code ou hash OS dans le manifeste, le PDF ou le paquet.

## 6. Tests

`crates/aak-export/tests/export_pipeline.rs` et `age_profile.rs` :
`t1_t7_manifest_covers_all_required_categories`, `preview_equals_published_and_reread_are_exact`,
`redaction_refuses_secret_markers_and_invalid_paths`, `signature_is_test_only_and_verifies`,
`external_delivery_is_always_encrypted_and_never_clear`, `clear_fallback_is_refused_at_readback`,
`static_pdf_guard_rejects_active_content`, `full_report_pdf_is_static_multipage_and_binds_the_json_digest`,
`x25519_and_scrypt_packages_roundtrip_with_the_reader`, `reader_displays_axes_separately`,
`reader_never_requests_an_auditor_code`, `portable_reader_is_assisted_or_deferred_never_installed`,
`unqualified_os_is_unavailable`.

## 7. Références

- `docs/aak/corpus/AAK_Export_v2.md` T1–T7, §4–§8.
- `crates/aak-export/src/lib.rs`, `crates/aak-export/src/age_profile.rs`.
- `docs/PLAN.md` P13–P15 et P21.
