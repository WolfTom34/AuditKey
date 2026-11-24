# AAK T3 — Identités de signature, confiance et destinataire

Version : 1.0 — 13 novembre 2026
Statut : **T3-CORE et T3-R implémentés en `TEST`** ; T3-HW (composant sécurisé, attestation organisationnelle) reste bloqué par OD-1.

## 1. Périmètre

T3 couvre deux volets indissociables :

- **T3-S** : identité de signature Ed25519 liée à `A`, sans export de clé privée, ancrage, expiration, anti-rollback, révocation et succession.
- **T3-R** : identité X25519 du destinataire, preuve de rattachement par canal indépendant, refus d’un simple import de fichier.

## 2. T3-CORE livré

| Élément | Implémentation |
|---|---|
| Port `SigningAuthority` | `crates/aak-export/src/trust.rs` ; aucune méthode n’expose la clé privée. |
| Autorité `TEST_SOFTWARE` | `SoftwareTestSigningAuthority`, explicitement non qualifiée production. |
| Autorité production | `UnavailableSigningAuthority` ; aucun repli logiciel. |
| Identité | `SigningIdentity` : fingerprint, domaine, séquence, émission, expiration, horizon de confiance, statut. |
| Expiration | 12 mois calendaires via `aak_core::add_calendar_months_utc` ; réémission sans prolongation de la paire. |
| Horizon de confiance | `min(émission + 168 h, expiration)` ; une borne plus courte prévaut. |
| Ancrage | `TrustAnchor` avec domaine, séquence, autorités, statuts. |
| Anti-rollback | Séquence inférieure refusée ; même séquence avec contenu différent = conflit. |
| Révocation | `TrustStore::revoke` ; nouvelle signature bloquée, lecture historique conservée avec axe explicite. |
| Assessment lecteur | `TrustAssessment` : identité, confiance, temps, fraîcheur séparés. |

## 3. T3-R livré

- `RecipientIdentity` : fingerprint X25519, rôle, référence de preuve, date, canal, statut.
- `BindingChannel::IndependentVerified` requis ; `ImportedFile` seul est refusé (`RECIPIENT_UNBOUND`).
- La remise Stage8 revalide le rattachement courant avant toute copie.
- Le descripteur d’export porte l’identité destinataire ; le lecteur la revalide.

## 4. Intégration Stage8

- La publication signe le manifeste via le port T3, avec statement enrichi (domaine, séquence, émission, expiration, horizon).
- `manifest.sig.json` porte l’identité T3.
- `descriptor.json` porte l’identité destinataire.
- Le lecteur T1.1 utilise `read_package_x25519_t3` et affiche les axes séparés.
- En `PRODUCTION`, `stage8_publish` reste refusé avant signature (`EXPORT_CRYPTO_NOT_QUALIFIED_FOR_PRODUCTION`).

## 5. T3-HW non livré

- Sélection du composant sécurisé, firmware, interface et OS requis (OD-1).
- Génération et signature dans le composant, preuve de non-exportabilité.
- Attestation organisationnelle et ancrage public indépendant.
- Tests matériels `EXP-Q-022` à `EXP-Q-032` et `EXP-Q-074`.

Tant que ces éléments manquent, T3-HW reste `SPECIFIED_NOT_DELIVERED`. Aucune signature production n’est revendiquée.

## 6. Tests

- `trust::tests::test_authority_signs_and_never_exposes_private_bytes`
- `trust::tests::two_operational_keys_have_distinct_fingerprints`
- `trust::tests::key_expiry_is_twelve_calendar_months_and_reissue_does_not_extend_it`
- `trust::tests::trust_horizon_is_at_most_168_hours`
- `trust::tests::signing_is_refused_after_expiry_or_trust_outdated`
- `trust::tests::revocations_and_unknown_authorities_block_new_signatures`
- `trust::tests::sequence_rollback_and_same_sequence_conflict_are_refused`
- `trust::tests::historical_assessment_separates_revocation_expiry_and_trust`
- `trust::tests::production_authority_is_unavailable_without_software_fallback`
- `trust::tests::recipient_binding_requires_an_independent_verified_channel`
- `export_pipeline::t3_identity_bound_package_exposes_separate_trust_axes_and_recipient_binding`
- `orchestrator::tests::delivery_refuses_an_unbound_recipient`

## 7. Limites

- L’attestation organisationnelle et la succession publique signée ne sont pas livrées.
- L’import d’un paquet d’ancrage signé pendant suspension contrôlée n’est pas encore exposé par une commande UI ; le magasin refuse déjà rollback/conflit.
- Le profil `SECURE_ELEMENT` existe mais aucun adaptateur matériel n’est fourni.
- Les tests de qualification matérielle restent `NOT_RUN`.
