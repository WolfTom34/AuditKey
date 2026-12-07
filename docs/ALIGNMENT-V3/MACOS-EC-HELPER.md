# Helper privilégié macOS — EC

Statut : implémentation, 7 décembre 2026.
Portée : lecture et écriture privilégiées des EC macOS sans UAC à chaque opération.

---

## 1. Principe

L’application reste non élevée. Au premier appel EC privilégié, elle lance **une seule fois**
le binaire `aak-ec-helper` via :

```applescript
do shell script "nohup aak-ec-helper … >/dev/null 2>&1 &" with administrator privileges
```

Le helper tourne en root, ouvre un socket Unix `0600` dans un répertoire de session `0700`, et
s’arrête après 15 minutes d’inactivité ou sur `shutdown`.

---

## 2. Protocole

Un client se connecte, envoie une ligne JSON, ferme l’écriture, lit une ligne JSON.

```json
{
  "token": "64 hex",
  "operation": "read | write | verify | rollback | shutdown",
  "remediation": 16,
  "target": { "type": "discoveryProtocol", "protocol": "SMB_SIGNING" },
  "before_state": "base64 (rollback uniquement)"
}
```

Réponse :

```json
{
  "ok": true,
  "stdout": "...",
  "stderr": "...",
  "exit": 0
}
```

En cas de refus : `{"ok":false,"code":"EC_NO_PLAN"}`.

---

## 3. Fermeture des opérations

Le helper n’accepte **aucun script libre**. Il :

1. vérifie le token de session ;
2. résout `EcRemediationId` et `EcTargetParams` ;
3. exige `target.is_valid()` et `remediation.accepts_target_kind(...)` ;
4. sélectionne le script fixe via `plan_for_macos` ou `macos_rollback_script` ;
5. exécute `/bin/sh -c` sur ce script uniquement ;
6. borne la sortie à 64 Kio et le délai à 120 s.

Une cible invalide, une action non cataloguée ou une opération inconnue est refusée.

---

## 4. Sécurité de session

- Répertoire de session sous `TMPDIR`, `0700`, propriétaire = UID appelant.
- Socket `helper.sock`, `0600`.
- Token aléatoire 256 bits, vérifié à chaque requête.
- Le helper vérifie que le répertoire n’est pas un lien symbolique et que son propriétaire
  correspond à l’UID attendu.
- Aucun secret n’est écrit sur disque : les réponses passent par le socket.
- Le helper ne journalise ni stdout ni stderr.
- Arrêt automatique après 15 minutes.

---

## 5. Lancement et packaging

- Binaire : `aak-ec-helper` (`src-tauri/src/bin/aak_ec_helper.rs`).
- En développement : construit à côté de `aak-tauri`.
- En release : doit être inclus comme **sidecar** dans le bundle, signé et notarié avec
  l’application.
- Si le binaire est absent, l’adaptateur retombe sur l’élévation `osascript` par opération ;
  ce fallback doit être supprimé avant la qualification PRODUCTION.

---

## 6. Limites connues

- Le helper n’est pas encore couvert par une revue Security dédiée.
- Le socket Unix n’est pas authentifié par peer credentials ; la protection repose sur les
  permissions `0700`/`0600` et le token.
- Le helper ne survit pas à un redémarrage ; la session doit être ré-autorisée.
