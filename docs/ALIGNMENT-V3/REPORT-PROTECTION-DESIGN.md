# Protection du rapport (U11) — blueprint d'architecture

Statut : **Validated — décisions produit du 7 décembre 2026**. Aucun code de production
modifié. Date : 7 décembre 2026.
Source : `UX-COMMANDE.md` U11/§7, `R5-REPORT.md`, reconnaissance export/B et rapport.

> **D26/D27 (10 décembre 2026)** : le journal de session de la maquette V24.6.5 est une
> annexe **interne** du paquet U11. Il n'est jamais inclus dans le shareable, un PDF ou un
> export clair. Aucun `window.print()` ni PDF navigateur n'est utilisé en PRODUCTION.
>
> **Vague 5 (10 décembre 2026)** : l'écran `rapport` affiche les 9 sections publiques et
> ouvre le lecteur U11 après `PUBLISHED_VERIFIED`. La révélation du secret est bornée à 60 s
> et passe par la fenêtre sécurisée ; aucun PDF clair n'est produit.

## 0. Constat vérifié dans le code actuel

| Point | Réalité |
|---|---|
| Chiffrement du rapport | `SECRET-SCRYPT-V1` chiffre **uniquement le manifeste** ; `report.pdf/json/md` sont écrits en clair (`src-tauri/src/orchestrator/export.rs:398-677`, `crates/aak-export/src/age_profile.rs:297-328`). |
| Copies claires | `deliver_export_package` crée une **seconde copie claire** dans `export_delivery/` (`export.rs:326-397`). Aucune suppression. |
| Rapport interne | `ReportAudience::Internal` existe mais n'a **aucun appelant produit**. Seul le profil Shareable est généré. Le nom du dirigeant n'est ni dans les fichiers actuels ni dans le snapshot. |
| Approbation | Elle est créée **après** l'écriture des fichiers ; son « preview digest » est le digest du manifeste, pas l'aperçu affiché (`export.rs:571-653`). |
| Digest du candidat | `ReportCandidate::digest` ne lie ni l'entreprise, ni le dirigeant, ni le parc, ni les noms d'hôtes, ni les EC (`crates/aak-core/src/report.rs:130-285`). |
| Backup B | B v2 lit les sidecars clairs et embarque le rapport shareable. B v1 peut être `VERIFIED` sans chiffrement (`src-tauri/src/orchestrator/closure.rs:341-371`). |
| Clés à Stage 8 | `K_mac` et la clé de signature sont retenus ; `MK`, `K_enc`, `K_export` sont jetés après l'ouverture de la Clé A. |
| Lecteur | Le CLI T1.1 vérifie le paquet mais ne déchiffre pas les fichiers du rapport et ne vérifie pas les entrées. Aucun lecteur de rapport produit. |
| Confiance | `open_backup_v2` refuse au-delà de 168 h (`TRUST_OUTDATED`), ce qui rend B illisible bien avant la rétention de 12 mois. |

**Conséquences bloquantes** : le paquet actuel ne protège pas le rapport ; supprimer les
sidecars sans changer le format rend le rapport illisible ; B ne survit pas à leur
suppression ; l'approbation n'est pas une barrière préalable.

## 1. Décisions structurantes recommandées

| Réf. | Recommandation | Alternative rejetée | Statut |
|---|---|---|---|
| D1 | **Rapport interne** chiffré avec `K_report` = HKDF-SHA256(MK, `audit_id‖key_a_id`, info `AAK-KREPORT-V1`), dérivé à l'ouverture de la Clé A et retenu pour la session mission comme `K_mac`. | Réutiliser `K_export` (mélange de domaines) ; mot de passe rapport (nouveau secret) ; identité X25519 de commande (exige le mot de passe commande). | Validé 7 déc. 2026 |
| D2 | **Rapport shareable** chiffré avec le secret d'export éphémère existant (age scrypt, 60 s). | Package unique contenant les deux profils (le destinataire externe recevrait le nom). | Validé 7 déc. 2026 |
| D3 | **Deux packages** : `report.internal.aakp` et `report.shareable.aakp`, même schéma, champ `audience`. La remise externe ne copie **jamais** l'interne. | Un seul package chiffré avec une clé unique. | Validé 7 déc. 2026 |
| D4 | **Aucun sidecar clair n'est écrit** dans le nouveau flux. La migration des anciens dossiers est une opération de maintenance séparée, idempotente, sur décision explicite. | Écrire puis supprimer (fenêtre claire, reprise non idempotente) ; supprimer à la clôture (fenêtre de plusieurs jours). | Validé 7 déc. 2026 |
| D5 | **Séparer préparation et approbation** : `prepare` calcule le plan et les digests d'aperçu sur un contenu gelé ; `approve` consomme l'approbation **avant le premier octet**. | Garder un seul événement (approbation cosmétique). | Validé 7 déc. 2026 (prepare local à la session) |
| D6 | **Digest d'index d'artefacts** + relecture sémantique (déchiffrer et comparer l'index des entrées) ; `readback.json` remplace `content-proof.json`. | Conserver le digest du seul ciphertext (ne détecte ni entrée manquante ni paquet interne). | Validé 7 déc. 2026 |
| D7 | **Lecteurs** : CLI T1.1 pour le shareable (vérification + extraction optionnelle) ; lecteur Tauri pour l'interne via `K_report`. Le CLI n'ouvre jamais l'interne. | CLI avec mot de passe interne (second secret) ; aucun lecteur (le dirigeant ne peut pas rouvrir). | Validé 7 déc. 2026 |
| D8 | **Étendre le digest du candidat** avec `identity_digest`, `parc_digest`, `host_names_digest`, `ec_digest`, calculés en HMAC-SHA256 avec `K_report` (aucune PII en clair) ; magie `AAKREPORT6`. La préparation exige l'ordre déverrouillé en PRODUCTION. | Digest de présentation séparé (le candidat peut être validé alors que l'identité a changé). | Validé 7 déc. 2026 (migration à valider) |
| D9 | **O7 minimal** : nom du dirigeant retiré du shareable ; entreprise et référence contrat conservées ; rôles `DIRECTOR`/`AUDITOR` au lieu de « non nominatif » ; salles/hôtes pseudonymisés ; justifications internes seulement. `redaction_policy_id` lié au package. | Retirer aussi l'entreprise/le contrat (rapport inutilisable) ; garder le nom (viole U11). | Validé 7 déc. 2026 (O7 minimal) |
| D10 | **Schéma snapshot 11 → 12** avec champs optionnels `#[serde(default)]` (digests d'aperçu, plan, index, schéma de protection, marqueur de migration). B v1 lisible en legacy, jamais créé pour du réel. | Refuser les anciens snapshots (perte des missions en cours) ; migration silencieuse. | Validé 7 déc. 2026 |
| D11 | **Limites** : profil V1 PRODUCTION arbitré le 9 décembre 2026 — 8 entrées, 4 MiB/entrée, 12 MiB total, manifeste 64 KiB, signature 16 KiB, package 24 MiB (valeurs TEST promues). `O-REPORT-PREVIEW-MAX` = total V1 (12 MiB) depuis le 9 décembre 2026 ; les autres paramètres non arbitrés restent `POLICY_UNRESOLVED`. | Coder des constantes non validées. | Validé 9 déc. 2026 |
| D12 | **Ouverture d'archive** : autoriser la lecture si la chaîne de signature et l'ancre épinglée sont valides mais la fraîcheur est dépassée (`trust=ARCHIVAL`, `freshness=OUTDATED`), sans jamais prétendre « actuellement valide ». | Refuser après 168 h : contredit la rétention de 12 mois et rend B inutilisable. | Validé 7 déc. 2026 ; implémenté le 9 déc. 2026 |
| D13 | **Conteneur** length-prefixed déterministe (`AAKRP1`) au lieu du TAR ustar de `AAK_Export_v2.md`. ADR requis. | Implémenter TAR ustar (~200-300 LOC + cas adversariaux) seulement si l'interopérabilité tierce l'exige. | Validé 7 déc. 2026 (ADR requis) |

### D1 — durée de vie de `K_report`

- `K_report` est dérivé à `create_mission`/`open_mission` et retenu dans
  `MissionOrchestrator` sous `Zeroizing<[u8; 32]>`, comme `K_mac`.
- Il n'est **pas** effacé au verrouillage d'inactivité (sinon il faudrait redemander la
  phrase de passe de la Clé A) ; il est effacé à la fermeture de l'application, au retrait
  de la Clé A, à la clôture ou sur `zeroize_all`.
- En TEST, dérivation déterministe à partir de `audit_id` ; en PRODUCTION, uniquement
  depuis `MK` déverrouillé.
- Après redémarrage, la Clé A est réouverte avec sa phrase de passe (obligatoire en
  PRODUCTION) et `K_report` est redérivé.

### D8 — conséquence reprise

Après un redémarrage, `identity_digest` exige le récapitulatif de commande. La validation
et la publication du rapport sont donc **bloquées tant que la commande n'est pas
déverrouillée** (`ORDER_PASSPHRASE_REQUIRED`). Le bandeau de déverrouillage existant
permet de rétablir l'état avant de préparer le rapport.

## 2. Flux cible

```text
Validation dirigeant
  └─ candidat gelé (AAKREPORT6) + digests identité/parc/hôtes/EC + aperçu gelé
       └─ snapshot : digests uniquement, jamais le texte nominatif

Auditeur : PREPARE
  └─ plan déterministe : deux audiences, entrées {pdf,json,md} + tailles/SHA-256
       ├─ preview_internal_digest
       ├─ preview_shareable_digest
       └─ plan_digest
            └─ ExportState::AwaitingConfirmation

Auditeur : APPROVE
  └─ approbation à usage unique (plan + aperçus) consommée AVANT le premier octet
       └─ ExportState::Approved

EXECUTE
  ├─ 1. chiffrer INTERNE avec K_report (XChaCha20-Poly1305, AAD = liaison mission)
  ├─ 2. chiffrer SHAREABLE avec le secret d'export (age scrypt N=2^18)
  ├─ 3. écrire les deux conteneurs + descripteurs + signature de publication
  ├─ 4. relecture octet (SHA-256 des octets écrits)
  ├─ 5. relecture sémantique : déchiffrer les deux, comparer l'index approuvé
  ├─ 6. artifact_index_digest observé == attendu
  └─ ExportState::PublishedVerified

Remise externe
  └─ export_delivery/ : package SHAREABLE + descripteurs + signature + ancre + readback
     (jamais report.internal.aakp)

Backup B v2
  └─ entrées internes EN CLAIR à l'intérieur du conteneur Argon2id de B
     + package shareable tel que publié
     + descripteurs/signature/ancre
     + snapshot sans justifications
     (jamais de secret d'export, jamais de clé)
```

## 3. Format du conteneur

```text
magic "AAKRP1\n" | u16 schema=1 | u8 audience (1=INTERNAL, 2=SHAREABLE)
| u32 manifest_len | manifest_json
| manifest_signature_json (Ed25519, domaine EXPORT_SIGNING)
| u32 entry_count | entry_count × { u32 name_len | name | u32 size | bytes }
```

Manifeste canonique trié :

```json
{
  "schema": "AAK-REPORT-PKG-V1",
  "audience": "INTERNAL|SHAREABLE",
  "audit_id": "<hex>",
  "ruleset_version": 1,
  "ruleset_digest": "<hex>",
  "report_digest": "<hex>",
  "presentation_digest": "<hex>",
  "redaction_policy_id": "O7-minimal",
  "generated_at_utc_s": 1700000000,
  "entries": [
    {
      "relative_path": "report.pdf",
      "media_type": "application/pdf",
      "category": "REPORT_PDF",
      "size_bytes": 1234,
      "sha256": "<hex>"
    }
  ]
}
```

Règles :

- exactement 3 entrées nommées `report.pdf`, `report.json`, `report.md` ;
- noms restreints à `[a-z0-9._-]`, aucun `/`, aucun `..` ;
- profils : `AAK-REPORT-PKG-SCRYPT-V1` (shareable) et
  `AAK-REPORT-PKG-MISSION-V1` (interne) ;
- `SECRET-SCRYPT-V1` reste lisible en legacy, sans redéfinir son invariant
  « le ciphertext chiffre le manifeste ».

## 4. Fichiers cibles

```text
<mission>/export/export-test-1/
  report.internal.aakp
  report.shareable.aakp
  descriptor.internal.json
  descriptor.shareable.json
  publication.sig.json          # lie les deux bundles + l'index d'artefacts
  trust-anchor.json
  readback.json
  # aucun report.pdf/json/md en clair

<mission>/export_delivery/export-test-1/
  report.shareable.aakp
  descriptor.shareable.json
  publication.sig.json
  trust-anchor.json
  readback.json
  # jamais report.internal.aakp

<Clé B>/backup_b_<rev>.aakb     # B v2 uniquement pour du réel
```

## 5. Étapes d'implémentation proposées

| Phase | Contenu (≤5 fichiers) | Critères d'acceptation |
|---|---|---|
| P0 | `crates/aak-export/src/report_pkg.rs` (nouveau), exports `lib.rs`, `k_report()` dans `key_a_protection.rs`, rétention dans `lifecycle.rs` | Round-trip des deux audiences ; altération/mauvaise clé/taille/traversée refusées ; index déterministe ; `K_report` identique après redémarrage TEST. |
| P1 | `crates/aak-core/src/report.rs` (digests + magie 6), `presentation.rs` (contenu gelé), `report.rs` (validation), `stage8_report_and_closure.rs` (prepare/approve), `export.rs` (plan) | Le digest change si entreprise/parc/hôtes/EC changent ; publication refusée après modification ; approbation consommée avant le premier octet ; pas de `PUBLISHED_VERIFIED` sur écriture partielle. |
| P2 | `export.rs` (écriture conteneurs + index + relecture), `closure.rs` (B depuis l'interne, v2 obligatoire), `aak-verify.rs` (audience + extraction), `snapshot.rs` (schéma 12), UI/bridge | Aucun sidecar clair après publication ; B s'ouvre sans Clé A ni secret d'export et contient l'interne ; CLI vérifie les entrées ; migration legacy idempotente. |

Hors V1 : TAR ustar, lecteur GUI tiers, réédition/supplément de rapport, purge automatique,
accès support au rapport interne.

## 6. Tests requis

- **aak-export** : round-trip par audience ; hash/taille erronés ; noms dupliqués,
  surdimensionnés ou traversants ; framing tronqué ; mauvaise `K_report` ; mauvais secret
  scrypt ; domaine de signature incorrect ; stabilité de l'index.
- **aak-core** : digest modifié par identité/parc/hôtes/EC ; magie v5 refusée à la
  publication ; approbation consommée avant exécution ; `PreviewDigestMismatch` sur dérive ;
  partiel → `FailedPartialOrUnknown` ; recalcul d'index à la réconciliation.
- **Orchestrateur** : Stage 8 sans aucun fichier clair (absence vérifiée dans `export/` et
  `export_delivery/`) ; l'interne contient le nom après déchiffrement, le shareable non ;
  snapshot/logs/notices sans nom ni codes ; B s'ouvre avec le seul mot de passe B ; test
  d'ouverture d'archive.
- **UI** : écran de préparation avec les deux aperçus et le libellé d'expurgation ;
  confirmation explicite ; révélation 60 s inchangée ; lecteur interne via `K_report` ;
  aucun nom dans les logs/erreurs/toasts.
- **Acceptance** : macOS + Windows ; redémarrage entre validation et publication ;
  redémarrage pendant la migration ; Clé A sans sidecars lisible ; package shareable +
  secret remis à une seconde machine et vérifié par le CLI.

## 7. Risques et non-goals

- **168 h** : sans ouverture d'archive, B et le package export deviennent illisibles après
  7 jours, alors que la rétention est de 12 mois. Décision D12 obligatoire.
- **`K_report` en mémoire** : même surface que `K_mac` ; effacement à la fermeture/retrait
  de clé, pas au verrouillage d'inactivité.
- **Migration des missions déjà clôturées** : mutation de fichiers d'une mission close ;
  hors V1 par défaut, opération de maintenance séparée si validée.
- **O7** : policy validée le 7 décembre 2026 (O7 minimal) ; le shareable conserve
  l'entreprise et le contrat, pseudonymise les IDs de commande/mission.
- **Écart corpus** : conteneur custom au lieu du TAR ustar ; ADR requis.
- **Non-goals** : TAR, chiffrement vers l'identité X25519 du client, révision du rapport
  après validation, déchiffrement support, purge automatique, application lecteur séparée.

## 8. Décisions produit validées le 7 décembre 2026

| Réf. | Décision |
|---|---|
| O-1 | Le rapport interne est ouvrable par le **dirigeant et l'auditeur**, via `K_report` sur la Clé A déverrouillée. |
| O-2 | Shareable : nom du dirigeant retiré ; **entreprise et référence contrat conservées** ; order ID et mission ID remplacés par des identifiants opaques. |
| O-3 | Sauvegarde d'un PDF déchiffré **interne uniquement**, avec confirmation explicite et journalisation ; le shareable reste dans son paquet. |
| O-4 | Au-delà de 168 h, **ouverture d'archive autorisée** avec `trust=ARCHIVAL` et `freshness=OUTDATED` ; jamais présenté comme actuellement valide. |
| O-5 | Conteneur **AAKRP1** length-prefixed, avec **ADR** documentant l'écart au TAR ustar de `AAK_Export_v2.md`. |
| O-6 | Les missions déjà clôturées avec sidecars clairs sont **hors V1** ; une opération de maintenance manuelle documentée pourra les traiter. |
| O-7 | Backup B contient le **rapport interne**, protégé par le mot de passe B (Argon2id), afin de rester autonome. |

## 9. ADR à produire

1. **ADR-REPORT-CONTAINER** : conteneur AAKRP1 au lieu du TAR ustar.
2. **ADR-REPORT-ARCHIVAL-TRUST** : ouverture d'archive après 168 h, avec signaux de
   fraîcheur distincts de l'intégrité.
3. **ADR-REPORT-KEY** : `K_report` dérivé de `MK`, retenu pour la session mission,
   effacé à la fermeture/retrait de clé, jamais persisté.
