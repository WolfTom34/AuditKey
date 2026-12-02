# Matrice V3 ↔ code — candidat C `7e3170d`, branche V3

Statut : R0, lecture seule. Aucune exécution, aucune acceptance.
Légende : **OK** = présent et vérifié par lecture ; **PARTIEL** = présent mais incomplet ;
**ABSENT** = non livré ; **DÉCISION** = dépend d'un arbitrage.

## 1. Parcours V3

| Étape V3 | Attendu | Code au HEAD | Statut | Cible |
|---|---|---|---|---|
| 1. Commande | Commande, signature, dossier, documents | Démarrage à l'activation ; pas de fiche commande | **ABSENT** | R1a résumé lecture seule (D2) |
| 2. Préparation | Information personnel, périmètre, BYOD | D05 + D03 | **PARTIEL** | R1a |
| 3. Activation | Clé, Envelope ID, session | Envelope ID + code dirigeant | **OK** | Conservé (D5) |
| 4. Présentation | Déroulé, rôles, 3 niveaux | S01–S07, 3 modes | **PARTIEL** | R1a textes + niveau modifiable |
| 5. Déclarations | Entreprise, auditeur, périmètre, codes | D01–D07 ; périmètre TOML | **PARTIEL** | R1a fiche entreprise/auditeur |
| 6. Phase 1 réseau | Parc par pièce, scan, carte | Boutons de confirmation, pas de carte | **ABSENT** | R3 |
| 7. Phase 2 postes | Multi-postes, 8 modules, décisions | Mono-poste, baseline en un clic | **ABSENT** | R2 + R4 |
| 8. Phase 3 rapport | 9 sections, PDF, validation | PDF 7 sections techniques | **PARTIEL** | R5 |
| 9. Suivi | Plan d'action, comparaison | Hors V1 | **ABSENT** | POST-PILOTE |

## 2. Écrans V24.6.4

| Écran | Code | Statut | Cible |
|---|---|---|---|
| Préparer · Votre commande | Formulaire technique | **ABSENT** | R1a |
| Préparer · Activer la clé | Envelope ID + D05 | **PARTIEL** | R1a |
| Préparer · Votre entreprise | Risque perçu seul | **PARTIEL** | R1a |
| Préparer · Désigner l'auditeur | SELF/OTHER, pas de nom | **PARTIEL** | R1a |
| Explorer · Déclarer le parc | D03 + import TOML | **PARTIEL** | R3 |
| Explorer · Scan / Votre parc | Toile fixe, boutons | **ABSENT** | R3 |
| Auditer · Audit des postes | Mono-poste | **ABSENT** | R2 |
| Auditer · Bilan du poste | Baseline en un clic | **ABSENT** | R4 |
| Restituer · Clôturer / Rapport | 8 boutons, PDF technique | **PARTIEL** | R5 |
| Suivre · Tableau / Nouvel audit | Hors V1 | **ABSENT** | POST-PILOTE |
| Licence expirée | Absent | **DÉCISION** | D4/POST-PILOTE |

## 3. Écarts techniques à traiter hors UX

| Sujet | État | Cible |
|---|---|---|
| Multi-postes | Bloqué par `BASELINE_ALREADY_STARTED` | R2 |
| Carte / pièces | Modèle absent | R3 |
| Rapport narratif | `ReportCandidate` sans entreprise/postes/ressenti | R5 |
| Rapport en clair | PDF/JSON/MD à côté du paquet chiffré | POST-PILOTE-03 |
| Licence 365 j | Absente | D4/POST-PILOTE-02 |
| `requires_license_purchase` | Toujours faux | POST-PILOTE-07 |
| R02/H11/R10/R24 | Sans règle | POST-PILOTE-04 |
| H23 | Hors produit | Décision |
| H04-A UX | Helper borné, pas d'annonce/acceptation | POST-PILOTE-06 |
| Rétention 12 mois | Purge réelle, automatisation à vérifier | POST-PILOTE-08 |
| Windows réel | Non exécuté | R6/Phase C |
| Chiffrement au repos | Non livré | POST-PILOTE-03 |

## 4. Points déjà avancés depuis la revue

- Mode PRODUCTION : chemin réseau réel et export scrypt existants, non qualifiés.
- Backup B v2, T1.1, purge réelle avec `DeletionRecord`.
- Split `aak-test-doubles` hors release.
- CI macOS/Windows verte.

## 5. État R1a — socle fonctionnel

| Ticket | État | Preuve |
|---|---|---|
| R1a-01 Navigation 5 phases | **OK** | rail `Préparer → Suivre`, index 05, `Suivre` marqué POST-PILOTE |
| R1a-02 Résumé commande/entreprise | **PARTIEL** | vérificateur + écran TEST ; clé PRODUCTION Alliance en attente |
| R1a-03 Masquage des codes internes | **OK** | `display-mode.ts`, bouton `Détails`, tests dédiés |
| R1a-04 Alfred 3 niveaux modifiable | **OK** | sélecteur `alfredMode`, appel `askAlfred` sans mutation |
| R1a-05 Bandeaux d'état | **OK** | `statusBanners` : réconciliation, poste seul, seuil 70 %, réserves, H26 déclaratif, profil non arbitré |
| R1a-06 Accessibilité de base | **OK (automatisé)** | focus trap, ARIA, `aria-current`, `aria-pressed`, `role="alert"` ; VoiceOver/NVDA à faire |
| R1a-07 Tests UI/i18n | **OK** | 119 tests Vitest, FR/EN sur rail, badges et bandeaux |

## 6. R2/R4/R5 — conception

| Élément | État |
|---|---|
| R2 `HostSession` | **Implémenté** : registre, snapshot v8, 3 postes, UI liste, identité hostname/matériel, historique de décision |
| R3 parc/carte | **Implémenté** : modèle, snapshot v6, carte, actions, glisser-déposer, sync R19 explicite |
| R4 décisions | **Implémenté** : UI 8 modules, décisions, justification, réserves, Alfred local et revue de module persistante |
| R5 9 sections | **Implémenté** : présentation, aperçu UI, PDF, JSON/MD |
| O0 commande signée | **En attente** du format de signature Alliance |

## 7. Règle d'actualisation

Toute modification du code produit doit mettre à jour cette matrice dans le même commit.
