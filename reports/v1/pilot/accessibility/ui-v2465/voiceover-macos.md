# VoiceOver macOS — UI V24.6.5

Statut : **NOT_RUN**
Date UTC :
Opérateur :
Build : `661a17c` — `MockBridge` TEST, `?ui=v2465`
Environnement : macOS 27.2.1 `26B131`, Mac15,6
Lecteur : VoiceOver (`Cmd+F5`)

| # | Écran / zone | Annonce attendue | Résultat | Réserve |
|---:|---|---|---|---|
| 1 | Shell / rail | phase active `aria-current`, écrans désactivés motivés | NOT_RUN | |
| 2 | Lien d'évitement | « Aller au contenu » au premier `Tab` | NOT_RUN | |
| 3 | `commande` | récapitulatif, licence, activation | NOT_RUN | |
| 4 | `activation` | Envelope ID, déverrouillage de commande | NOT_RUN | |
| 5 | `entreprise` | profil V2 en lecture seule | NOT_RUN | |
| 6 | `auditeur` | D02, D04, D05, D06, D07 dans l'ordre | NOT_RUN | |
| 7 | `login` | session auditeur, renouvellement | NOT_RUN | |
| 8 | `declaration` | D03, import TOML, ajout pièce/poste | NOT_RUN | |
| 9 | `scan` | plan, observation, cibles, progression | NOT_RUN | |
| 10 | `carte` | pièces/postes, actions, rescan | NOT_RUN | |
| 11 | `securite` | constats, couverture, R20 séparé | NOT_RUN | |
| 12 | `postes` | liste, inclusion, ouverture du bilan | NOT_RUN | |
| 13 | `poste` | baseline P1, 8 modules, décisions | NOT_RUN | |
| 14 | `remediation` | EC en 4 étapes, rollback | NOT_RUN | |
| 15 | `cloture` | gates, secret 60 s, Backup B | NOT_RUN | |
| 16 | `rapport` | 9 sections, lecteur U11 | NOT_RUN | |
| 17 | `suivi` | licence, séquence, prochain audit | NOT_RUN | |
| 18 | `nouvelAudit` | audit précédent, séquence, création | NOT_RUN | |
| 19 | `missions` | sélection et ouverture | NOT_RUN | |
| 20 | `expired` | licence indisponible, consultation | NOT_RUN | |
| 21 | `SECRET_UI` | titre, aide, champ, `Escape`, retour au déclencheur | NOT_RUN | |
| 22 | Lecteur U11 | ouverture isolée, lecture, fermeture clavier | NOT_RUN | |

## Critères

- Chaque action est annoncée ; le focus ne sort pas d'une modale.
- Aucune information portée uniquement par la couleur.
- Aucun code, secret ou identifiant sensible lu dans le journal ou la page.
