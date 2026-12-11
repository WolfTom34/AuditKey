# Audit de retrait G-08 et QUALIFICATION-STATUS

Statut : **audité**, 11 décembre 2026.
Références : PR0, `AAK_Addendum_Production_v2.9.md`, `ACCEPTANCE-PRODUCTION.md`.

## 1. Fichiers

| Élément | État |
|---|---|
| `docs/QUALIFICATION-STATUS.md` (racine, G-08) | **absent** — retiré |
| `docs/ALIGNMENT-V3/QUALIFICATION-STATUS.md` | **conservé** : statut EC Q4 (0/17 qualifiée), distinct de G-08 |
| `docs/ACCEPTANCE-PRODUCTION.md` | source autoritaire ; contient le mapping G-08 → acceptance |
| `docs/aak/g08/` | absent |
| `crates/aak-collectors-real/tests/acceptance_production.rs` | vérifie le retrait et la présence de `G-08 est retiré` |
| `scripts/check-production.sh` | vérifie `G-08 est retiré` dans l’acceptance |

## 2. Références restantes

Les mentions `G-08` restantes sont de trois catégories :

1. **historique explicite** : `CONTEXT.md`, `PLAN.md`, notes de cadrage, plan V1, avec la
   note « G-08 est retiré et remplacé par `ACCEPTANCE-PRODUCTION.md` » ;
2. **corpus de travail** : `docs/aak/corpus/AAK_Addendum_Production_v2.9.md` acte le retrait ;
   la copie source n’est pas modifiée ;
3. **traçabilité** : `generate-g07.py`, `AAK_Decisions_2026-11-05.md` et les tests
   d’acceptance mentionnent G-08 comme remplacé, pas comme gate active.

Aucune gate active ne dépend de G-08 ni d’un fichier `QUALIFICATION-STATUS` racine.

## 3. Décision

- Ne pas supprimer les mentions historiques : elles documentent la transition.
- Ne pas confondre `docs/ALIGNMENT-V3/QUALIFICATION-STATUS.md` (statut EC courant) avec le
  fichier G-08 retiré.
- La qualification réelle reste suivie par `ACCEPTANCE-PRODUCTION.md` et R6.
