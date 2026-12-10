# Politique D21 — risque, priorité, score et points

Statut : **proposition à valider** avant implémentation.
Références : `DECISIONS-D20-D28.md` (D21), `R5-REPORT.md`, G-01.

---

## 1. Principe

Le moteur de règles est seul autoritaire. L'UI affiche le risque, le score et les points
reçus dans la projection ; elle ne les calcule jamais.

Aucune valeur favorable n'est inventée :

- priorité absente ou code `0` → `POLICY_UNRESOLVED` ;
- couverture inconnue ou dénominateur nul → `NON_EVALUE` ;
- donnée incomplète → `NON_EVALUE`, jamais `FAIBLE`.

---

## 2. Priorité

La priorité est celle de G-01 :

| Code | Priorité | Usage |
|---|---|---|
| `1` | `P1` — Critique | risque élevé, action prioritaire |
| `2` | `P2` — Importante | risque moyen |
| `3` | `P3` — Modérée | amélioration |
| `0` | aucune | `POLICY_UNRESOLVED` |

Aucune priorité P4 n'est créée.

---

## 3. Niveau de risque

Le risque est calculé à partir des constats **ouverts et défavorables** et de la couverture
hôte :

| Condition | Risque |
|---|---|
| Politique incomplète, priorité absente, couverture inconnue | `NON_EVALUE` |
| Au moins un constat ouvert `P1` | `ELEVE` |
| Couverture hôte < 70 % | `ELEVE` |
| Au moins un constat ouvert `P2` | `MOYEN` |
| Aucun `P1`/`P2` ouvert et couverture ≥ 70 % | `FAIBLE` |

Un constat `P3` ouvert ne fait pas monter le risque ; il reste une amélioration.

Le risque est indépendant du score : un score élevé avec un `P1` ouvert reste `ELEVE`.

---

## 4. Score et points

### 4.1 Poids

| Priorité | Poids |
|---|---:|
| `P1` | 5 |
| `P2` | 3 |
| `P3` | 1 |

### 4.2 Calcul

- `total_weight` = somme des poids de tous les constats applicables (ouverts ou vérifiés) ;
- `verified_weight` = somme des poids des constats **vérifiés par relecture indépendante** ;
- `points` = `verified_weight` ;
- `score` :
  - `100` si `total_weight == 0` et couverture ≥ 70 % ;
  - `NON_EVALUE` si `total_weight == 0` et couverture < 70 % (un score de 100
    masquerait une couverture insuffisante) ;
  - `(100 * verified_weight) / total_weight` en **division entière (troncature)** sinon ;
  - `NON_EVALUE` si politique incomplète ou couverture inconnue.

La division entière est choisie pour être identique en Rust, en TypeScript et dans les
vecteurs de test ; aucun arrondi flottant n'est autorisé.
- `level` = 1 à 5 :

| Score | Niveau |
|---|---|
| 0–19 | 1 |
| 20–39 | 2 |
| 40–59 | 3 |
| 60–79 | 4 |
| 80–100 | 5 |

### 4.3 Ce qui ne donne pas de points

- une action seulement **déclarée** ;
- une action `AM` guidée ;
- une action refusée ou reportée ;
- un constat non prouvé, non couvert ou `UNKNOWN` ;
- un simple clic sur « Appliquer » sans relecture indépendante.

Seul un constat dont la correction est **relue et vérifiée** compte.

---

## 5. Exemples

| Situation | Risque | Score | Points |
|---|---|---|---|
| Aucun constat, couverture 80 % | `FAIBLE` | 100 | 0 |
| Un `P1` ouvert, couverture 80 % | `ELEVE` | 0 | 0 |
| Un `P2` ouvert, couverture 80 % | `MOYEN` | 0 | 0 |
| `P1` vérifié, aucun autre constat | `FAIBLE` | 100 | 5 |
| `P1` ouvert + `P2` vérifié | `ELEVE` | 37 (3/8, troncature) | 3 |
| Priorité absente | `NON_EVALUE` | `NON_EVALUE` | 0 |
| Couverture < 70 % | `ELEVE` | calculé | calculé |

---

## 6. Tests obligatoires

- priorité `0` → `POLICY_UNRESOLVED`, aucun score ;
- couverture inconnue → `NON_EVALUE` ;
- aucun constat et couverture < 70 % → `NON_EVALUE`, jamais 100 ;
- `P1` ouvert → `ELEVE` ;
- `P2` ouvert sans `P1` → `MOYEN` ;
- `P3` seul avec couverture ≥ 70 % → `FAIBLE` ;
- déclaration seule → aucun point ;
- relecture vérifiée → points ;
- score 0, 100, bornes de niveaux ;
- constat `UNKNOWN` → pas de point, risque non favorable.

---

## 7. Paramètres à valider

Les poids `5/3/1`, le seuil de couverture `70 %` et les bornes de niveaux sont une
**proposition**. Ils doivent être validés par le porteur produit avant implémentation ; toute
modification passe par un avenant D21.
