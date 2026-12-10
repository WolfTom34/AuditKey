# Documentation AAK — index

## Carte de l'arborescence

```text
AuditKey/
├── Cargo.toml / Cargo.lock / rust-toolchain.toml / rustfmt.toml / clippy.toml
├── Makefile / README.md / AGENTS.md / LICENSE / SECURITY.md
├── .cargo/audit.toml                 exceptions RustSec documentées
├── .github/workflows/               ci-macos.yml, ci-windows.yml
├── crates/
│   ├── aak-ports/                   contrats, identifiants, ports bornés
│   ├── aak-core/                    moteur déterministe étapes 3 → 8
│   ├── aak-adapters-sim/            doublures TEST, stockage, secrets
│   ├── aak-collectors-real/         collecteurs réels, réseau, remédiations
│   ├── aak-export/                  export, signature, chiffrement, PDF
│   └── aak-testkit/                 builders, golden, faults pour tests
├── src-tauri/                       shell Tauri et orchestrateur
│   ├── src/commands.rs              pont IPC Tauri
│   ├── src/orchestrator/            noyau + 12 modules extraits
│   ├── src/f1_replay.rs             harnais F1 debug-only
│   ├── capabilities/                source de vérité ACL Tauri
│   ├── icons/
│   ├── build.rs                     build Tauri
│   ├── tests/                       tests d'intégration
│   └── gen/                         généré après build, ignoré Git
├── src-ui/                          cockpit TypeScript/Vite
│   ├── src/cockpit-app.ts           classe principale
│   ├── src/cockpit-data.ts / dom.ts / cockpit-render.ts
│   └── src/test-support/
├── rules/v1/                        règles versionnées G-01
├── capabilities/v1/                 manifeste de capacités
├── inputs/v1-complete/              inputs OD-1..OD-4 et rétention
├── reports/
│   ├── v1/acceptance/               preuves signées + baseline/vérification
├── scripts/                         index dans scripts/README.md
└── docs/
    ├── README.md                    cet index
    ├── HANDOFF.md                   reprise et état
    ├── CONTEXT.md                   état consolidé
    ├── PLAN.md                      journal des phases
    ├── DESIGN.md                    architecture
    ├── DECOMPOSITION.md             blueprint de découpage
    ├── DECOMPOSITION-EVIDENCE.md    preuves des 12 extractions
    ├── COVERAGE.md                  couverture mesurée
    ├── DEPENDENCIES.md              dépendances et doublons
    ├── CI.md                        workflows et remote
    ├── ACCEPTANCE-PRODUCTION.md     état d'acceptance production
    ├── aak/                         décisions, cadrage, pseudocodes, jalons
    │   ├── corpus/                  IMMUABLE (index SHA-256)
    │   ├── archive/                 versions historiques
    │   └── g07/traceability.toml    généré par generate-g07.py
    └── ui/                          maquettes v20/v22
```

**Chemins contractuels à ne pas déplacer** : `docs/HANDOFF.md`, `CONTEXT.md`, `PLAN.md`,
`DESIGN.md` (protocole `/r-ctx`/`/r-design`/`/r-plan`), `docs/aak/corpus/` et les pseudocodes
`AAK_Etape_3..8_*` (immuables), `rules/v1/*` et `capabilities/v1/manifest.json`
(`include_str!`).
Les scripts restent à plat : leurs chemins sont vérifiés par G-07 et la baseline.

## Reprise et transmission

| Document | Contenu |
|---|---|
| `HANDOFF.md` | état, décisions, reste à faire, audits non vérifiés |
| `DECOMPOSITION.md` | blueprint détaillé de découpage des gros fichiers |
| `DECOMPOSITION-EVIDENCE.md` | preuves mesurées des 12 extractions |
| `ACCEPTANCE-PRODUCTION.md` | matrice d'acceptance, prérequis et blocages |
| `aak/README.md` | index du corpus, des décisions et des jalons |

## Décisions et pilotage

| Document | Contenu |
|---|---|
| `aak/AAK_Decisions_2026-11-05.md` | registre unique des décisions (v2.9) |
| `aak/AAK_Plan_V1_Complete.md` | plan de la V1 complète |
| `aak/AAK_Note_Cadrage_Orchestration_Demonstrateur.md` | cadrage et gouvernance |
| `PLAN.md` | journal des phases P0 → P55 + PR0 |
| `CONTEXT.md` | état consolidé, sections 0.1 → 0.45 |
| `DESIGN.md` | architecture et décisions techniques |
| `COVERAGE.md` | couverture mesurée (`cargo llvm-cov`) |
| `DEPENDENCIES.md` | dépendances directes et doublons transitifs |
| `CI.md` | workflows macOS/Windows et remote |

## Contrôles et acceptance

| Document | Contenu |
|---|---|
| `aak/g01/AAK_G01_Registre_v1.md` | registre des 50 contrôles |
| `../rules/v1/g01.toml` | règles versionnées |
| `aak/g07/traceability.toml` | traçabilité exigences → code → tests |
| `../docs/PRODUCTION-SCOPE.md` | périmètre production et statuts |
| `../docs/ACCEPTANCE-PRODUCTION.md` | matrice d'acceptance 70 % et preuves |
| `../reports/README.md` | preuves d'acceptance vs sorties générées |
| `../scripts/README.md` | index des scripts CI, vérification, release |

## Adaptateurs et contrats

| Document | Contenu |
|---|---|
| `aak/adapters/AAK_Real_Adapters_v1.md` | réseau réel et EC réelles |
| `aak/network/AAK_Liste_Cibles_v1.md` | format TOML des cibles, `R19`, passes |
| `aak/packaging/AAK_Packaging_v1.md` | empaquetage Tauri |

## Corpus de référence

`aak/corpus/` contient les documents structurants copiés avec index SHA-256 :
catalogue des commandes, catalogue des remédiations, moteur de règles, modèle de données,
architecture fonctionnelle, Export v2, référence générale.

`V2 Audit/` et `OLD_DOCS/` ne sont **pas** des références et ne sont pas utilisés.

## Clôtures

| Document | Contenu |
|---|---|
| `../reports/v1/acceptance/CLOTURE-V1-LIMITEE.md` | clôture V1 limitée et réserves |
| `../reports/v1/acceptance/E7-cloture.md` | gates de clôture |
| `../reports/v1/acceptance/F2-incidents.md` | matrice d'incidents |
| `../reports/v1/acceptance/F3-bilan.md` | bilan de faisabilité |

## Release

- `RELEASE.md` — runbook de build, signature, packaging et gate.
- `ACCEPTANCE-RUNBOOK.md` — procédure macOS/Windows/certificats.
- `RELEASE-EVIDENCE.md` — fichiers de preuve attendus.

## Alignement V3

- `ALIGNMENT-V3/README.md` — index du chantier produit/UX.
- `ALIGNMENT-V3/DECISIONS-D1-D8.md` — décisions validées (amendées par D20).
- `ALIGNMENT-V3/DECISIONS-D20-D28.md` — cible V24.6.5, B1 V2, licence et R6.
- `ALIGNMENT-V3/MATRICE-V3-CODE.md` — état V3 ↔ code.
- `ALIGNMENT-V3/CONTRAT-UX-PROVISOIRE.md` — historique R1a ; cible V24.6.5.
- `ALIGNMENT-V3/R1B-PLAN.md` — plan d'intégration de la maquette.
- `ALIGNMENT-V3/R1B-CONFORMITY-MATRIX.md` — matrice des 16 écrans.
- `ALIGNMENT-V3/ORDER-V2-CONTRACT.md` — `AAK-ORDER-V2` et bloc `company`.
- `ALIGNMENT-V3/LICENSE-AND-FOLLOWUP.md` — licence 365 j et suivi.
- `ALIGNMENT-V3/RISK-POLICY-D21.md` — politique risque / priorité / score.
- `ALIGNMENT-V3/REVIEW-FINAL-2026-12-10.md` — revue finale et réserves.
- `ALIGNMENT-V3/ACCEPTANCE-PILOTE.md` — critères du pilote.
- `ALIGNMENT-V3/TICKETS-R1-R6.md` — backlog.
- `ALIGNMENT-V3/PHASE-C-ISOLATION.md` — séparation avec la Phase C.
- `PLAN-R1B.md` — plan de phases C1 → C5 (design system et contrats).
