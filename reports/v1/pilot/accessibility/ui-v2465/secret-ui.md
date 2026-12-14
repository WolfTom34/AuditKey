# SECRET_UI — UI V24.6.5

Statut : **NOT_RUN**
Date UTC :
Opérateur :
Build : `661a17c` — `MockBridge` TEST, `?ui=v2465`
Environnement : macOS 27.2.1 `26B131`, VoiceOver et clavier

| # | Vérification | Attendu | Résultat | Réserve |
|---:|---|---|---|---|
| 1 | Code dirigeant | fenêtre dédiée, titre et aide annoncés | NOT_RUN | |
| 2 | Code auditeur | fenêtre dédiée, aucune valeur dans la page | NOT_RUN | |
| 3 | Mot de passe de commande | champ non lisible dans le DOM de la page | NOT_RUN | |
| 4 | Phrase de sauvegarde | saisie masquée, focus piégé | NOT_RUN | |
| 5 | `Escape` | fermeture sans validation implicite | NOT_RUN | |
| 6 | Retour au déclencheur | focus rendu au bouton d'origine | NOT_RUN | |
| 7 | Journal / notices | aucun code ou secret recopié | NOT_RUN | |
| 8 | Snapshot / état | aucun secret sérialisé | NOT_RUN | |
| 9 | Révélation export | bornée à 60 s, jamais sérialisée | NOT_RUN | |

## Critère bloquant

Toute valeur de code lisible dans la page, le DOM, le journal ou un snapshot =
**FAIL bloquant**.
