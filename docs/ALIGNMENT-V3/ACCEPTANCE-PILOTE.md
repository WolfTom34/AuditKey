# Acceptance du pilote P1

Statut : **re-basé D20 le 10 décembre 2026**. Aucune exécution avant C1 + R6.

> **D20** : le pilote couvre les **16 écrans**, la **5e phase** et la **licence 365 j**.
> La commande est `AAK-ORDER-V2` avec bloc `company`. Le rapport passe par U11, sans PDF
> clair. Les gates R6-A/B/C sont obligatoires.

## 1. Parcours

- [ ] Une mission couvre au moins 3 postes.
- [ ] Chaque poste est `Complet` ou `À terminer`, avec justification.
- [ ] En V1, `O05` restant `POLICY_UNRESOLVED`, le statut affiché est `À terminer` avec la réserve correspondante ; `Complet` n'est jamais revendiqué sans arbitrage.
- [ ] La clé passe de poste en poste sans secret persistant ni rejeu.
- [ ] Le parc est déclaré par pièces, avec carte et états.
- [ ] Chaque constat propose Corriger / Plus tard / Ne pas corriger.
- [ ] Le rapport contient les 9 sections figées dans `R5-REPORT.md` + l’annexe interne.
- [ ] Les décisions `Corriger` / `Plus tard` / `Ne pas corriger` sont tracées ; `Ne pas corriger` porte une réserve signée.
- [ ] Le rapport U11 est généré après validation du dirigeant ; aucun PDF clair.
- [ ] Les 16 écrans et la 5e phase sont accessibles.
- [ ] La nouvelle UI V25 est le défaut ; `?ui=v2465` reste un alias et `?ui=legacy` ramène le cockpit historique.
- [ ] La licence 365 j + 15 j est affichée et respectée.
- [ ] Un nouvel audit est possible après clôture, avec séquence et rescan.
- [ ] Le prochain audit est planifié au plus tard à 3 mois après la clôture.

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
- [ ] Aucune donnée de commande simulée : la commande `AAK-ORDER-V2` réelle, avec bloc
      `company`, doit être utilisée pour la démonstration.

## 4. Environnement

- [ ] Windows 26H2 `26300.9974` + macOS 27.2.1 `26B131`.
- [ ] Profil C sur `7e3170d` ; profil pilote sur le build V3, avec régression ciblée sur le delta.
- [ ] LAN isolé sans WAN.
- [ ] Aucune donnée simulée dans la démonstration.
- [ ] Captures, journaux et paquets U11 fournis ; aucun PDF clair.

## 5. Gates R6-A/B/C

- [ ] **R6-A technique** : 3 postes, couverture ≥ 70 %, EC, U11, aucun rejeu.
- [ ] **R6-B UX/produit** : 16 écrans, 5e phase, licence, FR/EN, accessibilité.
- [ ] **R6-C sécurité** : commande V2 réelle, aucun artefact démo, aucun secret fuité.

## 6. Conditions d'arrêt

- Un critère de sécurité non satisfait bloque le pilote.
- Un critère UX non satisfait bloque la démonstration client, pas nécessairement la campagne technique.
- Toute dérogation est écrite, datée et signée.
