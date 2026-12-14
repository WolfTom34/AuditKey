# Clavier seul — UI V24.6.5

Statut : **NOT_RUN**
Date UTC :
Opérateur :
Build : `661a17c` — `MockBridge` TEST, `?ui=v2465`
Environnement : macOS 27.2.1 `26B131`, clavier seul, souris non utilisée

| # | Vérification | Attendu | Résultat | Réserve |
|---:|---|---|---|---|
| 1 | Premier `Tab` | lien « Aller au contenu » visible | NOT_RUN | |
| 2 | Activation du lien | focus sur `#screenTitle` | NOT_RUN | |
| 3 | Ordre `Tab` / `Shift+Tab` | rail, barre supérieure, scène, logique | NOT_RUN | |
| 4 | Focus visible | contour ≥ 3:1 sur tous les contrôles | NOT_RUN | |
| 5 | Rail | phases actives et désactivées atteignables | NOT_RUN | |
| 6 | FR/EN et thème | sélecteurs atteignables et actionnables | NOT_RUN | |
| 7 | Changement d'écran | focus titre, saisie en cours conservée | NOT_RUN | |
| 8 | `SECRET_UI` | focus piégé dans la modale, `Escape` ferme | NOT_RUN | |
| 9 | Retour `SECRET_UI` | focus rendu au déclencheur | NOT_RUN | |
| 10 | Carte / rescan | `Garder` / `Lever` actionnables | NOT_RUN | |
| 11 | Formulaire parc | renommage/exclusion atteignables et validables | NOT_RUN | |
| 12 | Remédiation | proposition, approbation, exécution, rollback | NOT_RUN | |
| 13 | Rapport / U11 | ouverture et fermeture au clavier | NOT_RUN | |
| 14 | Trappes | aucune zone sans sortie clavier | NOT_RUN | |
| 15 | `missions` / `expired` | parcours complet au clavier | NOT_RUN | |

## Critère bloquant

Toute trappe de focus ou action indispensable impossible au clavier = **FAIL bloquant**.
