# PLAN — Protection du rapport AAK (U11)

Status: Validated
Source: `docs/ALIGNMENT-V3/REPORT-PROTECTION-DESIGN.md` validé le 7 décembre 2026
(décisions O-1 à O-7).

## 0. Objet

Supprimer les sidecars `report.pdf/json/md` en clair de la Clé A, produire deux packages
de rapport chiffrés (interne avec le nom du dirigeant, shareable expurgé), lier
l'approbation à l'aperçu avant écriture, vérifier la publication par relecture sémantique,
et rendre Backup B autonome avec le rapport interne.

## 1. Décisions

| Réf. | Décision |
|---|---|
| R1 | Deux packages `AAKRP1` : interne (`K_report`) et shareable (secret d'export age scrypt). |
| R2 | `K_report` = HKDF-SHA256(MK, `audit_id‖key_a_id`, `AAK-KREPORT-V1`), retenu pour la session mission. |
| R3 | Aucun sidecar clair n'est écrit par le nouveau flux ; la remise externe ne contient que le shareable. |
| R4 | Préparation puis approbation séparées ; approbation consommée avant le premier octet. |
| R5 | Digest du candidat étendu (`identity`, `parc`, `host_names`, `ec`), magie `AAKREPORT6`. |
| R6 | Publication vérifiée par digest d'index d'artefacts + relecture sémantique des deux packages. |
| R7 | Backup B v2 obligatoire pour le réel, avec les entrées internes dans l'enveloppe B. |
| R8 | O7 minimal : nom retiré, entreprise + contrat conservés, IDs de commande/mission pseudonymisés. |
| R9 | Ouverture d'archive au-delà de 168 h (`ARCHIVAL` / `OUTDATED`), jamais « actuellement valide ». |
| R10 | Migration des missions déjà clôturées hors V1 ; aucune suppression rétroactive automatique. |
| R11 | Limites PRODUCTION = profil V1 arbitré le 9 décembre 2026 ; `O-REPORT-PREVIEW-MAX` = total V1 (12 MiB) ; les autres paramètres non arbitrés restent `POLICY_UNRESOLVED`. |

## 2. Phases

### P0 — Conteneur AAKRP1 et clé de rapport

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-export/src/report_pkg.rs` (nouveau), `crates/aak-export/src/lib.rs`, `crates/aak-adapters-sim/src/key_a_protection.rs`, `src-tauri/src/orchestrator/lifecycle.rs`, `src-tauri/src/orchestrator/mod.rs` |
| Contenu | Framing strict, manifeste canonique, signature Ed25519, chiffrement interne XChaCha20-Poly1305 avec `K_report`, chiffrement shareable age scrypt, lecteur des deux profils, bornes explicites. Dérivation et rétention de `K_report`. |
| Tests | Round-trip des deux audiences ; hash/taille/nom/traversée/framing altérés refusés ; mauvaise clé et mauvais secret refusés ; index déterministe ; `K_report` identique après redémarrage TEST ; audience croisée refusée. |
| État | **Fait le 7 décembre 2026** — `report_pkg` (8 tests) + `K_report` (test adaptateur + redémarrage) ; intégration à P2 |

### P1 — Gel du candidat et approbation préalable

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-core/src/report.rs`, `src-tauri/src/orchestrator/presentation.rs`, `src-tauri/src/orchestrator/report.rs`, `crates/aak-core/src/stage8_report_and_closure.rs`, `src-tauri/src/orchestrator/export.rs` |
| Contenu | Digests opaques identité/parc/hôtes/EC, magie 6 ; aperçus interne/shareable gelés ; `prepare` produit plan + digests ; `approve` consomme l'approbation avant écriture ; reprise après redémarrage avec commande déverrouillée. |
| Tests | Digest modifié par identité/parc/hôtes/EC ; publication refusée après validation si un champ change ; approbation consommée avant le premier octet ; magie v5 refusée. |
| État | **Fait le 7 décembre 2026** — `AAKREPORT6`, bindings HMAC, aperçu gelé en mémoire, boutons Préparer/Publier, approbation consommée avant écriture et `begin_publication` persistant avant le premier octet. Le plan préparé est local à la session ; après redémarrage, l’opérateur prépare à nouveau. |

### P2 — Publication chiffrée, Backup B, lecteur et UI

| Élément | Détail |
|---|---|
| Fichiers | `src-tauri/src/orchestrator/export.rs`, `src-tauri/src/orchestrator/closure.rs`, `crates/aak-export/src/publication.rs` (nouveau), `crates/aak-export/src/bin/aak-verify.rs`, `crates/aak-export/src/lib.rs`, `crates/aak-adapters-sim/src/auth_and_secrets.rs`, `src-tauri/src/orchestrator/presentation.rs`, `src-tauri/src/orchestrator/tests.rs`, `crates/aak-export/tests/report_package_cli.rs` (nouveau) |
| Contenu | Publication des deux conteneurs AAKRP1, descripteurs, signature de publication canonique, `readback.json` + `readback.sig.json`, index d'artefacts complet et shareable ; aucun sidecar clair ; remise shareable seule filtrée ; B v2 construite depuis les entrées internes déchiffrées ; lecteur portable `--report-package` avec extraction sûre, `--expect both|shareable` et axes d'archive ; digest de présentation recalculé à la lecture ; rôles O7 et identifiants opaques. |
| Tests | Absence de sidecars clairs dans `export/` et `export_delivery/` ; interne contient le nom du dirigeant, shareable non ; index d'artefacts opposé à l'approbation ; altération package/descripteur/signature/readback refusée ; remise shareable seule ; B v2 ouverte avec le seul mot de passe B ; réconciliation après redémarrage ; limites PRODUCTION `ReportPackageLimits::V1`. |
| État | **Fait le 8 décembre 2026, durci le 9 décembre 2026** — `publication.rs`, intégration orchestrateur, Backup B v2, CLI shareable, lecteur Tauri interne, readback signé, remise filtrée, digest de présentation recalculé. Limites PRODUCTION = profil V1 (valeurs TEST promues) ; le schéma snapshot reste 11. |

### P3 — Ouverture d'archive 168 h

| Élément | Détail |
|---|---|
| Fichiers | `crates/aak-export/src/trust.rs`, `backup_v2.rs`, `bin/aak-verify.rs`, `src-tauri/src/orchestrator/export.rs` |
| Contenu | `TrustMode::Archival` ; `assess_archival` distingue `ARCHIVAL`/`OUTDATED` de la validité courante ; Backup B et packages de rapport restent lisibles après 168 h et après expiration de l'identité, mais refusent toujours révocation, compromission, ancre inconnue, rollback et temps incertain. |
| Tests | B v2 refusée en mode courant après 168 h, acceptée en mode archive ; identité expirée acceptée en archive ; révocation/compromission toujours refusées ; axe `trust=ARCHIVAL`, `freshness=OUTDATED`. |
| État | **Fait le 9 décembre 2026** |

## 3. Invariants

1. Aucun `report.pdf/json/md` clair sur la Clé A après publication.
2. Le nom du dirigeant n'est ni dans le snapshot, ni dans les logs, ni dans le shareable.
3. L'approbation précède toute écriture et est à usage unique.
4. `PUBLISHED_VERIFIED` exige la relecture des octets et des entrées déchiffrées.
5. Tout `UNKNOWN` bloque les mutations et exige une réconciliation explicite.
6. Le secret d'export reste éphémère et n'entre jamais dans B.
7. B reste autonome et restaurable sans Clé A.
8. La rétention de 12 mois reste lisible via l'ouverture d'archive.

## 4. Hors périmètre V1

- TAR ustar et interopérabilité tierce.
- Migration automatique des missions clôturées.
- Révision/supplément de rapport après validation.
- Déchiffrement support du rapport interne.
- Purge automatique à l'expiration de la rétention.
- Application lecteur séparée.
