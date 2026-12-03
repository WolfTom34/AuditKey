# R6 — Plan de campagne pilote 3 postes

Statut : préparation. Exécution après C1.

## 1. Topologie LAN isolée

```text
Box/Switch isolé — aucun WAN
192.168.50.0/24
  .5   poste auditeur / Mac de campagne
  .10  poste 1 — macOS 27.2.1 26B131
  .11  poste 2 — Windows 11 26H2 26300.9974
  .12  poste 3 — poste réel supplémentaire
  .50  VLAN R20 (LLMNR/NBT-NS/mDNS) — accès contrôlé
```

- DHCP désactivé ou réservations fixes.
- Aucune route par défaut vers Internet.
- Clé A et clé B montées uniquement sur le poste audité.

## 2. Postes

| Poste | Build | Rôle | Preuve attendue |
|---|---|---|---|
| P1 | macOS 27.2.1 `26B131` | Baseline + modules | captures, JSON, PDF |
| P2 | Windows 26H2 `26300.9974` | Baseline + modules | captures, JSON, PDF |
| P3 | build de référence | Baseline + modules | captures, JSON, PDF |

Chaque poste reçoit un `asset_id`, un hostname et un identifiant matériel concordants.
`H26` est déclaré par poste. Un seul poste actif à la fois.

## 3. Données

- commande réelle signée Alliance, sans donnée TEST ;
- entreprise, dirigeant, contrat, documents réels ;
- périmètre D03 avec 3 pièces minimum ;
- aucun secret, code ou hash OS dans les rapports.

## 4. Déroulé

1. C1 terminé sur le build gelé.
2. Préparer la mission et vérifier la commande (`VERIFIED`).
3. Déclarer 3 pièces et 3 postes.
4. Auditer P1, retirer la clé, passer à P2, puis P3.
5. Enregistrer les décisions et les réserves.
6. Rapprocher le parc, vérifier les écarts.
7. Préparer et prévisualiser le rapport 9 sections.
8. Validation dirigeant, PDF, publication, secret, Backup B, clôture.

## 5. Preuves

```text
reports/v1/pilot/
  environment.json
  p1-captures/ p2-captures/ p3-captures/
  p1-report.pdf p2-report.pdf p3-report.pdf
  report-9-sections.pdf
  coverage.json
  decisions.json
  evidence-hashes.json
```

- hashes via `scripts/hash-acceptance-evidence.sh` ;
- captures sans secret ;
- couverture hôte globale ≥ 70 % ;
- réserves O05 visibles ;
- sign-off produit + sécurité.

## 6. Conditions d'arrêt

- secret dans un journal, rapport, PDF ou Backup B ;
- couverture < 70 % ;
- identité poste non concordante en PRODUCTION ;
- donnée de commande simulée ;
- rejeu après `UNKNOWN`.

## 7. Go / No-Go

**Go** si : C1 vert, 3 postes disponibles, clé PRODUCTION épinglée, certificats valides,
LAN isolé opérationnel, données réelles signées, opérateurs désignés.

**No-Go** si : un prérequis manque ou un critère d'arrêt est déclenché.
