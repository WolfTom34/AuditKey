# Catalogue complet des commandes d’audit — V1 consolidée

## 1. Objet et statut

Ce document définit le catalogue fonctionnel des contrôles exécutés par Alliance Audit Key en V1. Il couvre l’audit du réseau interne et l’audit local des postes inclus dans le périmètre autorisé.

Le catalogue est une spécification de collecte et de qualification technique. Il produit des faits, des constats et des recommandations priorisées. Il ne réalise pas, à lui seul, une analyse de risques complète EBIOS Risk Manager et ne prétend pas démontrer une compromission.

Il ne constitue ni le moteur de règles, ni le catalogue de remédiations, ni la politique de sécurité complète.

Cette version consolide le document final en réintégrant des contraintes structurantes des documents antérieurs. Elle ne vaut pas confirmation de l’existence ou du fonctionnement d’une implémentation. Les méthodes candidates conservées en annexe ne sont pas transformées en commandes définitivement retenues.

## 2. Principes non négociables

### 2.1 Conditions d’exécution

- L’audit s’exécute localement, sans dépendre d’Internet pendant la mission.
- La clé physique, le dossier d’audit valide et les autorisations requises conditionnent l’exécution.
- Aucune installation persistante n’est réalisée sur les postes audités.
- Les opérations sont en lecture seule, non destructives, limitées en débit et en durée.
- Les commandes de constat n’écrivent rien sur le disque du client.
- Aucun scan actif ne commence avant le verrou de périmètre.
- Les réseaux publics, partagés ou ambigus sont refusés.

### 2.2 Actions interdites

Le produit ne réalise pas de :

- bruteforce ou attaque par dictionnaire ;
- capture d’identifiants ;
- transfert de données ;
- impression ;
- montage de partage ;
- restauration ;
- modification silencieuse ;
- exploitation de vulnérabilité ou test de compromission.

Les limites particulières de chaque contrôle s’appliquent en complément de ces interdictions.

### 2.3 Gestion des échecs

Un contrôle indisponible, ambigu ou privé des droits nécessaires produit `unknown` ou `partial_v1`, jamais une conclusion par défaut.

Un échec de collecte est tracé avec sa cause et ne doit pas interrompre la session. Une collecte échouée ne doit pas être interprétée comme une absence d’exposition.

Le refus d’élévation entraîne un mode dégradé visible pour les contrôles concernés, sans annuler la session.

### 2.4 Décision et accompagnement

Les décisions, priorités et scores sont calculés par le moteur de règles déterministe.

Alfred explique les actions, les limites et les suites possibles. Il accompagne l’utilisateur sans modifier le verdict.

## 3. Acteurs et autorisations

| Rôle | Responsabilité |
|---|---|
| Dirigeant | Valide le dossier, le périmètre, les personnes informées et l’autorisation d’audit. |
| Auditeur | Lance les phases, confirme les équipements, consulte les constats et enregistre les décisions de traitement. |
| Produit | Vérifie l’état de la clé, le périmètre, les prérequis et la traçabilité ; exécute les contrôles autorisés. |
| Alfred | Explique l’action, ses limites et les suites possibles ; il ne décide pas du constat. |

## 4. États normalisés

| État | Définition |
|---|---|
| `supported_v1` | Contrôle exécutable et résultat exploitable avec une source fiable. |
| `partial_v1` | Contrôle exécutable mais couverture ou fiabilité limitée. |
| `unknown` | Information insuffisante, refus de privilège, source indisponible ou résultat ambigu. |
| `not_supported_v1` | Contrôle hors périmètre V1. |
| `declarative_v1` | Élément documenté par preuve ou déclaration tracée, non vérifié automatiquement. |
| `exposed` | Exposition ou configuration non conforme observée selon une règle explicite. |
| `not_exposed` | Contrôle réalisé sans exposition observée dans le périmètre testé. |

La liste ci-dessus conserve celle du document final.

### 4.1 Non-applicabilité

Un contrôle peut être non applicable au système concerné, comme l’UAC hors Windows.

Le catalogue initial utilisait la valeur `not_applicable`, absente de la liste normalisée du document final. Cette consolidation conserve l’information de non-applicabilité sans imposer son ajout comme nouvel état normalisé.

La représentation technique de cette information n’est pas fixée par le présent document.

## 5. Socle technique et capacités autorisées

### 5.1 Organisation multi-OS

Le catalogue prévoit un binaire par OS à partir d’une base commune, avec sélection conditionnelle des méthodes natives selon le système.

Les constats hôte reposent sur les commandes, API et capacités natives disponibles sur Windows, macOS ou Linux.

Les capacités réseau peuvent être implémentées directement dans le binaire plutôt que reposer sur des commandes shell externes.

### 5.2 Socle réseau

La couche réseau repose sur des protocoles standards et des sockets natives, sans pilote de capture.

Les capacités prévues sont :

- lecture des interfaces, adresses IP et tables de routage locales ;
- découverte ARP locale sans pilote ;
- ICMP Echo borné en complément ;
- observation des annonces mDNS, NetBIOS et SSDP/UPnP ;
- scan TCP-connect par connexions standards sans privilège spécial ;
- sondes UDP ciblées et bornées sur DNS, SNMP et les autres services explicitement retenus ;
- lecture de bannières applicatives ;
- sondes TLS ;
- requêtes HTTP minimales.

Ces capacités restent soumises au verrou de périmètre et aux limites propres à chaque contrôle.

### 5.3 Référentiels locaux

L’enrichissement constructeur s’appuie sur une table OUI embarquée.

La correspondance CVE utilise une base embarquée datée et versionnée. La fin de support utilise une table EOL embarquée datée et versionnée.

Aucune correspondance approximative ne doit être présentée comme une vulnérabilité établie.

## 6. Séquence de la mission

1. Activation : vérification de la clé, du dossier, des rôles et des autorisations.
2. Verrou de périmètre : détection du sous-réseau ; refus des environnements publics, partagés ou ambigus ; journalisation du périmètre retenu.
3. Phase réseau : découverte, cartographie, contrôles R-01 à R-24 et rapport intermédiaire.
4. Confirmation des actifs : rapprochement entre équipement observé, adresse MAC de l’interface active, nom réseau et confirmation physique par l’auditeur.
5. Phase hôte : lancement sur chaque poste inclus ; élévation administrative seulement lorsque nécessaire ; contrôles H-01 à H-26.
6. Qualification : normalisation des faits, application des règles, priorisation et génération du plan d’action.
7. Restitution : rapport interne détaillé et version partageable expurgée ; couverture, exclusions et réserves affichées.
8. Suivi : statut des corrections, contrôle ciblé de vérification et comparaison dans le temps.

## 7. Phase réseau — prérequis, inventaire et preuves

### 7.1 Détermination du périmètre

La détection des sous-réseaux s’appuie sur la lecture des interfaces réseau locales, des adresses IP et des tables de routage.

La qualification du réseau et sa comparaison au périmètre déclaré sont réalisées localement.

Le produit limite le scan aux plages privées confirmées.

### 7.2 Journalisation du consentement et du périmètre

Le consentement et le périmètre retenu sont journalisés dans le dossier d’audit sur la clé, et non sur le disque du poste audité.

Cette précision porte sur les éléments explicitement désignés dans le catalogue initial. Le présent document ne lui ajoute pas une règle générale de destination de toutes les preuves.

### 7.3 Découverte et inventaire

La découverte utilise ARP comme source locale principale, ICMP comme complément, et les annonces mDNS, NetBIOS ou SSDP lorsqu’elles sont disponibles.

Les éléments d’inventaire observés sont :

- l’adresse IP ;
- l’adresse MAC ;
- le constructeur OUI ;
- le nom réseau éventuel ;
- les services accessibles ;
- la date d’observation.

### 7.4 Preuves réseau

Chaque contrôle conserve seulement la preuve nécessaire :

- adresse de l’actif ;
- port ou protocole ;
- réponse minimale ;
- règle déclenchée ;
- horodatage ;
- niveau de confiance ;
- limite d’interprétation.

Les contenus métier, données de partage, flux vidéo et secrets ne sont pas collectés.

## 8. Contrôles réseau

Les fiches suivantes conservent les objectifs, méthodes, résultats et limites du document final. Les deux compléments issus de la version validée sont l’autorisation explicite du couple testé en R-02 et le statut `partial_v1` de R-24.

### R-01 — Partages SMB accessibles sans mot de passe

- Objectif : identifier un partage ou une énumération SMB accessible anonymement.
- Méthode : négociation SMB sur TCP 445 et session nulle strictement limitée.
- Exposition : session anonyme donnant accès à une ressource ou à une énumération non triviale.
- Limites : aucune écriture, lecture de fichiers, téléchargement ou authentification par mot de passe.
- Statut : `supported_v1` sous réserve de l’implémentation SMB embarquée.

### R-02 — Identifiants par défaut sur interface d’administration

- Objectif : détecter une interface d’administration accessible avec un identifiant par défaut précisément connu.
- Méthode : identification préalable par en-têtes HTTP, titre, certificat ou bannière ; un seul couple connu, explicitement autorisé et strictement associé au fabricant ou modèle identifié.
- Exposition : accès d’administration réellement obtenu.
- Limites : aucun essai si l’identification est insuffisante ; aucun dictionnaire, aucune répétition, aucun secret enregistré ou affiché.
- Statut : `supported_v1` pour les équipements et interfaces reconnus.

### R-03 — Base de données exposée sans authentification

- Objectif : détecter un service de données renvoyant une information utile sans authentification.
- Cibles : MySQL/MariaDB 3306, SQL Server 1433, PostgreSQL 5432, MongoDB 27017, Redis 6379, Elasticsearch/OpenSearch 9200.
- Méthode : connexion protocolaire minimale et requête de santé, version ou métadonnée non intrusive.
- Exposition : information utile retournée sans authentification.
- Limites : aucun identifiant, jeton, contenu métier, création, modification ou suppression.

### R-04 — Bureau à distance RDP exposé

- Objectif : établir l’accessibilité d’un service RDP depuis le réseau audité.
- Méthode : connexion TCP 3389 puis négociation RDP minimale.
- Exposition : service RDP accessible dans le périmètre.
- Limites : aucune tentative de compte, aucune ouverture de session.

### R-05 — Telnet actif

- Objectif : détecter un service Telnet accessible.
- Méthode : connexion TCP 23 et lecture de bannière ou négociation minimale.
- Exposition : bannière ou négociation Telnet confirmée.
- Limites : aucune authentification.

### R-06 — FTP anonyme

- Objectif : détecter l’acceptation d’une authentification anonyme.
- Méthode : connexion TCP 21, commande `USER anonymous`, arrêt immédiat.
- Exposition : acceptation de l’accès anonyme.
- Limites : aucun listage, transfert, dépôt ou suppression.

### R-07 — VNC non protégé

- Objectif : détecter un serveur VNC annonçant l’absence d’authentification.
- Méthode : négociation RFB minimale sur TCP 5900.
- Exposition : méthode de sécurité « aucune » annoncée.
- Limites : aucune ouverture de session ni interaction graphique.

### R-08 — SNMP avec communauté publique

- Objectif : détecter la réponse à la communauté `public`.
- Méthode : une requête UDP 161 bornée pour une métadonnée système minimale.
- Exposition : réponse SNMP valide avec la communauté `public`.
- Limites : aucun parcours MIB étendu, aucune modification.

### R-09 — Flux RTSP accessible

- Objectif : identifier un service RTSP répondant sans authentification.
- Méthode : requête `OPTIONS` sur TCP 554, puis arrêt.
- Exposition : réponse RTSP valide sans authentification.
- Limites : aucune lecture, capture ou conservation de flux.

### R-10 — Imprimante réseau non sécurisée

- Objectif : identifier un service d’impression ou d’administration accessible sans authentification.
- Méthode : lecture de bannières TCP 9100 et de paramètres web accessibles publiquement.
- Exposition : interface ou service accessible sans authentification selon la règle associée.
- Limites : aucun document n’est envoyé à l’impression.

### R-11 — Export NFS exposé

- Objectif : identifier un export NFS listé ou accessible.
- Méthode : interrogation RPC/NFS limitée sur 2049.
- Exposition : export répertorié ou accessible sans authentification.
- Limites : aucun montage ni lecture de fichiers.

### R-12 — SSH mal configuré

- Objectif : identifier une configuration SSH faible visible avant authentification.
- Méthode : bannière et négociation pré-authentification sur TCP 22.
- Exposition : version obsolète selon la base embarquée ou authentification par mot de passe autorisée, selon la règle applicable.
- Limites : aucun compte ni mot de passe testé ; l’autorisation de mot de passe est un indicateur de configuration, pas une compromission.

### R-13 — TLS faible ou certificat expiré

- Objectif : identifier un certificat expiré, une version TLS interdite ou une configuration cryptographique faible.
- Méthode : négociation TLS ; lecture du certificat, des dates, protocoles et suites proposées.
- Exposition : règle cryptographique explicite déclenchée.
- Limites : l’outil décrit la configuration observée, sans déchiffrer les échanges.

### R-14 — UPnP actif

- Objectif : identifier une annonce UPnP/SSDP.
- Méthode : exploitation des annonces SSDP observées passivement.
- Exposition : annonce de service UPnP par un équipement.
- Limites : aucune annonce observée entraîne `unknown`, pas `not_exposed`.

### R-15 — En-têtes Web insuffisants

- Objectif : détecter l’absence d’en-têtes de sécurité définis par la politique embarquée.
- Méthode : requête HTTP `HEAD` ou `GET` minimale, sans authentification.
- Exposition : en-tête attendu absent.
- Limites : pas d’exploration applicative ni de formulaire.

### R-16 — Version de service détectée

- Objectif : identifier produit et version lorsqu’ils sont fournis de manière fiable.
- Méthode : bannière ou réponse protocolaire minimale.
- Résultat : version fiable ou service identifié.
- Limites : toute version ambiguë reste `unknown`.

### R-17 — Correspondance CVE locale

- Objectif : associer une version fiable à une vulnérabilité de la base CVE embarquée.
- Méthode : correspondance déterministe entre produit, version et base datée/versionnée.
- Exposition : correspondance explicite uniquement.
- Limites : aucune attribution par approximation ; version absente ou ambiguë = `unknown`.

### R-18 — Classification des appareils

- Objectif : proposer le type probable d’un actif.
- Méthode : croisement OUI MAC, ports, services, annonces mDNS/NetBIOS/SSDP et bannières.
- Résultat : type probable et niveau de confiance.
- Limites : aucune classification ne vaut identité certaine.

### R-19 — Appareil inconnu ou inattendu

- Objectif : rapprocher l’inventaire observé du parc déclaré.
- Méthode : comparaison des actifs observés et déclarés, avec confirmation physique par l’auditeur si nécessaire.
- Résultat : `à identifier`, `à qualifier`, `confirmé` ou `exclu`.
- Limites : une adresse MAC identifie une interface réseau, pas automatiquement le poste entier.

### R-20 — Surface LLMNR, NBT-NS ou mDNS

- Objectif : vérifier si une réponse potentiellement usurpable peut être observée.
- Méthode : requête sur un nom aléatoire non lié à un actif réel ; observation de la réponse.
- Exposition : surface d’usurpation observée.
- Limites : aucun empoisonnement, aucune réponse aux postes, aucune capture d’identifiants.

### R-21 — DHCP ou DNS rogue

- Objectif : identifier une réponse DHCP/DNS non conforme au référentiel validé.
- Méthode : requête de test et comparaison aux serveurs attendus.
- Exposition : réponse ne correspondant pas au référentiel validé.
- Limites : aucun changement de bail ou de configuration DNS ; référentiel absent = `unknown`.

### R-22 — Segmentation invités ou IoT

- Objectif : vérifier l’isolation entre segments explicitement autorisés.
- Méthode : test d’accessibilité entre une source et une cible représentatives, déclarées et autorisées.
- Exposition : accessibilité interdite par la politique de segmentation.
- Limites : aucun franchissement hors périmètre ; aucun test vers une cible non validée.

### R-23 — Signature SMB désactivée

- Objectif : déterminer si le serveur impose la signature SMB.
- Méthode : négociation SMB pré-authentification.
- Exposition : signature non requise selon la réponse de capacité.
- Limites : aucun relais d’authentification ; dépend de l’implémentation SMB embarquée.

### R-24 — Sécurité Wi-Fi observée

- Objectif : constater le chiffrement et les paramètres accessibles du réseau Wi-Fi auquel l’hôte d’audit est connecté.
- Méthode : API Wi-Fi native de l’hôte ; test de séparation invité seulement si le réseau invité est déclaré et accessible.
- Résultat : chiffrement et informations accessibles ; WPS `unknown` sans source fiable.
- Limites : l’état d’un point d’accès ne permet pas d’inférer celui de tous les points d’accès.
- Statut : `partial_v1`.

## 9. Phase hôte — prérequis et preuves

Le collecteur audite uniquement la machine sur laquelle la clé est exécutée.

Il peut demander une élévation administrative lorsqu’un contrôle le requiert. Un refus ou une impossibilité bascule les contrôles concernés en mode dégradé et les rend `partial_v1` ou `unknown`, sans annuler la session.

Dans ce document, cette élévation administrative nécessaire à la collecte se distingue de l’obtention de privilèges par exploitation, qui reste hors périmètre. Cette clarification ne crée pas une nouvelle capacité : elle distingue les deux situations présentes dans le document final.

La preuve hôte se limite à :

- la valeur de configuration ;
- la source locale ;
- l’horodatage ;
- le niveau de confiance ;
- l’erreur éventuelle.

Les mots de passe, hash, contenus de documents, historiques de navigation, favoris, cookies, contenus de profils et données personnelles non nécessaires ne sont pas collectés.

## 10. Contrôles hôte

Les fiches suivantes conservent les informations du document final. L’identifiant des extensions est réintroduit dans H-24 conformément à la version validée.

### H-01 — Version du système

- Objectif : relever la version locale du système d’exploitation.
- Sources : API/registre Windows, `sw_vers` macOS, `/etc/os-release` Linux.
- Statut : `supported_v1`.

### H-02 — Fin de support du système

- Objectif : déterminer si la version observée est dans la période de support.
- Méthode : comparaison avec une table EOL embarquée, datée et versionnée.
- Statut : `supported_v1`.

### H-03 — Redémarrage en attente

- Objectif : relever les indicateurs locaux de redémarrage requis.
- Sources : indicateurs registre Windows ; `/var/run/reboot-required` lorsqu’il existe sous Linux.
- Statut : Windows/Linux `supported_v1` ; macOS `unknown` par défaut.

### H-04 — État local des mises à jour

- Objectif : constater uniquement l’état et l’historique local accessibles hors Internet.
- Méthode : sources locales disponibles, sans requête de recherche auprès d’un éditeur ou dépôt distant.
- Statut : `partial_v1`.
- Limites : le rapport ne dit pas « poste à jour » sans preuve locale explicite.

### H-05 — Pare-feu local

- Objectif : relever l’état du pare-feu par profil ou mécanisme local.
- Sources : `Get-NetFirewallProfile`, `socketfilterfw`, `ufw` ou `firewalld` selon l’OS.
- Statut : `supported_v1` si la source est disponible.

### H-06 — Antivirus ou EDR présent et actif

- Objectif : constater la présence et l’état d’une protection reconnue par les sources locales.
- Sources : Microsoft Defender/Security Center local sous Windows ; sources système ou produit disponibles ailleurs.
- Statut : Windows `supported_v1` ; macOS/Linux `partial_v1`.
- Limites : absence de détection hors Windows ne vaut jamais absence de protection.

### H-07 — Protection temps réel et signatures

- Objectif : relever l’état de protection temps réel et des signatures lorsqu’il est localement exposé.
- Statut : Windows `supported_v1` ; macOS/Linux `partial_v1`.
- Limites : les informations non exposées restent `unknown`.

### H-08 — Chiffrement du disque système

- Objectif : vérifier l’état de chiffrement du volume système.
- Sources : BitLocker, FileVault, LUKS/équivalent.
- Statut : Windows/macOS `supported_v1` ; Linux `partial_v1`.
- Limites : le contrôle ne juge pas la qualité de la gestion des clés.

### H-09 — Démarrage sécurisé et puce matérielle

- Objectif : relever séparément Secure Boot et la présence/l’état accessible de la puce TPM ou Secure Enclave.
- Sources : `Confirm-SecureBootUEFI`, informations TPM locales, API Apple, `mokutil --sb-state`.
- Statut : Secure Boot selon compatibilité ; puce matérielle `partial_v1`.

### H-10 — Administrateurs locaux

- Objectif : identifier les membres des groupes d’administration locale.
- Sources : groupes locaux Windows, groupe admin macOS, `sudo`/`wheel` Linux.
- Statut : `supported_v1`.
- Limites : seules les métadonnées nécessaires sont conservées.

### H-11 — Comptes sans mot de passe

- Objectif : relever les politiques locales indiquant l’absence de mot de passe.
- Sources : métadonnées Windows, `pwpolicy` si exploitable, `passwd -S` et `shadow` avec élévation.
- Statut : Windows/Linux `supported_v1` ; macOS `partial_v1`.
- Limites : aucun mot de passe ou hash n’est lu ni stocké.

Note de fidélité documentaire : la mention de `shadow` et l’interdiction de lecture des hash sont toutes deux présentes dans le document final. Elles sont conservées sans inventer une méthode permettant de les concilier. Cette reprise ne constitue donc pas une approbation technique d’une lecture de `shadow`.

### H-12 — Mot de passe sans expiration

- Objectif : relever les comptes locaux dont la politique de mot de passe n’expire pas.
- Sources : `Get-LocalUser`, `pwpolicy`, `chage -l`.
- Statut : `supported_v1` sous réserve des droits.

### H-13 — Compte invité actif

- Objectif : relever l’état du compte invité local.
- Statut : Windows `supported_v1` ; macOS/Linux `partial_v1`.

### H-14 — Verrouillage de session

- Objectif : vérifier l’existence et le délai de verrouillage local.
- Sources : registre/GPO Windows, préférences macOS, source dépendante de l’environnement graphique Linux.
- Statut : Windows/macOS `supported_v1` ; Linux `partial_v1`.

### H-15 — UAC Windows

- Objectif : relever l’état du contrôle de compte utilisateur Windows.
- Source : paramètre `EnableLUA`.
- Statut : Windows `supported_v1` ; non applicable ailleurs.

### H-16 — Ports en écoute

- Objectif : inventorier les sockets locaux en écoute.
- Sources : IP Helper Windows et tables de sockets locales macOS/Linux.
- Preuve : protocole, adresse locale, port et processus/service uniquement si l’OS l’expose.
- Statut : `supported_v1`.

### H-17 — Partages exposés par le poste

- Objectif : relever l’existence et le type des partages locaux.
- Sources : `Get-SmbShare`, partage macOS, exports SMB/NFS Linux.
- Statut : `supported_v1` si source présente.
- Limites : aucun contenu de partage n’est lu.

### H-18 — Connexions sortantes actives

- Objectif : produire un instantané des connexions réseau du poste.
- Méthode : tables locales de sockets.
- Statut : `supported_v1`.
- Limites : aucune connexion n’est qualifiée comme légitime ou suspecte sans référentiel validé.

### H-19 — Historique de supports USB

- Objectif : relever les indices locaux de supports USB précédemment branchés.
- Sources : registre USBSTOR, numéro de série et dates disponibles sous Windows.
- Statut : Windows `supported_v1` ; macOS/Linux `not_supported_v1`.
- Limites : l’historique ne constitue pas une preuve complète d’usage ou de copie.

### H-20 — Politique USB

- Objectif : relever les mécanismes locaux de blocage ou de chiffrement des supports USB.
- Sources : GPO/registre Windows, profils macOS, règles `udev` Linux.
- Statut : Windows `supported_v1` ; macOS/Linux `partial_v1`.

### H-21 — Traces d’accès depuis un support externe

- Objectif : relever des indices limités d’accès à des fichiers depuis un support externe.
- Sources : Jump Lists et éléments récents Windows.
- Statut : Windows `partial_v1` ; macOS/Linux `not_supported_v1`.
- Limites : aucun contenu ni nom complet de document personnel n’est collecté ; ce contrôle n’est pas une DLP.

### H-22 — Logiciels installés

- Objectif : inventorier les logiciels et paquets installés.
- Sources : registre Uninstall/WMI Windows, Applications/`pkgutil` macOS, `dpkg` ou `rpm` Linux.
- Statut : `supported_v1`.

### H-23 — Logiciels vulnérables

- Objectif : faire correspondre un logiciel et une version certains à la base CVE embarquée.
- Statut : `supported_v1` lorsque l’identification est fiable ; sinon `unknown`.
- Limites : aucune correspondance approximative ne devient une vulnérabilité déclarée.

### H-24 — Navigateurs et extensions

- Objectif : relever les extensions de navigateurs présentes, leur identifiant, leur version et leur état d’activation.
- Données : identifiant, version et activation seulement.
- Statut : `partial_v1`.
- Limites : aucun historique, favori, cookie, contenu de profil ou donnée de navigation n’est collecté.

### H-25 — Sauvegarde configurée

- Objectif : relever l’existence d’une configuration locale de sauvegarde.
- Sources : tâches planifiées/Windows Backup, Time Machine `tmutil`, outils ou fichiers locaux Linux.
- Statut : Windows/macOS `supported_v1` ; Linux `partial_v1`.
- Limites : une sauvegarde configurée ne prouve ni son exécution ni sa restaurabilité.

### H-26 — Test de restauration vérifié

- Objectif : documenter l’existence d’une preuve de test de restauration.
- Méthode : preuve locale explicite ou déclaration structurée, tracée et attribuée.
- Statut : `declarative_v1`.
- Limites : aucune restauration n’est lancée par le produit.

## 11. Règles de qualification et de restitution

- Un constat technique est distinct d’un risque métier et d’une compromission.
- Les limites de chaque contrôle sont affichées dans le rapport.
- Les conclusions précisent la couverture réelle, les exclusions et les éléments `unknown`.
- Une absence de détection ne vaut pas absence de protection lorsque la source est insuffisante.
- Un équipement observé n’est pas automatiquement identifié ; l’auditeur valide le rapprochement avec le poste physique.
- Les contrôles sensibles vérifient une surface de risque, pas une exploitation réelle.
- Une correction proposée peut être appliquée, différée, refusée ou marquée à vérifier.
- Aucune correction automatique silencieuse n’est permise.
- Une correction déclarée terminée fait l’objet d’un contrôle ciblé avant d’être considérée comme vérifiée.
- Le rapport distingue les faits observés, les limites de couverture, les écarts, les décisions et les actions à vérifier.
- Le rapport produit une vue interne détaillée et une version partageable expurgée des éléments sensibles.

## 12. Cohérence avec le parcours utilisateur

| Étape du parcours | Contribution du catalogue |
|---|---|
| Déclarations et verrou | Le périmètre est autorisé, granularisé et verrouillé avant action active. |
| Phase 1 — Réseau | Les contrôles R-01 à R-24 construisent l’inventaire, les constats réseau et la cartographie. |
| Confirmation des actifs | L’auditeur valide physiquement les rapprochements nécessaires ; l’incertitude reste visible. |
| Phase 2 — Postes | Les contrôles H-01 à H-26 produisent les constats locaux poste par poste. |
| Rapport | Les faits sont qualifiés, priorisés et accompagnés de limites de couverture. |
| Suivi | Les actions et vérifications ciblées permettent de constater la progression. |

## 13. Positionnement EBIOS RM V1

Le catalogue fournit un socle de faits techniques, de niveaux de couverture et de mesures de réduction d’exposition.

Il est compatible avec l’usage d’EBIOS RM pour éclairer l’appréciation des scénarios, mais ne constitue pas une analyse EBIOS RM complète en V1.

## 14. Hors périmètre V1

- Analyse de trafic par capture de paquets bruts ou pilote.
- Susceptibilité MITM de type ARP spoofing.
- Empoisonnement ou relais d’authentification effectif.
- Scan SYN furtif et empreinte fine d’OS.
- Exploitation de vulnérabilité, obtention de privilèges par exploitation ou test de compromission.
- Bruteforce et attaques par dictionnaire.
- Audit complet de politiques organisationnelles, de prestataires, de continuité, de sécurité physique ou de sensibilisation.

Les sujets organisationnels relèvent d’un questionnaire, d’une revue documentaire ou d’une expertise séparée.

L’exclusion relative à l’obtention de privilèges par exploitation ne concerne pas l’élévation administrative nécessaire aux contrôles hôte prévue à la section 9.

## 15. Annexe — Précisions techniques conservées des versions antérieures

### 15.1 Statut de l’annexe

Cette annexe conserve des commandes et sources citées dans le catalogue initial, sans modifier les méthodes fonctionnelles, les statuts ou les limites du document final.

Ces éléments restent des méthodes candidates ou des indications de source. Leur présence ne signifie pas qu’une commande exacte a été définitivement choisie, qu’elle est disponible sur tous les environnements ou que son implémentation a été confirmée.

L’annexe ne réintroduit pas les couvertures que les versions ultérieures ont explicitement exclues.

### 15.2 Commandes et sources complémentaires

| Contrôle | OS | Précision conservée du catalogue initial |
|---|---|---|
| H-01 | Windows | `ver`, registre ou API système. |
| H-04 | Windows | `Microsoft.Update.Session` ou historique local équivalent ; sous la contrainte d’absence de recherche distante de H-04. |
| H-04 | Linux | Bases de paquets locales uniquement. |
| H-05 | Linux | `ufw status` ou interrogation d’état de `firewalld` ; pas de nouvelle invocation exacte imposée ici. |
| H-06/H-07 | Windows | `Get-MpComputerStatus`. |
| H-06 | macOS | `system_profiler` et sources locales équivalentes, avec la couverture partielle prévue. |
| H-08 | Windows | `manage-bde` ou `Get-BitLockerVolume`. |
| H-08 | macOS | `fdesetup status`. |
| H-08 | Linux | `lsblk` et `cryptsetup`. |
| H-10 | Windows | `Get-LocalGroupMember`, groupe administrateurs identifié par SID. |
| H-10 | macOS | `dscl`, groupe admin. |
| H-10 | Linux | `getent group`, groupes `sudo` ou `wheel`. |
| H-11 | Windows | `net user`, WMI ; sous les exclusions de données de H-11. |
| H-13 | Windows | `Get-LocalUser Guest`, tel que mentionné dans le catalogue initial. |
| H-14 | macOS | `defaults` / screensaver. |
| H-17 | macOS | `sharing`. |
| H-17 | Linux | `smb.conf`, `exports` ou équivalents. |
| H-22 | Linux | `dpkg` ou `rpm -qa`. |

Ces indications sont reprises du premier catalogue, sans ajout de commandes externes aux sources.

## Traçabilité documentaire

Documents sources :

- `catalogue-commandes-audit-v1-complet.md` : référence finale.
- `catalogue-commandes-audit-v1.md` : contraintes structurantes et méthodes candidates.
- `catalogue-commandes-audit-v1-valide.md` : décisions de conception consolidées.

La vérification effectuée est une comparaison des textes fournis, pas une validation technique des protocoles ou des commandes.

| Vérification | Résultat de cette réécriture |
|---|---|
| Conservation du catalogue | R-01 à R-24 et H-01 à H-26 sont présents. |
| Conservation de la référence finale | Objectifs, méthodes, limites, statuts, parcours et restitution sont conservés. |
| Réintégrations structurantes | Contraintes natives et multi-OS, socle réseau, table OUI embarquée, absence d’écriture par les commandes, journalisation du consentement/périmètre, poursuite après échec, autorisation R-02, statut R-24 et identifiant H-24. |
| Non-applicabilité | Mention conservée ; aucun nouveau schéma technique imposé. |
| Élévation | Ambiguïté de rédaction explicitée, sans nouvelle capacité. |
| Commandes anciennes | Conservées comme candidates, sans promotion en choix validés. |
| Destination des preuves | Aucune généralisation à toutes les preuves ajoutée. |
| Exigences nouvelles | Aucun timeout chiffré, seuil, plafond, campagne de tests ou matrice de compatibilité inventé. |
| Ambiguïtés techniques des sources | Non corrigées silencieusement ; la tension de H-11 est signalée explicitement. |

Cette version reste une consolidation documentaire des sources, et non une nouvelle spécification d’implémentation.
