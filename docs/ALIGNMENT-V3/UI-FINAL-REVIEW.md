# Revue UI finale et accessibilité

Statut : revue de clôture avant R6. Aucun code produit modifié dans ce lot.

## 1. Vérifications automatisées

- 130 tests Vitest verts ;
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

1. **i18n R3/R4/R5** : dictionnaire étendu aux libellés parc, bilan, commande et rapport ;
   couverture des appels `t()` testée. La revue visuelle FR/EN reste à faire.
2. **`window.prompt`** : remplacé par un formulaire inline accessible (libellé, focus,
   validation, annulation) pour renommer/exclure un appareil.
3. **VoiceOver/NVDA** : non exécutés ; protocole `ACCESSIBILITY-MANUAL-R6.md` prêt.
4. **Zoom 200/400 %** : protocole prêt, vérification visuelle à faire.
5. **Identité poste** : `identity_verified` est maintenant affiché dans la liste des postes.
6. **Version interne** : toujours non livrée comme artefact séparé ; le paquet reste
   shareable.

## 4. Checklist manuelle

- [ ] VoiceOver macOS : activation, TUI, carte, bilan, rapport.
- [ ] NVDA Windows : même parcours.
- [ ] Clavier seul : aucune trappe, focus visible.
- [ ] Zoom 200 % et 400 % : pas de scroll horizontal.
- [ ] Contrastes réels sur badges et états désactivés.
- [ ] FR/EN : tous les écrans R3/R4/R5.
- [ ] Aucun code interne aux niveaux 1–2.

Protocole détaillé : `ACCESSIBILITY-MANUAL-R6.md`.
