# R1b — Plan d'intégration de la maquette V24.6.5

Statut : **plan directeur**, 10 décembre 2026.
Références : `DECISIONS-D20-D28.md`, `R1B-CONFORMITY-MATRIX.md`, `ORDER-V2-CONTRACT.md`,
`LICENSE-AND-FOLLOWUP.md`, `RISK-POLICY-D21.md`.

---

## 1. Principe

Intégration par **strangler**, pas par portage big-bang.

- La maquette fournit le shell, les écrans, le design et les interactions.
- Le moteur, les invariants et les données restent ceux d'AAK.
- Un adaptateur `CockpitEngineAdapter` traduit `UiProjectionDto` → `Snapshot` et
  `Command` → `UiEventDto`.
- L'ancien cockpit reste vivant derrière un flag jusqu'à la parité de chaque phase.

---

## 2. Architecture cible

```text
Shell V24.6.5 (rail, topbar, Alfred, journal, 16 écrans + missions + expired)
        ↓
CockpitEngineAdapter
  Snapshot ← UiProjectionDto (mapping seul)
  Command  → UiEventDto (allowlist)
  Secrets  → SECRET_UI / promptSecret
        ↓
CockpitBridge / Tauri IPC
        ↓
Rust : projection, orchestrator, snapshot v13, order V2,
       license, registry v3, EC, U11, policy/gates
```

### Matrice d'autorité

| Donnée | Autorité | Adaptateur |
|---|---|---|
| Identité entreprise | commande V2 déchiffrée, liée au snapshot | afficher |
| Statut/digest commande | fichiers B1 + snapshot | afficher |
| Licence | `aak/license.*` protégé `K_time`/`K_mac` | afficher |
| Séquence d'audits | registre de missions v3 | afficher |
| Constats/actions/EC | moteur de règles + snapshot | mapper les libellés |
| Gates d'écran | Rust | désactiver + motif |
| Risque/score/points | moteur de règles D21 | afficher |
| Codes/secrets | `SECRET_UI` | jamais |

Règles :

1. Aucun verdict, priorité, risque, score, gate ou autorisation calculé dans l'adaptateur.
2. Donnée manquante → `UNAVAILABLE` ou `POLICY_UNRESOLVED`, jamais une valeur favorable.
3. Chaque commande non mappée retourne `NOT_IMPLEMENTED` en PRODUCTION.
4. Le backend revalide toute action ; l'UI n'est qu'ergonomique.
5. Aucun secret dans l'adaptateur.

---

## 3. Découpage

| Lot | Contenu | Dépend de | Effort |
|---|---|---|---|
| **R1b-00** | D20–D28, ADR, matrice, re-base R6 | — | S/M |
| **Contrats** | DTO TS/Rust, order V2, licence, registre v3, gates, policy | R1b-00 | M |
| **Backend B1** | `AAK-ORDER-V2`, validation, liaison clé, migration TEST | Contrats | M |
| **Backend licence** | `aak/license.*`, `K_time`, états, gates | Contrats | M |
| **Backend suivi** | registre v3, séquence, rescan, exclusions | Contrats | L |
| **Backend EC/U11** | cartes → 4 étapes, rapport 9+annexe, lecteur | Contrats | M |
| **Design/shell** | tokens, composants, shell, routeur, i18n, flags | R1b-00 | M |
| **Adapter** | snapshot map, command map, erreurs | Design, contrats | M |
| **Écrans** | 16 + missions + expired, vagues | Adapter, backend | L |
| **R1b-03 / R6** | validation FR/EN, a11y, plateformes, no-demo | Tous | L |

---

## 4. Vagues écrans

| Vague | Écrans | Critère de sortie |
|---|---|---|
| 1 | Shell, `commande`, `missions`, `expired` | preuve adapter + B1 V2 + licence |
| 2 | `entreprise`, `activation`, `auditeur`, `login` | phase Préparer parité + `SECRET_UI` |
| 3 | `declaration`, `scan`, `carte`, `securite` | phase Explorer parité + gates réseau |
| 4 | `postes`, `poste`, `remediation` | phase Auditer + EC 4 étapes |
| 5 | `cloture`, `rapport` | U11 9+annexe + couverture |
| 6 | `suivi`, `nouvelAudit` | licence + séquence + rescan |
| 7 | Validation | FR/EN, a11y, macOS/Windows, no-demo |

Chaque vague a un flag `ui.v2465.<phase>` et un kill switch vers l'ancien cockpit.

> **Vague 1 livrée le 10 décembre 2026** : shell, `commande`, `missions` (liste en lecture
> seule), `expired`, licence et gates dans la projection, B1 V2 branché. Le cockpit
> historique reste le défaut ; bascule par `?ui=v2465` ou `localStorage["aak.ui"]`.
>
> **Vague 2 livrée le 10 décembre 2026** : `CompanyProfile` V2, `activation`, `entreprise`,
> `auditeur`, `login`, ouverture d'une mission depuis `missions`, `SECRET_UI` pour le mot de
> passe de commande, D04 et D07. D03 reste dans le cockpit classique jusqu'à la vague 3.
>
> **Vague 3 livrée le 10 décembre 2026** : `declaration` (D03, import TOML, parc), `scan`
> (plan, observation, cibles, progression), `carte` (pièces/postes, actions) et `securite`
> (constats, couverture, R20 séparé). `app.ts` est découpé en modules `screens/`.
>
> **Vague 4 livrée le 10 décembre 2026** : `postes`, `poste` et `remediation`, avec baseline
> P1, 8 modules, décisions tracées et EC en 4 étapes (proposer, approuver, exécuter/vérifier,
> rollback).
>
> **Vague 5 livrée le 10 décembre 2026** : `cloture` et `rapport`, avec checklist des gates,
> validation dirigeant, livrables, secret 60 s, Backup B, 9 sections publiques et lecteur U11.
> La date du prochain audit sera écrite dans le registre v3 en vague 6.
>
> **Vague 6 livrée le 10 décembre 2026** : `suivi` et `nouvelAudit`, commande
> `set_next_audit_due` dans le registre v3, lien `previous_audit_id` à la création.
>
> **Vague 6.1 livrée le 10 décembre 2026** : `RescanView` compare le parc courant au snapshot
> de l'audit précédent (`nouveau`/`disparu`/`modifie`) et expose les exclusions héritées avec
> revue `keep`/`lift` dans la carte.
>
> **Vague 7 — base (10 décembre 2026)** : principaux libellés FR/EN des 16 écrans, focus sur
> le titre, lien d'évitement et test no-demo. La couverture FR/EN complète, l'audit
> d'accessibilité manuel et les builds macOS/Windows restent à faire avant R6-A/B/C.
>
> **Vague 7 — i18n étendue (10 décembre 2026)** : placeholders, noms de modules, notices et
> motifs dynamiques traduits. L'audit manuel et les plateformes restent à faire.

---

## 5. Règles d'adaptation de la maquette

| Élément maquette | Adaptation |
|---|---|
| Codes dans la page, `Snapshot.auditor.code` | `SECRET_UI`, handles, zéroisation |
| `applyAction` | carte → proposer/approuver/exécuter/vérifier/rollback |
| Rapport 10 sections + print/PDF | 9 sections + annexe interne U11 |
| Import A27 | B1 V2, bloc `company` |
| Rail naviguant | rail visuel, navigation guidée |
| FR seulement | FR/EN |
| Simulated engine, demoHints, demo commands | supprimés du build PRODUCTION |
| FileSaver, report-pdf, print-report | non portés |
| Score/points mockup | politique D21, jamais inventés |
| `suivi`/`nouvelAudit` | cible R6, backend licence/registre |

---

## 6. Sécurité

- `SECRET_UI` obligatoire ; aucun code dans `Snapshot`, DOM, logs, Alfred, rapport, Backup B.
- EC 4 étapes ; aucun `applyAction` en PRODUCTION.
- U11 seul chemin de rapport ; pas de PDF clair.
- Commande V2 chiffrée ; V1 refusée en PRODUCTION.
- Licence protégée `K_time`/`K_mac` ; rollback bloqué.
- Scan de build : pas de `demoHints`, `sampleFile`, `demo`, `applyAction`, `FileSaver`,
  `report-pdf`, `print-report`, `window.print`.
- `cargo tree` sans `test-harness` en release.
- PII entreprise minimisée dans la projection et le rapport.

---

## 7. Tests et acceptance

- **Contrats** : projection → Snapshot, Command → UiEventDto, commande inconnue refusée.
- **Rust** : order V2, SIRET, licence, registre v3, séquence, rescan, rapport 9+annexe.
- **UI** : 16 écrans, gates, FR/EN, focus, zoom, contrastes.
- **Sécurité** : secrets, PII, U11, EC, licence, time rollback.
- **Plateformes** : macOS `26B131`, Windows `26300.9974`, lecteur interne.
- **Manuel** : VoiceOver/NVDA, clavier, 200/400 %.
- Les **142 tests UI** restent la base ; nouvelle suite `v2465` séparée.

### Gates R6

- **R6-A technique** : 3 postes, couverture ≥ 70 %, EC, U11, no replay.
- **R6-B UX/produit** : 16 écrans, licence, suivi, FR/EN, a11y.
- **R6-C sécurité** : commande V2 réelle, aucun artefact démo, aucun secret fuité.

Go seulement si A+B+C passent.

---

## 8. Risques

| Risque | Gravité | Mitigation |
|---|---|---|
| Politique D21 non validée | Critique | `RISK-POLICY-D21.md` à valider avant code |
| Adaptateur devenu second moteur | Critique | matrice d'autorité + revue |
| 16 écrans + licence + suivi avant R6 | Critique | vagues + gates R6-A/B/C |
| Licence mal placée | Élevé | volume-level, `K_time` |
| IDs V2 connus du site | Élevé | liaison côté clé |
| Annexe dans le shareable | Élevé | test de redaction |
| Artefacts démo en production | Élevé | scan de build |
| EC contourné | Élevé | 4 étapes obligatoires |
| PII dans logs/rapport | Élevé | minimisation + revue |
| Rollback de temps | Élevé | ancrage/MAC |
| Double UI pendant strangler | Moyen | flag par phase |
| FR/EN incomplet | Moyen | catalogues typés + CI |
| Contraste/zoom | Moyen | audit tokens |
| Migration registre v2→v3 | Moyen | idempotence + sauvegarde |

---

## 9. Décisions restantes

Aucune décision de plan ouverte pour la V1 :

- D21 est **validée** (poids `5/3/1`, seuil `70 %`, niveaux 1–5, troncature entière) ;
- le libellé et la présence de l’annexe interne sont définis par D26 et `R5-REPORT.md` ;
- le bloc `company` de `commande.age` est implémenté par `ORDER-V2-CONTRACT.md` et couvert
  par les tests de commande V2.

Toute modification passe par un avenant daté.
