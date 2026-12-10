# R6 — Runbook du pilote 3 postes

Statut : **re-basé D20, non exécuté**. R6 couvre désormais les **16 écrans**, la **5e phase**
et la **licence 365 j**, en plus de C1, du deuxième Mac, de Windows `26300.9974`, des
certificats, du LAN isolé et de l'accessibilité.

## 0. Préflight obligatoire

```bash
./scripts/r6-preflight.sh
```

Le préflight vérifie le worktree, le build macOS, les preuves C1, la commande B1 chiffrée
(`commande.age` + `order-identity.age`, sans clé Alliance) et liste les confirmations
manuelles. Il écrit
`reports/generated/r6-preflight/r6-readiness.json`.

R6 ne démarre que si :

- C1 est terminé sur le build gelé ;
- le préflight ne contient aucun `BLOCKED` ;
- les `MANUAL` sont confirmés et datés dans le journal de campagne.

### Dernier préflight — 10 décembre 2026

`r6-preflight=BLOCKED` sur `fce9ffd` (`feature/alignement-v3`).

- **PASS** : macOS 27.2.1 (`26B131`), `Mac15,6`, worktree propre.
- **BLOCKED** : `inputs/acceptance/macos-27.2.1.json`, `windows-26h2.json`,
  `certificates.json` et `signature-proof.json` sont absents.
- **MANUAL** : commande B1 chiffrée, O2 legacy, LAN isolé, 3 postes, données de commande,
  accessibilité et opérateurs.
- Rapport : `reports/generated/r6-preflight/r6-readiness.json`.

Les quatre fichiers C1 ne doivent être créés qu'après acceptance réelle sur les machines de
référence ; aucun gabarit local ne doit être placé dans `inputs/acceptance/`.

## 1. Prérequis

- C1 terminé sur `7e3170d`.
- Build V3 avec **V24.6.5**, 16 écrans, 5e phase et licence 365 j.
- Nouvelle UI accessible par `?ui=v2465` ; le cockpit historique reste le défaut jusqu'à la
  validation R6-B.
- Politique D21 validée et implémentée (`RISK-POLICY-D21.md`).
- Commande réelle `AAK-ORDER-V2` avec bloc `company`, `commande.age` +
  `order-identity.age`, pas de format clair/TEST.
- 3 postes réels, Clé A, code auditeur, H26 par poste.
- macOS 27.2.1 `26B131` + Windows 26H2 `26300.9974`.
- LAN isolé, aucun WAN.
- Preuve d'accessibilité manuelle : `ACCESSIBILITY-MANUAL-R6.md`.

## 2. J-1 — préparation

1. Vérifier la topologie et l'absence de route par défaut.
2. Vérifier les 3 identités : `asset_id`, hostname, identifiant matériel.
3. Préparer une Clé A par poste ; vérifier l'espace et l'intégrité.
4. Imprimer/ouvrir la checklist `PILOT-PREP-CHECKLIST.md`.
5. Désigner l'opérateur, le témoin et le propriétaire des preuves.
6. Vérifier que le secret de remise et les codes ne sont jamais affichés hors `SECRET_UI`.

## 3. Jour J — séquence

1. Démarrer la mission, déverrouiller et vérifier la commande V2 chiffrée (`VERIFIED`).
2. Vérifier la licence : démarrage à l’activation, 365 j + 15 j, source `K_time`.
3. Déclarer 3 pièces et 3 postes.
4. Auditer P1 : baseline, 8 modules, décisions, EC si pertinent.
5. Retirer la Clé A, passer à P2, puis P3.
6. Rapprocher le parc et vérifier les écarts.
7. Préparer et prévisualiser le rapport **9 sections + annexe interne**.
8. Validation dirigeant, publication U11 vérifiée par relecture, remise séparée du secret,
   Backup B, clôture.
9. Vérifier la 5e phase : suivi, licence, prochain audit planifié au plus tard à 3 mois.
10. Créer un nouvel audit de démonstration : séquence suivante, rescan, exclusions
    `keep`/`lift`.
11. Capturer les preuves après chaque étape, jamais après coup.

## 4. Preuves

```text
reports/v1/pilot/
  environment.json
  p1-captures/ p2-captures/ p3-captures/
  report.internal.aakp report.shareable.aakp
  report.readback.json report.readback.sig.json
  report-9-sections-preview.json
  license.json
  followup.json
  coverage.json
  decisions.json
  evidence-hashes.json
  accessibility/
```

- hashes via `scripts/hash-acceptance-evidence.sh` ;
- captures sans secret ;
- couverture hôte globale ≥ 70 % ;
- réserves O05 visibles ;
- sign-off produit + sécurité.

## 5. Conditions d'arrêt

- secret dans un journal, rapport, PDF ou Backup B ;
- couverture < 70 % ;
- identité poste non concordante en PRODUCTION ;
- donnée de commande simulée ;
- rejeu après `UNKNOWN` ;
- action clavier impossible ou trappe de focus sur un écran du parcours.

## 6. Go / No-Go

**Go** si : C1 vert, 3 postes disponibles, commande **V2** réelle avec bloc `company`,
licence `ACTIVE`, politique D21 validée, 16 écrans + 5e phase disponibles, certificats
valides, LAN isolé opérationnel, opérateurs désignés, accessibilité validée.

**No-Go** si : un prérequis manque, la politique D21 n’est pas validée, la licence est
absente/expirée, ou un critère d’arrêt est déclenché.

Les trois gates sont obligatoires : **R6-A technique**, **R6-B UX/produit**, **R6-C
sécurité**. Un Go technique ne compense jamais un No-Go UX ou sécurité.
