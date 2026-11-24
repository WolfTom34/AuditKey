# Rapports et preuves AAK

## Preuves d'acceptance (suivies)

`reports/v1/acceptance/` contient les preuves de clôture et de vérification :

- `CLOTURE-V1-LIMITEE.md`, `E7-cloture.md`, `F2-incidents.md`, `F3-bilan.md` ;
- `qualification-plan.toml` (référencé par `include_str!` dans un test G-08) ;
- `baseline-v1-limitee.{sha256,txt}` et `verification-v1-limitee.txt` (artefacts générés
  mais conservés comme preuve de la vérification V1 limitée).

> Note du 24 novembre 2026 : la baseline a été générée **avant** le retrait de
> `src-tauri/gen/schemas` du suivi Git. Elle contient encore cinq entrées `gen/schemas` ;
> `shasum -c` signalera `windows-schema.json` absent sur macOS. C'est attendu : la baseline
> est une preuve historique, pas un manifeste du nouvel état. Une prochaine régénération
> exclura `src-tauri/gen` (voir `scripts/make-baseline.sh`).

`reports/v1/complete/g08/C-*.md` contient les gabarits de campagne G-08.

## Sorties locales

Les essais ad hoc, rapports régénérés hors campagne et exports de travail doivent aller
dans `reports/generated/`, ignoré par Git (`.gitignore`). Ne pas y déplacer les preuves
d'acceptance.

## Règle

Un rapport de campagne n'est une preuve que s'il est horodaté, hashé et signé par le
responsable produit. Aucun rapport ne déclare une qualification sans campagne G-08 exécutée.
