# Campagne a11y manuelle — UI V24.6.5

Statut global : **NOT_RUN**. Les gabarits de ce dossier ne sont pas des preuves tant que
`NOT_RUN` n'a pas été remplacé après une exécution réelle et attribuée.

## Lancer la cible

```sh
npm --prefix src-ui run dev -- --host 127.0.0.1 --port 5173
open "http://127.0.0.1:5173/?ui=v2465"
```

Le serveur de développement utilise `MockBridge` : environnement `TEST`, aucun secret réel,
aucune clé, aucun réseau. C'est la cible de triage a11y. La preuve R6 finale doit être refaite
sur le build Tauri/WebView qualifié.

**Limite du MockBridge** : il permet de parcourir le shell, `commande`, `activation`,
`entreprise`, `auditeur` et les états vides. Il ne permet pas d'atteindre D03 (`declaration`)
ni les écrans riches (`postes`, `poste`, `remediation`, `cloture`, `rapport`) : ces preuves
exigent une mission `TEST` préparée dans le cockpit classique ou le build Tauri.

## Fichiers à remplir

| Fichier | Contenu |
|---|---|
| `voiceover-macos.md` | annonces et ordre de focus, 18 écrans + `SECRET_UI` + U11 |
| `keyboard.md` | clavier seul, lien d'évitement, focus titre, trappes |
| `zoom-200.md` / `zoom-400.md` | scroll horizontal et contenu tronqué |
| `contrast-light.csv` / `contrast-dark.csv` | mesures pipette et ratios WCAG |
| `language-en.md` | parcours FR/EN |
| `secret-ui.md` | confidentialité et fermeture de `SECRET_UI` |

Chaque fichier exige : date UTC, opérateur, build, écran, résultat `PASS`/`FAIL`, réserve.
Un `FAIL` bloquant impose un No-Go R6 ou une réserve signée par le porteur produit.

## Build de référence

UI V24.6.5 au commit `4bc1114` (découpage `app.ts` 449 lignes, 201 tests UI).
Protocole : `docs/ALIGNMENT-V3/ACCESSIBILITY-MANUAL-R6.md`.
