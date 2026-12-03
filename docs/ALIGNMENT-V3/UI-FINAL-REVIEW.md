# Revue UI finale et accessibilité

Statut : revue de clôture avant R6. Aucun code produit modifié dans ce lot.

## 1. Vérifications automatisées

- 126 tests Vitest verts ;
- typecheck et build Vite verts ;
- focus trap et retour du focus : `SECRET_UI`, incidents, capacités ;
- `aria-current` sur le rail, `aria-pressed` sur la carte et Détails ;
- `role="alert"` sur les erreurs, `aria-live` sur les notices ;
- `aria-busy` sur les décisions ;
- focus visible sur boutons, liens, champs, sélecteurs ;
- contrastes des couleurs principales ≥ 7:1.

## 2. Revue par écran

| Écran | État | Points à vérifier manuellement |
|---|---|---|
| Activation / commande | OK | VoiceOver sur le récap commande, état `ABSENT`/`VERIFIED` |
| Déclarations | OK | Ordre D01–D07, focus `SECRET_UI` |
| Réseau / parc | OK | carte, conflits, glisser-déposer, `TO_QUALIFY` |
| Postes / bilan | OK | 8 modules, décisions, focus après action |
| Rapport 9 sections | OK | aperçu long, zoom 200/400 %, PDF |
| Suivre | P2 | affiché mais désactivé |

## 3. Points ouverts

1. **i18n R3/R4/R5** : plusieurs libellés récents (parc, bilan, commande, rapport) sont
   encore français seulement. La revue FR/EN doit être complétée avant une démo bilingue.
2. **`window.prompt`** pour renommer/exclure un appareil : fonctionnel mais peu accessible
   et peu traçable. À remplacer par un formulaire inline en R6+.
3. **VoiceOver/NVDA** : non exécutés dans ce lot ; checklist manuelle requise.
4. **Zoom 200/400 %** : à vérifier visuellement, notamment la carte et le rapport.
5. **Identité poste** : l’UI n’affiche pas encore le statut `identity_verified`.
6. **Version interne** : non livrée comme artefact séparé ; le paquet reste shareable.

## 4. Checklist manuelle

- [ ] VoiceOver macOS : activation, TUI, carte, bilan, rapport.
- [ ] NVDA Windows : même parcours.
- [ ] Clavier seul : aucune trappe, focus visible.
- [ ] Zoom 200 % et 400 % : pas de scroll horizontal.
- [ ] Contrastes réels sur badges et états désactivés.
- [ ] FR/EN : tous les écrans R3/R4/R5.
- [ ] Aucun code interne aux niveaux 1–2.
