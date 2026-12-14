# R1a-06 — Accessibilité de base

Statut : **automatisé OK**, vérification manuelle VoiceOver/NVDA à compléter.

> **Revue locale V3 (14 décembre 2026)** : 201 tests UI, typecheck, build et test DOM a11y verts ;
> correctifs a11y locaux dans `reports/v1/pilot/accessibility/ui-v2465/local-a11y.md`.
> VoiceOver, NVDA, zoom et contrastes réels restent non exécutés.
Périmètre : UI seule. Aucun changement de schéma, de preuve ou d’export.

## 1. Livré

| Sujet | Mise en œuvre |
|---|---|
| Focus des modales | `DialogFocus` : focus initial, cycle Tab/Shift+Tab, `Escape`, retour au déclencheur |
| `SECRET_UI` | dialogue `aria-modal`, aide `aria-live`, champ associé à l’aide |
| Incidents | dialogue, focus sur « Fermer », focus trap, retour au déclencheur |
| Capacités | dialogue, focus sur « Fermer », focus trap, retour au déclencheur |
| Rail 5 phases | `aria-current="step"` sur la phase active |
| Carte | `aria-pressed` sur les nœuds, région de détail `aria-live` |
| Carte | `aria-pressed` sur « Toile active » |
| Notices | erreur en `role="alert"` + `aria-atomic` |
| TUI | `aria-busy` sur les décisions pendant un appel |
| Clavier | `:focus-visible` sur boutons, liens, champs, sélecteurs |
| Mouvement | `prefers-reduced-motion` déjà actif |
| Langue | `lang` mis à jour par le sélecteur FR/EN |

## 2. Tests automatisés

- `secret-ui.test.ts` : focus initial, Tab, Shift+Tab, `Escape`, retour au déclencheur.
- `incidents.test.ts` : focus trap et retour au déclencheur.
- `cockpit-app.test.ts` : `aria-current`, `aria-pressed`, `role="alert"`, focus du manifeste de capacités.
- Suite complète : **119 tests Vitest**.

## 3. Contrastes calculés

Ratios sur les fonds `#071019`, `#0f1822` et `#09111a` :

| Élément | Couleur | Ratio minimal |
|---|---|---|
| Texte principal | `#eef5ff` | 16,3:1 |
| Texte secondaire | `#97a9bc` | 7,4:1 |
| Aide TUI | `#c8d8e9` | 12,3:1 |
| Trace | `#bbcbdf` | 10,8:1 |
| Cyan | `#97ebff` | 13,3:1 |
| Vert | `#7fd8b4` | 10,6:1 |
| Ambre | `#efcb93` | 11,6:1 |
| Rose | `#d9a8ff` | 9,4:1 |

Tous les couples dépassent le seuil WCAG AA de 4,5:1 pour le texte normal.

## 4. Vérifications manuelles restantes

Protocole détaillé : `ACCESSIBILITY-MANUAL-R6.md` (statut **non exécuté**).

- [ ] VoiceOver macOS : parcours 3 → 8, rail, modales, carte, notices.
- [ ] NVDA Windows : même parcours sur la build `26300.9974`.
- [ ] Zoom 200 % et 400 % : absence de scroll horizontal, contenu lisible.
- [ ] Contraste WCAG AA : badges, textes secondaires, états désactivés.
- [ ] Navigation clavier seule sur le parcours complet.

Ces vérifications ne bloquent pas R1a ; elles sont requises avant la démonstration pilote.
