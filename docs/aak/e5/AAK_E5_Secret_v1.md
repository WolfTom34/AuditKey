# AAK E5 — Cycle du secret d'export v1

Version : 1.0 — 12 novembre 2026
Statut : implémenté et vérifié en `TEST`, non qualifié production.

## 1. Périmètre

Le cycle Export v2 remplace le cycle simplifié 60 s pour la V1 complète :

- 60 s maximum par révélation, masquage automatique sans prolongation ;
- 600 s de fenêtre de remise après publication ;
- 4200 s de durée totale depuis la création ;
- 600 s d'inactivité utilisateur ;
- fin explicite sur fermeture, retrait de `Clé A`, verrouillage, changement de rôle ou redémarrage.

La V1 limitée conserve son affichage 60 s ; le cycle complet est une extension du même composant.

## 2. Machine à états

`SecretLifecycle` est porté par `Stage8Context`. Les bornes sont calculées avec l'horloge monotone :

```text
fin = min(création + 4200 s, publication + 600 s, dernière activité + 600 s)
```

Une révélation fixe `min(now + 60 s, fin)`. Une seconde révélation dans la même fenêtre retourne la même échéance. Après 60 s, l'affichage est masqué mais le buffer reste disponible tant que la session est active. Seule la fin de session détruit le buffer.

## 3. Événements de fin

- `RemittanceWindowElapsed` : 600 s après publication ;
- `TotalLifetimeElapsed` : 4200 s depuis création ;
- `InactivityElapsed` : 600 s sans activité ;
- `ClosedByActor`, `KeyRemoved`, `SessionLocked`, `RoleChanged`, `Restarted`,
  `PublicationInterrupted`.

Le secret n'est jamais sérialisé, jamais inclus dans un snapshot, un journal, un rapport ou `Backup B`. `SECRET_UI` ne reçoit que des handles opaques ; le buffer est détruit à la fin de session.

## 4. Preuves

- `stage8_ephemeral_secret_60s_is_bounded_not_extendable_and_never_in_backup_b` ;
- `stage8_secret_session_restart_destroys_the_buffer_and_keeps_an_explicit_reason` ;
- tests UI `SecretUi.showExportSecret` et `cockpit-app.test.ts` ;
- scan secrets et test `secrets_never_serialized.rs`.

## 5. Limites

- La sémantique exacte de « inactivité utilisateur » reste un paramètre de politique ; le défaut conservateur retenu est qu'une révélation explicite compte comme activité et ne prolonge jamais la fenêtre de 60 s.
- Aucune protection mémoire matérielle n'est revendiquée ; les limites swap/dump/hôte compromis restent celles de la note.
- La qualification production reste suspendue à Q-012 et G-08.
