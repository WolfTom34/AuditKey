# D29 — Enveloppe de protection volume-level et `K_mac` de licence

Statut : **implémenté**, 11 décembre 2026.
Références : `DECISIONS-D20-D28.md` (D22, D23, D25), `LICENSE-AND-FOLLOWUP.md`,
`REVIEW-FINAL-2026-12-10.md`.

## 1. Constat

La licence est **volume-level** : un enregistrement `aak/license.json` par `Clé A`, partagé
par tous les audits de suivi. Or `UnlockedKeyProtection::k_mac()` était dérivé du `MK` de
**mission**, lui-même lié à `audit_id` et stocké dans `aak/missions/<audit>/key_protection.bin`.

Utiliser ce `K_mac` pour authentifier la licence produisait deux défauts :

1. la licence devenait invérifiable dès que l'enveloppe de la première mission était purgée
   ou retirée par la rétention ;
2. le `time_key.sealed` et `org_signing.seed`, stockés à la racine du volume, étaient scellés
   avec les clés d'une mission : un audit de suivi ne pouvait plus les rouvrir.

## 2. Décision

Une **enveloppe volume-level** distincte protège les secrets partagés par tous les audits :

```text
Clé A/aak/volume_protection.bin   # MK_volume enveloppé par la phrase secrète
Clé A/aak/volume_id.bin           # identifiant de volume aléatoire, 16 octets
Clé A/aak/license.json            # enregistrement + MAC K_mac volume
Clé A/aak/time_key.sealed         # K_time scellé sous K_enc volume
Clé A/aak/org_signing.seed        # graine d'organisation scellée sous K_export volume
```

- L'enveloppe est liée à `volume_id` + `key_a_id`, **jamais** à `audit_id`.
- Le sel HKDF est `volume_id ‖ key_a_id ‖ "AAK-VOLUME-V1"` et les infos de sous-clés sont
  `AAK-VKMAC-V1`, `AAK-VKENC-V1`, `AAK-VKSIGN-V1`, `AAK-VKEXPORT-V1`,
  `AAK-VKREPORT-V1`. Les clés volume et mission sont donc séparées par domaine, même si
  les identifiants coïncident.
- La phrase secrète de `Clé A` initialise l'enveloppe volume à la première activation.
- Les enveloppes de mission restent utilisées pour les secrets liés à un audit :
  credentials `DIRECTOR`/`AUDITOR`, `K_report`, signature d'export de mission.
- La licence est écrite avec `protection: "K_MAC"` et un HMAC-SHA256 hexadécimal couvrant
  tous les autres champs, domaine `AAK-LICENSE-MAC-V1`. La MAC est vérifiée en PRODUCTION
  avant tout nouvel audit et à chaque projection ; une MAC absente, invalide ou calculée
  avec une autre clé est refusée (`LICENSE_INVALID_RECORD` ou
  `LICENSE_UNVERIFIED_PROTECTION`).
- Migration : un `time_key.sealed` ou `org_signing.seed` encore scellé avec la clé de
  mission est rouvert avec cette clé une seule fois, puis rescellé avec la clé volume.
  Aucune donnée de production PR6 antérieure n'est supposée exister. La rescousse d'un
  sceau mission n'est possible qu'en ouvrant la mission qui l'a scellé ; un audit de suivi
  ne peut pas fournir cette clé legacy. C'est un chemin de migration de démonstration, pas
  une exigence de production.
- Une licence `UNPROTECTED` d'un volume TEST n'est **jamais** promue en PRODUCTION : elle
  est refusée. Pour passer un volume de démonstration en PRODUCTION, la licence TEST doit
  être supprimée et une nouvelle activation démarre une licence `K_MAC`.

## 3. Conséquences

- Un audit de suivi peut rouvrir la licence, le temps qualifié et la graine d'organisation
  avec la seule phrase secrète de `Clé A`.
- La perte de `volume_protection.bin` ou de `volume_id.bin` rend la licence et le temps
  invérifiables : aucun succès n'est inventé, l'ouverture est refusée.
- Les credentials restent mission-level : leur cycle de vie suit l'audit et non le volume.
- `K_mac` n'est plus un simple champ déclaratif : la valeur est calculée et vérifiée.

## 4. Preuves

- `key_a_protection` : identifiant de volume stable, enveloppe liée au volume et à la clé,
  séparation de domaine mission/volume sur le **même MK**, migration du coffre
  d'organisation.
- `platform_time` : `K_time` scellé sous la clé volume, migration d'un sceau mission,
  relecture par un audit de suivi, refus d'un reset de temps sur un volume licencié.
- `license` : aller-retour `K_MAC`, refus d'une MAC absente ou erronée, détection de
  l'altération d'un champ, refus d'une licence `UNPROTECTED` en PRODUCTION.
- `commands` : continuité de licence (une licence supprimée sur un volume déjà autorisé est
  refusée), refus de ré-initialiser une enveloppe volume dont le `volume_id` existe.
- `orchestrator` : une mission PRODUCTION charge la licence volume `K_MAC` à la projection.

## 5. Limites assumées

- **Rejeu local d'une ancienne licence** : sans ancre serveur ou matérielle, un détenteur de
  la `Clé A` peut restaurer une copie valide et ancienne de `license.json` ; le contrôle de
  continuité détecte la suppression, pas le remplacement par un état antérieur.
- **Clonage du volume** : copier tout `aak/` (enveloppe, `volume_id`, licence, `K_time`,
  graine) reproduit une `Clé A` logiquement cohérente. La liaison matérielle EP-1/EP-5 reste
  hors D29.
- **Premier `key_a_id`** : une faute de saisie à la première initialisation lie l'enveloppe
  au mauvais identifiant ; la confirmation de saisie et la récupération restent à traiter
  côté UI/exploitation.
- **Évolution du schéma** : toute modification des champs sérialisés de `LicenseRecord`
  exige un bump de `LICENSE_SCHEMA` et du domaine MAC, avec migration ; sinon les licences
  existantes deviennent `LICENSE_INVALID_RECORD`.
- **Anti-rollback du temps** : le refus de reset s'appuie sur la présence de
  `license.json`. Un attaquant qui supprime aussi la licence est bloqué par la continuité
  de licence pour tout nouvel audit, mais la lecture d'une mission existante reste
  possible.
