# Documentation AAK — index du corpus et des jalons

Ce dossier contient les documents de décision, de cadrage, les pseudocodes et les jalons
G-01 à G-07 (G-08 retiré) / E2 à E7 / F2–F3. Les documents exécutables (plan de projet, état consolidé,
design) restent à la racine de `docs/`.

## Documents racine

| Document | Version | Rôle |
|---|---|---|
| `AAK_Decisions_2026-11-05.md` | 2.9 | registre unique des décisions (Q1–Q11, OD-1 à OD-28, H-01 à H-15, EP-1–EP-5) |
| `AAK_Note_Cadrage_Orchestration_Demonstrateur.md` | 1.6 | gouvernance, lots, politique de simulation |
| `AAK_Plan_V1_Complete.md` | 1.6 | plan de la V1 complète (P0, G-01 à G-07, lots D/E/F ; G-08 retiré) |
| `AAK_Questionnaire_Verification_Implementation_V1_Consolidee.md` | 1.0 — 5 nov. 2026 | 74 questions de vérification (note de référence du 16 nov. 2026) |
| `AAK_Etape_3..8_*.md` | 29–30 oct. 2026 | pseudocodes consolidés — **immuables** |
| `questionnaire_OS_reponse_complete.txt` | — | réponses OS sources (document de travail) |

## Sous-dossiers

| Dossier | Contenu |
|---|---|
| `adapters/` | adaptateurs réseau réel et EC réelles |
| `alfred/` | contenu pédagogique local (AL1/AL2) |
| `archive/` | versions historiques des décisions, notes et plans — ne pas réécrire |
| `closure/` | périmètre V1 limitée, réconciliation R05, runbook de démonstration |
| `corpus/` | corpus structurant copié avec index SHA-256 — **immuable** |
| `e2/`, `e4/`, `e5/`, `e6/`, `e7/` | jalons E2, E4 à E7 |
| `f2/`, `f3/` | matrice d'incidents et bilan de faisabilité |
| `g01/` … `g07/` | jalons de gouvernance ; G-08 retiré, remplacé par `docs/ACCEPTANCE-PRODUCTION.md` |
| `v1-production/` | copie de travail historique du plan production, remplacée par `docs/PRODUCTION-PLAN.md` |
| `network/` | format de liste de cibles et contrôles réseau |
| `packaging/` | empaquetage Tauri |
| `t3/` | signature et confiance T3 |
| `v1-complete/` | inputs OD et protocole Windows 26H2 |

## Règles

- Ne pas modifier `corpus/` ni les pseudocodes `AAK_Etape_3..8_*.md` sans décision explicite.
- Les documents de `archive/` sont conservés pour l'historique ; ne pas les corriger.
- Les chemins de ce dossier sont référencés par `docs/aak/g07/traceability.toml` et par
  plusieurs tests ; tout déplacement exige une régénération G-07 et une nouvelle baseline.
