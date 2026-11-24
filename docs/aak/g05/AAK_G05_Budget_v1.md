# AAK G-05 — Budget de finalisation et réservations

Version : 1.0 — 10 novembre 2026
Statut : politique de calcul vérifiée ; valeurs `S`/`C` à instancier avant recette E4/E6.
Source normative : `docs/aak/corpus/AAK_Export_v2.md` §9/T6.

## 1. Paramètres documentés

| Symbole | Valeur / règle | Usage |
|---|---|---|
| `R` | **2 Gio** non consommables | Réserve de génération/collecte, jamais purgée. |
| `S` | borne supérieure du paquet clair données/contrôles TAR | À fixer avant réservation ; pas de recalcul opportuniste. |
| `W` | `2 × S + 256 Mio` | Espace de travail export. |
| `C` | budget fixe du volume après composants immuables/runtime/modèles | Fixé à la préparation. |
| `U` | dossiers gérés + réservations actives | Ratio `U / C`. |
| `F` | libre physique, impact tiers inclus | Contrôlé en continu. |
| Seuil 70 % | avertissement | Nouvelle collecte possible avec réserve. |
| Seuil 90 % | blocage | Nouvelle collecte interdite. |
| Destination | ciphertexts + descripteur/signature + **64 Mio** + `R` | Vérifié avant publication. |

Règles :
- `F − W ≥ R` sur `Clé A` avant de lancer un export.
- Une réservation est atomique et journalisée ; elle ne vaut pas création exclusive de fichiers.
- Un tiers peut remplir le volume malgré la réservation logique : `F` reste contrôlé.
- Aucune purge, partition, crypto affaiblie ou preuve supprimée pour faire passer un export.
- Aucune troncature silencieuse : un dépassement échoue explicitement.

## 2. Calculs

```text
W(S) = 2*S + 256 Mio
A_start_ok = F_A - W(S) >= R
U/C (%) = floor((U_managed + U_reservations) * 100 / C)
gate = Allow (<70) | Warn (>=70, <90) | Block (>=90)
D_required = ciphertext + descriptor + signature + 64 Mio + R
A_publish_ok = F_destination >= D_required
```

Les additions/multiplications sont vérifiées (`checked_*`) ; un dépassement renvoie `BudgetError::Overflow`, jamais une valeur saturée présentée comme valide.

## 3. Réservations

- `BudgetReservation::try_reserve(free, requested)` réussit ou échoue en entier.
- `bytes()` expose la taille réservée ; `release()` est idempotent.
- Une réservation libérée ne peut pas être réutilisée implicitement.
- Le journal de réservation doit être atomique (E4/E6) ; ce module ne fait que le calcul pur.
- Les copies du même volume ne doivent pas être comptées deux fois.

## 4. Anti-troncature

`require_bounded_len(requested, maximum)` retourne la taille demandée **inchangée** si elle est dans la borne, sinon `WouldTruncate { requested, maximum }`. Aucun appelant ne doit remplacer un dépassement par `min(requested, maximum)`.

## 5. Intégration

- **E4** : `S`, `W`, `F_A`, destination, réservation atomique, publication relue.
- **E6** : `Backup B` réelle, `R` préservée, pas de secret dans `B`.
- **Collecteurs** : budgets 5 s/64 Kio par contrôle, 30 s/1 Mio par module ; `BudgetExceeded` explicite.
- **UI** : afficher le gate 70/90 et le motif de blocage, sans pourcentage inventé.

## 6. Limites

- `S` et `C` ne sont pas encore instanciés sur une build de référence ; ils restent des entrées à figer (OD-3).
- La réservation logique ne protège pas contre un tiers qui écrit hors application.
- Le budget mémoire backend (512 Mio) et le tampon 1 Mio sont des cibles de conception, pas une mesure de recette.
- Aucune qualification de saturation disque réelle n'est revendiquée.

## 7. Preuves de test

- `crates/aak-core/tests/g05_size_accounting.rs` : `W`, `R`, seuils 70/90 inclusifs, destination, réservation atomique, anti-troncature.
- Tests collecteurs : `BudgetExceeded` et `CancelledBySupervisor`.
- `docs/aak/AAK_Export_v2.md` §9/T6 : source normative.

## 8. Références

- `docs/aak/corpus/AAK_Export_v2.md` §9/T6.
- `crates/aak-core/src/budget.rs`.
- `docs/PLAN.md` P6/G-05.
