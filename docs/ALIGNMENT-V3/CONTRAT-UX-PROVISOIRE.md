# Contrat UX provisoire V3

Statut : **remplacé par la cible V24.6.5** (D20). Ce contrat reste la référence historique
de R1a ; l'intégration R1b suit `R1B-PLAN.md` et `R1B-CONFORMITY-MATRIX.md`.
Source : parcours V3, annexe de la revue, décisions D1–D8.

## 1. Phases

| Phase | Acteur | Écrans |
|---|---|---|
| 01 Préparer | Dirigeant | Votre commande · Activer la clé · Votre entreprise · Désigner l'auditeur |
| 02 Explorer | Auditeur | Connexion auditeur · Déclarer le parc · Scan réseau · Votre parc |
| 03 Auditer | Auditeur | Audit des postes · Bilan du poste |
| 04 Restituer | Dirigeant + auditeur | Clôturer l'audit · Rapport |
| 05 Suivre | Dirigeant + auditeur | Tableau de suivi · Nouvel audit (cible R6, D20) |

## 2. Règles d'affichage

- Aucun code interne (`Dxx`, `Hxx`, `REM`, `T1.1`, `SECRET_UI`) aux niveaux 1–2.
- Les codes restent disponibles derrière « Détails ».
- Alfred propose 3 niveaux modifiables à tout moment : Pas à pas, Comprendre, Détails.
- Les états `SIMULATED`, `UNKNOWN`, `PARTIAL`, réserves et couverture sont visibles.
- Aucune action destructive sans confirmation explicite.
- Aucun secret affiché hors `SECRET_UI`.

## 3. Wireframes textuels

### 3.1 Votre commande

- Bandeau : entreprise, contrat, clé, date.
- Cartes : documents signés, personnel informé, périmètre prévu, auditeur désigné.
- Aucun champ éditable ; CTA « Continuer vers l'activation ».

### 3.2 Activer la clé

- Vérification de la clé, du dossier et de la licence.
- Saisie de la référence DocuSign.
- Information personnel + confirmation D05.
- CTA « Activer la session ».

### 3.3 Votre entreprise

- Fiche entreprise (nom, activité, site).
- Ressenti déclaré : « Votre ressenti déclaré face au risque de cyberattaque ».
- CTA « Confirmer et continuer ».

### 3.4 Désigner l'auditeur

- Choix : dirigeant lui-même / autre personne.
- Nom et fonction si autre.
- Rappel : code auditeur temporaire, remis séparément.
- CTA « Continuer ».

### 3.5 Connexion auditeur

- Saisie du code auditeur dans `SECRET_UI`.
- Vérification de la délégation et du périmètre.
- CTA « Entrer dans la mission ».

### 3.6 Déclarer le parc

- Liste des pièces.
- Ajout d'équipements par pièce : type, nom, adresse, MAC si connue.
- États : déclaré, observé, confirmé, à identifier, à qualifier.
- CTA « Lancer le scan ».

### 3.7 Scan réseau / Votre parc

- Carte des pièces avec appareils et états.
- Panneau latéral : détails, confirmer, renommer, déplacer.
- Écarts déclaré/observé visibles.
- Aucune inclusion automatique.

### 3.8 Audit des postes

- Liste des postes avec statut : à auditer, en cours, complet, à terminer.
- CTA « Auditer ce poste ».
- Rappel : clé sur le poste, code auditeur.

### 3.9 Bilan du poste

- 8 modules, un par un.
- Chaque constat : Corriger maintenant / Plus tard / Ne pas corriger.
- Aide Alfred pour les constats critiques.
- Statut du poste en fin de parcours.

### 3.10 Clôturer / Rapport

- Synthèse : ressenti vs résultat, note, chiffres clés.
- Priorités, constats, décisions, menaces, réserves, journal.
- Aperçu avant export.
- PDF après code dirigeant.
- Version interne / version partageable.

## 4. États et messages

| État | Message |
|---|---|
| `SIMULATED` | « Donnée de démonstration, non réelle. » |
| `UNKNOWN` | « Résultat incertain ; aucune conclusion. » |
| `PARTIAL` | « Couverture partielle ; réserve visible. » |
| Couverture < 70 % | « Seuil non atteint ; clôture avec réserve requise. » |
| Secret expiré | « Secret masqué ; nouvelle révélation nécessaire. » |

## 5. Accessibilité

- Navigation clavier complète.
- Contrastes WCAG AA.
- Libellés explicites, pas de code couleur seul.
- FR/EN avec tests de non-régression.

## 6. R1a vs R1b

- **R1a** : structure, navigation, libellés, états, wireframes ci-dessus.
- **R1b** : design system V24.6.5, palette, typographie, composants, mise en page ; 16 écrans.
