# Décisions D20–D28 — Cible V24.6.5, B1 V2 et périmètre R6

Statut : **validées par le porteur produit**, 10 décembre 2026.
Références : `R1B-PLAN.md`, `R1B-CONFORMITY-MATRIX.md`, `ORDER-V2-CONTRACT.md`,
`LICENSE-AND-FOLLOWUP.md`, `RISK-POLICY-D21.md`.

---

## D20 — V24.6.5 est la cible UX finale, adaptée aux invariants AAK

1. La maquette V24.6.5 est la cible **visuelle et fonctionnelle** du produit final.
2. Elle s'adapte aux invariants construits :
   - `SECRET_UI` pour tous les codes et secrets ;
   - EC en 4 étapes : proposer → approuver → exécuter → vérifier/rollback ;
   - rapport dans U11, jamais de PDF clair sur données réelles ;
   - navigation guidée, rail visuel non naviguant ;
   - FR/EN.
3. Les 16 écrans, la 5e phase et la licence 365 j sont dans le périmètre **R6**, pas en
   POST-PILOTE.
4. D1, D3 et D4 sont amendées : les clauses « étape 9 après le pilote » et « licence
   post-pilote » sont remplacées par D20 pour R6.

## D21 — Politique risque / priorité / score / points

1. La politique est **déterministe**, calculée par le moteur de règles, jamais par l'UI.
2. Elle réutilise les priorités G-01 (`P1`, `P2`, `P3`) ; aucune priorité inventée.
3. Le risque, le score et les points sont définis dans `RISK-POLICY-D21.md`.
4. Les points ne sont accordés qu'à un constat **vérifié par relecture indépendante** ;
   une déclaration, une action `AM` ou un simple clic ne donne aucun point.
5. Si la politique est incomplète (`POLICY_UNRESOLVED`, priorité absente, couverture
   inconnue), l'UI affiche `Non évalué` et aucun score n'est calculé.
6. Les paramètres de `RISK-POLICY-D21.md` (poids `5/3/1`, seuil `70 %`, niveaux 1–5,
   troncature entière) sont **validés**. Toute modification passe par avenant.

## D22 — Licence volume-level 365 j + 15 j

1. La licence est **une par Clé A**, pas une par mission.
2. Elle démarre à l'activation, sur un temps qualifié `K_time` ; le démarrage est refusé si
   le temps est indisponible.
3. Durée : 365 jours, puis 15 jours de grâce.
4. La grâce ne permet que de **terminer, clôturer et produire le rapport** d'un audit déjà
   en cours ; elle n'ouvre aucun nouvel audit.
5. Après expiration : plus de nouvel audit ; le téléchargement de l'audit complet reste
   possible avec le code dirigeant.
6. Un nouvel audit exige une licence **`ACTIVE`** ; `GRACE` ne sert qu'à terminer un audit
   déjà en cours.
7. L'enregistrement de licence est autoritaire. Cible PRODUCTION : protégé par
   `K_time`/`K_mac`, compteur d'ancrage et refus du rollback. L'implémentation TEST actuelle
   est un JSON `0600` avec `protection: UNPROTECTED` ; en PRODUCTION, une licence non
   authentifiée est refusée (`LICENSE_UNVERIFIED_PROTECTION`) et la release reste gatée par
   PR6. **Mise à jour D29 (11 décembre 2026)** : `K_mac` est dérivé de l'enveloppe
   volume-level et la licence est authentifiée en PRODUCTION.
8. Le registre de missions ne conserve qu'un lien et un statut non autoritaire pour
   l'affichage.

## D23 — Cadence de suivi : 3 mois maximum

1. Un nouvel audit est attendu **au plus tard 3 mois après la clôture** du précédent.
2. À la clôture, la date du prochain audit est obligatoire et doit tomber **au plus tard à
   3 mois** ; aucun minimum n'est imposé par la V1.
3. Le suivi alerte avant l'échéance ; un audit en retard est signalé.
4. La cadence ne prolonge jamais la licence : 365 jours restent la durée de vie.
5. Le nouvel audit exige : audit précédent clôturé, licence **`ACTIVE`** (la grâce ne permet
   que de terminer un audit en cours), nouvelle mission avec `previous_audit_id` et
   `audit_sequence` suivant.

## D24 — `AAK-ORDER-V2` et liaison côté clé

1. Le schéma PRODUCTION devient `AAK-ORDER-V2`.
2. `audit_id` et `key_a_id` ne sont **pas** exigés du site ; la clé les génère et les lie
   localement à l'import/activation.
3. Le digest de la commande est conservé et lié au snapshot.
4. V1 reste lisible en TEST pour les vecteurs ; V1 est refusé en PRODUCTION.
5. Le détail est dans `ORDER-V2-CONTRACT.md`.

## D25 — Écran shell `missions` et état `expired`

1. Un écran shell `missions` est ajouté pour choisir une mission ; il ne fait pas partie
   des 16 écrans métier.
2. L'état `expired` est un état de licence, pas un 17e écran métier.
3. Le rail reste guidé ; les écrans futurs sont visibles mais désactivés avec motif.

## D26 — Rapport : 9 sections publiques + annexe interne

1. Le rapport public conserve les **9 sections R5**.
2. La 10e section de la maquette (journal) devient une **annexe interne** dans U11.
3. L'annexe n'est jamais incluse dans le paquet shareable, un PDF ou un export clair.
4. L'annexe ne contient ni secret, ni code, ni hash OS brut, ni chemin interne.

## D27 — U11 est le seul chemin de rapport en PRODUCTION

1. Pas de `window.print()` ni de PDF clair sur des données réelles.
2. Le bouton de la maquette déclenche : préparation → validation dirigeant → publication
   vérifiée par relecture → remise séparée du secret → Backup B → clôture.
3. Le lecteur interne isolé reste le seul à déchiffrer le rapport interne.
4. Le CSS d'impression de la maquette peut être réutilisé pour l'aperçu, pas pour produire
   un livrable réel.

## D28 — Commande V1 : TEST seulement

1. V1 (`commande.json` + `commande.sig.json`) reste lisible en TEST pour les vecteurs.
2. V1 est refusé en PRODUCTION avant toute vérification de clé.
3. Aucune migration automatique V1 → V2 ne synthétise de données ; une commande V2 doit être
   réémise.

---

## Conséquences

- `R6-PILOT-RUNBOOK.md`, `ACCEPTANCE-PILOTE.md`, `MATRICE-V3-CODE.md` et
  `TICKETS-R1-R6.md` sont re-basés sur 16 écrans + 5e phase + licence.
- Le plan PR0–PR8 reste le cadre de productionnalisation ; l'addendum D20 prévaut pour le
  périmètre R6 de l'étape 9 et de la licence.
- Toute dérogation à D20–D28 doit être datée, motivée et signée.
