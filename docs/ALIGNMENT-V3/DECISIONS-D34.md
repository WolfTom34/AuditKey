# D34 — Récupération de la phrase de volume par kit séparé

Statut : **partiellement implémenté**, 11 décembre 2026.
Références : plan consolidé Lot 1.1, décision D34.

## 1. Constat

Une phrase de volume perdue rendait la licence, `K_time` et la graine d’organisation
définitivement illisibles. Backup B ne peut pas porter le secret de récupération : elle doit
rester sans code, credential ou clé.

## 2. Décision

Un kit de récupération distinct est créé à la première initialisation du volume :

```text
Clé A/aak/volume_recovery.aakr
```

Format fixe : magie `AAKRCV01`, version, paramètres Argon2id, `volume_id`, `key_a_id`, sel,
nonce et `MK_volume` chiffré en XChaCha20-Poly1305 sous un code de récupération de 32 octets.

- Le code de récupération est généré par CSPRNG et **n’est jamais stocké** dans le kit.
- Il est affiché une seule fois dans une fenêtre `SECRET_UI` dédiée (`secret-recovery`),
  sous forme hexadécimale, puis zéroïsé du slab après lecture.
- La fenêtre permet de confirmer « J’ai sauvegardé le code » ; l’activation de la première
  mission PRODUCTION est refusée tant que cette confirmation n’a pas été reçue.
- Le kit est séparé de Backup B ; B reste sans secret.
- La restauration réutilise le **même `MK_volume`** : la licence, `K_time` et la graine
  d’organisation restent valides. Le code et le kit sont nécessaires ; le code doit être
  conservé séparément du kit.

## 3. Implémenté

- `UnlockedKeyProtection::create_recovery_kit` et `open_recovery_kit`.
- `KeyProtectionStore::restore_volume_with_mk` (rewrap du MK récupéré sous une nouvelle
  phrase volume, avec `replace` explicite).
- `read_recovery_kit` / `write_recovery_kit` / `ensure_volume_id`.
- `ensure_volume_recovery` dans la couche commandes : création idempotente, staging du code
  hexadécimal dans le slab `SECRET_UI`, handle renvoyé une seule fois.
- Fenêtre `secret-recovery` et commandes `read_volume_recovery_code`,
  `confirm_volume_recovery_saved`.
- Commande `restore_volume_recovery` + écran `missions` : code de récupération et nouvelle
  phrase saisis dans `SECRET_UI`, remplacement explicite, rewrap du même `MK_volume`.
  La racine est canonicalisée et l’opération est refusée si une mission non clôturée est
  ouverte.
- Commande `rotate_volume_passphrase` + écran `missions` : ancienne et nouvelle phrase via
  `SECRET_UI`, même `MK_volume`, même confinement.
- Capacité Tauri `secret-recovery` séparée : la fenêtre de récupération ne reçoit que
  `read_volume_recovery_code` et `confirm_volume_recovery_saved`.
- Liaison `volume_binding.bin` (volume_id + key_a_id) : diagnostic explicite
  `VOLUME_KEY_ID_MISMATCH` avant toute tentative de déverrouillage.
- Garde d’activation PRODUCTION : `VOLUME_RECOVERY_NOT_CONFIRMED` tant que le code généré
  n’a pas été confirmé, et `RECOVERY_CODE_NOT_READ` si la confirmation précède la lecture
  réelle dans `SECRET_UI`.
- Marqueur `volume_recovery.pending` : écrit avant le kit. Si l’application s’arrête avant
  confirmation, l’ouverture suivante supprime le kit orphelin et génère un nouveau code,
  plutôt que de conserver un kit dont le code est perdu.
- Tests : aller-retour du kit, mauvais code, mauvais volume, altération, restauration du
  même MK, rotation, lecture/écriture du fichier, 237 tests Rust, 198 tests UI,
  `check-all=OK`.

## 4. Procédure d’exploitation

- Conserver le code de récupération et le kit `volume_recovery.aakr` **séparément**, hors
  ligne.
- Tester la restauration sur une Clé A de démonstration avant R6.
- En cas de perte du code et du kit : irrécupérable, refus documenté.

## 5. Limite

Le code et le kit sont des secrets hors ligne. S’ils sont stockés ensemble, la séparation
des facteurs est perdue. Le kit seul ne révèle pas `MK_volume` ; le code seul ne suffit pas.
