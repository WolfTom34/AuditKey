# ADR-003 — Clé de rapport de mission `K_report`

Statut : **Accepté** le 9 décembre 2026.
Décision source : `REPORT-PROTECTION-DESIGN.md` D1 / O-1.

## Contexte

Le rapport interne contient le nom du dirigeant et doit être lisible par le dirigeant et
l'auditeur sur une Clé A déverrouillée. Le secret d'export est éphémère, le mot de passe
de commande et le code dirigeant sont à usage unique, et `K_export` est réservé au coffre
de signature. Il faut une clé de mission durable le temps de la session, sans nouveau
secret client.

## Décision

- Dériver `K_report` par HKDF-SHA256 depuis `MK`, avec salt `audit_id‖key_a_id` et info
  `AAK-KREPORT-V1`.
- Le conserver en mémoire dans `MissionOrchestrator` sous `Zeroizing<[u8;32]>`, comme
  `K_mac`.
- Ne jamais le persister.
- Le zéroïser au retrait de la Clé A, à la clôture et à la fermeture de l'application.
- Le redériver à l'ouverture suivante depuis l'enveloppe déverrouillée.
- En TEST sans enveloppe, utiliser une dérivation déterministe nommée, jamais en
  PRODUCTION.

## Conséquences

- Aucun nouveau mot de passe ni secret à distribuer.
- Le rapport interne est lié à la mission et à la Clé A.
- Après clôture dans la même session, le lecteur interne exige une réouverture de la
  Clé A pour redériver `K_report`.
- Une compromission mémoire de la session expose `K_report` ; la surface est la même que
  `K_mac` et reste bornée à la mission.

## Alternatives rejetées

- **Réutiliser `K_export`** : mélange des domaines et élargit la portée du coffre de
  signature.
- **Nouveau mot de passe rapport** : secret supplémentaire, perte irréversible, UX lourde.
- **Identité X25519 de commande** : exige le mot de passe de commande et ne couvre pas
  l'auditeur.
