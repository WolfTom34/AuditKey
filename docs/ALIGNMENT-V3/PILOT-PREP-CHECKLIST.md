# Checklist de préparation pilote (C/F/E)

Statut : préparation. Exécution après C1 et disponibilité matérielle.

## C — R6

- [ ] LAN isolé sans WAN, plan d'adressage et VLAN R20 documentés.
- [ ] 3 postes réels identifiés (nom, asset_id, hostname, identifiant matériel).
- [ ] Clé A préparée pour chaque poste, H26 déclaré.
- [ ] Données de commande réelles signées, pas de données TEST.
- [ ] Scénario 3 postes : inclusion → baseline → bilan → décisions → retrait clé.
- [ ] Captures UI, journaux sans secret, PDF 9 sections, hashes.
- [ ] Réserves O05 et identité physique documentées.

## F — Polissage

- [ ] Bilan du poste : poste actif sélectionné correctement.
- [ ] Parc : conflits IP/MAC affichés en `TO_QUALIFY`.
- [ ] Rapport : aperçu avant export et version partageable expurgée.
- [ ] Décisions : pas de doublon après re-clic.

## E — Accessibilité manuelle

- [ ] VoiceOver macOS : rail, activation, TUI, carte, rapport.
- [ ] NVDA Windows : même parcours.
- [ ] Navigation clavier seule, focus visible, aucune trappe.
- [ ] Zoom 200 % et 400 %, pas de scroll horizontal.
- [ ] Contrastes WCAG AA sur badges, textes secondaires et états désactivés.

## Conditions d'arrêt

- Secret dans un journal, rapport, PDF ou Backup B.
- Couverture hôte < 70 %.
- Donnée de commande simulée en démonstration.
- Identité poste non concordante en PRODUCTION.
