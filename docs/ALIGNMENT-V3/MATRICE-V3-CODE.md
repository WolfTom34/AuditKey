# Matrice V3 ↔ code — candidat C `7e3170d`, branche V3

Statut : R0, lecture seule. Aucune exécution, aucune acceptance.
Légende : **OK** = présent et vérifié par lecture ; **PARTIEL** = présent mais incomplet ;
**ABSENT** = non livré ; **DÉCISION** = dépend d'un arbitrage.

> **Re-base D20 (10 décembre 2026)** : R6 inclut les 16 écrans, la 5e phase et la licence
> 365 j. Le tableau ci-dessous reste l'instantané de `7e3170d` ; les lignes Suivi et licence
> sont à lire avec `R1B-PLAN.md` et `R1B-CONFORMITY-MATRIX.md`.

## 1. Parcours V3

| Étape V3 | Attendu | Code au HEAD | Statut | Cible |
|---|---|---|---|---|
| 1. Commande | Commande chiffrée B1, dossier, documents | Récap B1 + écran lecture seule | **OK** | `commande.age` + `order-identity.age` |
| 2. Préparation | Information personnel, périmètre, BYOD | D05 + D03 | **PARTIEL** | R1a |
| 3. Activation | Clé, Envelope ID, session | Envelope ID + code dirigeant | **OK** | Conservé (D5) |
| 4. Présentation | Déroulé, rôles, 3 niveaux | S01–S07, 3 modes | **PARTIEL** | R1a textes + niveau modifiable |
| 5. Déclarations | Entreprise, auditeur, périmètre, codes | D01–D07 ; périmètre TOML | **PARTIEL** | R1a fiche entreprise/auditeur |
| 6. Phase 1 réseau | Parc par pièce, scan, carte | Parc, carte, actions, sync R19 | **OK** | Maintenu |
| 7. Phase 2 postes | Multi-postes, 8 modules, décisions | 3 postes, modules, décisions, réserves | **OK** | Identité physique à durcir |
| 8. Phase 3 rapport | 9 sections, PDF, validation | 9 sections, PDF/JSON/MD, validation | **OK** | Identité entreprise via commande.age (B1) |
| 9. Suivi | Plan d'action, comparaison | Absent | **ABSENT** | **R6 (D20)** |

## 2. Écrans V24.6.5 (re-base D20)

| Écran | Code | Statut | Cible |
|---|---|---|---|
| Préparer · Votre commande | Récap commande B1 (chiffré) | **OK** | Maintenu ; format signé legacy TEST |
| Préparer · Activer la clé | Envelope ID + D05 + garde commande | **OK** | Maintenu |
| Préparer · Votre entreprise | Risque perçu seul | **PARTIEL** | **R1b / V2 company** |
| Préparer · Désigner l'auditeur | SELF/OTHER, pas de nom | **PARTIEL** | **R1b / SECRET_UI** |
| Explorer · Déclarer le parc | D03 + import TOML + parc | **OK** | Maintenu |
| Explorer · Scan / Votre parc | Carte, pièces, actions, sync | **OK** | Maintenu |
| Auditer · Audit des postes | 3 postes séquentiels | **OK** | Identité physique à durcir |
| Auditer · Bilan du poste | 8 modules + décisions | **OK** | Alfred local livré |
| Restituer · Clôturer / Rapport | 9 sections, U11 | **OK** | 9 sections + annexe interne |
| Suivre · Tableau / Nouvel audit | Absent | **ABSENT** | **R6 (D20)** |
| Licence expirée | Absent | **DÉCISION** | **R6 (D22)** |

## 3. Écarts techniques à traiter hors UX

> **F3 (13 décembre 2026)** : `H11` et `R13` ont désormais une règle ; `R02`, `R10` et `R24`
> restent hors règlement. Le tableau ci-dessous reste l'instantané de `7e3170d`.

| Sujet | État | Cible |
|---|---|---|
| Multi-postes | Implémenté (3 postes) | Identité physique à durcir |
| Carte / pièces | Implémenté (parc, carte, actions) | Rapprochement contradictions à compléter |
| Rapport narratif | 9 sections, identité via commande B1 | Maintenu |
| Rapport en clair | PDF/JSON/MD à côté du paquet chiffré | POST-PILOTE-03 |
| Licence 365 j | Absente | **R6 (D22)** |
| `requires_license_purchase` | Toujours faux | **R6 (D22)** |
| R02/H11/R10/R24 | Sans règle | POST-PILOTE-04 |
| H23 | Hors produit | Décision |
| H04-A UX | Helper borné, pas d'annonce/acceptation | POST-PILOTE-06 |
| Rétention 12 mois | Purge réelle, automatisation à vérifier | POST-PILOTE-08 |
| Windows réel | Non exécuté | R6/Phase C |
| Chiffrement au repos | Non livré | POST-PILOTE-03 |
| Remédiations EC | 16 plans Windows, 12 plans macOS ; manifeste 17 EC / 158 entrées | EC-18 (`DECISIONS-D14.md`, D15) |

## 4. Points déjà avancés depuis la revue

- Mode PRODUCTION : chemin réseau réel et export scrypt existants, non qualifiés.
- Backup B v2, T1.1, purge réelle avec `DeletionRecord`.
- Split `aak-test-doubles` hors release.
- CI macOS/Windows verte.

## 5. État R1a — socle fonctionnel

| Ticket | État | Preuve |
|---|---|---|
| R1a-01 Navigation 5 phases | **OK** | rail `Préparer → Suivre`, index 05, `Suivre` cible R6 (D20) |
| R1a-02 Résumé commande/entreprise | **OK** | récap B1 ; O2 legacy non requis |
| R1a-03 Masquage des codes internes | **OK** | `display-mode.ts`, bouton `Détails`, tests dédiés |
| R1a-04 Alfred 3 niveaux modifiable | **OK** | sélecteur `alfredMode`, appel `askAlfred` sans mutation |
| R1a-05 Bandeaux d'état | **OK** | `statusBanners` : réconciliation, poste seul, seuil 70 %, réserves, H26 déclaratif, profil non arbitré |
| R1a-06 Accessibilité de base | **OK (automatisé)** | focus trap, ARIA, `aria-current`, `aria-pressed`, `role="alert"` ; VoiceOver/NVDA à faire |
| R1a-07 Tests UI/i18n | **OK** | 119 tests Vitest, FR/EN sur rail, badges et bandeaux |

## 6. R2/R4/R5 — conception

| Élément | État |
|---|---|
| R2 `HostSession` | **Implémenté** : registre, snapshot v9, 3 postes, UI liste, attestation HST01, rotation multi-clés, historique de décision |
| R3 parc/carte | **Implémenté** : modèle, snapshot v6, carte, actions, glisser-déposer, sync R19 explicite |
| R4 décisions | **Implémenté** : UI 8 modules, décisions, justification, réserves, Alfred local et revue de module persistante |
| R5 9 sections | **Implémenté** : présentation, aperçu UI, PDF/JSON/MD shareable, digest commande |
| O0 commande signée legacy | **Legacy** : B1 est le chemin PRODUCTION ; aucune clé Alliance requise |

## 7. Règle d'actualisation

Toute modification du code produit doit mettre à jour cette matrice dans le même commit.
