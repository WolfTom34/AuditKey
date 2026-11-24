# AAK E2 — Décisions et plan d'action v1

Version : 1.0 — 12 novembre 2026
Statut : implémenté et vérifié en `TEST`, sans exécution réelle de remédiation.

## 1. Périmètre

Le plan d'action relie chaque action à un ou plusieurs constats G-01 du candidat de rapport. Il ne
remplace ni le rapport validé, ni la décision du dirigeant, ni une exécution `EC`.

Actions disponibles : correction technique, mesure organisationnelle, contrôle complémentaire,
acceptation de risque, report, vérification de suivi.

## 2. Garde-fous

- Un constat source doit exister dans le candidat ; un identifiant inconnu est refusé.
- Toute action exige une confirmation explicite (`Proposee` → `Approuvee`).
- Un refus, un report ou un échec exige une justification bornée et non vide.
- L'acceptation de risque n'est confirmée/refusée/différée que par le Dirigeant, avec une **re-vérification fraîche du code dirigeant** pour chaque décision (`SECRET_UI`) ; la simple présence d'une session dirigeant antérieure ne suffit plus.
- Une action `EC` est refusée sans adaptateur qualifié (`ACTION_EC_NOT_QUALIFIED`) ; le repli est `AM`.
- Une action `HV1` (hors V1) est refusée à la proposition et à la confirmation (`ACTION_HV1_OUT_OF_V1`).
- Une action `AM` n'est jamais promue en correction vérifiée sans preuve indépendante.
- Le plan est figé après soumission du candidat (`ACTIONS_FROZEN`) ; toute modification antérieure
  change le digest `AAKREPORT3`.

## 3. Intégration au rapport

`ReportAction` reprend l'identifiant, les règles liées, le type, le mode, le statut, la confirmation,
l'acteur créateur/confirmateur, les horodatages et les digests séparés de la justification de
proposition et de la justification de décision. Le digest canonique du candidat inclut le plan trié par
`action_id` ; une action ajoutée ou une justification modifiée change le digest.

## 4. UI

L'écran « Rapport & clôture » expose :

- la sélection d'un constat, le type, le mode et une justification optionnelle ;
- la liste des actions et leur statut ;
- la confirmation, le refus et le report avec justification ;
- un rappel visible : `EC` refusée sans adaptateur, `AM` manuelle, acceptation de risque réservée
  au dirigeant.

## 5. Preuves

- `crates/aak-core/src/action.rs` : propositions, confirmation, refus, report, `EC` refusée.
- `crates/aak-core/src/report.rs` : digest `AAKREPORT3` lié au plan.
- `src-tauri/src/orchestrator/mod.rs` : constat existant, gel après validation, restauration snapshot.
- `src-ui/src/cockpit-app.test.ts` : ajout, confirmation et refus depuis l'UI.

## 6. Limites

- Aucune exécution `EC` réelle : E1 reste requis.
- Aucun suivi post-audit (étape 9, hors V1).
- La qualification macOS 27.2 / Windows 26H2 reste absente.
- Les statuts 6 à 10 (`EnCours`, `Reussie`, `Echouee`, `Verifiee`, `Cloturee`) sont spécifiés mais non atteignables en E2 ; ils relèvent d'E1/G-08.
- Le snapshot passe en schéma 2 ; les snapshots antérieurs sont refusés explicitement.
