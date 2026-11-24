# AAK AL-1 / AL-2 — Alfred déterministe bilingue et frontières

Version : 1.0 — 12 novembre 2026
Statut : implémenté et vérifié en `TEST`.

## 1. AL-1 — Mode déterministe FR/EN

- Alfred reste un catalogue statique local, sans IA, sans réseau, sans shell et sans secret.
- `ApprovedPedagogicalBlock` porte `summary_fr`/`summary_en` et
  `limits_reminder_fr`/`limits_reminder_en`.
- Tous les identifiants de sections (`E3-ACT`, `S01..S07`, `D01..D07`, `N01..N10`,
  `HST01..HST08`, `E8-*`) et les trois modes (`PAS_A_PAS`, `COMPRENDRE`, `DETAILS`) ont un
  contenu FR et EN non vide.
- L'aide critique `CRIT-HELP` est également bilingue et ne contient aucune autorisation
  d'exécution.
- L'interface expose un sélecteur FR/EN ; le choix est mémorisé localement.
- Les livrables restent en français (OD-13).

## 2. AL-2 — Frontières

- Aucun accès shell, réseau, secret ou mutation dans le module Alfred.
- Les identifiants inconnus sont refusés (`404`) ; un constat hors `101..126` est refusé (`405`).
- Alfred ne reçoit ni `SecretHandle`, ni `AuthorityContext`, ni ordre d'exécution.
- Un test statique vérifie l'absence de `std::process`, `std::net`, `Command::new`, `reqwest`,
  `ureq`, `TcpStream` et `SecretHandle` dans la source Alfred.

## 3. Preuves

- `crates/aak-adapters-sim/tests/alfred_boundaries.rs` : 4 tests.
- `src-ui/src/i18n.test.ts` : dictionnaire, restauration DOM, sélecteur persistant.
- `src-ui/src/cockpit-app.test.ts` : Alfred EN affiché lorsque l'interface est en anglais.
- `crates/aak-adapters-sim/src/lib.rs` : assertions FR/EN sur les blocs.

## 4. Limites

- La traduction UI est un dictionnaire runtime FR→EN ; un texte dynamique non répertorié reste en
  français et doit être ajouté au dictionnaire. Ce fallback est visible, jamais silencieux.
- Les messages backend sont traduits par correspondance de texte pour les messages connus ; les
  nouveaux messages doivent être ajoutés au dictionnaire.
- Aucune IA locale (AL-3/AL-4) ; le mode déterministe reste la référence.
