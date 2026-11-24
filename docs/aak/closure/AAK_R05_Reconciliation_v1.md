# AAK — Réconciliation R-05

Version : 1.0 — 13 novembre 2026
Statut : contradictions résiduelles documentées et closes ou explicitement réservées.

## 1. Objet

Répondre à R-05 sans réécrire le registre `AAK_Decisions`. Chaque ligne identifie la contradiction, la référence courante et l’état retenu.

| Sujet | Contradiction historique | Référence courante | État |
|---|---|---|---|
| Priorités P1–P4 | Ancienne formule numérique inventée | `rules/v1/g01.toml` : priorités arbitrées `G01-ARB-2026-11-10`, aucune formule | Close |
| Budget module | 30 s / 1 Mio non appliqué | `HostModule` M01–M08 + budget module dans l’orchestrateur | Close |
| `Partial` → `Valide` | Risque de conformité par défaut | `rules_engine` : `Partial` reste partiel ; `Valide` exige une preuve suffisante | Close |
| `Backup B` factice | Ancienne sauvegarde simulée non distinguée | E6 : `SIMULATED` par défaut, réelle limitée `TEST` opt-in, point B `DEFERRED` | Close avec réserve OD-12 |
| H11 | Catalogue vs décision | `H11` reste `SND`, aucun hash système lu | Close |
| Windows 25H2 / 23H2 | Référence historique | Windows 11 **26H2 x64** (OD-5) ; 25H2 et 23H2 historiques | Close |
| T3 | Signature TEST seulement | T3-CORE/T3-R en `TEST` ; T3-HW bloqué OD-1 | Partiel assumé |
| Snapshot | Schéma 2 sans `run_id` | Schéma 3 avec `run_id` | Close |
| Exécution | Pas d’identifiant explicite | `run_id` dans records, snapshot, JSON et PDF | Close |

## 2. Contradictions restantes

Aucune contradiction de règle métier non documentée n’est maintenue. Les points suivants restent des **réserves** :

- T3-HW : composant sécurisé et attestation organisationnelle non livrés (OD-1).
- `Backup B` : point B différé, protection non déclarée.
- CVE : hors produit (OD-17) ; H02 utilise une table minimale de support OS.
- Builds macOS 27.2 (26B123) / Windows 11 26H2 26300.9974 : fournies ; compatibilité 26H2 du Dell Pro Tower QCT1250 `NOT_VERIFIED` (OD-3).
- Topologie réseau/EC : non fournie (OD-4).

## 3. Conclusion

R-05 est **confirmé** : les contradictions résiduelles sont soit corrigées, soit rattachées à une réserve explicite et à un identifiant de décision.
