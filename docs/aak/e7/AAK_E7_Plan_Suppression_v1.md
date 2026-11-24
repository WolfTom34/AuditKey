# AAK E7 — Plan de suppression V1

Version : 1.0 — 13 novembre 2026
Statut : plan documenté ; aucune suppression exécutée pendant la mission ni à la clôture.

## 1. Objet

Décrire comment les données de mission seraient supprimées après la période de rétention, sans jamais confondre suppression, archivage et perte de `Clé A`.

## 2. Données concernées

| Support | Données | Suppression |
|---|---|---|
| `Clé A` | snapshots, journal de commit, preuves, rapport, record de clôture | effacement logique puis physique après autorisation |
| `Clé B` | package `AAKB1`, manifeste, export chiffré | effacement séparé, jamais simultané avec `Clé A` |
| Poste hôte | aucun état de mission persistant | aucune suppression requise ; le buffer temporaire est détruit à la fin de session |
| Journaux UI | notices sans secret | purge avec les journaux applicatifs |

**Distinction importante** : les données d’**expérimentation** de laboratoire ne sont pas conservées après la fin de campagne (`aak_core::retention`, Q7). La rétention de douze mois calendaires concerne le **dossier de mission validé**, pas les traces de l’expérimentation. Les deux périmètres ne se confondent pas.

## 3. Conditions préalables

1. Rétention contractuelle terminée (`RETENTION_APPLIED`).
2. Autorisation écrite du dirigeant, liée à `audit_id` et à la liste des artefacts.
3. Vérification qu'aucune incertitude de commit (`UNKNOWN`) ni réconciliation en attente ne subsiste.
4. Sauvegarde `B` vérifiée ou décision explicite de ne pas la conserver.

## 4. Séquence

1. Geler la mission et interdire toute nouvelle écriture.
2. Établir un manifeste de suppression : chemin, SHA-256, taille, support.
3. Faire approuver le manifeste à usage unique par le dirigeant.
4. Supprimer d'abord `Clé B`, relire l'absence, puis `Clé A`.
5. Consigner un `DeletionRecord` séparé (hors V1) avec horodatage, acteur et résultat.
6. En cas de résultat `UNKNOWN`, arrêter et réconcilier ; ne jamais rejouer automatiquement.

## 5. Interdits

- Supprimer une preuve non couverte par le manifeste approuvé.
- Supprimer `Clé A` et `Clé B` dans la même opération non réconciliable.
- Utiliser le secret de remise ou le code auditeur comme facteur de suppression.
- Présenter une suppression partielle comme un succès.

## 5.1 Modèle implémenté

`aak_core::deletion` fournit :

- `DeletionPlan` : campagne, date, emplacements, support, chemin, SHA-256, taille, contrôle effectif ;
- `DeletionRecord` : digest du plan, acteur, date, résultat, emplacements vérifiés ;
- `DeletionOutcome::Simulated` n’est jamais un succès ; `Unknown` et `Conflict` exigent une réconciliation ;
- une exception de preuve de recette est refusée si le plan couvre des données d’expérimentation.

Le modèle ne supprime aucun fichier. Il prépare et trace la décision.

## 6. Limites V1

- Aucun adaptateur de suppression réelle n'est livré.
- Aucun `DeletionRecord` n'est implémenté.
- La durée exacte de rétention reste un paramètre `POLICY` ; le plan ne l'invente pas.
