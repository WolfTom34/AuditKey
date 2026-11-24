# AAK — Clôture définitive V1 limitée

Version : 1.0 — 13 novembre 2026
Statut : **clôture définitive prononcée avec réserves ciblées** ; les 6 réserves externes sont acceptées et rattachées à OD-1/OD-2/OD-3/OD-4.

> **Erratum OD-18 (19 novembre 2026).** La build macOS de référence est corrigée en **27.2.1 (26B131)** ; la mention 27.2 (26B123) ci-dessous est celle du registre au moment de la clôture. Aucune conclusion de cette clôture n’est modifiée.

## 1. Identification

- Baseline : `reports/v1/acceptance/baseline-v1-limitee.sha256` (247 fichiers).
- Référence OS : macOS **27.2 (26B123)** sur Mac15,6 et Windows 11 **26H2 build 26300.9974** sur Dell Pro Tower QCT1250 (OD-15/OD-3).
- Vérification : `reports/v1/acceptance/verification-v1-limitee.txt` — `verification=OK`.
- Tests : **407 tests Rust**, **103 tests Vitest**.
- Documents : `docs/aak/closure/AAK_Perimetre_V1_Limitee_v1.md`, `docs/aak/closure/AAK_Runbook_Demo_v1.md`.
- T3 : `docs/aak/t3/AAK_T3_Signature_Confiance_v1.md`.

## 2. Critères

| Critère | État | Preuve |
|---|---|---|
| Parcours 3 → 8 | OK en `TEST` | tests orchestrateur, UI |
| Rôles, codes, verrouillage, 72 h | OK | tests `aak-core`, `aak-adapters-sim`, orchestrateur |
| G-01 50 contrôles | OK avec règles partielles | `rules/v1/g01.toml`, G-07 |
| Collecteurs H01–H26 | Réels non qualifiés | `aak-collectors-real` |
| Rapport / 70 % / actions | OK | tests Stage8 |
| Export T1–T7 / PDF / age | OK en `TEST` | `aak-export` |
| T3-CORE / T3-R | OK en `TEST` | `trust.rs`, test T3 |
| T3-HW | Non livré | OD-1 |
| Backup B | Simulée par défaut ; réelle TEST opt-in | E6 |
| Clôture E7 | `DEMO` avec réserves | tests closure |
| UI FR/EN | OK | Vitest |
| Réseau / EC réels | Non livrés | F2/F3 |
| F1 / G-08 | Non exécutés | OD-3/OD-4 |

## 3. Réserves

| Code | Réserve |
|---|---|
| 801 | F1 macOS/Windows non exécuté. |
| 802 | F2 couvert par tests seulement. |
| 803 | F3 non signé par une autorité externe. |
| 804 | Rétention réelle dépendante de `POLICY`/Q-012. |
| 805 | Plan de suppression documenté, suppression non exécutée. |
| 806 | `Backup B` simulée ou réelle limitée `TEST`. |
| 807 | G-08 non exécuté. |

## 4. Vérification du questionnaire

La vérification des 74 identifiants du document `docs/aak/AAK_Questionnaire_Verification_Implementation_V1_Consolidee.md` donne :

| Section | Confirmés | Partiels | Reportés | Manquants |
|---|---:|---:|---:|---:|
| R — base | 5 | 0 | 0 | 0 |
| A — règles | 10 | 2 | 0 | 0 |
| B — point B | 5 | 0 | 0 | 0 |
| C — méthodes | 9 | 2 | 1 | 0 |
| D — finalisation | 11 | 1 | 0 | 0 |
| CV1 | 21 | 1 | 0 | 0 |
| Tranche 1A | 6 | 0 | 0 | 0 |
| **Total** | **67** | **6** | **1** | **0** |

Points non confirmés : `A-09`, `A-12`, `C-10`, `C-12`, `D-05`, `V-B2`, `C-11` (reporté).

Aucun point n’est déclaré manquant : les limites sont soit des entrées à fournir, soit des qualifications non exécutées, soit des réserves explicites. Les corrections internes (R-05, C-05, V-E2, V-G1/G2/G3) sont intégrées et testées.

## 5. Conclusion

La V1 limitée est **démonstrative de bout en bout en `TEST`**, avec T3-CORE/T3-R et E7. Elle n’est pas une V1 complète et ne peut pas être déclarée `COMPLETE`.

La clôture définitive est **prononcée avec réserves ciblées** :

1. les 6 points partiels sont acceptés comme réserves externes ;
2. les builds OD-3 restent à fournir pour C-10/V-B2/C-12 ;
3. les tables EOL/CVE restent à fournir pour A-09/A-12 ;
4. T3-HW reste une réserve OD-1 pour D-05 ;
5. C-11 est reporté hors périmètre V1 limitée.

Aucune qualification de production n’est prononcée. La V1 limitée ne peut pas être déclarée `COMPLETE`.
