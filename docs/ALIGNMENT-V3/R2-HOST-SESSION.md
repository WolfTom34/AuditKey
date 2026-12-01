# R2 — `HostSession` et audit multi-postes

Statut : **blueprint validé le 1er décembre 2026** (D11). Aucun code Rust avant
`/r-ctx` → `/r-design` → `/r-plan` et validation du plan.

## 1. Objectif

Auditer plusieurs postes dans une même mission, un seul à la fois, sans rejeu, sans
contamination croisée et sans perdre la baseline d’un poste déjà clôturé.

## 2. États

```text
INCLUS
  → BASELINE_OUVERTE
  → BASELINE_CLÔTURÉE
  → MODULES / DÉCISIONS
  → À_TERMINER | COMPLET
```

| État | Sens |
|---|---|
| `INCLUS` | Poste dans le périmètre, aucune collecte commencée |
| `BASELINE_OUVERTE` | Collecte H01–H26 en cours ; un seul poste dans cet état |
| `BASELINE_CLÔTURÉE` | Baseline persistée et immuable |
| `MODULES / DÉCISIONS` | Les 8 modules sont revus, les décisions sont enregistrées |
| `À_TERMINER` | Statut par défaut tant que `O05` est `POLICY_UNRESOLVED` |
| `COMPLET` | Uniquement si `O05` est arbitré et que le profil est satisfait |

## 3. Transitions

| Transition | Autorité | Gardes |
|---|---|---|
| Inclure un poste | Auditeur | Identité confirmée ; hostname + identifiant matériel concordants, candidat unique, aucune contradiction ; sinon confirmation humaine |
| Ouvrir la baseline | Auditeur | Aucun autre poste en `BASELINE_OUVERTE` ; clé présente ; espace Clé A suffisant |
| Clôturer la baseline | Auditeur | 26 contrôles traités ou explicitement indisponibles ; 8 modules avec disposition ; aucune écriture `UNKNOWN` |
| Enregistrer une décision | Auditeur ou dirigeant | Baseline clôturée ; constat rattaché ; justification si `Ne pas corriger` |
| Terminer le poste | Auditeur | Modules revus ; décisions tracées ; statut calculé |
| Reprendre | Auditeur | Même poste, même état ; aucun rejeu de collecte ou de secret |

## 4. Gardes

- Un seul `BASELINE_OUVERTE` à la fois.
- `BASELINE_CLÔTURÉE` est immuable : aucun rejeu, aucune réécriture.
- Aucune correction avant baseline clôturée.
- Retrait de clé : arrêt sûr, secrets masqués, reprise sur le même poste.
- `UNKNOWN` bloque toute mutation dépendante jusqu’à réconciliation.
- Couverture réseau séparée, jamais compensatoire.
- Aucune donnée d’un poste ne peut alimenter un autre poste.

## 5. Persistance et migration

- Un `HostSessionRecord` par poste : `asset_id`, slot, état, digest baseline, dispositions
  modules, décisions, EC vérifiées, preuves, déclaration H26.
- Migration du mono-poste actuel : le poste existant devient le slot 0 avec son état
  `BASELINE_CLÔTURÉE` ou `MODULES / DÉCISIONS` ; la couverture est préservée.
- Le snapshot de mission passe à la version suivante ; migration testée avec deux points de
  crash.
- Backup B et purge incluent les enregistrements de postes ; la purge ne touche jamais `B`.
- La couverture globale agrège les postes inclus ; H23 reste hors dénominateur.

## 6. Couverture

```text
couverture_hôte = Σ couples couverts / Σ couples applicables
```

- Refus, échecs, inconnus et collecteurs absents restent au dénominateur.
- Un constat défavorable suffisamment prouvé compte comme couvert, pas conforme.
- Le réseau est calculé séparément.
- Le seuil 70 % est évalué globalement, jamais poste par poste.

## 7. UI

- Liste des postes : nom, état, statut, justification.
- Poste actif unique, avec « Auditer ce poste » ou « Reprendre ».
- Passage de clé expliqué avant chaque poste.
- `À terminer — profil de complétude non arbitré` tant que `O05` reste ouvert.
- Aucun `Complet` affiché sans arbitrage.
- Les décisions et réserves sont visibles par poste.

## 8. Tests

- 3 postes, un seul actif.
- Refus d’une deuxième baseline ouverte.
- Retrait de clé entre deux postes, reprise sans rejeu.
- Baseline clôturée immuable.
- Migration mono → multi, deux crash points.
- Agrégation de couverture, H23 exclu.
- Absence de contamination croisée.
- Rapport avec 3 postes et réserves `O05`.

## 9. Gate Rust

Ce blueprint est l’entrée de `/r-ctx`. La séquence obligatoire reste :

```text
/r-ctx → /r-design → /r-plan (Validated) → /r-impl → rust-verify
```

Aucun `.rs` de production ne doit être écrit avant le plan validé.
