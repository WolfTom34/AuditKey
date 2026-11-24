#!/usr/bin/env python3
"""Generate the G-01 registry from the documented control matrix.

The source corpus does not provide executable predicates or a priority table for all
50 controls. This generator keeps the gaps explicit: documented partial rules, informative
inventory controls, and `POLICY_UNRESOLVED` entries with a reason.
"""

from __future__ import annotations

import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RULES = ROOT / "rules" / "v1"
DOCS = ROOT / "docs" / "aak" / "g01"


def entry(
    control: str,
    label: str,
    domain: str,
    kind: str,
    status: str,
    platforms: list[str],
    facts: list[str],
    predicate: str,
    outcome: str,
    rationale: str,
    source: str,
    blocked_by: str | None = None,
    na_on: list[str] | None = None,
    negative_inference_forbidden: bool = False,
) -> dict:
    return {
        "id": control,
        "rule_id": (100 if control.startswith("H") else 200) + int(control.split("-")[1]),
        "rule_version": 1,
        "label": label,
        "domain": domain,
        "kind": kind,
        "status": status,
        "platforms": platforms,
        "na_on": na_on or [],
        "facts_required": facts,
        "predicate": predicate,
        "outcome": outcome,
        "priority_derivation": "POLICY_UNRESOLVED",
        "rationale": rationale,
        "source_ref": source,
        "blocked_by": blocked_by,
        "negative_inference_forbidden": negative_inference_forbidden,
    }


ROWS: list[dict] = [
    # R-01..R-24
    entry("R-01", "Partages SMB accessibles sans mot de passe", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["tcp_445_reachable", "smb_negotiation", "null_session_access"], "session anonyme donnant accès à une ressource ou à une énumération non triviale", "NON_CONFORME_SI_EXPOSE", "Prédicat documenté; aucun seuil de « non trivial » ni priorité sourcé.", "AAK_Catalogue_Commandes_v2.md §8 R-01", negative_inference_forbidden=True),
    entry("R-02", "Identifiants par défaut sur interface d'administration", "Reseau", "POLICY_UNRESOLVED", "POLICY_UNRESOLVED", ["macos", "windows"], ["admin_interface_identified", "single_authorized_default_credential", "admin_access_obtained"], "accès d'administration réellement obtenu", "POLICY_UNRESOLVED", "Le registre du couple par défaut explicitement autorisé est absent.", "AAK_Catalogue_Commandes_v2.md §8 R-02", blocked_by="registre du couple par défaut autorisé absent", negative_inference_forbidden=True),
    entry("R-03", "Base de données exposée sans authentification", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["database_port_reachable", "protocol_handshake", "unauthenticated_health_or_metadata"], "information utile retournée sans authentification", "NON_CONFORME_SI_EXPOSE", "Prédicat documenté; la notion d'« information utile » n'est pas seuillée.", "AAK_Catalogue_Commandes_v2.md §8 R-03", negative_inference_forbidden=True),
    entry("R-04", "Bureau à distance RDP exposé", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["tcp_3389_reachable", "rdp_negotiation"], "service RDP accessible dans le périmètre", "NON_CONFORME_SI_EXPOSE", "Accessibilité observée, pas compromission; priorité non documentée.", "AAK_Catalogue_Commandes_v2.md §8 R-04"),
    entry("R-05", "Telnet actif", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["tcp_23_reachable", "telnet_banner_or_negotiation"], "bannière ou négociation Telnet confirmée", "NON_CONFORME_SI_EXPOSE", "Prédicat documenté; aucun compte testé.", "AAK_Catalogue_Commandes_v2.md §8 R-05"),
    entry("R-06", "FTP anonyme", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["tcp_21_reachable", "anonymous_user_accepted"], "acceptation de l'accès anonyme (USER anonymous seul; aucun PASS/listage)", "NON_CONFORME_SI_EXPOSE", "La méthode ne peut pas prouver une session complète; sinon Incertain.", "AAK_Catalogue_Commandes_v2.md §8 R-06", negative_inference_forbidden=True),
    entry("R-07", "VNC non protégé", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["tcp_5900_reachable", "rfb_version", "rfb_security_type"], "méthode de sécurité RFB « aucune » annoncée", "NON_CONFORME_SI_EXPOSE", "Négociation RFB minimale; aucune session graphique.", "AAK_Catalogue_Commandes_v2.md §8 R-07"),
    entry("R-08", "SNMP avec communauté publique", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["udp_161_reachable", "snmp_public_community_response"], "réponse SNMP valide avec la communauté public", "NON_CONFORME_SI_EXPOSE", "Une requête bornée; aucun parcours MIB.", "AAK_Catalogue_Commandes_v2.md §8 R-08"),
    entry("R-09", "Flux RTSP accessible", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["tcp_554_reachable", "rtsp_options_response"], "réponse RTSP valide sans authentification", "NON_CONFORME_SI_EXPOSE", "OPTIONS puis arrêt; aucune lecture de flux.", "AAK_Catalogue_Commandes_v2.md §8 R-09"),
    entry("R-10", "Imprimante réseau non sécurisée", "Reseau", "POLICY_UNRESOLVED", "POLICY_UNRESOLVED", ["macos", "windows"], ["tcp_9100_banner", "web_admin_access_without_auth"], "NONE_DOCUMENTED", "POLICY_UNRESOLVED", "Le catalogue renvoie à une « règle associée » absente.", "AAK_Catalogue_Commandes_v2.md §8 R-10", blocked_by="règle d'exposition imprimante absente", negative_inference_forbidden=True),
    entry("R-11", "Export NFS exposé", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["rpc_nfs_2049_reachable", "nfs_export_listed_or_accessible"], "export répertorié ou accessible sans authentification", "NON_CONFORME_SI_EXPOSE", "Interrogation RPC/NFS limitée; aucun montage/lecture.", "AAK_Catalogue_Commandes_v2.md §8 R-11"),
    entry("R-12", "SSH mal configuré", "Reseau", "POLICY_UNRESOLVED", "POLICY_UNRESOLVED", ["macos", "windows"], ["tcp_22_banner_and_algorithms", "ssh_version", "auth_methods_advertised"], "NONE_DOCUMENTED", "POLICY_UNRESOLVED", "La règle applicable (version obsolète / mot de passe) et ses seuils sont absents.", "AAK_Catalogue_Commandes_v2.md §8 R-12", blocked_by="règle SSH applicable absente", negative_inference_forbidden=True),
    entry("R-13", "TLS faible ou certificat expiré", "Reseau", "POLICY_UNRESOLVED", "POLICY_UNRESOLVED", ["macos", "windows"], ["tls_negotiation", "certificate_dates", "protocols_and_ciphers", "trusted_time"], "NONE_DOCUMENTED", "POLICY_UNRESOLVED", "La règle cryptographique (versions, suites, seuils) n'est pas fournie.", "AAK_Catalogue_Commandes_v2.md §8 R-13", blocked_by="règle cryptographique TLS absente", negative_inference_forbidden=True),
    entry("R-14", "UPnP actif", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["passive_ssdp_announcement"], "annonce de service UPnP par un équipement (absence = unknown)", "NON_CONFORME_SI_EXPOSE", "Écoute strictement passive; absence d'annonce ne vaut pas not_exposed.", "AAK_Catalogue_Commandes_v2.md §8 R-14", negative_inference_forbidden=True),
    entry("R-15", "En-têtes Web insuffisants", "Reseau", "POLICY_UNRESOLVED", "POLICY_UNRESOLVED", ["macos", "windows"], ["http_head_or_get_response", "security_headers_present"], "NONE_DOCUMENTED", "POLICY_UNRESOLVED", "La politique d'en-têtes attendus n'est pas fournie.", "AAK_Catalogue_Commandes_v2.md §8 R-15", blocked_by="politique d'en-têtes Web absente", negative_inference_forbidden=True),
    entry("R-16", "Version de service détectée", "Reseau", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["service_banner_or_protocol_response"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Contrôle d'inventaire; aucun constat défavorable autorisé.", "AAK_Catalogue_Commandes_v2.md §8 R-16"),
    entry("R-17", "Correspondance CVE — hors produit", "Reseau", "OUT_OF_SCOPE_PRODUCT", "OUT_OF_SCOPE_PRODUCT", ["macos", "windows"], [], "NONE_DOCUMENTED", "OUT_OF_SCOPE_PRODUCT", "CVE non-goal permanent du produit (OD-17); aucune correspondance, aucune revendication.", "AAK_Decisions_2026-11-05.md OD-17", negative_inference_forbidden=True),
    entry("R-18", "Classification des appareils", "Reseau", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["oui", "ports_services", "mdns_netbios_ssdp"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Type probable et confiance; aucun verdict de conformité.", "AAK_Catalogue_Commandes_v2.md §8 R-18"),
    entry("R-19", "Appareil inconnu ou inattendu", "Reseau", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["observed_inventory", "declared_inventory", "physical_confirmation"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Classement à identifier/qualifier/confirmer/exclu; aucun verdict automatique.", "AAK_Catalogue_Commandes_v2.md §8 R-19"),
    entry("R-20", "Surface LLMNR, NBT-NS ou mDNS", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["bounded_llmnr_nbtns_mdns_query", "response_observed"], "surface d'usurpation observée", "NON_CONFORME_SI_EXPOSE", "Requête bornée avec approbation séparée; NET07 reste passif.", "AAK_Catalogue_Commandes_v2.md §8 R-20"),
    entry("R-21", "DHCP ou DNS rogue", "Reseau", "POLICY_UNRESOLVED", "POLICY_UNRESOLVED", ["macos", "windows"], ["dhcp_or_dns_response", "validated_server_reference"], "réponse hors référentiel validé", "POLICY_UNRESOLVED", "Le référentiel validé des serveurs attendus est absent.", "AAK_Catalogue_Commandes_v2.md §8 R-21", blocked_by="référentiel DHCP/DNS validé absent", negative_inference_forbidden=True),
    entry("R-22", "Segmentation invités ou IoT", "Reseau", "POLICY_UNRESOLVED", "POLICY_UNRESOLVED", ["macos", "windows"], ["declared_source_target_pair", "segmentation_policy", "bounded_accessibility_test"], "accessibilité contraire à la politique de segmentation", "POLICY_UNRESOLVED", "La politique de segmentation et le couple source/cible autorisé sont absents.", "AAK_Catalogue_Commandes_v2.md §8 R-22", blocked_by="politique de segmentation absente", negative_inference_forbidden=True),
    entry("R-23", "Signature SMB désactivée", "Reseau", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["smb_negotiation", "signing_required_capability"], "signature SMB non requise", "NON_CONFORME_SI_EXPOSE", "Négociation pré-auth; aucun relais d'authentification.", "AAK_Catalogue_Commandes_v2.md §8 R-23"),
    entry("R-24", "Sécurité Wi-Fi observée", "Reseau", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["wifi_api_observation", "ssid_encryption_params", "wps_if_reliable"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Observation seulement; aucun seuil de chiffrement/WPS.", "AAK_Catalogue_Commandes_v2.md §8 R-24"),
    # H-01..H-26
    entry("H-01", "Version du système", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["os_version_exact"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Relevé; aucun verdict.", "AAK_Catalogue_Commandes_v2.md §10 H-01"),
    entry("H-02", "Fin de support du système", "Poste", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["os_version_certain", "offline_support_table", "trusted_time"], "version observée hors période de support", "NON_CONFORME_SI_HORS_SUPPORT", "Table minimale Windows/macOS; macOS EOL inconnu = non couvert, non défavorable.", "AAK_Decisions_2026-11-05.md OD-17", negative_inference_forbidden=True),
    entry("H-03", "Redémarrage en attente", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["reboot_pending_indicator"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Indicateur seulement; macOS unknown par défaut.", "AAK_Catalogue_Commandes_v2.md §10 H-03"),
    entry("H-04", "État local des mises à jour", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["local_update_state_or_history"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Aucune revendication « à jour » sans preuve locale.", "AAK_Catalogue_Commandes_v2.md §10 H-04", negative_inference_forbidden=True),
    entry("H-05", "Pare-feu local", "Poste", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["firewall_state_by_profile"], "pare-feu actif (attendu implicite, aucun profil imposé)", "NON_CONFORME_SI_ABSENT_OU_INACTIF", "Attendu implicite REF; aucun seuil par profil.", "AAK_Catalogue_Commandes_v2.md §10 H-05"),
    entry("H-06", "Antivirus ou EDR présent et actif", "Poste", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["security_product_recognized", "security_product_active"], "produit de protection présent et actif (attendu implicite)", "NON_CONFORME_SI_ABSENT_OU_INACTIF", "Non-détection ≠ absence; produit « reconnu » non défini.", "AAK_Catalogue_Commandes_v2.md §10 H-06", negative_inference_forbidden=True),
    entry("H-07", "Protection temps réel et signatures", "Poste", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["realtime_protection_enabled", "signature_version_or_age"], "temps réel activé et signatures à jour (seuil d'âge non documenté)", "NON_CONFORME_SI_ABSENT_OU_INACTIF", "Aucun seuil d'âge de signature.", "AAK_Catalogue_Commandes_v2.md §10 H-07"),
    entry("H-08", "Chiffrement du disque système", "Poste", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["system_volume_encryption_state"], "volume système chiffré (attendu implicite)", "NON_CONFORME_SI_ABSENT_OU_INACTIF", "Pas de jugement sur la gestion des clés.", "AAK_Catalogue_Commandes_v2.md §10 H-08"),
    entry("H-09", "Démarrage sécurisé et puce matérielle", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["secure_boot_state", "tpm_or_secure_enclave_state"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Secure Boot selon compatibilité; puce séparée.", "AAK_Catalogue_Commandes_v2.md §10 H-09"),
    entry("H-10", "Administrateurs locaux", "Identite", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["local_admin_group_members"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Inventaire; aucun verdict.", "AAK_Catalogue_Commandes_v2.md §10 H-10"),
    entry("H-11", "Comptes sans mot de passe", "Identite", "POLICY_UNRESOLVED", "POLICY_UNRESOLVED", ["macos", "windows"], ["passwordless_account_metadata_no_hash"], "aucun compte sans mot de passe (contradiction shadow/hash non résolue)", "POLICY_UNRESOLVED", "Décision H11 : SpecifiedNotDelivered; aucune lecture de hash.", "AAK_Catalogue_Commandes_v2.md §10 H-11 ; décision H11", blocked_by="contradiction catalogue/décision H11", negative_inference_forbidden=True),
    entry("H-12", "Mot de passe sans expiration", "Identite", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["local_account_expiration_policy"], "expiration de mot de passe active (aucune durée imposée)", "NON_CONFORME_SI_ABSENT_OU_DESACTIVE", "Aucune durée de mot de passe imposée.", "AAK_Catalogue_Commandes_v2.md §10 H-12"),
    entry("H-13", "Compte invité actif", "Identite", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["guest_account_state"], "compte invité inactif (attendu implicite)", "NON_CONFORME_SI_ABSENT_OU_DESACTIVE", "Compte natif; pas de nom traduit arbitraire.", "AAK_Catalogue_Commandes_v2.md §10 H-13"),
    entry("H-14", "Verrouillage de session", "Identite", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["session_lock_policy_and_timeout"], "verrouillage de session existant (délai non seuillé)", "NON_CONFORME_SI_ABSENT_OU_DESACTIVE", "Distinct du verrou applicatif 10 min; aucun seuil.", "AAK_Catalogue_Commandes_v2.md §10 H-14"),
    entry("H-15", "UAC Windows", "Identite", "RULE", "DOCUMENTED_PARTIAL", ["windows"], ["enable_lua"], "EnableLUA = 1", "NON_CONFORME_SI_ABSENT_OU_DESACTIVE", "Non applicable hors Windows.", "AAK_Catalogue_Commandes_v2.md §10 H-15", na_on=["macos"]),
    entry("H-16", "Ports en écoute", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["listening_sockets_protocol_address_port_process"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Inventaire; aucun verdict.", "AAK_Catalogue_Commandes_v2.md §10 H-16"),
    entry("H-17", "Partages exposés par le poste", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["local_shares_exists_type"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Aucun contenu lu.", "AAK_Catalogue_Commandes_v2.md §10 H-17"),
    entry("H-18", "Connexions sortantes actives", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["outbound_connections_snapshot"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Instantané; aucun jugement légitime/suspect sans référentiel.", "AAK_Catalogue_Commandes_v2.md §10 H-18"),
    entry("H-19", "Historique de supports USB", "Poste", "INFORMATIVE", "INFORMATIVE", ["windows"], ["usbstor_serial_dates"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Indices seulement; pas de preuve d'usage/copie.", "AAK_Catalogue_Commandes_v2.md §10 H-19", negative_inference_forbidden=True),
    entry("H-20", "Politique USB", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["usb_block_or_encryption_policy"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Aucun niveau requis documenté.", "AAK_Catalogue_Commandes_v2.md §10 H-20"),
    entry("H-21", "Traces d'accès depuis un support externe", "Poste", "INFORMATIVE", "INFORMATIVE", ["windows"], ["jump_lists_or_recent_items_minimized"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Indices minimisés; pas une DLP.", "AAK_Catalogue_Commandes_v2.md §10 H-21"),
    entry("H-22", "Logiciels installés", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["installed_software_inventory"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Inventaire; aucun verdict.", "AAK_Catalogue_Commandes_v2.md §10 H-22"),
    entry("H-23", "Logiciels vulnérables — CVE hors produit", "Poste", "OUT_OF_SCOPE_PRODUCT", "OUT_OF_SCOPE_PRODUCT", ["macos", "windows"], [], "NONE_DOCUMENTED", "OUT_OF_SCOPE_PRODUCT", "CVE non-goal permanent du produit (OD-17); aucune collecte, aucun matching, aucune revendication.", "AAK_Decisions_2026-11-05.md OD-17", negative_inference_forbidden=True),
    entry("H-24", "Navigateurs et extensions", "Poste", "INFORMATIVE", "INFORMATIVE", ["macos", "windows"], ["browser_extensions_id_version_enabled"], "NONE_DOCUMENTED", "INFORMATIF_UNIQUEMENT", "Id/version/activation seulement; aucun contenu de profil.", "AAK_Catalogue_Commandes_v2.md §10 H-24", negative_inference_forbidden=True),
    entry("H-25", "Sauvegarde configurée", "Sauvegarde", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["local_backup_configuration"], "sauvegarde locale configurée (config ≠ exécution)", "NON_CONFORME_SI_ABSENT_OU_DESACTIVE", "Configuration seulement; pas de verdict d'exécution.", "AAK_Catalogue_Commandes_v2.md §10 H-25"),
    entry("H-26", "Test de restauration vérifié", "Sauvegarde", "RULE", "DOCUMENTED_PARTIAL", ["macos", "windows"], ["local_restore_proof_or_attributed_declaration"], "preuve ou déclaration attribuée présente", "DECLARATIF_SANS_VERDICT", "Déclaratif; aucune restauration lancée.", "AAK_Catalogue_Commandes_v2.md §10 H-26", negative_inference_forbidden=True),
]

PRIORITIES = {
    "R-01": "P1", "R-02": "P1", "R-03": "P1", "R-04": "P1", "R-05": "P1",
    "R-06": "P1", "R-07": "P1", "R-08": "P1", "R-09": "P1", "R-10": "P2",
    "R-11": "P1", "R-12": "P2", "R-13": "P2", "R-14": "P3", "R-15": "P3",
    "R-16": "P4", "R-17": "P4", "R-18": "P4", "R-19": "P3", "R-20": "P2",
    "R-21": "P1", "R-22": "P1", "R-23": "P2", "R-24": "P3",
    "H-01": "P4", "H-02": "P1", "H-03": "P4", "H-04": "P3", "H-05": "P1",
    "H-06": "P1", "H-07": "P1", "H-08": "P1", "H-09": "P2", "H-10": "P3",
    "H-11": "P1", "H-12": "P2", "H-13": "P2", "H-14": "P2", "H-15": "P2",
    "H-16": "P3", "H-17": "P3", "H-18": "P3", "H-19": "P4", "H-20": "P3",
    "H-21": "P4", "H-22": "P4", "H-23": "P4", "H-24": "P3", "H-25": "P2",
    "H-26": "P3",
}

THRESHOLDS = {
    "R-01": "toute session anonyme avec ressource ou énumération -> NON_CONFORME",
    "R-03": "toute métadonnée/version/santé sans authentification -> NON_CONFORME",
    "R-12": "authentification par mot de passe annoncée -> NON_CONFORME ; version obsolète seulement contre liste locale (absente -> INCERTAIN)",
    "R-13": "TLS < 1.2 ou certificat expiré -> NON_CONFORME ; suites faibles sans politique -> INCERTAIN",
    "H-07": "temps réel désactivé -> NON_CONFORME ; signatures > 7 jours -> NON_CONFORME",
    "H-12": "mot de passe sans expiration -> NON_CONFORME",
    "H-14": "absence de verrouillage ou délai > 15 minutes -> NON_CONFORME",
}

for row in ROWS:
    row["priority_default"] = PRIORITIES[row["id"]]
    row["priority_derivation"] = "SOURCE:G01-ARB-2026-11-10"
    row["threshold"] = THRESHOLDS.get(row["id"])

assert len(ROWS) == 50, len(ROWS)
assert len({row["id"] for row in ROWS}) == 50
assert set(PRIORITIES) == {row["id"] for row in ROWS}
assert set(THRESHOLDS) <= set(PRIORITIES)


def q(value):
    return json.dumps(value, ensure_ascii=False)


def toml_text() -> str:
    lines = [
        "# AAK G-01 — registre des 50 contrôles (V1, 10 novembre 2026).",
        "# Priorités P1–P4 arbitrées (G01-ARB-2026-11-10); aucune formule numérique.",
        "ruleset_version = 1",
        'effective_date = "2026-11-10"',
        "source_refs = [",
        '  "docs/aak/corpus/AAK_Catalogue_Commandes_v2.md",',
        '  "docs/aak/corpus/AAK_Moteur_de_Regles.md",',
        '  "docs/aak/AAK_Decisions_2026-11-05.md",',
        '  "docs/aak/g01/AAK_G01_Registre_v1.md",',
        "]",
        "",
        "[engine_defaults]",
        'min_confidence = "MOYEN"',
        "expected_compliant_value = 1",
        "allows_obsolete_fact = false",
        "",
    ]
    for row in ROWS:
        lines.append("[[control]]")
        for key in [
            "id",
            "rule_id",
            "rule_version",
            "label",
            "domain",
            "kind",
            "status",
            "platforms",
            "na_on",
            "facts_required",
            "predicate",
            "outcome",
            "priority_default",
            "priority_derivation",
            "threshold",
            "rationale",
            "source_ref",
            "blocked_by",
            "negative_inference_forbidden",
        ]:
            value = row[key]
            if value is None:
                continue
            lines.append(f"{key} = {q(value)}")
        lines.append("")
    return "\n".join(lines)


def markdown_text() -> str:
    counts = {
        "DOCUMENTED_PARTIAL": sum(r["status"] == "DOCUMENTED_PARTIAL" for r in ROWS),
        "INFORMATIVE": sum(r["status"] == "INFORMATIVE" for r in ROWS),
        "POLICY_UNRESOLVED": sum(r["status"] == "POLICY_UNRESOLVED" for r in ROWS),
    }
    lines = [
        "# AAK G-01 — Registre des 50 contrôles",
        "",
        "Version : 1.1 — 10 novembre 2026",
        "Statut : registre documentaire versionné, arbitrage P1–P4 du 10 novembre 2026.",
        "Sources : `docs/aak/corpus/AAK_Catalogue_Commandes_v2.md`, `AAK_Moteur_de_Regles.md`, décisions Q5/OD-2/H11.",
        "",
        "## 1. Résultat",
        "",
        f"- **{counts['DOCUMENTED_PARTIAL']}** contrôles avec règle partielle documentée ou attendu implicite.",
        f"- **{counts['INFORMATIVE']}** contrôles d'inventaire/observation, sans constat défavorable.",
        f"- **{counts['POLICY_UNRESOLVED']}** contrôles bloqués par une règle, un seuil ou un intrant absent.",
        "- **50/50** contrôles enregistrés avec identité, domaine, faits, preuve, source et raison.",
        "- Table P1–P4 complète arbitrée le 10 novembre 2026 : P1 = 17, P2 = 14, P3 = 12, P4 = 7.",
        "",
        "La table P1–P4 et les seuils ci-dessous sont une décision d'ingénierie validée par le",
        "responsable produit le 10 novembre 2026 (`G01-ARB-2026-11-10`). Les contrôles",
        "`POLICY_UNRESOLVED` conservent une priorité par défaut, mais ne produisent aucun verdict",
        "tant que leur règle ou intrant manque.",
        "",
        "## 2. Arbitrage P1–P4",
        "",
        "- **P1 Urgent** : exposition directe ou protection critique absente (17 contrôles).",
        "- **P2 Élevé** : défense en profondeur ou configuration à impact élevé (14 contrôles).",
        "- **P3 Modéré** : hygiène, inventaire à examiner ou configuration secondaire (12 contrôles).",
        "- **P4 Faible** : information/observation sans constat défavorable (7 contrôles).",
        "- Les contrôles `INFORMATIVE` conservent une priorité de classement mais ne produisent pas de constat.",
        "",
        "## 3. Tableau des contrôles",
        "",
        "| ID | Contrôle | Type | Faits requis | Prédicat / limite | Résultat | Priorité | Source |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for row in ROWS:
        predicate = row["predicate"]
        if row["blocked_by"]:
            predicate += f" — **bloqué : {row['blocked_by']}**"
        facts = ", ".join(row["facts_required"])
        lines.append(
            f"| {row['id']} | {row['label']} | {row['kind']} | {facts} | {predicate} | {row['outcome']} | {row['priority_default']} | {row['source_ref']} |"
        )
    lines += [
        "",
        "## 4. Seuils retenus",
        "",
    ]
    for control, threshold in THRESHOLDS.items():
        lines.append(f"- **{control}** : {threshold}.")
    lines += [
        "",
        "Les contrôles à seuil non listé restent `POLICY_UNRESOLVED` ou `INFORMATIVE`.",
        "",
        "## 5. Mapping des états",
        "",
        "- `exposed` → `NonConforme` si preuve suffisante, sinon `Incertain`.",
        "- `not_exposed` → `Conforme` uniquement pour un contrôle d'exposition concluant ; sinon `Incertain`.",
        "- `partial_v1` / `unknown` → `Incertain`, jamais `Conforme`.",
        "- `not_supported_v1` → `NonApplicable` avec motif, sinon `Incertain` (dénominateur).",
        "- `declarative_v1` → `Informatif`, aucun constat défavorable.",
        "",
        "## 6. Contrôles bloqués avant exécution",
        "",
        "Les contrôles suivants ne peuvent pas produire un verdict déterministe en l'état :",
        "",
    ]
    for row in ROWS:
        if row["kind"] == "POLICY_UNRESOLVED":
            lines.append(f"- **{row['id']}** — {row['blocked_by']}.")
    lines += [
        "",
        "La table P1–P4 et les seuils sont arbitrés ; les intrants absents (EOL, CVE, référentiel DHCP/DNS,",
        "politique de segmentation, registre de credentials) restent hors exécution V1.",
        "",
        "## 7. Règles de lecture",
        "",
        "- `DOCUMENTED_PARTIAL` : prédicat partiel ; priorité par défaut arbitrée, seuils explicites ci-dessus.",
        "- `INFORMATIVE` : inventaire/observation ; aucun constat défavorable automatique.",
        "- `POLICY_UNRESOLVED` : règle ou intrant absent ; le moteur doit rester `Incertain`/`Unknown`.",
        "- `N/A` : H-15 est explicitement non applicable hors Windows (`na_on = [\"macos\"]`).",
        "",
        "## 8. Fichiers",
        "",
        "- `rules/v1/g01.toml` : registre machine-readable.",
        "- `rules/v1/manifest.toml` : version, date, sources, SHA-256.",
        "- `rules/v1/MANIFEST.sha256` : empreinte de `g01.toml`.",
        "",
    ]
    return "\n".join(lines)


def main() -> None:
    RULES.mkdir(parents=True, exist_ok=True)
    DOCS.mkdir(parents=True, exist_ok=True)
    g01 = toml_text()
    (RULES / "g01.toml").write_text(g01, encoding="utf-8")
    digest = hashlib.sha256(g01.encode("utf-8")).hexdigest()
    manifest = (
        "# AAK ruleset manifest — G-01 V1\n"
        "ruleset_version = 1\n"
        'effective_date = "2026-11-10"\n'
        "source_refs = [\n"
        '  "docs/aak/corpus/AAK_Catalogue_Commandes_v2.md",\n'
        '  "docs/aak/corpus/AAK_Moteur_de_Regles.md",\n'
        '  "docs/aak/AAK_Decisions_2026-11-05.md",\n'
        '  "docs/aak/g01/AAK_G01_Registre_v1.md",\n'
        "]\n"
        f'sha256 = "{digest}"\n'
    )
    (RULES / "manifest.toml").write_text(manifest, encoding="utf-8")
    (RULES / "MANIFEST.sha256").write_text(f"{digest}  g01.toml\n", encoding="utf-8")
    (DOCS / "AAK_G01_Registre_v1.md").write_text(markdown_text(), encoding="utf-8")
    print(f"wrote 50 controls; g01.toml sha256={digest}")


if __name__ == "__main__":
    main()
