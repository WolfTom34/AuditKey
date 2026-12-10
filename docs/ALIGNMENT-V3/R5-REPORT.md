# R5 — Rapport final en 9 sections

Statut : **structure figée le 1er décembre 2026** (D12). Aucun code avant R2–R4 et B1.

> **D26 (10 décembre 2026)** : les 9 sections restent la structure publique. Le journal de
> session de la maquette V24.6.5 devient une **annexe interne U11**, jamais incluse dans le
> paquet shareable ni dans un PDF clair.

## 1. Les 9 sections

| # | Section | Contenu | Sources |
|---|---|---|---|
| 1 | **Synthèse et écart de perception** | Ressenti D01, résultat de l’audit, indicateur, message clé | D01, `ReportCandidate` |
| 2 | **Identité, périmètre et méthode** | Entreprise, sites, périmètre, dates, règles versionnées, méthode | B1 V2, D03, ruleset |
| 3 | **Couverture et complétude** | Couverture hôte/réseau, seuil, statut des postes, réserves | `hostCoverage`, R2 |
| 4 | **Parc réseau et cartographie** | Déclaré/observé/confirmé, écarts, exclusions, incertitudes | R3, R19 |
| 5 | **Postes audités** | Liste, statut, baseline, modules, EC vérifiées | R2, R4 |
| 6 | **Constats et priorités** | Constats par priorité, preuves, menaces, limites | `ReportCandidate` |
| 7 | **Décisions et plan d’action** | `Corriger` / `Plus tard` / `Ne pas corriger`, responsables, échéances | R4 |
| 8 | **Réserves, limites et points ouverts** | `POLICY_UNRESOLVED`, H23, hors périmètre, données manquantes | R2, R4, modèle |
| 9 | **Preuves, journal et validation** | Hashes, journal, exports, validation dirigeant, signature/ancre | export, T1.1 |

## 2. `ReportPresentation`

Structure de présentation, distincte du `ReportCandidate` de sécurité :

```text
ReportPresentation
  audit_id
  generated_at_utc_s
  company: OrderIdentity | Absent
  scope: ScopePresentation
  coverage: CoveragePresentation
  hosts: [HostPresentation]
  findings: [FindingPresentation]
  decisions: [DecisionPresentation]
  reserves: [ReservePresentation]
  evidence: EvidenceIndex
  validation: DirectorValidation
```

- Le `ReportCandidate` reste la source déterministe des constats, priorités, actions et
  réserves de sécurité.
- `ReportPresentation` ajoute l’identité entreprise, le parc, les postes et la narrativité.
- L’identité entreprise provient d’O2 ; si le fichier est absent, la section 2 affiche
  « identité non disponible » et le rapport porte une réserve, sans invention.
- Le digest et le statut du fichier de commande sont inclus dans la section 9.

## 3. Version interne et version partageable

| Élément | Interne | Partageable |
|---|---|---|
| Identité entreprise | Oui | Oui |
| Constats, priorités, décisions | Oui | Oui |
| Réserves et limites | Oui | Oui |
| Références de preuves et hashes | Complètes | Sélectionnées |
| Chemins internes, journaux techniques | Oui | Non |
| Secrets, codes, credentials | Jamais | Jamais |
| Noms des acteurs | Oui | Selon politique |
| Digest du fichier de commande | Oui | Oui |

La version partageable est **dérivée** de la version interne ; elle n’est jamais mutée après
signature. Les deux versions sont signées et ancrées.

## 4. Cycle de production

1. Préparation du brouillon.
2. Aperçu exact avant export.
3. Validation finale par le dirigeant avec son code.
4. Génération PDF/JSON.
5. Publication vérifiée par relecture (`PUBLISHED_VERIFIED`).
6. Remise séparée du secret, puis Backup B.

Le PDF n’est généré qu’après validation du dirigeant. Le rapport ne contient aucun secret,
aucun code, aucun hash OS brut.

## 5. Tests

- Les 9 sections sont présentes dans l’ordre.
- L’identité entreprise est absente si O2 est absent, avec réserve.
- Les constats et décisions sont conformes au `ReportCandidate`.
- Les réserves `Plus tard` / `Ne pas corriger` sont visibles.
- La version partageable ne contient ni chemin interne ni secret.
- Le PDF est statique et sans JavaScript.
- La validation dirigeant précède la génération.
- Les hashes et le digest de commande sont présents.
