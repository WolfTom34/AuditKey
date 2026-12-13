# AAK G-01 — Registre des 50 contrôles

Version : 1.1 — 10 novembre 2026
Statut : registre documentaire versionné, arbitrage P1–P4 du 10 novembre 2026.
Sources : `docs/aak/corpus/AAK_Catalogue_Commandes_v2.md`, `AAK_Moteur_de_Regles.md`, décisions Q5/OD-2/H11.

## 1. Résultat

- **23** contrôles avec règle partielle documentée ou attendu implicite.
- **17** contrôles d'inventaire/observation, sans constat défavorable.
- **6** contrôles bloqués par une règle, un seuil ou un intrant absent.
- **50/50** contrôles enregistrés avec identité, domaine, faits, preuve, source et raison.
- Table P1–P4 complète arbitrée le 10 novembre 2026 : P1 = 17, P2 = 14, P3 = 12, P4 = 7.

La table P1–P4 et les seuils ci-dessous sont une décision d'ingénierie validée par le
responsable produit le 10 novembre 2026 (`G01-ARB-2026-11-10`). Les contrôles
`POLICY_UNRESOLVED` conservent une priorité par défaut, mais ne produisent aucun verdict
tant que leur règle ou intrant manque.

## 2. Arbitrage P1–P4

- **P1 Urgent** : exposition directe ou protection critique absente (17 contrôles).
- **P2 Élevé** : défense en profondeur ou configuration à impact élevé (14 contrôles).
- **P3 Modéré** : hygiène, inventaire à examiner ou configuration secondaire (12 contrôles).
- **P4 Faible** : information/observation sans constat défavorable (7 contrôles).
- Les contrôles `INFORMATIVE` conservent une priorité de classement mais ne produisent pas de constat.

## 3. Tableau des contrôles

| ID | Contrôle | Type | Faits requis | Prédicat / limite | Résultat | Priorité | Source |
|---|---|---|---|---|---|---|---|
| R-01 | Partages SMB accessibles sans mot de passe | RULE | tcp_445_reachable, smb_negotiation, null_session_access | session anonyme donnant accès à une ressource ou à une énumération non triviale | NON_CONFORME_SI_EXPOSE | P1 | AAK_Catalogue_Commandes_v2.md §8 R-01 |
| R-02 | Identifiants par défaut sur interface d'administration | POLICY_UNRESOLVED | admin_interface_identified, single_authorized_default_credential, admin_access_obtained | accès d'administration réellement obtenu — **bloqué : registre du couple par défaut autorisé absent** | POLICY_UNRESOLVED | P1 | AAK_Catalogue_Commandes_v2.md §8 R-02 |
| R-03 | Base de données exposée sans authentification | RULE | database_port_reachable, protocol_handshake, unauthenticated_health_or_metadata | information utile retournée sans authentification | NON_CONFORME_SI_EXPOSE | P1 | AAK_Catalogue_Commandes_v2.md §8 R-03 |
| R-04 | Bureau à distance RDP exposé | RULE | tcp_3389_reachable, rdp_negotiation | service RDP accessible dans le périmètre | NON_CONFORME_SI_EXPOSE | P1 | AAK_Catalogue_Commandes_v2.md §8 R-04 |
| R-05 | Telnet actif | RULE | tcp_23_reachable, telnet_banner_or_negotiation | bannière ou négociation Telnet confirmée | NON_CONFORME_SI_EXPOSE | P1 | AAK_Catalogue_Commandes_v2.md §8 R-05 |
| R-06 | FTP anonyme | RULE | tcp_21_reachable, anonymous_user_accepted | acceptation de l'accès anonyme (USER anonymous seul; aucun PASS/listage) | NON_CONFORME_SI_EXPOSE | P1 | AAK_Catalogue_Commandes_v2.md §8 R-06 |
| R-07 | VNC non protégé | RULE | tcp_5900_reachable, rfb_version, rfb_security_type | méthode de sécurité RFB « aucune » annoncée | NON_CONFORME_SI_EXPOSE | P1 | AAK_Catalogue_Commandes_v2.md §8 R-07 |
| R-08 | SNMP avec communauté publique | RULE | udp_161_reachable, snmp_public_community_response | réponse SNMP valide avec la communauté public | NON_CONFORME_SI_EXPOSE | P1 | AAK_Catalogue_Commandes_v2.md §8 R-08 |
| R-09 | Flux RTSP accessible | RULE | tcp_554_reachable, rtsp_options_response | réponse RTSP valide sans authentification | NON_CONFORME_SI_EXPOSE | P1 | AAK_Catalogue_Commandes_v2.md §8 R-09 |
| R-10 | Imprimante réseau non sécurisée | POLICY_UNRESOLVED | tcp_9100_banner, web_admin_access_without_auth | NONE_DOCUMENTED — **bloqué : règle d'exposition imprimante absente** | POLICY_UNRESOLVED | P2 | AAK_Catalogue_Commandes_v2.md §8 R-10 |
| R-11 | Export NFS exposé | RULE | rpc_nfs_2049_reachable, nfs_export_listed_or_accessible | export répertorié ou accessible sans authentification | NON_CONFORME_SI_EXPOSE | P1 | AAK_Catalogue_Commandes_v2.md §8 R-11 |
| R-12 | SSH mal configuré | POLICY_UNRESOLVED | tcp_22_banner_and_algorithms, ssh_version, auth_methods_advertised | NONE_DOCUMENTED — **bloqué : règle SSH applicable absente** | POLICY_UNRESOLVED | P2 | AAK_Catalogue_Commandes_v2.md §8 R-12 |
| R-13 | TLS faible ou certificat expiré | RULE | tls_negotiation, certificate_dates, protocols_and_ciphers, trusted_time | TLS < 1.2 -> NON_CONFORME ; certificat expiré + temps LocalAnchored -> NON_CONFORME ; self-signed/hostname mismatch/cipher faible -> INCERTAIN | NON_CONFORME_SI_TLS_FAIBLE_OU_CERTIFICAT_EXPIRE | P2 | AAK_Catalogue_Commandes_v2.md §8 R-13 ; décision F3 2026-12-13 |
| R-14 | UPnP actif | RULE | passive_ssdp_announcement | annonce de service UPnP par un équipement (absence = unknown) | NON_CONFORME_SI_EXPOSE | P3 | AAK_Catalogue_Commandes_v2.md §8 R-14 |
| R-15 | En-têtes Web insuffisants | POLICY_UNRESOLVED | http_head_or_get_response, security_headers_present | NONE_DOCUMENTED — **bloqué : politique d'en-têtes Web absente** | POLICY_UNRESOLVED | P3 | AAK_Catalogue_Commandes_v2.md §8 R-15 |
| R-16 | Version de service détectée | INFORMATIVE | service_banner_or_protocol_response | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P4 | AAK_Catalogue_Commandes_v2.md §8 R-16 |
| R-17 | Correspondance CVE — hors produit | OUT_OF_SCOPE_PRODUCT |  | NONE_DOCUMENTED | OUT_OF_SCOPE_PRODUCT | P4 | AAK_Decisions_2026-11-05.md OD-17 |
| R-18 | Classification des appareils | INFORMATIVE | oui, ports_services, mdns_netbios_ssdp | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P4 | AAK_Catalogue_Commandes_v2.md §8 R-18 |
| R-19 | Appareil inconnu ou inattendu | INFORMATIVE | observed_inventory, declared_inventory, physical_confirmation | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P3 | AAK_Catalogue_Commandes_v2.md §8 R-19 |
| R-20 | Surface LLMNR, NBT-NS ou mDNS | RULE | bounded_llmnr_nbtns_mdns_query, response_observed | surface d'usurpation observée | NON_CONFORME_SI_EXPOSE | P2 | AAK_Catalogue_Commandes_v2.md §8 R-20 |
| R-21 | DHCP ou DNS rogue | POLICY_UNRESOLVED | dhcp_or_dns_response, validated_server_reference | réponse hors référentiel validé — **bloqué : référentiel DHCP/DNS validé absent** | POLICY_UNRESOLVED | P1 | AAK_Catalogue_Commandes_v2.md §8 R-21 |
| R-22 | Segmentation invités ou IoT | POLICY_UNRESOLVED | declared_source_target_pair, segmentation_policy, bounded_accessibility_test | accessibilité contraire à la politique de segmentation — **bloqué : politique de segmentation absente** | POLICY_UNRESOLVED | P1 | AAK_Catalogue_Commandes_v2.md §8 R-22 |
| R-23 | Signature SMB désactivée | RULE | smb_negotiation, signing_required_capability | signature SMB non requise | NON_CONFORME_SI_EXPOSE | P2 | AAK_Catalogue_Commandes_v2.md §8 R-23 |
| R-24 | Sécurité Wi-Fi observée | INFORMATIVE | wifi_api_observation, ssid_encryption_params, wps_if_reliable | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P3 | AAK_Catalogue_Commandes_v2.md §8 R-24 |
| H-01 | Version du système | INFORMATIVE | os_version_exact | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P4 | AAK_Catalogue_Commandes_v2.md §10 H-01 |
| H-02 | Fin de support du système | RULE | os_version_certain, offline_support_table, trusted_time | version observée hors période de support | NON_CONFORME_SI_HORS_SUPPORT | P1 | AAK_Decisions_2026-11-05.md OD-17 |
| H-03 | Redémarrage en attente | INFORMATIVE | reboot_pending_indicator | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P4 | AAK_Catalogue_Commandes_v2.md §10 H-03 |
| H-04 | État local des mises à jour | INFORMATIVE | local_update_state_or_history | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P3 | AAK_Catalogue_Commandes_v2.md §10 H-04 |
| H-05 | Pare-feu local | RULE | firewall_state_by_profile | pare-feu actif (attendu implicite, aucun profil imposé) | NON_CONFORME_SI_ABSENT_OU_INACTIF | P1 | AAK_Catalogue_Commandes_v2.md §10 H-05 |
| H-06 | Antivirus ou EDR présent et actif | RULE | security_product_recognized, security_product_active | produit de protection présent et actif (attendu implicite) | NON_CONFORME_SI_ABSENT_OU_INACTIF | P1 | AAK_Catalogue_Commandes_v2.md §10 H-06 |
| H-07 | Protection temps réel et signatures | RULE | realtime_protection_enabled, signature_version_or_age | temps réel activé et signatures à jour (seuil d'âge non documenté) | NON_CONFORME_SI_ABSENT_OU_INACTIF | P1 | AAK_Catalogue_Commandes_v2.md §10 H-07 |
| H-08 | Chiffrement du disque système | RULE | system_volume_encryption_state | volume système chiffré (attendu implicite) | NON_CONFORME_SI_ABSENT_OU_INACTIF | P1 | AAK_Catalogue_Commandes_v2.md §10 H-08 |
| H-09 | Démarrage sécurisé et puce matérielle | INFORMATIVE | secure_boot_state, tpm_or_secure_enclave_state | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P2 | AAK_Catalogue_Commandes_v2.md §10 H-09 |
| H-10 | Administrateurs locaux | INFORMATIVE | local_admin_group_members | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P3 | AAK_Catalogue_Commandes_v2.md §10 H-10 |
| H-11 | Comptes sans mot de passe | RULE | passwordless_account_metadata_no_hash | aucun compte local interactif activé sans mot de passe ni mécanisme passwordless approuvé (PKINIT/SmartCard/SSO) | NON_CONFORME_SI_ABSENT_OU_DESACTIVE | P1 | AAK_Catalogue_Commandes_v2.md §10 H-11 ; décision F3 2026-12-13 |
| H-12 | Mot de passe sans expiration | RULE | local_account_expiration_policy | expiration de mot de passe active (aucune durée imposée) | NON_CONFORME_SI_ABSENT_OU_DESACTIVE | P2 | AAK_Catalogue_Commandes_v2.md §10 H-12 |
| H-13 | Compte invité actif | RULE | guest_account_state | compte invité inactif (attendu implicite) | NON_CONFORME_SI_ABSENT_OU_DESACTIVE | P2 | AAK_Catalogue_Commandes_v2.md §10 H-13 |
| H-14 | Verrouillage de session | RULE | session_lock_policy_and_timeout | verrouillage de session existant (délai non seuillé) | NON_CONFORME_SI_ABSENT_OU_DESACTIVE | P2 | AAK_Catalogue_Commandes_v2.md §10 H-14 |
| H-15 | UAC Windows | RULE | enable_lua | EnableLUA = 1 | NON_CONFORME_SI_ABSENT_OU_DESACTIVE | P2 | AAK_Catalogue_Commandes_v2.md §10 H-15 |
| H-16 | Ports en écoute | INFORMATIVE | listening_sockets_protocol_address_port_process | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P3 | AAK_Catalogue_Commandes_v2.md §10 H-16 |
| H-17 | Partages exposés par le poste | INFORMATIVE | local_shares_exists_type | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P3 | AAK_Catalogue_Commandes_v2.md §10 H-17 |
| H-18 | Connexions sortantes actives | INFORMATIVE | outbound_connections_snapshot | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P3 | AAK_Catalogue_Commandes_v2.md §10 H-18 |
| H-19 | Historique de supports USB | INFORMATIVE | usbstor_serial_dates | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P4 | AAK_Catalogue_Commandes_v2.md §10 H-19 |
| H-20 | Politique USB | INFORMATIVE | usb_block_or_encryption_policy | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P3 | AAK_Catalogue_Commandes_v2.md §10 H-20 |
| H-21 | Traces d'accès depuis un support externe | INFORMATIVE | jump_lists_or_recent_items_minimized | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P4 | AAK_Catalogue_Commandes_v2.md §10 H-21 |
| H-22 | Logiciels installés | INFORMATIVE | installed_software_inventory | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P4 | AAK_Catalogue_Commandes_v2.md §10 H-22 |
| H-23 | Logiciels vulnérables — CVE hors produit | OUT_OF_SCOPE_PRODUCT |  | NONE_DOCUMENTED | OUT_OF_SCOPE_PRODUCT | P4 | AAK_Decisions_2026-11-05.md OD-17 |
| H-24 | Navigateurs et extensions | INFORMATIVE | browser_extensions_id_version_enabled | NONE_DOCUMENTED | INFORMATIF_UNIQUEMENT | P3 | AAK_Catalogue_Commandes_v2.md §10 H-24 |
| H-25 | Sauvegarde configurée | RULE | local_backup_configuration | sauvegarde locale configurée (config ≠ exécution) | NON_CONFORME_SI_ABSENT_OU_DESACTIVE | P2 | AAK_Catalogue_Commandes_v2.md §10 H-25 |
| H-26 | Test de restauration vérifié | RULE | local_restore_proof_or_attributed_declaration | preuve ou déclaration attribuée présente | DECLARATIF_SANS_VERDICT | P3 | AAK_Catalogue_Commandes_v2.md §10 H-26 |

## 4. Seuils retenus

- **R-01** : toute session anonyme avec ressource ou énumération -> NON_CONFORME.
- **R-03** : toute métadonnée/version/santé sans authentification -> NON_CONFORME.
- **R-12** : authentification par mot de passe annoncée -> NON_CONFORME ; version obsolète seulement contre liste locale (absente -> INCERTAIN).
- **R-13** : TLS < 1.2 -> NON_CONFORME ; certificat expiré/non encore valide + temps LocalAnchored -> NON_CONFORME ; self-signed/hostname mismatch/cipher faible -> INCERTAIN.
- **H-07** : temps réel désactivé -> NON_CONFORME ; signatures > 7 jours -> NON_CONFORME.
- **H-11** : compte local interactif activé sans mot de passe ni PKINIT/SmartCard/SSO -> NON_CONFORME ; métadonnée incomplète -> INCERTAIN.
- **H-12** : mot de passe sans expiration -> NON_CONFORME.
- **H-14** : absence de verrouillage ou délai > 15 minutes -> NON_CONFORME.

Les contrôles à seuil non listé restent `POLICY_UNRESOLVED` ou `INFORMATIVE`.

## 5. Mapping des états

- `exposed` → `NonConforme` si preuve suffisante, sinon `Incertain`.
- `not_exposed` → `Conforme` uniquement pour un contrôle d'exposition concluant ; sinon `Incertain`.
- `partial_v1` / `unknown` → `Incertain`, jamais `Conforme`.
- `not_supported_v1` → `NonApplicable` avec motif, sinon `Incertain` (dénominateur).
- `declarative_v1` → `Informatif`, aucun constat défavorable.

## 6. Contrôles bloqués avant exécution

Les contrôles suivants ne peuvent pas produire un verdict déterministe en l'état :

- **R-02** — registre du couple par défaut autorisé absent.
- **R-10** — règle d'exposition imprimante absente.
- **R-12** — règle SSH applicable absente.
- **R-15** — politique d'en-têtes Web absente.
- **R-21** — référentiel DHCP/DNS validé absent.
- **R-22** — politique de segmentation absente.

La table P1–P4 et les seuils sont arbitrés ; les intrants absents (EOL, CVE, référentiel DHCP/DNS,
politique de segmentation, registre de credentials) restent hors exécution V1.

## 7. Règles de lecture

- `DOCUMENTED_PARTIAL` : prédicat partiel ; priorité par défaut arbitrée, seuils explicites ci-dessus.
- `INFORMATIVE` : inventaire/observation ; aucun constat défavorable automatique.
- `POLICY_UNRESOLVED` : règle ou intrant absent ; le moteur doit rester `Incertain`/`Unknown`.
- `N/A` : H-15 est explicitement non applicable hors Windows (`na_on = ["macos"]`).

## 8. Fichiers

- `rules/v1/g01.toml` : registre machine-readable.
- `rules/v1/manifest.toml` : version, date, sources, SHA-256.
- `rules/v1/MANIFEST.sha256` : empreinte de `g01.toml`.
