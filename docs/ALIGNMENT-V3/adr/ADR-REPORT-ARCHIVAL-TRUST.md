# ADR-002 — Ouverture d'archive après 168 h

Statut : **Accepté** le 9 décembre 2026.
Décision source : `REPORT-PROTECTION-DESIGN.md` D12 / O-4.

## Contexte

Les signatures d'export portent un horizon de confiance de 168 h (`trust_until`). La
rétention des dossiers est de 12 mois. Avec le comportement historique, Backup B et les
packages de rapport devenaient illisibles après 7 jours, ce qui contredisait la rétention
et rendait une sauvegarde client inutilisable.

## Décision

Séparer intégrité et fraîcheur :

- `TrustMode::Current` conserve le comportement strict pour les nouvelles validations ;
- `TrustMode::Archival` accepte une signature valide dont l'identité est `TRUST_OUTDATED`
  ou `IDENTITY_EXPIRED`, et retourne `trust = ARCHIVAL`, `freshness = OUTDATED` ;
- `time` conserve `TIME_VERIFIED` ou `IDENTITY_EXPIRED` ;
- révocation, compromission, ancre inconnue, rollback de séquence et temps incertain
  restent refusés ;
- l'UI et le CLI ne présentent jamais une archive comme « actuellement valide ».

## Conséquences

- Backup B reste restaurable pendant la rétention de 12 mois avec le seul mot de passe B.
- Les rapports archivés restent lisibles après 168 h.
- La révocation reste opposable : une identité révoquée n'est jamais acceptée en archive.
- Les preuves d'acceptance doivent distinguer `CURRENT`, `ARCHIVAL` et `OUTDATED`.

## Alternatives rejetées

- **Refuser après 168 h** : contredit la rétention de 12 mois.
- **Prolonger silencieusement `trust_until`** : masque la fraîcheur et empêche toute
  distinction entre preuve actuelle et preuve historique.
