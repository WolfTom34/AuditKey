# Helper privilégié macOS — EC

Statut : implémentation, 8 décembre 2026.
Portée : lecture et écriture privilégiées des EC macOS sans UAC à chaque opération.
La liste des actions autorisées est celle du manifeste compilé (D16) ; le helper n'exécute
aucune action absente de cette liste.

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
2. refuse toute action absente de la liste de qualification compilée
   (`EC_UNQUALIFIED_IN_PRODUCTION`) ;
3. résout `EcRemediationId` et `EcTargetParams` ;
4. exige `target.is_valid()` et `remediation.accepts_target_kind(...)` ;
5. sélectionne le script fixe via `plan_for_macos` ou `macos_rollback_script` ;
6. exécute `/bin/sh -c` sur ce script uniquement ;
7. borne la sortie à 64 Kio et le délai à 120 s.

Une cible invalide, une action non cataloguée, une action non qualifiée ou une opération
inconnue est refusée.

---

## 4. Sécurité de session

- Répertoire de session sous `TMPDIR`, `0700`, propriétaire = UID appelant.
- Socket `helper.sock`, `0600`.
- Token aléatoire 256 bits, écrit dans `token` (`0600`) avant le lancement, lu puis supprimé
  par le helper. Il n'apparaît jamais dans la ligne de commande ni dans `ps`.
- Le helper vérifie que le répertoire et le fichier de token ne sont pas des liens symboliques,
  que le répertoire appartient à l’UID attendu et que le token est en `0600`.
- Aucun secret ne reste sur disque après la lecture du token ; les réponses passent par le
  socket.
- Le helper ne journalise ni stdout ni stderr.
- Arrêt automatique après 15 minutes.

---

## 5. Lancement et packaging

- Binaire : `aak-ec-helper` (`src-tauri/src/bin/aak_ec_helper.rs`).
- En développement : construit à côté de `aak-tauri`.
- En release : doit être inclus comme **sidecar** dans le bundle, signé et notarié avec
  l’application.
- En PRODUCTION qualifiée, le helper est **obligatoire**. S’il est absent, l’adaptateur réel
  reste `Refused` : plus de fallback `osascript` par opération.
- En TEST/laboratoire, l’adaptateur non qualifié conserve son chemin d’élévation ponctuelle.

---

## 6. Limites connues

- Le helper n’est pas encore couvert par une revue Security dédiée.
- Le socket vérifie l’UID pair (`getpeereid`) et est `chown` vers l’utilisateur de l’app ;
  il ne vérifie pas encore la **signature de l’application** ni l’**approbation à usage
  unique**. Un processus du même UID qui obtient le token peut donc exécuter une action
  autorisée. C’est un **bloquant avant R6**.
- Le helper ne survit pas à un redémarrage ; la session doit être ré-autorisée.
- Le sidecar est déclaré dans `tauri.release.conf.json` ; sa signature et sa notarisation
  doivent être vérifiées sur le bundle final.
- Un timeout tue `/bin/sh`, pas nécessairement ses descendants (`installer`, daemon) ; le
  passage à un groupe de processus et `killpg` reste à faire.

## 7. Bloquants avant PRODUCTION

1. **Liaison approbation** : le helper ne reçoit pas de preuve signée de l’approbation à usage
   unique. Il faut vérifier la signature de l’application appelante (peer PID + code
   signature) ou une autorisation signée par la mission.
2. **Provenance REM07/REM22** : le helper doit copier le paquet dans un staging root, vérifier
   sa signature/Team ID, puis installer cette copie. Le chemin fourni par le client ne doit
   jamais être installé directement.
3. **Signature du helper** : vérifier le code signé du binaire et du processus appelant avant
   d’exécuter une opération privilégiée.

E5 en laboratoire (`C_lab`, `LabUnqualified`) n’utilise pas ce helper : il passe par
`osascript` et demande donc une autorisation par écriture. Aucune EC ne doit être autorisée en
PRODUCTION avant la levée de ces trois points.
