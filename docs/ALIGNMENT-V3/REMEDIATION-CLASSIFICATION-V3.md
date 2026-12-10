# Classification V3 des remédiations — 17 EC / 10 AM / 0 HV1

Statut : **Q0 — registre figé sur décision du porteur produit, 4 décembre 2026**.
Ce document est normatif pour la classification. Il **ne vaut pas qualification** : une
action classée EC reste inexécutable tant que son adaptateur n'est pas qualifié sur l'OS,
la build et l'architecture concernés.

Décision associée : `DECISIONS-D14.md`, amendée par `DECISIONS-D15.md`.
Plan technique : `docs/PLAN-EC18.md` (`Draft`, gate avant code).
Catalogue source (immuable) : `docs/aak/corpus/AAK_Catalogue_Remediations_v2.md`.
Matrice d'acceptance : `docs/ACCEPTANCE-PRODUCTION.md`.

---

## 1. Décision

| Élément | Valeur |
|---|---|
| EC (identifiants) | **17** : REM01–REM07, REM09, REM11, REM12, REM14, REM16, REM17, REM19, REM20, REM21, REM22 |
| AM (identifiants) | **10** : REM08, REM10, REM13, REM15, REM18, REM23, REM24, REM25, REM26, REM27 |
| HV1 | **0** — plus aucune action hors V1 |
| Total | 27 |

### 1.1 Justification

Le produit s'adresse à un dirigeant et à un auditeur non professionnels de l'administration
système. Une procédure AM demande de recopier une commande, de choisir la bonne cible et de
comprendre un retour technique : l'erreur humaine y est fréquente et **non bornée par le
produit**. Une EC guide la cible, vérifie le pré-état, exige une approbation unique, relit
l'effet de façon indépendante et conserve un retour arrière. Pour ce public, l'EC encadrée
est donc **plus sûre** qu'une AM, même lorsque l'action est techniquement délicate.

Cette primauté de l'EC ne supprime aucune garde : elle déplace la responsabilité d'exécution
vers un adaptateur catalogué et qualifié, sous réserve des invariants du § 7.

### 1.2 EC par identifiant, EC par périmètre

Un identifiant classé EC ne signifie pas que **tous** ses paramètres sont exécutables. Chaque
fiche définit un **périmètre EC atomique**. Les paramètres hors périmètre restent AM et sont
affichés comme tels, sans bouton d'exécution.

Exemples :

- `REM11` : EC pour désactiver **un compte administrateur local nommé** ; AM pour les mots de
  passe, les politiques globales et le compte administrateur intégré.
- `REM12` : EC pour retirer **un partage nommé** ; AM pour les permissions et les partages
  système.
- `REM14` : EC pour **un service nommé à la fois** ; AM pour le durcissement générique.
- `REM17` : EC pour **UPnP sur l'hôte** ; AM pour le Wi-Fi, WPS et le réseau invité.
- `REM20` : EC pour retirer **une extension de navigateur nommée** ; AM pour la désinstallation
  d'un logiciel.
- `REM07` : EC pour installer **un paquet signé pré-positionné sur la Clé A** ; AM si le paquet
  doit être téléchargé.

Le rapport et l'UI distinguent toujours `EC vérifiée`, `AM déclarée` et `non retenue`.

### 1.3 Classes de risque

| Classe | Définition | Gardes supplémentaires |
|---|---|---|
| `REVERSIBLE` | Le retour à l'état initial est démontrable et sans perte de données. | Rollback standard. |
| `MAINTENANCE` | L'action modifie un composant logiciel, peut exiger un redémarrage ou une fenêtre de maintenance. | Fenêtre annoncée, sauvegarde ou point de reprise, redémarrage **demandé à l'opérateur**, vérification différée possible. |
| `IRREVERSIBLE` | Le retour arrière n'est pas garanti ; une perte d'accès ou de données est possible. | Double confirmation, clé de récupération ou support de restauration obligatoire, aucun rollback promis, aucun rejeu. |

| Classe | Actions |
|---|---|
| `REVERSIBLE` (13) | REM01, REM02, REM03, REM04, REM05, REM06, REM11, REM12, REM14, REM16, REM17, REM19, REM20 |
| `MAINTENANCE` (3) | REM07, REM21, REM22 |
| `IRREVERSIBLE` (1) | REM09 |

---

## 2. Registre des 27 actions

| ID | Action | Mode | Classe | Périmètre EC | Reste AM |
|---|---|---|---|---|---|
| REM01 | Activer un pare-feu local | EC | REVERSIBLE | Profil(s) standard(s) | — |
| REM02 | Réactiver la protection temps réel | EC | REVERSIBLE | AV reconnu, état temps réel | — |
| REM03 | Verrouillage automatique de session | EC | REVERSIBLE | Compte interactif, délai borné | — |
| REM04 | Désactiver le compte invité local | EC | REVERSIBLE | Compte invité local exact | — |
| REM05 | Désactiver l'accès RDP non nécessaire | EC | REVERSIBLE | RDP entrant local | — |
| REM06 | Restreindre une règle entrante locale | EC | REVERSIBLE | Règle nommée exacte | — |
| REM07 | Installer des correctifs | EC | MAINTENANCE | Paquet signé pré-positionné, sans Internet | Téléchargement, arbitrage de version |
| REM08 | Redémarrer un poste | AM | — | Aucun | Tout redémarrage |
| REM09 | Activer le chiffrement du disque système | EC | IRREVERSIBLE | Volume système, clé de récupération exportée | Changement de mot de passe de récupération |
| REM10 | Modifier Secure Boot ou TPM | AM | — | Aucun | Tout |
| REM11 | Administrateurs, mots de passe, politiques | EC | REVERSIBLE | Désactiver **un** admin local nommé, non intégré, non dernier admin | Mots de passe, politiques, comptes intégrés |
| REM12 | Partages SMB/NFS ou permissions | EC | REVERSIBLE | Retirer **un** partage nommé, hors partages système, sans session ouverte | Permissions, NFS, création de partage |
| REM13 | Identifiants par défaut | AM | — | Aucun | Tout (secrets) |
| REM14 | Durcir Telnet, FTP, VNC, SSH, SNMP, RTSP, imprimante | EC | REVERSIBLE | **Un** service nommé par action, arrêt/désactivation | Durcissement générique, SSH, firmware |
| REM15 | Certificats, TLS, en-têtes web | AM | — | Aucun | Tout (secrets, chaîne de confiance) |
| REM16 | Signature SMB, LLMNR, NBT-NS, mDNS | EC | REVERSIBLE | **Un** protocole par action | — |
| REM17 | UPnP, Wi-Fi, WPS, réseau invité | EC | REVERSIBLE | **UPnP hôte uniquement** | Wi-Fi, WPS, réseau invité |
| REM18 | DHCP/DNS, segmentation invités/IoT | AM | — | Aucun | Tout (infrastructure) |
| REM19 | Politique USB | EC | REVERSIBLE | **BLOCK** ou **READ_ONLY** sur l'hôte | Allowlist, chiffrement USB |
| REM20 | Retirer un logiciel ou une extension | EC | REVERSIBLE | **Une** extension de navigateur nommée | Désinstallation logicielle |
| REM21 | Sauvegarde et test de restauration | EC | MAINTENANCE | Configurer la destination Time Machine et vérifier son écriture | **Restauration réelle** (REM25), rotation de supports |
| REM22 | Installer ou remplacer un antivirus/EDR | EC | MAINTENANCE | Paquet signé pré-positionné, sans Internet | Acquisition, arbitrage éditeur |
| REM23 | Mettre à jour firmware/BIOS/UEFI | AM | — | Aucun | Procédure constructeur, modèle exact, chemin de récupération |
| REM24 | Quarantaine automatique d'un équipement | AM | — | Aucun | Tout (coupure réseau) |
| REM25 | Restauration réelle / retour système | AM | — | Aucun | Tout (destructif) |
| REM26 | Suppression en lot | AM | — | Aucun | Tout (destructif) |
| REM27 | Durcissement massif de parc | AM | — | Aucun | Tout (transversal) |

> **Précisions REM03/REM05** : REM03 macOS applique `sudo -u <compte>` à un compte local nommé
> (UID ≥ 501, home lisible) ; un home verrouillé ou sans session GUI est refusé. REM05 Windows
> couvre le registre `fDenyTSConnections` **et** le groupe pare-feu « Remote Desktop », restaurés
> règle par règle.

---

## 3. Contrats des nouvelles EC

Chaque fiche suit le même squelette : paramètres typés, pré-état, refus, relecture
indépendante, rollback, délai. Les chemins exacts et les commandes sont fixés dans
l'adaptateur qualifié, jamais dans l'UI.

### REM07 — Correctifs (MAINTENANCE)

- Paramètre : `package_ref` = identifiant exact d'un paquet signé présent sur la Clé A
  (`.pkg`, `.msu`, `.msix` ou catalogue hors-ligne approuvé).
- Pré-état : version installée, espace disque, redémarrage en attente, digest du paquet.
- Refus : paquet absent/altéré, signature invalide, OS/build non listé, espace insuffisant,
  redémarrage déjà en attente, batterie insuffisante.
- Relecture : version ou KB effective ; `VERIFICATION_DEFERRED` si un redémarrage est requis.
- Rollback : désinstallation si le paquet la supporte ; sinon **impossible annoncé avant
  exécution**.
- Redémarrage : jamais automatique ; REM08 reste AM.

> **Livraison P7** : catalogue `ec-packages/catalog.json` sur la Clé A
> (`EC-PACKAGE-CATALOG.md`). Le paquet, son chemin, son SHA-256, sa version et le probe fermé
> sont liés à l’approbation ; la signature et le digest sont revérifiés avant écriture.

### REM09 — Chiffrement du disque système (IRREVERSIBLE)

- Paramètre : `volume_id` = volume système uniquement.
- Pré-état : état de chiffrement, type de volume, présence d'un chiffrement tiers, état de
  l'escrow de clé.
- Refus : volume non système, chiffrement tiers détecté, clé de récupération non confirmée,
  absence d'alimentation stable, politique centrale contraire.
- Relecture : état de chiffrement effectif **et** clé de récupération exportée via `SECRET_UI`.
- Rollback : déchiffrement possible mais **non promis** ; la clé de récupération est la seule
  voie de secours. Aucune clé en clair dans les logs, snapshots ou rapports.

> **Livraison P8** : Windows BitLocker est livré avec un canal `RecoveryKey` à révélation unique
> (60 s, jamais sérialisé). macOS FileVault reste `UNAVAILABLE` : `fdesetup enable` exige le mot
> de passe d’un utilisateur secure token ou un MDM, et le produit interdit la manipulation des
> mots de passe OS. Le repli est AM.

### REM11 — Compte administrateur local (REVERSIBLE)

- Paramètre : `account_name` exact.
- Pré-état : compte activé, appartenance au groupe administrateurs, nombre d'admins actifs,
  source de politique (locale, MDM, GPO).
- Refus : compte intégré (`Administrator`, `root`), compte de domaine, dernier admin actif,
  compte de la session courante, compte géré par politique centrale.
- Relecture : compte désactivé.
- Rollback : réactivation.

### REM12 — Partage nommé (REVERSIBLE)

- Paramètre : `share_name` exact.
- Pré-état : définition du partage, ACL, sessions et fichiers ouverts.
- Refus : partage système (`C$`, `ADMIN$`, `IPC$`, `print$`), session ouverte, handle ouvert,
  partage absent.
- Relecture : partage absent de la table.
- Rollback : recréation avec l'ACL sauvegardée.

> **Livraison finale** : macOS capture et restaure `path`, `smb_name`, `smb_shared`,
> `smb_guest`, `smb_read_only` et `smb_encrypted`. Le rollback recrée le point de partage avec
> ces flags ; les ACL du répertoire ne sont pas modifiées.

### REM14 — Service exposé (REVERSIBLE)

- Paramètre : `service` ∈ {`SMBV1`, `TELNET`, `FTP`, `VNC`, `SNMP`, `RTSP`, `PRINTING`}.
- Pré-état : état du service/feature, type de démarrage, socket en écoute, dépendances.
- Refus : service non identifié avec certitude, dépendance métier déclarée, service système
  critique, VNC tiers non catalogué.
- Relecture : service arrêté/désactivé **et** port non en écoute.
- Rollback : type de démarrage et état initiaux.

> **Livraison P6** : sur macOS, seuls `SNMP` et `PRINTING` ont un backend launchd documenté.
> SMBv1, Telnet, FTP, RTSP n'ont pas de service natif ; VNC est déjà couvert par REM05.

### REM16 — Protocoles de découverte (REVERSIBLE)

- Paramètre : `protocol` ∈ {`LLMNR`, `NBT_NS`, `MDNS`, `SMB_SIGNING`}.
- Pré-état : valeur registre/sysctl/plist effective, interface concernée.
- Refus : valeur non lisible, interface non identifiée, politique centrale contraire.
- Relecture : valeur effective après application.
- Rollback : valeur initiale.
- Avertissement : perte de découverte legacy ; aucun redémarrage.

> **Livraison P6** : sur macOS, seul `SMB_SIGNING` est livré via `/etc/nsmb.conf`. LLMNR et
> NBT-NS sont des protocoles Windows ; mDNS est le répondeur Bonjour système et n'est pas une
> cible EC bornée.

### REM17 — UPnP hôte (REVERSIBLE)

- Paramètre : `upnp_host = DISABLED`.
- Périmètre : services UPnP/SSDP de l'hôte uniquement.
- Pré-état : état des services, dépendances, socket.
- Refus : service absent, dépendance métier déclarée.
- Relecture : services arrêtés/désactivés.
- Rollback : état initial.
- Hors périmètre : Wi-Fi, WPS, réseau invité, UPnP du routeur.

### REM19 — Politique USB (REVERSIBLE)

- Paramètre : `policy` ∈ {`BLOCK`, `READ_ONLY`}.
- Pré-état : politique active, périphériques de stockage montés.
- Refus : politique centrale contraire, périphérique système sur bus USB, allowlist absente
  lorsque la politique l'exige.
- Relecture : politique active et périphériques montés conformes.
- Rollback : politique initiale.
- Avertissement : blocage possible de périphériques métier ; l'allowlist et le chiffrement USB
  restent AM.

### REM20 — Extension de navigateur (REVERSIBLE)

- Paramètre : `browser` ∈ {`CHROME`, `EDGE`, `FIREFOX`} + `profile` + `extension_id` exacts.
- Pré-état : extension présente, version, chemin du profil, source d'installation.
- Refus : extension forcée par politique, navigateur ouvert, profil introuvable, extension
  inconnue du catalogue.
- Relecture : extension absente du profil.
- Rollback : réinstallation depuis une source approuvée, jamais automatique.

> **Livraison finale** : REM20 est livrée pour Chrome, Edge et Firefox sur Windows et macOS.
> L’extension est **renommée** en `.aak-disabled`, jamais supprimée ; le rollback la renomme.
> Les extensions forcées par politique sont refusées.

### REM21 — Sauvegarde (MAINTENANCE)

- Paramètre : `target_ref` = cible approuvée (volume externe ou emplacement local autorisé),
  `schedule` borné.
- Pré-état : configuration existante, espace libre, état de chiffrement, dernier backup.
- Refus : cible = volume système, espace insuffisant, cible non approuvée, sauvegarde chiffrée
  sans clé de récupération confirmée.
- Relecture : tâche planifiée active **et** artefact de sauvegarde présent avec digest.
- Rollback : suppression de la tâche et de la configuration ajoutée.
- Hors périmètre : restauration réelle (REM25, AM), rotation de supports.

> **Livraison finale** : REM21 est livrée sur macOS via `tmutil setdestination` vers une cible
> résolue depuis `<Clé A>/ec-backup-targets.json` (`EC-BACKUP-TARGETS.md`), avec relecture de la
> destination, de l’écriture et du dernier backup s’il existe. Le test de restauration reste AM
> (REM25). Sous Windows 11 client, aucun backend de sauvegarde natif : `UNAVAILABLE:7`, repli AM.

### REM22 — Antivirus/EDR (MAINTENANCE)

- Paramètre : `package_ref` = paquet signé pré-positionné sur la Clé A.
- Pré-état : AV/EDR présent, version, état temps réel, compatibilité OS/build.
- Refus : paquet non signé, éditeur inconnu, OS/build non listé, AV concurrent actif non
  désinstallable, absence de désinstalleur.
- Relecture : service actif, version, état temps réel si l'API l'expose.
- Rollback : désinstallation du paquet ; redémarrage éventuel **demandé**, jamais automatique.

> **Livraison P7** : même catalogue que REM07. Windows `.msi` uniquement ; macOS `.pkg` avec
> probe receipt/processus. Le rollback macOS reste explicitement non générique.

### REM23 — Firmware/BIOS/UEFI (AM)

REM23 est **reclassée AM** par D15. Aucun adaptateur constructeur qualifié n'existe, et une
commande firmware générique serait une exécution arbitraire. La fiche AM couvre : constructeur
et modèle exacts, paquet signé, alimentation secteur, batterie, état BitLocker/FileVault,
chemin de récupération, redémarrage demandé et contrôle de version après reprise.

Une reclassification vers EC exigerait un adaptateur par constructeur/modèle, un paquet signé
et une preuve de laboratoire avec chemin de récupération.

---

## 4. Les 10 AM guidées

| ID | Action | Pourquoi AM | Contenu fourni |
|---|---|---|---|
| REM08 | Redémarrer | Aucun redémarrage automatique autorisé (M7) | Prérequis, sauvegarde, contrôle après reprise |
| REM10 | Secure Boot/TPM | Firmware, risque de brique | Procédure constructeur, vérification post-action |
| REM13 | Identifiants par défaut | Secrets | Procédure, contrôle de changement, aucune saisie produit |
| REM15 | Certificats/TLS | Secrets, chaîne de confiance | Inventaire, procédure, vérification |
| REM18 | DHCP/DNS/segmentation | Infrastructure réseau | Procédure, plan de retour, vérification |
| REM23 | Firmware/BIOS/UEFI | Aucun adaptateur constructeur qualifié | Procédure constructeur, modèle exact, récupération |
| REM24 | Quarantaine réseau | Coupure automatique | Procédure manuelle, confirmation, retour |
| REM25 | Restauration réelle | Destructif | Prérequis, sauvegarde, test, retour |
| REM26 | Suppression en lot | Destructif | Périmètre exact, sauvegarde, double contrôle |
| REM27 | Durcissement de parc | Transversal | Plan par lots, fenêtre, retour |

Une AM guidée **n'a aucun chemin d'exécution produit** : pas de bouton, pas de commande
cachée, pas d'appel IPC. Elle produit une procédure, une déclaration et un contrôle de preuve.

> **Livraison P9** : les 10 fiches sont rendues dans le cockpit (`amGuidanceSection`), en
> lecture seule, sans bouton ni événement IPC. Le test UI vérifie l'absence de `button` dans la
> section.

---

## 5. Matrice OS et statut de qualification

Légende : `AV` = `AVAILABLE_VERIFIED`, `IU` = `IMPLEMENTED_UNTESTED` (livré en TEST, non
qualifié), `SD` = `SPECIFIED_NOT_DELIVERED`, `NA` = `NOT_APPLICABLE_WITH_REASON`, `UN` =
`UNAVAILABLE`.

| Action | macOS 27.2.1 | Windows 26H2 | Statut V3 |
|---|---|---|---|
| REM01–REM02, REM04, REM06 | AV / best-effort selon `ACCEPTANCE-PRODUCTION.md` §4 | AV / best-effort selon §4 | Existant, à rejouer |
| REM03 | IU (`defaults`, compte local) | IU (`InactivityTimeoutSecs`) | Verrouillage de session |
| REM05 | IU (partage d’écran) | IU (registre + pare-feu RDP) | RDP Windows |
| REM07 | IU (`.pkg`) | IU (`.msu`/`.msi`) | Catalogue + signature |
| REM09 | UN — secure token/MDM requis, repli AM | IU (BitLocker + RecoveryKey) | Windows livré |
| REM11 | IU (`pwpolicy`) | IU (`Get-LocalUser`) | Livré, garde dernier admin |
| REM12 | IU (`sharing`, flags complets) | IU (`Remove-SmbShare` + ACL) | Les deux OS |
| REM14 | IU (SNMP/imprimante) | IU (6 services) | VNC refusé |
| REM16 | IU (signature SMB) | IU (LLMNR/NBT-NS/mDNS/SMB) | macOS limité à SMB |
| REM17 | NA — pas de service UPnP hôte natif | IU | Windows livré |
| REM19 | UN — pas de politique globale supportée | IU (BLOCK/READ_ONLY) | Allowlist AM |
| REM20 | IU (Chrome/Edge/Firefox) | IU (Chrome/Edge/Firefox) | Renommage réversible |
| REM21 | IU (`tmutil` + artefact) | UN — client sans backend | Time Machine macOS |
| REM22 | IU (`.pkg`) | IU (`.msi`) | Catalogue + signature |

**Une ligne `SD` n'est pas une EC disponible.** L'UI affiche « spécifiée, non livrée » et
propose l'AM correspondante. Une ligne `IU` est livrée en TEST mais reste refusée en
PRODUCTION tant que la preuve de laboratoire n'existe pas. Aucune commande improvisée ne comble
l'absence d'adaptateur.

---

## 6. Ce que ce registre ne décide pas

- Les commandes exactes, chemins, clés de registre et API : ils appartiennent aux adaptateurs
  qualifiés et à leurs tests.
- Les seuils non arbitrés (taille maximale, timeout, délai de vérification) : port `POLICY`,
  `POLICY_UNRESOLVED` en PRODUCTION tant qu'ils ne sont pas fixés.
- La qualification d'une build ou d'une édition OS : elle exige une preuve de laboratoire.
- Le sort de POST-PILOTE (chiffrement au repos, H04-A, Alfred complet, règles
  R02/H11/R10/R24, rétention). L'étape 9 et la licence 365 j sont dans R6 (D20).

---

## 7. Invariants non négociables

1. Cible exacte et paramètres typés ; aucun wildcard, aucune commande shell libre.
2. Approbation à usage unique liée au digest du pré-état.
3. Pré-état lu avant écriture ; relecture indépendante après écriture.
4. `SUCCESS_VERIFIED` exige la relecture de la condition, jamais le seul code retour.
5. Rollback défini avant exécution ; `IRREVERSIBLE` annoncé comme tel.
6. Aucun rejeu après `UNKNOWN`/`COMMIT_UNKNOWN` ; réconciliation explicite.
7. Aucun redémarrage automatique.
8. Aucun secret dans l'UI, les logs, les snapshots, le rapport ou la sauvegarde `B`.
9. Politique centrale non contournée ; refus explicite si elle s'oppose à l'action.
10. Un composant `SIMULATED` est refusé en PRODUCTION.
11. Une EC non qualifiée sur l'OS/build reste `BLOCKED` et propose l'AM.
12. La collecte initiale (`BASELINE_CLOSED`) reste un prérequis de toute correction.

---

## 8. Critères de sortie Q1–Q5

### Q1 — Harnais de qualification

- [ ] Pré-état, post-état et relecture indépendante génériques.
- [ ] Tests : succès, déjà conforme, cible absente, politique centrale, élévation refusée,
      timeout, rollback, rejeu interdit, `UNKNOWN`.
- [ ] Windows d'abord, puis macOS.

### Q2 — Adaptateurs

- [ ] Un adaptateur par action et par paramètre, pas de wildcard.
- [ ] Commandes absolues, arguments typés, parsing strict, sortie bornée.
- [ ] Ordre : REM16 → REM19 → REM14 → REM12 → REM20 → REM11 → REM17 → REM07 → REM21 →
      REM22.

### Q3 — Produit et UI

- [ ] Badge `EC · réversible / maintenance / irréversible`.
- [ ] Paramètre exact affiché avant confirmation.
- [ ] Confirmation à usage unique liée au digest du pré-état.
- [ ] Avertissements métier et alternatives AM.
- [ ] Aucun bouton d'exécution pour les 10 AM.
- [ ] Clé de récupération via `SECRET_UI` uniquement.

### Q4 — Acceptance

- [ ] Machines jetables et VM ; aucun test destructif hors laboratoire.
- [ ] Preuve par action, OS, build et architecture.
- [ ] Relecture et rollback prouvés.
- [ ] Revue Security.

### Q5 — Catalogue et rapport

- [ ] Catalogue, manifeste de capacités, matrice et registre des écarts alignés sur 17/10/0.
- [ ] Rapport : `EC vérifiée` ≠ `AM déclarée` ≠ `non retenue`.
- [ ] Aucune régression sur REM01–REM06.
