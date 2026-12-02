# Isolation Phase C / Alignement V3

Statut : R0. La Phase C n'est pas lancée.

## 1. Deux trains

| Train | Branche / commit | Contenu | Règle |
|---|---|---|---|
| **C** | `main` figé sur le commit d'acceptance | Sécurité, acceptance, certificats, release | Aucune modification UX/backend avant capture des preuves |
| **V3** | `feature/alignement-v3` | R0 → R6, POST-PILOTE | Merge interdit dans C avant acceptance |

## 2. Gel

- Le tag `v1.0-rc` n'est **pas encore créé**.
- Il sera créé uniquement au démarrage réel de la Phase C.
- Le commit de gel doit être annoncé et hashé dans le rapport d'acceptance.

## 3. R6 et Phase C

R6 n'est pas une campagne concurrente. C'est un **profil d'acceptance** :

1. Profil C : sécurité, 1 poste, réseau, EC, export, Backup B.
2. Profil Pilote : 3 postes, parc/carte, rapport 9 sections, UX.

Le profil C utilise le build gelé `7e3170d`. Le profil pilote utilisera le build V3
ultérieur ; l'écart et la régression ciblée sont définis au §6.

## 4. Modifications interdites dans C

- R2 multi-postes.
- R5 rapport/PDF.
- POST-PILOTE chiffrement au repos.
- Tout changement de schéma de mission ou d'export.

## 5. Modifications autorisées avant C

- R0 documentaire.
- R1a structure UX, sans changement de preuve.
- Corrections de bugs sans impact sur les preuves, sur branche dédiée et avec revue.

## 6. C0 / C1 et écart de build

- **C0** : préparation de la Phase C, sans acceptance. Le candidat reste `7e3170d`.
- **C1** : acceptance sur les machines de référence, avec tag `v1.0-rc` sur le commit de build.
- Le build C1 ne contient pas l'alignement V3 ni l'import de commande.
- Le build pilote ultérieur contient R1a et O2. La règle « même build » est remplacée par :
  rapport C sur le build gelé, rapport pilote sur le build V3, régression sécurité ciblée
  sur le delta (UI, schéma de mission, import de commande).
- Aucun fichier d'acceptance n'est produit hors des machines de référence.

## 7. Bascule

Après acceptance C + pilote :

1. merge V3 dans `main` ;
2. rejeu ciblé des tests de sécurité ;
3. mise à jour de la matrice ;
4. A7 : `check-production` devient la gate de release.
