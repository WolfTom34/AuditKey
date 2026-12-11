# Matrice de conformité R1b — maquette V24.6.5

Statut : **référence d'intégration**, 10 décembre 2026.
Références : `R1B-PLAN.md`, `DECISIONS-D20-D28.md`.

> **Vague 1 livrée le 10 décembre 2026** : `commande`, `missions` (lecture seule) et `expired`
> derrière le flag `?ui=v2465`. Les écrans `activation`, `entreprise`, `auditeur` et `login`
> restent en vague 2 ; les autres vagues suivent.
>
> **Vague 2 livrée le 10 décembre 2026** : `activation`, `entreprise`, `auditeur`, `login`,
> profil `CompanyProfile` V2 et ouverture d'une mission depuis `missions`. D03 reste dans le
> cockpit classique jusqu'à la vague 3.
>
> **Vague 3 livrée le 10 décembre 2026** : `declaration`, `scan`, `carte` et `securite`, avec
> D03, import TOML, parc, plan réseau, R20 séparé et voie poste seul.
>
> **Vague 4 livrée le 10 décembre 2026** : `postes`, `poste` et `remediation`, avec baseline
> P1, 8 modules, décisions et EC en 4 étapes.
>
> **Vague 5 livrée le 10 décembre 2026** : `cloture` et `rapport`, avec gates, validation
> dirigeant, livrables, secret 60 s, Backup B, 9 sections et lecteur U11.
>
> **Vague 6 livrée le 10 décembre 2026** : `suivi` et `nouvelAudit`, date du prochain audit
> dans le registre v3 et lien `previous_audit_id`. Rescan/exclusions à brancher en 6.1.
>
> **Vague 6.1 livrée le 10 décembre 2026** : rescan comparatif et exclusions héritées avec
> revue `keep`/`lift` dans la carte.
>
> **Vague 7 — base (10 décembre 2026)** : principaux libellés FR/EN, focus titre, lien
> d'évitement et test no-demo. La validation R6-B reste à compléter.
>
> **Vague 7 — i18n étendue (10 décembre 2026)** : placeholders, modules, notices et motifs
> dynamiques traduits ; audit manuel et plateformes à faire.

Légende :

- `DIRECT` : portage visuel/UX sans changement de contrat.
- `ADAPTÉ` : même écran, mécanisme AAK conservé (SECRET_UI, EC 4 étapes, U11, B1).
- `BACKEND_REQUIS` : donnée ou commande absente de la projection/Rust.
- `DIFFÉRÉ` : cible finale mais jalon ultérieur (aucun écran métier n'est différé ici).
- `REFUSÉ_JUSTIFIÉ` : élément de démo ou incompatible avec un invariant.

---

## 1. Les 16 écrans métier

| # | Écran maquette | Ancre actuelle | Statut | Dépendance | Justification / adaptation |
|---|---|---|---|---|---|
| 1 | `commande` | récap B1 | `ADAPTÉ` | order V2 | A27 remplacé par B1 V2 ; pas d'import JSON non signé |
| 2 | `activation` | Stage 3 + D05 | `ADAPTÉ` | licence | consentement + Envelope + démarrage licence |
| 3 | `entreprise` | D01 seul | `BACKEND_REQUIS` | order V2 `company` | 15 champs, SIRET, activité, ressenti |
| 4 | `auditeur` | D02/D04/D06 | `ADAPTÉ` | `SECRET_UI` | nom/mode ; aucun code affiché |
| 5 | `login` | D07 | `ADAPTÉ` | 72 h | authentification réelle, pas de code démo |
| 6 | `declaration` | D03 + parc | `ADAPTÉ` | — | déclaration + import cibles |
| 7 | `scan` | phase réseau | `ADAPTÉ` | — | découverte, R20 séparé |
| 8 | `carte` | R3 parc | `ADAPTÉ` | room layout | coordonnées/étage/tone à exposer |
| 9 | `securite` | R01–R24 | `ADAPTÉ` | — | scan sécurité en lecture seule |
| 10 | `postes` | host sessions | `DIRECT` | — | liste/états |
| 11 | `poste` | R4 modules | `ADAPTÉ` | checkpoints | 8 modules, décisions, EC |
| 12 | `remediation` | EC18 | `ADAPTÉ` | EC 4 étapes | cartes → proposer/approuver/exécuter/vérifier |
| 13 | `cloture` | closure | `ADAPTÉ` | licence/séquence | prochaine date 1–3 mois |
| 14 | `rapport` | U11 | `ADAPTÉ` | U11 | 9 sections + annexe interne |
| 15 | `suivi` | absent | `BACKEND_REQUIS` | licence/registre | audits, licence, prochain audit |
| 16 | `nouvelAudit` | absent | `BACKEND_REQUIS` | registre v3/rescan | séquence, exclusions keep/lift |

---

## 2. Écrans shell

| Écran | Statut | Dépendance | Justification |
|---|---|---|---|
| `missions` | `BACKEND_REQUIS` | registre | la maquette n'en a pas ; multi-mission réel |
| `expired` | `ADAPTÉ` | licence | état de licence, pas un 17e écran métier |
| `welcome` | `DIRECT` | — | accueil |
| `provisioning` | `REFUSÉ_JUSTIFIÉ` | — | A27 remplacé par B1 V2 ; pas d'import non signé |

---

## 3. Design system et composants

| Élément | Statut | Justification |
|---|---|---|
| Tokens, couleurs, typographie, dark mode | `DIRECT` | à namespacer `.aak-v2465` |
| Boutons, cartes, chips, tableaux, modales, formulaires | `DIRECT` | composants réutilisables |
| Rail, topbar, Alfred, journal | `ADAPTÉ` | rail guidé, Alfred statique, journal sans secret |
| `h()` / `patch()` | `DIRECT` | remplace les `innerHTML` |
| CSS d'impression | `ADAPTÉ` | aperçu U11, pas de livrable clair |
| Polices locales | `DIRECT` | CSP inchangée |

---

## 4. Éléments refusés et justification

| Élément maquette | Statut | Justification |
|---|---|---|
| Codes saisis dans la page | `REFUSÉ_JUSTIFIÉ` | invariant `SECRET_UI` ; l'écran ouvre la fenêtre isolée |
| `Snapshot.auditor.code` | `REFUSÉ_JUSTIFIÉ` | secret dans la projection |
| Login « tout code de 4 caractères » | `REFUSÉ_JUSTIFIÉ` | fausse authentification ; D07 réel |
| `applyAction` en un clic | `REFUSÉ_JUSTIFIÉ` | contourne pré-état/approbation/rollback |
| Rapport 10 sections + `window.print()` | `ADAPTÉ` | 9 sections + annexe interne U11 |
| `report-pdf.ts`, `file-saver.ts` | `REFUSÉ_JUSTIFIÉ` | PDF clair et téléchargement navigateur |
| `demoHints`, `demo`, `sampleFile` | `REFUSÉ_JUSTIFIÉ` | artefacts de démonstration |
| `simulated-engine` | `REFUSÉ_JUSTIFIÉ` | doublure de démo, jamais en PRODUCTION |
| Import A27 non signé | `REFUSÉ_JUSTIFIÉ` | remplacé par B1 V2 |
| Licence/score mockup sans politique | `ADAPTÉ` | D21, valeurs calculées par le moteur |

---

## 5. Invariants préservés

| Invariant | Écran(s) concerné(s) | Preuve attendue |
|---|---|---|
| `SECRET_UI` | auditeur, login, rapport, commande | aucun code dans DOM/Snapshot/logs |
| EC 4 étapes | remediation | proposition, approbation, exécution, relecture/rollback |
| U11 | rapport | 9 sections, paquets chiffrés, readback, lecteur isolé |
| B1 V2 | commande, activation, entreprise | `commande.age` + `order-identity.age`, bloc `company` |
| Licence | activation, suivi, expired | `K_time`, 365+15, gates |
| Suivi | suivi, nouvel audit | registre v3, séquence, rescan |
| FR/EN | tous | catalogues complets |
| A11y | tous | focus, clavier, contrastes, zoom |

---

## 6. Dépendances backend — état

- `entreprise` : **fait** — `CompanyProfile` V2 en lecture seule.
- `carte` : **partiel assumé** — pièces, postes, actions et rescan ; les coordonnées,
  l'étage, le ton et le nombre d'alertes par pièce ne sont pas exposés et sont affichés
  `UNAVAILABLE`, jamais inventés.
- `poste` : **fait** — checkpoints des 8 modules, baseline et décisions.
- `remediation` : **partiel assumé** — EC en 4 étapes ; l'historique détaillé des actions est
  affiché `UNAVAILABLE` tant que le backend ne l'expose pas.
- `suivi` : **fait** — licence, audits, prochain audit.
- `nouvelAudit` : **fait** — séquence, rescan et exclusions `keep`/`lift`.
- `missions` : **fait** — liste, archivage et purge branchés avec confirmation et code
  dirigeant pour la purge.

Ces écarts doivent être arbitrés avant R6-B. Toute donnée absente doit produire un état
explicite `UNAVAILABLE`/`POLICY_UNRESOLVED`, jamais une valeur inventée.
