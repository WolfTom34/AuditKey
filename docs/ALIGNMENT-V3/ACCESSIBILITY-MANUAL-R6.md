# R6 — Validation manuelle de l'accessibilité

Statut : **protocole mis à jour pour la cible V24.6.5, non exécuté**. Aucune validation
VoiceOver/NVDA, zoom ou contraste réel n'est revendiquée dans ce document.

Kit d'exécution prêt : `reports/v1/pilot/accessibility/ui-v2465/README-manual.md`.
Gabarits `NOT_RUN` et cible de triage `MockBridge` (browser, `?ui=v2465`) ; la preuve finale
reste à produire sur le build Tauri/WebView qualifié.

Objectif : produire une preuve datée, attribuée et reproductible avant la démonstration
pilote. Un échec bloquant impose un No-Go R6 ou une réserve signée par le porteur produit.

## 0. Interface à valider

La cible R6 est la **nouvelle UI V25 (ex-V24.6.5)**, désormais le chemin par défaut.
`?ui=v2465` et `?ui=v25` restent acceptés ; `?ui=legacy` ou
`localStorage["aak.ui"] = "legacy"` ramènent le cockpit historique, qui sert de repli et ne
remplace pas la validation de la cible.

La campagne couvre :

- le shell : rail guidé, barre supérieure, sélecteur FR/EN, thème clair/sombre, Alfred,
  journal, lien d'évitement « Aller au contenu » ;
- les 16 écrans métier : `commande`, `activation`, `entreprise`, `auditeur`, `login`,
  `declaration`, `scan`, `carte`, `securite`, `postes`, `poste`, `remediation`, `cloture`,
  `rapport`, `suivi`, `nouvelAudit` ;
- les écrans shell `missions` et `expired` ;
- les fenêtres `SECRET_UI` (code dirigeant, code auditeur, mot de passe de commande,
  phrase de sauvegarde) et le lecteur U11.

## 1. Environnements

| Élément | Référence |
|---|---|
| macOS | 27.2.1 `26B131`, Mac15,6, VoiceOver |
| Windows | 11 26H2 `26300.9974`, NVDA version stable |
| Navigateur | Version du WebView Tauri du build pilote |
| Zoom | 100 %, 200 %, 400 % |
| Contraste | Thème sombre du produit + réglage OS « Augmenter le contraste » si disponible |

## 2. Parcours commun

À exécuter sur une mission de test représentative, sans secret réel, avec `?ui=v2465` :

1. `commande` : récapitulatif, licence, bouton d'activation.
2. `activation` : Envelope ID, déverrouillage de commande, `SECRET_UI`.
3. `entreprise` : profil V2 en lecture seule.
4. `auditeur` : D02, D04 via `SECRET_UI`, D05, D06, D07.
5. `login` : session auditeur, renouvellement.
6. `declaration` : D03, import TOML, ajout de pièce et de poste.
7. `scan` : plan, observation, cibles, progression, voie poste seul.
8. `carte` : pièces/postes, confirmer, renommer, déplacer, exclure, rescan.
9. `securite` : constats, couverture, R20 séparé.
10. `postes` : inclusion, ouverture du bilan.
11. `poste` : baseline P1, 8 modules, décisions.
12. `remediation` : EC en 4 étapes, rollback.
13. `cloture` : gates, rapport, livrables, secret 60 s, Backup B.
14. `rapport` : 9 sections, lecteur U11.
15. `suivi` : licence, missions, prochain audit, retard.
16. `nouvelAudit` : audit précédent, séquence, création liée.
17. `missions` et `expired` : sélection, licence indisponible.

Pour chaque écran, noter : annonce VoiceOver/NVDA, ordre de focus, libellé lisible, action
possible au clavier seul, présence d'une trappe de focus, et **focus sur le titre** après
navigation.

### 2.1 Vérifications spécifiques V24.6.5

- Le lien « Aller au contenu » est visible au premier `Tab` et place le focus sur le titre.
- Le changement d'écran place le focus sur `#screenTitle` sans voler la saisie en cours.
- Le rail annonce la phase active (`aria-current="step"`) et les écrans désactivés avec motif.
- Le sélecteur FR/EN traduit le contenu ; les codes techniques restent des codes.
- Le thème clair/sombre conserve les contrastes.
- `SECRET_UI` ne laisse aucun code dans la page, le DOM ou le journal.
- `expired` et `missions` restent utilisables au clavier.
- La carte Rescan et les boutons `Garder`/`Lever` sont annoncés et actionnables.
- Le lecteur U11 s'ouvre dans sa fenêtre isolée et se ferme au clavier.

## 3. VoiceOver macOS

Procédure :

1. Activer VoiceOver (`Cmd+F5`), vérifier le son et le curseur.
2. Utiliser `Ctrl+Option+Flèche` pour parcourir les régions ; `Tab` pour les contrôles.
3. Vérifier que le rail annonce la phase active (`aria-current`) et les écrans désactivés.
4. Vérifier le lien « Aller au contenu » et le focus sur le titre après navigation.
5. Ouvrir `SECRET_UI` : annonce du titre, de l'aide, du champ, fermeture `Escape`.
6. Ouvrir la carte : annonce des nœuds, `aria-pressed`, région de détail `aria-live`.
7. Ouvrir le bilan : annonce des 8 modules, des décisions et des réserves.
8. Ouvrir le rapport : annonce des 9 sections et du bouton de validation.
9. Vérifier `missions`, `expired`, `suivi` et `nouvelAudit`.
10. Vérifier qu'aucun code interne n'est lu aux niveaux 1–2.

Critères : chaque action est annoncée, le focus ne sort pas d'une modale, le retour au
déclencheur fonctionne, aucune information n'est donnée uniquement par la couleur.

## 4. NVDA Windows

Procédure :

1. Lancer NVDA, mode navigation (`NVDA+Espace`) puis mode formulaire.
2. Rejouer le parcours commun sur `26300.9974` avec `?ui=v2465`.
3. Vérifier les dialogues, les champs, les listes, les boutons et les erreurs (`role=alert`).
4. Vérifier que les changements dynamiques (notices, progression) sont annoncés sans voler
   le focus.
5. Vérifier le lien d'évitement, le focus titre, le rail et le sélecteur FR/EN.
6. Vérifier la carte, le rescan, le rapport et le lecteur U11 en mode navigation.

Critères : mêmes critères que VoiceOver, plus l'absence de double annonce bloquante.

## 5. Clavier seul

- `Tab` / `Shift+Tab` : ordre logique, focus visible.
- Premier `Tab` : lien « Aller au contenu », puis rail, barre supérieure et scène.
- `Entrée` / `Espace` : activation des boutons.
- `Escape` : fermeture des modales et des fenêtres `SECRET_UI`, retour au déclencheur.
- Aucune trappe : on peut toujours sortir d'une zone.
- Le formulaire inline du parc (renommage/exclusion) est atteignable et validable au clavier.
- Le sélecteur FR/EN, le thème et les actions de remédiation sont atteignables.
- Le focus revient au titre après un changement d'écran, sans voler une saisie en cours.
- Une saisie en cours peut perdre le focus lors d'un changement de langue ou de thème :
  vérifier ce point et le corriger avant R6-B.

## 6. Zoom 200 % et 400 %

1. Régler le zoom du WebView à 200 %, puis 400 %.
2. Parcourir les 16 écrans et les écrans shell.
3. Vérifier : pas de scroll horizontal, pas de contenu tronqué, boutons atteignables,
   textes lisibles, rail replié sans perte d'action, carte et rapport utilisables.

## 7. Contrastes

Mesurer avec un outil de pipette et calculer le ratio WCAG, sur le **thème clair et le thème
sombre** de la nouvelle UI :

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
  ui-v2465/
    voiceover-macos.md
    nvda-windows.md
    keyboard.md
    zoom-200.md
    zoom-400.md
    contrast-light.csv
    contrast-dark.csv
    language-en.md
    secret-ui.md
  captures/ (sans secret)
```

Chaque fichier contient : date UTC, opérateur, build, écran, résultat PASS/FAIL, réserve.

## 9. Go / No-Go accessibilité

- **Go** : tous les écrans de la cible V24.6.5 (`?ui=v2465`) passent, ou seules des réserves
  non bloquantes sont signées. Le cockpit historique ne remplace pas cette validation.
- **No-Go** : trappe de focus, action impossible au clavier, contenu illisible à 200 %,
  contraste insuffisant sur un texte porteur d'une décision, code visible dans la page ou
  fuite de `SECRET_UI`.
