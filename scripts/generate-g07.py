#!/usr/bin/env python3
"""Generate the G-07 requirement -> function/test traceability matrix."""

from __future__ import annotations

import json
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
G01 = ROOT / "rules" / "v1" / "g01.toml"
OUT_DIR = ROOT / "docs" / "aak" / "g07"
OUT_TOML = OUT_DIR / "traceability.toml"
OUT_MD = OUT_DIR / "AAK_G07_Tracabilite_v1.md"

REQUIREMENTS: list[dict] = []


def req(
    rid: str,
    title: str,
    status: str,
    docs: list[str] | None = None,
    code: list[str] | None = None,
    tests: list[str] | None = None,
    notes: str = "",
) -> None:
    entry = {
        "id": rid,
        "title": title,
        "status": status,
        "docs": docs or [],
        "code": code or [],
        "tests": tests or [],
        "notes": notes,
    }
    for existing in REQUIREMENTS:
        if existing["id"] == rid:
            existing.update(entry)
            return
    REQUIREMENTS.append(entry)


DEC = "docs/aak/AAK_Decisions_2026-11-05.md"
PLAN = "docs/PLAN.md"
CONTEXT = "docs/CONTEXT.md"
DESIGN = "docs/DESIGN.md"
PRODUCTION = "docs/PRODUCTION-PLAN.md"
SCOPE = "docs/PRODUCTION-SCOPE.md"
ACCEPTANCE = "docs/ACCEPTANCE-PRODUCTION.md"
DECISIONS = "docs/DECISIONS.md"
CHECK_PRODUCTION = "scripts/check-production.sh"
ACCEPTANCE_TEST = "crates/aak-collectors-real/tests/acceptance_production.rs"
G01_DOC = "docs/aak/g01/AAK_G01_Registre_v1.md"
DEC_F3 = "docs/ALIGNMENT-V3/DECISIONS-F3-H11-R02-R13.md"
G02_DOC = "docs/aak/g02/AAK_G02_Adaptateurs_v1.md"
G03_DOC = "docs/aak/g03/AAK_G03_Persistance_v1.md"
G04_DOC = "docs/aak/g04/AAK_G04_Crypto_v1.md"
G05_DOC = "docs/aak/g05/AAK_G05_Budget_v1.md"
G06_DOC = "docs/aak/g06/AAK_G06_Retention_v1.md"
G07_DOC = "docs/aak/g07/AAK_G07_Tracabilite_v1.md"
TRACE = "docs/aak/g07/traceability.toml"

# Q1-Q11
for i in range(1, 12):
    req(f"Q{i}", f"Décision Q{i}", "DECIDED", docs=[DEC])
req(
    "Q2",
    "Backup B limitée TEST",
    "PARTIAL",
    docs=[DEC, DESIGN],
    code=["crates/aak-core/src/stage8_report_and_closure.rs"],
    tests=["crates/aak-core/src/stage8_report_and_closure.rs"],
    notes="Backup B réelle limitée aux données TEST; E6 requis.",
)
req(
    "Q5",
    "G-01 rédigé par l'ingénierie",
    "IMPLEMENTED",
    docs=[DEC, G01_DOC],
    code=["rules/v1/g01.toml", "crates/aak-core/src/rules_registry.rs"],
    tests=[
        "crates/aak-core/tests/g01_every_control_has_rule_or_na.rs",
        "crates/aak-core/tests/g01_priority_derivation.rs",
    ],
)
req(
    "Q9",
    "Cycle du secret d'export",
    "IMPLEMENTED",
    docs=[DEC, DESIGN, "docs/aak/e5/AAK_E5_Secret_v1.md"],
    code=[
        "crates/aak-core/src/stage8_report_and_closure.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    tests=[
        "crates/aak-core/src/stage8_report_and_closure.rs",
        "src-ui/src/secret-ui.test.ts",
    ],
    notes="Cycle Export v2 livré en E5; V1 limitée conserve l'affichage 60 s.",
)
req(
    "Q10",
    "Inputs support OS et CVE hors produit",
    "IMPLEMENTED",
    docs=[DEC, G01_DOC, "inputs/v1-complete/od2-support.toml"],
    code=["crates/aak-core/src/support.rs"],
    tests=["crates/aak-core/src/support.rs"],
    notes="H02 table minimale Windows/macOS; H23 et R-17 OUT_OF_SCOPE_PRODUCT; aucune table EOL/CVE.",
)
req(
    "Q11",
    "Corpus et registre unique",
    "DECIDED",
    docs=[DEC, "docs/aak/corpus/README.md"],
)

# OD-1..OD-13
req(
    "OD-1",
    "Confiance Clé A software d'abord",
    "IMPLEMENTED",
    docs=[DEC, G04_DOC],
    code=["crates/aak-adapters-sim/src/auth_and_secrets.rs"],
    tests=["crates/aak-adapters-sim/tests/g04_verifier_integrity.rs"],
)
req(
    "OD-2",
    "Support OS minimal, CVE hors produit",
    "IMPLEMENTED",
    docs=[
        DEC,
        G01_DOC,
        "docs/aak/v1-complete/AAK_OD_Inputs_v1.md",
        "inputs/v1-complete/od2-support.toml",
    ],
    code=["crates/aak-core/src/support.rs"],
    tests=["crates/aak-core/src/support.rs"],
    notes="H02 collecteur/table/lifecycle P1 câblés ; H23/R-17 non-goals ; H04-A séparé ; tests H02.",
)
req(
    "OD-3",
    "Builds exactes macOS 27.2/Windows 26H2",
    "PARTIAL",
    docs=[
        DEC,
        "docs/aak/v1-complete/AAK_OD_Inputs_v1.md",
        "docs/aak/v1-complete/AAK_OD3_Compatibilite_26H2_v1.md",
    ],
    code=[CHECK_PRODUCTION],
    tests=[ACCEPTANCE_TEST],
    notes="macOS 27.2.1 (26B131) sur Mac15,6 et Windows 26H2 26300.9974 sur Dell Pro Tower QCT1250 ; compatibilité 26H2 NOT_VERIFIED ; GitHub Actions bloquée par la facturation.",
)
req(
    "OD-4",
    "Campagnes labo EC/réseau",
    "DEFERRED",
    docs=[DEC, G02_DOC],
    notes="OD-4 configurée PLANNED : 192.168.50.0/24, ER605 WAN down, TL-SG108E SPAN 7, NAS Synology, 4 imprimantes, Clonezilla/Time Machine ; EC/réseau restent SIMULATED_TEST_ONLY.",
)
for i in range(5, 14):
    status = "DECIDED"
    notes = ""
    if i in (8, 9, 11, 13):
        status = "DEFERRED"
        notes = "Cible V1 complète non livrée dans l'état actuel."
    if i == 12:
        status = "PARTIAL"
        notes = "Backup B V1 limitée SIMULATED; E6 requis."
    req(f"OD-{i}", f"Décision OD-{i}", status, docs=[DEC], notes=notes)
req(
    "OD-10",
    "Exception recette limitée produit non validé",
    "IMPLEMENTED",
    docs=[DEC, G06_DOC],
    code=["crates/aak-core/src/retention.rs"],
    tests=["crates/aak-core/tests/recette_exception.rs"],
)
req(
    "OD-12",
    "Backup B réelle limitée TEST",
    "PARTIAL",
    docs=[DEC, DESIGN, "docs/aak/e6/AAK_E6_BackupB_v1.md"],
    code=[
        "crates/aak-core/src/backup.rs",
        "crates/aak-adapters-sim/src/volume_store_and_key.rs",
    ],
    tests=["crates/aak-core/src/backup.rs", "src-tauri/src/orchestrator/mod.rs"],
    notes="E6 livré en mode opt-in TEST; point B DEFERRED; qualification macOS 27.2/Windows 26H2 absente.",
)
req(
    "OD-14",
    "Arbitrage OD-14 des réserves H",
    "DECIDED",
    docs=[DEC, PLAN, CONTEXT, DESIGN, G02_DOC],
    notes="H26 : schéma minimal de déclaration attribuée approuvé, implémentation P17 à faire. H11/H23/H20 macOS et réserves H02/H03/H09 maintenus explicites ; aucun seuil abaissé.",
)
req(
    "OD-15",
    "Référence macOS 27.2 (26B123)",
    "IMPLEMENTED",
    docs=[DEC, "AGENTS.md", PLAN, CONTEXT, DESIGN, G02_DOC],
    code=["crates/aak-ports/src/capability.rs", "capabilities/v1/manifest.json"],
    tests=["crates/aak-ports/tests/capability_manifest_complete.rs"],
    notes="macOS 27.2 (26B123) sur Mac15,6 devient la référence V1 ; macOS 15/26 restent catalogue commercial, sans qualification.",
)
req(
    "OD-16",
    "Contrôle M01 des mises à jour (H04-A)",
    "DECIDED",
    docs=[
        DEC,
        "AGENTS.md",
        "docs/aak/corpus/AAK_M01_Update_Check_Addendum_v1.md",
        "docs/aak/corpus/AAK_Catalogue_Commandes_v2_Addendum_M01_v1.md",
    ],
    notes="M01 H04-A read-only, hôte connecté autorisé, clé hors ligne, cœur AAK network-denied, budget 120 s/1 Mio, aucune installation ; H02 minimal, H23 non-goal permanent.",
)

req(
    "P28",
    "P28 macOS 27.2 reference alignment",
    "IMPLEMENTED",
    docs=[
        PLAN,
        CONTEXT,
        DESIGN,
        ACCEPTANCE,
        "docs/aak/v1-complete/AAK_OD3_Compatibilite_26H2_v1.md",
        "docs/aak/v1-complete/AAK_Windows_26H2_Test_Protocol_v1.md",
    ],
    code=[
        "crates/aak-ports/src/capability.rs",
        "capabilities/v1/manifest.json",
        CHECK_PRODUCTION,
    ],
    tests=[
        "crates/aak-ports/tests/capability_manifest_complete.rs",
        ACCEPTANCE_TEST,
    ],
    notes="Référence macOS 27.2.1 (26B131) alignée dans les sources, capacités et acceptance production.",
)

req(
    "P29",
    "P29 remaining inputs and acceptance evidence templates",
    "IMPLEMENTED",
    docs=[
        PLAN,
        CONTEXT,
        DESIGN,
        ACCEPTANCE,
        "docs/aak/v1-complete/AAK_OD_Inputs_v1.md",
    ],
    code=[
        "inputs/v1-complete/od1-key-profile.toml",
        "inputs/v1-complete/retention.toml",
        "inputs/v1-complete/od2-support.toml",
        "scripts/check-v1-complete-inputs.sh",
    ],
    tests=[ACCEPTANCE_TEST],
    notes="OD-1 software, rétention 12 mois SIMULATED (legacy V1 limitée), OD-2 support OS minimal/CVE hors produit ; acceptance production PR8.",
)
req(
    "P30",
    "P30 OS support table and CVE permanent exclusion",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "inputs/v1-complete/od2-support.toml"],
    code=["crates/aak-core/src/support.rs", "rules/v1/g01.toml"],
    tests=[
        "crates/aak-core/src/support.rs",
        "crates/aak-core/tests/g01_every_control_has_rule_or_na.rs",
    ],
    notes="H02 collecteur macOS/Windows, lifecycle P1, H23/R-17 OUT_OF_SCOPE_PRODUCT, couverture exclut H23 ; tests et rapport alignés.",
)
req(
    "P31",
    "P31 M01 H04-A update availability implementation",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/corpus/AAK_M01_Update_Check_Addendum_v1.md"],
    code=[
        "crates/aak-collectors-real/src/update_check.rs",
        "crates/aak-collectors-real/src/m01_to_m03_collectors.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "src-ui/src/cockpit-app.ts",
    ],
    tests=[
        "crates/aak-collectors-real/src/update_check.rs",
        "src-ui/src/cockpit-app.test.ts",
    ],
    notes="Helper H04-A, parseurs Windows/macOS, event Tauri, projection et UI ; tests fixtures. Aucune commande live exécutée (acceptance production).",
)
req(
    "P32",
    "P32 real network and EC adapter slice",
    "PARTIAL",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/adapters/AAK_Real_Adapters_v1.md"],
    code=[
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "crates/aak-collectors-real/src/remediation_real.rs",
    ],
    tests=[
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "crates/aak-collectors-real/src/remediation_real.rs",
    ],
    notes="NET00-08 et R01/03-13/15/16/24 réels selon OS (SMB/NFS macOS) ; R02/R10/R14/R18/R19/R20-23 UNAVAILABLE ; EC non qualifiée.",
)
req(
    "P33",
    "P33 remaining R controls and real EC execution",
    "PARTIAL",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/adapters/AAK_Real_Adapters_v1.md"],
    code=[
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "crates/aak-collectors-real/src/remediation_real.rs",
        "crates/aak-collectors-real/src/ec_exec.rs",
        "crates/aak-ports/src/lib.rs",
    ],
    tests=[
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "crates/aak-collectors-real/src/remediation_real.rs",
        "crates/aak-collectors-real/src/ec_exec.rs",
    ],
    notes="R10/R14/R18/R19/R20/R21/R22 implémentés (R20-22 sous NetworkProbeApproval) ; EC REM01/02/04/06 exécutables en LabUnqualified TEST avec relecture et preuve ; REM03/REM05 sans backend nommé ; R02/R17/R23 UNAVAILABLE ; aucun test live.",
)
req(
    "P34",
    "P34 OD-18 arbitrations and missing contracts",
    "IMPLEMENTED",
    docs=[
        PLAN,
        CONTEXT,
        DESIGN,
        "docs/aak/adapters/AAK_Real_Adapters_v1.md",
        "docs/aak/AAK_Decisions_2026-11-05.md",
    ],
    code=[
        "crates/aak-ports/src/lib.rs",
        "crates/aak-collectors-real/src/remediation_real.rs",
        "crates/aak-collectors-real/src/ec_exec.rs",
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "crates/aak-core/src/stage4_and_5.rs",
        "src-tauri/src/snapshot.rs",
    ],
    tests=[
        "crates/aak-collectors-real/src/remediation_real.rs",
        "crates/aak-collectors-real/src/ec_exec.rs",
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "crates/aak-core/tests/stage5_declared_scope.rs",
        "crates/aak-adapters-sim/src/sim_ports_and_alfred.rs",
    ],
    notes="OD-18 macOS 27.2.1 (26B131) ; registre v2.6 (OD-19 a OD-24) ; read_pre_state et rollback EC ; NetworkEvidence brut ; parseurs voisins ; CIDR declares bornes. Aucun test live.",
)
req(
    "P35",
    "P35 explicit network mode in the orchestrator",
    "PARTIAL",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/adapters/AAK_Real_Adapters_v1.md"],
    code=[
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/ipc_dto.rs",
        "crates/aak-core/src/stage6_network.rs",
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "src-ui/src/cockpit-app.ts",
        "src-ui/src/types.ts",
    ],
    tests=[
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/ipc_dto.rs",
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "src-ui/src/cockpit-app.test.ts",
    ],
    notes="NetworkMode Simulated/Real, DTO networkMode, formulaire, refus hors TEST ; read_neighbors et catalogue_port. Etape 6 reelle non branchee : liste de cibles operateur requise.",
)
req(
    "P36",
    "P36 declared target list and bounded passes",
    "PARTIAL",
    docs=[
        PLAN,
        CONTEXT,
        DESIGN,
        "docs/aak/AAK_Decisions_2026-11-05.md",
        "docs/aak/network/AAK_Liste_Cibles_v1.md",
    ],
    code=["crates/aak-core/src/target_list.rs", "crates/aak-ports/src/lib.rs"],
    tests=["crates/aak-core/tests/target_list_contract.rs"],
    notes="Contrat TOML OD-25, bornes 128/256 Kio, validation avec index, digest canonique ; OD-26 passe de 10 min. Import UI, snapshot et execution reelle non cables.",
)
req(
    "P37",
    "P37 target list import and persistence",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/network/AAK_Liste_Cibles_v1.md"],
    code=[
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/ipc_dto.rs",
        "src-tauri/src/snapshot.rs",
        "src-ui/src/cockpit-app.ts",
        "src-ui/src/types.ts",
    ],
    tests=[
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/snapshot.rs",
        "src-ui/src/cockpit-app.test.ts",
    ],
    notes="Stage6ImportTargets, bornes 256 Kio, CIDR declares obligatoires, liste conservee si refus, persistance snapshot et restauration, projection networkTargets/targetListDigest, UI d'import.",
)
req(
    "P38",
    "P38 observed peers, confirmation, and R19",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/network/AAK_Liste_Cibles_v1.md"],
    code=[
        "crates/aak-core/src/target_list.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/snapshot.rs",
        "src-tauri/src/ipc_dto.rs",
        "src-ui/src/cockpit-app.ts",
    ],
    tests=[
        "crates/aak-core/tests/target_list_contract.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "src-ui/src/cockpit-app.test.ts",
    ],
    notes="Stage6ObserveTargets (Real only), Stage6ConfirmTargets, etats R19 a cinq valeurs, persistance observed_peers, projection targetObservations. Aucune inclusion automatique.",
)
req(
    "P39",
    "P39 bounded real network execution",
    "PARTIAL",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/network/AAK_Liste_Cibles_v1.md"],
    code=[
        "crates/aak-adapters-sim/src/volume_store_and_key.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/snapshot.rs",
        "src-tauri/src/ipc_dto.rs",
        "src-ui/src/cockpit-app.ts",
    ],
    tests=["src-tauri/src/orchestrator/mod.rs", "src-ui/src/cockpit-app.test.ts"],
    notes="persist_network_evidence (namespace 0x80), file deterministe, 16 couples par appel, echeance 10 min, aucun rejeu, cloture partielle NETWORK_COVERAGE_PARTIAL, masques SOA, rapport. Aucun test live.",
)
req(
    "P40",
    "P40 complete R19",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/network/AAK_Liste_Cibles_v1.md"],
    code=[
        "crates/aak-core/src/target_list.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/snapshot.rs",
        "src-tauri/src/ipc_dto.rs",
        "src-ui/src/cockpit-app.ts",
    ],
    tests=[
        "crates/aak-core/tests/target_list_contract.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    notes="Exclusion explicite, resolution de conflit MAC (adoption ou exclusion), preuve AAK-R19-V1 par actif, masques SOA, comptes et reserve R19_CACHE_PARTIAL dans le rapport. Pas de ControlRecord hote.",
)
req(
    "P41",
    "P41 complete FR/EN UI and packaging",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/packaging/AAK_Packaging_v1.md"],
    code=[
        "src-ui/src/i18n.ts",
        "src-ui/src/cockpit-app.ts",
        "src-tauri/tauri.conf.json",
        "scripts/verify-package.sh",
    ],
    tests=["src-ui/src/i18n.test.ts", "scripts/verify-package.sh"],
    notes="65 affectations textContent via t(), 262 entrees FR/EN, 3 tests de parite, bundle actif avec icones icns/ico, verification statique du paquet. Aucune signature.",
)
req(
    "P42",
    "P42 F1 replay harness",
    "PARTIAL",
    docs=[PLAN, CONTEXT, DESIGN],
    code=["src-tauri/src/f1_replay.rs", "src-tauri/src/orchestrator/mod.rs"],
    tests=["src-tauri/src/f1_replay.rs"],
    notes="Rejeu 3->8 par UiEvent, mode Real avec liste TOML, refus PRODUCTION, trace JSON AAK-F1-REPLAY-V1 sans secret. Squelette : gate F1 non satisfaite.",
)
req(
    "P43",
    "P43 residual i18n and declared services",
    "IMPLEMENTED",
    docs=[
        PLAN,
        CONTEXT,
        DESIGN,
        "docs/aak/network/AAK_Liste_Cibles_v1.md",
        "docs/aak/AAK_Decisions_2026-11-05.md",
    ],
    code=[
        "src-ui/src/cockpit-app.ts",
        "src-ui/src/i18n.ts",
        "crates/aak-core/src/target_list.rs",
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/snapshot.rs",
    ],
    tests=[
        "src-ui/src/i18n.test.ts",
        "src-ui/src/cockpit-app.test.ts",
        "crates/aak-core/tests/target_list_contract.rs",
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    notes="Ecran de mission traduit, innerHTML sans francais, OD-27 services fermes, mapping service->controles/port, file par services, OD-28 R03 UNAVAILABLE. Un port par controle.",
)
req(
    "P44",
    "P44 EC corrective loop",
    "PARTIAL",
    docs=[PLAN, CONTEXT, DESIGN],
    code=[
        "crates/aak-core/src/stage7_hosts.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/ipc_dto.rs",
        "src-tauri/src/snapshot.rs",
        "src-ui/src/cockpit-app.ts",
    ],
    tests=["crates/aak-core/src/stage7_hosts.rs", "src-tauri/src/orchestrator/mod.rs"],
    notes="Evénements propose/approve/execute/rollback, 14 gardes via is_ec_executable_with_profile, exception labo consignee, relecture independante, rollback non credite, ecOutcomes persistes. Aucune execution reelle.",
)
req(
    "P45",
    "P45 degraded host-only path",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN],
    code=[
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/ipc_dto.rs",
        "src-tauri/src/snapshot.rs",
        "src-ui/src/cockpit-app.ts",
    ],
    tests=["src-tauri/src/orchestrator/mod.rs"],
    notes="Stage6DeclareHostOnly, politique OpenHostOnlyFallbackPolicy, phase bloquee verifiee, route vers etape 7, reserve de couverture. Aucun actif reseau cree.",
)
req(
    "P46",
    "P46 R19 in the final report",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN],
    code=["crates/aak-core/src/report.rs", "src-tauri/src/orchestrator/mod.rs"],
    tests=[
        "crates/aak-core/tests/candidate_ruleset_digest.rs",
        "crates/aak-core/src/report.rs",
    ],
    notes="R19Summary (6 comptes + cache_partial), champ ReportCandidate, digest AAKREPORT4, vecteur gele mis a jour, section PDF informative P3 sans verdict.",
)
req(
    "P47",
    "P47 capability manifest aligned",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN],
    code=["crates/aak-ports/src/capability.rs", "capabilities/v1/manifest.json"],
    tests=["crates/aak-ports/tests/capability_manifest_complete.rs"],
    notes="Statuts reseau/EC alignes sur le code (IMPLEMENTED_UNTESTED, UNAVAILABLE motives, NOT_APPLICABLE macOS), squelette Rust et JSON identiques, aucune AVAILABLE_VERIFIED sans preuve.",
)
req(
    "P48",
    "P48 repository hygiene, quality gate, export",
    "IMPLEMENTED",
    docs=["README.md", "SECURITY.md", "docs/README.md", PLAN, CONTEXT, DESIGN],
    code=[
        "Makefile",
        "scripts/check-all.sh",
        "scripts/export-source.sh",
        ".cargo/audit.toml",
        "rust-toolchain.toml",
        "Cargo.toml",
    ],
    tests=["scripts/check-all.sh", "scripts/export-source.sh"],
    notes="Toolchain epinglee, fmt/clippy configures, make check, audit cargo (RUSTSEC-2026-0387 documente), export 280 fichiers 5,4 Mo avec manifeste. Decomposition non faite.",
)
req(
    "P49",
    "P49 resolver allowlist and probe guards",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "SECURITY.md"],
    code=[
        "crates/aak-collectors-real/src/local_identity.rs",
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "scripts/export-source.sh",
        "scripts/verify-v1-limitee.sh",
    ],
    tests=[
        "crates/aak-collectors-real/src/local_identity.rs",
        "crates/aak-collectors-real/src/network_real/mod.rs",
    ],
    notes="Allowlist complete (arp/route/ping/dscacheutil/networksetup/tcpdump/smbutil/showmount/openssl), test de couverture des littéraux, arp reel, is_safe_hostname, artefacts purges, journal assaini, export hors depot.",
)
req(
    "P50",
    "P50 collector mode and test determinism",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN],
    code=[
        "src-tauri/src/orchestrator/mod.rs",
        "src-tauri/src/ipc_dto.rs",
        "crates/aak-collectors-real/src/local_identity.rs",
    ],
    tests=[
        "src-tauri/src/orchestrator/tests.rs",
        "src-tauri/tests/f2_incident_matrix.rs",
    ],
    notes="CollectorMode Auto/Simulated/Real, refus Simulated en production, tests et F1 en Simulated, drainage des pipes a 2 s.",
)
req(
    "P51",
    "P51 dead surface reduction",
    "PARTIAL",
    docs=[PLAN, CONTEXT],
    code=[
        "src-tauri/src/lib.rs",
        "crates/aak-collectors-real/src/network_real/mod.rs",
        "crates/aak-adapters-sim/src/volume_store_and_key.rs",
    ],
    tests=["scripts/check-all.sh"],
    notes="ipc_commands supprime (97 lignes), catalogue_port et key_a_dir retires. Sept fonctions publiques a reference unique restent.",
)
req(
    "P52",
    "P52 dead code completion and first dedup",
    "PARTIAL",
    docs=[PLAN, CONTEXT],
    code=[
        "crates/aak-core/src/deletion.rs",
        "crates/aak-core/src/stage8_report_and_closure.rs",
        "crates/aak-export/src/lib.rs",
        "crates/aak-export/src/trust.rs",
        "crates/aak-ports/src/capability.rs",
        "crates/aak-testkit/src/builders.rs",
        "crates/aak-collectors-real/src/local_identity.rs",
        "crates/aak-export/Cargo.toml",
    ],
    tests=["crates/aak-collectors-real/src/local_identity.rs"],
    notes="7 fonctions mortes supprimees, parseur MAC dedouble, dependance scrypt directe retiree. Reste : hex, prefixe volume, bijections.",
)
# V1-V9
for i in range(1, 10):
    req(
        f"V{i}",
        f"Politique V{i}",
        "DECIDED",
        docs=["docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md"],
    )
req(
    "V1",
    "Registre explicite des 50 contrôles",
    "IMPLEMENTED",
    docs=[G01_DOC, "docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md"],
    code=["rules/v1/g01.toml"],
    tests=["crates/aak-core/tests/g01_every_control_has_rule_or_na.rs"],
)
req(
    "V2",
    "Priorisation P1-P4",
    "IMPLEMENTED",
    docs=[G01_DOC],
    code=["rules/v1/g01.toml"],
    tests=["crates/aak-core/tests/g01_priority_derivation.rs"],
)
req(
    "V3",
    "Incertitude distincte de la gravité",
    "IMPLEMENTED",
    docs=["docs/aak/corpus/AAK_Moteur_de_Regles.md"],
    code=["crates/aak-core/src/rules_engine.rs"],
    tests=["crates/aak-core/tests/no_invented_priority_formula.rs"],
)
req(
    "V4",
    "Couverture par couple poste-contrôle",
    "IMPLEMENTED",
    docs=["docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md"],
    code=["crates/aak-core/src/stage7_hosts.rs"],
    tests=["crates/aak-core/src/stage7_hosts.rs"],
)
req(
    "V5",
    "Seuil 70 % et réseau séparé",
    "IMPLEMENTED",
    docs=["docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md"],
    code=["crates/aak-core/src/stage8_report_and_closure.rs"],
    tests=["crates/aak-core/src/stage8_report_and_closure.rs"],
)
req(
    "V6",
    "Rapport final partiel",
    "PARTIAL",
    docs=["docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md", DESIGN],
    code=["crates/aak-core/src/stage8_report_and_closure.rs"],
    tests=["crates/aak-core/src/stage8_report_and_closure.rs"],
    notes="Rapport partiel couvert par Stage 8; qualification non exécutée.",
)
req(
    "V7",
    "Budget de finalisation",
    "IMPLEMENTED",
    docs=[G05_DOC],
    code=["crates/aak-core/src/budget.rs"],
    tests=["crates/aak-core/tests/g05_size_accounting.rs"],
)
req(
    "V8",
    "Dépassement de budget",
    "IMPLEMENTED",
    docs=[G05_DOC],
    code=["crates/aak-core/src/budget.rs"],
    tests=["crates/aak-core/tests/g05_size_accounting.rs"],
)
req(
    "V9",
    "Profil unique",
    "DECIDED",
    docs=["docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md"],
)

# A1-A7
for i in range(1, 8):
    req(
        f"A{i}",
        f"Politique A{i}",
        "PARTIAL",
        docs=["docs/aak/corpus/mise-a-jour-section-25-authentification-permissions.md"],
        code=[
            "crates/aak-adapters-sim/src/auth_and_secrets.rs",
            "crates/aak-core/src/stage4_and_5.rs",
        ],
        tests=["src-tauri/src/orchestrator/mod.rs"],
        notes="Comportement couvert par tests Stage 5; qualification production non faite.",
    )

# 1A-01..07
one_a = {
    "1A-01": (
        "Snapshot payload/ActivationRecord",
        "crates/aak-adapters-sim/src/volume_store_and_key.rs",
        [
            "crates/aak-adapters-sim/tests/snapshot_unknown_payload_preserved.rs",
            "crates/aak-adapters-sim/tests/latest_snapshot_requires_payload.rs",
        ],
    ),
    "1A-02": (
        "Limite d'intégrité credentials",
        "crates/aak-adapters-sim/src/auth_and_secrets.rs",
        ["crates/aak-adapters-sim/src/lib.rs"],
    ),
    "1A-03": (
        "Backup B SIMULATED",
        "crates/aak-core/src/stage8_report_and_closure.rs",
        ["crates/aak-core/src/stage8_report_and_closure.rs"],
    ),
    "1A-04": (
        "Protection handle export",
        "src-tauri/src/orchestrator/mod.rs",
        ["src-tauri/src/orchestrator/mod.rs"],
    ),
    "1A-05": (
        "UI recovery refresh",
        "src-ui/src/cockpit-app.ts",
        ["src-ui/src/recovery_banner_after_error.spec.ts"],
    ),
    "1A-06": (
        "Partial/priority",
        "crates/aak-core/src/rules_engine.rs",
        [
            "crates/aak-adapters-sim/tests/partial_not_valide.rs",
            "crates/aak-core/tests/no_invented_priority_formula.rs",
        ],
    ),
    "1A-07": (
        "Activation preflight",
        "src-tauri/src/orchestrator/mod.rs",
        ["src-tauri/src/orchestrator/mod.rs"],
    ),
}
for rid, (title, code, tests) in one_a.items():
    req(rid, title, "IMPLEMENTED", docs=[PLAN, DESIGN], code=[code], tests=tests)

# G-01..G-07 + AP-01 (acceptance production, remplace G-08)
for rid, title, status, doc, code, tests, notes in [
    (
        "G-01",
        "Registre 50 contrôles",
        "IMPLEMENTED",
        G01_DOC,
        ["rules/v1/g01.toml", "crates/aak-core/src/rules_registry.rs"],
        [
            "crates/aak-core/tests/g01_every_control_has_rule_or_na.rs",
            "crates/aak-core/tests/rules_hash.rs",
        ],
        "",
    ),
    (
        "G-02",
        "Adaptateurs multi-OS",
        "IMPLEMENTED",
        G02_DOC,
        [
            "crates/aak-collectors-real/src/m01_to_m03_collectors.rs",
            "crates/aak-adapters-sim/src/sim_ports_and_alfred.rs",
        ],
        [
            "crates/aak-collectors-real/tests/g02_os_matrix.rs",
            "crates/aak-collectors-real/tests/g02_parser_fixtures.rs",
        ],
        "",
    ),
    (
        "G-03",
        "Persistance/récupération",
        "IMPLEMENTED",
        G03_DOC,
        ["crates/aak-adapters-sim/src/volume_store_and_key.rs"],
        [
            "crates/aak-adapters-sim/tests/g03_crash_points.rs",
            "crates/aak-adapters-sim/tests/g03_concurrency.rs",
        ],
        "",
    ),
    (
        "G-04",
        "Crypto interne/matériel",
        "IMPLEMENTED",
        G04_DOC,
        ["crates/aak-adapters-sim/src/auth_and_secrets.rs"],
        ["crates/aak-adapters-sim/tests/g04_verifier_integrity.rs"],
        "",
    ),
    (
        "G-05",
        "Budget de finalisation",
        "IMPLEMENTED",
        G05_DOC,
        ["crates/aak-core/src/budget.rs"],
        ["crates/aak-core/tests/g05_size_accounting.rs"],
        "",
    ),
    (
        "G-06",
        "Rétention/exception recette",
        "IMPLEMENTED",
        G06_DOC,
        ["crates/aak-core/src/retention.rs"],
        [
            "crates/aak-core/tests/retention_12_months_last_activity.rs",
            "crates/aak-core/tests/recette_exception.rs",
        ],
        "",
    ),
    (
        "G-07",
        "Matrice de traçabilité",
        "IMPLEMENTED",
        G07_DOC,
        [TRACE],
        ["crates/aak-core/tests/g07_requirement_links.rs"],
        "",
    ),
    (
        "AP-01",
        "Acceptance production",
        "DECIDED",
        ACCEPTANCE,
        [CHECK_PRODUCTION],
        [ACCEPTANCE_TEST],
        "Remplace G-08 ; matrice et arithmétique macOS/Windows dans docs/ACCEPTANCE-PRODUCTION.md.",
    ),
]:
    req(rid, title, status, docs=[doc], code=code, tests=tests, notes=notes)

# P0-P7
for i, title, doc, code, tests in [
    (
        0,
        "P0 Socle de vérité",
        "docs/aak/AAK_Plan_V1_Complete.md",
        ["crates/aak-ports/src/origin.rs", "crates/aak-ports/src/capability.rs"],
        [
            "crates/aak-ports/tests/event_origin_required.rs",
            "crates/aak-ports/tests/capability_manifest_complete.rs",
        ],
    ),
    (
        1,
        "P1 Corrections 1A",
        PLAN,
        ["crates/aak-adapters-sim/src/volume_store_and_key.rs"],
        ["crates/aak-adapters-sim/tests/snapshot_unknown_payload_preserved.rs"],
    ),
    (
        2,
        "P2 G-01",
        G01_DOC,
        ["rules/v1/g01.toml"],
        ["crates/aak-core/tests/g01_every_control_has_rule_or_na.rs"],
    ),
    (
        3,
        "P3 G-02",
        G02_DOC,
        ["crates/aak-collectors-real/src/m01_to_m03_collectors.rs"],
        ["crates/aak-collectors-real/tests/g02_os_matrix.rs"],
    ),
    (
        4,
        "P4 G-03",
        G03_DOC,
        ["crates/aak-adapters-sim/src/volume_store_and_key.rs"],
        ["crates/aak-adapters-sim/tests/g03_crash_points.rs"],
    ),
    (
        5,
        "P5 G-04",
        G04_DOC,
        ["crates/aak-adapters-sim/src/auth_and_secrets.rs"],
        ["crates/aak-adapters-sim/tests/g04_verifier_integrity.rs"],
    ),
    (
        6,
        "P6 G-05",
        G05_DOC,
        ["crates/aak-core/src/budget.rs"],
        ["crates/aak-core/tests/g05_size_accounting.rs"],
    ),
    (
        7,
        "P7 G-06",
        G06_DOC,
        ["crates/aak-core/src/retention.rs"],
        ["crates/aak-core/tests/retention_12_months_last_activity.rs"],
    ),
]:
    req(
        f"P{i}",
        title,
        "IMPLEMENTED",
        docs=[PLAN, CONTEXT, DESIGN, doc],
        code=code,
        tests=tests,
    )

# P8-P10 (latest implementation phases).
req(
    "P8",
    "P8 G-07 traceability",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, G07_DOC],
    code=[TRACE],
    tests=["crates/aak-core/tests/g07_requirement_links.rs"],
)
req(
    "P9",
    "P9 Acceptance production",
    "DECIDED",
    docs=[PRODUCTION, SCOPE, ACCEPTANCE, DECISIONS],
    code=[CHECK_PRODUCTION],
    tests=[ACCEPTANCE_TEST],
    notes="Remplace G-08 ; preuves PR8 à produire.",
)
req(
    "P10",
    "P10 D4 rules runtime",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, G01_DOC],
    code=[
        "crates/aak-core/src/rules_runtime.rs",
        "crates/aak-adapters-sim/src/sim_ports_and_alfred.rs",
    ],
    tests=[
        "crates/aak-core/tests/rules_hash.rs",
        "crates/aak-core/tests/rules_registry.rs",
    ],
)

req(
    "P11",
    "P11 D2/D3 network plans",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, G02_DOC],
    code=[
        "crates/aak-core/src/stage6_network.rs",
        "crates/aak-adapters-sim/src/sim_ports_and_alfred.rs",
    ],
    tests=[
        "crates/aak-core/tests/scope_guard_rejects_public_or_ambiguous.rs",
        "crates/aak-core/tests/net07_zero_packets.rs",
        "crates/aak-core/tests/discovery_plan_approval.rs",
        "crates/aak-core/tests/r20_separate_approval.rs",
        "crates/aak-core/tests/auto_attach_requires_hostname_hwid.rs",
        "crates/aak-core/tests/ambiguous_candidate_human.rs",
        "crates/aak-core/tests/display_name_unique.rs",
    ],
)

req(
    "P12",
    "P12 E3 real report",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN],
    code=["crates/aak-core/src/report.rs", "src-tauri/src/orchestrator/mod.rs"],
    tests=[
        "crates/aak-core/tests/report_blocked_below_70.rs",
        "crates/aak-core/tests/candidate_ruleset_digest.rs",
        "crates/aak-core/tests/coverage_recomputed.rs",
    ],
)

req(
    "P13",
    "P13 E4a export core",
    "PARTIAL",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/e4/AAK_E4_Export_v1.md"],
    code=["crates/aak-export/src/lib.rs", "src-tauri/src/orchestrator/mod.rs"],
    tests=["crates/aak-export/tests/export_pipeline.rs"],
    notes="Cœur et intégration Stage8 livrés ; lecteur UI et remise TEST locale livrés en P15.",
)

req(
    "P14",
    "P14 E4b Stage8 export integration",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/e4/AAK_E4_Export_v1.md"],
    code=["src-tauri/src/orchestrator/mod.rs"],
    tests=["src-tauri/src/orchestrator/mod.rs"],
)
req(
    "P15",
    "P15 E4c reader UI and local TEST delivery",
    "PARTIAL",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/e4/AAK_E4_Export_v1.md"],
    code=["src-tauri/src/commands.rs", "src-ui/src/cockpit-app.ts"],
    tests=["src-ui/src/mock-bridge.test.ts", "src-tauri/src/orchestrator/mod.rs"],
    notes="Lecteur UI et remise TEST locale livrés ; destinataire externe/X25519/PDF complet/qualification restent ouverts.",
)
req(
    "P16",
    "P16 H10-H26 real collectors",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, G02_DOC],
    code=[
        "crates/aak-collectors-real/src/m04_identity_collectors.rs",
        "crates/aak-collectors-real/src/m05_exposure_collectors.rs",
        "crates/aak-collectors-real/src/m06_peripherals_collectors.rs",
        "crates/aak-collectors-real/src/m07_software_collectors.rs",
        "crates/aak-collectors-real/src/m08_backup_collectors.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    tests=[
        "crates/aak-collectors-real/tests/g02_host_m04_m08.rs",
        "crates/aak-collectors-real/src/lib.rs",
    ],
    notes="14 collecteurs réels ; H11/H23/H26 bloqués par décisions ouvertes, H15/H19/H21 N/A macOS, H20 macOS indisponible. Statuts IMPLEMENTED_UNTESTED, aucune qualification macOS 27.2/Windows 26H2.",
)
req(
    "P18",
    "P18 E5 export secret lifecycle",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/e5/AAK_E5_Secret_v1.md"],
    code=[
        "crates/aak-core/src/stage8_report_and_closure.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    tests=[
        "crates/aak-core/src/stage8_report_and_closure.rs",
        "src-ui/src/secret-ui.test.ts",
    ],
    notes="60/600/4200/600, masquage sans destruction, fin explicite; non qualifié production.",
)
req(
    "P23",
    "P23 F2 incident matrix",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/f2/AAK_F2_Incidents_v1.md"],
    code=[
        "src-tauri/src/orchestrator/mod.rs",
        "crates/aak-adapters-sim/src/volume_store_and_key.rs",
    ],
    tests=[
        "src-tauri/tests/f2_incident_matrix.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    notes="13 incidents, non-rejeu et réconciliation; réseau/EC réels et pannes physiques non qualifiés.",
)
req(
    "P24",
    "P24 F3 feasibility report",
    "IMPLEMENTED",
    docs=[
        PLAN,
        CONTEXT,
        DESIGN,
        "docs/aak/f3/AAK_F3_Bilan_v1.md",
        "reports/v1/acceptance/F3-bilan.md",
    ],
    code=["capabilities/v1/manifest.json", "scripts/check-capabilities.sh"],
    tests=["crates/aak-ports/tests/capability_manifest_complete.rs"],
    notes="Bilan par fonction, réserves, 136 capacités; F1/acceptance production non exécutés.",
)
req(
    "P26",
    "P26 T3 signature, trust, and recipient binding",
    "PARTIAL",
    docs=[
        PLAN,
        CONTEXT,
        DESIGN,
        "docs/aak/t3/AAK_T3_Signature_Confiance_v1.md",
        "docs/aak/e4/AAK_E4_Export_v1.md",
    ],
    code=[
        "crates/aak-export/src/trust.rs",
        "crates/aak-export/src/lib.rs",
        "crates/aak-export/src/age_profile.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    tests=[
        "crates/aak-export/src/trust.rs",
        "crates/aak-export/tests/export_pipeline.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    notes="T3-CORE/T3-R en TEST; T3-HW bloqué par OD-1.",
)
req(
    "P27",
    "P27 V1 limited definitive closure with reserves",
    "IMPLEMENTED",
    docs=[
        "reports/v1/acceptance/CLOTURE-V1-LIMITEE.md",
        "docs/aak/closure/AAK_Perimetre_V1_Limitee_v1.md",
        "docs/aak/closure/AAK_Runbook_Demo_v1.md",
    ],
    code=["scripts/make-baseline.sh", "scripts/verify-v1-limitee.sh"],
    tests=["reports/v1/acceptance/verification-v1-limitee.txt"],
    notes="Baseline 197 fichiers, 327 tests Rust, 98 Vitest; 61 confirmés, 12 partiels, 1 reporté au questionnaire.",
)
req(
    "P25",
    "P25 E7 closure checklist and ClosureRecord",
    "IMPLEMENTED",
    docs=[
        PLAN,
        CONTEXT,
        DESIGN,
        "docs/aak/e7/AAK_E7_Cloture_v1.md",
        "docs/aak/e7/AAK_E7_Plan_Suppression_v1.md",
    ],
    code=[
        "crates/aak-core/src/closure.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "crates/aak-adapters-sim/src/volume_store_and_key.rs",
    ],
    tests=["src-tauri/src/orchestrator/mod.rs", "crates/aak-core/src/closure.rs"],
    notes="Gates DEMO/COMPLETE, réserves 801-808, record persisté sur A, relecture et refus si absent; F1/acceptance production non exécutés.",
)
req(
    "P22",
    "P22 i18n and AL-1/AL-2",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/alfred/AAK_AL1_AL2_v1.md"],
    code=[
        "src-ui/src/i18n.ts",
        "src-ui/src/cockpit-app.ts",
        "crates/aak-adapters-sim/src/sim_ports_and_alfred.rs",
    ],
    tests=[
        "src-ui/src/i18n.test.ts",
        "src-ui/src/cockpit-app.test.ts",
        "crates/aak-adapters-sim/tests/alfred_boundaries.rs",
    ],
    notes="Sélecteur FR/EN, dictionnaire runtime, Alfred bilingue, AL-2; fallback français pour texte non répertorié, IA non livrée.",
)
req(
    "P21",
    "P21 E4 age delivery, full PDF, reader",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/e4/AAK_E4_Export_v1.md"],
    code=[
        "crates/aak-export/src/age_profile.rs",
        "crates/aak-export/src/lib.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    tests=[
        "crates/aak-export/tests/export_pipeline.rs",
        "crates/aak-export/src/age_profile.rs",
    ],
    notes="PK-X25519-V1 et SECRET-SCRYPT-V1, PDF multi-page avec empreinte JSON, lecteur T1.1; T3/OS/build non qualifiés.",
)
req(
    "P20",
    "P20 E2 action plan",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/e2/AAK_E2_Actions_v1.md"],
    code=[
        "crates/aak-core/src/action.rs",
        "crates/aak-core/src/report.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "src-ui/src/cockpit-app.ts",
    ],
    tests=[
        "crates/aak-core/src/action.rs",
        "crates/aak-core/src/report.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "src-ui/src/cockpit-app.test.ts",
    ],
    notes="Plan d'action lié aux constats, confirmation/justification, risque dirigeant, EC refusée sans adaptateur, digest AAKREPORT3, gel après soumission.",
)
req(
    "P19",
    "P19 E6 real TEST Backup B",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, "docs/aak/e6/AAK_E6_BackupB_v1.md"],
    code=[
        "crates/aak-core/src/backup.rs",
        "crates/aak-adapters-sim/src/volume_store_and_key.rs",
        "src-tauri/src/orchestrator/mod.rs",
    ],
    tests=["crates/aak-core/src/backup.rs", "src-tauri/src/orchestrator/mod.rs"],
    notes="Package AAKB1, relecture SHA-256, opt-in TEST, point B DEFERRED; restauration réelle acceptance production.",
)
req(
    "P17",
    "P17 H26 attributed declaration",
    "IMPLEMENTED",
    docs=[PLAN, CONTEXT, DESIGN, G02_DOC],
    code=[
        "src-tauri/src/h26.rs",
        "src-tauri/src/orchestrator/mod.rs",
        "crates/aak-core/src/stage7_hosts.rs",
        "src-ui/src/cockpit-app.ts",
    ],
    tests=[
        "src-tauri/src/orchestrator/mod.rs",
        "crates/aak-core/src/stage7_hosts.rs",
        "src-ui/src/cockpit-app.test.ts",
    ],
    notes="Déclaration attribuée, persistée sur Clé A, statut Declared, couverture 17/22 si présente ; aucune restauration ; non qualifiée macOS 27.2/Windows 26H2.",
)

# 50 controls from G-01.
with G01.open("rb") as handle:
    registry = tomllib.load(handle)
for control in registry["control"]:
    docs = [G01_DOC]
    cid = control["id"]
    kind = control["kind"]
    number = int(cid[2:])
    if kind == "OUT_OF_SCOPE_PRODUCT":
        status = "DECIDED"
        notes = "Non-goal permanent du produit (OD-17) : CVE jamais implémentées ; exclu de la couverture."
        code = ["rules/v1/g01.toml", "crates/aak-core/src/rules_registry.rs"]
        tests = ["crates/aak-core/tests/g01_every_control_has_rule_or_na.rs"]
        req(
            cid,
            control["label"],
            status,
            docs=[G01_DOC, DEC],
            code=code,
            tests=tests,
            notes=notes,
        )
        continue
    if kind == "POLICY_UNRESOLVED":
        status = "DEFERRED"
        notes = control.get("blocked_by") or "POLICY_UNRESOLVED"
    elif cid.startswith("H") and number <= 9:
        status = "PARTIAL"
        notes = "Collecteur réel implémenté, non testé sur macOS 27.2/Windows 26H2."
    elif cid == "H-26":
        status = "IMPLEMENTED"
        notes = "Déclaration attribuée P17, persistée sur Clé A et couverte comme Declared ; aucune restauration ; non qualifiée macOS 27.2/Windows 26H2."
    else:
        status = "PARTIAL"
        notes = "Collecteur réel implémenté, non testé sur macOS 27.2/Windows 26H2."
    if cid == "R-13":
        status = "IMPLEMENTED"
        notes = "Règle F3 : TLS < 1.2 non conforme ; certificat expiré + LocalAnchored non conforme ; self-signed/hostname mismatch/cipher faible incertain ; sonde native Windows SslStream."
        docs = [G01_DOC, DEC_F3]
        code = [
            "crates/aak-collectors-real/src/network_real/mod.rs",
            "crates/aak-collectors-real/src/network_real/parsers.rs",
            "rules/v1/g01.toml",
        ]
        tests = [
            "cargo test -p aak-collectors-real",
            "cargo test -p aak-core --test g01_priority_derivation",
        ]
    elif cid == "H-11":
        status = "IMPLEMENTED"
        notes = "Règle F3 metadata-only : comptes interactifs activés, aucun hash ; exceptions PKINIT/SmartCard/SSO ; noms internes, redacted shareable."
        docs = [G01_DOC, DEC_F3]
        code = [
            "crates/aak-collectors-real/src/m04_identity_collectors.rs",
            "rules/v1/g01.toml",
        ]
        tests = [
            "cargo test -p aak-collectors-real",
            "cargo test -p aak-core --test g01_priority_derivation",
        ]
    elif cid.startswith("R"):
        code = ["crates/aak-adapters-sim/src/sim_ports_and_alfred.rs"]
        tests = [
            "cargo test -p aak-adapters-sim",
            "crates/aak-collectors-real/tests/g02_os_matrix.rs",
        ]
    elif number <= 9:
        code = ["crates/aak-collectors-real/src/m01_to_m03_collectors.rs"]
        tests = [
            "crates/aak-collectors-real/tests/g02_os_matrix.rs",
            "crates/aak-collectors-real/tests/g02_parser_fixtures.rs",
        ]
    else:
        module = (
            "m04_identity_collectors"
            if number <= 15
            else "m05_exposure_collectors"
            if number <= 18
            else "m06_peripherals_collectors"
            if number <= 21
            else "m07_software_collectors"
            if number <= 24
            else "m08_backup_collectors"
        )
        code = [f"crates/aak-collectors-real/src/{module}.rs"]
        tests = ["crates/aak-collectors-real/tests/g02_host_m04_m08.rs"]
    if cid == "H-23":
        code = [
            "crates/aak-collectors-real/src/m01_to_m03_collectors.rs",
            "rules/v1/g01.toml",
        ]
    if cid == "H-26":
        code = [
            "src-tauri/src/h26.rs",
            "src-tauri/src/orchestrator/mod.rs",
            "crates/aak-core/src/stage7_hosts.rs",
        ]
        tests = [
            "src-tauri/src/orchestrator/mod.rs",
            "crates/aak-core/src/stage7_hosts.rs",
            "src-ui/src/cockpit-app.test.ts",
        ]
    req(
        cid,
        control["label"],
        status,
        docs=docs if "docs" in locals() else [G01_DOC],
        code=code,
        tests=tests,
        notes=notes,
    )

# Validate paths before writing.
missing = []
for item in REQUIREMENTS:
    for path in item["docs"] + item["code"]:
        if not (ROOT / path).exists():
            missing.append((item["id"], path))
    for path in item["tests"]:
        if path.startswith("cargo "):
            continue
        if not (ROOT / path).exists():
            missing.append((item["id"], path))
if missing:
    raise SystemExit(
        "missing traceability targets: " + json.dumps(missing, ensure_ascii=False)
    )

ids = [item["id"] for item in REQUIREMENTS]
if len(ids) != len(set(ids)):
    raise SystemExit("duplicate requirement ids")


def toml_text() -> str:
    lines = [
        "# AAK G-07 — matrice exigence -> documentation/code/tests",
        "version = 1",
        "",
    ]
    for item in REQUIREMENTS:
        lines.append("[[requirement]]")
        for key in ["id", "title", "status", "docs", "code", "tests", "notes"]:
            lines.append(f"{key} = {json.dumps(item[key], ensure_ascii=False)}")
        lines.append("")
    return "\n".join(lines)


def markdown_text() -> str:
    counts: dict[str, int] = {}
    for item in REQUIREMENTS:
        counts[item["status"]] = counts.get(item["status"], 0) + 1
    lines = [
        "# AAK G-07 — Matrice de traçabilité",
        "",
        "Version : 1.6 — 17 novembre 2026",
        "Statut : matrice générée et vérifiée ; aucune exigence sans lien.",
        f"Entrées : **{len(REQUIREMENTS)}** — "
        + ", ".join(f"{k}={v}" for k, v in sorted(counts.items())),
        "",
        "## 1. Sources",
        "",
        "- `docs/aak/AAK_Decisions_2026-11-05.md` (Q1–Q11, OD-1–OD-13).",
        "- `docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md` (V1–V9).",
        "- `docs/aak/corpus/mise-a-jour-section-25-authentification-permissions.md` (A1–A7).",
        "- `docs/PLAN.md` (P0–P52, 1A-01–1A-07).",
        "- `rules/v1/g01.toml` (50 contrôles).",
        "",
        "## 2. Statuts",
        "",
        "| Statut | Sens |",
        "|---|---|",
        "| `IMPLEMENTED` | Code et tests présents. |",
        "| `PARTIAL` | Couverture partielle ou TEST seulement. |",
        "| `DECIDED` | Décision documentée, implémentation non requise dans cette phase. |",
        "| `DEFERRED` | Travail différé avec motif. |",
        "| `OPEN` | Input/qualification manquante. |",
        "",
        "## 3. Couverture par famille",
        "",
        "| Famille | Entrées |",
        "|---|---|",
    ]
    families = [
        ("Q", "Q1..Q11"),
        ("OD", "OD-1..OD-16"),
        ("V", "V1..V9"),
        ("A", "A1..A7"),
        ("1A", "1A-01..1A-07"),
        ("G", "G-01..G-07"),
        ("AP", "AP-01"),
        ("P", "P0..P52"),
        ("H", "H-01..H-26"),
        ("R", "R-01..R-24"),
    ]
    for prefix, label in families:
        count = sum(
            1
            for item in REQUIREMENTS
            if item["id"].startswith(prefix)
            and not (prefix == "A" and item["id"].startswith("AP"))
        )
        lines.append(f"| {label} | {count} |")
    lines += [
        "",
        "## 4. Points ouverts",
        "",
    ]
    for item in REQUIREMENTS:
        if item["status"] in ("DEFERRED", "OPEN"):
            lines.append(
                f"- **{item['id']}** — {item['title']} : {item['notes'] or 'à traiter'}."
            )
    lines += [
        "",
        "## 5. Fichiers",
        "",
        f"- `{TRACE}` : matrice machine-readable.",
        "- `crates/aak-core/tests/g07_requirement_links.rs` : validation des liens et des statuts.",
        "",
        "## 6. Limites",
        "",
        "- `PARTIAL`/`DEFERRED`/`OPEN` ne sont pas des succès.",
        "- Les tests listés sont des preuves de phase, pas une qualification de production.",
        "- La matrice doit être régénérée après chaque phase ; elle ne remplace pas le registre des écarts.",
        "",
    ]
    return "\n".join(lines)


OUT_DIR.mkdir(parents=True, exist_ok=True)
OUT_TOML.write_text(toml_text(), encoding="utf-8")
OUT_MD.write_text(markdown_text(), encoding="utf-8")
print(
    f"wrote {len(REQUIREMENTS)} requirements; statuses={ {k: sum(1 for i in REQUIREMENTS if i['status'] == k) for k in sorted({i['status'] for i in REQUIREMENTS})} }"
)
