# Alliance Audit Key (AAK)

Cockpit local et hors-ligne d'audit de cybersécurité, couvrant les étapes 3 à 8 d'une
mission : activation, présentation, déclarations et accès, audit réseau, audit local des
postes, rapport, livrables, sauvegarde et clôture.

Le produit sépare strictement quatre responsabilités :

- **Alfred** explique, sans shell, réseau, secret ni pouvoir de verdict ;
- le **moteur déterministe** qualifie les faits, calcule la couverture et dérive les priorités ;
- **l'acteur autorisé** (dirigeant ou auditeur authentifié) confirme les décisions ;
- les **composants bornés** exécutent uniquement des opérations cataloguées, sous supervision.

## État réel

| Jalon | État |
|---|---|
| V1 limitée | **close** avec réserves ciblées, profil `DEMO` |
| V1 complète | **implémentée**, **non qualifiée** : acceptance production non exécutée |
| Réseau réel | implémenté, `TEST` uniquement, aucun test live |
| EC `REM01/02/04/06` | implémentées en profil laboratoire, aucune exécution réelle |
| Windows 11 26H2 | référence figée, build `26300.9974` **non vérifiée** sur le matériel cible |
| Labo OD-4 | `PLANNED`, non installé |

Aucune capacité n'est revendiquée `TESTED_ON_IDENTIFIED_CONFIG`. Le manifeste
`capabilities/v1/manifest.json` fait foi.

## Architecture

| Crate | Rôle |
|---|---|
| `aak-ports` | contrats, identifiants, erreurs, capacités |
| `aak-core` | machines d'état déterministes des étapes 3 à 8 |
| `aak-adapters-sim` | doublures de laboratoire (`SIMULATED`, `TEST` seulement) |
| `aak-collectors-real` | collecteurs locaux bornés, réseau réel, EC réelles |
| `aak-export` | exports vérifiés, signature `TEST`, chiffrement, lecteur T1.1 |
| `aak-testkit` | supports de test déterministes |
| `src-tauri` | orchestration et commandes Tauri |
| `src-ui` | cockpit TypeScript (FR/EN) |

## Prérequis

- Rust **1.100.0** (épinglé par `rust-toolchain.toml`) ;
- Node.js et npm ;
- macOS ou Windows pour l'application Tauri ; sur Windows, WebView2 est requis.

## Commandes

```bash
# Tout vérifier (format, lint, tests, UI, paquet, capacités, secrets)
make check

# Tests seuls
cargo test --workspace
npm --prefix src-ui ci
npm --prefix src-ui test

# Vérification de la V1 limitée et baseline
./scripts/verify-v1-limitee.sh
./scripts/make-baseline.sh

# Application
npm --prefix src-ui run tauri dev

# Export du code source (sans artefacts)
./scripts/export-source.sh
```

## Organisation

```
crates/          contrats, cœur, adaptateurs, export, testkit
src-tauri/       orchestration et commandes
src-ui/          cockpit, i18n, tests Vitest
docs/            registre, plan, conception, corpus, G-01/G-07, acceptance production
rules/v1/        registre G-01 versionné
capabilities/    manifeste de capacités par fonction/OS/version
inputs/          profils et configurations de qualification
reports/         clôtures et gabarits de campagne
scripts/         vérifications, baseline, export
```

## Où vit la vérité

| Sujet | Document |
|---|---|
| Décisions produit et techniques | `docs/aak/AAK_Decisions_2026-11-05.md` |
| Plan d'exécution V1 complète | `docs/aak/AAK_Plan_V1_Complete.md` |
| Journal des phases réalisées | `docs/PLAN.md` |
| État consolidé | `docs/CONTEXT.md` |
| Architecture technique | `docs/DESIGN.md` |
| Règles des 50 contrôles | `rules/v1/g01.toml`, `docs/aak/g01/` |
| Traçabilité des exigences | `docs/aak/g07/traceability.toml` |
| Acceptance production | `docs/ACCEPTANCE-PRODUCTION.md` |

## Politique de simulation

- `SIMULATED` est toujours marqué comme tel, dans l'interface, les journaux et les livrables.
- `UNKNOWN` n'est ni un succès ni une absence d'effet ; il impose une réconciliation.
- Une opération incertaine n'est jamais rejouée automatiquement.
- `PRODUCTION` refuse toute doublure et toute exécution EC non qualifiée.

## Limites connues

- aucun test live réseau, EC ou Windows ; un seul test lit le cache ARP local (aucun paquet émis) ;
- `R02`, `R03`, `R17`, `R23` indisponibles avec motif ;
- `REM03`, `REM05` manuelles ;
- IA locale hors V1 ;
- signature et notarisation non configurées ;
- clé matérielle `SPECIFIED_NOT_DELIVERED`.

## Licence

Propriétaire — voir `LICENSE`. Aucune redistribution sans autorisation écrite.
