# ADR-001 — Conteneur de rapport AAKRP1

Statut : **Accepté** le 9 décembre 2026.
Décision source : `REPORT-PROTECTION-DESIGN.md` D13 / O-5.

## Contexte

`AAK_Export_v2.md` décrit un bundle TAR ustar. Le dépôt n'a aucune dépendance TAR, aucun
besoin d'interopérabilité tierce immédiate, et le rapport doit être protégé par deux
profils de chiffrement et un manifeste signé. Implémenter TAR ajouterait un parseur
complexe (liens, chemins, en-têtes, cas adversariaux) sans bénéfice produit pour V1.

## Décision

Utiliser un conteneur length-prefixed déterministe `AAKRP1` :

- magie, schéma, audience, profil ;
- manifeste canonique JSON trié, signé Ed25519 ;
- exactement trois entrées `report.pdf`, `report.json`, `report.md` ;
- chiffrement interne XChaCha20-Poly1305 sous `K_report` ou age scrypt pour le shareable ;
- lecture stricte avec bornes, noms fixes, hash/taille vérifiés.

## Conséquences

- Pas de dépendance TAR ; parseur court et testable.
- Écart explicite au corpus `AAK_Export_v2.md`, consigné ici.
- Les destinataires utilisent le lecteur AAK (`aak-verify`), pas `tar`.
- Une future exigence d'interopérabilité tierce pourra ajouter un adaptateur TAR sans
  changer le modèle de clés ni les manifestes.

## Alternatives rejetées

- **TAR ustar** : conforme au corpus, mais parseur et surface d'attaque disproportionnés
  pour V1 et non requis par le client.
- **Conserver le format plat actuel** : incompatible avec la suppression des sidecars
  clairs et avec le chiffrement du rapport.
