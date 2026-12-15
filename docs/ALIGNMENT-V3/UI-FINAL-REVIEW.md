# Revue UI finale et accessibilité

Statut : revue de clôture avant R6. Aucun code produit modifié dans ce lot.

> **État au 14 décembre 2026** : 205 tests UI, typecheck et build verts ; revue a11y locale
> et correctifs dans `reports/v1/pilot/accessibility/ui-v2465/local-a11y.md`. Campagne
> manuelle préparée (`README-manual.md`, gabarits `NOT_RUN`) ; VoiceOver, NVDA, zoom 200/400 %
> et contrastes réels restent manuels.

## 1. Vérifications automatisées

- **201 tests Vitest verts** ;
- `check-all` : **779 Rust, 201 UI, 9 helper**, 158 capacités, 27 permissions ;
- découpage : `app.ts` 449 lignes, modules `app/` et écrans ≤ 266 lignes ;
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
| Suivre | OK | licence, séquence et prochain audit |

## 3. Points ouverts

1. **i18n R3/R4/R5** : dictionnaire étendu aux libellés parc, bilan, commande et rapport ;
   couverture des appels `t()` testée. La revue visuelle FR/EN reste à faire.
2. **`window.prompt`** : remplacé par un formulaire inline accessible (libellé, focus,
   validation, annulation) pour renommer/exclure un appareil.
3. **VoiceOver/NVDA** : non exécutés ; protocole `ACCESSIBILITY-MANUAL-R6.md` prêt.
4. **Zoom 200/400 %** : protocole prêt, vérification visuelle à faire.
5. **Identité poste** : `identity_verified` est maintenant affiché dans la liste des postes.
6. **Version interne** : livrée comme paquet chiffré `AAKRP1` (`report.internal.aakp`) avec
   lecteur isolé ; aucun sidecar clair, le paquet partageable reste expurgé.

## 4. Checklist manuelle

- [ ] VoiceOver macOS : activation, TUI, carte, bilan, rapport.
- [ ] NVDA Windows : même parcours.
- [ ] Clavier seul : aucune trappe, focus visible.
- [ ] Zoom 200 % et 400 % : pas de scroll horizontal.
- [ ] Contrastes réels sur badges et états désactivés.
- [ ] FR/EN : tous les écrans R3/R4/R5.
- [ ] Aucun code interne aux niveaux 1–2.

Protocole détaillé : `ACCESSIBILITY-MANUAL-R6.md`.
