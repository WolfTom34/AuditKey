# Helper privilégié macOS — EC

Statut : implémentation, 9 décembre 2026.
Portée : lecture et écriture privilégiées des EC macOS sans UAC à chaque opération.
La liste des actions autorisées est celle du manifeste compilé (D16) ; le helper n'exécute
aucune action absente de cette liste. Il n'accepte que l'application signée (D17).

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
  "before_state": "base64 (write et rollback)",
  "approval": {
    "id": 42,
    "targetDigest": "64 hex",
    "beforeStateDigest": "64 hex"
  }
}
```

`approval` est obligatoire pour `write`. Les identifiants consommés sont conservés dans la
session ; un rejeu retourne `EC_APPROVAL_REPLAY`.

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

1. vérifie que l’UID pair correspond et que le processus appelant est l’application signée
   (`SecCodeCheckValidity`) ;
2. vérifie le token de session ;
3. refuse toute action absente de la liste de qualification compilée
   (`EC_UNQUALIFIED_IN_PRODUCTION`) ;
4. résout `EcRemediationId` et `EcTargetParams` ;
5. exige `target.is_valid()` et `remediation.accepts_target_kind(...)` ;
6. pour `write`, exige une approbation liée à la cible et au pré-état
   (`EC_APPROVAL_REQUIRED`, `EC_APPROVAL_INVALID`, `EC_APPROVAL_REPLAY`) ;
7. sélectionne le script fixe via `plan_for_macos` ou `macos_rollback_script` ;
8. exécute `/bin/sh -c` sur ce script uniquement ;
9. borne la sortie à 64 Kio et le délai à 120 s.

Une cible invalide, une action non cataloguée, une action non qualifiée, une approbation
absente ou incohérente, ou une opération inconnue est refusée.

---

## 4. Sécurité de session

- Répertoire de session sous `TMPDIR`, `0700`, propriétaire = UID appelant.
- Socket `helper.sock`, `0600`, `chown` vers l’UID appelant.
- Token aléatoire 256 bits, écrit dans `token` (`0600`) avant le lancement, lu puis supprimé
  par le helper. Il n'apparaît jamais dans la ligne de commande ni dans `ps`.
- Le helper vérifie que le répertoire et le fichier de token ne sont pas des liens symboliques,
  que le répertoire appartient à l’UID attendu et que le token est en `0600`.
- **Authentification du pair** : `getpeereid` + `LOCAL_PEERTOKEN` + `SecCodeCheckValidity`
  contre `identifier "com.alliance.auditkey"`, ancre Apple et Team ID. L’audit token n’est pas
  recyclable, contrairement à un PID. En release, le helper refuse de démarrer s’il n’est pas
  lui-même signé et l’application vérifie la signature/le Team ID du helper avant l’élévation ;
  en debug, le profil `UidOnly` est explicite.
- **Approbation** : `approval.id`, `targetDigest`, `beforeStateDigest` ; ensemble des
  approbations consommées pour refuser un rejeu.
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
- Le contrôle positif de signature (appelant signé + helper signé) nécessite les certificats
  Apple ; les tests négatifs et unitaires sont exécutables sans certificat.
- Le helper fait confiance à l’application signée pour l’approbation opérateur. Une app
  signée compromise reste hors modèle D17.
- Le helper ne survit pas à un redémarrage ; la session doit être ré-autorisée.
- Le sidecar est déclaré dans `tauri.release.conf.json` ; sa signature et sa notarisation
  doivent être vérifiées sur le bundle final.
- Le script tourne dans son propre groupe de processus ; un timeout tue le groupe entier
  (`killpg`), pas seulement `/bin/sh`. Les réponses JSON sont tronquées par champ si nécessaire
  pour rester sous la borne du client. Les lecteurs de pipes sont drainés au-delà de la borne
  et attendus avec une échéance de 5 s ; un descendant qui se détache complètement peut encore
  retarder la session, sans bloquer indéfiniment le helper.
- Les paquets REM07/REM22 sont copiés dans `/var/db/aak/ec-staging` (root, `0700`) ; les
  résidus de plus d’une heure sont supprimés au démarrage suivant.

## 7. Provenance REM07/REM22

Le helper copie le paquet dans `/var/db/aak/ec-staging` (root, `0700`), vérifie le hash pendant
la copie, exige `pkgutil --check-signature` avec le Team ID attendu et
`spctl --assess --type install`, puis installe la copie. Le chemin fourni par le client n’est
jamais installé. Voir `DECISIONS-D18.md`.

## 8. Bloquant restant

**Tests positifs signés** : l’authentification du pair, la signature du helper, la
notarisation et un paquet signé doivent être vérifiés sur une application et un helper signés
Developer ID avant R6.

E5 en laboratoire (`C_lab`, `LabUnqualified`) n’utilise pas ce helper : il passe par
`osascript` et demande donc une autorisation par écriture.
