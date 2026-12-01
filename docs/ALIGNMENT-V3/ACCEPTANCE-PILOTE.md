# Acceptance du pilote P1

Statut : **validé le 1er décembre 2026**. Aucune exécution avant C1 + R6.

## 1. Parcours

- [ ] Une mission couvre au moins 3 postes.
- [ ] Chaque poste est `Complet` ou `À terminer`, avec justification.
- [ ] En V1, `O05` restant `POLICY_UNRESOLVED`, le statut affiché est `À terminer` avec la réserve correspondante ; `Complet` n'est jamais revendiqué sans arbitrage.
- [ ] La clé passe de poste en poste sans secret persistant ni rejeu.
- [ ] Le parc est déclaré par pièces, avec carte et états.
- [ ] Chaque constat propose Corriger / Plus tard / Ne pas corriger.
- [ ] Le rapport contient les 9 sections figées dans `R5-REPORT.md`.
- [ ] Les décisions `Corriger` / `Plus tard` / `Ne pas corriger` sont tracées ; `Ne pas corriger` porte une réserve signée.
- [ ] Le PDF est généré après le code dirigeant.

## 2. Expérience

- [ ] Aucun code interne aux niveaux 1–2.
- [ ] Alfred est lisible, 3 niveaux, modifiable.
- [ ] `SIMULATED`, `UNKNOWN`, réserves et couverture restent visibles.
- [ ] FR/EN cohérent.
- [ ] Accessibilité clavier et contrastes.
- [ ] VoiceOver macOS et NVDA Windows sur le parcours pilote.
- [ ] Zoom 200 % et 400 % sans perte de contenu.

## 3. Sécurité

- [ ] Couverture hôte ≥ 70 % des couples applicables.
- [ ] Aucune correction silencieuse.
- [ ] Aucun secret dans UI, logs, rapports ou Backup B.
- [ ] Aucun rejeu après `UNKNOWN`.
- [ ] Preuves hashées et signées.
- [ ] Aucune donnée de commande simulée : le fichier signé doit être réel pour la démonstration.

## 4. Environnement

- [ ] Windows 26H2 `26300.9974` + macOS 27.2.1 `26B131`.
- [ ] Profil C sur `7e3170d` ; profil pilote sur le build V3, avec régression ciblée sur le delta.
- [ ] LAN isolé sans WAN.
- [ ] Aucune donnée simulée dans la démonstration.
- [ ] Captures, journaux et PDF fournis.

## 5. Conditions d'arrêt

- Un critère de sécurité non satisfait bloque le pilote.
- Un critère UX non satisfait bloque la démonstration client, pas nécessairement la campagne technique.
- Toute dérogation est écrite, datée et signée.
