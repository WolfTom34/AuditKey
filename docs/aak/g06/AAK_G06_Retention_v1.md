# AAK G-06 — Rétention des dossiers non validés

Version : 1.0 — 10 novembre 2026
Statut : politique calculée et purge simulée ; aucune suppression réelle ni effacement absolu revendiqué.
Sources : Q8/G-06, OD-10, Q7, `OPEN-RETENTION-12M`.

## 1. Règles

| Cas | Durée / action |
|---|---|
| Dossier **validé** | 12 mois calendaires après la validation finale (même jour/heure, repli sur le dernier jour du mois cible). |
| Dossier **non validé** | 12 mois calendaires après la dernière activité, puis purge. |
| Exception « preuves de recette » | Uniquement un dossier **produit non validé**, contenant des preuves de recette et **sans données d'expérimentation**. Revue manuelle, aucune durée supplémentaire inventée. |
| Données d'expérimentation après fin de campagne | Purge obligatoire, sans exception de rétention (Q7). |
| Dossier validé sans date de validation | `Inconsistent` ; aucune date inventée. |

La conversion est calendaire : `add_calendar_months_utc` préserve l'heure et ramène le jour au dernier jour du mois cible (29 février → 28 février si nécessaire).

## 2. Exception de recette (OD-10)

L'exception ne vaut **jamais** pour :
- un dossier validé ;
- un dossier non produit (expérimentation, autre) ;
- un dossier contenant des données d'expérimentation lorsque la campagne est terminée.

Elle autorise seulement une **revue manuelle** du dossier produit non validé ; elle ne crée pas de nouvelle échéance et ne permet pas de conserver des données d'expérimentation.

## 3. Purge simulée

`simulate_purge` retourne un `PurgePlan` avec :
- `reason = RetentionExpired` ou `ExperimentationCampaignEnded` ;
- l'échéance lorsqu'elle existe ;
- `simulated = true`.

Aucun fichier n'est supprimé par ce module. Une purge réelle exigera un adaptateur qualifié, un recensement des supports et une vérification ; aucune promesse d'effacement absolu (flash, copies, sauvegardes distantes) n'est faite.

## 4. Séquence de fin de campagne

1. Examen/réception.
2. Recensement des supports, dossiers, sorties et fichiers temporaires.
3. Purge des données d'expérimentation après fin de campagne.
4. Purge des dossiers non validés à l'échéance de 12 mois après dernière activité.
5. Conservation des dossiers validés jusqu'à leur échéance de validation.
6. Journalisation des actions et des limites ; aucune suppression silencieuse de journaux système.

## 5. Limites

- Purge simulée uniquement ; aucune suppression physique dans cette phase.
- Pas de promesse d'effacement de copies remises à un tiers ni de sauvegardes distantes.
- La date de dernière activité doit être fournie par une source qualifiée ; en production, une horloge `Uncertain` bloque la qualification.
- L'exception de recette ne crée pas de conservation illimitée : elle impose une revue manuelle.

## 6. Preuves de test

- `crates/aak-core/tests/retention_12_months_last_activity.rs` : 12 mois calendaires, 29 février, validation vs dernière activité, purge simulée.
- `crates/aak-core/tests/recette_exception.rs` : exception limitée au produit non validé, refus pour validé/non-produit, purge des données d'expérimentation.

## 7. Références

- `docs/aak/AAK_Decisions_2026-11-05.md` Q7, Q8, OD-10.
- `docs/aak/corpus/AAK_Export_v2.md` (conservation/publication).
- `crates/aak-core/src/retention.rs`, `calendar.rs`.
