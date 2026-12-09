# Preuves de qualification EC

Ce dossier contient les preuves E5 par action, organisées par OS :

- `macos/` : macOS 27.2.1 `26B131` ;
- `windows/` : Windows 11 26H2 `26300.9974`.

Chaque action produit un fichier `<REMxx>.record.json` et son artefact. Le manifeste
`qualification/<os>.json` est généré par `scripts/ec-qualification.py manifest <os>`, puis
validé par `scripts/check-ec-qualification.sh`.

Ne jamais éditer un manifeste à la main. Voir `docs/ALIGNMENT-V3/EC-QUALIFICATION-KIT.md`.
