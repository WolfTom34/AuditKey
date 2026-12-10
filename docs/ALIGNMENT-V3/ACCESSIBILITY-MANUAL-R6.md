# R6 — Validation manuelle de l'accessibilité

Statut : **protocole prêt, non exécuté**. Aucune validation VoiceOver/NVDA, zoom ou
contraste réel n'est revendiquée dans ce document.

Objectif : produire une preuve datée, attribuée et reproductible avant la démonstration
pilote. Un échec bloquant impose un No-Go R6 ou une réserve signée par le porteur produit.

## 1. Environnements

| Élément | Référence |
|---|---|
| macOS | 27.2.1 `26B131`, Mac15,6, VoiceOver |
| Windows | 11 26H2 `26300.9974`, NVDA version stable |
| Navigateur | Version du WebView Tauri du build pilote |
| Zoom | 100 %, 200 %, 400 % |
| Contraste | Thème sombre du produit + réglage OS « Augmenter le contraste » si disponible |

## 2. Parcours commun

À exécuter sur une mission de test représentative, sans secret réel :

1. Activation / récapitulatif de commande.
2. Déclarations D01 → D07, avec `SECRET_UI`.
3. Parc : ajout de pièce, ajout d'appareil, renommage inline, exclusion inline.
4. Réseau : approbation du plan, progression, carte, détail d'un nœud.
5. Postes : inclusion, baseline, bilan 8 modules, décision Corriger/Plus tard/Ne pas corriger.
6. Rapport : aperçu 9 sections, validation dirigeant, export.
7. Clôture : Backup B, secret de remise, état final.

Pour chaque écran, noter : annonce VoiceOver/NVDA, ordre de focus, libellé lisible, action
possible au clavier seul, présence d'une trappe de focus.

## 3. VoiceOver macOS

Procédure :

1. Activer VoiceOver (`Cmd+F5`), vérifier le son et le curseur.
2. Utiliser `Ctrl+Option+Flèche` pour parcourir les régions ; `Tab` pour les contrôles.
3. Vérifier que le rail annonce la phase active (`aria-current`).
4. Ouvrir `SECRET_UI` : annonce du titre, de l'aide, du champ, fermeture `Escape`.
5. Ouvrir la carte : annonce des nœuds, `aria-pressed`, région de détail `aria-live`.
6. Ouvrir le bilan : annonce des 8 modules, des décisions et des réserves.
7. Ouvrir le rapport : annonce des 9 sections et du bouton de validation.
8. Vérifier qu'aucun code interne n'est lu aux niveaux 1–2.

Critères : chaque action est annoncée, le focus ne sort pas d'une modale, le retour au
déclencheur fonctionne, aucune information n'est donnée uniquement par la couleur.

## 4. NVDA Windows

Procédure :

1. Lancer NVDA, mode navigation (`NVDA+Espace`) puis mode formulaire.
2. Rejouer le parcours commun sur `26300.9974`.
3. Vérifier les dialogues, les champs, les listes, les boutons et les erreurs (`role=alert`).
4. Vérifier que les changements dynamiques (notices, progression) sont annoncés sans voler
   le focus.
5. Vérifier la carte et le rapport avec le mode navigation.

Critères : mêmes critères que VoiceOver, plus l'absence de double annonce bloquante.

## 5. Clavier seul

- `Tab` / `Shift+Tab` : ordre logique, focus visible.
- `Entrée` / `Espace` : activation des boutons.
- `Escape` : fermeture des modales, retour au déclencheur.
- Aucune trappe : on peut toujours sortir d'une zone.
- Le formulaire inline du parc (renommage/exclusion) est atteignable et validable au clavier.

## 6. Zoom 200 % et 400 %

1. Régler le zoom du WebView à 200 %, puis 400 %.
2. Parcourir les écrans du parcours commun.
3. Vérifier : pas de scroll horizontal, pas de contenu tronqué, boutons atteignables,
   textes lisibles, carte et rapport utilisables.

## 7. Contrastes

Mesurer avec un outil de pipette et calculer le ratio WCAG :

| Élément | Ratio attendu | Mesuré | Statut |
|---|---|---|---|
| Texte principal | ≥ 4,5:1 | | |
| Texte secondaire | ≥ 4,5:1 | | |
| Badges d'état | ≥ 4,5:1 | | |
| États désactivés | ≥ 3:1 (texte large) ou documenté | | |
| Focus visible | ≥ 3:1 | | |

Les ratios calculés du lot R1a restent une référence, pas une preuve réelle : la mesure doit
être refaite sur le build pilote et le thème effectif.

## 8. Preuves attendues

```text
reports/v1/pilot/accessibility/
  voiceover-macos.md
  nvda-windows.md
  keyboard.md
  zoom-200.md
  zoom-400.md
  contrast.csv
  captures/ (sans secret)
```

Chaque fichier contient : date UTC, opérateur, build, écran, résultat PASS/FAIL, réserve.

## 9. Go / No-Go accessibilité

- **Go** : tous les écrans du parcours commun passent, ou seules des réserves non bloquantes
  sont signées.
- **No-Go** : trappe de focus, action impossible au clavier, contenu illisible à 200 %, ou
  contraste insuffisant sur un texte porteur d'une décision.
