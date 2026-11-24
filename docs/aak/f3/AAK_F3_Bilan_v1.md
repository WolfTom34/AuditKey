# AAK F3 — Bilan de faisabilité V1

Version : 1.0 — 13 novembre 2026
Statut : bilan établi en `TEST` ; aucune qualification de production prononcée.

## 1. Synthèse

La V1 limitée est démontrable de bout en bout sur macOS, avec les doubles `TEST` identifiés. La V1 complète reste **partielle** : réseau réel, EC réelles, qualification macOS 27.2 / Windows 26H2, IA locale et lecture externe qualifiée ne sont pas livrés.

## 2. Fonctions

| Fonction | Statut | Preuve / limite |
|---|---|---|
| H01–H09 | `implémentée non testée` | collecteurs réels macOS ; H02 `SND`, H03 macOS `UNAVAILABLE(30)`, H09 macOS `SND` |
| H10–H26 | `implémentée non testée` | 14 collecteurs réels ; H11/H23 `SND`, H15/H19/H21 `N/A` macOS, H20 macOS `UNAVAILABLE(1120)`, H26 `DECLARED` |
| NET00–NET08 | `simulée` | doublure `TEST` uniquement ; `NOT_IN_SCOPE_V1_LIMITED` pour un réseau réel ; NET07 passif, plans séparés |
| R01–R24 | `simulée` | doublure `TEST` ; 8 contrôles `POLICY_UNRESOLVED`, R20 séparé |
| REM01–REM06 | `simulée` / `bloquée` | `NOT_IN_SCOPE_V1_LIMITED` pour une EC réelle ; REM-01/02/04/06 Windows simulées ; REM-03/05 sans backend ; macOS AM |
| EXPORT | `implémentée non testée` | T1–T7, age X25519/scrypt, PDF complet, signature TEST ; T3 absent |
| BACKUP_B | `implémentée non testée` | package `AAKB1` réel TEST opt-in ; point B `DEFERRED`; restauration réelle G-08 |
| READER_T11 | `implémentée non testée` | axes T1.1, refus code auditeur/portable/OS non qualifié ; OS/build non qualifiés |
| ALFRED | `implémentée non testée` | déterministe FR/EN, frontières AL-2 ; IA AL-3/AL-4 non livrée |
| Persistance / reprise | `testée sur configuration identifiée` | protocole transactionnel, crash/concurrence ; qualification physique absente |
| Crypto interne | `implémentée non testée` | Argon2id, clé logicielle, record 156 octets ; matériel `SND` (OD-1) |
| UI / Tauri | `testée sur configuration identifiée` | parcours 3→8, FR/EN, SECRET_UI ; E2E natif non exécuté |

## 3. Réserves

- H02 : table minimale ; H23/CVE hors produit (OD-17).
- H03/H09 macOS : sources non livrées.
- H11 : contradiction shadow/hash non tranchée.
- H20 macOS : aucune source native documentée.
- H26 : déclaratif sans verdict.
- Réseau/EC réels : OD-4.
- macOS 27.2 / Windows 26H2 : OD-3.
- IA locale : OD-8 / AL-3/AL-4.

## 4. Critères de réception

| Critère | État |
|---|---|
| Parcours 3→8 sur une mission | Oui en `TEST` |
| Bilingue FR/EN | Oui, dictionnaire runtime |
| 50 contrôles G-01 ou N/A | Oui, avec 11 `POLICY_UNRESOLVED` |
| Rapport 70 % / ruleset / réseau séparé | Oui |
| Export T1–T7 / X25519 / lecteur | Oui en `TEST`, T3 absent |
| Secret Export v2 | Oui bibliothèque, cycle E5 |
| Backup B réelle TEST | Oui opt-in, point B différé |
| EC réelles | Non |
| F1/F2/F3 + manifeste | F2/F3 établis, F1 non exécuté |
| G-08 | Préparé, non exécuté |

## 5. Conclusion

La V1 limitée peut être présentée en démonstration avec ses réserves. La V1 complète n'est pas réceptionnable : le réseau réel, les EC, la qualification des deux OS, la réception F1 et G-08 restent ouverts. Le manifeste de capacités ne revendique aucun `AVAILABLE_VERIFIED`.

## 6. Preuves

- `capabilities/v1/manifest.json` et `scripts/check-capabilities.sh`.
- `docs/aak/f2/AAK_F2_Incidents_v1.md`.
- `docs/aak/g07/traceability.toml`.
- Tests Rust/Vitest de la baseline courante.
