# R3 — Parc, pièces et carte

Statut : **blueprint à valider**. Aucun code Rust avant `/r-ctx` → `/r-design` →
`/r-plan` validé.

## 1. Problème

Le pilote doit déclarer le parc **par pièce**, distinguer ce qui est déclaré, observé,
confirmé ou à qualifier, puis retrouver ces éléments dans une carte. Aujourd'hui, le
réseau produit des cibles (`TargetEntry`/`R19`) mais aucun modèle de pièce ni de carte.

## 2. Modèle proposé

```text
Room
  id, name, order, created_at_utc_s

ParcDevice
  id, room_id, label
  asset_id?            // poste inclus, si confirmé
  ipv4?, mac?, serial?
  source: DECLARED | OBSERVED | CONFIRMED
  state: DECLARED | OBSERVED | CONFIRMED | TO_IDENTIFY | TO_QUALIFY | EXCLUDED
  observed_at_utc_s?
  exclusion_reason?
```

- Une pièce contient 0..N appareils.
- Un appareil observé n'entre jamais automatiquement dans le périmètre.
- Un appareil confirmé peut être relié à un `asset_id` et devenir un poste R2.

## 3. Rapprochement

- Auto-rattachement uniquement si **hostname + identifiant matériel** concordent,
  candidat unique, aucune contradiction.
- MAC = interface réseau, pas le PC entier ; MAC aléatoire ou absente ⇒ confirmation
  humaine ou numéro de série.
- Un écart déclaré/observé est visible, jamais corrigé silencieusement.
- Toute exclusion est motivée et reportée au rapport.

## 4. UI

- Carte des pièces avec appareils et états.
- Panneau latéral : détails, confirmer, renommer, déplacer, exclure.
- Glisser-déposer d'un appareil entre pièces.
- Filtres : déclaré, observé, confirmé, à identifier, à qualifier, exclu.
- Aucun code interne aux niveaux 1–2.

## 5. Persistance

- Snapshot v6 : `rooms[]`, `devices[]`, bornes 64 pièces / 256 appareils.
- Migration v5→v6 : parc vide, aucune invention.
- Purge et Backup B incluent ces données ; aucune donnée personnelle au-delà du nom
  d'usage et des identifiants techniques.
- Le réseau (`TargetList`, `R19`) reste la source des observations ; le parc est la
  couche de présentation et de confirmation.

## 6. Phases

| Phase | Contenu | Tests |
|---|---|---|
| **R3-1** | Modèle `Room`/`ParcDevice`, états, bornes, erreurs | `cargo test -p aak-core parc_` |
| **R3-2** | Snapshot v6, API/projection, migration | `cargo test -p aak-tauri snapshot_v6` |
| **R3-3** | UI carte, pièces, panneau, glisser-déposer | `npm --prefix src-ui test` |
| **R3-4** | Rapprochement MAC/nom/série, écarts, tests 3 pièces | `cargo test -p aak-tauri parc_` |

## 7. Hors périmètre

- Scan réseau réel (déjà R4/PR4).
- Inclusion automatique d'un appareil.
- Audit distant d'un poste.
- Carte 3D ou réseau physique détaillé.
- R5 rapport (séparé).

## 8. Gate

`/r-ctx` doit figer le contexte métier, puis `/r-design` le modèle DOD et `/r-plan`
les phases. Aucun `.rs` de production avant `docs/PLAN-R3.md` validé.
