# Accessibilité locale UI V24.6.5 — revue automatisée

Statut : **vérification locale automatisée**, 14 décembre 2026. Aucune validation
VoiceOver/NVDA, zoom ou contraste réel n'est revendiquée.

Base : `d74708a` (découpage UI) + correctifs a11y locaux.
Machine : macOS 27.2.1 `26B131`, Mac15,6.

## 1. Vérifications automatisées

| Vérification | Résultat |
|---|---|
| `npm --prefix src-ui run typecheck` | OK |
| `npm --prefix src-ui test` | **201 tests OK**, 17 fichiers |
| `npm --prefix src-ui run build` | OK |
| Test DOM a11y (18 écrans) | **OK** — labels, boutons, tables, titres, IDs |

## 2. Correctifs appliqués

| Fichier | Constat | Correctif |
|---|---|---|
| `src-ui/src/v2465/screens/hosts-poste.ts` | champ de justification sans label | `aria-label` lié à la règle ; `autocomplete=off` |
| `src-ui/src/v2465/shell.ts` | boutons de phase sans action et `disabled="false"` | phases actionnables quand le rail est autorisé ; `disabled` booléen corrigé ; sous-boutons corrigés |
| `src-ui/src/v2465/components.ts` | cartes en `h3` sans `h2` | titres de carte en `h2` |
| `src-ui/src/v2465/components.ts` | tables sans nom accessible | `caption` visuellement masqué dérivé des en-têtes |
| `src-ui/src/v2465/shell.ts` | journal non annoncé | `role="log"`, `aria-live="polite"`, `aria-relevant="additions"` |
| `src-ui/src/v2465/theme.css` | `--muted` clair à 4,45:1 sur le fond | `#5b6b80` → **5,08:1** |
| `src-ui/src/v2465/screens/network-*.ts` | champs code/ID sans `autocomplete`/`spellcheck` | ajout sur les champs concernés |

## 3. Contrastes calculés

| Couple | Ratio |
|---|---:|
| clair `ink` / `bg` | 16,68:1 |
| clair `ink2` / `bg` | 9,67:1 |
| clair `muted` / `bg` | **5,08:1** |
| clair blanc / `accent` | 5,70:1 |
| sombre `ink` / `bg` | 15,36:1 |
| sombre `muted` / `bg` | 7,38:1 |
| badges risk/ok/warn/info | 5,24–7,15:1 |

## 4. Points manuels restants

Non exécutés par l'agent, à réaliser sur le build pilote :

- VoiceOver macOS : rail, 16 écrans, `SECRET_UI`, carte, rapport, suivi.
- NVDA Windows 26H2.
- Clavier seul : premier `Tab` sur le lien d'évitement, focus titre, aucune trappe.
- Zoom 200 % et 400 % : absence de scroll horizontal sur les 16 écrans.
- Contraste réel sur le thème clair/sombre du build.
- FR/EN sur tous les écrans.

Campagne manuelle : `reports/v1/pilot/accessibility/ui-v2465/README-manual.md`.
Protocole : `docs/ALIGNMENT-V3/ACCESSIBILITY-MANUAL-R6.md`.

## 5. Limites

- La revue est statique/automatisée : elle ne remplace pas l'annonce réelle d'un lecteur
  d'écran ni la mesure de contraste sur l'écran.
- Le C1 macOS complet reste bloqué par le second Mac et les preuves d'acceptance.
