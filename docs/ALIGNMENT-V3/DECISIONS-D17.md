# Décision D17 — Le helper privilégié fait confiance à l’application signée

Statut : **validée par le porteur produit**, 9 décembre 2026.
Références : `DECISIONS-D16.md`, `MACOS-EC-HELPER.md`, `QUALIFICATION-STATUS.md`.

## Décision

1. Le helper macOS n’est pas un porteur de token autonome. Il vérifie que le processus
   appelant est **l’application signée** :
   - `getpeereid` pour l’UID attendu ;
   - `LOCAL_PEERPID` puis `SecCode::copy_guest_with_attribues` ;
   - `SecCodeCheckValidity` contre une exigence
     `identifier "com.alliance.auditkey" and anchor apple generic
     and certificate leaf[subject.OU] = "<Team ID>"`.
2. Le helper se vérifie lui-même en release (`SecCode::for_self`). Il refuse de démarrer s’il
   n’est pas signé. En debug, le profil `UidOnly` est explicite.
3. Une écriture privilégiée porte une **liaison d’approbation** :
   - `approval.id` non nul ;
   - `target_digest` identique au digest de la cible ;
   - `before_state_digest` identique au SHA-256 du pré-état transmis.
   Le helper conserve les identifiants consommés dans la session et refuse un rejeu.
4. `read` et `verify` restent accessibles sans approbation ; `rollback` exige le pré-état et
   reste protégé par l’authentification du pair.
5. **Aucune clé EC supplémentaire.** La confiance vient de la signature Developer ID de
   l’application, déjà nécessaire à la release. Une clé d’approbation dédiée ne serait utile
   que contre une application signée compromise, menace hors du modèle D16.

## Conséquences

- Codes de refus : `EC_APPROVAL_REQUIRED` (143), `EC_APPROVAL_INVALID` (144),
  `EC_PEER_REJECTED` (146), `EC_PACKAGE_*`/`EC_STAGING_*` (147–151).
- `EC_APPROVAL_REPLAY` (145) n’est pas un refus sans effet : la première requête avec le même
  identifiant a pu s’exécuter. Il impose une relecture et ne doit pas être présenté comme
  « aucun effet ».
- `EC_EXEC_TIMEOUT` (142) reste une issue inconnue ; `HELPER_REFUSED` (140) reste également
  une issue inconnue tant que la cause n’est pas mappée.
- Les tests positifs d’authentification du pair et de signature nécessitent une application
  et un helper signés Developer ID ; les tests négatifs et unitaires sont exécutables sans
  certificat.

## Résiduel accepté

Le helper fait confiance à l’application signée pour l’approbation opérateur. Si l’application
signée est compromise, le helper peut exécuter une action autorisée. Ce niveau de menace
nécessiterait une clé d’approbation distincte et une cérémonie dédiée ; il n’est pas retenu
pour la V1.
