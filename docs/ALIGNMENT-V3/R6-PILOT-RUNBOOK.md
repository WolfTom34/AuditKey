# R6 — Runbook du pilote 3 postes

Statut : **préparé, non exécuté**. R6 dépend de C1, du deuxième Mac, de Windows
`26300.9974`, des certificats, du LAN isolé et de la validation d'accessibilité.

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

## 1. Prérequis

- C1 terminé sur `7e3170d`.
- Build V3 avec R1a/R2/R3/R4/R5 et les correctifs i18n/accessibilité.
- 3 postes réels, Clé A, code auditeur, H26 par poste.
- macOS 27.2.1 `26B131` + Windows 26H2 `26300.9974`.
- LAN isolé, aucun WAN.
- Données de commande réelles chiffrées (`commande.age`), pas de format clair/TEST.
- Preuve d'accessibilité manuelle : `ACCESSIBILITY-MANUAL-R6.md`.

## 2. J-1 — préparation

1. Vérifier la topologie et l'absence de route par défaut.
2. Vérifier les 3 identités : `asset_id`, hostname, identifiant matériel.
3. Préparer une Clé A par poste ; vérifier l'espace et l'intégrité.
4. Imprimer/ouvrir la checklist `PILOT-PREP-CHECKLIST.md`.
5. Désigner l'opérateur, le témoin et le propriétaire des preuves.
6. Vérifier que le secret de remise et les codes ne sont jamais affichés hors `SECRET_UI`.

## 3. Jour J — séquence

1. Démarrer la mission, déverrouiller et vérifier la commande chiffrée (`VERIFIED`).
2. Déclarer 3 pièces et 3 postes.
3. Auditer P1 : baseline, 8 modules, décisions, EC si pertinent.
4. Retirer la Clé A, passer à P2, puis P3.
5. Rapprocher le parc et vérifier les écarts.
6. Préparer et prévisualiser le rapport 9 sections.
7. Validation dirigeant, PDF, publication vérifiée.
8. Remise séparée du secret, Backup B, clôture.
9. Capturer les preuves après chaque étape, jamais après coup.

## 4. Preuves

```text
reports/v1/pilot/
  environment.json
  p1-captures/ p2-captures/ p3-captures/
  p1-report.pdf p2-report.pdf p3-report.pdf
  report-9-sections.pdf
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

**Go** si : C1 vert, 3 postes disponibles, `commande.age` + `order-identity.age` réels,
certificats valides, LAN isolé opérationnel, opérateurs désignés, accessibilité validée.

**No-Go** si : un prérequis manque ou un critère d'arrêt est déclenché.
