# AAK — Périmètre V1 limitée

Version : 1.0 — 13 novembre 2026
Statut : périmètre gelé pour la clôture de démonstration ; aucune qualification de production.

## 1. Références

- `AAK_Decisions_2026-11-05.md` v2.2.
- `AAK_Note_Cadrage_Orchestration_Demonstrateur.md` v1.2.
- `AAK_Plan_V1_Complete.md` v1.3.
- `docs/aak/g07/traceability.toml` v1.2 (132 exigences).
- `capabilities/v1/manifest.json` (136 entrées).
- `reports/v1/acceptance/baseline-v1-limitee.sha256`.

La référence OS est **macOS 27.2 (26B123) Apple Silicon sur Mac15,6** et **Windows 11 26H2 x64 build 26300.9974** sur Dell Pro Tower QCT1250 (OD-15/OD-3). macOS 15/26 et Windows 25H2/23H2 restent au catalogue commercial/historique, sans qualification.

## 2. Fonctions dans le périmètre

| Domaine | État V1 limitée |
|---|---|
| Parcours 3 → 8 | Implémenté et testé en `TEST` |
| Modèle d’état, transitions, commit/recovery | Implémenté et testé |
| Rôles, codes, verrouillage, expiration 72 h | Implémenté et testé |
| G-01 50 contrôles | Registre versionné ; règles partielles et `POLICY_UNRESOLVED` explicites |
| Collecteurs H01–H26 | Réels, non qualifiés sur les builds cibles |
| Réseau NET/R | Simulé `TEST` uniquement |
| EC REM01–REM06 | Simulées ou bloquées |
| Rapport, seuil 70 %, actions | Implémenté et testé |
| Export T1–T7, PDF, age, lecteur | Implémenté en `TEST` ; T3-CORE/T3-R livrés |
| Backup B | Simulée par défaut ; réelle limitée `TEST` opt-in |
| Alfred | Déterministe FR/EN ; IA locale non livrée |
| Clôture E7 | `ClosureRecord` `DEMO` avec réserves |
| UI/Tauri | Parcours complet, FR/EN |
| T3-HW | Non livré (OD-1) |

## 3. Hors périmètre

- Réseau réel et remédiations EC réelles.
- Qualification macOS 27.2 / Windows 11 26H2.
- F1 et G-08.
- Composant sécurisé T3-HW, attestation organisationnelle, non-exportabilité matérielle.
- Production : OD-1, OD-2, Q-012.
- Suppression réelle des données ; seule la planification est documentée.
- IA locale AL-3/AL-4.

## 4. Règles de statut

- `TEST` n’est jamais une preuve réelle.
- Un `AVAILABLE_VERIFIED` exige une campagne exécutée.
- Une fonction sans test reste `IMPLÉMENTÉE_NON_TESTÉE`.
- Une fonction absente ou bloquée est `INDISPONIBLE` ou `BLOQUÉE`, jamais un succès implicite.
- Les réserves E7 sont explicites et codifiées.
