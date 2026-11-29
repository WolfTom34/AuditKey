# AAK - Index du corpus de reference
Ce dossier contient uniquement les documents structurants retenus depuis `Pseudo/`.
Les dossiers `V2 Audit/` et `OLD_DOCS/` ne sont **ni copies ni utilises comme reference**.
Les documents deja presents et identiques dans `docs/aak/` (catalogues, Export v2, Moteur, Parcours, pseudocodes 3-8 et Note de cadrage) ne sont pas dupliques ici.

## Documents copies
| Document | Role | Statut | SHA-256 |
|---|---|---|---|
| `AAK_Architecture_Fonctionnelle.md` | Architecture fonctionnelle detaillee (reference structure/modules/etats). | Reference structurelle; non gelee. | `ae29b390e83ed1b5d44960a2ceb8614e7b4b4043134fc78838384f72f1a9a26a` |
| `AAK_Modele_Donnees_Metier.md` | Modele de donnees metier: Audit, Session, Acteur, Actif, Preuve, Constat, Priorite, Action, Rapport. | Reference metier; non gelee. | `f46757ca27e19f1af417ea3c7378dc708f533639b710f5377c113289dd0307e0` |
| `bloc-6-decisions-v1-v9-validees.md` | Politiques V1-V9 validees (registre, priorisation, incertitude, couverture, rapport partiel, budget, profil). | VALIDE_FONCTIONNEL; 27 oct. 2026. | `b2b81a6b8a2df4a9426f3f343930d94f001858c26c00a88956b4eb27f8187d33` |
| `bloc-6-revue-corpus-et-reference-consolidation.md` | Revue du corpus, hierarchie des sources, G-01/G-02/G-03, corrections de consolidation. | Revue initiale; 27 oct. 2026. | `4c3f00c7d666baaf0068a638c53e882d355e8167f492cc43faf84447a154f169` |
| `reference-generale-v1-edition-travail.md` | Specification generale normative et pseudo-code de reference; G01-G08. | NON GELE; 28 oct. 2026. | `004c4ce69a7aba6accb405f8ca1678a264fcac1f1f224de3509140a68b567453` |
| `pseudocode-alfred-consolide-validations-conversation.md` | Base Alfred consolidee: reprise, permissions, classification, raccordements. | Base a consolider. | `dbb9f103dbb68825dd7d80df30f59a324deb5570626656b6f40e1f5c822df84b` |
| `mise-a-jour-section-25-authentification-permissions.md` | Section 25: authentification, sessions, permissions, decisions A1-A7. | A1-A7 confirmees; 22 oct. 2026. | `fcd8b0e967044d5fafb48efe171c5f70c09b07fc2cdb1c1929f493ae5387ddd0` |
| `registre-lacunes-avant-gel.csv` | Registre G01-G08 des lacunes avant gel. | Registre de suivi. | `5029fea27854542be7dca772a1df5eae466ff71ccaf55a9c78bf2254ea1f6557` |
| `inventaire-corpus-sha256.csv` | Inventaire de provenance du corpus (hashes). Les entrees V2 Audit/ et OLD_DOCS/ ne sont pas retenues comme references. | Inventaire de provenance. | `febd6d5495a9c4b80ba8058f91fa22ed4e31942f0e47d341f194356e7983b3d9` |

## Documents de travail ajoutés

Ces documents ne remplacent pas les copies source ; ils complètent le corpus sans modifier les hashes ci-dessus.

| Document | Rôle | Statut | SHA-256 |
|---|---|---|---|
| `AAK_M01_Update_Check_Addendum_v1.md` | Addendum M01 : H01, H04-A, H02, H23, H03 ; réseau et preuves. | Travail ; OD-16. | `a415c737158272fd885f00e2c67078684974dff7954c4540254ae2be84bad21b` |
| `AAK_Catalogue_Commandes_v2_Addendum_M01_v1.md` | Commandes read-only de disponibilité des mises à jour Windows/macOS. | Travail ; OD-16. | `032cfd2019bf175dbc1cf864502c1d1aa251c40ffabf94c4ee07386d1d4f36ff` |
| `AAK_Addendum_Production_v2.9.md` | Amendements production : temps, rétention, Export/T1.1, Backup B, R03/R23, EC, builds, G-08 retiré. | Travail ; H-01 à H-15, EP-1–EP-5. | `5094fe4d865c68962b193fb8399968957ee0cecea167c9a7a8a67a650cdff987` |

## Non retenus
- `V2 Audit/` : exclu par decision; ne pas utiliser comme reference.
- `OLD_DOCS/` : exclu par decision; ne pas utiliser comme reference.
- Variantes UI historiques (`UI/`) : la maquette de reference reste `docs/ui/audit-key-v20.html`.
- `pseudocode-detaille-alfred-commandes.md` : doublon historique; la base retenue est `pseudocode-alfred-consolide-validations-conversation.md`.
- Les fichiers `exports-t1-t7-*.json/csv` listes dans l inventaire ne sont pas presents dans le dossier source; le contenu contractuel reste dans `AAK_Export_v2.md`.

## Regle de provenance
Toute copie est byte-identique a sa source. Les hashes ci-dessus permettent de verifier la provenance. Toute modification ulterieure doit etre faite dans un document de travail distinct, pas dans la copie source.
