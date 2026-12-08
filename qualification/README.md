# Manifeste de qualification EC

Ce dossier contient l'entrée de build de la qualification EC. Il ne contient **aucune clé**
et aucun secret.

- `macos.json` : manifeste E5 pour macOS 27.2.1 `26B131`.
- `windows.json` : manifeste E5 pour Windows 11 26H2 `26300.9974`.

Le manifeste est produit par la campagne E5, validé par
`scripts/check-ec-qualification.sh` (y compris le SHA-256 de chaque artefact de preuve), puis
compilé dans le candidat par `crates/aak-ports/build.rs` (liste des actions `PASS`, digest
SHA-256, build de référence).
La signature de l'application couvre le binaire ; il n'y a pas de clé de qualification dédiée.

Sans manifeste, le build embarque une liste vide : toutes les EC sont refusées en PRODUCTION.
Un manifeste invalide fait toujours échouer le build. Un build de release qui exige la
qualification doit définir `AAK_REQUIRE_EC_QUALIFICATION=1` ; le build échoue alors aussi si
le manifeste est absent, vide ou sans aucune action `PASS`.

Séquence : gel de la source, build `C_lab`, E5, génération du manifeste, build `C_rel`.
Voir `docs/ALIGNMENT-V3/QUALIFICATION-PROTOCOL.md` et `DECISIONS-D16.md`.
