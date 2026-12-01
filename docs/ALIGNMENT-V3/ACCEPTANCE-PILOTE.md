# Acceptance du pilote P1

Statut : à valider en R0. Aucune exécution avant R6 + Phase C.

## 1. Parcours

- [ ] Une mission couvre au moins 3 postes.
- [ ] Chaque poste est `Complet` ou `À terminer`, avec justification.
- [ ] La clé passe de poste en poste sans secret persistant ni rejeu.
- [ ] Le parc est déclaré par pièces, avec carte et états.
- [ ] Chaque constat propose Corriger / Plus tard / Ne pas corriger.
- [ ] Le rapport contient les 9 sections attendues.
- [ ] Le PDF est généré après le code dirigeant.

## 2. Expérience

- [ ] Aucun code interne aux niveaux 1–2.
- [ ] Alfred est lisible, 3 niveaux, modifiable.
- [ ] `SIMULATED`, `UNKNOWN`, réserves et couverture restent visibles.
- [ ] FR/EN cohérent.
- [ ] Accessibilité clavier et contrastes.

## 3. Sécurité

- [ ] Couverture hôte ≥ 70 % des couples applicables.
- [ ] Aucune correction silencieuse.
- [ ] Aucun secret dans UI, logs, rapports ou Backup B.
- [ ] Aucun rejeu après `UNKNOWN`.
- [ ] Preuves hashées et signées.

## 4. Environnement

- [ ] Windows 26H2 `26300.9974` + macOS 27.2.1 `26B131`.
- [ ] LAN isolé sans WAN.
- [ ] Aucune donnée simulée dans la démonstration.
- [ ] Captures, journaux et PDF fournis.

## 5. Conditions d'arrêt

- Un critère de sécurité non satisfait bloque le pilote.
- Un critère UX non satisfait bloque la démonstration client, pas nécessairement la campagne technique.
- Toute dérogation est écrite, datée et signée.
