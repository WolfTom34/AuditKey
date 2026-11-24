# AAK G-07 — Matrice de traçabilité

Version : 1.6 — 17 novembre 2026
Statut : matrice générée et vérifiée ; aucune exigence sans lien.
Entrées : **161** — DECIDED=15, DEFERRED=15, IMPLEMENTED=69, PARTIAL=62

## 1. Sources

- `docs/aak/AAK_Decisions_2026-11-05.md` (Q1–Q11, OD-1–OD-13).
- `docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md` (V1–V9).
- `docs/aak/corpus/mise-a-jour-section-25-authentification-permissions.md` (A1–A7).
- `docs/PLAN.md` (P0–P52, 1A-01–1A-07).
- `rules/v1/g01.toml` (50 contrôles).

## 2. Statuts

| Statut | Sens |
|---|---|
| `IMPLEMENTED` | Code et tests présents. |
| `PARTIAL` | Couverture partielle ou TEST seulement. |
| `DECIDED` | Décision documentée, implémentation non requise dans cette phase. |
| `DEFERRED` | Travail différé avec motif. |
| `OPEN` | Input/qualification manquante. |

## 3. Couverture par famille

| Famille | Entrées |
|---|---|
| Q1..Q11 | 11 |
| OD-1..OD-16 | 16 |
| V1..V9 | 9 |
| A1..A7 | 7 |
| 1A-01..1A-07 | 7 |
| G-01..G-08 | 8 |
| P0..P52 | 53 |
| H-01..H-26 | 26 |
| R-01..R-24 | 24 |

## 4. Points ouverts

- **OD-4** — Campagnes labo EC/réseau : OD-4 configurée PLANNED : 192.168.50.0/24, ER605 WAN down, TL-SG108E SPAN 7, NAS Synology, 4 imprimantes, Clonezilla/Time Machine ; EC/réseau restent SIMULATED_TEST_ONLY..
- **OD-8** — Décision OD-8 : Cible V1 complète non livrée dans l'état actuel..
- **OD-9** — Décision OD-9 : Cible V1 complète non livrée dans l'état actuel..
- **OD-11** — Décision OD-11 : Cible V1 complète non livrée dans l'état actuel..
- **OD-13** — Décision OD-13 : Cible V1 complète non livrée dans l'état actuel..
- **G-08** — Qualification : Plan préparé ; exécution bloquée par OD-3 (builds/modèles) et OD-4 (campagnes)..
- **P9** — P9 G-08 qualification plan : Plan préparé ; builds/modèles/topologie à fournir..
- **R-02** — Identifiants par défaut sur interface d'administration : registre du couple par défaut autorisé absent.
- **R-10** — Imprimante réseau non sécurisée : règle d'exposition imprimante absente.
- **R-12** — SSH mal configuré : règle SSH applicable absente.
- **R-13** — TLS faible ou certificat expiré : règle cryptographique TLS absente.
- **R-15** — En-têtes Web insuffisants : politique d'en-têtes Web absente.
- **R-21** — DHCP ou DNS rogue : référentiel DHCP/DNS validé absent.
- **R-22** — Segmentation invités ou IoT : politique de segmentation absente.
- **H-11** — Comptes sans mot de passe : contradiction catalogue/décision H11.

## 5. Fichiers

- `docs/aak/g07/traceability.toml` : matrice machine-readable.
- `crates/aak-core/tests/g07_requirement_links.rs` : validation des liens et des statuts.

## 6. Limites

- `PARTIAL`/`DEFERRED`/`OPEN` ne sont pas des succès.
- Les tests listés sont des preuves de phase, pas une qualification de production.
- La matrice doit être régénérée après chaque phase ; elle ne remplace pas le registre des écarts.
