# Audit de sécurité — Parcours utilisateur V3

Version consolidée
@Tom

## Objet du document

Ce document décrit l'expérience utilisateur complète de l'audit de sécurité, depuis la commande jusqu’au suivi post-audit. Deux rôles principaux interviennent : le dirigeant, qui commande, autorise et cadre l'audit, et l'auditeur de sécurité, qui exécute l'audit opérationnel avec l'appui d'Alfred, l'accompagnant conversationnel.

Le document reste volontairement centré sur le parcours utilisateur. Il ne remplace ni la spécification technique détaillée, ni la politique de sécurité, ni la documentation juridique, mais il doit être assez précis pour servir de backbone commun entre produit, design et technique.

## Vue d’ensemble

| Étape | Acteur principal | Objet | Résultat attendu |
| --- | --- | --- | --- |
| 1. Commande | Dirigeant | Achat, signature, rattachement contractuel | Dossier d’audit créé et rattaché à la clé |
| 2. Préparation | Dirigeant | Information interne et préparation du périmètre | Périmètre humain et matériel préparé |
| 3. Activation | Dirigeant | Insertion de la clé, vérification contractuelle et activation de la session | Session d’audit initialisée |
| 4. Présentation | Dirigeant | Découverte de l’interface, d’Alfred et du niveau d’accompagnement | Cadre de confiance et niveau d’accompagnement choisis |
| 5. Déclarations | Dirigeant | Présentation de l’entreprise, nomination de l’auditeur, validation du périmètre | Périmètre déclaré et validé |
| 6. Phase 1 | Auditeur | Audit du réseau interne | Cartographie et constats réseau consolidés |
| 7. Phase 2 | Auditeur | Audit des postes du parc | Constats poste par poste consolidés |
| 8. Phase 3 | Auditeur | Génération, validation et export du rapport final | Rapport actionnable, explicable et exportable |
| 9. Suivi | Dirigeant / Auditeur | Corrections suivies et progression comparée | Progression mesurable dans le temps |

## Principes structurants

- Alfred est l’assistant conversationnel intégré à l’interface.
- La signature DocuSign matérialise la preuve contractuelle et déclenche l’activation ; elle ne doit pas être présentée comme la licence en elle-même.
- La présence physique de la clé reste une condition d’usage du produit.
- Périmètre autorisé et verrouillé avant tout scan actif ;
- Aucune installation persistante par défaut sur les postes audités ;
- Les verdicts, scores et priorités proviennent du moteur de règles déterministe, pas d’Alfred.


## 1. Commande de l’audit

### Objectif

Ouvrir un dossier d’audit traçable et rattacher la mission à une identité contractuelle valide, à une clé physique et à un client clairement identifié.

### Parcours

1. Le dirigeant commande en ligne l’audit et la clé physique associée.
2. Les CGU, CGV, annexes et documents contractuels sont signés électroniquement.
3. La plateforme rattache le dossier d’audit à la signature électronique et prépare l’activation de la clé.
4. Les documents utiles à la préparation sont mis à disposition du dirigeant.

### Règle retenue

La preuve contractuelle sert à déclencher l’activation du dossier, mais ne doit pas remplacer les mécanismes d’anti-copie, d’expiration et de contrôle d’usage associés à la clé physique.

### Résultat attendu

Le dossier existe, la relation contractuelle est valide et la mission est prête à être activée.


## 2. Préparation de l’audit

### Objectif

Préparer l’audit sur les plans humain, organisationnel et opérationnel avant toute action technique.

### Parcours

1. Le dirigeant informe et distribue au personnel concerné des formulaires d'information.
2. Il confirme le périmètre humain et matériel visé.
3. Il traite explicitement les cas sensibles, notamment les équipements personnels susceptibles d’entrer dans le périmètre.
4. Il vérifie que l’auditeur désigné dispose d’une légitimité opérationnelle suffisante.

### Règle retenue

Les documents remis aux salariés doivent être formulés comme des documents d’information préalable, non comme le socle unique d’un consentement individuel généralisé. Les équipements personnels restent exclus par défaut et ne peuvent entrer dans le périmètre qu’à titre explicitement décidé.

### Résultat attendu

Le terrain est préparé, les personnes concernées sont informées et les points sensibles sont traités en amont.


## 3. Activation de l’audit

### Objectif

Démarrer une session d’audit authentifiée, explicite et rassurante pour le dirigeant.

### Parcours

1. Le dirigeant insère la clé dans son poste.
2. L’exécutable ou l’application d’activation est lancé.
3. Le produit vérifie l’état de la clé, du dossier contractuel et des éléments d’activation.
4. Le dirigeant renseigne l’information issue de la signature DocuSign pour déclencher l’ouverture de session.
5. La session d’audit est ouverte dans l’interface sécurisée.

### Règles retenues

- La référence de signature doit être présenté comme un élément de signature et d’activation contractuelle, jamais comme un simple code d’accès utilisateur.
- L’interface ne doit pas faire croire qu’un secret de signature sert de mot de passe réutilisable.
- La présence physique de la clé et le contrôle d’état de la licence embarquée restent distincts de la preuve contractuelle.

### Résultat attendu

Le dossier est activé, la session est ouverte et le dirigeant accède au cockpit de démarrage.


## 4. Présentation et mise en confiance

### Objectif

À l’arrivée dans l’interface, le dirigeant découvre l’environnement Alliance Audit Key, la logique générale de l’audit et le rôle d’Alfred. L’interface doit rester celle d’un cockpit de pilotage lisible, centré sur la conversation, l’explication et la progression de l’audit, sans confondre l’assistant avec le moteur de décision.

### Parcours

À l’arrivée dans l’interface, le dirigeant découvre :

- le déroulé général de l’audit ;
- le rôle du dirigeant, de l’auditeur et d’Alfred ;
- le périmètre effectivement couvert par la version actuelle ;
- le niveau d’accompagnement souhaité.
- Le dirigeant confirme la poursuite de l’audit dans le périmètre déclaré

### Niveaux d’accompagnement

Le produit propose trois niveaux d’interaction :

- **guide-moi pas à pas** ;
- **je veux comprendre** ;
- **donne-moi les détails**.

### Résultat attendu

Le dirigeant comprend ce qui va être fait, ce qui ne sera pas fait, et dans quel cadre Alfred l’accompagnera.


## 5. Déclarations du dirigeant

### Objectif

Déclarer le contexte métier, désigner l’auditeur et verrouiller les autorisations nécessaires avant l’exécution technique.[cite:83][cite:101]

### Parcours

1. Le dirigeant renseigne l’identité de l’entreprise, son activité et son niveau de risque perçu avant audit.
2. Il désigne l’auditeur de sécurité ou choisit de réaliser lui-même l’audit.
3. Il valide le périmètre d’intervention autorisé.
4. Il crée son code dirigeant.
5. Il confirme avec son code que les personnes concernées ont été correctement informées.
6. Il génère un code auditeur à durée limitée.
7. L’auditeur confirme à son tour avec son code l’entrée dans la mission.

### Règles retenues

- Le niveau de risque perçu doit être saisi avant toute restitution technique.
- Le code auditeur est un accès délégué, temporaire, renouvelable uniquement par le dirigeant.
- Le produit doit distinguer clairement identité contractuelle, autorité dirigeant et accès auditeur.
- Le périmètre doit être granularisé : poste, réseau interne, équipements inclus, exclusions explicites.

### Verrou de périmètre

Avant tout scan actif, l’outil doit détecter le sous-réseau et refuser un environnement public, partagé ou ambigu. Ce verrou n’est pas une option d’interface ; c’est une barrière produit structurante.

### Résultat attendu

Le dossier d’audit est cadré, l’autorité métier est identifiée et les autorisations utiles sont explicitement validées.


## 6. Phase 1 — Audit du réseau interne

### Objectif

Confronter le parc déclaré à la réalité observable du réseau interne autorisé et produire une cartographie exploitable pour la suite.

### 6.1 Démarrage

1. L’auditeur insère la clé sur son poste.
2. Il saisit le code auditeur.
3. Le produit vérifie que la délégation est toujours valide.
4. Le périmètre réseau local est contrôlé avant toute observation active.

### 6.2 Déclaration et pédagogie

1. Alfred explique les grands composants d’un réseau d’entreprise.
2. Alfred explique l’utilité d’un scanner réseau et ses limites.
3. L’auditeur décrit le parc connu : box, routeurs, points d’accès, répéteurs, PC, portables, tablettes, téléphones professionnels et équipements admis dans le périmètre.
4. Le produit conserve la différence entre éléments déclarés, observés et restant à confirmer.

### 6.3 Observation et rapprochement

1. L’auditeur lance l’observation du réseau interne autorisé.
2. Le produit détecte les équipements visibles et les services accessibles.
3. Pour chaque équipement détecté, le produit enregistre l’adresse IP, l’adresse MAC, le nom réseau lorsqu’il est disponible et la date d’observation.
4. Le produit demande à l’auditeur de confirmer les équipements à nommer dans la cartographie.
5. Pour confirmer un PC, l’auditeur se rend devant le poste concerné et lance l’outil indiqué par Alfred.
6. Alfred affiche les informations à relever : le nom du poste, l’adresse IP et l’adresse MAC de l’interface réseau active utilisée pour rejoindre le réseau audité.
7. L’auditeur compare ces informations avec celles de l’équipement détecté par le produit.
8. Si l’adresse MAC et le nom du poste correspondent, le produit associe l’équipement détecté au PC physique. L’adresse IP sert de contrôle complémentaire.
9. L’auditeur attribue ensuite un nom au poste dans la cartographie et valide son identification.
10. Si l’identification ne peut pas être confirmée, l’équipement reste marqué « à identifier ».
11. Le produit rapproche les équipements observés du parc déclaré.
12. Tout équipement observé mais absent du parc déclaré est marqué « à qualifier ».
13. La cartographie est mise à jour après chaque confirmation.

### 6.4 Sortie de phase

1. L’auditeur valide la fin de la phase 1.
2. Un état de couverture est calculé.
3. Les actifs correctement identifiés, partiellement qualifiés ou inconnus sont distingués explicitement.
4. Un rapport intermédiaire de phase 1 est généré.
5. La session peut être interrompue proprement avant la phase 2.

### Règles retenues

- L’adresse MAC relevée doit être celle de l’interface utilisée pendant l’audit : Wi‑Fi pour un poste connecté en Wi‑Fi, Ethernet pour un poste connecté par câble. L’auditeur ne doit pas sélectionnerune adresse MAC d’interface virtuelle, de VPN ou d’un adaptateur non connecté.
- Si le poste utilise une adresse MAC Wi‑Fi aléatoire ou si le nom n’est pas disponible, l’identification doit pouvoir être confirmée par le numéro de série ou rester « à identifier ». Une MAC identifie une interface réseau, pas automatiquement le PC entier. 

### Résultat attendu

La phase 1 produit un inventaire réseau praticable, une cartographie claire et une base de rapprochement fiable pour l’audit poste par poste. Elle ne prétend pas connaître absolument tout l’historique du parc, mais documente ce qui a été déclaré, observé, confirmé ou laissé inconnu dans le périmètre autorisé.


## 7. Phase 2 — Audit des postes et équipements inclus

### Objectif

Auditer les postes inclus dans le périmètre validé, produire des constats locaux exploitables et enregistrer les décisions de correction ou de report.[cite:83][cite:84][cite:101]

### 7.1 Démarrage sur un poste

1. La clé est insérée sur le poste concerné.
2. L’exécutable est lancé.
3. Le produit vérifie l’identité locale du poste et l’état du dossier.
4. Il indique si le poste se trouve sur un réseau secondaire par rapport à la phase 1.
5. L’auditeur confirme l’accès avec son code.
6. Le produit propose de consulter le rapport de phase 1 (oui / non)
7. Le produit propose à l’auditeur de choisir : reprise d’un audit, premier audit du poste ou nouvel audit du poste

### 7.2 Élévation et mode dégradé

Lorsque certains contrôles l’exigent, le produit demande une élévation de privilèges. Si cette élévation est refusée ou impossible, le poste bascule en mode dégradé, avec visibilité explicite sur les contrôles devenus partiels ou indisponibles.

### 7.3 Modules de contrôle

Les modules couverts en V1 sont les suivants :

|1 | Système et mises à jour | Mises à jour de sécurité en attente, version de l'OS et fin de support, redémarrage en attente |
| 2 | Protections de la machine | Pare-feu local actif, antivirus / EDR présent et actif, protection temps réel et signatures à jour |
|3 | Chiffrement et intégrité du démarrage | Chiffrement du disque système, démarrage sécurisé / puce sécurisée |
|4 | Comptes et accès | Comptes administrateurs locaux, comptes sans mot de passe, mots de passe sans expiration, compte invité activé, délai de verrouillage de session, contrôle de compte utilisateur (UAC) |
|  5 | Exposition locale du poste | Ports en écoute, partages exposés, connexions sortantes actives |
| 6 | Supports externes et fuites de données | Historique des supports USB branchés, politique de blocage / chiffrement USB, traces d'accès aux fichiers depuis des supports externes |
|7 | Logiciels | Historique des logiciels installés, logiciels obsolètes ou vulnérables, navigateurs et extensions |
|8 | Sauvegarde | Solution de sauvegarde configurée, sauvegarde testée\* (restauration vérifiée) |
 |

> \* Présence d’une solution de sauvegarde et preuve disponible d’un test de restauration, lorsque cette information est accessible 

### 7.4 Corrections proposées

En V1, le produit ne réalise aucune correction automatique silencieuse. Les actions proposées doivent être comprises, confirmées et traçables. L’auditeur peut appliquer, différer ou refuser une correction, passe au module suivant ou le saute ; toute décision est conservée dans le dossier d’audit.

### 7.5 Sortie de phase

1. Chaque poste reçoit un statut **Complet** ou **À terminer**.
2. Le mapping réseau est enrichi des éléments issus de l’audit poste.
3. Les failles critiques, les écarts importants et les reports sont enregistrés pour la phase de rapport.

### Règles retenues

- **Mises à jour nécessitant l'achat de licences** (OS ou protection) : l'information est signalée comme **« Importante »** dans le rapport final, sans solution de réparation proposée pendant l'audit.
- **Failles « Critiques »** : si l'auditeur a besoin de plus d'informations avant d'utiliser le bouton « Correction », un bouton **« Aide Alfred »** s'affiche avec une explication dédiée. L'auditeur peut choisir de ne pas corriger et passer au module suivant ; cette décision est alors **enregistrée dans le rapport d'audit final**.

### Résultat attendu

Chaque poste audité enrichit le dossier de faits observés, d’écarts, de priorités et d’actions proposées, sans confusion entre faiblesse potentielle, risque avéré et correction effectivement décidée.


## 8. Phase 3 — Génération du rapport

### Objectif

Transformer les éléments collectés pendant l’audit en un rapport final explicable, priorisé, partageable et utilisable pour l’action.

### 8.1 Conditions minimales d’entrée

Le rapport final peut être généré lorsque les conditions suivantes sont réunies :

- identité de l’organisation validée ;
- périmètre connu ;
- phase déclarative clôturée ;
- niveau de couverture minimal atteint, tel que défini par la politique de couverture liée à la mission.
- statut global du dossier compatible avec une clôture ou une clôture avec réserves.

Si la couverture minimale est atteinte mais que l’audit reste incomplet, le rapport doit être généré avec réserves, en indiquant clairement la part non couverte et les conséquences de cette incomplétude sur les conclusions.

### 8.2 Chaîne de production du rapport

1. Consolidation des faits collectés.
2. Qualification par le moteur de règles.
3. Production des constats.
4. Priorisation.
5. Construction du plan d’actions.
6. Génération des vues de restitution.
7. Validation finale avant export.

### 8.3 Deux niveaux d’export

Le produit propose deux sorties :

- une version interne, détaillée ;
- une version partageable, expurgée des éléments sensibles.

Un aperçu préalable à l’export doit être proposé, en particulier pour la version partageable.

### 8.4 Clôture et conservation

1. Le dirigeant valide le rapport final avec son code.
2. La session est clôturée.
3. Le dossier est conservé pendant la durée standard retenue de 12 mois \*.
4. Un nouvel audit ouvre une nouvelle session distincte, sans confusion avec la session précédente.

>  \* À l’issue de ce délai, le dossier est effacé selon la politique de conservation applicable  

### Résultat attendu

Le rapport final fournit une vue intelligible, traçable et actionnable de la situation observée, avec affichage des réserves lorsqu’une partie du périmètre n’a pas été couverte.


## 9. Suivi et réévaluation

### Objectif

Faire du rapport non pas un point final, mais le point de départ d’un cycle de correction, de vérification et de progression mesurable dans le temps.

### 9.1 Suivi du plan d’action

Après remise du rapport, le dirigeant consulte le plan d’action et pilote les suites à donner. Chaque recommandation ou mesure corrective doit pouvoir recevoir un statut explicite, par exemple :

- **à traiter** ;
- **en cours** ;
- **corrigée** ;
- **non retenue** ;
- **à vérifier**.

### 9.2 Vérification des corrections

Lorsqu’une correction est déclarée terminée, l’auditeur peut relancer un contrôle ciblé sur le poste, l’équipement ou la portion de périmètre concernée. Le produit ne doit pas confondre une correction annoncée avec une correction effectivement reconstatée.

### 9.3 Comparaison dans le temps

Le produit doit permettre de comparer la posture entre deux états du dossier : constats initiaux, actions entreprises, points corrigés, points persistants, nouvelles réserves éventuelles. Cette comparaison est un élément clé de la valeur produit et du renouvellement périodique de la mission.

### 9.4 Sorties de l’étape de suivi

L’étape 9 peut produire, selon le cas :

- une mise à jour du plan d’action ;
- une synthèse de progression ;
- un contrôle de vérification ciblé ;
- une décision de relancer un audit partiel ou complet ;
- une préparation au renouvellement annuel.

### Résultat attendu

Le client dispose d’un mécanisme de progression continue fondé sur la logique : **constater → corriger → vérifier → comparer → réévaluer**. Le suivi devient ainsi une partie intégrée du cycle de vie du produit, et non un simple commentaire ajouté au rapport final.
