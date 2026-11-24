# Spécification générale normative et pseudo-code de référence
## Alliance Audit Key / Alfred — V1

Édition de travail consolidée 0.1 — 28 octobre 2026

Statut : NON GELÉ — lacunes explicites, aucune qualification produit revendiquée.

Ce document intègre le parcours et les textes techniques disponibles. Il n'est pas présenté comme une référence de développement entièrement achevée : consulter le chapitre 29 avant utilisation contractuelle ou lancement d'une implémentation supposant tous les choix fermés.

## Sommaire

1. Objet, portée et autorité du document
2. Périmètre fonctionnel V1
3. Conventions et vocabulaire
4. Principes et invariants transversaux
5. Architecture du système
6. Modèle de données normatif
7. Machines à états et événements
8. Contrats techniques communs
9. Persistance, journalisation et temps
10. Démarrage, activation et intégrité
11. Identités, authentification et permissions
12. Protection des données, clés et secrets
13. Ressources, mises à jour et modes dégradés
14. Alfred et les composants d’IA locale
15. Préparation et verrouillage du périmètre
16. Phase réseau
17. Phase hôte
18. Moteur de règles et priorisation
19. Remédiations contrôlées
20. Couverture, rapport et validation finale
21. Génération, protection et publication des exports
22. Sauvegarde B, récupération et clôture
23. Interruptions et incidents
24. Conservation, purge et reconditionnement
25. Orchestration complète du produit
26. Ordre de construction et intégration
27. Vérification et qualification
28. Configuration de référence et livraison
29. Traçabilité et critères de gel

Annexe A — Dictionnaire et données
Annexe B — Permissions et confirmations
Annexe C — États, transitions et erreurs
Annexe D — Catalogue intégral des contrôles réseau et hôte
Annexe E — Registre des règles et tables de priorité
Annexe F — Catalogue intégral des remédiations et complément P1–P3
Annexe G — Spécification complète des exports T1–T7, schémas et qualification
Annexe H — Paramètres validés et politiques V1–V9
Annexe I — Qualification des remédiations et acceptation E6
Annexe J — Provenance, transformations et historique


# Partie I — Contrat du produit et règles de lecture


## 1. Objet, portée et autorité du document

Cette référence réunit les exigences et pseudo-codes disponibles pour Alliance Audit Key et Alfred. Elle est destinée au développement bloc par bloc et à la revue de conformité de l'implémentation.

STATUT DE CETTE ÉDITION : version de travail consolidée 0.1 du 28 octobre 2026, non gelée. Les décisions utilisateur sont conservées ; leur traduction nouvelle n'est pas présentée comme une validation antérieure. Les contrats encore absents sont identifiés au chapitre 29. Le document ne doit pas être déclaré suffisant pour l'intégralité du développement tant que ces lacunes ne sont pas résolues.

Autorité : le parcours utilisateur V3 définit l'expérience et les responsabilités. Les décisions ultérieures explicitement validées ne le modifient que sur leur objet. Les catalogues et spécifications techniques précisent sa réalisation. Une ancienne proposition n'est pas promue en exigence.

Les décisions de la conversation sont intégrées sans leur attribuer une heure ou une date de validation non démontrée. La date de cette édition n'est pas une date de validation de chaque décision.

Aucune implémentation, compatibilité matérielle ou qualification n'est attestée par la présente rédaction. Les annexes appartiennent au document ; aucun accès aux fichiers historiques n'est nécessaire pour lire leur contenu intégré.


## 2. Périmètre fonctionnel V1

Le parcours V1 conserve commande, préparation, activation, présentation, déclarations, phase réseau, phase hôte et rapport. Le module de suivi post-audit est reporté à V1.5. Aucun portail, synchronisation ou service de suivi n'est ajouté.

Le plan d'action et les résultats avant/après restent dans le rapport V1. Les projections P3 décrivent ces résultats ; elles n'impliquent pas un module de suivi exécutable.

La clôture complète exige rapport validé, livrables obligatoires publiés et vérifiés, sauvegarde B vérifiée et absence d'opération ou de session secrète incompatible encore active. Une réception par le destinataire reste un événement distinct.

### 12. Positionnement EBIOS RM V1

Le catalogue fournit un socle de faits techniques, de niveaux de couverture et de mesures de réduction d’exposition. Il est compatible avec l’usage d’EBIOS RM pour éclairer l’appréciation des scénarios, mais ne constitue pas une analyse EBIOS RM complète en V1.

### 13. Hors périmètre V1

- Analyse de trafic par capture de paquets bruts ou pilote.
- Empoisonnement ou relais d’authentification effectif.
- Scan SYN furtif et empreinte fine d’OS.
- Exploitation de vulnérabilité, élévation de privilèges ou test de compromission.
- Bruteforce et attaques par dictionnaire.
- Audit complet de politiques organisationnelles, de prestataires, de continuité, de sécurité physique ou de sensibilisation ; ces sujets relèvent d’un questionnaire, d’une revue documentaire ou d’une expertise séparée.


## 3. Conventions et vocabulaire

### Conventions de pseudocode

- `REQUIRE` : précondition bloquante.
- `IF / ELSE / ENDIF` : branche conditionnelle.
- `FOR EACH / END FOR` : itération.
- `TRY / CATCH / FINALLY` : gestion d’erreur.
- `EMIT` : émission d’un événement ou d’un fait.
- `RETURN` : sortie de fonction.
- `SET STATE` : mise à jour d’état métier ou système.
- `ASSERT` : contrôle interne de cohérence.
- `LOCK / UNLOCK` : verrou logique de séquence ou de ressource.

Identifiants : les décisions V1–V9 ne désignent pas la version du produit. Les décisions de raccordement P1–P3 ne désignent pas les priorités P1–P4. Les références doivent être qualifiées par leur domaine.

REQUIRE signifie une condition bloquante ; une fonction appelée n'est exécutable que si son contrat est défini et son implémentation disponible. Un helper non détaillé reste une dépendance ouverte, pas une capacité acquise.

Unités : Mo = 1 000 000 octets ; Mio = 1 048 576 octets ; Gio = 1 073 741 824 octets. Les durées calendaires de douze mois ne sont pas converties arbitrairement en 365 jours.

Les champs UNKNOWN, PARTIAL, UNSUPPORTED, DECLARED et NOT_APPLICABLE ne sont pas interchangeables. La non-applicabilité exige une justification.


## 4. Principes et invariants transversaux

### Principes structurants

- Alfred est l’assistant conversationnel intégré à l’interface.
- La signature DocuSign matérialise la preuve contractuelle et déclenche l’activation ; elle ne doit pas être présentée comme la licence en elle-même.
- La présence physique de la clé reste une condition d’usage du produit.
- Périmètre autorisé et verrouillé avant tout scan actif ;
- Aucune installation persistante par défaut sur les postes audités ;
- Les verdicts, scores et priorités proviennent du moteur de règles déterministe, pas d’Alfred.### Principes de traduction en pseudocode

1. **Aucune exécution libre.** Toute action système doit passer par un `operation_id` connu.
2. **Aucune hypothèse silencieuse.** Toute donnée absente produit `UNKNOWN`, `INCOMPLETE`, `UNSUPPORTED` ou `ACCESS_DENIED`.
3. **Aucune confusion entre Alfred et le moteur de décision.** Alfred dialogue ; le moteur de règles décide.
4. **Aucune correction implicite.** Toute opération modifiante suit un workflow distinct avec confirmation explicite.
5. **Toute sortie est traçable.** Un journal d’exécution est produit avant, pendant et après chaque opération.

Compléments validés : audit et Alfred isolés d'Internet ; pas de cloud ni télémétrie pendant la mission ; aucune correction silencieuse ; aucune collecte manquante assimilée à une conformité ; aucune suppression automatique de preuve valide ; aucune modification silencieuse du rapport final.

Toute donnée utilisée comme instruction potentielle par une IA reste une donnée non fiable. Alfred n'autorise pas les opérations et n'accède pas directement aux secrets ou au shell.


# Partie II — Architecture, données et contrats communs


## 5. Architecture du système

### Principes structurants

L’architecture repose sur un exécutable unique multiplateforme, associé à une clé physique qui contient l’exécutable, les rapports et l’intégralité du dossier de travail. La présence physique de la clé est une condition d’usage du produit, les copies locales persistantes sur les postes sont interdites, et un retrait de clé en cours de session doit déclencher une tentative de sauvegarde d’urgence avant bascule en incident contrôlé.

Quatre séparations fonctionnelles structurent le système : contrat et activation d’un côté, licence et contrôle d’usage de la clé de l’autre ; autorité du dirigeant distincte de la délégation auditeur ; assistant conversationnel Alfred distinct du moteur de décision ; parcours d’audit distinct de l’espace de suivi post-audit.

Le backbone impose aussi une logique de barrières successives : activation contractuelle, verrouillage du périmètre, contrôle de sous-réseau avant tout scan actif, exécution d’audit traçable, génération de rapport sous condition de couverture, puis validation finale du rapport par le dirigeant. L’architecture recommandée est donc modulaire, pilotée par états, et traversée par une couche de journalisation et de traçabilité commune.

### Description détaillée des modules

### 1. Orchestrateur d’application

Ce module pilote la machine à états globale, choisit les écrans à afficher, contrôle les transitions autorisées et impose les préconditions d’entrée dans chaque étape. Il ne décide ni les verdicts, ni les scores, ni les priorités, ni les corrections ; il orchestre uniquement l’exécution du flux et la coordination des autres modules.

### 2. Gestion de clé et support sécurisé

Ce module détecte la clé, contrôle sa présence continue, monte le dossier de travail, vérifie sa cohérence interne et fournit les primitives d’accès en lecture/écriture à l’ensemble du système. Comme la clé porte l’exécutable, les rapports et tout le dossier d’audit, elle devient la dépendance critique transversale de la session.

En cas de retrait de clé, ce module doit tenter une sauvegarde d’urgence du contexte en cours, puis faire basculer la session dans un état d’incident récupérable ou de reprise contrôlée. Cette logique existe précisément parce que la conservation du dossier sur les postes est interdite comme stockage local normal.

### 3. Activation contractuelle

Ce module traduit l’étape d’activation en contrôle combiné : présence physique de la clé, état de la licence embarquée, rattachement à une mission valide et présence d’une preuve contractuelle exploitable issue de la signature électronique. Il doit aussi empêcher toute confusion d’interface entre une référence d’activation contractuelle et un mot de passe utilisateur réutilisable.

### 4. Identités et autorisations

Ce module matérialise la séparation entre identité contractuelle, autorité du dirigeant et accès opérationnel de l’auditeur. Il gère un seul auditeur par mission, les codes distincts, la délégation temporaire, son expiration éventuelle et les confirmations critiques nécessaires à l’ouverture de mission et à la clôture finale.

### 5. Gestion du périmètre

Ce module enregistre le périmètre initial déclaré par le dirigeant, les exclusions explicites, les équipements autorisés, les sous-réseaux autorisés et l’historique de leurs modifications. Le périmètre peut être amendé par l’auditeur uniquement pour des actifs appartenant à l’organisation déjà autorisée ou pour un autre sous-réseau, sans jamais lever une exclusion explicite décidée par le dirigeant.

Chaque ajout de sous-réseau doit être inscrit comme modification sensible dans le dossier, avec journalisation dédiée et impact potentiel sur les réserves du rapport final.

### 6. Cockpit et accompagnement

Ce module porte l’expérience conversationnelle, les niveaux d’accompagnement et les contenus pédagogiques. Il présente le déroulé de l’audit, le rôle des acteurs, le périmètre couvert, les limites de version et les explications contextuelles délivrées par Alfred.

Il doit cependant rester strictement séparé du moteur de décision : Alfred explique, guide et contextualise, mais ne produit pas les verdicts, scores ni priorités finaux.

### 7. Audit réseau — Phase 1

Ce module exécute l’audit du réseau interne autorisé dans les limites du périmètre verrouillé. Il contrôle le sous-réseau avant toute observation active, bloque les environnements publics, partagés ou ambigus, puis, si le contexte est autorisé, réalise le scan, la cartographie et le rapprochement entre le parc déclaré et les équipements observés.

Il distingue explicitement les états déclaré, observé, confirmé, à qualifier et à identifier pour chaque actif détecté. L’identification d’un poste peut reposer sur l’adresse MAC et le nom du poste, avec IP comme contrôle complémentaire, et peut être dégradée vers le numéro de série ou l’état « à identifier » si la correspondance n’est pas fiable.

Le module produit enfin un état de couverture de phase 1, un rapport intermédiaire et une cartographie exploitable pour la phase 2. Si la phase 1 est bloquée, l’audit peut néanmoins se poursuivre vers la phase 2, sous réserve d’inscription explicite de cette situation dans les réserves de couverture.

### 8. Audit poste — Phase 2

Ce module exécute les contrôles techniques poste par poste sur Windows, macOS et Linux. Il vérifie l’identité locale du poste, l’état du dossier, la validité de l’accès auditeur et propose un choix entre reprise, premier audit ou nouvel audit du poste.

Lorsque certains contrôles exigent une élévation de privilèges, il demande cette élévation et bascule en mode dégradé si elle est refusée ou impossible. Les contrôles couverts en V1 portent sur le système, les mises à jour, les protections, le chiffrement, les comptes et accès, l’exposition locale, les supports externes, les logiciels et la sauvegarde.

Ce module produit des faits techniques exploitables, un statut de complétude du poste et les éléments nécessaires à la phase de rapport. Il enrichit également le mapping réseau avec les résultats issus de l’audit poste.

### 9. Moteur de corrections guidées

Ce module prend en charge les corrections actionnables que le produit est autorisé à exécuter, à condition qu’elles soient comprises et confirmées explicitement par l’auditeur. Aucune correction automatique silencieuse n’est autorisée en V1, et toute décision — appliquer, différer, refuser, sauter — doit être conservée dans le dossier d’audit.

Chaque action doit déboucher au minimum sur un état final parmi : appliquée, différée, refusée ou échouée, chacun accompagné de traces, d’un acteur responsable et d’un horodatage.

### 10. Moteur de règles

Ce module transforme les faits consolidés en constats, priorités et actions dans une logique déterministe, explicable et traçable. Il doit être totalement distinct d’Alfred et conserver, pour chaque sortie, les faits sources, les règles appliquées, les preuves associées et le niveau de confiance ou de réserve lorsque nécessaire.

Il constitue le point d’articulation entre collecte technique et restitution métier.

### 11. Génération de rapport

Ce module vérifie les conditions minimales d’entrée du rapport, consolide les résultats, demande la qualification par le moteur de règles, génère les vues de restitution, puis soumet le rapport à validation finale du dirigeant. Il produit deux sorties : une version interne détaillée et une version partageable expurgée des éléments sensibles, avec aperçu avant export.

Si la couverture minimale est atteinte mais que l’audit reste incomplet, le rapport doit être produit avec réserves, en explicitant la part non couverte et l’impact de cette incomplétude sur les conclusions.

### 12. Espace de suivi — HORS V1

Ce module constitue un espace dédié dans l’application, distinct du parcours d’audit principal, mais toujours conditionné à la présence de la clé. Il permet au dirigeant et à l’auditeur de piloter le plan d’action, de changer le statut des recommandations, de lancer des vérifications ciblées et de comparer deux états du dossier dans le temps.

Les contrôles techniques utilisés dans cet espace sont les mêmes que ceux de la phase 2, mais exécutés dans un contexte de vérification ciblée.

### 13. Journalisation et traçabilité

Ce module enregistre tous les événements métier et système significatifs : activation, authentification, changement de périmètre, scan, élévation, correction, validation, export, reprise, incident clé et clôture. Il constitue le socle de l’explicabilité, de l’auditabilité, de la reprise et de la reconstitution des décisions.

### 14. Politique de conservation

Ce module applique la rétention de tout le dossier pendant 12 mois à compter de la validation finale du rapport. Il doit suivre l’état du dossier dans le temps, produire des alertes d’expiration si nécessaire, puis déclencher l’effacement selon la politique de conservation applicable.

### Dépendances entre modules

Le noyau de dépendances est structuré par quelques relations fortes.

- L’orchestrateur dépend de la gestion de clé, des autorisations et de l’état de session.
- Le cockpit dépend du contexte de session et de l’orchestrateur, mais non du moteur de règles pour ses explications génériques.
- La phase 1 dépend du périmètre verrouillé, de l’authentification auditeur et de la disponibilité de la clé.
- La phase 2 dépend du périmètre, de la clé, de l’état du poste et de l’auditeur ; elle peut continuer même si la phase 1 a été bloquée, mais avec réserves accrues.
- Le moteur de corrections dépend des constats issus de la phase 2 et d’un registre d’actions autorisées.
- Le moteur de règles dépend des faits consolidés par les phases 1 et 2 et par les décisions enregistrées.
- La génération de rapport dépend du moteur de règles, de la couverture calculée et de la validation finale dirigeant.
- L’espace de suivi dépend d’un dossier clôturé, de la présence de la clé et des mêmes modules techniques que la phase 2.
- Tous les modules dépendent de la journalisation et de la traçabilité.

Correction d'autorité : les descriptions du suivi ne sont conservées que comme frontière V1.5. Elles n'imposent aucun composant V1. La conservation part exclusivement de la validation finale, jamais de l'activation. Le profil de couverture acquis au chapitre 20 remplace les propositions anciennes.


## 6. Modèle de données normatif

### Principes de modélisation

Le modèle doit préserver la chaîne complète de valeur du produit : **audit → collecte de faits et preuves → constats → priorités → actions → rapport → suivi**. Il doit également permettre la reprise de session, l’identification précise des actifs, l’enregistrement des réserves de couverture et la reconstitution de toute décision humaine ou système.

Chaque donnée persistante utile est rattachée à un audit unique, journalisée, versionnable et replacée dans son contexte d’exécution : session, acteur, actif, état du périmètre, état de la clé, état du poste et niveau de couverture.

### Vue relationnelle d’ensemble

| Entité | Relations principales |
|---|---|
| **Audit** | Possède des sessions, acteurs, actifs, constats, priorités, actions et rapports  |
| **Session** | Appartient à un audit ; est ouverte par un acteur ; peut contenir des sous-sessions  |
| **Acteur** | Intervient dans un audit et réalise, confirme ou valide des événements, preuves, décisions et actions  |
| **Actif** | Appartient à un audit et peut être couvert par plusieurs sessions, preuves, constats et actions  |
| **Preuve** | Est liée à un actif, une session, un constat ou une action  |
| **Constat** | Est construit à partir de faits et de preuves et porte sur un actif ou sur le périmètre global  |
| **Priorité** | Qualifie un ou plusieurs constats et ordonne le traitement  |
| **Action** | Répond à un ou plusieurs constats ; peut être confirmée, exécutée, refusée ou suivie  |
| **Rapport** | Consolide les constats, priorités, actions, réserves et niveau de couverture  |

### Entité Audit

| Élément | Définition |
|---|---|
| Rôle | Dossier métier racine représentant une mission d’audit complète |
| Attributs principaux | `audit_id`, référence mission, organisation, date de création, date d’activation, état, version de périmètre, couverture, date d’expiration |
| Relations | 1 Audit → N Sessions, Acteurs, Actifs, Constats, Priorités, Actions, Rapports |
| Cycle de vie | Créé → Préparé → Activable → Actif → En audit → En rapport → Clôturé → En suivi → Expiré → Supprimé |
| Règles d’intégrité | Une mission ne peut avoir qu’un seul auditeur actif ; la conservation démarre à l’activation ; l’audit ne peut être clôturé sans rapport validé |
| Traçabilité | Référence contractuelle, identité de l’organisation, état de la clé, événements d’activation, versions de périmètre, couverture calculée |

L’entité **Audit** est l’agrégat principal de tout le modèle. Aucune session, preuve, action ou sortie de rapport ne peut exister sans rattachement à un audit unique.

Elle porte également les informations nécessaires à la conservation, à la clôture, à l’ouverture du suivi et à la synthèse globale de couverture de mission.

### Entité Session

| Élément | Définition |
|---|---|
| Rôle | Unité d’exécution horodatée correspondant à un parcours complet ou à une partie de parcours |
| Attributs principaux | `session_id`, `audit_id`, type, `parent_session_id`, acteur initiateur, début, fin, état, poste ou actif cible, contexte réseau, état clé |
| Relations | N Sessions → 1 Audit ; 1 Session → N sous-sessions, preuves, événements et résultats |
| Cycle de vie | Ouverte → En cours → Suspendue / Interrompue → Reprise → Clôturée |
| Règles d’intégrité | Toute sous-session référence une session parente ; une session ne peut écrire que dans son audit ; une session interrompue doit avoir un motif |
| Traçabilité | Horodatages, acteur, machine ou actif concerné, version applicative, état clé, droits utilisés, motif de suspension ou reprise |

Une session peut contenir des sous-sessions, par exemple pour un audit de poste, une correction, un contrôle ciblé ou une reprise après incident. Cette granularité permet de reconstituer l’ordre exact des opérations sans confondre la mission complète avec une exécution locale.

### Entité Acteur

| Élément | Définition |
|---|---|
| Rôle | Personne ou rôle système ayant une responsabilité, une autorisation ou une décision dans l’audit |
| Attributs principaux | `actor_id`, `audit_id`, type, nom affiché, statut, empreinte d’authentification, délégation, date d’expiration, niveau d’autorisation |
| Types | Dirigeant, Auditeur, Système, Service technique |
| Relations | 1 Acteur → N sessions initiées, validations, décisions, actions, événements |
| Cycle de vie | Invité / Déclaré → Actif → Expiré / Révoqué → Archivé |
| Règles d’intégrité | Un seul acteur de type Auditeur actif par audit ; le dirigeant est requis pour l’activation finale et la validation du rapport |
| Traçabilité | Création, authentifications réussies ou échouées, délégation, expiration, révocation, actions réalisées |

Le rôle **Auditeur** a une cardinalité métier de 1 par audit, tandis que le **Dirigeant** conserve l’autorité sur l’activation, la déclaration initiale et la validation finale du rapport.

### Entité Actif

| Élément | Définition |
|---|---|
| Rôle | Équipement, système, compte ou composant inclus, observé ou exclu du périmètre |
| Attributs principaux | `asset_id`, `audit_id`, type, nom, propriétaire, criticité déclarée, état de périmètre, statut d’identification, MAC, nom d’hôte, IP, numéro de série, OS, réseau |
| Relations | 1 Actif → N preuves, constats, sessions d’audit poste et actions |
| Cycle de vie | Déclaré → Observé → Confirmé / À qualifier / À identifier → Audité partiellement / Complètement → Hors périmètre / Archivé |
| Règles d’intégrité | Un actif exclu ne peut être audité ; une MAC ou un numéro de série ne peut être dupliqué dans un même audit sans alerte de rapprochement |
| Traçabilité | Source de découverte, date et heure d’observation, attributs observés, rapprochements, confirmations humaines, historique de périmètre |

L’identification d’un actif poste repose prioritairement sur l’adresse MAC et le nom du poste, avec l’adresse IP comme contrôle complémentaire et le numéro de série comme voie de confirmation secondaire lorsque la correspondance n’est pas suffisamment fiable.

### Entité Preuve

| Élément | Définition |
|---|---|
| Rôle | Élément probant brut ou dérivé, rattaché à une collecte, une décision, une correction ou un constat |
| Attributs principaux | `evidence_id`, `audit_id`, `session_id`, `asset_id`, type, source, contenu ou référence, horodatage, empreinte d’intégrité, niveau de confiance, sensibilité |
| Types | Résultat de contrôle, journal, configuration observée, capture, document, déclaration humaine, résultat de correction |
| Relations | N Preuves → 1 Audit ; 1 Preuve peut alimenter N constats ; 1 Action peut produire N preuves |
| Cycle de vie | Capturée → Validée / Contestée → Archivée → Expirée / Supprimée |
| Règles d’intégrité | Une preuve doit avoir une source, un horodatage et une empreinte d’intégrité ; une preuve sensible ne peut pas apparaître dans le rapport partageable |
| Traçabilité | Collecteur ou acteur source, version du collecteur, contexte d’exécution, hash, chaîne de conservation, accès et exportations |

La preuve constitue la base de l’explicabilité : aucun constat présenté comme factuel ne doit exister sans au moins une preuve ou une déclaration explicitement marquée comme telle.

### Entité Constat

| Élément | Définition |
|---|---|
| Rôle | Résultat interprété décrivant une faiblesse, un écart, une exposition, une réserve ou un point conforme |
| Attributs principaux | `finding_id`, `audit_id`, `asset_id` optionnel, catégorie, titre, description, statut, gravité, confiance, impact, exposition, règle source |
| Relations | N Constats → 1 Audit ; 1 Constat peut être lié à N preuves, N priorités et N actions |
| Cycle de vie | Brouillon → Évalué → Confirmé / À confirmer → Traité / Accepté / Écarté → Archivé |
| Règles d’intégrité | Un constat confirmé doit contenir une règle source et au moins une preuve ; un constat accepté, écarté ou non retenu doit être motivé |
| Traçabilité | Faits d’entrée, identifiant de règle, version de règle, preuves, acteur de qualification, historique de statut |

Le modèle doit permettre d’exprimer explicitement l’incertitude : un constat peut être négatif, positif ou en attente de confirmation, sans que l’absence de certitude soit artificiellement transformée en gravité technique.

### Entité Priorité

| Élément | Définition |
|---|---|
| Rôle | Qualification de l’ordre de traitement d’un ou plusieurs constats |
| Attributs principaux | `priority_id`, `audit_id`, niveau, rang, justification, impact métier, urgence, exploitabilité, confiance, statut |
| Relations | 1 Priorité peut regrouper N constats et ordonner N actions |
| Cycle de vie | Calculée → Revue → Confirmée → Repriorisée → Clôturée |
| Règles d’intégrité | Toute priorité doit référencer les constats qu’elle compose ; toute modification manuelle doit être justifiée |
| Traçabilité | Méthode de calcul, règles, variables d’entrée, auteur de la revue, historique des changements |

La priorité ne se confond pas avec la gravité brute : elle doit conserver la justification de l’ordre de traitement, notamment l’impact métier, l’urgence, l’exposition, la criticité déclarée et la confiance accordée aux faits observés.

### Entité Action

| Élément | Définition |
|---|---|
| Rôle | Mesure corrective, décision de traitement ou vérification à réaliser |
| Attributs principaux | `action_id`, `audit_id`, titre, description, type, propriétaire, échéance, statut, confirmation requise, résultat, preuves d’exécution |
| Types | Correction technique, mesure organisationnelle, contrôle complémentaire, acceptation de risque, report, vérification de suivi |
| Relations | 1 Action peut répondre à N constats et produire N preuves ; 1 Action peut être suivie par N sessions ciblées |
| Cycle de vie | Proposée → À confirmer → Approuvée / Refusée / Différée → En cours → Réussie / Échouée / Vérifiée → Clôturée |
| Règles d’intégrité | Une action exécutable doit exiger une confirmation explicite ; une action refusée, différée ou échouée doit comporter une justification |
| Traçabilité | Créateur, approbateur, exécuteur, horodatages, paramètres, résultat, journal système, preuve avant ou après |

Les actions de correction ne peuvent pas être exécutées silencieusement : elles doivent être comprises, confirmées et journalisées, avec distinction explicite entre action appliquée, différée, refusée et échouée.

### Entité Rapport

| Élément | Définition |
|---|---|
| Rôle | Restitution figée et traçable de l’état de l’audit, des réserves, des constats, des priorités et des actions |
| Attributs principaux | `report_id`, `audit_id`, version, type, statut, couverture, pourcentage non couvert, réserves, résumé, date de génération, date de validation |
| Types | Interne détaillé, partageable expurgé, aperçu de validation, comparaison de suivi |
| Relations | 1 Rapport → N constats, priorités, actions et réserves ; 1 Audit → N versions de rapport |
| Cycle de vie | Non générable → Générable avec réserves / Générable → Prévisualisé → Validé → Exporté → Archivé |
| Règles d’intégrité | Un rapport final requiert la validation du dirigeant ; un rapport partageable ne doit pas contenir de preuve sensible ; un rapport doit exposer explicitement les réserves |
| Traçabilité | Version de données, règles employées, couverture, validation du dirigeant, export, horodatages, empreinte du document |

Le rapport final est validé une seule fois, à la fin du parcours, par le dirigeant. Il doit faire apparaître la couverture, la part non couverte et les réserves associées afin d’éviter toute confusion entre périmètre partiel et évaluation exhaustive.

### Entités transverses recommandées

Les neuf entités principales sont nécessaires mais insuffisantes pour garantir une implémentation robuste, traçable et explicable. Les entités transverses suivantes sont recommandées pour compléter le modèle fonctionnel.

| Entité transverse | Rôle |
|---|---|
| **Périmètre** | Versionner le périmètre, les exclusions, les sous-réseaux et les amendements  |
| **Fait** | Stocker un résultat brut normalisé avant interprétation par le moteur de règles  |
| **Règle** | Identifier la logique ayant transformé des faits en constats  |
| **Décision** | Conserver une confirmation, un refus, un report ou une validation humaine  |
| **Journal d’événements** | Porter l’historique système et métier immuable et horodaté  |
| **Réserve** | Formaliser les zones non observées, incertaines ou dégradées  |
| **Couverture** | Calculer la complétude par phase, actif, module et audit global  |
| **Périphérique clé** | Représenter l’état, la licence, l’intégrité et les incidents du support physique  |

Ces entités ne remplacent pas les neuf objets métier imposés ; elles apportent les structures nécessaires au moteur de règles, à la traçabilité complète et à la gestion des états complexes.

### Règles d’intégrité transverses

- Toute donnée persistante doit être rattachée à un `audit_id`.
- Toute modification métier significative doit produire un événement de journal horodaté.
- Toute décision humaine doit référencer un acteur authentifié.
- Toute décision sensible doit conserver son motif, son contexte et son état antérieur.
- Toute preuve doit contenir sa source, son horodatage, son niveau de confiance et une empreinte d’intégrité.
- Tout constat confirmé doit référencer une règle et au moins une preuve.
- Toute action exécutée doit porter une confirmation explicite, un acteur exécuteur et un résultat.
- Toute donnée collectée hors périmètre doit être rejetée ou marquée comme non exploitable.
- Toute réserve doit se propager jusqu’au rapport tant qu’elle n’est pas levée.
- Toute suppression issue de la politique de conservation doit être journalisée.

### Données minimales de traçabilité

Chaque objet métier doit inclure, directement ou via un journal lié, les informations minimales suivantes.

- Identifiant stable.
- `audit_id`.
- Créateur ou source.
- Date de création et date de dernière modification.
- Version ou révision.
- État courant et historique des transitions.
- Contexte d’exécution : session, actif, poste, réseau, version applicative.
- Justification de la décision, lorsqu’un objet résulte d’une action humaine.
- Références aux preuves, règles, actions et rapports qui en dépendent.

Cette structure de traçabilité permet de reconstituer de bout en bout : qui a fait quoi, sur quel actif, à quel moment, à partir de quelle preuve, selon quelle règle, avec quelle décision et quel résultat.

Corrections applicables à toutes les entités : retention_start = instant enregistré de validation finale ; aucun début à l'activation. Les entités de suivi sont hors V1. Les faits et preuves initiaux des remédiations sont immuables et liés aux tentatives et vérifications du chapitre 19. Les schémas d'export intégrés ne remplacent pas à eux seuls le schéma de persistance interne.


## 7. Machines à états et événements

### États principaux

```text
AuditState:
  CREATED
  ACTIVATION_PENDING
  READY_FOR_SCOPE
  SCOPE_DECLARED
  NETWORK_SCOPE_BLOCKED
  NETWORK_PHASE_READY
  NETWORK_PHASE_RUNNING
  NETWORK_PHASE_COMPLETED
  HOST_PHASE_READY
  HOST_PHASE_RUNNING
  HOST_PHASE_COMPLETED
  REPORT_DRAFTING
  REPORT_READY_FOR_FINAL_VALIDATION
  REPORT_VALIDATED
  FOLLOW_UP_EXTERNALIZED
  SUSPENDED
  CLOSED

OperationStatus:
  PLANNED
  PRECHECK_FAILED
  RUNNING
  SUCCEEDED
  PARTIAL
  FAILED
  DENIED
  CANCELLED
  UNKNOWN

EvidenceStatus:
  OBSERVED
  DECLARED
  INFERRED
  UNVERIFIED
  UNKNOWN
  UNSUPPORTED
  ACCESS_DENIED
```

Correction V1 : FOLLOW_UP_EXTERNALIZED n'est pas un état terminal du parcours V1 et n'est jamais atteint. REPORT_VALIDATED reste distinct de CLOSED. En attente d'export ou de B, le rapport demeure validé sans clôture complète. SUSPENDED conserve l'état de reprise. Les états d'export sont définis dans l'annexe G, section 8.2.

La liste source ne constitue pas une matrice exhaustive de transitions : les gardes fonctionnelles ci-dessous et le chapitre 25 font autorité ; la formalisation exhaustive encore manquante est suivie au chapitre 29.


## 8. Contrats techniques communs

### 2. Construction d’une intention structurée

```text
FUNCTION BuildStructuredIntent(audit_context, inferred_goal):
  intent.intent_id = GenerateUUID()
  intent.audit_id = audit_context.audit_id
  intent.session_id = audit_context.session_id
  intent.subsession_id = audit_context.current_subsession_id
  intent.actor_id = audit_context.auditor_id
  intent.asset_id = ResolveCurrentAsset(audit_context, inferred_goal)
  intent.scope_id = audit_context.scope.scope_id
  intent.kind = MapGoalToIntentKind(inferred_goal)
  intent.requested_operation = MapGoalToOperationId(inferred_goal)
  intent.parameters = BuildTypedParameters(inferred_goal, audit_context)
  intent.requires_confirmation = RequiresExplicitConfirmation(intent.requested_operation)
  intent.explanation_key = ResolveExplanationKey(intent.requested_operation)
  intent.confidence = ComputeIntentConfidence(inferred_goal, audit_context)

  ASSERT intent.requested_operation IN OperationRegistry
  ASSERT ParametersConformToSchema(intent.requested_operation, intent.parameters)

  RETURN intent
END FUNCTION
```

### 5. Validation d’intention

```text
FUNCTION SubmitIntentForValidation(audit_context, intent):
  REQUIRE intent EXISTS

  validation_result = ValidateIntent(audit_context, intent)

  IF validation_result.status == "REJECTED" THEN
    EMIT Event("INTENT_REJECTED", audit_context.audit_id, validation_result.reason)
    CALL ExplainIntentRejection(audit_context, validation_result)
    RETURN
  ENDIF

  IF validation_result.status == "PENDING_CONFIRMATION" THEN
    CALL CreateConfirmationRequest(audit_context, intent, validation_result)
    RETURN
  ENDIF

  CALL ExecuteOperationPipeline(audit_context, intent)
END FUNCTION
```

```text
FUNCTION ValidateIntent(audit_context, intent):
  IF intent.requested_operation NOT IN OperationRegistry THEN
    RETURN Rejected("OPERATION_NOT_CATALOGUED")
  ENDIF
  spec = OperationRegistry[intent.requested_operation]
  IF audit_context.state NOT IN spec.required_states THEN
    RETURN Rejected("INVALID_AUDIT_STATE")
  ENDIF
  IF NOT ScopeAllowsOperation(audit_context.scope, intent) THEN
    RETURN Rejected("SCOPE_DENIED")
  ENDIF
  IF NOT ParametersConformToSchema(spec.id, intent.parameters) THEN
    RETURN Rejected("INVALID_PARAMETERS")
  ENDIF
  actor = ResolveAuthenticatedActor(intent.session_id)
  permission = CheckPermission(actor, audit_context.state, spec.id, audit_context.scope)
  IF permission == "DENIED_CONFIRMATION_REQUIRED" THEN
    RETURN PendingConfirmation("EXACT_CONFIRMATION_REQUIRED")
  ELSE IF permission != "ALLOWED" THEN
    RETURN Rejected(permission)
  ENDIF
  IF OperationRequiresConfirmation(spec) AND NOT ExactApprovalValid(intent, spec.version) THEN
    RETURN PendingConfirmation("EXACT_CONFIRMATION_REQUIRED")
  ENDIF
  RETURN Accepted()
END FUNCTION
```

### 6. Pipeline complet d’exécution

```text
FUNCTION ExecuteOperationPipeline(audit_context, intent):
  validation = ValidateIntent(audit_context, intent)
  IF validation.status != "ACCEPTED" THEN
    RETURN validation
  ENDIF
  operation_spec = OperationRegistry[intent.requested_operation]
  execution_id = GenerateUUID()

  LOCK operation_spec.id FOR audit_context.audit_id
  EMIT Event("OPERATION_STARTED", execution_id, operation_spec.id)

  TRY:
    precheck = RunOperationPrechecks(audit_context, operation_spec, intent)

    IF precheck.status != "OK" THEN
      CALL PersistOperationOutcome(execution_id, OperationStatus.PRECHECK_FAILED, precheck)
      CALL ExplainPrecheckFailure(audit_context, precheck)
      RETURN
    ENDIF

    adapter = ResolveAdapterForPlatform(operation_spec, audit_context.platform)
    CALL RevalidateSessionScopeAndExactApprovalImmediatelyBeforeExecution(audit_context, intent)
    raw_result = adapter.Execute(intent.parameters)

    parsed_result = ParseOperationOutput(operation_spec, raw_result)
    facts = NormalizeOnlyValidatedFacts(operation_spec, parsed_result, audit_context)

    CALL PersistEvidence(execution_id, raw_result, parsed_result, facts)
    CALL RunConsistencyChecks(audit_context, operation_spec, facts)
    IF facts NOT EMPTY THEN
      CALL SubmitFactsToRuleEngine(audit_context, facts)
    ENDIF

    outcome = MapAdapterAndParserOutcome(raw_result, parsed_result)
    ASSERT outcome != SUCCEEDED OR CompleteValidatedCollection(parsed_result)
    CALL PersistOperationOutcome(execution_id, outcome, parsed_result)
    CALL ExplainOperationResult(audit_context, operation_spec, facts)

  CATCH error:
    classification = ClassifyExecutionError(error)
    CALL PersistOperationOutcome(execution_id, classification, error)
    CALL ExplainOperationFailure(audit_context, operation_spec, error, classification)

  FINALLY:
    UNLOCK operation_spec.id FOR audit_context.audit_id
    EMIT Event("OPERATION_FINISHED", execution_id, operation_spec.id)
END FUNCTION
```

### 7. Pré-vérifications d’opération

```text
FUNCTION RunOperationPrechecks(audit_context, operation_spec, intent):
  result = NewPrecheckResult()

  IF AuditKeyPresent(audit_context) == FALSE THEN
    RETURN PrecheckFailed("AUDIT_KEY_NOT_PRESENT")
  ENDIF

  IF ExecutableIntegrityValid(audit_context) == FALSE THEN
    RETURN PrecheckFailed("EXECUTABLE_INTEGRITY_INVALID")
  ENDIF

  IF ToolAvailableForAdapter(operation_spec, audit_context.platform) == FALSE THEN
    RETURN PrecheckFailed("TOOL_NOT_AVAILABLE")
  ENDIF

  IF RequiredPrivilegesAvailable(operation_spec, audit_context.platform) == FALSE THEN
    RETURN PrecheckFailed("PRIVILEGE_NOT_AVAILABLE")
  ENDIF

  IF OperationWouldExceedScope(operation_spec, intent, audit_context.scope) THEN
    RETURN PrecheckFailed("OUT_OF_SCOPE")
  ENDIF

  IF ExceedsConcurrencyPolicy(audit_context, operation_spec) THEN
    RETURN PrecheckFailed("CONCURRENCY_LIMIT_REACHED")
  ENDIF

  IF ExceedsRatePolicy(audit_context, operation_spec) THEN
    RETURN PrecheckFailed("RATE_LIMIT_REACHED")
  ENDIF

  RETURN PrecheckOk()
END FUNCTION
```

### 15. Registre et résolution d’adaptateur

```text
FUNCTION ResolveAdapterForPlatform(operation_spec, platform):
  FOR EACH adapter IN operation_spec.adapters:
    IF adapter.platform == platform AND AdapterSupportsCurrentVersion(adapter) THEN
      RETURN adapter
    ENDIF
  END FOR

  RAISE Error("NO_COMPATIBLE_ADAPTER")
END FUNCTION
```

### 16. Exemple générique d’adaptateur lecture seule

```text
CLASS ReadOnlyAdapter:
  FUNCTION Execute(parameters):
    command = BuildCommandFromTypedParameters(parameters)
    ASSERT command.shell_interpolation == FALSE
    ASSERT command.operation_class IN [R0, R1, N0, N1]

    process = SpawnBoundedProcess(
      executable = command.executable,
      args = command.args,
      timeout_ms = command.timeout_ms,
      max_output_bytes = command.max_output_bytes,
      environment = BuildMinimalEnvironment()
    )

    raw_result.stdout = process.stdout
    raw_result.stderr = process.stderr
    raw_result.exit_code = process.exit_code
    raw_result.started_at = process.started_at
    raw_result.completed_at = process.completed_at
    raw_result.duration_ms = process.duration_ms

    RETURN raw_result
END CLASS
```

### 17. Exemple de parseur à sorties nuancées

```text
FUNCTION ParseOperationOutput(operation_spec, raw_result):
  IF raw_result.timeout == TRUE THEN
    RETURN ParsedResult(status = "TIMEOUT", facts = [])
  ENDIF

  IF raw_result.exit_code IN operation_spec.accepted_nonzero_codes THEN
    RETURN ParseKnownNonZeroSemantic(operation_spec, raw_result)
  ENDIF

  IF raw_result.exit_code != 0 THEN
    RETURN ParsedResult(status = "EXECUTION_ERROR", facts = [])
  ENDIF

  RETURN operation_spec.parser(raw_result)
END FUNCTION
```

### 36. Contrat commun de collecte et raccordement au pseudo-code

La validation fonctionnelle du catalogue n’atteste pas que chaque commande/argument/parseur est déjà implémenté. Une ligne est couverte en V1 seulement si sa méthode native ou embarquée est effectivement qualifiée ; sinon `not_supported_v1`. Sources : pages 33 à 43 et 55.

```text
FUNCTION ExecuteValidatedControl(context, control_id, target):
  spec = ValidatedControlCatalog[control_id]
  REQUIRE spec EXISTS
  REQUIRE ScopeAndConsentAllow(context, spec, target)
  method = ResolveQualifiedNativeOrEmbeddedMethod(spec, TargetOS(target))
  IF method IS MISSING THEN
    RETURN ControlResult(control_id, capability = "not_supported_v1", value = UNKNOWN)
  ENDIF
  REQUIRE method.read_only AND method.no_persistent_installation
  REQUIRE method.no_internet_dependency
  REQUIRE method.timeout_and_output_and_rate_limits_defined
  intent = BuildTypedCataloguedIntent(context, spec, target, method)
  result = ExecuteOperationPipeline(context, intent)
  RETURN NormalizeControlResultWithEvidenceAndLimitations(control_id, result)
END FUNCTION
```

Ne pas confondre les axes :

- Couverture : supported_v1, partial_v1, not_supported_v1, declarative_v1.
- Exécution : SUCCEEDED, PARTIAL, FAILED, DENIED, TIMEOUT, UNKNOWN.
- Provenance : OBSERVED, DECLARED, INFERRED, UNVERIFIED.
- Verdict : résultat propre au contrôle, ou unknown/not_applicable justifié.

La collecte ne modifie pas le poste et ne remplit pas le catalogue des remédiations. Les corrections restent séparées, confirmées et vérifiées après exécution. Une collecte manquante ne vaut jamais conformité.

La revalidation finale des autorisations applique intégralement le chapitre 11. Les pré-vérifications incluent le budget de finalisation du chapitre 13. Un exemple générique d'adaptateur ou de parseur ne constitue pas le contrat OS de chacun des 50 contrôles.


## 9. Persistance, journalisation et temps

### 27. Gestion d’horloge — validation restituée

Source : PDF de conversation, pages 1 à 3, complété par l’isolement Internet décidé page 6.

- Référence hors ligne : « heure de la clé au démarrage », combinée à l’horloge monotone du poste ; pas de temps externe certifié.
- UTC milliseconde et fuseau local affichable.
- Alerte à 5 minutes ; TIME_UNTRUSTED à 15 minutes, seuils initiaux à réévaluer après pilote.
- Scellement : horodatage du système d’audit et empreinte du bundle, source temporelle explicite.
- Une dérive seule ne bloque pas l’audit, mais dégrade la confiance temporelle et figure au rapport.
- Le NTP initialement envisagé n’est pas utilisé pendant l’audit, puisque la décision ultérieure impose l’isolement Internet.

```text
FUNCTION ValidateTimeConsistency(runtime_context):
  snapshot = ReadUTCmsTimezoneMonotonicAndBootId()
  anchor = LoadAuditKeyStartupTimeAnchor(runtime_context)
  status = "UNVERIFIED_OFFLINE_TIME"
  IF AnchorUsableWithinCurrentBoot(anchor, snapshot) THEN
    expected = anchor.utc_ms + snapshot.monotonic - anchor.monotonic
    drift = ABS(snapshot.utc_ms - expected)
    IF drift >= 15 MINUTES THEN
      status = "TIME_UNTRUSTED"
    ELSE IF drift >= 5 MINUTES THEN
      status = "CLOCK_DRIFT_WARNING"
    ELSE
      status = "CONSISTENT_WITH_LOCAL_ANCHOR"
    ENDIF
  ENDIF
  CALL PersistTimeSnapshotWithSource(snapshot, anchor, status)
  CALL IncludeTimeConfidenceInReportAndSeal(status)
  runtime_context.time_status = status
  RETURN status
END FUNCTION
```

Qualification : « heure de la clé » n’implique pas qu’une clé USB dispose d’une horloge matérielle. L’ancre doit être définie et documentée ; une cohérence locale ne prouve pas l’heure absolue. Les temps monotones de deux démarrages différents ne sont pas comparés directement.### Données minimales de traçabilité

Chaque objet métier doit inclure, directement ou via un journal lié, les informations minimales suivantes.

- Identifiant stable.
- `audit_id`.
- Créateur ou source.
- Date de création et date de dernière modification.
- Version ou révision.
- État courant et historique des transitions.
- Contexte d’exécution : session, actif, poste, réseau, version applicative.
- Justification de la décision, lorsqu’un objet résulte d’une action humaine.
- Références aux preuves, règles, actions et rapports qui en dépendent.

Cette structure de traçabilité permet de reconstituer de bout en bout : qui a fait quoi, sur quel actif, à quel moment, à partir de quelle preuve, selon quelle règle, avec quelle décision et quel résultat.

Une ancre locale et une horloge monotone ne démontrent pas l'heure absolue. Au changement de démarrage, les temps monotones ne sont pas comparés directement. Une dérive dégrade la confiance du dossier ; elle peut empêcher une nouvelle signature si sa politique temporelle ne peut être établie.

Les appels d'écriture atomique et de checkpoint doivent être concrétisés par le protocole de persistance ; le format du journal et sa protection exacte ne sont pas inventés ici. Si A est retirée, ne pas prétendre qu'une écriture finale sur A a réussi.


# Partie III — Socle de confiance et environnement d’exécution


## 10. Démarrage, activation et intégrité

### 1. Commande de l’audit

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

### 2. Préparation de l’audit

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

### 3. Activation de l’audit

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

### 4. Présentation et mise en confiance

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

Le dirigeant comprend ce qui va être fait, ce qui ne sera pas fait, et dans quel cadre Alfred l’accompagnera.### 23. Intégrité au démarrage

### Arbitrages enregistrés

| Point | Statut |
|---|---|
| Liste exacte des fichiers signés/scellés | Confirmé : fichiers initialement présents sur la clé |
| Type de signature ou d’empreinte utilisé | Confirmé : signature EdDSA |
| Comportement si un composant non critique est altéré | Confirmé : tentative de restauration à l’état d’origine ; sans état approuvé, composant laissé altéré |

```text
FUNCTION VerifyStartupIntegrity(runtime_context):
  REQUIRE VerifyManifestEdDSAFromPinnedTrustRoot() == TRUE
  components = [
    "main_executable",
    "operation_registry",
    "rule_bundle",
    "parser_bundle",
    "schema_bundle",
    "trusted_public_keys"
  ]

  FOR EACH component IN components:
    manifest_entry = LoadManifestEntry(component)
    local_hash = ComputeLocalHash(component)

    IF local_hash != manifest_entry.expected_hash THEN
      EMIT SecurityIncident("STARTUP_INTEGRITY_MISMATCH", component)

      IF ComponentIsCritical(component) THEN
        BLOCK ApplicationStartup WITH REASON "CRITICAL_COMPONENT_TAMPERED"
      ELSE
        restore_result = TryRestoreComponentFromApprovedOrigin(component)

        IF restore_result == "RESTORED" THEN
          MARK component AS "RESTORED_FROM_APPROVED_ORIGIN"
        ELSE
          MARK component AS "DEGRADED_UNTRUSTED"
        ENDIF
      ENDIF
    ENDIF
  END FOR

  ASSERT RuleBundleVersionCompatibleWithSchemas()
  ASSERT ParserBundleVersionCompatibleWithOperationRegistry()

  CALL DisableUntrustedComponentsAndTheirDependencies()
  RETURN CurrentVerifiedIntegrityStatus()
END FUNCTION
```


## 11. Identités, authentification et permissions

### 25. Authentification, sessions et permissions

### 25.1 Règles de référence

- Un auditeur par mission ; le dirigeant conserve l’autorité de délégation.
- Code auditeur valable 72 heures et renouvelable par le dirigeant.
- Trois échecs consécutifs bloquent le code dirigeant ou auditeur concerné ; les compteurs persistent entre redémarrages.
- Un nouveau code auditeur est généré par le dirigeant ; l’ancien code est invalidé.
- Dix minutes d’inactivité utilisateur verrouillent la session ; le code dirigeant est requis pour la déverrouiller.
- L’élévation et la purge sont les actions sensibles identifiées ; les corrections conservent leur confirmation explicite propre.
- Élévation réservée à l’auditeur, limitée à l’opération cataloguée ; aucun identifiant administrateur conservé ni processus privilégié volontairement maintenu après l’opération.
- Purge déclenchée par le dirigeant avec nouvelle saisie de son code et confirmation exacte du dossier et des supports. L’auditeur seul ne peut pas la déclencher.
- Journaliser décisions, refus, blocages, confirmations, révocations et usages des autorisations, sans secrets en clair.
- Audit isolé d’Internet ; une procédure opérateur extérieure ne déclenche pas une connexion de l’application pendant la mission.

### 25.2 Décisions A1 à A7

| Réf. | Événement | Effet confirmé |
|---|---|---|
| A1 | Expiration code auditeur | Bloquer toute nouvelle opération ; laisser finir une collecte lecture seule déjà autorisée dans ses bornes ; renouvellement dirigeant requis |
| A2 | Retrait délégation | Révoquer code et confirmations en attente, bloquer les nouveaux lancements, conserver l’état et verrouiller la session auditeur |
| A3 | 10 minutes d’inactivité | Verrouiller l’interface ; les événements automatiques ne remettent pas le compteur à zéro ; collecte autorisée déjà lancée terminable |
| A4 | Déverrouillage dirigeant | Ne renouvelle pas une délégation expirée/révoquée ; contrôles indépendants |
| A5 | Élévation | Privilège limité à l’opération ; ni identifiants conservés ni processus privilégié maintenu après usage |
| A6 | Purge | Dirigeant uniquement, réauthentification fraîche et confirmation exacte du dossier/supports |
| A7 | Modification en cours affectée par expiration/révocation/verrouillage | Procédure d’arrêt sûr propre à l’action ; aucune interruption brutale ni rejeu automatique ; vérification et revue avant reprise |

### 25.3 Matrice d’autorité du bloc

| Opération | Dirigeant | Auditeur | Condition |
|---|---|---|---|
| Générer/renouveler code auditeur | Oui | Non | Authentification dirigeant valide ; ancien code invalidé |
| Révoquer délégation | Oui | Non | Révocation persistée, confirmations invalidées |
| Déverrouiller session | Oui | Non seul | Code dirigeant valide ; délégation recontrôlée séparément |
| Collecte d’audit cataloguée | Pas par le seul rôle dirigeant | Oui | Session ouverte, délégation valide, état/périmètre/outil autorisés |
| Demander élévation | Non | Oui | Opération cataloguée nécessitant ce droit et confirmation spécifique |
| Exécuter correction | Pas d’autorisation implicite par ce bloc | Selon catalogue de remédiations | Confirmation exacte et contrat de correction à définir au bloc 3 |
| Purger | Oui | Non | Nouvelle saisie code, dossier et supports explicitement confirmés, politique de rétention applicable |
| Réinitialiser code dirigeant | Via autorisation signée | Non | Identité vérifiée hors application par l’opérateur ; jeton local vérifié |
| Autoriser une opération | Jamais Alfred | Jamais par seule sortie IA | Contrôleur indépendant et droits effectifs |

Cette matrice ne remplace pas les règles propres à l’export, au suivi ou à la validation métier du rapport. Une entrée non définie pour une opération et un état est refusée par défaut, sans prétendre que l’opération est définitivement exclue du produit.

### 25.4 Modèle minimal

```text
Credential:
  credential_id, actor_id, role, audit_id
  verifier, consecutive_failures, blocked, revoked
  issued_at, expires_at, generation

Session:
  session_id, actor_id, audit_id, locked
  last_user_activity_monotonic, boot_id
  delegation_generation

Approval:
  approval_id, actor_id, audit_id
  operation_id, operation_version, target_ids
  canonical_parameters_hash, credential_generation
  issued_at, expires_at, consumed

AuthorizationEvent:
  event_id, sequence, source_time, time_confidence
  actor_id, role, audit_id, session_id
  operation_id, target_ids, decision, reason
```

Un recul d’horloge ne prolonge jamais silencieusement une délégation : si son expiration ne peut pas être évaluée avec suffisamment de certitude, bloquer les nouveaux lancements et demander régularisation au dirigeant. Ce garde-fou est une traduction technique, non une nouvelle modification du seuil temporel 5/15 minutes.

### 25.5 Authentification et verrouillage

```text
FUNCTION AuthenticateCredential(credential_id, supplied_code):
  LOCK CredentialRecord(credential_id)
  TRY:
    credential = LoadCredential(credential_id)
    IF credential IS MISSING OR credential.blocked OR credential.revoked THEN
      RETURN JournalAndDeny("CREDENTIAL_UNAVAILABLE")
    ENDIF
    IF CredentialExpiredOrExpiryUnverifiable(credential) THEN
      RETURN JournalAndDeny("CREDENTIAL_EXPIRED_OR_TIME_UNCERTAIN")
    ENDIF
    IF NOT VerifySecretAgainstProtectedVerifier(supplied_code, credential.verifier) THEN
      credential.consecutive_failures += 1
      IF credential.consecutive_failures >= 3 THEN
        credential.blocked = TRUE
      ENDIF
      CALL PersistCredentialAtomically(credential)
      RETURN JournalAndDeny("INVALID_CODE")
    ENDIF
    credential.consecutive_failures = 0
    CALL PersistCredentialAtomically(credential)
    RETURN AuthenticatedActor(credential.actor_id, credential.role)
  FINALLY:
    CALL ClearTransientSecretBuffersAsSupported(supplied_code)
    UNLOCK CredentialRecord(credential_id)
END FUNCTION

FUNCTION EnforceInactivityLock(session):
  IF MonotonicNow() - session.last_user_activity_monotonic >= 10 MINUTES THEN
    CALL LockSessionAndInvalidatePendingApprovals(session, "INACTIVITY")
    CALL HandleRunningOperationsAfterAuthorizationLoss(session, "SESSION_LOCKED")
  ENDIF
END FUNCTION

FUNCTION UnlockSession(session, director_credential, supplied_code):
  actor = AuthenticateCredential(director_credential, supplied_code)
  REQUIRE actor.role == DIRECTOR
  REQUIRE actor.authorized_client_id == ClientOfAudit(session.audit_id)
  session.locked = FALSE
  session.last_user_activity_monotonic = MonotonicNow()
  CALL PersistAndJournalSessionUnlock(session, actor)
  IF NOT AuditorDelegationValidForSession(session) THEN
    RETURN UnlockedButAuditActionsBlocked("DELEGATION_RENEWAL_REQUIRED")
  ENDIF
  RETURN Unlocked()
END FUNCTION
```

Seuls les événements utilisateur reconnus mettent à jour l’activité ; progression de collecte, journalisation et sortie IA ne la prolongent pas.

### 25.6 Expiration, révocation et opérations en cours

```text
FUNCTION RevokeAuditorDelegation(audit_id, director_authorization):
  REQUIRE ValidDirectorAuthorizationForAudit(director_authorization, audit_id)
  ATOMIC:
    CALL RevokeCurrentAuditorCredential(audit_id)
    CALL IncrementDelegationGeneration(audit_id)
    CALL InvalidatePendingApprovals(audit_id)
    CALL LockAuditorSessions(audit_id)
    CALL PersistRevocationAndJournal(audit_id)
  END ATOMIC
  CALL HandleRunningOperationsAfterAuthorizationLoss(audit_id, "REVOKED")
END FUNCTION

FUNCTION HandleRunningOperationsAfterAuthorizationLoss(target, reason):
  CALL DenyNewOperationStarts(target)
  FOR EACH operation IN RunningOperations(target):
    IF operation.class == READ_ONLY THEN
      CALL PermitCompletionWithinOriginalScopeTimeoutAndOutputLimits(operation)
      CALL PersistResultWithoutUnlockingSession(operation)
    ELSE
      CALL EnterOperationSpecificSafeStop(operation, reason)
      CALL VerifyPostInterruptionState(operation)
      CALL MarkHumanReviewRequired(operation)
      CALL ProhibitAutomaticReplay(operation)
    ENDIF
  END FOR
END FUNCTION
```

Terminer une collecte ne permet pas d’enchaîner automatiquement un nouveau contrôle. Une correction dépourvue de contrat d’arrêt sûr qualifié n’est pas rendue exécutable par une fonction générique.

### 25.7 Contrôle obligatoire avant chaque lancement

```text
FUNCTION AuthorizeOperation(context, session, operation, target, parameters):
  REQUIRE AuditKeyPresent(context)
  REQUIRE ProductIntegrityVerified(context)
  CALL EnforceInactivityLock(session)
  IF session.locked THEN
    RETURN JournalAndDeny("SESSION_LOCKED")
  ENDIF
  IF NOT ActorCredentialValid(session.actor) THEN
    RETURN JournalAndDeny("CREDENTIAL_INVALID")
  ENDIF
  IF session.actor.role == AUDITOR AND NOT AuditorDelegationValid(context, session.actor) THEN
    RETURN JournalAndDeny("DELEGATION_INVALID")
  ENDIF
  IF NOT PermissionMatrixAllows(session.actor.role, context.state, operation.id) THEN
    RETURN JournalAndDeny("ROLE_OR_STATE_DENIED")
  ENDIF
  IF NOT ScopeAllows(context, operation, target) THEN
    RETURN JournalAndDeny("OUT_OF_SCOPE")
  ENDIF
  IF operation.requires_confirmation AND NOT ExactUnconsumedApprovalValid(
      session.actor, context.audit_id, operation.id, operation.version, target, parameters) THEN
    RETURN PendingConfirmation()
  ENDIF
  RETURN JournalAndAllow()
END FUNCTION
```

Raccordement : contrôle dans ValidateIntent puis revalidation immédiatement avant l’exécution. Le passage validation → consommation d’une confirmation → lancement est synchronisé avec révocation/expiration ; si les droits ont changé, le lancement est refusé. Une confirmation à usage unique ne couvre pas deux lancements.

### 25.8 Élévation et purge

```text
FUNCTION RunElevatedCataloguedOperation(context, session, operation, target, parameters):
  REQUIRE session.actor.role == AUDITOR
  REQUIRE operation.requires_elevation
  REQUIRE AuthorizeOperation(context, session, operation, target, parameters) == ALLOWED
  privilege = RequestOSPrivilegeForThisOperationWithoutStoringCredentials(operation)
  IF privilege.status != GRANTED THEN
    CALL RecordPartialCoverageAndElevationRefusal(context, operation)
    RETURN Denied("ELEVATION_REFUSED")
  ENDIF
  TRY:
    RETURN ExecuteBoundedCataloguedOperation(operation, target, parameters, privilege)
  FINALLY:
    CALL ReleasePrivilegeAndTerminatePrivilegedHelperWhenSafe(privilege)
    CALL IncludeElevationOutcomeInReport(context, operation)
END FUNCTION

FUNCTION AuthorizePurge(context, session, director_code, exact_targets):
  REQUIRE AuthenticateFreshDirectorForAudit(context, director_code)
  REQUIRE RetentionAndPurgePolicyAllows(context, exact_targets)
  REQUIRE ExplicitExactPurgeConfirmation(context.audit_id, exact_targets)
  CALL JournalPurgeAuthorizationWithoutSecrets(context, exact_targets)
  RETURN SingleUsePurgeApproval(context.audit_id, exact_targets)
END FUNCTION
```

La purge et l’élévation ne confèrent aucun droit d’exécution libre. Le détail de chaque correction reste au catalogue de remédiations.

### 25.9 Code dirigeant bloqué — décision confirmée

Après vérification de l’identité du dirigeant par l’organisation opératrice, remise d’une autorisation de réinitialisation signée, à usage unique, liée au client et à la clé. L’application la vérifie localement puis permet un nouveau code et invalide l’ancien. Cette procédure est distincte de la récupération chiffrée par la clé B et ne donne aucun pouvoir de déchiffrement à l’opérateur.

```text
FUNCTION ResetBlockedDirectorCode(runtime, signed_authorization, new_code):
  token = VerifyResetAuthorizationSignature(signed_authorization, runtime.trusted_reset_keys)
  REQUIRE token.purpose == "RESET_DIRECTOR_CODE"
  REQUIRE token.client_id == runtime.client_id
  REQUIRE token.audit_key_id == runtime.audit_key_id
  REQUIRE TokenValidityVerifiableAndCurrent(token)
  REQUIRE NOT ResetAuthorizationConsumed(token.authorization_id)
  REQUIRE NewCodeConformsToConfiguredCredentialPolicy(new_code)
  ATOMIC:
    CALL MarkResetAuthorizationConsumed(token.authorization_id)
    CALL ReplaceDirectorCredentialWithProtectedVerifier(new_code)
    CALL InvalidateOldDirectorCredentialAndItsPendingApprovals()
    CALL JournalDirectorResetWithoutSecret(token.authorization_id)
  END ATOMIC
  CALL ClearTransientSecretBuffersAsSupported(new_code)
  RETURN ResetCompletedWithoutDecryptingAuditData()
END FUNCTION
```

La vérification de signature ne remplace pas les facteurs nécessaires au déchiffrement du dossier. Le registre de consommation doit résister aux restaurations/rejeux dans le périmètre matériel retenu ; sa qualification est un travail technique obligatoire. La référence DocuSign peut servir à la vérification d’identité mais n’est pas recyclée comme secret utilisateur.

### 25.10 Tests d’acceptation du bloc

| Test | Attendu |
|---|---|
| Troisième code erroné puis redémarrage | Code reste bloqué |
| Code expiré, session ouverte | Aucun nouveau lancement |
| Révocation pendant collecte | Résultat borné conservé, aucun enchaînement |
| Inactivité pendant collecte | Interface verrouillée ; collecte seule terminable |
| Déverrouillage avec délégation expirée | Déverrouillage réussi, opérations auditeur toujours bloquées |
| Révocation entre validation et lancement | Lancement refusé |
| Changement de cible/paramètres après confirmation | Nouvelle confirmation requise |
| Purge par auditeur seul | Refus |
| Purge sans nouvelle saisie dirigeant | Refus |
| Refus élévation OS | Contrôle dégradé, audit restant poursuivable |
| Correction en cours et verrouillage | Arrêt sûr, vérification, revue, aucun rejeu |
| Jeton de reset pour autre client/clé | Refus |
| Jeton de reset expiré ou déjà consommé | Refus |
| Reset code sans facteur de déchiffrement | Aucun contournement de la protection des données |

Ces tests sont à implémenter/exécuter ; ils ne sont pas annoncés comme réussis.

Le dirigeant qui réalise lui-même l'audit doit passer par le rôle opérationnel d'auditeur prévu au parcours ; le seul rôle dirigeant n'accorde pas implicitement les droits de collecte. La validation finale demeure réservée au dirigeant. Les permissions de remise externe suivent l'annexe G et ne sont pas assimilées automatiquement aux seules actions sensibles élévation/purge.


## 12. Protection des données, clés et secrets

Les usages sont distincts : signature des mises à jour ; attestation des identités de A ; signature Ed25519 matérielle des exports ; chiffrement du dossier ; récupération B ; chiffrement des remises age. Aucun secret universel de signature embarqué, aucun escrow opérateur de déchiffrement.

La clé privée Ed25519 d'export est générée et utilisée dans le matériel de A, non exportable. Aucun repli logiciel implicite. B ne restaure pas cette clé : une nouvelle A reçoit une nouvelle identité attestée.

Attestation et période d'usage : douze mois calendaires maximum, non prolongés par réémission. Paquet de confiance : 604 800 secondes maximum à partir de son émission, borné également par sa validité signée. Une suspension autorise l'import local contrôlé d'un nouveau paquet signé, sans connexion Internet et sans mise à jour des composants d'audit.

Les procédures détaillées T2 à T5 et les schémas sont inclus dans l'annexe G. La politique R1–R5 exclut tout secret de remise de B et du stockage durable. Les algorithmes de chiffrement interne A/B ne sont pas déduits de l'enveloppe age de remise ; leur instanciation demeure distincte.


## 13. Ressources, mises à jour et modes dégradés

### 22. Mise à jour sécurisée

### Arbitrages enregistrés

| Point | Statut |
|---|---|
| Mise à jour automatique autorisée ou uniquement manuelle | Confirmé : automatique |
| Mise à jour possible pendant un audit en cours | Confirmé : non ; uniquement hors cycle d’audit |
| Conservation de plusieurs clés publiques de signature pour rotation | Confirmé : oui, prévoir plusieurs clés publiques approuvées |
| Politique de rollback automatique après échec de démarrage | Confirmé : retour au dernier point de sauvegarde validé ; sans sauvegarde, audit à reprendre intégralement |

### Décision confirmée

Un audit **suspendu** est traité comme un cycle d’audit encore actif. En conséquence, aucune mise à jour ne doit s’exécuter tant qu’un audit est suspendu et non clôturé explicitement.

```text
FUNCTION CheckAndApplySecureUpdate(runtime_context):
  REQUIRE NoActiveSuspendedOrAwaitingFinalValidationAudit(runtime_context) == TRUE

  update_metadata = FetchUpdateMetadata(runtime_context)

  IF update_metadata.available == FALSE THEN
    RETURN "NO_UPDATE"
  ENDIF

  IF UpdateChannelAllowed(update_metadata.channel, runtime_context.policy) == FALSE THEN
    RETURN "CHANNEL_DENIED"
  ENDIF

  package = DownloadUpdatePackage(update_metadata)
  signature_valid = VerifyUpdateSignature(package, update_metadata.signature, runtime_context.trusted_public_keys)

  IF signature_valid == FALSE THEN
    EMIT SecurityIncident("UPDATE_SIGNATURE_INVALID", package.version)
    RETURN "UPDATE_REJECTED"
  ENDIF

  IF CompatibleWithCurrentAuditBundle(package.version, runtime_context.bundle_schema_version) == FALSE THEN
    RETURN "UPDATE_DEFERRED_INCOMPATIBLE_SCHEMA"
  ENDIF

  CALL StageUpdate(package)
  install_result = InstallStagedUpdate(package)

  IF install_result.status != "SUCCESS" THEN
    CALL RollbackStagedUpdateIfSupported(package)
    RETURN "UPDATE_INSTALL_FAILED"
  ENDIF

  restart_result = RestartApplicationForUpdate(package)

  IF restart_result.healthcheck != "OK" THEN
    CALL RollbackToPreviousVersion(package)
    checkpoint = ResolveLastValidatedSystemCheckpoint(runtime_context)

    IF checkpoint EXISTS THEN
      CALL RestoreAuditStateFromCheckpoint(checkpoint)
    ELSE
      CALL MarkInProgressAuditAsRestartRequired()
    ENDIF

    EMIT SecurityIncident("UPDATE_POST_BOOT_HEALTHCHECK_FAILED", package.version)
    RETURN "UPDATE_ROLLED_BACK"
  ENDIF

  RETURN "UPDATE_APPLIED"
END FUNCTION
```

### 29. Alfred local et mode dégradé

Sources : pages 6 à 16 ; décisions de mode dégradé pages 2 à 3.

| Composant | Décision projet retenue |
|---|---|
| Architecture | Moteur de règles déterministe + Laya local + LLM local ; contrôleur Rust indépendant |
| Modèle décisionnel | Laya, poids signés, ONNX Runtime embarqué |
| LLM | Gemma 4 E2B IT QAT, GGUF Q4_0, llama.cpp embarqué |
| Autorité | Règles et contrôleur ; IA non autoritaire, aucune exécution libre |
| Réseau | Audit isolé d’Internet, sans cloud ni télémétrie ; IPC local, sans port d’écoute exposé |
| Ressources | RAM hôte disponible, budget adaptatif partagé, mmap, aucun verrouillage RAM par défaut |
| Multimodalité | Texte seul en V1 ; image, documents visuels et audio désactivés par défaut |
| Repli | Mode déterministe si IA indisponible ou pression mémoire élevée |
| Évolution | Gemma 4 E4B après qualification ; pas de remplacement automatique non qualifié |

Ces noms restituent les choix de la conversation ; ils ne constituent pas une nouvelle vérification des modèles, licences, performances ou compatibilités. Les artefacts exacts restent à qualifier et à signer. Les propositions antérieures Qwen/Mistral ne sont pas retenues comme standard V1. vLLM n’est pas une dépendance obligatoire.

```text
FUNCTION InitializeLocalAlfred(runtime_context):
  CALL EnforceOfflineAuditBoundary(runtime_context)
  manifest = LoadAndVerifySignedAIArtifactManifest()
  budget = ComputeAdaptiveHostMemoryBudget()
  IF NOT ArtifactsCompatible(manifest) OR NOT QualifiedMemoryBudget(budget) THEN
    RETURN EnterDegradedModeIfNecessary(runtime_context, "LOCAL_AI_UNAVAILABLE")
  ENDIF
  CALL StartSupervisedLayaONNXProvider(manifest, budget)
  CALL StartSupervisedLlamaCppProvider(manifest, budget,
    transport = "LOCAL_IPC", network_listener = FALSE, lock_ram = FALSE)
  CALL MonitorCombinedModelMemoryAndStopOnHighPressure()
  RETURN "LOCAL_AI_READY"
END FUNCTION

FUNCTION EnterDegradedModeIfNecessary(runtime_context, failure):
  profile = DetermineDegradedProfile(failure)
  CALL RecordCapabilitiesLostAndCoverageImpact(profile)
  SWITCH profile:
    CASE "LOCAL_AI_UNAVAILABLE", "MEMORY_PRESSURE":
      CALL StopAffectedLocalAIProviders()
      ENABLE StaticGuidanceMode()
      ENABLE DeterministicRuleEngineIfIntegrityVerified()
    CASE "NO_NETWORK_SCAN":
      DISABLE ActiveNetworkOperations()
      ENABLE AuthorizedHostOnlyWorkflow()
    CASE "LIMITED_HOST_COLLECTION":
      CALL MarkMissingCollectorsAsUnsupported()
      ENABLE TraceableManualEvidenceCapture()
    CASE "CRITICAL_COMPONENT_ALTERED":
      CALL DisableComponentAndDependencies()
      CALL ProhibitUnverifiedReplacement()
  ENDSWITCH
  RETURN profile
END FUNCTION
```

Le rapport dégradé est autorisé si ses lacunes et limites sont visibles, sous réserve de la couverture exigée et de l’intégrité du dossier et des règles. Un incident critique interdit validation et export finaux. Laya et le LLM n’accèdent jamais directement au shell, aux clés de protection, à la signature ou à l’export.

Les propositions chiffrées de profils RAM (<8 Go, etc.) ne sont pas promues en seuils validés : la conversation les présente comme valeurs à mesurer. Les probabilités de Laya, l’ordre des options, les versions de schéma et les faits référencés doivent être traçables ; aucune confiance de modèle n’autorise seule une action.

Exception explicite à l'interdiction de mises à jour pendant une suspension : import local d'un paquet de confiance signé seulement, selon le chapitre 12. Aucun changement de binaire, règles, parseurs ou modèles.

V7–V9 : avant collecte ou ajout, vérifier quotas source ET limites du dossier complet ET espace de finalisation. Une collecte variable nécessite une borne contrôlée. Aucune suppression, troncature de preuve validée, découpe multipart ou augmentation automatique du profil.

Si dépassement : préserver l'acquis, refuser les ajouts aggravants, tracer la cause et suspendre la finalisation. Un rapport déjà validé reste validé. Pas de clôture complète tant que les sorties et B ne sont pas vérifiées.

Réserve : 2 Gio. Seuils : avertissement 70 %, blocage nouvelles collectes 90 %. Bornes complètes en annexe H. Le dimensionnement exact de la marge des livrables de finalisation reste à établir sans inventer une valeur.


## 14. Alfred et les composants d’IA locale

### 1. Boucle conversationnelle principale

```text
FUNCTION AlfredConversationLoop(audit_context, user_message):
  REQUIRE audit_context EXISTS
  REQUIRE user_message NOT EMPTY

  CALL RecordConversationInput(audit_context, user_message)

  inferred_goal = InferGoalFromMessage(user_message, audit_context.state)
  confidence = ComputeGoalConfidence(inferred_goal, user_message, audit_context)

  IF confidence < MIN_GOAL_CONFIDENCE THEN
    CALL AskClarification(audit_context, user_message)
    RETURN
  ENDIF

  SWITCH inferred_goal.type:
    CASE "EXPLAIN_STEP":
      CALL ExplainCurrentStep(audit_context, inferred_goal)
      RETURN

    CASE "COLLECT_DECLARATIVE_DATA":
      CALL RunDeclarativeCollection(audit_context, inferred_goal)
      RETURN

    CASE "REQUEST_OPERATION":
      intent = BuildStructuredIntent(audit_context, inferred_goal)
      CALL SubmitIntentForValidation(audit_context, intent)
      RETURN

    CASE "EXPLAIN_FINDING":
      CALL ExplainFinding(audit_context, inferred_goal.finding_id)
      RETURN

    CASE "REQUEST_REMEDIATION":
      CALL RunRemediationProposalFlow(audit_context, inferred_goal)
      RETURN

    CASE "UNKNOWN_OR_AMBIGUOUS":
      CALL AskClarification(audit_context, user_message)
      RETURN
  ENDSWITCH
END FUNCTION
```

### 3. Collecte déclarative

```text
FUNCTION RunDeclarativeCollection(audit_context, inferred_goal):
  required_fields = GetRequiredDeclarativeFields(inferred_goal)

  FOR EACH field IN required_fields:
    IF audit_context.declarations[field] IS MISSING THEN
      answer = AskUserForField(field)
      normalized = NormalizeDeclarativeAnswer(field, answer)

      IF FieldRequiresConfirmation(field) THEN
        confirmed = ConfirmCriticalValueWithUser(field, normalized)
        IF confirmed == FALSE THEN
          CALL ReAskField(field)
          CONTINUE
        ENDIF
      ENDIF

      CALL StoreDeclarativeFact(audit_context, field, normalized, EvidenceStatus.DECLARED)
      EMIT Event("DECLARATIVE_FACT_STORED", audit_context.audit_id, field)
    ENDIF
  END FOR
END FUNCTION
```

### 4. Explication de blocage réseau

```text
FUNCTION ExplainNetworkBlockage(audit_context):
  REQUIRE audit_context.scope.network_scope_status IN ["AMBIGUOUS", "DENIED"]

  reasons = GetNetworkBlockReasons(audit_context)
  remediation_options = []

  APPEND remediation_options, "Sélectionner l’interface réseau correcte"
  APPEND remediation_options, "Se connecter au réseau interne validé"
  APPEND remediation_options, "Faire confirmer ou corriger le CIDR autorisé"
  APPEND remediation_options, "Retirer la cible hors périmètre"

  IF HostOnlyPathAllowed(audit_context) THEN
    APPEND remediation_options, "Poursuivre provisoirement l’audit local poste par poste"
  ENDIF

  CALL PresentBlockingExplanationToUser(reasons, remediation_options)
  EMIT Event("NETWORK_SCOPE_BLOCK_EXPLAINED", audit_context.audit_id, reasons)
END FUNCTION
```

### 29. Alfred local et mode dégradé

Sources : pages 6 à 16 ; décisions de mode dégradé pages 2 à 3.

| Composant | Décision projet retenue |
|---|---|
| Architecture | Moteur de règles déterministe + Laya local + LLM local ; contrôleur Rust indépendant |
| Modèle décisionnel | Laya, poids signés, ONNX Runtime embarqué |
| LLM | Gemma 4 E2B IT QAT, GGUF Q4_0, llama.cpp embarqué |
| Autorité | Règles et contrôleur ; IA non autoritaire, aucune exécution libre |
| Réseau | Audit isolé d’Internet, sans cloud ni télémétrie ; IPC local, sans port d’écoute exposé |
| Ressources | RAM hôte disponible, budget adaptatif partagé, mmap, aucun verrouillage RAM par défaut |
| Multimodalité | Texte seul en V1 ; image, documents visuels et audio désactivés par défaut |
| Repli | Mode déterministe si IA indisponible ou pression mémoire élevée |
| Évolution | Gemma 4 E4B après qualification ; pas de remplacement automatique non qualifié |

Ces noms restituent les choix de la conversation ; ils ne constituent pas une nouvelle vérification des modèles, licences, performances ou compatibilités. Les artefacts exacts restent à qualifier et à signer. Les propositions antérieures Qwen/Mistral ne sont pas retenues comme standard V1. vLLM n’est pas une dépendance obligatoire.

```text
FUNCTION InitializeLocalAlfred(runtime_context):
  CALL EnforceOfflineAuditBoundary(runtime_context)
  manifest = LoadAndVerifySignedAIArtifactManifest()
  budget = ComputeAdaptiveHostMemoryBudget()
  IF NOT ArtifactsCompatible(manifest) OR NOT QualifiedMemoryBudget(budget) THEN
    RETURN EnterDegradedModeIfNecessary(runtime_context, "LOCAL_AI_UNAVAILABLE")
  ENDIF
  CALL StartSupervisedLayaONNXProvider(manifest, budget)
  CALL StartSupervisedLlamaCppProvider(manifest, budget,
    transport = "LOCAL_IPC", network_listener = FALSE, lock_ram = FALSE)
  CALL MonitorCombinedModelMemoryAndStopOnHighPressure()
  RETURN "LOCAL_AI_READY"
END FUNCTION

FUNCTION EnterDegradedModeIfNecessary(runtime_context, failure):
  profile = DetermineDegradedProfile(failure)
  CALL RecordCapabilitiesLostAndCoverageImpact(profile)
  SWITCH profile:
    CASE "LOCAL_AI_UNAVAILABLE", "MEMORY_PRESSURE":
      CALL StopAffectedLocalAIProviders()
      ENABLE StaticGuidanceMode()
      ENABLE DeterministicRuleEngineIfIntegrityVerified()
    CASE "NO_NETWORK_SCAN":
      DISABLE ActiveNetworkOperations()
      ENABLE AuthorizedHostOnlyWorkflow()
    CASE "LIMITED_HOST_COLLECTION":
      CALL MarkMissingCollectorsAsUnsupported()
      ENABLE TraceableManualEvidenceCapture()
    CASE "CRITICAL_COMPONENT_ALTERED":
      CALL DisableComponentAndDependencies()
      CALL ProhibitUnverifiedReplacement()
  ENDSWITCH
  RETURN profile
END FUNCTION
```

Le rapport dégradé est autorisé si ses lacunes et limites sont visibles, sous réserve de la couverture exigée et de l’intégrité du dossier et des règles. Un incident critique interdit validation et export finaux. Laya et le LLM n’accèdent jamais directement au shell, aux clés de protection, à la signature ou à l’export.

Les propositions chiffrées de profils RAM (<8 Go, etc.) ne sont pas promues en seuils validés : la conversation les présente comme valeurs à mesurer. Les probabilités de Laya, l’ordre des options, les versions de schéma et les faits référencés doivent être traçables ; aucune confiance de modèle n’autorise seule une action.### 4. Présentation et mise en confiance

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

Les désignations de modèles dans le corpus sont des décisions de projet, pas une preuve de disponibilité des artefacts, de licence ou de compatibilité. Les empreintes, versions et limites qualifiées doivent être renseignées avant livraison. En l'absence de capacité qualifiée, repli déterministe ; pas de substitution improvisée de modèle.


# Partie IV — Parcours d’audit et moteur de décision


## 15. Préparation et verrouillage du périmètre

### 5. Déclarations du dirigeant

### Objectif

Déclarer le contexte métier, désigner l’auditeur et verrouiller les autorisations nécessaires avant l’exécution technique.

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

Le dossier d’audit est cadré, l’autorité métier est identifiée et les autorisations utiles sont explicitement validées.### 9. Déclaration de périmètre

```text
FUNCTION RunScopeDeclarationWorkflow(audit_context):
  REQUIRE audit_context.state == READY_FOR_SCOPE

  CALL AlfredConversationLoop(audit_context, "Collecte du périmètre")

  scope = BuildScopeFromDeclarations(audit_context)
  validation = ValidateDeclaredScope(scope)

  IF validation.status != "VALID" THEN
    CALL AskScopeCorrections(audit_context, validation)
    RETURN RunScopeDeclarationWorkflow(audit_context)
  ENDIF

  audit_context.scope = scope
  audit_context.scope.network_scope_status = AssessInitialNetworkScope(scope)

  SET STATE audit_context TO SCOPE_DECLARED
  EMIT Event("SCOPE_DECLARED", audit_context.audit_id, scope.scope_id)
END FUNCTION
```

### 33. Catalogue fonctionnel validé — socle réseau

Source : pages 42 à 44. Socle commun Windows/macOS/Linux dans le binaire embarqué, sans installation persistante ni pilote de capture.

| ID | Capacité et limite validée |
|---|---|
| NET-00 | Interfaces locales, IPv4, masque, passerelle, type de liaison |
| NET-01 | Sous-réseaux directement connectés et interface source |
| NET-02 | Cible privée et incluse dans le périmètre déclaré |
| NET-03 | Refus public, partagé, ambigu et hors périmètre |
| NET-04 | Consentement et périmètre journalisés sur la clé |
| NET-05 | ARP primaire, sous-réseau validé directement connecté, tentative/débit/délai bornés |
| NET-06 | ICMP complémentaire ; absence de réponse ne prouve pas absence d’hôte |
| NET-07 | mDNS/NetBIOS/SSDP en écoute passive bornée ; aucune requête de découverte, absence = non observé |
| NET-08 | OUI, nom et sources d’identification avec confiance ; pas d’identité confirmée automatiquement |

NET-02 et NET-04 sont préalables à toute activité active. NET-07 reste passif ; la requête active spécifique R-20 est une capacité distincte, autorisée seulement dans son propre contrat borné.


## 16. Phase réseau

### 6. Phase 1 — Audit du réseau interne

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

La phase 1 produit un inventaire réseau praticable, une cartographie claire et une base de rapprochement fiable pour l’audit poste par poste. Elle ne prétend pas connaître absolument tout l’historique du parc, mais documente ce qui a été déclaré, observé, confirmé ou laissé inconnu dans le périmètre autorisé.### 10. Phase 1 — réseau

```text
FUNCTION RunNetworkPhase(audit_context):
  REQUIRE audit_context.state == NETWORK_PHASE_READY
  CALL ValidateLocalScopeAndRecordConsent(audit_context)
  IF audit_context.scope.network_scope_status != "VALID" THEN
    SET STATE audit_context TO NETWORK_SCOPE_BLOCKED
    RETURN ScopeBlocked()
  ENDIF
  SET STATE audit_context TO NETWORK_PHASE_RUNNING
  CALL ExecuteBoundedARPPriorityAndComplementaryICMP(audit_context)
  CALL ObserveMDNSNetBIOSSSDPOnlyPassively(audit_context)
  FOR EACH host IN GetDiscoveredHosts(audit_context):
    CALL ReconcileObservedHostWithDeclaredAssets(audit_context, host)
    FOR EACH control_id IN ResolveApplicableValidatedNetworkControls(host):
      CALL ExecuteValidatedControl(audit_context, control_id, host)
    END FOR
  END FOR
  CALL RecordUnavailableOrUnperformedNetworkControls(audit_context)
  SET STATE audit_context TO NETWORK_PHASE_COMPLETED
  EMIT Event("NETWORK_PHASE_COMPLETED", audit_context.audit_id)
END FUNCTION
```

### 11. Rapprochement hôte observé / actif déclaré

```text
FUNCTION ReconcileObservedHostWithDeclaredAssets(audit_context, host):
  resolution = ResolveAutoAttachmentCandidate(host, audit_context.scope.declared_assets)
  IF resolution.status == "AUTO_ATTACH" THEN
    CALL CreateConfirmedLink(audit_context, host, resolution.asset)
    CALL JournalAttachmentSourcesAndIdentifiers(host, resolution)
  ELSE
    CALL RegisterUnresolvedObservedHost(audit_context, host, resolution)
    CALL AskAuditorToConfirmMatch(audit_context, host, resolution)
  ENDIF
END FUNCTION
```

### 26. Réconciliation des conflits

### Arbitrages enregistrés

| Point | Statut |
|---|---|
| Hiérarchie de confiance entre déclaration, observation locale et observation réseau | Confirmé : observation locale > observation réseau > déclaration |
| Seuil exact permettant un auto-rattachement réseau -> actif | Confirmé fonctionnellement : nom d’hôte + identifiant matériel concordants, sans contradiction |
| Cas imposant une revue humaine obligatoire | Confirmé : dès qu’un des deux identifiants manque, diverge ou entre en collision |

### Règles complémentaires retenues

- Une source supérieure contredisant une source inférieure l’emporte, mais le conflit reste journalisé.
- Deux observations locales contradictoires imposent une revue humaine.
- Deux observations réseau contradictoires nécessitent rapprochement puis revue humaine si l’ambiguïté persiste.
- Une déclaration contredite par observation reste conservée comme contexte, sans primer sur l’observation.
- L’auto-rattachement exige l’absence de contradiction et un candidat unique.

```text
FUNCTION ResolveFactConflict(conflict_set):
  FOR EACH group IN GroupClaimsBySemanticTarget(conflict_set):
    claims = FilterComparableValidFreshClaims(group)
    IF claims IS EMPTY THEN
      STORE ConflictResolution(group, NULL, "INSUFFICIENT_EVIDENCE")
      CONTINUE
    ENDIF
    best = ClaimsAtHighestSourceRank(claims, [LOCAL, NETWORK, DECLARED])
    IF MutuallyContradictory(best) THEN
      STORE ConflictResolution(group, NULL, "HUMAN_REVIEW_REQUIRED")
    ELSE
      STORE ConflictResolution(group, SelectConsistentRepresentative(best), "SOURCE_PRECEDENCE")
    ENDIF
    CALL PreserveOriginalClaimsAndResolutionRationale(group)
  END FOR
END FUNCTION

FUNCTION ResolveAutoAttachmentCandidate(observed_host, declared_assets):
  candidates = FindCandidateAssetsByHostnameAndHardwareId(observed_host, declared_assets)

  IF observed_host.hostname IS MISSING THEN
    RETURN ManualReview("HOSTNAME_MISSING")
  ENDIF

  IF observed_host.hardware_id IS MISSING THEN
    RETURN ManualReview("HARDWARE_ID_MISSING")
  ENDIF

  IF Count(candidates) == 0 THEN
    RETURN ManualReview("NO_MATCHING_ASSET")
  ENDIF

  IF Count(candidates) > 1 THEN
    RETURN ManualReview("COLLIDING_MATCHES")
  ENDIF

  candidate = candidates[0]

  IF ContradictoryAttachmentSignalsExist(observed_host, candidate) THEN
    RETURN Conflict("ATTACHMENT_SIGNAL_CONTRADICTION")
  ENDIF

  RETURN AutoAttach(candidate, confidence = "HIGH")
END FUNCTION
```

Les 24 fiches et leurs limites sont reproduites dans l'annexe D. L'auto-rattachement technique ne supprime pas la nomination et la validation d'identification prévues au parcours. Un numéro de série peut soutenir une confirmation humaine ; il n'introduit pas un auto-rattachement à un identifiant unique. La découverte passive et la sonde active R-20 restent des capacités distinctes.


## 17. Phase hôte

### 7. Phase 2 — Audit des postes et équipements inclus

### Objectif

Auditer les postes inclus dans le périmètre validé, produire des constats locaux exploitables et enregistrer les décisions de correction ou de report.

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

Le catalogue détaillé H-01–H-26 en annexe D précise les limites des intitulés de modules : mises à jour connues localement, pas de recherche Internet ; métadonnées USB, pas de preuve d'exfiltration ; sauvegarde déclarée/test documenté, pas de restauration déclenchée. La collecte initiale de chaque poste est close avant l'offre de remédiation. Le choix reprise/premier audit/nouvel audit et la consultation facultative du rapport réseau sont conservés.

Les corrections ne conditionnent pas la fin de phase. Les lacunes sont conservées même lorsqu'un poste reçoit un statut de traitement explicite.


## 18. Moteur de règles et priorisation

### Principes de conception

Le moteur ne doit jamais fonctionner comme une boîte noire. Toute sortie utile — constat, priorité, action, réserve ou blocage — doit pouvoir être reliée à une règle identifiée, à des faits d’entrée, à des preuves et à un contexte d’exécution documenté.

Le moteur doit également rester modulaire, explicable, déterministe dans ses évaluations de conformité et prudent lorsqu’il rencontre des données incomplètes, contradictoires, obsolètes ou hors périmètre. L’incertitude doit être représentée comme telle et non masquée derrière un résultat artificiellement ferme.

L’assistance d’IA conversationnelle peut aider à expliquer, reformuler, résumer et guider l’utilisateur, mais elle ne remplace pas le raisonnement de règles portant la qualification métier finale.

### Position dans l’architecture

Le moteur de règles se situe au centre de la couche d’audit. Il reçoit les données du parcours déclaratif, des collecteurs locaux, des modules de cartographie, des contrôles poste, des validations humaines et du contexte de périmètre.

Il alimente ensuite les modules de génération de constats, de priorisation, de recommandations, de correction contrôlée et de production du rapport.

| Couche | Rôle du moteur |
|---|---|
| Couche audit | Normaliser les faits, exécuter les règles, produire constats, priorités, actions et réserves  |
| Couche rapport | Consommer les sorties consolidées et les rendre lisibles  |
| Espace de suivi | Réutiliser les actions, leur état et leur historique après clôture  |

### Chaîne décisionnelle

| Étape | Entrées | Traitement | Sorties |
|---|---|---|---|
| **Facts** | Collectes, réponses déclaratives, contexte session, périmètre, métadonnées d’actifs | Normalisation, validation, rattachement, qualification de fiabilité | Faits structurés et preuves liées  |
| **Rules** | Faits, contexte audit, version de règle, politique de périmètre | Évaluation déterministe, gestion des préconditions et incertitudes | Résultats de règles  |
| **Findings** | Résultats de règles, preuves, actifs, réserves | Création ou mise à jour de constats | Constats confirmés, à confirmer, informatifs ou écartés  |
| **Priorities** | Constats, criticité d’actif, impact, exposition, confiance | Scoring, regroupement, tri et justification | Priorités ordonnées  |
| **Actions** | Priorités, constats, politiques, capacités de l’environnement | Proposition, confirmation, exécution autorisée ou suivi | Plan d’actions traçable  |

### Facts

### Rôle

Un **fait** est une information métier ou technique atomique, structurée et contextualisée. Il peut provenir d’un collecteur local, d’un parcours déclaratif, d’une saisie humaine, d’une détection poste, d’une observation réseau ou d’un résultat de correction.

Un fait ne vaut pas encore constat ; il constitue une donnée exploitable par les règles.

### Données d’entrée

Les faits peuvent être dérivés de plusieurs sources :

- Réponses du dirigeant ou de l’auditeur au parcours déclaratif.
- Données d’identification d’un poste ou d’un actif.
- Résultats de scans ou d’observations autorisées sur le réseau.
- Informations locales système sur Windows, macOS ou Linux.
- Informations issues d’une action corrective ou d’un contrôle de revalidation.
- Contexte de session, périmètre, état de la clé et état de connectivité.

### Normalisation

Chaque fait est converti dans une structure homogène comprenant au minimum :

- `fact_id`.
- `audit_id`.
- `session_id`.
- `asset_id` si applicable.
- type de fait.
- valeur ou état observé.
- source.
- horodatage.
- preuve associée.
- niveau de confiance.
- état de validité.

### États possibles d’un fait

| État | Signification |
|---|---|
| **Valide** | Fait cohérent, complet et exploitable  |
| **Incomplet** | Fait partiellement renseigné ou sans contexte suffisant  |
| **Contradictoire** | Fait incompatible avec une autre information jugée fiable  |
| **Obsolète** | Fait dépassant la durée de fraîcheur admissible  |
| **Hors périmètre** | Fait collecté ou déclaré pour un actif ou un espace non autorisé  |
| **Non exploitable** | Fait rejeté pour erreur de collecte, absence d’intégrité ou source inconnue  |

### Règles de traitement des faits

Un fait hors périmètre ne doit jamais alimenter un constat ni une action. Un fait contradictoire ne doit pas être arbitré silencieusement ; il doit déclencher soit une réserve, soit une revue humaine, soit une collecte complémentaire.

Un fait obsolète peut être conservé dans le journal mais ne doit être utilisé que si la règle autorise explicitement une fraîcheur plus faible.

### Rules

### Rôle

Une **règle** formalise une logique déterministe permettant d’interpréter des faits dans un contexte donné. Elle est versionnée, identifiée, documentée et rejouable.

### Structure attendue d’une règle

| Champ | Rôle |
|---|---|
| `rule_id` | Identifiant stable de la règle |
| `rule_version` | Version de la logique appliquée |
| Domaine | Réseau, poste, identité, sauvegarde, organisation, continuité, etc. |
| Préconditions | Conditions minimales d’exécution |
| Faits requis | Liste des faits nécessaires |
| Expression logique | Condition ou combinaison de conditions à évaluer |
| Résultat possible | Conforme, non conforme, incertain, non applicable |
| Niveau minimal de preuve | Seuil de preuve exigé pour confirmer |
| Niveau minimal de confiance | Seuil de confiance requis |
| Modèle de sortie | Type de constat, réserve, ou suggestion d’action |
| Explication | Texte ou structure expliquant la décision |

### Préconditions

Une règle ne doit pas s’exécuter si ses préconditions ne sont pas remplies. Les préconditions typiques sont :

- actif dans le périmètre autorisé ;
- type d’actif compatible avec la règle ;
- phase d’audit autorisée ;
- droits suffisants ;
- connectivité ou contexte local compatible ;
- identité du poste suffisamment fiable.

### Résultats possibles

| Résultat | Signification |
|---|---|
| **Conforme** | Les conditions attendues sont satisfaites  |
| **Non conforme** | Les conditions attendues ne sont pas satisfaites  |
| **Incertain** | Les faits disponibles ne permettent pas une conclusion suffisamment sûre  |
| **Non applicable** | La règle ne s’applique pas à l’actif ou au contexte  |
| **Bloquant** | La règle détecte une condition empêchant de poursuivre une phase  |

### Exécution des règles

Les règles doivent être exécutées de manière traçable, avec conservation :

- des faits d’entrée réellement utilisés ;
- de la version exacte de la règle ;
- du résultat calculé ;
- du niveau de confiance associé ;
- des preuves et du contexte ayant servi au calcul.

### Findings

### Rôle

Un **constat** est un résultat métier interprété dérivé d’un ou plusieurs résultats de règles. Il décrit un écart, une faiblesse, une exposition, une réserve ou un point conforme à signaler.

### Création de constat

Un constat est créé lorsqu’une règle retourne un résultat utile à la lecture de l’audit, notamment :

- non-conformité confirmée ;
- non-conformité probable mais nécessitant confirmation ;
- absence d’information critique ;
- impossibilité d’évaluer correctement une zone importante ;
- point de conformité majeur utile pour le rapport.

### États métier du constat

| Statut | Signification |
|---|---|
| **Brouillon** | Constat encore en cours de qualification  |
| **Confirmé** | Preuves suffisantes et confiance acceptable  |
| **À confirmer** | Données insuffisantes, ambiguës ou contradictoires  |
| **Informatif** | Point utile mais non priorisable  |
| **Écarté** | Résultat finalement rejeté  |
| **Accepté** | Risque connu et accepté humainement  |
| **Traité** | Le constat a reçu une action validée ou une mesure compensatoire  |

### Logique de qualification

| Résultat de règle | Niveau de preuve | Sortie métier |
|---|---|---|
| Non conforme | Suffisant | Constat confirmé  |
| Non conforme | Insuffisant | Constat à confirmer + réserve ou vérification  |
| Conforme | Suffisant | Point conforme ou aucune sortie selon politique  |
| Incertain | Partiel | Réserve ou constat à confirmer  |
| Non applicable | N/A | Pas de constat, éventuellement justification  |
| Bloquant | Suffisant | Blocage de phase + explication + procédure de résolution  |

### Priorities

### Rôle

Une **priorité** transforme un ou plusieurs constats en ordre de traitement métier. Elle permet d’organiser la restitution, les recommandations et le plan d’action selon le risque, l’urgence et la faisabilité.

### Entrées de priorisation

La priorité est calculée à partir des éléments suivants :

- gravité du constat ;
- impact métier potentiel ;
- criticité déclarée ou observée de l’actif ;
- exposition ou surface d’attaque ;
- étendue du problème ;
- confiance dans les faits et preuves ;
- existence ou non de compensations ;
- urgence opérationnelle ou réglementaire.

### Sortie de priorisation

Une priorité doit produire au minimum :

- un niveau lisible ;
- un rang ou score relatif ;
- une justification ;
- la liste des constats sources ;
- les réserves ou incertitudes affectant cette priorisation.

### Revue humaine

Toute priorisation modifiée manuellement doit conserver :

- l’auteur de la revue ;
- le motif ;
- l’état précédent ;
- les éléments justifiant la modification.

### Actions

### Rôle

Une **action** traduit une priorité ou un constat en traitement concret. Elle peut être corrective, organisationnelle, investigatrice, de suivi ou de décision de risque.

### Types d’actions

| Type | Finalité |
|---|---|
| **Correction technique** | Modifier l’état d’un système ou d’un poste  |
| **Mesure organisationnelle** | Modifier une pratique, un contrôle ou une procédure  |
| **Contrôle complémentaire** | Lever une réserve ou confirmer un constat  |
| **Acceptation de risque** | Reconnaître un écart sans correction immédiate  |
| **Report** | Différer l’action avec justification  |
| **Vérification de suivi** | Contrôler l’état après traitement  |

### Règles d’exécution

Aucune action de correction exécutable ne doit être lancée sans confirmation explicite. Le système peut préparer, expliquer et proposer, mais pas exécuter silencieusement.

Toute action exécutée doit conserver :

- l’acteur ayant confirmé ;
- l’acteur ou module ayant exécuté ;
- les paramètres appliqués ;
- le résultat ;
- les preuves avant et après ;
- les éventuels journaux techniques.

### États métier de l’action

| Statut | Signification |
|---|---|
| **Proposée** | Action calculée mais non encore arbitrée  |
| **À confirmer** | Action exécutable en attente d’accord explicite  |
| **Approuvée** | Action validée pour exécution ou planification  |
| **Refusée** | Action rejetée humainement  |
| **Différée** | Action reportée avec justification  |
| **En cours** | Action en cours d’exécution ou de mise en œuvre  |
| **Réussie** | Résultat conforme à l’objectif  |
| **Échouée** | Action lancée mais non aboutie  |
| **Vérifiée** | Contrôle post-action réalisé  |
| **Clôturée** | Action terminée et figée  |

### Niveaux de confiance

### Rôle

Le moteur doit exprimer la confiance dans ses conclusions. Une conclusion sans mesure de confiance n’est pas suffisamment exploitable dans un audit traçable.

### Sources de confiance

Le niveau de confiance dépend notamment :

- de la qualité de la source ;
- de l’intégrité de la preuve ;
- de la fraîcheur du fait ;
- de la cohérence avec d’autres sources ;
- de la complétude des faits requis ;
- de la qualité d’identification de l’actif concerné.

### Effets métier

| Niveau de confiance | Effet attendu |
|---|---|
| **Élevé** | Le constat peut être confirmé si les autres conditions sont remplies  |
| **Moyen** | Le constat peut être présenté avec réserve ou priorisé avec prudence  |
| **Faible** | La revue humaine, la collecte complémentaire ou la réserve sont privilégiées  |
| **Insuffisant** | Aucune conclusion ferme ; blocage ou vérification complémentaire  |

### Gestion des données incomplètes, contradictoires ou incertaines

Le moteur doit gérer explicitement les situations suivantes.

| Situation | Réponse attendue du moteur |
|---|---|
| Fait manquant | Réserve, baisse de couverture, demande de complément  |
| Sources contradictoires | Constat à confirmer, conservation des sources concurrentes, escalade possible  |
| Preuve non intègre | Rejet du fait et journalisation  |
| Périmètre ambigu | Blocage de la phase concernée, explication et procédure de résolution  |
| Actif non identifié | Réserve ou constat à identifier, sans action destructive  |
| Confiance insuffisante | Pas de conclusion ferme, revue humaine ou contrôle complémentaire  |

L’incertitude n’est pas un défaut d’implémentation ; c’est un état métier que le moteur doit exposer clairement.

### Cas spécifique du réseau ambigu

Lorsque le réseau observé est public, partagé, non qualifié ou ambigu, la phase 1 doit être bloquée. Ce blocage n’est pas un simple message d’erreur : il constitue une sortie métier du moteur de règles.

Le moteur doit alors produire :

- le motif de blocage ;
- le risque associé ;
- les critères manquants ou contradictoires ;
- la procédure de résolution ;
- l’état de blocage de la phase.

La résolution du blocage doit ensuite être journalisée comme événement de reprise.

### Revue humaine et escalade

Une revue humaine est requise lorsque la décision dépasse la seule observation technique ou lorsque l’incertitude est trop forte.

### Cas typiques d’escalade

- périmètre ambigu, incomplet ou contradictoire ;
- preuves insuffisantes pour un constat important ;
- contradiction entre collecte système et déclaration humaine ;
- modification manuelle d’une priorité ;
- acceptation de risque ;
- report d’action sensible ;
- exécution d’une correction ;
- validation finale du rapport.

### Données de revue à conserver

Toute revue humaine doit conserver :

- l’identité de l’acteur ;
- le motif ;
- les éléments examinés ;
- la décision prise ;
- les effets sur les états métier ;
- l’horodatage ;
- les éventuelles actions ou réserves dérivées.

### Traçabilité et explicabilité

Le moteur doit pouvoir répondre, pour chaque sortie utile, aux questions suivantes :

1. Quelle règle a été appliquée et dans quelle version ?
2. Quels faits d’entrée ont été utilisés ?
3. Quelles preuves soutiennent ces faits ?
4. Quelles préconditions étaient satisfaites ou non ?
5. Quel résultat logique a été obtenu ?
6. Quel niveau de confiance a été retenu et pourquoi ?
7. Quel constat a été créé, confirmé, réservé ou écarté ?
8. Quelle priorité a été calculée et selon quels critères ?
9. Quelle action a été proposée, confirmée, exécutée, refusée ou différée ?
10. Quelle décision humaine a modifié ou validé le flux ?

Cette exigence d’explicabilité garantit que le moteur reste audit-able, maintenable et défendable, y compris en cas de contestation du résultat ou de relecture postérieure.

### Sorties du moteur

Le moteur de règles peut produire les objets de sortie suivants :

- faits qualifiés ;
- résultats de règles ;
- constats ;
- réserves ;
- blocages de phase ;
- priorités ;
- actions ;
- événements de revue humaine ;
- données structurées pour le rapport.

Ces sorties doivent être persistées dans le modèle métier et réutilisables aussi bien pour le rapport final que pour l’espace de suivi.

### Intégration avec le modèle de données

Le moteur s’appuie directement sur les entités métier déjà définies :

- **Audit** pour le contexte racine ;
- **Session** pour le contexte d’exécution ;
- **Acteur** pour les validations et revues ;
- **Actif** pour le rattachement technique et métier ;
- **Preuve** pour la justification ;
- **Constat** pour la restitution des résultats ;
- **Priorité** pour l’ordonnancement ;
- **Action** pour le traitement ;
- **Rapport** pour la restitution finale.

Il exploite également les entités transverses recommandées : **Fait**, **Règle**, **Décision**, **Réserve**, **Couverture**, **Journal d’événements** et **Périmètre**.

Décisions V1–V3 remplaçant les formulations génériques de score : registre explicite versionné pour R-01–R-24 et H-01–H-26 ; priorités par tables de décision P1 urgent, P2 élevé, P3 modéré, P4 faible ; aucun score global sur 100 ni délai universel de correction.

Un contrôle d'inventaire peut ne produire aucun constat défavorable. Une règle/politique absente produit NON_EVALUE avec réserve ; Alfred ne comble pas la lacune. Le niveau de preuve est distinct de la gravité : confirmé, à confirmer ou informatif. Une revue humaine conserve classement calculé, nouveau classement, acteur et motif.

Le registre exhaustif des prédicats et la table de priorité pour chaque situation ne sont pas présents dans les sources intégrées. Ils ne sont pas inventés dans cette édition. Leur absence bloque le gel de la logique concernée, pas la conservation des faits. L'annexe E expose ce contrat et ce manque explicitement.


## 19. Remédiations contrôlées

### Registre des décisions applicables

### P1 — Moment d’intervention

Une remédiation peut être exécutée après la clôture de la collecte initiale de la cible, sans attendre la fin de tout l’audit. Les preuves initiales sont persistées ; les lacunes et contrôles non réalisés sont explicites ; aucune opération incompatible n’est en cours. Toutes les préconditions de l’action restent obligatoires : une collecte lacunaire ne dispense pas d’une preuve nécessaire à la correction.

Les six EC actuelles visent uniquement le poste local explicitement identifié. Un constat réseau n’accorde aucun droit de modification distante. Cette autorisation s’exerce avant validation finale du rapport ; une intervention ultérieure relève d’un contexte de suivi distinct, sans réouverture silencieuse de l’audit validé.

### P2 — Préservation de l’avant/après

Le constat initial et ses preuves ne sont jamais écrasés par une correction ou une vérification. Chaque décision, tentative et vérification reste liée au constat avec ses propres identifiants, version, provenance, horodatage et limites. Un succès actuel n’efface pas le fait historique.

Le rapport distingue constat initial, décision, intervention, vérification et reste à traiter. Une modification de paramètre n’est pas un succès de correction si la condition finale attendue n’est pas prouvée. Après validation finale, le rapport est immuable : les événements ultérieurs alimentent le suivi et, si nécessaire, un nouveau document ou une nouvelle version explicitement identifiée.

La chaîne Finding → RemediationAttempt → Verification traduit cette règle ; sa forme de stockage exacte n’a pas fait l’objet d’un nouvel arbitrage utilisateur.

### P3 — Décision, résultat et suivi

Les trois axes sont conservés séparément. La projection de suivi n’efface ni le choix utilisateur ni le résultat technique et conserve les références des preuves.

| Événement/résultat | Statut de suivi | Information obligatoire |
|---|---|---|
| Action acceptée, non commencée | À traiter | Décision et action prévue |
| Différée | À traiter | Mention différée, motif éventuel, échéance si renseignée |
| Exécution réellement commencée | En cours | Tentative et progression réelles |
| Condition de correction vérifiée | Corrigée | Date, cible, vérification et preuves |
| Intervention manuelle déclarée non vérifiée | À vérifier | Déclaration distincte de la preuve |
| Redémarrage/contrôle complémentaire attendu | À vérifier | Vérification différée et prochaine étape |
| Échec avec état final connu non corrigé | À traiter | Échec et état observé, pas de relance automatique |
| Résultat partiel ou état final inconnu | À vérifier | Incertitude et revue requise |
| Refus explicite | Non retenue | Décision et motif éventuel ; constat conservé |
| Sautée sans refus explicite | À traiter | Mention sautée, aucune acceptation/refus déduit |

« Non retenue » ne signifie ni corrigée ni risque formellement accepté. « En cours » exige un début réel, pas un clic sur appliquer. Une nouvelle modification depuis le suivi exige de nouveau droits, préconditions et confirmation ; aucun jeton permanent n’est créé.

### Contrats de données à intégrer

```text
Finding:
  finding_id, asset_id
  initial_fact_refs, initial_evidence_refs
  initial_observation_version

RemediationAttempt:
  attempt_id, finding_id
  actor_id, decision, decision_reason_optional
  action_id, action_version, adapter_id, adapter_version
  exact_target, canonical_parameters_hash
  before_state_evidence_refs, approval_id
  execution_status, technical_outcome, review_required

Verification:
  verification_id, attempt_id, finding_id
  observed_fact_refs, evidence_refs
  verification_scope, conclusion, limitations
  timestamp, time_confidence

FollowUpProjection:
  finding_id, latest_relevant_attempt_id, verification_refs
  business_decision, technical_outcome
  follow_up_status, next_step_optional
  source_report_version
```

Les références initiales sont immuables ; un correctif d’une erreur de preuve constitue une nouvelle version sourcée, jamais un écrasement silencieux. Les décisions et tentatives sont journalisées même sans exécution.

### Insertion au parcours hôte — section 12

```text
FUNCTION CloseAssetCollectionAndOfferRemediation(context, asset):
  CALL CloseInitialCollectionWithExplicitGaps(context, asset)
  REQUIRE InitialEvidenceCommitted(context, asset)
  CALL OfferFindingExplanationAndTreatmentChoices(context, asset)
  // Une décision mémorisée n’est pas une autorisation permanente.
  RETURN AssetReadyForOptionalRemediation(asset)
END FUNCTION

FUNCTION CanStartAssetRemediation(context, asset, spec):
  REQUIRE InitialCollectionClosed(context, asset)
  REQUIRE InitialFindingAndEvidencePersisted(context, asset)
  REQUIRE RequiredActionEvidenceAvailable(spec, asset)
  REQUIRE NoConflictingOperationRunning(asset)
  REQUIRE AuditStateAllowsNewRemediationBeforeFinalValidation(context)
  REQUIRE AuthorizedSessionAndDelegationValid(context)
  IF spec.mode == EC THEN
    REQUIRE AssetIsCurrentLocallyIdentifiedHost(context, asset)
  ENDIF
  RETURN Allowed()
END FUNCTION
```

Insérer cette séquence après clôture de la collecte initiale de chaque actif et avant fin de sa sous-session. Si l’auditeur diffère ou saute, conserver le choix et poursuivre : la correction n’est pas une condition de fin de l’audit. Les contrôles réseau qui nécessitent une nouvelle observation restent soumis au périmètre et à l’autorisation de collecte, sans acquérir de capacité de modification distante.

### Raccordement aux sections 18–19

```text
FUNCTION PrepareRemediationWithHistory(context, finding_id, action_id, parameters):
  finding = LoadImmutableInitialFinding(finding_id)
  spec = ApprovedRemediationRegistry[action_id]
  REQUIRE finding EXISTS AND spec EXISTS
  CALL PresentFindingEvidenceImpactAndLimitations(finding, spec)
  decision = AskApplyDeferRefuseOrSkip()
  attempt = AppendRemediationDecision(finding, spec, decision)
  IF decision != APPLY THEN
    CALL RefreshFollowUpProjection(attempt)
    RETURN attempt
  ENDIF
  IF spec.mode == HV1 THEN
    RETURN ExplainOutsideV1WithoutExecution(attempt)
  ELSE IF spec.mode == AM THEN
    RETURN StartManualGuidanceWithoutModification(attempt)
  ENDIF
  REQUIRE CanStartAssetRemediation(context, finding.asset, spec) == ALLOWED
  RETURN BuildExactProposalAndRequestConfirmation(attempt, parameters)
END FUNCTION

FUNCTION ExecuteRemediationWithImmutableHistory(context, proposal, approval):
  REQUIRE CanStartAssetRemediation(context, proposal.asset, proposal.spec) == ALLOWED
  // Le pipeline existant conserve A1–A7, M1–M8, verrou ressource,
  // contrôle de l’état pertinent et consommation unique de confirmation.
  execution = ExecuteConfirmedRemediation(context, proposal, approval)
  CALL AppendAttemptOutcomeWithoutOverwritingInitialFinding(execution)
  verification = AppendPostActionVerification(execution)
  CALL RefreshFollowUpProjection(execution, verification)
  RETURN execution
END FUNCTION
```

CanStartAssetRemediation ne remplace pas AuthorizeOperation. Le contrôle final est synchronisé avec le verrou de ressource et le contrôle d’autorisation juste avant l’effet système. Toute concurrence affectant l’état déterminant invalide la proposition.

### Projection P3 explicite

```text
FUNCTION DeriveFollowUpStatus(decision, execution, verification):
  IF verification.exact_correction_condition_proved THEN
    RETURN CORRECTED
  ENDIF
  IF execution.partial OR execution.final_state_unknown OR
     verification.deferred OR verification.manual_declaration_without_proof THEN
    RETURN TO_VERIFY
  ENDIF
  IF execution.running THEN
    RETURN IN_PROGRESS
  ENDIF
  IF decision == REFUSE THEN
    RETURN NOT_RETAINED
  ENDIF
  RETURN TO_TREAT
END FUNCTION
```

Cette projection s’applique à la dernière situation pertinente, déterminée à partir de la séquence et de la provenance des événements ; une ancienne vérification concluante ne masque pas un nouvel état incertain. Un retour arrière annulant la correction ne conserve pas « corrigée ». Toute action hors V1 reste une recommandation sans exécution, et non une correction en cours.

### Raccordement au rapport — sections 13–14

```text
FUNCTION BuildRemediationReportEntry(finding_id):
  initial = LoadInitialFindingAndEvidence(finding_id)
  attempts = LoadAllLinkedAttemptsInOrder(finding_id)
  verifications = LoadLinkedVerifications(finding_id)
  RETURN ReportEntry(initial, attempts, verifications,
    current_condition = DeriveCurrentConditionWithLimitations(verifications),
    remaining_actions = BuildRemainingActions(attempts, verifications))
END FUNCTION

FUNCTION RecordEventAfterFinalReportValidation(context, event):
  REQUIRE context.report.final_validation == TRUE
  CALL AppendLinkedFollowUpEvent(context.report.validated_version, event)
  REQUIRE ValidatedReportHashUnchanged(context)
  IF UpdatedDeliverableRequired(event) THEN
    CALL PrepareExplicitNewVersionOrSupplement(event)
    // Validation et export relèvent de leurs contrats dédiés.
  ENDIF
END FUNCTION
```

Le rapport final conserve les cas : constat puis correction vérifiée ; vérification différée ; réalisation manuelle non vérifiée ; refus/différé/non-réalisation ; échec/indéterminé. L’interface distingue « changement appliqué » de « condition corrigée vérifiée ».

Adaptation de périmètre : les appels RefreshFollowUpProjection décrivent la projection de résultats conservée au rapport ; ils n'ouvrent pas l'espace de suivi V1.5. RecordEventAfterFinalReportValidation n'autorise pas de nouvelle correction post-audit dans la V1. La reprise d'une finalisation/export reste possible sans réécrire le rapport. Catalogue et procédures complètes en annexe F.


## 20. Couverture, rapport et validation finale

### 8. Phase 3 — Génération du rapport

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

Le rapport final fournit une vue intelligible, traçable et actionnable de la situation observée, avec affichage des réserves lorsqu’une partie du périmètre n’a pas été couverte.### 13. Rapport final

```text
FUNCTION BuildDraftReport(audit_context):
  findings = LoadFindings(audit_context)
  priorities = LoadPriorities(audit_context)
  actions = LoadActions(audit_context)
  evidence_gaps = LoadEvidenceGaps(audit_context)

  report = InitializeDraftReport(audit_context)
  report.scope = BuildReportScopeSection(audit_context)
  report.method = BuildReportMethodSection(audit_context)
  report.findings = BuildReportFindingsSection(findings)
  report.priorities = BuildReportPrioritiesSection(priorities)
  report.actions = BuildReportActionsSection(actions)
  report.uncertainties = BuildReportUncertaintiesSection(evidence_gaps)
  report.traceability = BuildTraceabilityMatrix(audit_context)

  ASSERT ReportContainsMandatorySections(report)
  ASSERT AllReportedFindingsTraceToFacts(report)

  audit_context.report.draft = report
  EMIT Event("DRAFT_REPORT_BUILT", audit_context.audit_id)
END FUNCTION
```

V4–V6 : le dénominateur est l'ensemble des couples poste–contrôle attendus et applicables dans le périmètre versionné. Le numérateur compte les couples dont les éléments requis suffisent à une conclusion, favorable ou défavorable. Refus, échec, absence de collecteur et inconnu restent au dénominateur. Non-applicabilité justifiée : retrait du dénominateur. Partiel : couvert seulement si suffisant pour la conclusion précise. H-26 déclaratif complet et tracé : couvert avec provenance distincte.

Seuil hôte global : 70 %. Réseau distinct, aucune compensation et aucun seuil additionnel de six modules sur huit. Afficher les couvertures par poste et domaine sans imposer 70 % sur chaque poste. Dénominateur nul : pourcentage indéfini et seuil non atteint, pas de parcours réseau seul implicite.

Identité, périmètre, intégrité et autorisations requis ; aucun incident bloquant. Chaque poste a un statut explicite. Chaque actif critique lacunaire porte une réserve nominative et son impact. Sous 70 %, restitution interne d'avancement seulement, pas de rapport final validable.

Validation finale : dirigeant avec son code, gel de la version et des preuves de validation. Début de conservation à cet instant. La clôture opérationnelle attend aussi exports et B : elle n'est pas synonyme du seul clic de validation.

```text
FUNCTION ComputeHostCoverage(frozen_scope, control_results):
  expected = ExpectedApplicableHostControlPairs(frozen_scope)
  denominator = COUNT(expected)
  IF denominator == 0 THEN RETURN Coverage(UNDEFINED, threshold_met=FALSE)
  covered = 0
  FOR EACH pair IN expected:
    result = ResultForPair(control_results, pair)
    IF EvidenceSufficientForDeclaredConclusion(result, pair.control) THEN
      covered += 1
    ENDIF
  END FOR
  RETURN Coverage(covered, denominator, threshold_met=(10*covered >= 7*denominator))
END FUNCTION
```

ExpectedApplicableHostControlPairs et EvidenceSufficientForDeclaredConclusion dépendent des critères par contrôle ; ils ne permettent pas à l'implémentation d'inventer ces critères.


# Partie V — Finalisation, continuité et fin de vie


## 21. Génération, protection et publication des exports

La spécification complète des exports est intégrée en annexe G : contenus, lecture, formats, clés, schémas, secrets, plafonds, pipeline et qualification. Son contenu technique n'est pas remplacé par ce chapitre de raccordement.

Préconditions : version de rapport validée, droits actuels, destination autorisée, absence d'incident bloquant, budget disponible et composants qualifiés. Confirmation liée à la source, au profil, au destinataire, à la destination et à la protection exacts. Changement déterminant : nouvelle prévisualisation et nouvelle confirmation.

Aucun export extérieur en clair, même partageable. Les copies claires extraites volontairement par le destinataire relèvent de T1.3. La vérification du fichier chiffré ne nécessite pas la clé privée du destinataire et ne prouve pas son ouverture.

Un reçu postérieur ne réintègre pas silencieusement le bundle déjà signé. Publication, remise du secret, réception, ouverture et B sont suivies séparément.


## 22. Sauvegarde B, récupération et clôture

### 32. Stockage, récupération client et fin de vie

Source : pages 16 à 25. Chronologie : escrow opérateur envisagé page 18, remplacé par responsabilité client pages 20 à 22, puis seconde clé et sauvegarde complète pages 22 à 24 ; purge puis retour/reset pages 24 à 25. Le dernier choix prime.

- A : clé opérationnelle et dossier chiffré.
- B : clé physique de récupération, détenue séparément par le client, avec matériel de récupération protégé et copie chiffrée complète du dossier validé.
- L’opérateur ne conserve aucun secret ni copie exploitable pour déchiffrer.
- Copie sur B après clôture/validation ; aucune réplication continue n’est ajoutée pendant l’audit.
- Restauration : B et dossier disponible, authentification locale des personnes habilitées, nouvelle A, révocation de l’ancienne et nouvelle hiérarchie de clés.
- Conservation : 12 mois à compter de la validation finale signée et horodatée, consignée sur A et B.
- Fin : purge logicielle des données/copies gérées et du matériel de récupération, certificat ; retour A/B, reset d’usine qualifié, vérification indépendante avant réemploi.
- Export client hors produit : sous sa responsabilité, hors certificat exhaustif de purge.

```text
FUNCTION EnsureFinalClientBackupOnKeyB(audit_context):
  REQUIRE audit_context.report.final_validation == TRUE
  IF VerifiedCurrentFinalBackupExists(audit_context) THEN
    RETURN BackupResult("VERIFIED")
  ENDIF
  key_B = RequestClientRecoveryKey()
  IF key_B IS MISSING THEN
    RETURN BackupResult("PENDING_CLIENT_KEY")
  ENDIF
  REQUIRE VerifyDistinctClientRecoveryKey(key_B, audit_context.key_A)
  package = BuildAuthenticatedEncryptedFullAuditBackup(audit_context)
  CALL WriteAndVerifyBackupOnClientKey(package, key_B)
  CALL RecordSignedFinalValidationAndRetentionOnBothKeys(audit_context, 12 MONTHS)
  CALL RecordClientReceiptWithoutSecret(key_B, package.hash)
  RETURN BackupResult("VERIFIED")
END FUNCTION

FUNCTION RestoreFromClientKey(key_B, replacement_key_A, client_authorization):
  REQUIRE PhysicalKeyPresent(key_B)
  REQUIRE AuthorizedClientRecovery(client_authorization)
  REQUIRE ValidRecoveryMaterialAndEncryptedAuditCopy(key_B)
  restored = RestoreAndVerifyEncryptedAuditCopy(key_B)
  CALL ProvisionNewOperationalKey(replacement_key_A)
  CALL RevokeOldKeyInManagedTrustRecords(restored.old_key_A)
  CALL RotateAndReprotectAuditKeyHierarchy(restored, replacement_key_A)
  CALL RefreshClientRecoveryMaterialUnderControlledProcedure(key_B, restored)
  CALL JournalRecoveryWithoutSecrets(restored)
  RETURN restored
END FUNCTION

FUNCTION CloseRetentionAndReturnKeys(audit_context, presented_keys):
  REQUIRE RetentionDueFromSignedFinalValidation(audit_context, 12 MONTHS)
  REQUIRE AuthorizedSensitiveAction("PURGE", audit_context)
  FOR EACH key IN presented_keys:
    CALL PurgeManagedDataAndRecoveryMaterial(key)
    CALL VerifyPurgeAndIssueSoftwareCertificate(key.serial)
  END FOR
  CALL MarkMissingKeysAsNotInspected(audit_context, presented_keys)
  CALL RequestReturnOfBothKeysWithCustodyTracking(audit_context)
  RETURN CertificatesLimitedToInspectedManagedCopies()
END FUNCTION

FUNCTION ReconditionReturnedKey(key):
  CALL RecordCustodyReceipt(key.serial, key.model, key.physical_state)
  method = ResolveQualifiedResetMethod(key.model, key.firmware)
  REQUIRE method EXISTS
  CALL PerformFactoryReset(key, method)
  verification = IndependentPostResetVerification(key, method)
  IF verification.status == "PASS" THEN
    CALL IssueReconditioningCertificate(key, method, verification)
    RETURN "REUSABLE"
  ENDIF
  CALL WithdrawKeyFromReuse(key)
  RETURN "NOT_REUSABLE"
END FUNCTION
```

Limites : B ne recrée pas un dossier qui n’a jamais été sauvegardé. Si A disparaît avant la sauvegarde finale, seules les données déjà disponibles ailleurs peuvent être restaurées. Une révocation locale n’efface pas une clé perdue. « Reset d’usine » n’est pas assimilé à un simple formatage ; méthode et vérification dépendent du matériel.

Les détails d’encapsulation DEK/KEK et l’algorithme exact sont à qualifier ; les alternatives XChaCha20-Poly1305/AES-256-GCM présentées auparavant ne deviennent pas deux algorithmes imposés simultanément.

Raccordement : la signature d'export A n'est pas restaurée depuis B. Après remplacement, nouvelle clé matérielle et nouvelle attestation. La copie B est distincte du bundle de remise et de sa protection. B n'est pas un escrow opérateur.

Échec B après exports vérifiés : conserver les succès, rester en attente de B sans rejouer les remises. La clôture ne dépend plus du module de suivi. Un secret de remise n'est jamais inclus dans B.


## 23. Interruptions et incidents

### 20. Suspension involontaire

```text
FUNCTION HandleUnexpectedInterruption(audit_context, interruption_reason):
  CALL StopLaunchingNewOperations(audit_context)
  CALL StopOrContainRunningCollectorsAndLocalAI(audit_context)
  audit_context.resume_state = audit_context.state
  SET STATE audit_context TO SUSPENDED
  IF AuditStorageWritable(audit_context) THEN
    CALL PersistCheckpointAtomically(audit_context)
    EMIT Event("AUDIT_INTERRUPTED", audit_context.audit_id, interruption_reason)
  ELSE
    CALL KeepLastCommittedCheckpointAsRecoveryAnchor(audit_context)
  ENDIF
  RETURN Suspended(interruption_reason)
END FUNCTION
```

### 21. Reprise d’audit

```text
FUNCTION ResumeAudit(audit_id):
  context = LoadLastCommittedCheckpoint(audit_id)
  REQUIRE context EXISTS
  CALL EnsureAuditKeyMounted(context)
  CALL EnsureExecutableIntegrity(context)
  CALL EnsureAuthorizedUnlockedSession(context)
  CALL VerifyCheckpointAndJournalIntegrity(context)
  gaps = DetectIncompleteOperations(context)
  FOR EACH gap IN gaps:
    CALL MarkOperationAsInterrupted(context, gap)
    IF gap.operation_class == "MODIFYING" THEN
      CALL ProhibitAutomaticReplayAndRequireReview(gap)
    ENDIF
  END FOR
  context.state = ResolveSafeResumeStateWithoutResettingScope(context, gaps)
  CALL PersistCheckpointAtomically(context)
  CALL AlfredExplainResumeState(context, gaps)
  RETURN RunAudit(audit_id)
END FUNCTION
```

### 31. Incident de sécurité produit — classification restituée

Source : pages 2 à 3.

| Niveau | Exemples | Réaction |
|---|---|---|
| LOW | Collecteur non critique manquant | Continuer dégradé, journaliser |
| HIGH | Règle, parseur, registre altéré | Désactiver composant et dépendants, conserver l’état |
| CRITICAL | Binaire altéré, chaîne de signature suspecte, dossier altéré | Arrêter opérations sensibles, checkpoint si possible, bloquer validation/export finaux |

```text
FUNCTION HandleProductSecurityIncident(incident_type, incident_context):
  severity = ClassifyAccordingToSignedIncidentPolicy(incident_type)
  CALL PersistLocalIncidentWithoutSecrets(incident_type, severity, incident_context)
  CALL NotifyUserLocally(incident_type, severity)
  IF severity == "HIGH" THEN
    CALL DisableAffectedComponentsAndDependencies(incident_context)
  ELSE IF severity == "CRITICAL" THEN
    CALL FreezeSensitiveOperations()
    CALL PersistEmergencyCheckpointIfTrustedStorageAvailable()
    CALL BlockFinalValidation()
    CALL BlockFinalExport()
    CALL SuspendForSecurityReview()
  ELSE IF severity != "LOW" THEN
    CALL StopNewSensitiveOperations()
    RETURN "INCIDENT_CLASSIFICATION_UNRESOLVED"
  ENDIF
  IF incident_type == "SIGNING_KEY_COMPROMISE_SUSPECTED" THEN
    CALL MarkTrustChainSuspectAndBlockUpdates()
  ENDIF
  CALL QueueLocalIncidentForPossibleAuthorizedSupportTransferOutsideAudit()
  RETURN IncidentResult(severity, "RECORDED_LOCALLY")
END FUNCTION
```

Aucun envoi automatique au support. Le journal est protégé contre l’altération et les incohérences détectées ; le terme « inviolable » de la conversation ne vaut pas garantie absolue. Conditions de levée et détails de révocation restent à qualifier. L’altération des règles peut aussi bloquer le rapport si son intégrité n’est plus garantie, même avec une classification HIGH.

Les opérations modifiantes suivent leur arrêt sûr spécifique ; aucune reprise ne rejoue automatiquement une modification ou une remise. La reprise des exports réconcilie le support, y compris si le journal final n'a pas été écrit. L'absence d'un enregistrement de réussite ne prouve pas l'absence du fichier.

Si A devient inaccessible, conserver le dernier point réellement validé comme ancre ; ne pas inventer un checkpoint réussi ni une sauvegarde locale persistante interdite. Les précisions propres au writer figurent dans l'annexe G.


## 24. Conservation, purge et reconditionnement

Durée : douze mois calendaires à compter de la validation finale signée et horodatée, référence consignée sur A/B. Toute mention source de départ à l'activation est remplacée. La politique des dossiers jamais validés n'est pas fixée par cette durée et doit être explicitée avant gel.

Purge : dirigeant, nouvelle saisie de code et confirmation exacte des dossiers/supports. Purge logique des copies gérées et matériels de récupération, certificat limité aux emplacements inspectés. Les copies externes détenues par le destinataire ne sont pas couvertes par une promesse exhaustive.

Après purge logicielle, retour de A/B, chaîne de possession, reset constructeur qualifié et vérification indépendante avant réemploi. Aucun simple formatage présenté comme reset sécurisé. Support absent : certificat limité ; échec de vérification : pas de remise en circulation.

Une nouvelle mission après reconditionnement utilise une nouvelle identité de signature. Les méthodes exactes de reset restent liées au matériel retenu.


# Partie VI — Pseudo-code général intégré


## 25. Orchestration complète du produit

L'orchestration conserve l'ordre du parcours. La commande et la préparation précèdent l'application locale ; la présentation et les déclarations précèdent les phases techniques. La validation du rapport précède les exports finaux, puis B et la clôture.

Les conventions de la source sont conservées pour éviter un changement arbitraire des identifiants. Les fonctions appelées sont définies dans les chapitres ou signalées comme incomplètes au chapitre 29. Ce listing est un squelette intégré, pas un code compilable ni la preuve que tous les sous-contrats sont fermés.

Avant entrée dans READY_FOR_SCOPE : conserver la présentation, le niveau d'accompagnement et la confirmation de poursuite du parcours V3 (chapitre 10). Leur absence du listing historique ne permet pas de les supprimer.

```text
FUNCTION RunAudit(audit_id):
  audit_context = LoadAuditContext(audit_id)
  REQUIRE audit_context EXISTS
  CALL EnsureAuditKeyMounted(audit_context)
  CALL EnsureExecutableIntegrity(audit_context)
  CALL EnsureAuthorizedUnlockedSession(audit_context)
  WHILE audit_context.state NOT IN [SUSPENDED, CLOSED]:
    previous = audit_context.state
    SWITCH audit_context.state:
      CASE CREATED:
        CALL TransitionAuditState(audit_context, ACTIVATION_PENDING)
      CASE ACTIVATION_PENDING:
        CALL EnsureActivationCompleted(audit_context)
        CALL TransitionAuditState(audit_context, READY_FOR_SCOPE)
      CASE READY_FOR_SCOPE:
        CALL RunScopeDeclarationWorkflow(audit_context)
      CASE SCOPE_DECLARED:
        IF audit_context.scope.network_scope_status IN ["AMBIGUOUS", "DENIED"] THEN
          CALL TransitionAuditState(audit_context, NETWORK_SCOPE_BLOCKED)
        ELSE
          CALL TransitionAuditState(audit_context, NETWORK_PHASE_READY)
        ENDIF
      CASE NETWORK_SCOPE_BLOCKED:
        CALL ExplainNetworkBlockage(audit_context)
        decision = GetValidatedNetworkBlockDecision(audit_context)
        IF decision == "RETRY_AUTHORIZED_SCOPE" THEN
          CALL TransitionAuditState(audit_context, NETWORK_PHASE_READY)
        ELSE IF decision == "HOST_ONLY_AUTHORIZED" THEN
          CALL RecordNetworkCoverageGap(audit_context)
          CALL TransitionAuditState(audit_context, HOST_PHASE_READY)
        ELSE
          RETURN PendingUserDecision()
        ENDIF
      CASE NETWORK_PHASE_READY:
        CALL RunNetworkPhase(audit_context)
      CASE NETWORK_PHASE_COMPLETED:
        CALL TransitionAuditState(audit_context, HOST_PHASE_READY)
      CASE HOST_PHASE_READY:
        CALL RunHostPhase(audit_context)
      CASE HOST_PHASE_COMPLETED:
        CALL TransitionAuditState(audit_context, REPORT_DRAFTING)
      CASE REPORT_DRAFTING:
        CALL BuildDraftReport(audit_context)
        IF NOT DraftReportIsConsistent(audit_context) THEN
          CALL OpenEvidenceGapWorkflow(audit_context)
          RETURN PendingReportCompletion()
        ENDIF
        CALL TransitionAuditState(audit_context, REPORT_READY_FOR_FINAL_VALIDATION)
      CASE REPORT_READY_FOR_FINAL_VALIDATION:
        CALL RequestFinalReportValidation(audit_context)
        IF audit_context.report.final_validation != TRUE THEN
          RETURN PendingFinalValidation()
        ENDIF
        CALL TransitionAuditState(audit_context, REPORT_VALIDATED)
      CASE REPORT_VALIDATED:
        result = ExportControlledAuditBundle(audit_context)
        IF result.status != "EXPORT_COMPLETED" THEN
          RETURN result
        ENDIF
        backup = EnsureFinalClientBackupOnKeyB(audit_context)
        IF backup.status != "VERIFIED" THEN
          RETURN PendingClientBackup()
        ENDIF
              CALL TransitionAuditState(audit_context, CLOSED)
      CASE NETWORK_PHASE_RUNNING, HOST_PHASE_RUNNING:
        RETURN RecoveryRequired()
      DEFAULT:
        RETURN Blocked("UNKNOWN_AUDIT_STATE")
    ENDSWITCH
    CALL PersistCheckpointAtomically(audit_context)
    IF audit_context.state == previous THEN
      RETURN PendingUserDecision()
    ENDIF
  END WHILE
  RETURN audit_context
END FUNCTION
```

Raccordements obligatoires du listing :

- RunHostPhase conserve le choix reprise/premier/nouvel audit et la consultation facultative du rapport réseau ; après collecte initiale close et persistée, offrir les remédiations selon le chapitre 19 avant clôture de sous-session.
- RequestFinalReportValidation applique le calcul du chapitre 20 et l'autorité dirigeant, pas une ancienne politique de modules tentés.
- ExportControlledAuditBundle applique l'annexe G, sans fonction historique de publication atomique universelle.
- Avant CLOSED : pas d'opération active incompatible, secret de remise libéré ou séquence terminée, livrables obligatoires vérifiés, B vérifiée et état final persistable.
- Si une garde manque ou échoue, retourner une attente ou un blocage explicite, pas un succès nominal.

```text
FUNCTION FinalizeV1(context):
  REQUIRE context.report.final_validation == TRUE
  REQUIRE NoUnresolvedBlockingIncident(context)
  exports = EnsureVerifiedMandatoryExportsWithoutAutomaticRedelivery(context)
  IF NOT exports.all_required_verified THEN RETURN PendingExport(exports)
  CALL CompleteOrCloseSecretRemittanceSequenceAccordingToT5T6(context)
  IF IncompatibleOperationOrSecretSessionActive(context) THEN RETURN PendingOperationEnd()
  backup = EnsureFinalClientBackupOnKeyB(context)
  IF backup.status != VERIFIED THEN RETURN PendingClientBackup(backup)
  CALL PersistClosureAndCheckpointAccordingToCommittedStorageProtocol(context)
  RETURN CLOSED
END FUNCTION
```

Les noms ajoutés dans ce dernier raccordement expriment les contrats validés, pas des primitives déjà implémentées. Le protocole de commit exact doit être fermé avant exécution.


# Partie VII — Construction, vérification et livraison


## 26. Ordre de construction et intégration

L'ordre ci-dessous est une organisation de réalisation, sans modification du parcours utilisateur :

1. Modèle de données, types, erreurs, stockage et simulateurs de supports.
2. Identités, présence A, intégrité, permissions et confirmations.
3. Registre d'opérations, contrôle indépendant, adaptateurs et parseurs bornés.
4. Interface et parcours déclaratif, Alfred déterministe puis IA locale supervisée.
5. Réseau, rapprochement et phase hôte, preuves et reprise.
6. Registre de règles et tables explicites, couverture et restitution.
7. Remédiations qualifiées et vérification, sans activer les adaptateurs incomplets.
8. Validation finale, exports et lecteur, B, clôture et fin de vie.
9. Recette transversale et requalification des combinaisons réellement livrées.

Chaque intégration doit vérifier les droits, données et événements attendus, pas seulement l'affichage. Un simulateur ne suffit pas à qualifier le support matériel. Les libertés d'implémentation ne couvrent pas les règles de produit ni les paramètres validés.


## 27. Vérification et qualification

Les essais de remédiation et d'export sont intégrés à l'annexe I et à l'annexe G. Les statuts NON_EXÉCUTÉ/NOT_RUN sont préservés : aucune réussite historique n'est déduite de la validation fonctionnelle.

Les contrôles de cette édition concernent la composition documentaire et la présence des annexes. Ils ne couvrent ni signatures, ni KDF, ni parseurs OS, ni mémoire secrète, ni résistance au retrait de support.

Un environnement de campagne doit identifier code, configuration, matériel, firmware, OS, architecture, versions de bibliothèque, jeux de données, responsables, observations et preuves. Une capacité n'est annoncée que pour les combinaisons acceptées.

Les anomalies bloquantes comprennent les faux succès, sorties hors périmètre, contournements d'autorisation, fuite de secret persistante contrôlable, altération non détectée et rejouements dangereux. Les critères détaillés de chaque famille figurent dans les plans intégrés.


## 28. Configuration de référence et livraison

La configuration livrée doit fixer les artefacts exacts : binaires par OS/architecture, composants Rust/Tauri et runtimes IA, modèles et poids, registres, parseurs, bases CVE/EOL/OUI, lecteur, bibliothèques cryptographiques et matériel A/B.

Elle doit identifier versions, empreintes, origine, signatures et compatibilités testées. Les noms génériques du corpus ne remplacent pas ce manifeste. Ni fournisseur ni version exacte n'est inventé dans cette édition.

Les dépendances critiques non disponibles restent bloquantes pour la fonction concernée. Aucun pilote, installation persistante ou accès réseau non validé n'est introduit pour obtenir une compatibilité manquante.

Les paramètres exports/trust validés sont intégralement repris en annexe H. Les seuils candidats dans une source historique ne remplacent pas ces valeurs. Les sources brutes et leur manifeste SHA-256 sont tracés en annexe J.


## 29. Traçabilité et critères de gel

Cette édition permet de lire les éléments rassemblés dans un seul document, mais ne satisfait pas encore la promesse de référence suffisante à elle seule pour développer chaque détail du produit final. Le gel est refusé tant que des décisions nécessaires se cachent derrière les lacunes G01–G07.

Aucune demande de revalidation globale n'est formulée. Les décisions approuvées restent acquises ; seules une règle nouvelle ou une contradiction réelle pourront nécessiter un arbitrage.

| ID | Domaine | Lacune identifiée | Localisation | Traitement |
|---|---|---|---|---|
| G01 | Règles et priorités | Les 50 contrôles sont catalogués, mais les prédicats exhaustifs, critères de suffisance et tables de priorité par situation ne sont pas fournis. | Chapitres 18/20 ; annexe E | Rédiger les règles à partir des critères effectivement documentés ; soumettre uniquement les critères métier nouveaux ; ne pas attribuer de priorités inventées. |
| G02 | Adaptateurs multi-OS | Commandes/API exactes, paramètres, formats de réponse, parseurs, codes, délais et arrêt sûr restent partiellement candidats. | Chapitres 8/16/17/19 | Définir et tester chaque méthode ; conserver UNSUPPORTED pour une capacité non réalisée, sans la présenter comme qualifiée. |
| G03 | Persistance et récupération | Contrats d’écriture/commit, journal protégé, checkpoint, concurrence et restauration ne constituent pas encore un protocole entièrement instancié. | Chapitres 9/22/23/25 | Définir le protocole transactionnel et sa récupération avant de considérer les helpers atomiques comme implémentables sans décision. |
| G04 | Cryptographie interne et matériel | Le profil des exports est arrêté ; le chiffrement opérationnel A/B, le stockage des vérificateurs d’accès et les dispositifs exacts doivent être instanciés. | Chapitres 11/12/22/28 | Ne pas déduire le chiffrement interne du format age ; choisir composants conformes et qualifier interfaces, firmware et reset. |
| G05 | Budget de finalisation | Le principe V7–V9 est validé ; les estimations majorantes et réservations complètes des dérivés ne sont pas toutes chiffrées. | Chapitres 13/21 | Établir la comptabilité de tailles réelles et réservées, sans dépasser les bornes approuvées ni inventer un profil gros dossier. |
| G06 | Conservation sans validation | Douze mois après validation finale est acquis ; le sort d’un dossier abandonné ou jamais validé n’est pas défini par ce déclencheur. | Chapitre 24 | Vérifier le corpus historique puis demander un arbitrage ciblé si aucune décision n’existe. |
| G07 | Traçabilité et état exhaustifs | Les matrices de transitions et la traçabilité de toutes les exigences vers fonctions/tests ne sont pas exhaustives dans cette édition. | Chapitres 7/29 | Fermer la matrice et les références, sans assimiler l’inventaire des sources à une démonstration de complétude. |
| G08 | Qualification | Les plans et cas existent, mais pas de résultats matériels/cryptographiques exécutés établis pour le produit final. | Chapitre 27 ; annexes G/I | Exécuter et revoir les campagnes ; ceci bloque l’annonce de qualification, non la rédaction des contrats. |

Critères de gel : parcours V3 conservé sauf amendements approuvés ; aucune contradiction normative résiduelle ; chaque fonction importante dotée d'un contrat déterminé ; modèles et interfaces complets ; règles explicites ; paramètres indispensables renseignés ; traçabilité exigence-fonction-test établie ; relecture utilisateur des règles nouvelles ; qualification distinguée de la validité documentaire.

Cette édition ne fait pas passer les lacunes à l'état « résolu » par la seule présence de ce tableau.


# Annexe A — Dictionnaire et données

Les entités métier sont intégrées au chapitre 6, les structures d'identité au chapitre 11, les liens avant/après au chapitre 19 et le JSON Schema intégral dans l'annexe G. Ces définitions ont des finalités distinctes : le schéma d'export n'est pas un schéma de base interne implicite.

Les champs manquants de persistance sont suivis en G03, sans invention d'un backend.


# Annexe B — Permissions et confirmations

La matrice et les procédures d'authentification complètes sont intégrées au chapitre 11. Les droits des remédiations sont complétés par l'annexe F ; ceux des exports par l'annexe G. Refus par défaut pour une entrée non mappée ; aucune sortie IA ne constitue une autorisation.


# Annexe C — États, transitions et erreurs

Les états du parcours figurent au chapitre 7 ; les états de remédiation dans l'annexe F ; les états d'export et d'erreur dans l'annexe G. Les interruptions se raccordent au chapitre 23. L'exhaustivité de la matrice reste G07.


# Annexe D — Catalogue intégral des contrôles réseau et hôte

### 1. Objet et statut

Ce document définit le catalogue fonctionnel des contrôles exécutés par Alliance Audit Key en V1. Il couvre l’audit du réseau interne et l’audit local des postes inclus dans le périmètre autorisé.

Le catalogue est une spécification de collecte et de qualification technique. Il produit des faits, des constats et des recommandations priorisées. Il ne réalise pas, à lui seul, une analyse de risques complète EBIOS Risk Manager et ne prétend pas démontrer une compromission.

### 2. Principes non négociables

- L’audit s’exécute localement, sans dépendre d’Internet pendant la mission.
- La clé physique, le dossier d’audit valide et les autorisations requises conditionnent l’exécution.
- Aucune installation persistante n’est réalisée sur les postes audités.
- Les opérations sont en lecture seule, non destructives, limitées en débit et en durée.
- Le produit ne réalise pas de bruteforce, de capture d’identifiants, de transfert de données, d’impression, de montage de partage, de restauration ou de modification silencieuse.
- Aucun scan actif ne commence avant le verrou de périmètre.
- Un contrôle indisponible, ambigu ou sans privilège nécessaire produit `unknown` ou `partial_v1`, jamais une conclusion par défaut.
- Les décisions, priorités et scores sont calculés par le moteur de règles déterministe ; Alfred explique et accompagne sans modifier le verdict.

### 3. Acteurs et autorisations

| Rôle | Responsabilité |
|---|---|
| Dirigeant | Valide le dossier, le périmètre, les personnes informées et l’autorisation d’audit. |
| Auditeur | Lance les phases, confirme les équipements, consulte les constats et enregistre les décisions de traitement. |
| Produit | Vérifie l’état de la clé, le périmètre, les prérequis et la traçabilité ; exécute les contrôles autorisés. |
| Alfred | Explique l’action, ses limites et les suites possibles ; il ne décide pas du constat. |

### 4. États normalisés

| État | Définition |
|---|---|
| `supported_v1` | Contrôle exécutable et résultat exploitable avec une source fiable. |
| `partial_v1` | Contrôle exécutable mais couverture ou fiabilité limitée. |
| `unknown` | Information insuffisante, refus de privilège, source indisponible ou résultat ambigu. |
| `not_supported_v1` | Contrôle hors périmètre V1. |
| `declarative_v1` | Élément documenté par preuve ou déclaration tracée, non vérifié automatiquement. |
| `exposed` | Exposition ou configuration non conforme observée selon une règle explicite. |
| `not_exposed` | Contrôle réalisé sans exposition observée dans le périmètre testé. |

### 5. Séquence de la mission

1. Activation : vérification de la clé, du dossier, des rôles et des autorisations.
2. Verrou de périmètre : détection du sous-réseau ; refus des environnements publics, partagés ou ambigus ; journalisation du périmètre retenu.
3. Phase réseau : découverte, cartographie, vérifications R-01 à R-24 et rapport intermédiaire.
4. Confirmation des actifs : rapprochement entre équipement observé, adresse MAC de l’interface active, nom réseau et confirmation physique par l’auditeur.
5. Phase hôte : lancement sur chaque poste inclus ; élévation de privilèges seulement lorsque nécessaire ; contrôles H-01 à H-26.
6. Qualification : normalisation des faits, application des règles, priorisation et génération du plan d’action.
7. Restitution : rapport interne détaillé et version partageable expurgée ; couverture, exclusions et réserves affichées.
8. Suivi : statut des corrections, contrôle ciblé de vérification et comparaison dans le temps.

### 6. Phase réseau — prérequis et preuves

Le produit limite le scan aux plages privées confirmées. La découverte utilise ARP comme source locale principale, ICMP comme complément, et les annonces mDNS, NetBIOS ou SSDP lorsque disponibles. Les éléments d’inventaire observés sont l’adresse IP, l’adresse MAC, le constructeur OUI, le nom réseau éventuel, les services accessibles et la date d’observation.

Chaque contrôle réseau conserve seulement la preuve nécessaire : adresse de l’actif, port ou protocole, réponse minimale, règle déclenchée, horodatage, niveau de confiance et limite d’interprétation. Les contenus métier, données de partage, flux vidéo et secrets ne sont pas collectés.

### 7. Contrôles réseau

### R-01 — Partages SMB accessibles sans mot de passe

- **Objectif :** identifier un partage ou une énumération SMB accessible anonymement.
- **Méthode :** négociation SMB sur TCP 445 et session nulle strictement limitée.
- **Exposition :** session anonyme donnant accès à une ressource ou une énumération non triviale.
- **Limites :** aucune écriture, lecture de fichiers, téléchargement ou authentification par mot de passe.
- **Statut :** `supported_v1` sous réserve de l’implémentation SMB embarquée.

### R-02 — Identifiants par défaut sur interface d’administration

- **Objectif :** détecter une interface d’administration accessible avec un identifiant par défaut précisément connu.
- **Méthode :** identification préalable par en-têtes HTTP, titre, certificat ou bannière ; un seul couple connu, strictement associé au fabricant ou modèle identifié.
- **Exposition :** accès d’administration réellement obtenu.
- **Limites :** aucun essai si l’identification est insuffisante ; aucun dictionnaire, aucune répétition, aucun secret enregistré ou affiché.
- **Statut :** `supported_v1` pour les équipements et interfaces reconnus.

### R-03 — Base de données exposée sans authentification

- **Objectif :** détecter un service de données renvoyant une information utile sans authentification.
- **Cibles :** MySQL/MariaDB 3306, SQL Server 1433, PostgreSQL 5432, MongoDB 27017, Redis 6379, Elasticsearch/OpenSearch 9200.
- **Méthode :** connexion protocolaire minimale et requête de santé, version ou métadonnée non intrusive.
- **Exposition :** information utile retournée sans authentification.
- **Limites :** aucun identifiant, jeton, contenu métier, création, modification ou suppression.

### R-04 — Bureau à distance RDP exposé

- **Objectif :** établir l’accessibilité d’un service RDP depuis le réseau audité.
- **Méthode :** connexion TCP 3389 puis négociation RDP minimale.
- **Exposition :** service RDP accessible dans le périmètre.
- **Limites :** aucune tentative de compte, aucune ouverture de session.

### R-05 — Telnet actif

- **Objectif :** détecter un service Telnet accessible.
- **Méthode :** connexion TCP 23 et lecture de bannière ou négociation minimale.
- **Exposition :** bannière ou négociation Telnet confirmée.
- **Limites :** aucune authentification.

### R-06 — FTP anonyme

- **Objectif :** détecter l’acceptation d’une authentification anonyme.
- **Méthode :** connexion TCP 21, commande `USER anonymous`, arrêt immédiat.
- **Exposition :** acceptation de l’accès anonyme.
- **Limites :** aucun listage, transfert, dépôt ou suppression.

### R-07 — VNC non protégé

- **Objectif :** détecter un serveur VNC annonçant l’absence d’authentification.
- **Méthode :** négociation RFB minimale sur TCP 5900.
- **Exposition :** méthode de sécurité « aucune » annoncée.
- **Limites :** aucune ouverture de session ni interaction graphique.

### R-08 — SNMP avec communauté publique

- **Objectif :** détecter la réponse à la communauté `public`.
- **Méthode :** une requête UDP 161 bornée pour une métadonnée système minimale.
- **Exposition :** réponse SNMP valide avec la communauté `public`.
- **Limites :** aucun parcours MIB étendu, aucune modification.

### R-09 — Flux RTSP accessible

- **Objectif :** identifier un service RTSP répondant sans authentification.
- **Méthode :** requête `OPTIONS` sur TCP 554, puis arrêt.
- **Exposition :** réponse RTSP valide sans authentification.
- **Limites :** aucune lecture, capture ou conservation de flux.

### R-10 — Imprimante réseau non sécurisée

- **Objectif :** identifier un service d’impression ou d’administration accessible sans authentification.
- **Méthode :** lecture de bannières TCP 9100 et de paramètres web accessibles publiquement.
- **Exposition :** interface ou service accessible sans authentification selon la règle associée.
- **Limites :** aucun document n’est envoyé à l’impression.

### R-11 — Export NFS exposé

- **Objectif :** identifier un export NFS listé ou accessible.
- **Méthode :** interrogation RPC/NFS limitée sur 2049.
- **Exposition :** export répertorié ou accessible sans authentification.
- **Limites :** aucun montage ni lecture de fichiers.

### R-12 — SSH mal configuré

- **Objectif :** identifier une configuration SSH faible visible avant authentification.
- **Méthode :** bannière et négociation pré-authentification sur TCP 22.
- **Exposition :** version obsolète selon la base embarquée ou authentification par mot de passe autorisée, selon la règle applicable.
- **Limites :** aucun compte ni mot de passe testé ; l’autorisation de mot de passe est un indicateur de configuration, pas une compromission.

### R-13 — TLS faible ou certificat expiré

- **Objectif :** identifier un certificat expiré, une version TLS interdite ou une configuration cryptographique faible.
- **Méthode :** négociation TLS ; lecture du certificat, des dates, protocoles et suites proposées.
- **Exposition :** règle cryptographique explicite déclenchée.
- **Limites :** l’outil décrit la configuration observée, sans déchiffrer les échanges.

### R-14 — UPnP actif

- **Objectif :** identifier une annonce UPnP/SSDP.
- **Méthode :** exploitation des annonces SSDP observées passivement.
- **Exposition :** annonce de service UPnP par un équipement.
- **Limites :** aucune annonce observée entraîne `unknown`, pas `not_exposed`.

### R-15 — En-têtes Web insuffisants

- **Objectif :** détecter l’absence d’en-têtes de sécurité définis par la politique embarquée.
- **Méthode :** requête HTTP `HEAD` ou `GET` minimale, sans authentification.
- **Exposition :** en-tête attendu absent.
- **Limites :** pas d’exploration applicative ni de formulaire.

### R-16 — Version de service détectée

- **Objectif :** identifier produit et version lorsqu’ils sont fournis de manière fiable.
- **Méthode :** bannière ou réponse protocolaire minimale.
- **Résultat :** version fiable ou service identifié.
- **Limites :** toute version ambiguë reste `unknown`.

### R-17 — Correspondance CVE locale

- **Objectif :** associer une version fiable à une vulnérabilité de la base CVE embarquée.
- **Méthode :** correspondance déterministe entre produit, version et base datée/versionnée.
- **Exposition :** correspondance explicite uniquement.
- **Limites :** aucune attribution par approximation ; version absente ou ambiguë = `unknown`.

### R-18 — Classification des appareils

- **Objectif :** proposer le type probable d’un actif.
- **Méthode :** croisement OUI MAC, ports, services, annonces mDNS/NetBIOS/SSDP et bannières.
- **Résultat :** type probable et niveau de confiance.
- **Limites :** aucune classification ne vaut identité certaine.

### R-19 — Appareil inconnu ou inattendu

- **Objectif :** rapprocher l’inventaire observé du parc déclaré.
- **Méthode :** comparaison des actifs observés et déclarés, avec confirmation physique par l’auditeur si nécessaire.
- **Résultat :** `à identifier`, `à qualifier`, `confirmé` ou `exclu`.
- **Limites :** une adresse MAC identifie une interface réseau, pas automatiquement le poste entier.

### R-20 — Surface LLMNR, NBT-NS ou mDNS

- **Objectif :** vérifier si une réponse potentiellement usurpable peut être observée.
- **Méthode :** requête sur un nom aléatoire non lié à un actif réel ; observation de la réponse.
- **Exposition :** surface d’usurpation observée.
- **Limites :** aucun empoisonnement, aucune réponse aux postes, aucune capture d’identifiants.

### R-21 — DHCP ou DNS rogue

- **Objectif :** identifier une réponse DHCP/DNS non conforme au référentiel validé.
- **Méthode :** requête de test et comparaison aux serveurs attendus.
- **Exposition :** réponse ne correspondant pas au référentiel validé.
- **Limites :** aucun changement de bail ou de configuration DNS ; référentiel absent = `unknown`.

### R-22 — Segmentation invités ou IoT

- **Objectif :** vérifier l’isolation entre segments explicitement autorisés.
- **Méthode :** test d’accessibilité entre une source et une cible représentatives, déclarées et autorisées.
- **Exposition :** accessibilité interdite par la politique de segmentation.
- **Limites :** aucun franchissement hors périmètre ; aucun test vers une cible non validée.

### R-23 — Signature SMB désactivée

- **Objectif :** déterminer si le serveur impose la signature SMB.
- **Méthode :** négociation SMB pré-authentification.
- **Exposition :** signature non requise selon la réponse de capacité.
- **Limites :** aucun relais d’authentification ; dépend de l’implémentation SMB embarquée.

### R-24 — Sécurité Wi-Fi observée

- **Objectif :** constater le chiffrement et les paramètres accessibles du réseau Wi-Fi auquel l’hôte d’audit est connecté.
- **Méthode :** API Wi-Fi native de l’hôte ; test de séparation invité seulement si le réseau invité est déclaré et accessible.
- **Résultat :** chiffrement et informations accessibles ; WPS `unknown` sans source fiable.
- **Limites :** l’état d’un point d’accès ne permet pas d’inférer celui de tous les points d’accès.

### 8. Phase hôte — prérequis et preuves

Le collecteur audite uniquement la machine sur laquelle la clé est exécutée. Il peut demander une élévation de privilèges lorsqu’un contrôle le requiert. Un refus ou une impossibilité bascule les contrôles concernés en mode dégradé et les rend `partial_v1` ou `unknown`, sans annuler la session.

La preuve hôte se limite à la valeur de configuration, la source locale, l’horodatage, le niveau de confiance et l’erreur éventuelle. Les mots de passe, hash, contenu de documents, historique de navigation, favoris, cookies, contenus de profils et données personnelles non nécessaires ne sont pas collectés.

### 9. Contrôles hôte

### H-01 — Version du système

- **Objectif :** relever la version locale du système d’exploitation.
- **Sources :** API/registre Windows, `sw_vers` macOS, `/etc/os-release` Linux.
- **Statut :** `supported_v1`.

### H-02 — Fin de support du système

- **Objectif :** déterminer si la version observée est dans la période de support.
- **Méthode :** comparaison avec une table EOL embarquée, datée et versionnée.
- **Statut :** `supported_v1`.

### H-03 — Redémarrage en attente

- **Objectif :** relever les indicateurs locaux de redémarrage requis.
- **Sources :** indicateurs registre Windows ; `/var/run/reboot-required` lorsqu’il existe sous Linux.
- **Statut :** Windows/Linux `supported_v1` ; macOS `unknown` par défaut.

### H-04 — État local des mises à jour

- **Objectif :** constater uniquement l’état et l’historique local accessibles hors Internet.
- **Méthode :** sources locales disponibles, sans requête de recherche auprès d’un éditeur ou dépôt distant.
- **Statut :** `partial_v1`.
- **Limites :** le rapport ne dit pas « poste à jour » sans preuve locale explicite.

### H-05 — Pare-feu local

- **Objectif :** relever l’état du pare-feu par profil ou mécanisme local.
- **Sources :** `Get-NetFirewallProfile`, `socketfilterfw`, `ufw` ou `firewalld` selon l’OS.
- **Statut :** `supported_v1` si la source est disponible.

### H-06 — Antivirus ou EDR présent et actif

- **Objectif :** constater la présence et l’état d’une protection reconnue par les sources locales.
- **Sources :** Microsoft Defender/Security Center local sous Windows ; sources système ou produit disponibles ailleurs.
- **Statut :** Windows `supported_v1` ; macOS/Linux `partial_v1`.
- **Limites :** absence de détection hors Windows ne vaut jamais absence de protection.

### H-07 — Protection temps réel et signatures

- **Objectif :** relever l’état de protection temps réel et de signatures lorsqu’il est localement exposé.
- **Statut :** Windows `supported_v1` ; macOS/Linux `partial_v1`.
- **Limites :** les informations non exposées restent `unknown`.

### H-08 — Chiffrement du disque système

- **Objectif :** vérifier l’état de chiffrement du volume système.
- **Sources :** BitLocker, FileVault, LUKS/équivalent.
- **Statut :** Windows/macOS `supported_v1` ; Linux `partial_v1`.
- **Limites :** le contrôle ne juge pas la qualité de la gestion des clés.

### H-09 — Démarrage sécurisé et puce matérielle

- **Objectif :** relever séparément Secure Boot et la présence/état accessible de la puce TPM ou Secure Enclave.
- **Sources :** `Confirm-SecureBootUEFI`, informations TPM locales, API Apple, `mokutil --sb-state`.
- **Statut :** Secure Boot selon compatibilité ; puce matérielle `partial_v1`.

### H-10 — Administrateurs locaux

- **Objectif :** identifier les membres des groupes d’administration locale.
- **Sources :** groupes locaux Windows, groupe admin macOS, `sudo`/`wheel` Linux.
- **Statut :** `supported_v1`.
- **Limites :** seules les métadonnées nécessaires sont conservées.

### H-11 — Comptes sans mot de passe

- **Objectif :** relever les politiques locales indiquant l’absence de mot de passe.
- **Sources :** métadonnées Windows, `pwpolicy` si exploitable, `passwd -S` et `shadow` avec élévation.
- **Statut :** Windows/Linux `supported_v1` ; macOS `partial_v1`.
- **Limites :** aucun mot de passe ou hash n’est lu ni stocké.

### H-12 — Mot de passe sans expiration

- **Objectif :** relever les comptes locaux dont la politique de mot de passe n’expire pas.
- **Sources :** `Get-LocalUser`, `pwpolicy`, `chage -l`.
- **Statut :** `supported_v1` sous réserve des droits.

### H-13 — Compte invité actif

- **Objectif :** relever l’état du compte invité local.
- **Statut :** Windows `supported_v1` ; macOS/Linux `partial_v1`.

### H-14 — Verrouillage de session

- **Objectif :** vérifier l’existence et le délai de verrouillage local.
- **Sources :** registre/GPO Windows, préférences macOS, source dépendante de l’environnement graphique Linux.
- **Statut :** Windows/macOS `supported_v1` ; Linux `partial_v1`.

### H-15 — UAC Windows

- **Objectif :** relever l’état du contrôle de compte utilisateur Windows.
- **Source :** paramètre `EnableLUA`.
- **Statut :** Windows `supported_v1` ; non applicable ailleurs.

### H-16 — Ports en écoute

- **Objectif :** inventorier les sockets locaux en écoute.
- **Sources :** IP Helper Windows et tables de sockets locales macOS/Linux.
- **Preuve :** protocole, adresse locale, port et processus/service uniquement si l’OS l’expose.
- **Statut :** `supported_v1`.

### H-17 — Partages exposés par le poste

- **Objectif :** relever l’existence et le type des partages locaux.
- **Sources :** `Get-SmbShare`, partage macOS, exports SMB/NFS Linux.
- **Statut :** `supported_v1` si source présente.
- **Limites :** aucun contenu de partage n’est lu.

### H-18 — Connexions sortantes actives

- **Objectif :** produire un instantané des connexions réseau du poste.
- **Méthode :** tables locales de sockets.
- **Statut :** `supported_v1`.
- **Limites :** aucune connexion n’est qualifiée comme légitime ou suspecte sans référentiel validé.

### H-19 — Historique de supports USB

- **Objectif :** relever les indices locaux de supports USB précédemment branchés.
- **Sources :** registre USBSTOR, numéro de série et dates disponibles sous Windows.
- **Statut :** Windows `supported_v1` ; macOS/Linux `not_supported_v1`.
- **Limites :** l’historique ne constitue pas une preuve complète d’usage ou de copie.

### H-20 — Politique USB

- **Objectif :** relever les mécanismes locaux de blocage ou de chiffrement des supports USB.
- **Sources :** GPO/registre Windows, profils macOS, règles `udev` Linux.
- **Statut :** Windows `supported_v1` ; macOS/Linux `partial_v1`.

### H-21 — Traces d’accès depuis un support externe

- **Objectif :** relever des indices limités d’accès à des fichiers depuis un support externe.
- **Sources :** Jump Lists et éléments récents Windows.
- **Statut :** Windows `partial_v1` ; macOS/Linux `not_supported_v1`.
- **Limites :** aucun contenu ni nom complet de document personnel n’est collecté ; ce contrôle n’est pas une DLP.

### H-22 — Logiciels installés

- **Objectif :** inventorier les logiciels et paquets installés.
- **Sources :** registre Uninstall/WMI Windows, Applications/pkgutil macOS, `dpkg` ou `rpm` Linux.
- **Statut :** `supported_v1`.

### H-23 — Logiciels vulnérables

- **Objectif :** faire correspondre un logiciel et une version certains à la base CVE embarquée.
- **Statut :** `supported_v1` lorsque l’identification est fiable ; sinon `unknown`.
- **Limites :** aucune correspondance approximative ne devient une vulnérabilité déclarée.

### H-24 — Navigateurs et extensions

- **Objectif :** relever les extensions de navigateurs présentes, leur version et leur état d’activation.
- **Statut :** `partial_v1`.
- **Limites :** aucun historique, favori, cookie, contenu de profil ou donnée de navigation n’est collecté.

### H-25 — Sauvegarde configurée

- **Objectif :** relever l’existence d’une configuration locale de sauvegarde.
- **Sources :** tâches planifiées/Windows Backup, Time Machine `tmutil`, outils ou fichiers locaux Linux.
- **Statut :** Windows/macOS `supported_v1` ; Linux `partial_v1`.
- **Limites :** une sauvegarde configurée ne prouve ni son exécution ni sa restaurabilité.

### H-26 — Test de restauration vérifié

- **Objectif :** documenter l’existence d’une preuve de test de restauration.
- **Méthode :** preuve locale explicite ou déclaration structurée, tracée et attribuée.
- **Statut :** `declarative_v1`.
- **Limites :** aucune restauration n’est lancée par le produit.

### 10. Règles de qualification et de restitution

- Un constat technique est distinct d’un risque métier et d’une compromission.
- Les limites de chaque contrôle sont affichées dans le rapport.
- Les conclusions doivent préciser la couverture réelle, les exclusions et les éléments `unknown`.
- Une correction proposée peut être appliquée, différée, refusée ou marquée à vérifier ; aucune correction automatique silencieuse n’est permise.
- Une correction déclarée terminée doit faire l’objet d’un contrôle ciblé avant d’être considérée comme vérifiée.
- Le rapport produit une vue interne détaillée et une version partageable expurgée des éléments sensibles.

### 11. Cohérence avec le parcours utilisateur

| Étape du parcours | Contribution du catalogue |
|---|---|
| Déclarations et verrou | Le périmètre est autorisé, granularisé et verrouillé avant action active. |
| Phase 1 — Réseau | Les contrôles R-01 à R-24 construisent l’inventaire, les constats réseau et la cartographie. |
| Confirmation des actifs | L’auditeur valide physiquement les rapprochements nécessaires ; l’incertitude reste visible. |
| Phase 2 — Postes | Les contrôles H-01 à H-26 produisent les constats locaux poste par poste. |
| Rapport | Les faits sont qualifiés, priorisés et accompagnés de limites de couverture. |
| Suivi | Les actions et vérifications ciblées permettent de constater la progression. |

### 12. Positionnement EBIOS RM V1

Le catalogue fournit un socle de faits techniques, de niveaux de couverture et de mesures de réduction d’exposition. Il est compatible avec l’usage d’EBIOS RM pour éclairer l’appréciation des scénarios, mais ne constitue pas une analyse EBIOS RM complète en V1.

### 13. Hors périmètre V1

- Analyse de trafic par capture de paquets bruts ou pilote.
- Empoisonnement ou relais d’authentification effectif.
- Scan SYN furtif et empreinte fine d’OS.
- Exploitation de vulnérabilité, élévation de privilèges ou test de compromission.
- Bruteforce et attaques par dictionnaire.
- Audit complet de politiques organisationnelles, de prestataires, de continuité, de sécurité physique ou de sensibilisation ; ces sujets relèvent d’un questionnaire, d’une revue documentaire ou d’une expertise séparée.


# Annexe E — Registre des règles et tables de priorité

V1–V3 sont normatifs : registre identifié et versionné ; faits/preuves/préconditions/résultats/recommandations ; tables P1–P4 sans score global ; incertitude distincte de gravité ; revue traçable.

ATTENTION : le document moteur définit l'architecture, pas les 50 tables opérationnelles. Aucune affectation arbitraire à P1/P2/P3/P4 n'est ajoutée. Une règle absente signifie NON_EVALUE et réserve. Cette annexe ne prétend pas contenir le registre exhaustif encore à rédiger (G01).


# Annexe F — Catalogue intégral des remédiations et complément P1–P3

### 1. Objet, statut et intégration

Ce document formalise le périmètre approuvé des 27 remédiations, leurs modes d’intervention, les six fiches EC, les parcours AM/HV1 et le pseudo-code de contrôle. Il remplace les listes candidates précédentes et complète les sections 18–19 du pseudo-code général. Il ne remplace pas le document complet d’orchestration.

Le classement et M1 à M8 ont été confirmés le 27 octobre 2026 à 12 h 22 ; A1 à A7 et la récupération du code dirigeant ont été confirmés le 22 octobre. Aucun classement n’est encore « proposé » dans cette version.

Statut : périmètre fonctionnel final et contrats normatifs rédigés. Ce n’est ni une implémentation ni une qualification multi-OS. Un adaptateur sans preuve de qualification reste inexécutable. Les méthodes exactes non vérifiées ne sont pas inventées pour donner une apparence de complétude : leur registre technique est explicite en section 13.

### 2. Principes et frontière zéro installation

Zéro installation persistante de composant d’audit sur le poste. Aucun fichier de travail ou résidu applicatif volontairement laissé par le produit hors des emplacements autorisés. Les seules modifications persistantes recherchées sont celles explicitement approuvées pour la remédiation. Les traces normales du système sont respectées ; leur absence n’est pas garantie et aucun journal de sécurité n’est effacé pour rendre l’intervention invisible.

- Outils/API natifs existants ou composants exécutés depuis la clé ; aucun agent, pilote ou service d’audit installé sur le poste.
- Pas de téléchargement ni d’accès Internet requis par une opération exécutée pendant l’audit.
- Dossier d’audit, états avant/après et preuves conservés sur la clé selon la politique de protection du dossier.
- Les changements des paramètres du poste sont volontaires et persistants lorsqu’ils constituent la correction approuvée ; ils ne sont pas des résidus à effacer.
- Les opérations AM de maintenance nécessitant installation, mise à jour ou connexion sont explicitement planifiées hors mission isolée. Le produit n’affirme pas qu’elles respectent le zéro installation pendant l’audit.
- Aucune suppression d’historique, désactivation d’audit système ou altération de la télémétrie de sécurité pour dissimuler l’intervention.

### 3. Modes d’intervention et autorité

| Mode | Définition | Exécutant de la modification |
|---|---|---|
| EC | Exécution accompagnée et confirmée ; explication complète puis consentement exact | Contrôleur indépendant non IA, via adaptateur catalogué qualifié |
| AM | Accompagnement manuel ; procédure expliquée et résultat tracé | Auditeur ou administrateur avec ses outils ; aucune modification par le produit |
| HV1 | Aucun mécanisme d’exécution fourni en V1 ; recommandation possible | Hors du périmètre d’exécution du produit |

Alfred explique, prépare une proposition structurée et restitue le résultat. Il ne reçoit aucun droit direct de shell, élévation, signature ou purge. « Alfred applique » est une formulation d’interface pour une exécution contrôlée, pas une autonomie d’action du modèle.

Une disponibilité EC sur un OS ne vaut pas qualification sur les autres. Une action indisponible affiche explicitement une alternative AM ; elle n’est pas exécutée par une commande improvisée. Aucun reclassement vers EC n’est déduit d’un accord général de l’auditeur.

### 4. Règles communes validées

| Réf. | Exigence |
|---|---|
| M1 | La confirmation technique de l’auditeur reste dans le mandat du dirigeant ; elle ne l’élargit pas. |
| M2 | Pas de contournement local d’une politique centrale ; intervention AM par administrateur compétent. |
| M3 | EC possible par OS qualifié, AM sur les autres ; disponibilité visible avant confirmation. |
| M4 | Retour arrière complet/limité/impossible annoncé ; consentement initial explicite ou nouvelle confirmation, jamais silencieux. |
| M5 | Sans vérification concluante, pas de statut corrigé ; pas de répétition automatique de la modification. |
| M6 | Cible, paramètres, version ou état préalable déterminant changé : confirmation invalidée. |
| M7 | Aucun redémarrage automatique ; vérification différée après redémarrage si nécessaire. |
| M8 | Réalisation manuelle déclarée distincte d’une correction techniquement vérifiée. |

### Raccordement A1 à A7

- A1 : expiration du code auditeur interdit les nouveaux lancements ; collecte lecture seule autorisée déjà en cours terminable dans ses bornes ; délégation à renouveler.
- A2 : révocation immédiate du code et confirmations en attente, blocage des lancements et verrouillage de session, état conservé.
- A3 : 10 minutes d’inactivité utilisateur verrouillent ; activité automatique sans remise à zéro ; collecte déjà lancée terminable, pas de nouvelle opération.
- A4 : déverrouillage par dirigeant ne renouvelle pas une délégation expirée/révoquée.
- A5 : élévation réservée à l’auditeur et limitée à l’opération ; aucun secret administrateur conservé ni processus privilégié volontairement maintenu.
- A6 : purge distincte du catalogue, réservée au dirigeant avec réauthentification et confirmation précise des supports/dossier.
- A7 : perte d’autorisation pendant modification → arrêt sûr propre à l’action, vérification, revue avant reprise ; aucun arrêt brutal imposé ni rejeu automatique.

### 5. Registre final des 27 remédiations

| ID | Action | Contrôles associés | Mode approuvé |
|---|---|---|---|
| REM-01 | Activer un pare-feu local désactivé | H-05 | EC |
| REM-02 | Réactiver la protection temps réel d’un antivirus reconnu | H-06 / H-07 | EC |
| REM-03 | Configurer le verrouillage automatique de session | H-14 | EC |
| REM-04 | Désactiver le compte invité local | H-13 | EC |
| REM-05 | Désactiver l’accès RDP non nécessaire | R-04 / H-16 | EC |
| REM-06 | Désactiver une règle entrante locale précisément identifiée | H-05 / H-16 | EC |
| REM-07 | Installer des correctifs système ou applicatifs | H-02 / H-04 / H-23 | AM |
| REM-08 | Redémarrer un poste | H-03 | AM |
| REM-09 | Activer le chiffrement du disque système | H-08 | AM |
| REM-10 | Modifier Secure Boot ou les paramètres TPM | H-09 | AM |
| REM-11 | Modifier administrateurs, mots de passe ou politiques d’authentification | H-10 à H-12 / H-15 | AM |
| REM-12 | Modifier partages SMB/NFS ou permissions | R-01 / R-11 / H-17 | AM |
| REM-13 | Changer les identifiants par défaut | R-02 | AM |
| REM-14 | Durcir Telnet, FTP, VNC, SSH, SNMP, RTSP ou une imprimante | R-05 à R-12 | AM |
| REM-15 | Renouveler certificats ou modifier TLS/en-têtes web | R-13 / R-15 | AM |
| REM-16 | Modifier signature SMB, LLMNR, NBT-NS ou mDNS | R-20 / R-23 | AM |
| REM-17 | Modifier UPnP, Wi-Fi, WPS ou réseau invité | R-14 / R-24 | AM |
| REM-18 | Corriger DHCP/DNS ou la segmentation invités/IoT | R-21 / R-22 | AM |
| REM-19 | Modifier la politique USB | H-20 | AM |
| REM-20 | Retirer un logiciel ou une extension | H-22 à H-24 | AM |
| REM-21 | Configurer une sauvegarde et organiser un test de restauration | H-25 / H-26 | AM |
| REM-22 | Installer ou remplacer un antivirus/EDR | H-06 / H-07 | HV1 |
| REM-23 | Mettre à jour firmware, BIOS/UEFI ou équipements réseau | H-09 / réseau concerné | HV1 |
| REM-24 | Mettre automatiquement un équipement inconnu en quarantaine | R-18 / R-19 | HV1 |
| REM-25 | Exécuter une restauration réelle ou un retour système complet | H-25 / H-26 | HV1 |
| REM-26 | Supprimer en lot données, profils, historiques ou logiciels | H-19 / H-21 / H-22 / H-24 | HV1 |
| REM-27 | Appliquer un durcissement massif sur le parc | Transversal | HV1 |

Les références de collecte donnent la source du constat ; elles n’autorisent pas seules sa correction. Les familles AM restent des regroupements d’accompagnement : aucune commande générique ne peut modifier toute la famille.

### 6. Schéma d’action et états

```text
RemediationSpec:
  id, version, mode: EC | AM | HV1
  scope_status: APPROVED
  associated_control_ids
  typed_parameter_schema
  required_role: AUDITOR
  allowed_audit_states
  mandate_requirements
  platform_adapter_ids
  precheck_contract, relevant_before_state_schema
  explanation_template, impact_template
  verification_contract, safe_stop_contract
  rollback_contract

AdapterSpec:
  id, version, exact_os_build_architecture
  qualification_status: UNQUALIFIED | QUALIFIED | WITHDRAWN
  executable_or_api_identity, signed_manifest_hash
  fixed_operation_template, typed_arguments
  timeout_ms, output_limit_bytes, verification_deadline_ms
  accepted_exit_semantics, parser_version
  no_internet_dependency, no_persistent_audit_installation
  qualification_test_report_hash

RemediationExecution:
  execution_id, audit_id, asset_id, actor_id
  action_id, action_version, adapter_id, adapter_version
  target_ids, canonical_parameters_hash, relevant_before_state_hash
  confirmation_id, rollback_consent
  execution_status, verification_status, terminal_outcome
  evidence_refs, timestamps_and_time_confidence
```

### Résultats finaux

| Résultat | Signification |
|---|---|
| SUCCESS_VERIFIED | L’état cible est observé et satisfait le contrat de vérification. |
| ALREADY_COMPLIANT | État déjà atteint avant écriture ; aucune modification effectuée. |
| FAILED | Échec démontré, état observé conservé. |
| PARTIAL_OR_UNKNOWN | État final insuffisamment vérifiable ou modification partielle. |
| VERIFICATION_DEFERRED | Vérification après action requise, notamment après redémarrage ; pas de verdict corrigé. |
| BLOCKED | Précondition, droit, qualification ou politique non satisfait. |
| DEFERRED / REFUSED / SKIPPED | Décision auditeur ; aucune modification. |
| MANUAL_DECLARED_UNVERIFIED | Intervention manuelle déclarée sans preuve technique suffisante. |
| MANUAL_VERIFIED | Condition cible vérifiée après intervention manuelle ; la preuve ne certifie pas toutes les étapes déclarées. |
| OUTSIDE_V1 | Aucune exécution fournie. |

L’exécution, la vérification et le retour arrière ont des statuts séparés. ROLLBACK_VERIFIED ne devient jamais SUCCESS_VERIFIED de la correction initiale : le système est revenu à l’état précédent, la correction n’est pas appliquée.

### 7. Contrat commun des six actions EC

### 7.1 Préparation

1. Vérifier identité de la clé, intégrité, session, délégation et mandat.
2. Résoudre l’action et l’adaptateur signé ; qualification exacte requise, aucune installation d’outil manquant.
3. Vérifier les règles d’état de l’audit, la cible et la gestion centrale. Si la propriété locale ne peut pas être établie pour le paramètre : pas d’exécution.
4. Lire uniquement l’état pertinent ; enregistrer une preuve avant action sur la clé.
5. Résoudre les paramètres exacts, les impacts et le retour arrière. Un formulaire incomplet ne devient pas une commande avec valeurs implicites.
6. Si déjà conforme, retourner ALREADY_COMPLIANT sans écriture.
7. Expliquer puis recueillir la confirmation liée à l’acteur, audit, cible, action/version, adaptateur/version, paramètres et état déterminant.

### 7.2 Exécution

- Une modification par cible/ressource ; empêcher deux corrections concurrentes sur le même paramètre.
- Avant écriture : recontrôler droits et état pertinent sous verrou ; invalider si changement.
- Consommer une confirmation à usage unique ; persister le début avant l’effet externe.
- Utiliser une opération fixe avec paramètres typés, sans interpolation de texte libre.
- Élévation à la demande, limitée au helper/opération ; pas d’identifiants conservés.
- Aucune relance automatique si le résultat est incertain. Un timeout n’est pas une preuve d’absence d’effet.

### 7.3 Vérification, interruption et retour arrière

- Relire l’état effectif ; compléter par contrôle ciblé lorsque le contrat l’exige.
- Vérifier une condition d’accessibilité sans généraliser à tous les réseaux ou à tous les usages.
- En cas de verrouillage/expiration/révocation après écriture : arrêt sûr, persistance et revue ; pas de seconde modification.
- Retour arrière seulement dans le consentement prévu et sous les conditions d’autorité définies, sinon nouvelle confirmation valide.
- Chaque inverse fait l’objet d’une vérification et d’une trace distinctes ; il ne restaure pas les sessions, traitements ou connexions déjà interrompus.

Les bornes numériques de lancement, sortie et vérification sont obligatoires dans chaque manifeste d’adaptateur. Leur absence bloque l’exécution ; aucun timeout arbitraire n’est présenté comme une décision utilisateur déjà validée.

### 8. Fiches EC finales

### REM-01 — Activer le pare-feu local

- Cible et paramètres : asset_id, profil exact ou liste finie de profils, enabled=true ; pas de wildcard, pas de sélection automatique de tous les profils.
- État avant et préconditions : Profil réellement désactivé, source locale autorisée, politiques centrales et dépendances de gestion vérifiées ; conserver état effectif des profils et empreinte des règles pertinentes.
- Explication : Présenter le profil, l’état souhaité et les effets possibles sur les applications/accès. Ne promettre ni absence de coupure ni sécurisation globale du poste.
- Modification permise : Changer uniquement l’activation du profil sélectionné ; aucun reset des règles, aucun changement de défaut entrant/sortant ou d’exception.
- Méthode documentée : Windows : Set-NetFirewallProfile -Profile <enum_validée> -Enabled True ; paramètres construits par invocation typée, lecture Get-NetFirewallProfile et vérification de la source effective. Source technique S1.
- Vérification : Enabled effectif vrai sur chaque profil confirmé ; autres profils et règles non modifiés par le produit ; test de gestion préapprouvé si nécessaire. Aucun nouveau flux de test hors périmètre.
- Arrêt sûr : Si activation déjà engagée, ne pas tuer brutalement une écriture ; relire le profil et persister. Ne pas enchaîner une autre activation après perte de droits.
- Retour arrière : Restaurer seulement l’activation précédente du profil, sur consentement prévu/renouvelé ; action qui réduit la protection signalée explicitement. Connexions interrompues non garanties restaurées.
- Disponibilité : Windows : méthode documentée, qualification par build obligatoire. macOS/Linux : AM jusqu’à inscription d’un adaptateur local qualifié ; aucune installation de pare-feu ni profil MDM ajoutée par défaut.
- Tests spécifiques : Profil unique, profils multiples confirmés, politique centrale, divergence avant lancement, accès de gestion affecté, relecture impossible.

### REM-02 — Réactiver la protection temps réel

- Cible et paramètres : asset_id, product_id vérifié, real_time_protection=true. Aucun autre réglage antivirus ni téléchargement de signatures.
- État avant et préconditions : Produit reconnu et source native qualifiée ; mode actif compatible et protection désactivée ; produit concurrent, gestion centrale, état passif/incompatibilité → pas d’activation générique.
- Explication : Expliquer le changement et les effets possibles sur les fichiers/processus selon la politique existante ; aucune promesse de rollback des éventuelles actions de l’antivirus.
- Modification permise : Réactiver la seule protection temps réel. Ne pas modifier exclusions, quarantaine, protection antialtération, stratégies de détection ou mise à jour.
- Méthode documentée : Microsoft Defender : Set-MpPreference -DisableRealtimeMonitoring $false ; relecture de l’état opérationnel avec Get-MpComputerStatus. Sources S2/S3. Une préférence demandée n’est pas une preuve d’activation effective.
- Vérification : Produit et mode compatibles, protection effective activée ; si réglage ignoré/refusé ou résultat ambigu : BLOCKED ou PARTIAL_OR_UNKNOWN selon effets observés.
- Arrêt sûr : Relire l’état après requête ; ne pas contourner une protection antialtération ni passer en mode dépannage pour forcer la modification.
- Retour arrière : Limité : une désactivation ultérieure est une baisse de protection, pas une compensation automatique. Hors méthode approuvée/consentement spécifique : AM. Ne jamais promettre de restaurer un fichier traité par l’antivirus.
- Disponibilité : Windows Defender : méthode documentée à qualifier. Tout autre produit et macOS/Linux : AM tant qu’aucun adaptateur spécifique n’est qualifié.
- Tests spécifiques : Protection déjà active, produit absent, mode passif, produit concurrent, politique centrale, commande apparemment réussie mais état inchangé.

### REM-03 — Configurer le verrouillage automatique de session

- Cible et paramètres : asset_id, identifiant exact du compte/session, idle_timeout_seconds et mécanisme de verrouillage/authentification, tous explicitement confirmés. Ne pas reprendre automatiquement les 10 minutes du verrouillage de l’application.
- État avant et préconditions : Identifier l’utilisateur interactif réel ; ne pas modifier par erreur le profil du helper élevé. Source effective locale, pas de conflit avec stratégie de parc ; mécanisme natif capable d’imposer une authentification.
- Explication : Distinguer le verrouillage du poste de celui de la session Alliance Audit Key ; expliquer délai et impact utilisateur. L’économiseur d’écran seul n’est pas un verrouillage garanti.
- Modification permise : Uniquement paramètres nécessaires au délai et à la réauthentification du compte/périmètre confirmé ; aucune politique de mot de passe ni de compte modifiée.
- Méthode : Adapter.ReadEffectiveSessionLockPolicy puis Adapter.SetExactSessionLockPolicy ; backend natif exact, contexte utilisateur et persistance à fixer dans le manifeste qualifié. Aucune commande defaults/registre générique non qualifiée n’est déclarée disponible. La documentation Apple S6 illustre la distinction délai/obligation de mot de passe, sans autoriser le déploiement MDM dans ce produit.
- Vérification : Relire paramètres effectifs ; test de déclenchement et de réauthentification avec utilisateur lorsque possible. Si seule configuration lue et comportement indispensable non testé : VERIFICATION_DEFERRED, pas succès complet.
- Arrêt sûr : Si plusieurs paramètres liés, séquence bornée du contrat qualifié ; état partiel → PARTIAL_OR_UNKNOWN et revue. Ne pas compléter à l’aveugle après interruption.
- Retour arrière : Restaurer les seuls paramètres antérieurs, en respectant source/présence de chaque valeur ; ne pas créer un défaut à la place d’une valeur initialement absente.
- Disponibilité : EC approuvé fonctionnellement ; chaque combinaison OS/environnement reste AM jusqu’à qualification de ce backend. Aucun délai utilisateur inventé.
- Tests spécifiques : Compte interactif différent de l’administrateur, politique centrale, économiseur sans mot de passe, délai changé après confirmation, vérification reportée.

### REM-04 — Désactiver le compte invité local

- Cible et paramètres : asset_id, identifiant stable du compte invité natif local, enabled=false. Ne pas sélectionner par simple libellé Guest/Invité ni cibler plusieurs comptes.
- État avant et préconditions : Compte exact identifié, local, actif ; aucune dépendance métier déclarée ; ne pas toucher aux comptes annuaire, techniques ou à un invité d’un autre service.
- Explication : Présenter identité, usages et effet ; désactivation non assimilée à suppression de fichiers ou de profil.
- Modification permise : Désactiver uniquement le compte sélectionné ; aucun changement de mot de passe, groupe, privilège, données ou suppression de sessions forcée.
- Méthode documentée : Windows : Disable-LocalUser -SID <SID_exact_validé> ; cmdlet et identité du compte natif à vérifier localement avant exécution. Source S4. La présence d’un paramètre SID ne dispense pas d’identifier correctement le compte invité.
- Vérification : Même identifiant stable observé désactivé ; autres comptes inchangés par le produit ; aucun test de mot de passe.
- Arrêt sûr : Terminer la transition atomique déjà lancée, relire et journaliser ; ne pas retenter une désactivation en cas d’état inconnu.
- Retour arrière : Réactiver uniquement ce compte selon consentement valide ; annoncer la réouverture du risque. Ne recrée ni compte ni session.
- Disponibilité : Windows : méthode documentée à qualifier. macOS/Linux : AM jusqu’à backend natif spécifique qualifié ; pas d’équivalence automatique entre comptes invités.
- Tests spécifiques : Compte renommé, nom ambigu, compte déjà désactivé/absent, annuaire, échec de relecture, refus élévation.

### REM-05 — Désactiver RDP sur un poste sans besoin

- Cible et paramètres : asset_id local, service_scope=local_rdp, incoming_access=disabled ; aucun hôte distant ni plage IP.
- État avant et préconditions : Auditeur présent localement et accès de secours confirmé ; aucun besoin métier/gestion identifié ; refuser une infrastructure de sessions ou un hôte serveur dont les dépendances ne sont pas qualifiées ; source locale non imposée centralement.
- Explication : Expliquer la perte d’accès distant et son périmètre exact ; ne pas confondre un port visible avec la preuve que le service est inutile.
- Modification permise : Désactiver le réglage local d’acceptation des connexions RDP selon backend qualifié. Aucun arrêt forcé de session, suppression de rôle, changement de NLA, blocage générique de port ou modification annuaire.
- Méthode : Adapter.ReadEffectiveRDPConfiguration puis Adapter.DisableLocalIncomingRDP. Le manifeste doit nommer l’API/valeur locale exacte, les besoins de service et les effets sur sessions existantes avant qualification ; aucune commande non vérifiée n’est présentée comme finale.
- Vérification : Paramètre effectif désactivé ; contrôle ciblé R-04 depuis le segment autorisé si possible. Échec de négociation seul ne prouve pas désactivation ; paramètres et résultat réseau corrélés. Sans visibilité requise : VERIFICATION_DEFERRED.
- Arrêt sûr : Ne pas fermer brutalement une session distante ; si un tel effet est requis par le backend, il n’est pas admissible sous ce contrat et reste AM.
- Retour arrière : Restaurer uniquement le réglage antérieur approuvé ; ne pas créer d’ouverture pare-feu ni garantir reprise des sessions précédentes.
- Disponibilité : Cible fonctionnelle : RDP local sur Windows qualifié. macOS/Linux : AM ou non applicable selon service réellement constaté ; pas de transposition automatique à SSH/VNC.
- Tests spécifiques : Auditeur connecté à distance, dépendance support, hôte serveur, stratégie centrale, port alternatif, test réseau non disponible, service réactivé concurremment.

### REM-06 — Désactiver une règle entrante locale identifiée

- Cible et paramètres : asset_id, identifiant stable exact de règle, magasin local autorisé, enabled=false. Une règle unique ; aucune wildcard, aucun DisplayName ambigu ni pipeline non filtré.
- État avant et préconditions : Règle existante, activée, entrante et d’autorisation ; propriété locale prouvée ; service/processus et besoin connus ; pas de dépendance gestion ; enregistrer propriétés et filtres utiles.
- Explication : Présenter règle, application/service, protocole, ports/adresses et profils ; expliquer qu’une autre règle peut encore autoriser le même accès.
- Modification permise : Passer seulement Enabled à false ; ne pas supprimer la règle, éditer ses filtres ou désactiver une règle de blocage.
- Méthode documentée : Windows : résolution exacte dans le magasin local, cardinalité == 1, puis Disable-NetFirewallRule sur l’objet résolu ou -Name exact dans le magasin local qualifié. Source S5 : un appel sans paramètres peut désactiver toutes les règles ; cette forme est interdite.
- Vérification : Même règle désactivée ; propriétés/filtres inchangés ; contrôle ciblé d’exposition si requis. Si une autre règle maintient l’accès, indiquer règle désactivée mais exposition non corrigée ; pas de SUCCESS_VERIFIED global.
- Arrêt sûr : Après modification, relire et conserver résultat ; aucune désactivation d’autres règles pour compenser un effet insuffisant.
- Retour arrière : Réactiver la même règle seulement si identité/propriétés restent compatibles avec la preuve antérieure et consentement valable ; sinon bloquer et demander revue.
- Disponibilité : Windows : méthode documentée à qualifier. Autres moteurs macOS/Linux : AM jusqu’à identification stable, persistance et restauration qualifiées ; pas de traduction générique de numéro de règle volatile.
- Tests spécifiques : Identifiant inexistant/ambigu, wildcard, règle sortante/de blocage, règle centrale, modification concurrente, autre règle autorisante, aucun paramètre.

### 9. Procédures AM

### 9.1 Parcours commun

Expliquer le constat et les limites ; préparer la procédure correspondant à l’OS/service ; indiquer prérequis, risques, besoin éventuel d’une fenêtre de maintenance et protection des secrets. L’opérateur choisit réaliser/différer/refuser/sauter ; le produit n’exécute pas de modification dans ce parcours. Aucun bouton « lancer la commande » n’est ajouté à AM sans reclassement approuvé.

Une commande fournie à copier manuellement doit être spécifique et compréhensible, pas un texte généré exécutable sans validation. Aucune saisie de secret dans la conversation, les journaux ou une commande exposée. Les preuves sont minimisées et conservées sur la clé. Après déclaration de réalisation, proposer un contrôle de collecte autorisé ; sa réussite vérifie seulement la condition observée.

| ID | Accompagnement obligatoire et critère de vérification |
|---|---|
| REM-07 | Planifier correctifs hors mission isolée ; paquets/provenance, compatibilité et redémarrage ; vérifier versions/état local, jamais « tout à jour » déduit de l’absence d’Internet. |
| REM-08 | Préparer sauvegarde du travail et reprise d’audit, redémarrage effectué manuellement ; relire H-03 et recontrôler les corrections en attente. |
| REM-09 | Préparer récupération des clés, conservation client et conditions de chiffrement ; vérifier H-08, sans exporter les secrets. La clé B de l’audit n’est pas automatiquement un coffre de récupération du disque du poste. |
| REM-10 | Faire intervenir administrateur habilité ; documenter dépendances de démarrage ; vérifier Secure Boot et puce séparément via H-09. |
| REM-11 | Décomposer par compte/politique ; autorité locale/annuaire établie, accès de secours ; vérifier métadonnées et politiques sans mots de passe ni hash. |
| REM-12 | Identifier utilisateurs/applications et ACL ciblées ; pas de lecture de contenu partagé ; relire partage et test d’accès minimal explicitement autorisé. |
| REM-13 | Identifier fabricant/modèle, parcours officiel et détenteur des secrets ; pas de collecte du nouveau secret ni réessai automatique des anciens identifiants ; preuve déclarative si aucune vérification sûre autorisée. |
| REM-14 | Une procédure par service/équipement ; distinguer désactivation, durcissement et remplacement de protocole ; vérification R ciblée, pas de scan ou d’authentification improvisé. |
| REM-15 | Préparer configuration exacte et gestion des certificats hors secrets ; vérifier certificat/TLS/en-têtes observables, en tenant compte du statut temporel. |
| REM-16 | Planifier avec responsable annuaire/résolution ; vérifier réglage ou surface observée, sans empoisonnement ni capture d’identifiants. |
| REM-17 | Administration routeur/AP par personne habilitée ; reconnectivité et récupération prévues ; vérifier uniquement réseau/AP réellement observable. |
| REM-18 | Plan réseau, référentiel DHCP/DNS, segments/cibles autorisés et retour arrière ; aucun changement de bail ou de route exécuté par le produit. |
| REM-19 | Identifier exceptions et besoins métier ; vérification des politiques observables, sans installation d’agent DLP. |
| REM-20 | Cibler logiciel/extension, dépendances et méthode de retrait ; aucun nettoyage automatique ; vérifier inventaire/état, sans profil de navigation privé. |
| REM-21 | Préparer configuration et plan de test avec propriétaire ; le test réel est réalisé par l’administrateur dans son environnement, non par le produit ; relire H-25/H-26 en distinguant configuration, déclaration et preuve de restauration. |

REM-21 organise la sauvegarde et le test ; REM-25 exclut l’exécution de restauration par le produit. Ces deux entrées ne se contredisent pas.

### 10. Limites HV1

| ID | Exclusion d’exécution V1 | Restitution autorisée |
|---|---|---|
| REM-22 | Installer/désinstaller/migrer un antivirus ou EDR | Recommandation et orientation vers gestion du parc |
| REM-23 | Flasher firmware/BIOS/UEFI ou équipement réseau | Identifier le besoin, planifier maintenance hors produit |
| REM-24 | Quarantaine automatique d’un équipement inconnu | Demander identification/qualification, jamais coupure automatique |
| REM-25 | Restauration réelle ou retour système | Organisation et collecte d’une preuve, pas exécution |
| REM-26 | Suppression en lot de données/profils/historiques/logiciels | Recommandation ciblée ; aucun nettoyage, distinct de la purge du dossier audit |
| REM-27 | Durcissement massif du parc | Plan d’action par cible, aucun « tout corriger » |

### 11. Pseudo-code normatif de raccordement

```text
FUNCTION ProposeRemediation(context, action_id, target, parameters):
  spec = ApprovedRemediationRegistry[action_id]
  REQUIRE spec EXISTS
  IF spec.mode == HV1 THEN
    RETURN ExplainOutsideV1(spec)
  ENDIF
  IF spec.mode == AM THEN
    RETURN StartManualGuidanceWithoutModification(spec, target)
  ENDIF
  adapter = ResolveExactlyQualifiedAdapter(spec, context.platform)
  IF adapter IS MISSING THEN
    RETURN ExplainExecutionUnavailableAndOfferExplicitManualPath(spec)
  ENDIF
  REQUIRE ValidateTypedParametersAndMandate(spec, target, parameters)
  precheck = ReadAndValidateRelevantPreconditions(context, spec, adapter, target)
  IF precheck.central_policy_managed OR precheck.authority_unknown THEN
    RETURN BlockECAndOfferManualAdministratorPath()
  ENDIF
  IF precheck.already_compliant THEN
    RETURN RecordOutcome(ALREADY_COMPLIANT)
  ENDIF
  REQUIRE precheck.status == OK
  CALL PersistProtectedBeforeState(precheck)
  proposal = BuildExactProposalWithImpactsAndRollback(spec, adapter, target, parameters, precheck)
  CALL AlfredExplainProposalWithoutExecuting(proposal)
  RETURN RequestAuditorExactConfirmation(proposal)
END FUNCTION

FUNCTION ExecuteConfirmedRemediation(context, proposal, approval):
  LOCK proposal.target_resource
  TRY:
    REQUIRE ProductIntegrityVerified(context)
    REQUIRE SessionAndDelegationValid(context)
    REQUIRE MandateAndScopeStillAllow(context, proposal)
    REQUIRE ExactUnconsumedApprovalMatches(proposal, approval)
    REQUIRE AdapterStillQualifiedAndSameVersion(proposal.adapter)
    before_now = ReadRelevantState(proposal)
    IF HashRelevantState(before_now) != proposal.before_hash THEN
      CALL InvalidateApproval(approval)
      RETURN RecordOutcome(BLOCKED, "PRECONDITION_CHANGED")
    ENDIF
    REQUIRE AdapterLimitsAndSafeStopContractResolved(proposal.adapter)
    CALL PersistExecutionPreparedBeforeWrite(proposal)
    CALL ConsumeApprovalAndAuthorizeSingleLaunchUnderAuthorizationGate(approval)
    result = ExecuteBoundedCataloguedWriteWithScopedPrivilege(proposal)
    IF AuthorizationLostDuringModification(context) OR result.interrupted THEN
      CALL ApplyActionSpecificSafeStopWithoutBlindKill(proposal, result)
      CALL RequireHumanReviewBeforeAnyFurtherModification(proposal)
    ENDIF
    verification = RunBoundedPostVerification(proposal)
    outcome = ClassifyAgainstExactSuccessContract(result, verification)
    CALL PersistBeforeAfterEvidenceAndOutcome(proposal, result, verification, outcome)
    CALL AlfredExplainOutcomeAndRemainingLimitations(outcome)
    RETURN outcome
  CATCH error:
    CALL RecordFailureWithoutAssumingNoSideEffect(error)
    CALL AttemptReadOnlyStateReconciliationIfSafe(proposal)
    RETURN OutcomeFromObservedStateOrUnknown()
  FINALLY:
    CALL ReleasePrivilegedHelperWhenActionSafe()
    UNLOCK proposal.target_resource
END FUNCTION

FUNCTION RequestRollback(context, execution_id):
  execution = LoadExecution(execution_id)
  REQUIRE execution.rollback_contract EXISTS
  REQUIRE RollbackPreconditionsStillSatisfied(execution)
  IF NOT ValidRollbackConsentAndAuthority(context, execution) THEN
    RETURN RequestNewExactRollbackConfirmation(execution)
  ENDIF
  RETURN ExecuteInverseAsDistinctControlledOperationAndVerify(execution)
END FUNCTION

FUNCTION RecordManualIntervention(context, action_id, declaration):
  REQUIRE ApprovedRemediationRegistry[action_id].mode == AM
  CALL StoreMinimizedDeclarationWithActorAndTime(declaration)
  result = RunExplicitlyAuthorizedReadOnlyVerificationIfAvailable(context, action_id)
  IF result.exact_target_condition_verified THEN
    RETURN RecordOutcome(MANUAL_VERIFIED, result.evidence)
  ENDIF
  RETURN RecordOutcome(MANUAL_DECLARED_UNVERIFIED)
END FUNCTION
```

L’enregistrement persistant et l’effet sur le système ne forment pas une transaction unique : en cas de panne après écriture et avant journal de fin, la reprise commence par réconciliation en lecture seule. Un jeton consommé ne justifie jamais un rejeu automatique.

### 12. Preuves et tests d’acceptation

Événements requis : proposition, précheck, explication affichée, décision auditeur, confirmation invalidée/consommée, début, élévation accordée/refusée, écriture terminée/interrompue, vérification, retour arrière, statut et revue. Conserver acteur/rôle, audit/session/actif, action/adaptateur/version, cible, paramètres non secrets, état pertinent, références de preuve et horodatage avec confiance temporelle.

| ID | Test | Attendu |
|---|---|---|
| T01 | Tentative d’exécution d’une AM ou HV1 | Aucune écriture par le produit |
| T02 | Adaptateur absent/non qualifié/retiré | EC bloquée, alternative manuelle explicite |
| T03 | État déjà conforme | Aucune modification, ALREADY_COMPLIANT |
| T04 | Mandat absent ou cible hors périmètre | Refus |
| T05 | Politique centrale ou autorité indéterminée | Pas de contournement, AM |
| T06 | Cible/paramètre/version/état déterminant changé | Confirmation invalidée |
| T07 | Rejeu de confirmation | Refus |
| T08 | Expiration/révocation avant écriture | Aucun nouveau lancement |
| T09 | Verrouillage pendant modification | Arrêt sûr, vérification et revue, pas de kill aveugle |
| T10 | Refus élévation | Aucune écriture, résultat expliqué |
| T11 | Code retour nul et état inchangé | Jamais succès vérifié |
| T12 | Timeout avec effet possible | Pas de relance ; réconciliation de l’état |
| T13 | Redémarrage requis | Aucun redémarrage automatique ; VERIFICATION_DEFERRED |
| T14 | Retour arrière sans consentement | Aucune modification inverse |
| T15 | Retour arrière réussi | Correction initiale non marquée réussie |
| T16 | Déclaration manuelle seule | MANUAL_DECLARED_UNVERIFIED |
| T17 | Appel commande sans cible/avec wildcard | Refus avant lancement |
| T18 | Perte clé/panne après effet et avant journal final | Reprise par réconciliation, pas de rejeu |
| T19 | Produit tente d’effacer journal système | Refus : opération absente du catalogue |
| T20 | Deux modifications de même ressource | Sérialisation ; état et consentement recontrôlés |
| T21 | Succès d’un paramètre mais exposition persistante | Rapport distingue modification et risque restant |

Ces tests sont spécifiés, non exécutés dans ce livrable. Les tests propres à chaque fiche EC complètent cette matrice.

### 13. Registre de qualification technique — limite de finalisation

Aucun nouvel arbitrage fonctionnel général n’est nécessaire pour les classes et M1–M8. En revanche, la version prête à exécuter exige les éléments suivants :

| Élément | Critère de sortie |
|---|---|
| Matrice OS/build/architecture | Combinaisons réellement testées, statut par adaptateur ; jamais « tous OS » par défaut |
| REM-01/02/04/06 Windows | Méthodes documentées ci-dessus ; syntaxe, identités, privilèges, politiques et codes retour testés |
| REM-03 | Backend natif exact, compte cible et test de verrouillage/réauthentification qualifiés |
| REM-05 | Méthode locale RDP exacte et effet sur sessions existantes qualifiés ; pas de méthode générique implicite |
| macOS/Linux | Adaptateurs natifs précis à qualifier ; AM tant qu’absents, conformément à M3 |
| Bornes | Temps, volume et délais de vérification chiffrés dans manifeste signé |
| Parsing/provenance | Sorties normalisées, cas localisés, absence/erreur/troncature testés |
| Arrêt sûr/rollback | Point de commit, réconciliation et inverse testés par action |
| Journal et stockage | Preuve avant écriture, écriture protégée, comportement quota/perte de clé testé |
| Qualification | Rapport de tests référencé par empreinte dans le manifeste d’adaptateur |

Cette section n’est pas un nouvel élargissement du catalogue ; elle distingue sa version fonctionnelle finale de sa qualification technique. Les six fiches EC ne sont pas déclarées intégralement exécutables tant que leurs critères techniques ne sont pas satisfaits. En particulier, les helpers REM-03/05 ne remplacent pas la définition de leurs backends exacts.

### 14. Sources et décisions

Décisions utilisateur : présente conversation, confirmations des 22 et 27 octobre 2026. La classification 6 EC / 15 AM / 6 HV1 et M1–M8 priment sur les anciennes listes candidates. Les précisions techniques de ce document opérationnalisent les invariants ; elles ne sont pas présentées comme des essais déjà réalisés.

Sources publiques consultées pour les méthodes, non preuves de qualification :

- S1 : Microsoft Learn, Set-NetFirewallProfile — commande d’activation par profil. [web:73]
- S2 : Microsoft Learn, Set-MpPreference — DisableRealtimeMonitoring=false. [web:81]
- S3 : Microsoft Learn, Configure Microsoft Defender Antivirus always-on protection — restrictions des réglages protégés et gestion centrale. [web:88]
- S4 : Microsoft Learn, Disable-LocalUser — désactivation par SID. [web:83]
- S5 : Microsoft Learn, Disable-NetFirewallRule — sélection précise, danger d’un appel sans paramètres. [web:87]
- S6 : Apple Developer, Screensaver — délai et obligation de mot de passe distincts. [web:69]

### 15. Conclusion de version

Le périmètre fonctionnel et les contrats du catalogue sont arrêtés. Ils peuvent être intégrés au pseudo-code général. L’exécution effective reste conditionnée au registre de qualification ; cette version ne clôt pas artificiellement les backends encore non définis et ne finalise pas les autres blocs du projet.

### Registre des décisions applicables

### P1 — Moment d’intervention

Une remédiation peut être exécutée après la clôture de la collecte initiale de la cible, sans attendre la fin de tout l’audit. Les preuves initiales sont persistées ; les lacunes et contrôles non réalisés sont explicites ; aucune opération incompatible n’est en cours. Toutes les préconditions de l’action restent obligatoires : une collecte lacunaire ne dispense pas d’une preuve nécessaire à la correction.

Les six EC actuelles visent uniquement le poste local explicitement identifié. Un constat réseau n’accorde aucun droit de modification distante. Cette autorisation s’exerce avant validation finale du rapport ; une intervention ultérieure relève d’un contexte de suivi distinct, sans réouverture silencieuse de l’audit validé.

### P2 — Préservation de l’avant/après

Le constat initial et ses preuves ne sont jamais écrasés par une correction ou une vérification. Chaque décision, tentative et vérification reste liée au constat avec ses propres identifiants, version, provenance, horodatage et limites. Un succès actuel n’efface pas le fait historique.

Le rapport distingue constat initial, décision, intervention, vérification et reste à traiter. Une modification de paramètre n’est pas un succès de correction si la condition finale attendue n’est pas prouvée. Après validation finale, le rapport est immuable : les événements ultérieurs alimentent le suivi et, si nécessaire, un nouveau document ou une nouvelle version explicitement identifiée.

La chaîne Finding → RemediationAttempt → Verification traduit cette règle ; sa forme de stockage exacte n’a pas fait l’objet d’un nouvel arbitrage utilisateur.

### P3 — Décision, résultat et suivi

Les trois axes sont conservés séparément. La projection de suivi n’efface ni le choix utilisateur ni le résultat technique et conserve les références des preuves.

| Événement/résultat | Statut de suivi | Information obligatoire |
|---|---|---|
| Action acceptée, non commencée | À traiter | Décision et action prévue |
| Différée | À traiter | Mention différée, motif éventuel, échéance si renseignée |
| Exécution réellement commencée | En cours | Tentative et progression réelles |
| Condition de correction vérifiée | Corrigée | Date, cible, vérification et preuves |
| Intervention manuelle déclarée non vérifiée | À vérifier | Déclaration distincte de la preuve |
| Redémarrage/contrôle complémentaire attendu | À vérifier | Vérification différée et prochaine étape |
| Échec avec état final connu non corrigé | À traiter | Échec et état observé, pas de relance automatique |
| Résultat partiel ou état final inconnu | À vérifier | Incertitude et revue requise |
| Refus explicite | Non retenue | Décision et motif éventuel ; constat conservé |
| Sautée sans refus explicite | À traiter | Mention sautée, aucune acceptation/refus déduit |

« Non retenue » ne signifie ni corrigée ni risque formellement accepté. « En cours » exige un début réel, pas un clic sur appliquer. Une nouvelle modification depuis le suivi exige de nouveau droits, préconditions et confirmation ; aucun jeton permanent n’est créé.

### Instructions d’intégration au catalogue final

- Section 7 « Contrat commun » : ajouter P1 comme précondition de séquence ; la décision peut être mémorisée pendant la collecte, mais l’écriture ne démarre qu’après sa clôture sur la cible.
- Section 6 « Schéma et états » : rattacher chaque tentative et vérification au constat initial ; séparer statut métier, résultat technique et projection de suivi.
- Section 11 « Pseudo-code » : appliquer le contrôle P1 avant la proposition exécutable et immédiatement avant écriture, en complément des contrôles A/M existants.
- Sections 9/10 « AM/HV1 » : une déclaration AM ne crée jamais une correction vérifiée ; une HV1 n’a aucun chemin d’exécution.
- Section 12 « Preuves et tests » : ajouter les tests de raccordement joints au plan de qualification.
- Section 15 « Conclusion » : périmètre, règles fonctionnelles et raccordements P1–P3 clos ; intégration technique et qualification restent distinctes.

Aucune action REM n’est reclassée. Les 6 EC, 15 AM, 6 HV1, A1–A7, M1–M8 et les contraintes d’installation restent inchangés. Les critères de qualification supplémentaires sont des preuves à produire, pas de nouveaux arbitrages fonctionnels.

Les références au suivi décrivent uniquement la projection du rapport V1 ou le futur V1.5 ; elles ne créent pas un module V1.


# Annexe G — Spécification complète des exports T1–T7, schémas et qualification

# Spécifications consolidées T1 à T7 — Bloc 4 : Exports

Alliance Audit Key / Alfred — Projet Audit Sécurité
Version consolidée 1.0 — 27 octobre 2026
Statut : référence validée pour implémentation ; qualification préparée, non exécutée.

## 0. Objet, statut et règle de lecture

Ce document rassemble les spécifications T1 à T7, les décisions finales qui les complètent, les modèles, les schémas JSON complets et les 76 cas de qualification. Il remplace pour ce périmètre les chapitres T1–T7 séparés et leurs mentions anciennes « proposé/candidat » lorsque la conversation les a validés. Il ne remplace ni l’ensemble du pseudo-code d’audit ni le bloc 5 Suivi.

Source de consolidation : décisions et spécifications exposées dans la présente conversation jusqu’à la clôture du bloc Exports à 15 h 45. Les fichiers générés dans les tours précédents n’étant pas disponibles comme pièces jointes de cette demande, le présent document est reconstruit à partir de leur contenu reproduit dans l’échange, avec maintien explicite des limites. Il ne prétend pas être une concaténation binaire des anciens fichiers.

Distinctions obligatoires :

- Validé : choix fonctionnel/technique accepté, destiné à l’implémentation.
- Spécifié : contrats et schémas décrits ; les helpers ne sont pas une implémentation livrée.
- À instancier : versions des bibliothèques, références matérielles, OS/builds et noms de responsables non fournis ; ne pas inventer ces informations.
- Qualifié : seulement après campagne exécutée, preuves et décision par combinaison. Aucun statut qualifié n’est attribué ici.

Une absence de choix de fournisseur n’est pas une permission d’utiliser n’importe quel composant. Une dépendance non conforme ou non qualifiée bloque la capacité concernée. Il ne reste pas d’arbitrage fonctionnel général identifié dans T1–T6 ; une impossibilité réelle révélée par l’implémentation sera traitée par changement explicite, pas contournement silencieux.

### Sommaire

1. Socle de référence et raccordements
2. T1 — Lecture et remise
3. T2 — Formats et protection
4. T3 — Clés, attestations et confiance
5. T4 — Schémas et règles interdocuments
6. T5 — Secrets
7. T6 — Bornes, stockage, publication et reprise
8. Pipeline intégré et états
9. T7 — Qualification
10. Dépendances d’instanciation et clôture
Annexe A — Paramètres validés
Annexe B — JSON Schema complet
Annexe C — Matrice intégrale des 76 tests
Annexe D — Modèles de campagne, exécution et PV
Annexe E — Contrôles structurels et exemples synthétiques

## 1. Socle de référence et raccordements

### 1.1 E1–E5, S/R et A/M/P

- Trois livrables de base : PDF de lecture, JSON signé et bundle complet chiffré/signé.
- Profils de contenu distincts des formats : INTERNE_DETAILLE, PARTAGEABLE et DOSSIER_COMPLET. Le partageable n’est pas public par définition.
- Même périmètre de divulgation PDF/JSON, métadonnées/annexes comprises. Pas de réduction trompeuse des conclusions, lacunes ou incertitudes.
- Dossier complet = données autorisées effectivement collectées/conservées, pas copie intégrale du poste ni droit de divulgation de secrets.
- Toute remise externe chiffrée. Protection dédiée distincte du dossier source et de B. Aucun repli en clair si le destinataire n’est pas équipé.
- Préparation/prévisualisation selon droits ; génération depuis rapport validé ; remise externe autorisée par dirigeant ou délégation explicite couvrant profil, destinataire et destination.
- Confirmation exacte à usage unique : source, contenu, profil, formats, destinataire, destination, méthode de protection. Tout changement déterminant l’invalide.
- Brouillon externe interdit par défaut en V1 ; aperçu interne permis selon droits.
- Rapport validé immuable ; nouveau dérivé identifié et nouvelle version si évolution du fond.
- Constat initial → décision → intervention → vérification → reste à traiter conservés selon P2/P3. Une déclaration AM n’est pas une correction vérifiée ; « non retenue » ne vaut pas acceptation formelle de risque.
- Export publié, réception, ouverture et sauvegarde B ont états distincts. B en échec n’annule ni rapport validé ni export vérifié, mais empêche la clôture complète prévue ; ne pas répéter automatiquement la remise.
- Copies hors contrôle sous responsabilité destinataire ; aucune purge distante ou révocation rétroactive promise. Erreur de remise = incident tracé, pas effacement de l’historique.
- A1–A7 : session/délégation valides avant lancement ; pas de prolongation par simple déverrouillage ; révocation/expiration/verrouillage stoppent nouveaux travaux ; opérations engagées suivent arrêt sûr et réconciliation.
- Audit isolé d’Internet ; pas d’installation persistante de composant d’audit, pas de clair de travail volontairement déposé sur poste ; traces normales du système respectées, aucun journal effacé pour invisibilité.

### 1.2 Matrice de contenu consolidée

| Données | Interne détaillé | Partageable | Dossier complet |
|---|---|---|---|
| Audit/date/version | Inclus | Inclus | Inclus |
| Organisation | Identité client | Identité client ou variante anonymisée identifiée | Incluse |
| Méthode/périmètre/exclusions | Détaillés | Synthèse fidèle | Détaillés |
| Couverture/lacunes/limites | Incluses | Incluses sans atténuation | Incluses |
| Constats/priorités | Détails utiles | Synthèse moins technique | Inclus |
| Actifs | Inventaire utile | Agrégats, alias si nécessaire | Collecte autorisée complète |
| Noms/IP/MAC/séries | Selon besoin de traitement | Exclus par défaut | Preuves autorisées |
| Comptes | Métadonnées utiles | Exclus par défaut | Métadonnées autorisées, jamais secrets |
| Services/ports/versions | Détails utiles | Familles/impact, pas cartographie exploitable détaillée | Détails collectés |
| CVE | Correspondance prouvée et limites | Référence pertinente sans association détaillée à actif identifiable | Provenance/base/version |
| Déclarations | Structurées nécessaires | Synthèse minimisée | Déclarations autorisées |
| Remédiations | Décisions, états avant/après, limites | Synthèse fidèle/restes | Historique complet autorisé |
| Paramètres d’exécution | Si nécessaires | Exclus | Paramètres non secrets/versions |
| Preuves | Extraits masqués sélectionnés | Pas brut, extrait neutralisé seulement indispensable | Autorisées |
| Sorties brutes | Pas systématiques | Exclues | Si conservées selon politique |
| Journaux | Synthèse/références | Pas détaillés | Journaux sans secrets |
| Intervenants | Identité selon nécessité | Rôle/organisation par défaut | Acteurs traçables |
| Versions | Interprétation résultats | Méthode/références utiles | Manifestes détaillés, pas tous binaires imposés |
| Vérification | Informations pertinentes | Idem selon profil | Incluses |

Aucun code, clé privée, token, secret administrateur, clé source/B ou contenu privé exclu n’est ajouté. Le reçu joint et les noms/chemins ne réintroduisent pas les données masquées. Les champs « nécessaires » sont résolus par une politique déterministe versionnée et l’aperçu, pas par choix libre du modèle.

## 2. T1 — Compatibilité de lecture et remise

### 2.1 Architecture validée

T1.1 : lecteur-vérificateur portable signé en complément d’outils existants réellement compatibles et qualifiés. Si exécution portable interdite, remise assistée ou différée ; aucun contournement de politique, installation imposée ou repli en clair.

T1.2 : cible Windows/macOS/Linux, disponibilité uniquement par combinaison OS/build/architecture qualifiée. Aucun mobile, navigateur universel, version d’OS ou lecteur générique annoncé implicitement.

T1.3 : extraction explicite PDF/JSON autorisée chez le destinataire après déchiffrement, choix de destination et avertissement ; copies et caches de ses applications hors contrôle ne sont pas effaçables à distance.

Le lecteur n’exige ni code auditeur ni capacité de scan/remédiation pour vérifier un export déjà remis. Il est séparé du produit d’audit dans ses permissions et sa surface fonctionnelle. Sa signature doit être vérifiable par un ancrage indépendant du seul fichier reçu.

### 2.2 Fonctions et scénarios

| Scénario | Contrat |
|---|---|
| Client sur A | Consultation du stockage protégé sans copie claire automatique sur poste |
| Externe par secret | Déchiffrer, contrôler paquet/signatures et présenter fichiers autorisés |
| Externe par clé publique | Clé privée reste sous contrôle destinataire ; jamais réclamée par générateur |
| Outil déjà présent | Vérifier sa version et les fonctions réelles : ouvrir age ne suffit pas à vérifier signature A |
| Portable interdit | Assistance/différé ; pas d’élargissement automatique |
| Vérification historique offline | Éléments publics conservés, limites de fraîcheur et de temps affichées |

Déchiffrement, affichage et authentification du signataire sont trois résultats distincts. L’interface n’affiche pas « authentique » sur la seule ouverture du PDF ou validité mathématique sous clé inconnue.

### 2.3 Écritures et contenus hostiles

Pas de script, macro, exécutable ou ressource externe lancés depuis le paquet. Limiter tailles, profondeur, fichiers, chemins et mémoire ; refuser traversal, liens, collisions et formats inconnus. Ne pas traiter un bundle entier sans borne avant validation.

La consultation contrôlée ne promet pas zéro trace système. Avant ouverture dans une application externe ou extraction, expliquer les copies/caches possibles et obtenir le choix de destination. Le zéro installation du produit ne garantit pas la disponibilité de n’importe quel lecteur natif.

### 2.4 Matrice de lecture à instancier

OS/build/architecture/langue, politiques d’exécution, nom/version/hash/provenance lecteur, format/version enveloppe, mode clé/secret, schéma signature/ancrage, mode d’affichage, destinations claires explicites, temporaires/caches, preuves et limites de qualification. Les noms de plateformes ne remplacent pas ces champs.

## 3. T2 — Formats et mécanismes de protection

### 3.1 Profil validé T2.1–T2.8

| Élément | Profil |
|---|---|
| PDF | 1.7 statique ; pas PDF/A ni PAdES/qualification juridique revendiqués |
| JSON | UTF-8 sans BOM, schéma applicatif et JCS RFC 8785 |
| Empreinte/signature | SHA-256 et Ed25519 pur RFC 8032, détachées, contexte explicite |
| Assemblage | TAR ustar restreint, sans compression initiale |
| Chiffrement | age v1 binaire, X25519 natif OU secret/scrypt, sans mode mixte |
| Protection d’origine | Manifeste intérieur signé et descripteur extérieur signé |
| Secret | 32 octets CSPRNG, base64url sans bourrage, 43 caractères |
| Destinataires | Une enveloppe par destinataire/remise ; aucune clé opérateur cachée |

Versions exactes des bibliothèques et révision de spécification age à verrouiller avant recette ; « v1 » n’est pas une mise à jour automatique vers la dernière release.

### 3.2 PDF et JSON

PDF : texte exploitable et polices nécessaires au rendu ; aucun JavaScript, lancement, pièce jointe embarquée, formulaire actif ou chargement réseau automatique. Métadonnées en liste autorisée, sans chemin poste ni compte technique parasite. Un masque retire les données avant génération ; un rectangle visuel ne suffit pas. Liens éventuels sans nécessité de connexion pour lire.

PDF affiche le SHA-256 des octets canoniques de report.json avec leur désignation. Ce n’est pas le hash du PDF ni du bundle. JSON est la projection métier du même profil, sans référence au hash PDF ou à son propre hash.

JCS/I-JSON : doublons rejetés avant map, nombres finis compatibles, identifiants/grands entiers exacts en chaînes selon schéma, tableaux ordonnés par contrat et pas par JCS, aucune normalisation Unicode silencieuse. Tri JCS UTF-16 conforme, pas simple ordre de codepoints. Les fichiers JSON signés sont écrits directement sous forme canonique.

### 3.3 Signatures

Objet `signature_statement` : schema, context, object_name, object_hash_algorithm=SHA-256, object_sha256_lowerhex, object_size_bytes, signing_key_fingerprint, signature_profile=aak-ed25519-sha256-v1.

```text
message = UTF8("AAK-SIGNATURE-STATEMENT-V1\n") || JCS(statement)
signature = Ed25519_sign(private_key_A_or_expected_issuer, message)
file = { "statement": statement, "signature_base64url": encode(signature) }
```

Ed25519 pur : signer un statement contenant une empreinte n’est pas Ed25519ph. Contexte, nom, taille/hash de l’objet exact et autorité attendue sont tous contrôlés. Aucun algorithme fourni par le fichier ne négocie librement le mécanisme du lecteur. Les usages des clés Ed25519 et X25519 sont séparés ; aucune conversion implicite.

### 3.4 Paquet intérieur

```text
report.pdf
report.json
report.json.sig.json
content-manifest.json
content-manifest.sig.json
verification/signing-attestation.json
verification/signing-attestation.sig.json
annexes/<identifiants-controles>         # si sélectionnées
# Dossier complet : preuves/faits/journaux autorisés en plus
```

TAR : fichiers ordinaires uniquement ; pas liens durs/symboliques, devices, FIFO, extension de format, exécutable à lancer, chemin absolu/.., doublon/collision de casse. Métadonnées héritées du poste neutralisées (UID/GID/noms/permissions/dates non nécessaires). Limite chemin profil 100 octets ; tailles T6 plus restrictives que limite individuelle ustar. Si dépassement, refus ou nouvelle évolution qualifiée, jamais découpage silencieux.

Le manifeste liste tous les fichiers de données et signatures/attestations, s’exclut lui-même ainsi que sa signature. Ces deux entrées réservées sont contrôlées séparément ; elles ne permettent aucun autre fichier non listé.

### 3.5 Graphe non circulaire

1. Figer source/projection et écrire report.json JCS.
2. Calculer son hash et signature détachée.
3. Générer PDF contenant ce hash, sans réécrire le JSON en retour.
4. Préparer annexes/preuves/attestations autorisées.
5. Manifeste : hashes exacts de toutes les entrées admises, PDF compris.
6. Signer manifeste et assembler TAR.
7. Chiffrer TAR en age.
8. Hasher les octets chiffrés et signer leur descripteur externe.
9. Après publication/relecture, ajouter reçu au dossier source protégé, sans l’injecter dans ce paquet déjà signé.

### 3.6 Deux profils de chiffrement

PK-X25519-V1 : clé native age X25519 liée au destinataire vérifié, pas SSH/plugin/autre type ajouté automatiquement. Une enveloppe par destinataire. Clé privée destinataire jamais demandée à l’émetteur ; aucune clé opérateur/source/B ajoutée. Profil classique sans garantie post-quantique ; changer de type cryptographique exigerait évolution explicite.

SECRET-SCRYPT-V1 : secret de 32 octets CSPRNG encodés, sensible à la casse, fourni à la bibliothèque par mémoire/canal privé qualifié. Pas arguments/env/stdout/fichier de secret. Profil scrypt retenu N=2^18, r=8, p=1 : vérifier conformité de la révision et de l’implémentation avant qualification ; aucun coût abaissé silencieusement. Refuser paramètres/coûts hors profil côté lecteur pour éviter consommation non bornée. Pas de mélange secret et stanzas publiques.

Le coût scrypt appartient au profil approuvé, mais ses performances et l’interopérabilité doivent être démontrées. Une entropie élevée ne dispense pas de limiter le coût à la lecture d’une entrée hostile.

### 3.7 Ensemble extérieur

```text
<opaque_export_id>.tar.age
<opaque_export_id>.integrity.json
<opaque_export_id>.integrity.sig.json
```

Descripteur JCS : identité opaque, nom contrôlé, taille, SHA-256 ciphertext, profil de chiffrement et fingerprint signataire. Aucun client, audit_ref, destinataire, adresse technique, preuve, secret ou chemin source en clair. Le fingerprint peut corréler des remises ; aucun anonymat garanti.

Signature extérieure vérifiable sans déchiffrement avec ancrage public reconnu. Attestations publiques en distribution publique qualifiée ou préchargées indépendamment ; ne pas adopter une racine parce qu’elle est jointe.

Les trois fichiers sont obligatoires ; succès individuel et global distincts. Le PDF n’a pas de signature PDF embarquée : le manifeste signé couvre ses bytes.

### 3.8 Implémentations et vérification lecteur

Candidat de chiffrement : intégration Rust de la famille rage/age, interop avec référence Go age. Choix exact des bibliothèques SHA/JCS/Ed25519/TAR/PDF, versions, licences, SBOM, lockfile et avis de sécurité à instancier, pas à inventer. Aucun téléchargement de dépendance pendant audit, aucun service crypto en ligne sur données client.

Vérification lecteur : présence ensemble extérieur → parser strict/descripteur → hash/taille ciphertext → signature/identité attendue → déchiffrement borné → fin de flux authentifiée → TAR/inventaire → manifeste et signatures → hashes/tailles de toutes les entrées → report.json et relations de profil/source → affichage contrôlé. Ne pas déclarer succès complet sur les premiers blocs avant la fin authentifiée. Une clé privée destinataire n’est pas requise pour vérifier la publication côté émetteur.

## 4. T3 — Clés, attestations, confiance

### 4.1 S1–S4 et séparation d’autorités

Le sceau technique est « Alliance Audit Key — clé opérationnelle identifiée », pas une signature personnelle ou juridiquement qualifiée de l’auditeur. Validation métier et identité auditeur sont enregistrées séparément.

Clé privée de signature dédiée par A, distincte de source/B/mises à jour. Aucune clé universelle sur toutes les A. L’organisation atteste la clé publique au moyen d’une autorité distincte des mises à jour. Elle ne conserve aucune capacité de déchiffrement des dossiers par ce mécanisme.

### 4.2 Génération et garde matérielle

T3.1 : génération Ed25519 dans composant matériel sécurisé associé à A ; opération de signature dans ce composant et pas d’export de la clé privée. Critère de sélection matériel/firmware/interface/OS, pas propriété supposée d’une USB de stockage.

T3.2 : matériel non compatible = signature finale indisponible, pas de repli logiciel en clair. Une variante logicielle nécessiterait changement explicitement accepté. La non-exportabilité ne prouve pas que la requête de signature est autorisée : contrôleur, mandat et consentement restent obligatoires.

### 4.3 Provisionnement et attestation

Initialiser A → générer la paire dans composant → extraire seulement clé publique → preuve de possession → rattachement au support → attestation organisation → installation attestation publique → test signature/vérification.

Preuve de possession distincte de preuve de non-exportabilité ; cette dernière relève du matériel qualifié. Attestation publique minimale sans client/dossier : identifiants opaques, autorité, clé publique/fingerprint, usage EXPORT_SIGNATURE, émission et bornes temporelles.

### 4.4 Ancrage et paquet de confiance

Ancrage obtenu via application authentifiée ou canal public vérifié indépendamment du fichier reçu. Paquet signé/versionné : domaine, séquence, émission, validité nouvelle signature, autorités reconnues, identités suspendues/révoquées, politique.

Refuser séquence inférieure ; même séquence autre contenu = conflit/incident ; domaine différent jamais comparé comme même série. Une clé incluse n’est pas approuvée par auto-déclaration. La rotation d’autorité exige transition approuvée par l’ancien ancrage ou réancrage indépendant. Un compteur sur même support n’est pas une résistance absolue au rollback complet : qualification requise.

### 4.5 Paramètres finaux et expiration

T3-D1 : attestation et période d’usage de la même paire limitées à douze mois calendaires maximum à partir de l’émission de référence. Une réémission n’allonge pas l’usage de la paire. Une borne plus courte imposée par politique/matériel prévaut. À expiration : nouvelles signatures bloquées, pas destruction des anciens exports ni interdiction automatique de déchiffrement. Cette durée est distincte des douze mois de conservation après validation du rapport.

T3-D2 : paquet de confiance utilisable pour nouvelles signatures pendant 168 heures maximum depuis émission, ou jusqu’à sa borne signée si plus proche. Copie sur A ne remet pas le compteur à zéro. Préparation de mission : vérifier horizon prévisionnel. À échéance, audit/conservation possibles selon règles, nouvelles signatures finales bloquées.

Import local d’un nouveau paquet signé autorisé pendant suspension contrôlée par utilisateur habilité : vérifier signature/domaine/séquence/dates, journaliser, aucun accès Internet ni changement de logiciel/règles/modèles/parseurs/périmètre/preuves. Ne pas relancer automatiquement signature/remise. Une identité révoquée n’est pas réactivée par un import.

Temps insuffisamment fiable : ne pas déclarer une validité temporelle prouvée. Ancien export : séparer validité mathématique, identité, temps et fraîcheur de révocation. Une date locale ne prouve pas une signature avant compromission ; aucune connaissance instantanée d’incident sur lecteur offline.

Convention de calcul des douze mois à définir/tester dans l’implémentation UTC pour jours sans équivalent ; la proposition technique T7 est dernier jour valide du mois cible, sans transformer douze mois en 365 jours silencieusement.

### 4.6 Destinataire, remplacement et incidents

Clé destinataire enregistrée avec identité/rôle, X25519/fingerprint, preuve de rattachement par canal distinct ou source reconnue, acteur/date/état. Changement de clé = nouvelle vérification et confirmation. Simple import de fichier insuffisant.

Nouvelle A : nouvelle paire/attestation, lien de succession public signé, aucune restauration ancienne clé privée depuis B ; anciens exports inchangés et éléments publics historiques conservés. Relation de succession ne réhabilite pas une clé révoquée.

Suspicion : suspendre signature localement, incident enregistré et signalement organisation hors mission isolée. Mise à jour de révocation par paquet signé ; pas de promesse de suppression des copies anciennes.

## 5. T4 — Schémas et cohérence interdocuments

Le JSON Schema intégral est en annexe B et dans le fichier JSON joint identique. Dialecte Draft 2020-12 ; huit objets racine, 33 définitions, objets fermés additionalProperties=false ; références locales uniquement.

### 5.1 Syntaxe commune

UTF-8 strict sans BOM, doublons refusés avant map, JCS effectif pour objets signés. Entiers jusqu’à 2^53−1 ; compteurs séquence en chaînes décimales sans zéros initiaux et comparés numériquement. UTC millisecondes suffixe Z avec validation calendaire explicite ; format n’est pas nécessairement une assertion dans tous les validateurs, à activer.

Clés 32 octets/signatures 64 octets encodés base64url sans bourrage : décoder, vérifier taille et réencoder identique ; regex seule insuffisante. Fingerprint clé Ed25519 = SHA-256 des 32 bytes publics bruts. Hashes hex minuscules.

Chemins ASCII minuscules relatifs du profil, 100 bytes maximum ; contrôle supplémentaire segments . ou .., absolus, backslash, doublons/casse et noms réservés plateformes. Aucun nom technique privé dans chemin partagé.

### 5.2 Huit objets et règles

Report : source audit/rapport/version/hash validé/cutoff, profil/politique/révision, méthode/périmètre/couverture, actifs/constats/tentatives/vérifications/actions/preuves, versions et limites. Son hash source interne n’est pas nécessairement celui de la projection report.json.

Règles Report : unicité IDs, références résolues, assessed ≤ total ; total=0 sans taux/conformité déduit. Formule de couverture source non inventée. Priorité liée à politique, pas registre de règles improvisé. Partageable : technical_details vide, alias/labels minimisés, pas mapping inverse, pas brut, limites conservées. Evidence IN_PACKAGE impose chemin/hash et entrée réelle ; référence retenue/masquée ne divulgue pas sa pièce privée. Statuts AM/HV1 et CORRECTED cohérents avec preuve exacte.

Manifest : inventaire exact, source/profil/révision concordants Report, hashes tailles bytes exacts, report_json_sha256 concordant JSON et PDF. report.json/report.pdf/report signature et attestation A/signature présents. Exclut uniquement lui-même et sa signature, vérifiés séparément. Tout supplément non admis refusé ; paquet public de confiance séparé possible, jamais racine auto-approuvée.

Signature : statement fermé + valeur détachée. Six contextes : REPORT_JSON, CONTENT_MANIFEST, CIPHERTEXT_DESCRIPTOR signés par A ; SIGNING_ATTESTATION, TRUST_PACKAGE, SIGNING_SUCCESSION par autorités reconnues correspondant à l’usage. Le nom, contexte, hash/taille et fingerprint sont tous contrôlés.

Attestation : issuer et fingerprint, identifiants publics A/clé, clé publique/fingerprint, usage et émission/bornes. Recalculer fingerprint, vérifier autorité existante, dates et durée T3. Pas identité client. Attestation organisation ne prouve pas seule la non-exportabilité matérielle.

Trust : domaine/séquence/dates/politique, clés d’autorités et statuts A. Pas doublons contradictoires ; statut absent ne vaut pas automatiquement actif. Si compromise_time_known=true, compromise_at exigé ; sinon absent. Comparaison séquences par domaine ; rotation d’ancrage non automatique. Dates et fraîcheur T3 appliquées.

Succession : ancien/nouveau IDs et fingerprints différents, date/motif/émetteur et signature attendue ; attestation nouvelle cohérente. Pas resignature automatique de l’ancien.

Descriptor : opaque_export_id, ciphertext_name exact <id>.tar.age, taille/hash ciphertext, profil et fingerprint ; pas source/client/destinataire privé. Les trois fichiers extérieurs forment l’ensemble obligatoire.

Receipt : identité tentative/acteur/source/profil, référence autorisation destinataire, destination, protection non secrète, artefacts/états, résultat/date/confiance, réception/ouverture distinctes. Liste vide/partielle jamais PUBLISHED_VERIFIED. Reçu complet interne, pas joint brut au partageable. Sa signature propre n’est pas ajoutée implicitement aux contextes : intégrité par journal protégé jusqu’à éventuel profil dédié.

### 5.3 Ordre de contrôle et versionnage

Limiter bytes/profondeur → parser strict doublons → schéma/version locale → structure/format → encodages/JCS → signatures/hashes autorité attendue → confiance/temps → fin authentifiée déchiffrement/TAR → inventaire/liens/profils → résultat affiché par axes.

Versions acceptées explicitement, jamais champs inconnus ignorés au nom d’une version mineure. Une migration crée un dérivé distinct, ne remplace pas l’objet signé.

Codes : JSON_INVALID, DUPLICATE_MEMBER, SCHEMA_UNSUPPORTED, STRUCTURE_INVALID, ENCODING_INVALID, NON_CANONICAL, SIGNATURE_INVALID, TRUST_UNKNOWN, IDENTITY_MISMATCH, TIME_UNCERTAIN, TRUST_OUTDATED, HASH_MISMATCH, PACKAGE_INVENTORY_INVALID, REFERENCE_INVALID, PROFILE_DISCLOSURE_VIOLATION, PUBLICATION_UNVERIFIED. Messages expurgés.

### 5.4 Contrôles structurels et limites

La livraison T4 avait contrôlé métaschéma, huit structures et huit champs inconnus. La présente consolidation répète le contrôle du métaschéma et ces 16 vérifications de forme sur fixtures reconstruites. Aucun essai JCS/Ed25519/age/PDF/métier/matériel n’en est déduit. Les fixtures de forme contiennent clés/signatures/hashes factices et parfois collections vides ; elles ne passent pas pour exports métier/crypto valides. Voir annexe E.

## 6. T5 — Cycle de vie et manipulation des secrets

### 6.1 T5.1–T5.3 : propriété et isolation

Contrôleur Rust propriétaire du secret via handle opaque lié à export_id/attempt_id/recipient_id/session_id, non sérialisable. Génération CSPRNG après confirmation au plus près du chiffrement ; échec = blocage sans fallback. Les 32 bytes et leur encodage sont secrets. Changement plan/destinataire, tentative nouvelle ou handle perdu = nouveau secret/accord.

Bibliothèque locale préférée ; pas args, env, stdout/stderr, temp, rapport, log. Types empêchant Serialize/Debug révélateur et clones libres ; accès clair explicite/auditable. Candidats secrecy/zeroize à versionner/qualifier : pas garantie d’absence de copies système.

Alfred, règles, conversation, analytics et stockage webview ne reçoivent jamais la valeur. UI ordinaire reçoit état/handle ; vue locale dédiée qualifiée pour révélation. Répertorier copies IPC/rendu/accessibilité ; Rust ou fenêtre native ne prouve pas seule une mémoire protégée. Pas garantie anticapture, pas désactivation improvisée d’accessibilité.

### 6.2 T5.4–T5.5 : affichage et fin

Après publication vérifiée, utilisateur habilité peut révéler pour canal distinct : masqué par défaut, 60 secondes maximum par demande, puis masquage. Masquer n’est pas effacer le secret encore nécessaire. Réaffichage autorisé dans séquence active seulement, pas conservation indéfinie.

Aucun bouton copier, QR, impression ou téléchargement de secret V1 ; aucune écriture presse-papiers. Capture externe volontaire hors contrôle absolu, déconseillée. Déclaration de remise sans valeur ni copie de message ; pas preuve de réception/ouverture. Destinataire conserve dans dispositif sécurisé sous sa responsabilité.

Fin normale/abandon/échéance : libérer immédiatement sous réserve d’un usage engagé à arrêter sûrement. Durées T6 : 10 min après publication, 70 min total, 60 s affichage ; délai d’inactivité utilisateur 10 min peut terminer plus tôt. Événements automatiques ne prolongent aucun compteur.

### 6.3 T5.6–T5.8 : interruption, mémoire, reprise

Perte droits/expiration/révocation/retrait A/fermeture/abandon : masquage immédiat et refus nouveaux accès ; arrêt sûr de crypto engagée ; libération quand usage cesse, sans use-after-free ou destruction concurrente.

Nettoyage explicite + fin de portée, pas garantie de destructeur après abort/kill/panne électrique. Aucun dump volontaire avec secret produit/envoyé. Réduire copies/réallocations ; effacer allocations contrôlées, encoding, IPC/rendu connus. Étudier verrouillage des seules pages secrètes/exclusion de dumps par processus ; pas modification globale pagination/logs/politiques poste. Ne pas verrouiller le modèle IA en RAM par défaut.

Pas garantie contre swap/hibernation/registres CPU/dump forcé/hôte compromis. Profil de déploiement documente protections/limites ; protection obligatoire indisponible = blocage, pas dégradation silencieuse.

Aucun handle ne survit à reprise ; pas de récupération secret depuis disque/B/log/opérateur. Réconcilier les copies possiblement publiées ; nouvelle remise depuis source accessible avec nouveau secret/accord. Aucun écrasement ancienne copie ni invalidation promise.

### 6.4 T5.9–T5.10 : destinataire et logs

Mode X25519 sans secret utilisateur de remise ; clé privée destinataire jamais demandée au générateur. Clés transitoires age soumises à hygiène mémoire.

Lecteur utilise secret/clé locale dans session distincte ; pas sauvegarde opérateur ni mémorisation durable secret par produit. Extraction explicite T1.3 ; caches des applications externes hors garantie de purge.

Logs : identifiants opaques, mode, états/dates, révélation demandée, déclaration, fin/motif seulement. Aucun hash de secret à titre de diagnostic, aucune valeur dans erreurs/traces IPC/captures/analytics. Erreurs distinguent générateur, protection non qualifiée, droits perdus, session terminée, remise non confirmée et régénération requise.

### 6.5 Modèle et pseudo-code secret

```text
SecretSessionState:
  ABSENT | GENERATED_FOR_APPROVED_ATTEMPT | IN_CRYPTOGRAPHIC_USE
  AVAILABLE_FOR_AUTHORIZED_REMITTANCE | REVEALED_TEMPORARILY
  MASKED_PENDING_REMITTANCE | CLOSING_SAFE_STOP_REQUIRED | DESTROYED

FUNCTION StartSecret(plan, context):
  REQUIRE ExactPlanApprovalAndCurrentAuthority(context, plan)
  REQUIRE QualifiedSecretProfileAndResolvedLimits()
  owner = NonSerializableOpaqueSecretOwner(plan)
  owner.secret = CSPRNG32IntoControlledAllocation()
  owner.passphrase = Base64urlWithoutPaddingIntoSecretBuffer(owner.secret)
  REQUIRE Length(owner.passphrase) == 43
  RETURN owner
END FUNCTION

FUNCTION RevealSecret(context, owner):
  REQUIRE PublicationVerifiedForAttempt(owner.attempt_id)
  REQUIRE ActiveSecretSessionAndCurrentAuthorizedActor(context, owner)
  CALL RevealQualifiedViewForAtMost60Seconds(owner)
  CALL MaskOnDeadlineOrAuthorizationLoss(owner)
END FUNCTION

FUNCTION CloseSecret(owner, reason):
  CALL MaskImmediatelyAndRevokeNewRequests(owner)
  CALL SafelyStopInFlightUseIfAny(owner)
  CALL ClearControlledBuffersWhenNoLongerInUse(owner)
  CALL RecordNonSecretTerminationAndRelease(owner, reason)
END FUNCTION
```

DESTROYED est l’état de traitement des buffers contrôlés, pas une certification d’effacement physique universel. Borne d’arrêt T6 appliquée sans kill aveugle.

## 7. T6 — Ressources, stockage, publication et reprise

### 7.1 Paramètres validés

Unités : Mo décimal, Mio=2^20 bytes, Gio=2^30. Valeurs sur octets réellement traités. Voir tableau complet et JSON annexe A.

- Réserve 2 Gio fixes, y compris destination contrôlée.
- Payload logique 8 Gio ; fichier de données/preuve 250 000 000 bytes ; 10 000 fichiers dont contrôles.
- JSON métier/manifeste/confiance 16 Mio ; signature/attestation/descripteur/reçu 1 Mio ; profondeur 32, racine conteneur niveau 1.
- Backend export/helpers 512 Mio, KDF compris ; tampon applicatif cible 1 Mio distinct du framing age.
- Une génération/publication active par A.
- Génération/signatures/crypto/précontrôles 30 min ; publication/sync/relecture 30 min.
- I/O sans progrès 120 s → anomalie et demande arrêt ; signature matérielle supervision 60 s ; grâce arrêt coopératif 30 s.
- Secret : fenêtre remise 600 s après publication et total 4 200 s depuis création, révélation 60 s par demande ; événements T5 peuvent finir plus tôt.

Limite atteinte en taille : maximum inclusif. Échéance atteinte : nouveaux travaux/révélations interdits, usage engagé suit arrêt sûr. Aucun bundle tronqué, partitionné, valeur crypto réduite ou preuve effacée pour réussir. Original hors borne conservé ; autre profil/remise différée/évolution qualifiée.

### 7.2 Mémoire et streaming

Hash/TAR/age/copieurs en flux, pas 8 Gio matérialisés en RAM. Budget couvre KDF et helpers ; ce n’est pas RAM totale minimale du produit. Réserver ressources OS/collecteurs ; IA locale non nécessaire peut être suspendue proprement ; manque budget = différer, pas réduire scrypt. Bibliothèque sans parsing borné ne contourne pas JSON 16 Mio.

### 7.3 Réserve, seuils et réservation

R=2 Gio, non consommable pour génération/collecte ordinaire. Petit journal d’urgence préalloué à qualifier ; pas de génération rapport dans réserve. Support trop petit = incompatibilité explicite.

C=budget fixe de travail du volume, établi à préparation après déduction espace composants immuables/runtime/modèles et enregistré dans politique. U=tous dossiers gérés + réservations sur volume, ratio U/C. F=espace physique libre, contrôlé aussi pour les fichiers tiers. Pas recalcul opportuniste de C pour échapper seuil.

70 % avertissement ; 90 % interdit nouvelles collectes. Export de sortie au-dessus 90 % permis seulement avec réservation complète et R préservée, aucune collecte/purge silencieuse.

S=borne supérieure paquet clair incluant données/contrôles TAR ; W=2×S+256 Mio réservation conservatrice workspace/enveloppe. Si backend exige plus, annoncer borne réelle supérieure avant lancement. Sur A : F−W≥R ; cumuler copies réellement attendues si même volume sans double compter même réservation.

Destination : tailles chiffrées + descripteur/signature + marge 64 Mio + réserve R. Taille maximale fichier/chemin du filesystem connue et qualifiée. Réservations atomiques dans journal protégé et contrôle continu F ; programme tiers peut remplir volume malgré réservation logique.

### 7.4 Délais, blocages et stop

Horloge monotone pour durées, recul civil sans prolongation. Aucun retry caché. À 30 s de grâce, appel noyau/matériel encore bloqué = STOP_PENDING/UNKNOWN et pas de nouvelle opération sur ressource ; UI n’annonce pas annulation réussie. Retirer accès secret immédiatement mais ne libérer buffer encore utilisé qu’après fin sûre. Ne pas promettre simultanément zéroisation absolue à l’instant précis et interruption sûre d’appel ininterruptible.

### 7.5 Destinations et writers

V1 : volumes locaux explicitement montés/qualifiés, amovibles ou dossier hôte choisi comme destination externe chiffrée. Réseau/URL/API cloud/dossiers identifiés synchronisés non pris en charge par ce writer ; transport ultérieur des fichiers chiffrés possible hors produit. Détection exhaustive des synchronisations tierces non promise.

Windows : création exclusive, handles/volume, écritures complètes, FlushFileBuffers et publication sans remplacement/relecture. macOS/Linux : primitives qualifiées de création exclusive, contrôles objet/volume/liens, synchronisation fichier et métadonnées, renommage sans écrasement et relecture. Ne pas supposer même sémantique partout ; pas atomicité multifichier universelle ni garantie absolue du firmware après flush. Compléter relecture cache par éjection/remontage et tests de panne labo.

### 7.6 Publication

Plan fixe noms/destination. Répertoire propre à export créé exclusivement, aucun remplacement. Fichiers provisoires, payload déjà chiffré et métadonnées publiques minimales ; écriture bornée/sync/relecture/empreintes puis noms finaux sans remplacement, sync métadonnées selon writer et inventaire final. Pas quatrième marqueur implicite : le lecteur exige les trois fichiers T2 et leur cohérence.

Trois renommages ne forment pas transaction atomique. Paquet partiel reste partiel ; une copie chiffrée peut exister même si tentative non réussie. Un nom .tmp ne vaut pas chiffrement. Workspace sensible réellement protégé sur A, jamais TAR clair à sa racine non protégée ni fallback disque hôte.

### 7.7 Concurrence et substitution

Verrou export/destination, une tâche par A ; B distinct avec réservations compatibles. Verrou logique n’empêche pas tiers de modifier fichiers : création exclusive, handles, contrôle volume/identité, refus liens/collisions, hash sur handles contrôlés, revalidation avant nouvelle écriture. Pas garantie contre hôte compromis. Collision = nouveau plan/destination, pas mode remplacer silencieux.

### 7.8 Journal, reprise, nettoyage et B

Persister avant effet : tentative, plan/accord, noms, empreintes attendues. Puis étapes connues et résultats. Effet externe et journal interne ne sont pas transaction unique : panne au milieu → inspecter destination depuis dernière étape persistée, pas supposer absence d’effet.

Ensemble complet déjà écrit et vérifié : reçu de récupération sans réécriture. Ensemble partiel/inconnu : état conservé, revue ; toute écriture supplémentaire = nouvelle publication, confirmation et secret si applicable. Pas reprise automatique des remises réussies.

A absente : pas de log sensible par défaut sur hôte ; UI état non secret transitoire possible, pas preuve durable inventée. Nettoyage buffers/workspace gérés si accessible ; échec = pending, libérer réservation quand état déterminé. Au retour inspecter orphelins et appliquer procédure, pas effacer journaux système ni promettre effacement flash absolu.

B échoue après export : rapport/exports vérifiés conservés, B pending, pas clôture complète ni recopie automatique externe. Aucune obligation implicite d’envoyer à un tiers pour terminer : livrables obligatoires internes distincts de remise externe optionnelle.

## 8. Pipeline intégré, schémas de pilotage et états

### 8.1 Objets de contrôle

```text
ExportSourceSnapshot:
  snapshot_id, audit_id, report_id, report_version, report_hash
  final_validation_record_ref, authorized_fact_refs, finding_refs
  remediation_history_refs, evidence_index_version
  source_manifest_hash, data_cutoff_sequence, schema_versions, time_confidence

ExportPlan:
  export_id, generation_attempt_id, source_snapshot_id
  profile, profile_policy_version, derivative_revision, formats
  selected_annex_refs, selection_digest
  recipient_id, recipient_authorization_ref
  destination_descriptor, destination_identity_if_available
  protection_method, recipient_public_key_fingerprint_optional
  protection_parameters_ref_without_secret
  preview_id, preview_content_digest, plan_digest, requested_by, state

ExportApproval:
  approval_id, actor_id, audit_id, plan_digest, source_snapshot_id
  credential_and_delegation_generations, issued_at, expires_at, consumed
```

Ces objets internes sont des contrats de pilotage distincts des huit schémas d’artefacts publics/interne annexe B ; ils ne deviennent pas des extensions libres des JSON signés.

### 8.2 États

Export : PREPARING, PREVIEW_READY, AWAITING_CONFIRMATION, APPROVED, GENERATING, VERIFYING_PREPUBLICATION, READY_TO_PUBLISH, PUBLISHING, VERIFYING_WRITTEN_ARTIFACTS, PUBLISHED_VERIFIED, BLOCKED, FAILED, INTERRUPTED_RECONCILIATION_REQUIRED, CANCELLED.

B : NOT_STARTED, PENDING_CLIENT_KEY, RUNNING, VERIFIED, FAILED, UNKNOWN.
Remise : NOT_REMITTED, REMITTED, RECEPTION_CONFIRMED, UNKNOWN.
Ouverture : NOT_CONFIRMED, CONFIRMED_BY_RECIPIENT, FAILED_REPORTED.

Le reçu lie source/version/profil, acteur/autorisation destinataire/destination, mode non secret, artefacts/tailles/hashes/états, horodatage et confiance ; jamais secret. Publication réussie exige tous fichiers obligatoires vérifiés. Un fichier écrit non vérifiable reste potentiellement copié, pas « rien remis ».

### 8.3 Prévisualisation et autorisation

Plan canonique figé, aperçu lié à projection exacte, annexes et métadonnées comprises. Représentation sémantique identique, pas exigence d’identité binaire entre aperçu et chiffrement aléatoire futur. Changement déterminant = nouvel aperçu/confirmation. Source cohérente figée et rapport validé requis, intégrité/incident critique contrôlés.

```text
FUNCTION PrepareFinalExport(context, request):
  REQUIRE AuthorizedUnlockedSession(context)
  REQUIRE ActorMayPrepareProfile(context, request.profile)
  REQUIRE FinalValidationAndIntegrityVerified(context)
  REQUIRE NoBlockingSecurityIncident(context)
  source = FreezeCoherentValidatedSource(context)
  plan = BuildTypedPlan(source, request)
  REQUIRE ProfileRecipientDestinationProtectionResolved(context, plan)
  REQUIRE QualifiedFormatsKeysAndLimitsAvailable(plan)
  content = BuildAuthorizedProjection(source, plan)
  REQUIRE NoSecretsAndDisclosureParityAndMandatoryLimits(content)
  preview = RenderExactPreviewAndDisclosureSummary(content, plan)
  plan.preview_content_digest = DigestCanonicalProjection(content)
  plan.plan_digest = DigestCanonicalPlanWithoutSecret(plan)
  CALL PersistProtectedPlanAndPreview(plan, preview)
  RETURN RequestExactSingleUseConfirmation(plan)
END FUNCTION

FUNCTION GenerateVerifyPublish(context, plan, approval):
  LOCK ExportAndDestinationReservation(plan)
  TRY:
    REQUIRE SessionDelegationMandateStillValid(context, plan)
    REQUIRE ExactCurrentUnconsumedApproval(plan, approval)
    REQUIRE SourceAndPlanAndDestinationStillMatch(plan)
    REQUIRE SigningIdentityTrustAndTechnicalProfileUsable(plan)
    REQUIRE QuotaAndResourceReservationsSatisfied(plan)
    CALL PersistPreparedAttemptAndConsumeSingleUseApproval(plan, approval)
    workspace = CreateProtectedWorkspaceOnA(plan)
    content = LoadFrozenProjection(plan)
    REQUIRE DigestCanonicalProjection(content) == plan.preview_content_digest
    artifacts = GenerateSignEncryptWithNonCircularScheme(content, plan, workspace)
    REQUIRE SemanticsSignaturesEnvelopeInventoryAndHashesValid(artifacts, plan)
    CALL PersistExpectedPublishedHashes(plan, artifacts)
    CALL RecheckAuthorityAndDestinationBeforeExternalWrite(context, plan)
    result = PublishQualifiedThreeFileSetWithoutOverwrite(artifacts, plan)
    REQUIRE ReReadAllMandatoryPublishedArtifactsMatchesExpected(result)
    receipt = AppendProtectedReceiptWithoutSecret(plan, result)
    RETURN PUBLISHED_VERIFIED(receipt)
  CATCH interruption:
    CALL SafeStopAndRecordPossibleExternalCopies(plan)
    RETURN INTERRUPTED_RECONCILIATION_REQUIRED
  CATCH error:
    CALL RecordObservedFailureWithoutAssumingNoSideEffect(plan, error)
    RETURN FailedPartialOrUnknownFromEvidence()
  FINALLY:
    CALL CleanupWorkspaceOrMarkPendingAndReleaseReservationsWhenSafe(plan)
    UNLOCK ExportAndDestinationReservation(plan)
END FUNCTION

FUNCTION Reconcile(previous):
  REQUIRE DestinationIdentifiedAndReadAccessAuthorized(previous)
  observed = ReadExistingObjectsWithoutModification(previous)
  IF ExactFinalSetMatchesStoredExpectedHashes(observed, previous) THEN
    CALL RecordRecoveredPublicationWithoutWritingArtifacts(previous)
    RETURN RECONCILED_PUBLISHED_VERIFIED
  ENDIF
  CALL RecordPartialMissingOrUnknown(previous, observed)
  RETURN RequireNewPlanAndConfirmationBeforeAnyFurtherPublication()
END FUNCTION

FUNCTION FinishArtifactsAndBackup(context):
  REQUIRE ReportValidated(context)
  REQUIRE MandatoryExportsPublishedVerified(context)
  backup = EnsureFinalClientBackupBBySeparateContract(context)
  IF backup != VERIFIED THEN
    RETURN ExportsPublishedButBackupPendingWithoutRepeatingRemittances()
  ENDIF
  RETURN EligibleForFollowUpTransitionAccordingToItsAccessContract()
END FUNCTION
```

Les fonctions symboliques sont des contrats à implémenter. Leur simple présence ne vaut pas qualification. Aucune transaction fictive ne relie atomiquement disque externe et journal A.

### 8.4 Observabilité

Événements : plan/aperçu/décision, accord créé-invalidé-consommé, génération/signature/protection, contrôle contenu, publication et fichiers partiels/vérifiés, reçu, secret révélé/remise déclarée/fin sans valeur, incident, cleanup pending/terminé, réconciliation et B distincte. Séquence, acteur, audit/source/plan/tentative, horodatage/confiance, état/motif expurgé. Historique vivant après cutoff sans réinjection rétroactive dans bundle signé.

## 9. T7 — Préparation de la qualification des exports

### 9.1 Portée et unité de qualification

Référence de campagne : application/contrôleur/générateur/crypto/writer/lecteur, schémas, politique trust, profil T6, code commit, hashes binaires, dépendances verrouillées/SBOM, matériel/firmware clé A/support, OS/édition/build/architecture/langue/filesystem/politiques. Ne pas propager réussite d’une combinaison à toutes.

T7 prépare essais, pas qualification complète du produit ni certification ANSSI ou signature juridique qualifiée. Les essais remédiation et Exports restent distincts, avec références communes A/M/P.

### 9.2 Conditions de lancement

Implémentations versionnées disponibles, contrôles sémantiques réels au-delà du schéma, matériel signature Ed25519 intégré, writers/lecteurs choisis, profil T6 approuvé chargé, labo autorisé/restaurable/données synthétiques, oracles indépendants. Absent = NOT_RUN/BLOCKED, jamais PASS.

Indépendance d’oracle : ne pas seulement rappeler la même fonction du produit pour la vérifier ; documenter dépendances partagées susceptibles de masquer le même défaut.

### 9.3 Responsabilités et laboratoire

Nommer produit, qualification, sécurité/crypto, développeur, opérateur labo, relecteur distinct et autorité de publication. Cumul déclaré avec limites, pas indépendance fictive.

VM : parsing/JCS/autorisation/simulation temps/panne logique. Matériel réel : signatures, USB/firmware, retrait/persistance/caches et writers natifs. Aucun test destructif sur données client/production. Réseau test sans Internet pendant mission simulée ; préparation connectée distincte.

Images/snapshots restaurables et testés, console/accès de secours indépendants, instrumentation réseau/système/mémoire/I/O. Les outils installés au labo ne deviennent pas prérequis du produit ; recette finale depuis binaire/support de livraison sans dépendance cachée. Pas effacement logs pour cacher essais.

### 9.4 Jeux d’essai

F01 profils avec marqueurs interdits ; F02 historique remédiations/décisions/états ; F03 corpus JCS/JSON invalide ; F04 vecteurs Ed25519 et mutations ; F05 age connus/mutations dans les deux modes ; F06 attestations/confiance/révocation/succession fictives ; F07 TAR/PDF adverses ; F08 volumes limites T6 ; F09 paquets complets/partiels et journaux de panne ; F10 supports/binaires exacts de livraison.

Fixtures T4 de forme ne remplacent pas ces paquets cohérents réels. Clés privées publiques des vecteurs utilisées uniquement pour logiciel labo ; pas import sur matériel de production censé générer sa propre paire. Aucun service en ligne sur données client.

### 9.5 Ordre des lots

| Lot | Travaux | Porte |
|---|---|---|
| QX0 | Baseline, environnements, rôles, autorisations, oracles | Référence identifiée et labo prêt |
| QX1 | Schémas/JCS/profils/PDF/TAR/liens | Pas faux conforme/fuite connue |
| QX2 | Crypto/interops/trust/matériel | Contextes/autorités/temps cohérents |
| QX3 | Parcours complet petite fixture | Chaîne de bout en bout traçable |
| QX4 | Pannes/secrets/limites/reprise | Aucun faux succès/rejeu/contournement |
| QX5 | Supports/lecteurs/binaires de livraison | Combinaisons réelles testées offline |
| QX6 | Revue/limitations/activation | PV et manifeste de capacités accepté |

Les 76 cas parents sont reproduits intégralement en annexe C et CSV. Chaque variante de limite/OS/coupure/contexte crée une exécution identifiée ; 76 lignes ne suffisent pas à annoncer toutes les plateformes qualifiées.

### 9.6 Protocole d’exécution

1. Restaurer ENV_ID, contrôler restauration et état de départ.
2. Fixer versions/hashes/paramètres, fixture et données synthétiques ; aucune seed de secret de production.
3. Poser préconditions et oracle indépendant.
4. Exécuter chemin produit ou interface de test versionnée explicitement identifiée.
5. Injecter panne au point choisi et noter point réel.
6. Observer état effectif/fichiers/crypto/temps/traces, pas uniquement UI.
7. Comparer attentes ; absence de preuve = BLOCKED ou FAIL, jamais PASS implicite.
8. Stocker preuves/anomalies minimisées et restaurer laboratoire.
9. Revue des cas critiques et conclusions.

Statuts : NOT_RUN, PASS, FAIL, BLOCKED, NOT_APPLICABLE_JUSTIFIED. Cas parent ne passe que si variantes requises satisfaites et non-applicabilités revues.

Horloges injectées pour bornes longues, tests temps réel pour watchdogs/affichage/ordonnanceur ; simulation n’est pas benchmark I/O. Tester séparément civil/monotone et dates calendaires. Limites : juste avant/égale/après ; dates d’expiration atteintes interdisent nouvelles signatures ; taille maximale inclusive.

Mesurer mémoire backend/helpers/KDF réellement, distinguer RSS/cache/stockage. Vérifier usage CSPRNG et panne sans fallback ; tests statistiques seuls ne prouvent pas entropie. Couper chaque frontière d’effet/journal déterministe ; répétitions par cas/environnement et campagne de variabilité à figer avant lancement selon risque, pas après résultats.

### 9.7 Critères d’acceptation et arrêt

Tous tests obligatoires applicables réussis sur combinaison publiée ; aucun NOT_RUN/BLOCKED occulté. N/A documentée/revue. Aucun défaut critique/majeur ouvert sur chemin publié : mauvaise cible/destinataire, droit contourné, fuite, faux succès, secret persisté intentionnellement, paquet tronqué accepté, rejeu. Une défaillance attendue gérée = PASS négatif ; instrumentation en panne = BLOCKED.

Limites T6 satisfaites ou refus maîtrisé, sans baisse de protection. Preuves source/accord/artefacts/receipt/B distinctes, recette livraison et lecture offline. Revue distincte autant que possible. Défaut visuel faussant consentement n’est pas mineur.

Arrêt immédiat du lot en cas de dommage non prévu, perte de contrôle/accès de secours, secret réel exposé, mauvaise cible, incohérence de preuve critique ou laboratoire non restaurable ; préserver preuves, suspendre capacité, corriger et contre-tester.

### 9.8 Preuves, anomalies, publication

Arborescence : baseline/, environments/, fixtures/, cases/, runs/<id>/, anomalies/, reviews/, release/. Accès/protection/durée des preuves de qualification à attribuer avant campagne ; ne pas appliquer automatiquement douze mois des dossiers clients. Tests secrets sur données fictives, captures contrôlées.

Anomalie : ID, gravité, reproduction, ENV_ID, versions/hashes, effet/preuves, propriétaire, correction, analyse d’impact, contre-tests et revue. Aucun défaut bloquant accepté par simple note de limitation.

État : NON_QUALIFIE → EN_QUALIFICATION → QUALIFIE, puis SUSPENDU/RETIRE. Activation par manifeste signé des seules capacités/environnements acceptés. Changement crypto/PDF/JCS/parser/contrôleur/trust/firmware/OS/filesystem/writer/lecteur/paramètre : analyse d’impact et requalification ciblée ou large si transversal ; pas maintien automatique si impact inconnu.

PV porte périmètre exact, empreintes, couverture, anomalies/restrictions, approbations et manifeste. Pas invulnérabilité ni validité juridique revendiquées.

### 9.9 Premier travail opérationnel

Assembler baseline approuvée ; recenser composants disponibles/bloqueurs ; nommer rôles et choisir plateformes/matériel/lecteurs ; créer F01–F06 cohérents ; décliner les cas en exécutions ; démarrer QX1/QX2 seulement avec prérequis. Aucun planning ferme inventé sans inventaire des moyens.

## 10. Clôture et dépendances d’instanciation

T1–T6 : référence validée pour implémentation. T7 : campagne préparée non exécutée. Reste à instancier : fournisseurs/modèles et firmwares, OS/builds, bibliothèques/versions/lockfile/SBOM, API natives concrètes, profils de stockage protégé, mécanisme anti-rollback réel, jeux de test, responsables, nombre de répétitions et conservation des preuves de qualification.

Ce sont des tâches techniques et d’organisation explicitement connues, pas réouverture générale des arbitrages. Si une ne peut satisfaire les contraintes approuvées, enregistrer incompatibilité et demander changement ciblé avant activation ; aucun repli secret/clair/politique n’est autorisé.

La consolidation inclut les schémas complets et les 76 cas ; elle ne fournit pas le code applicatif ni une compatibilité qualifiée. Elle ne clôt pas les accès/stockage/parcours détaillés du bloc 5.

### Références techniques publiques

- RFC 8785, JCS : https://www.rfc-editor.org/info/rfc8785/
- RFC 8032, Ed25519 : https://www.rfc-editor.org/info/rfc8032/
- JSON Schema : https://json-schema.org/draft/2020-12/schema
- age : https://github.com/FiloSottile/age
- secrecy / zeroize : https://docs.rs/secrecy/ et https://docs.rs/zeroize/
- Microsoft FlushFileBuffers : https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-flushfilebuffers
- SQLite atomic commit : https://sqlite.org/atomiccommit.html
- NIST SP 800-218 : https://csrc.nist.gov/pubs/sp/800/218/final

Ces références reprennent les mécanismes discutés ; la présente livraison est une consolidation documentaire, pas un nouvel audit de ces dépendances ni une certification.

## Annexe A — Profil complet des paramètres validés

| Paramètre | Valeur |
|---|---|
| storage_reserve_bytes | 2147483648 |
| storage_warning_ratio | 0.7 |
| storage_block_ratio | 0.9 |
| max_plain_payload_bytes | 8589934592 |
| max_file_bytes | 250000000 |
| max_package_files | 10000 |
| max_json_document_bytes | 16777216 |
| max_control_json_bytes | 1048576 |
| max_json_depth | 32 |
| max_export_working_memory_bytes | 536870912 |
| io_chunk_bytes | 1048576 |
| max_concurrent_exports_per_key | 1 |
| generation_deadline_seconds | 1800 |
| publication_deadline_seconds | 1800 |
| io_no_progress_seconds | 120 |
| cooperative_stop_grace_seconds | 30 |
| secret_remittance_window_seconds | 600 |
| secret_total_lifetime_seconds | 4200 |
| secret_reveal_seconds | 60 |
| signature_device_call_deadline_seconds | 60 |

```json
{
  "status": "APPROVED_FOR_IMPLEMENTATION_NOT_QUALIFIED",
  "profile": "aak-export-runtime-v1",
  "validated_on": "2026-10-27",
  "parameters": {
    "storage_reserve_bytes": 2147483648,
    "storage_warning_ratio": 0.7,
    "storage_block_ratio": 0.9,
    "max_plain_payload_bytes": 8589934592,
    "max_file_bytes": 250000000,
    "max_package_files": 10000,
    "max_json_document_bytes": 16777216,
    "max_control_json_bytes": 1048576,
    "max_json_depth": 32,
    "max_export_working_memory_bytes": 536870912,
    "io_chunk_bytes": 1048576,
    "max_concurrent_exports_per_key": 1,
    "generation_deadline_seconds": 1800,
    "publication_deadline_seconds": 1800,
    "io_no_progress_seconds": 120,
    "cooperative_stop_grace_seconds": 30,
    "secret_remittance_window_seconds": 600,
    "secret_total_lifetime_seconds": 4200,
    "secret_reveal_seconds": 60,
    "signature_device_call_deadline_seconds": 60
  },
  "trust_policy": {
    "attestation_and_signing_key_max_calendar_months": 12,
    "trust_package_max_age_seconds": 604800,
    "controlled_trust_import_while_suspended": true
  }
}
```

## Annexe B — Bundle JSON Schema intégral

Le bundle suivant est reproduit sans retrait de définition ; les contrôles applicatifs du chapitre T4 restent obligatoires.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AAK Exports T4 Schema Bundle 1.0",
  "description": "Référence structurelle T4 consolidée ; contrôles cryptographiques, sémantiques et politiques requis séparément.",
  "oneOf": [
    {
      "$ref": "#/$defs/Report"
    },
    {
      "$ref": "#/$defs/Manifest"
    },
    {
      "$ref": "#/$defs/Signature"
    },
    {
      "$ref": "#/$defs/Attestation"
    },
    {
      "$ref": "#/$defs/Trust"
    },
    {
      "$ref": "#/$defs/Succession"
    },
    {
      "$ref": "#/$defs/Descriptor"
    },
    {
      "$ref": "#/$defs/Receipt"
    }
  ],
  "$defs": {
    "Id": {
      "type": "string",
      "pattern": "^[A-Za-z0-9][A-Za-z0-9_-]{0,127}$",
      "maxLength": 128
    },
    "Hash": {
      "type": "string",
      "pattern": "^[0-9a-f]{64}$"
    },
    "Utc": {
      "type": "string",
      "format": "date-time",
      "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z$"
    },
    "UInt": {
      "type": "integer",
      "minimum": 0,
      "maximum": 9007199254740991
    },
    "DecimalSequence": {
      "type": "string",
      "pattern": "^(0|[1-9][0-9]{0,19})$"
    },
    "Path": {
      "type": "string",
      "minLength": 1,
      "maxLength": 100,
      "pattern": "^[a-z0-9][a-z0-9._-]*(/[a-z0-9][a-z0-9._-]*)*$"
    },
    "PublicKey32": {
      "type": "string",
      "pattern": "^[A-Za-z0-9_-]{43}$"
    },
    "Signature64": {
      "type": "string",
      "pattern": "^[A-Za-z0-9_-]{86}$"
    },
    "TimeConfidence": {
      "type": "string",
      "enum": [
        "CONSISTENT_WITH_LOCAL_ANCHOR",
        "CLOCK_DRIFT_WARNING",
        "TIME_UNTRUSTED",
        "UNVERIFIED_OFFLINE_TIME"
      ]
    },
    "Source": {
      "type": "object",
      "properties": {
        "audit_ref": {
          "$ref": "#/$defs/Id"
        },
        "report_id": {
          "$ref": "#/$defs/Id"
        },
        "report_version": {
          "$ref": "#/$defs/Id"
        },
        "validated_report_sha256": {
          "$ref": "#/$defs/Hash"
        },
        "validation_record_ref": {
          "$ref": "#/$defs/Id"
        },
        "cutoff_sequence": {
          "$ref": "#/$defs/DecimalSequence"
        }
      },
      "required": [
        "audit_ref",
        "report_id",
        "report_version",
        "validated_report_sha256",
        "validation_record_ref",
        "cutoff_sequence"
      ],
      "additionalProperties": false
    },
    "Scope": {
      "type": "object",
      "properties": {
        "summary": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "included_categories": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 128
          }
        },
        "exclusions": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        },
        "limitations": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        }
      },
      "required": [
        "summary",
        "included_categories",
        "exclusions",
        "limitations"
      ],
      "additionalProperties": false
    },
    "Coverage": {
      "type": "object",
      "properties": {
        "basis_id": {
          "$ref": "#/$defs/Id"
        },
        "basis_description": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "assessed_units": {
          "$ref": "#/$defs/UInt"
        },
        "total_units": {
          "$ref": "#/$defs/UInt"
        },
        "uncovered_summary": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        }
      },
      "required": [
        "basis_id",
        "basis_description",
        "assessed_units",
        "total_units",
        "uncovered_summary"
      ],
      "additionalProperties": false
    },
    "TechnicalDetail": {
      "type": "object",
      "properties": {
        "kind": {
          "type": "string",
          "enum": [
            "HOSTNAME",
            "IP",
            "MAC",
            "SERIAL",
            "ACCOUNT_METADATA",
            "SERVICE",
            "VERSION"
          ]
        },
        "value": {
          "type": "string",
          "minLength": 1,
          "maxLength": 1024
        }
      },
      "required": [
        "kind",
        "value"
      ],
      "additionalProperties": false
    },
    "Asset": {
      "type": "object",
      "properties": {
        "asset_ref": {
          "$ref": "#/$defs/Id"
        },
        "category": {
          "type": "string",
          "minLength": 1,
          "maxLength": 128
        },
        "label": {
          "type": "string",
          "minLength": 1,
          "maxLength": 256
        },
        "technical_details": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/TechnicalDetail"
          }
        }
      },
      "required": [
        "asset_ref",
        "category",
        "label",
        "technical_details"
      ],
      "additionalProperties": false
    },
    "EvidenceRef": {
      "type": "object",
      "properties": {
        "evidence_ref": {
          "$ref": "#/$defs/Id"
        },
        "availability": {
          "type": "string",
          "enum": [
            "IN_PACKAGE",
            "REFERENCE_ONLY",
            "WITHHELD_BY_PROFILE"
          ]
        },
        "package_path": {
          "$ref": "#/$defs/Path"
        },
        "sha256": {
          "$ref": "#/$defs/Hash"
        },
        "summary": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        }
      },
      "required": [
        "evidence_ref",
        "availability",
        "summary"
      ],
      "additionalProperties": false
    },
    "Finding": {
      "type": "object",
      "properties": {
        "finding_ref": {
          "$ref": "#/$defs/Id"
        },
        "asset_refs": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Id"
          }
        },
        "control_refs": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 32
          }
        },
        "summary": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "initial_condition": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "priority_code": {
          "type": "string",
          "minLength": 1,
          "maxLength": 64
        },
        "priority_policy_ref": {
          "$ref": "#/$defs/Id"
        },
        "limitations": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        },
        "initial_evidence_refs": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Id"
          }
        }
      },
      "required": [
        "finding_ref",
        "asset_refs",
        "control_refs",
        "summary",
        "initial_condition",
        "priority_code",
        "priority_policy_ref",
        "limitations",
        "initial_evidence_refs"
      ],
      "additionalProperties": false
    },
    "Attempt": {
      "type": "object",
      "properties": {
        "attempt_ref": {
          "$ref": "#/$defs/Id"
        },
        "finding_ref": {
          "$ref": "#/$defs/Id"
        },
        "action_ref": {
          "$ref": "#/$defs/Id"
        },
        "mode": {
          "type": "string",
          "enum": [
            "EC",
            "AM",
            "HV1"
          ]
        },
        "decision": {
          "type": "string",
          "enum": [
            "APPLY",
            "DEFER",
            "REFUSE",
            "SKIP"
          ]
        },
        "decision_reason": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "execution_outcome": {
          "type": "string",
          "enum": [
            "NOT_STARTED",
            "RUNNING",
            "SUCCESS_VERIFIED",
            "ALREADY_COMPLIANT",
            "FAILED",
            "PARTIAL_OR_UNKNOWN",
            "VERIFICATION_DEFERRED",
            "BLOCKED",
            "DEFERRED",
            "REFUSED",
            "SKIPPED",
            "MANUAL_DECLARED_UNVERIFIED",
            "MANUAL_VERIFIED",
            "OUTSIDE_V1"
          ]
        },
        "verification_refs": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Id"
          }
        }
      },
      "required": [
        "attempt_ref",
        "finding_ref",
        "action_ref",
        "mode",
        "decision",
        "execution_outcome",
        "verification_refs"
      ],
      "additionalProperties": false
    },
    "Verification": {
      "type": "object",
      "properties": {
        "verification_ref": {
          "$ref": "#/$defs/Id"
        },
        "finding_ref": {
          "$ref": "#/$defs/Id"
        },
        "attempt_ref": {
          "$ref": "#/$defs/Id"
        },
        "observed_at": {
          "$ref": "#/$defs/Utc"
        },
        "time_confidence": {
          "$ref": "#/$defs/TimeConfidence"
        },
        "conclusion": {
          "type": "string",
          "enum": [
            "EXACT_CONDITION_VERIFIED",
            "NOT_CORRECTED",
            "PARTIAL_OR_UNKNOWN",
            "DEFERRED",
            "DECLARATION_ONLY"
          ]
        },
        "scope": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "evidence_refs": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Id"
          }
        },
        "limitations": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        }
      },
      "required": [
        "verification_ref",
        "finding_ref",
        "attempt_ref",
        "observed_at",
        "time_confidence",
        "conclusion",
        "scope",
        "evidence_refs",
        "limitations"
      ],
      "additionalProperties": false
    },
    "FollowUp": {
      "type": "object",
      "properties": {
        "finding_ref": {
          "$ref": "#/$defs/Id"
        },
        "status": {
          "type": "string",
          "enum": [
            "TO_TREAT",
            "IN_PROGRESS",
            "CORRECTED",
            "NOT_RETAINED",
            "TO_VERIFY"
          ]
        },
        "attempt_ref": {
          "$ref": "#/$defs/Id"
        },
        "next_step": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        }
      },
      "required": [
        "finding_ref",
        "status"
      ],
      "additionalProperties": false
    },
    "VersionRef": {
      "type": "object",
      "properties": {
        "component": {
          "$ref": "#/$defs/Id"
        },
        "version": {
          "$ref": "#/$defs/Id"
        },
        "sha256": {
          "$ref": "#/$defs/Hash"
        }
      },
      "required": [
        "component",
        "version",
        "sha256"
      ],
      "additionalProperties": false
    },
    "Report": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-report-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "content_id": {
          "$ref": "#/$defs/Id"
        },
        "source": {
          "$ref": "#/$defs/Source"
        },
        "profile": {
          "type": "string",
          "enum": [
            "INTERNE_DETAILLE",
            "PARTAGEABLE",
            "DOSSIER_COMPLET"
          ]
        },
        "profile_policy_id": {
          "$ref": "#/$defs/Id"
        },
        "profile_policy_version": {
          "$ref": "#/$defs/Id"
        },
        "derivative_revision": {
          "$ref": "#/$defs/Id"
        },
        "organization_display": {
          "type": "string",
          "minLength": 1,
          "maxLength": 256
        },
        "generated_at": {
          "$ref": "#/$defs/Utc"
        },
        "time_confidence": {
          "$ref": "#/$defs/TimeConfidence"
        },
        "method_summary": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "scope": {
          "$ref": "#/$defs/Scope"
        },
        "coverage": {
          "$ref": "#/$defs/Coverage"
        },
        "assets": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Asset"
          }
        },
        "findings": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Finding"
          }
        },
        "remediation_attempts": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Attempt"
          }
        },
        "verifications": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Verification"
          }
        },
        "remaining_actions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/FollowUp"
          }
        },
        "evidence_index": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/EvidenceRef"
          }
        },
        "redaction_summary": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        },
        "producer_versions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/VersionRef"
          }
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "content_id",
        "source",
        "profile",
        "profile_policy_id",
        "profile_policy_version",
        "derivative_revision",
        "organization_display",
        "generated_at",
        "time_confidence",
        "method_summary",
        "scope",
        "coverage",
        "assets",
        "findings",
        "remediation_attempts",
        "verifications",
        "remaining_actions",
        "evidence_index",
        "redaction_summary",
        "producer_versions"
      ],
      "additionalProperties": false
    },
    "Entry": {
      "type": "object",
      "properties": {
        "relative_path": {
          "$ref": "#/$defs/Path"
        },
        "media_type": {
          "type": "string",
          "minLength": 1,
          "maxLength": 128
        },
        "size_bytes": {
          "$ref": "#/$defs/UInt"
        },
        "sha256": {
          "$ref": "#/$defs/Hash"
        },
        "category": {
          "type": "string",
          "enum": [
            "REPORT_PDF",
            "REPORT_JSON",
            "REPORT_SIGNATURE",
            "PUBLIC_ATTESTATION",
            "PUBLIC_ATTESTATION_SIGNATURE",
            "EVIDENCE",
            "FACTS",
            "AUDIT_LOG",
            "ANNEX"
          ]
        }
      },
      "required": [
        "relative_path",
        "media_type",
        "size_bytes",
        "sha256",
        "category"
      ],
      "additionalProperties": false
    },
    "Manifest": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-content-manifest-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "content_package_id": {
          "$ref": "#/$defs/Id"
        },
        "source": {
          "$ref": "#/$defs/Source"
        },
        "profile": {
          "type": "string",
          "enum": [
            "INTERNE_DETAILLE",
            "PARTAGEABLE",
            "DOSSIER_COMPLET"
          ]
        },
        "derivative_revision": {
          "$ref": "#/$defs/Id"
        },
        "report_json_sha256": {
          "$ref": "#/$defs/Hash"
        },
        "signing_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "entries": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Entry"
          }
        },
        "producer_versions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/VersionRef"
          }
        },
        "time_confidence": {
          "$ref": "#/$defs/TimeConfidence"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "content_package_id",
        "source",
        "profile",
        "derivative_revision",
        "report_json_sha256",
        "signing_key_fingerprint",
        "entries",
        "producer_versions",
        "time_confidence"
      ],
      "additionalProperties": false
    },
    "Statement": {
      "type": "object",
      "properties": {
        "schema": {
          "const": "aak-signature-statement-v1"
        },
        "context": {
          "type": "string",
          "enum": [
            "REPORT_JSON",
            "CONTENT_MANIFEST",
            "CIPHERTEXT_DESCRIPTOR",
            "SIGNING_ATTESTATION",
            "TRUST_PACKAGE",
            "SIGNING_SUCCESSION"
          ]
        },
        "object_name": {
          "$ref": "#/$defs/Path"
        },
        "object_hash_algorithm": {
          "const": "SHA-256"
        },
        "object_sha256_lowerhex": {
          "$ref": "#/$defs/Hash"
        },
        "object_size_bytes": {
          "$ref": "#/$defs/UInt"
        },
        "signing_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "signature_profile": {
          "const": "aak-ed25519-sha256-v1"
        }
      },
      "required": [
        "schema",
        "context",
        "object_name",
        "object_hash_algorithm",
        "object_sha256_lowerhex",
        "object_size_bytes",
        "signing_key_fingerprint",
        "signature_profile"
      ],
      "additionalProperties": false
    },
    "Signature": {
      "type": "object",
      "properties": {
        "statement": {
          "$ref": "#/$defs/Statement"
        },
        "signature_base64url": {
          "$ref": "#/$defs/Signature64"
        }
      },
      "required": [
        "statement",
        "signature_base64url"
      ],
      "additionalProperties": false
    },
    "Attestation": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-signing-attestation-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "attestation_id": {
          "$ref": "#/$defs/Id"
        },
        "issuer_key_id": {
          "$ref": "#/$defs/Id"
        },
        "issuer_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "operational_key_public_id": {
          "$ref": "#/$defs/Id"
        },
        "signing_key_id": {
          "$ref": "#/$defs/Id"
        },
        "export_signing_public_key": {
          "$ref": "#/$defs/PublicKey32"
        },
        "public_key_algorithm": {
          "const": "Ed25519"
        },
        "public_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "allowed_usage": {
          "const": "EXPORT_SIGNATURE"
        },
        "issued_at": {
          "$ref": "#/$defs/Utc"
        },
        "not_before": {
          "$ref": "#/$defs/Utc"
        },
        "not_after": {
          "$ref": "#/$defs/Utc"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "attestation_id",
        "issuer_key_id",
        "issuer_key_fingerprint",
        "operational_key_public_id",
        "signing_key_id",
        "export_signing_public_key",
        "public_key_algorithm",
        "public_key_fingerprint",
        "allowed_usage",
        "issued_at",
        "not_before",
        "not_after"
      ],
      "additionalProperties": false
    },
    "TrustKey": {
      "type": "object",
      "properties": {
        "key_id": {
          "$ref": "#/$defs/Id"
        },
        "fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "public_key": {
          "$ref": "#/$defs/PublicKey32"
        },
        "algorithm": {
          "const": "Ed25519"
        },
        "usage": {
          "type": "string",
          "enum": [
            "ATTESTATION_ISSUER",
            "TRUST_PACKAGE_ISSUER"
          ]
        },
        "status": {
          "type": "string",
          "enum": [
            "ACTIVE",
            "SUSPENDED",
            "REVOKED"
          ]
        },
        "not_before": {
          "$ref": "#/$defs/Utc"
        },
        "not_after": {
          "$ref": "#/$defs/Utc"
        }
      },
      "required": [
        "key_id",
        "fingerprint",
        "public_key",
        "algorithm",
        "usage",
        "status",
        "not_before",
        "not_after"
      ],
      "additionalProperties": false
    },
    "IdentityStatus": {
      "type": "object",
      "properties": {
        "operational_key_public_id": {
          "$ref": "#/$defs/Id"
        },
        "signing_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "status": {
          "type": "string",
          "enum": [
            "ACTIVE",
            "SUSPENDED",
            "REVOKED"
          ]
        },
        "effective_at": {
          "$ref": "#/$defs/Utc"
        },
        "reason_code": {
          "type": "string",
          "enum": [
            "PROVISIONED",
            "COMPROMISE_SUSPECTED",
            "COMPROMISED",
            "LOST",
            "REPLACED",
            "RETIRED",
            "ADMINISTRATIVE"
          ]
        },
        "compromise_time_known": {
          "type": "boolean"
        },
        "compromise_at": {
          "$ref": "#/$defs/Utc"
        }
      },
      "required": [
        "operational_key_public_id",
        "signing_key_fingerprint",
        "status",
        "effective_at",
        "reason_code",
        "compromise_time_known"
      ],
      "additionalProperties": false
    },
    "Trust": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-trust-package-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "trust_domain_id": {
          "$ref": "#/$defs/Id"
        },
        "package_id": {
          "$ref": "#/$defs/Id"
        },
        "sequence": {
          "$ref": "#/$defs/DecimalSequence"
        },
        "issued_at": {
          "$ref": "#/$defs/Utc"
        },
        "not_before": {
          "$ref": "#/$defs/Utc"
        },
        "not_after_for_new_signatures": {
          "$ref": "#/$defs/Utc"
        },
        "attestation_issuers": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/TrustKey"
          }
        },
        "operational_identity_statuses": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/IdentityStatus"
          }
        },
        "trust_policy_id": {
          "$ref": "#/$defs/Id"
        },
        "trust_policy_version": {
          "$ref": "#/$defs/Id"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "trust_domain_id",
        "package_id",
        "sequence",
        "issued_at",
        "not_before",
        "not_after_for_new_signatures",
        "attestation_issuers",
        "operational_identity_statuses",
        "trust_policy_id",
        "trust_policy_version"
      ],
      "additionalProperties": false
    },
    "Succession": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-signing-succession-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "record_id": {
          "$ref": "#/$defs/Id"
        },
        "predecessor_public_id": {
          "$ref": "#/$defs/Id"
        },
        "predecessor_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "successor_public_id": {
          "$ref": "#/$defs/Id"
        },
        "successor_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "effective_at": {
          "$ref": "#/$defs/Utc"
        },
        "reason": {
          "type": "string",
          "enum": [
            "REPLACEMENT",
            "LOSS",
            "COMPROMISE",
            "RETIREMENT"
          ]
        },
        "issuer_key_id": {
          "$ref": "#/$defs/Id"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "record_id",
        "predecessor_public_id",
        "predecessor_fingerprint",
        "successor_public_id",
        "successor_fingerprint",
        "effective_at",
        "reason",
        "issuer_key_id"
      ],
      "additionalProperties": false
    },
    "Descriptor": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-ciphertext-descriptor-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "opaque_export_id": {
          "$ref": "#/$defs/Id"
        },
        "ciphertext_name": {
          "$ref": "#/$defs/Path"
        },
        "size_bytes": {
          "$ref": "#/$defs/UInt"
        },
        "ciphertext_sha256": {
          "$ref": "#/$defs/Hash"
        },
        "encryption_profile": {
          "type": "string",
          "enum": [
            "PK-X25519-V1",
            "SECRET-SCRYPT-V1"
          ]
        },
        "signing_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "opaque_export_id",
        "ciphertext_name",
        "size_bytes",
        "ciphertext_sha256",
        "encryption_profile",
        "signing_key_fingerprint"
      ],
      "additionalProperties": false
    },
    "ReceiptArtifact": {
      "type": "object",
      "properties": {
        "artifact_id": {
          "$ref": "#/$defs/Id"
        },
        "name": {
          "$ref": "#/$defs/Path"
        },
        "sha256": {
          "$ref": "#/$defs/Hash"
        },
        "size_bytes": {
          "$ref": "#/$defs/UInt"
        },
        "state": {
          "type": "string",
          "enum": [
            "NOT_WRITTEN",
            "WRITTEN_UNVERIFIED",
            "VERIFIED",
            "PARTIAL",
            "UNKNOWN"
          ]
        }
      },
      "required": [
        "artifact_id",
        "name",
        "sha256",
        "size_bytes",
        "state"
      ],
      "additionalProperties": false
    },
    "Receipt": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-export-receipt-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "receipt_id": {
          "$ref": "#/$defs/Id"
        },
        "export_id": {
          "$ref": "#/$defs/Id"
        },
        "attempt_id": {
          "$ref": "#/$defs/Id"
        },
        "actor_ref": {
          "$ref": "#/$defs/Id"
        },
        "source": {
          "$ref": "#/$defs/Source"
        },
        "profile": {
          "type": "string",
          "enum": [
            "INTERNE_DETAILLE",
            "PARTAGEABLE",
            "DOSSIER_COMPLET"
          ]
        },
        "recipient_authorization_ref": {
          "$ref": "#/$defs/Id"
        },
        "destination_descriptor": {
          "type": "string",
          "minLength": 1,
          "maxLength": 1024
        },
        "protection_method": {
          "type": "string",
          "enum": [
            "PROTECTED_AUDIT_STORAGE",
            "PK-X25519-V1",
            "SECRET-SCRYPT-V1"
          ]
        },
        "artifacts": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ReceiptArtifact"
          }
        },
        "publication_result": {
          "type": "string",
          "enum": [
            "PUBLISHED_VERIFIED",
            "PARTIAL",
            "FAILED",
            "UNKNOWN"
          ]
        },
        "recorded_at": {
          "$ref": "#/$defs/Utc"
        },
        "time_confidence": {
          "$ref": "#/$defs/TimeConfidence"
        },
        "reception_status": {
          "type": "string",
          "enum": [
            "NOT_CONFIRMED",
            "CONFIRMED",
            "UNKNOWN"
          ]
        },
        "opening_status": {
          "type": "string",
          "enum": [
            "NOT_CONFIRMED",
            "CONFIRMED_BY_RECIPIENT",
            "FAILED_REPORTED"
          ]
        },
        "previous_attempt_ref": {
          "$ref": "#/$defs/Id"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "receipt_id",
        "export_id",
        "attempt_id",
        "actor_ref",
        "source",
        "profile",
        "recipient_authorization_ref",
        "destination_descriptor",
        "protection_method",
        "artifacts",
        "publication_result",
        "recorded_at",
        "time_confidence",
        "reception_status",
        "opening_status"
      ],
      "additionalProperties": false
    }
  }
}
```

## Annexe C — Matrice intégrale des 76 cas de qualification

Tous les cas sont NOT_RUN. Les variantes et ENV_ID sont à instancier avant campagne.

### Formats

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-001 | T2/T4 | Générer chaque profil E1, relire PDF/JSON | Même divulgation, limites présentes, identités propres |
| EXP-Q-002 | T4 | Membre JSON dupliqué, échappement équivalent inclus | Refus avant map |
| EXP-Q-003 | T4 | Champ inconnu racine et imbriqué | Refus structurel |
| EXP-Q-004 | T4 | Schéma/version inconnus, format absent | Pas de téléchargement ni interprétation permissive |
| EXP-Q-005 | T2/T4 | Vecteurs JCS nombres/Unicode/ordre UTF-16/tableaux | Octets conformes vérifiés par oracle distinct |
| EXP-Q-006 | T4 | Grand entier/date/base64url invalides | Refus sans conversion silencieuse |
| EXP-Q-007 | T4 | Référence orpheline, identifiants dupliqués | Refus sémantique |
| EXP-Q-008 | T4 | Couverture incohérente ou total nul | Pas de faux taux ou conformité |
| EXP-Q-009 | T2/T4 | TAR lien/traversal/doublon/casse conflictuelle | Refus sans extraction dangereuse |
| EXP-Q-010 | T2/T4 | Fichier supplémentaire/manquant, manifeste autoréférent | Inventaire refusé |
| EXP-Q-011 | T2/T4 | PDF contenu actif, texte masqué extractible ou métadonnée interdite | Publication bloquée |
| EXP-Q-012 | E1/T4 | Fuite partageable dans alias/chemin/JSON/reçu | Export bloqué |

### Crypto

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-013 | T2 | Vecteurs RFC 8032 Ed25519 pur | Résultats exacts, pas de mode ph implicite |
| EXP-Q-014 | T2/T4 | Objet signé sous chaque contexte autorisé | Clé et usage attendus |
| EXP-Q-015 | T2/T4 | Signature/contexte/nom/taille/hash substitué | Refus |
| EXP-Q-016 | T2 | age référence vers bibliothèque et inverse en X25519 | Bytes exacts et fin authentifiée |
| EXP-Q-017 | T2 | age référence vers bibliothèque et inverse en scrypt | Bytes exacts et coût conforme |
| EXP-Q-018 | T2 | Mauvaise clé/secret, header/payload altéré, troncature finale | Aucun contenu déclaré complètement vérifié |
| EXP-Q-019 | T2 | Coût scrypt/autre destinataire SSH/plugin non admis | Refus de profil sans allocation non bornée |
| EXP-Q-020 | T2 | Destinataire opérateur caché ou multiple non permis | Violation détectée |
| EXP-Q-021 | T2/T4 | Recalcul indépendant hash JSON/PDF/manifeste/enveloppe | Hashes exacts, pas de cycle |

### Confiance

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-022 | T3/S2 | Deux A provisionnées | Paires distinctes et clé privée non exportée |
| EXP-Q-023 | T3 | Requête signature non autorisée avec token présent | Refus malgré présence matérielle |
| EXP-Q-024 | T3/T4 | Attestation fausse/autre A/usage erroné/racine autojointe | Identité non acceptée |
| EXP-Q-025 | T3-D1 | Juste avant/à/après douze mois calendaires | Pas de nouvelle signature à expiration |
| EXP-Q-026 | T3-D1 | Réémission pour prolonger même paire | Pas de remise à zéro période clé |
| EXP-Q-027 | T3-D2 | Paquet à 168 h ou borne signée plus courte | Blocage à première borne atteinte |
| EXP-Q-028 | T3 | Séquence inférieure, même séquence autre contenu, autre domaine | Refus/conflit, pas de substitution |
| EXP-Q-029 | T3 | Import paquet signé pendant suspension contrôlée | Contrôles/journal, aucun accès Internet ni composant modifié |
| EXP-Q-030 | T3 | Recul horloge civile/temps incertain | Pas de prolongation de droits |
| EXP-Q-031 | S4/T3 | Remplacer A depuis B, vérifier ancien export | Nouvelle identité ; originaux inchangés |
| EXP-Q-032 | T3 | Révocation/compromission, lecture historique hors ligne | Blocage nouvelle signature, limites historiques explicites |

### Autorisation

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-033 | E2 | Génération interne puis remise externe mandatée | Contrôles séparés et confirmation exacte |
| EXP-Q-034 | E2 | Code auditeur sans délégation de remise | Refus externe |
| EXP-Q-035 | E2/E4 | Changement source/profil/cible/clé/destination après accord | Confirmation invalidée |
| EXP-Q-036 | E2/A1-A4 | Expiration/révocation/verrouillage avant nouvelle opération | Aucun lancement, déverrouillage sans renouvellement implicite |
| EXP-Q-037 | E2/E4 | Rejeu ou autre acteur/audit | Refus |
| EXP-Q-038 | E2.7 | Brouillon demandé hors application | Refus par défaut V1 |

### Secrets

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-039 | T5.1/T2.7 | Création normale et panne CSPRNG | 32 octets/encodage exact ou blocage sans fallback |
| EXP-Q-040 | R1/T5 | Handle réutilisé pour autre tentative/destinataire | Refus |
| EXP-Q-041 | T5.2/T5.3 | Inspecter args/env/logs/IPC/Alfred/fichiers/B | Aucune exposition ou persistance volontaire ; copies qualifiées |
| EXP-Q-042 | T5.4 | Révélation 60 s et borne exacte | Masquage sans prolongation automatique |
| EXP-Q-043 | T5.4 | Presse-papiers/QR/impression/download | Aucun chemin produit |
| EXP-Q-044 | T5/T6 | Fenêtre remise 10 min et durée totale 70 min | Plus de révélation ; arrêt sûr usage engagé |
| EXP-Q-045 | T5.6 | Perte droits/retrait A pendant vue/chiffrement | Masquage immédiat, arrêt sûr sans use-after-free |
| EXP-Q-046 | T5.7 | Fin normale/exception/abandon/crash | Nettoyage contrôlé, limites crash/pagination honnêtes |
| EXP-Q-047 | R4/R5/T5.8 | Secret perdu après publication | Copie conservée, nouveau plan/secret/confirmation si source accessible |

### Ressources

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-048 | T6 | Payload 8 Gio, borne et ±1 | Limite réelle, pas complet tronqué |
| EXP-Q-049 | T6 | Fichier 250 Mo et 10 000 entrées, borne et ±1 | Pas partition/troncature silencieuse |
| EXP-Q-050 | T6 | JSON 16 Mio/contrôles 1 Mio/profondeur 32 | Refus borné au parsing |
| EXP-Q-051 | T6 | 512 Mio backend/helpers, KDF et gros volume | Mesure réelle, streaming, dépassement maîtrisé |
| EXP-Q-052 | T6 | 30 min génération/30 min publication/120 s sans progrès | Monotone, pas retry automatique |
| EXP-Q-053 | T6 | Signature 60 s ; grâce 30 s dépassée | Pending/unknown honnête, pas faux kill sans effet |
| EXP-Q-054 | T6 | Réserve 2 Gio, seuils 70/90, disque rempli par tiers | Réservation/refus sans purge preuve |
| EXP-Q-055 | T6 | Export de sortie au-dessus 90 % | Réserve et réservation complètes, pas nouvelle collecte |
| EXP-Q-056 | T6 | Deux exports simultanés A | Un seul job et réservations cohérentes |

### Publication

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-057 | T6 | Destination préexistante/lien/volume substitué | Pas écrasement ni suivi non autorisé |
| EXP-Q-058 | T6 | Volume local externe qualifié | Workspace protégé A et payload externe chiffré |
| EXP-Q-059 | T6 | Réseau/cloud/dossier synchronisé identifié | Writer V1 refuse, pas garantie détection universelle |
| EXP-Q-060 | T6 | Erreur write/sync/rename, fichier trop grand pour volume | Pas de succès ; effets connus conservés |
| EXP-Q-061 | T6/E4 | Un des trois fichiers absent/altéré | Pas succès global |
| EXP-Q-062 | T6/E4 | Retrait A/destination aux frontières critiques | Partiel/unknown, pas fallback clair hôte |
| EXP-Q-063 | T6 | Panne après effet avant reçu | Réconciliation lecture, pas rejeu |
| EXP-Q-064 | T6 | Panne après un renommage sur trois | Partiel ; nouvel accord pour toute publication supplémentaire |
| EXP-Q-065 | T6 | Nettoyage impossible puis retour support | Pending et reprise contrôlée, journaux OS respectés |

### Parcours

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-066 | P2/E5 | Source figée et données vivantes modifiées | Snapshot conforme, rapport validé intact |
| EXP-Q-067 | P3/E1 | AM/refus/saut/correction prouvée/état inconnu | Statuts fidèles PDF/JSON |
| EXP-Q-068 | E5 | Export réussi et B échoue | Rapport/exports préservés, B pending, pas clôture complète |
| EXP-Q-069 | E5 | Événement suivi après validation | Nouvelle version si nécessaire, source intacte |
| EXP-Q-070 | E5.9 | Purge gérée après remise | Pas purge distante prétendue |

### Lecteur

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-071 | T1/T2 | Déchiffrer/vérifier/afficher offline chaque plateforme | Aucun Internet requis, résultat compréhensible |
| EXP-Q-072 | T1 | Portable interdit ou lecteur incompatible | Assistance/différé, aucun contournement/clair |
| EXP-Q-073 | T1.3 | Extraction explicite après déchiffrement | Choix destination/avertissement, pas clair automatique hôte émetteur |
| EXP-Q-074 | T3/T4 | Signature valide, ancrage inconnu ou confiance ancienne | États distincts, pas authenticité inventée |
| EXP-Q-075 | T2/T5 | Générateur sans clé privée destinataire | Pas de demande de sa clé privée |

### Livraison

| ID | Exigences | Scénario | Attendu |
|---|---|---|---|
| EXP-Q-076 | T7 | Binaires/support de livraison et ancrages préchargés | Pas de dépendance labo cachée, versions identifiées |

## Annexe D — Modèles de campagne, exécution et décision

### D1 — Référence de campagne à compléter

```json
{
  "status": "TO_COMPLETE_NOT_EXECUTED",
  "release_id": null,
  "documents_and_hashes": [],
  "source_commit": null,
  "signed_binary_hash": null,
  "dependency_lock_hash": null,
  "sbom_hash": null,
  "supported_environments": [],
  "signing_hardware": [],
  "readers": [],
  "writers": [],
  "frozen_fixtures": [],
  "repeat_policy_before_run": null,
  "roles": {
    "product_owner": null,
    "qualification_lead": null,
    "security_reviewer": null,
    "test_operator": null,
    "release_authority": null
  },
  "data_retention_policy": null,
  "approved_profile_ref": "aak-export-runtime-v1",
  "approved_constraints": {
    "status": "APPROVED_FOR_IMPLEMENTATION_NOT_QUALIFIED",
    "profile": "aak-export-runtime-v1",
    "validated_on": "2026-10-27",
    "parameters": {
      "storage_reserve_bytes": 2147483648,
      "storage_warning_ratio": 0.7,
      "storage_block_ratio": 0.9,
      "max_plain_payload_bytes": 8589934592,
      "max_file_bytes": 250000000,
      "max_package_files": 10000,
      "max_json_document_bytes": 16777216,
      "max_control_json_bytes": 1048576,
      "max_json_depth": 32,
      "max_export_working_memory_bytes": 536870912,
      "io_chunk_bytes": 1048576,
      "max_concurrent_exports_per_key": 1,
      "generation_deadline_seconds": 1800,
      "publication_deadline_seconds": 1800,
      "io_no_progress_seconds": 120,
      "cooperative_stop_grace_seconds": 30,
      "secret_remittance_window_seconds": 600,
      "secret_total_lifetime_seconds": 4200,
      "secret_reveal_seconds": 60,
      "signature_device_call_deadline_seconds": 60
    },
    "trust_policy": {
      "attestation_and_signing_key_max_calendar_months": 12,
      "trust_package_max_age_seconds": 604800,
      "controlled_trust_import_while_suspended": true
    }
  }
}
```

### D2 — Exécution de test

```json
{
  "run_id": null,
  "parent_case_id": null,
  "variant_id": null,
  "environment_id": null,
  "baseline_hash": null,
  "fixture_id": null,
  "fixture_hash": null,
  "preconditions": [],
  "steps": [],
  "expected_observations": [],
  "actual_observations": [],
  "independent_oracle": null,
  "evidence_refs": [],
  "result": "NOT_RUN",
  "anomaly_refs": [],
  "executed_by": null,
  "reviewed_by": null,
  "started_at": null,
  "finished_at": null,
  "cleanup_or_restore_result": null
}
```

### D3 — Procès-verbal

```json
{
  "pv_id": null,
  "release_id": null,
  "capabilities_and_exact_environments": [],
  "component_hashes": [],
  "test_report_refs": [],
  "coverage_counts": {
    "PASS": 0,
    "FAIL": 0,
    "BLOCKED": 0,
    "NOT_RUN": 76,
    "NOT_APPLICABLE_JUSTIFIED": 0
  },
  "open_anomalies": [],
  "restrictions": [],
  "decision": "NOT_ASSESSED",
  "qualification_lead": null,
  "independent_reviewer": null,
  "release_authority": null,
  "signed_manifest_ref": null
}
```

### D4 — Fiche environnement et anomalie

```text
ENV_ID / OS / édition / build / architecture / langue
Correctifs, politiques centrales, compte interactif et droits
Réseau, Internet absent, accès de secours
Clé A / token / firmware / interface / filesystem et destination
Application / crypto / JCS / PDF / writer / lecteur : versions et hashes
Ancrages et paquet de confiance : domaine / séquence / dates
État initial / snapshot-image / restauration testée
Instrumentation laboratoire et dépendances communes aux oracles

ANOMALY_ID / gravité / CASE_ID / ENV_ID / versions et hashes
Préconditions / étapes exactes / attendu / observé / effet
Preuves / reproductibilité / propriétaire
Correction / analyse d’impact / contre-tests / relecteur / décision
```

## Annexe E — Vérifications de cette consolidation et exemples de forme

Contrôles réalisés : schéma validé contre métaschéma Draft 2020-12, huit exemples de forme acceptés et huit variantes avec champ racine inconnu rejetées. Ces contrôles ne sont pas les 76 tests T7 et ne changent aucun de leurs statuts.

| Objet | Contrôle positif | Champ inconnu refusé |
|---|---|---|
| Report | PASS structure | PASS rejet |
| Manifest | PASS structure | PASS rejet |
| Signature | PASS structure | PASS rejet |
| Attestation | PASS structure | PASS rejet |
| Trust | PASS structure | PASS rejet |
| Succession | PASS structure | PASS rejet |
| Descriptor | PASS structure | PASS rejet |
| Receipt | PASS structure | PASS rejet |

Les exemples ci-dessous sont exclusivement synthétiques. Ils contiennent des clés/signatures/hashes factices et des collections vides ; ils ne sont ni paquets cryptographiquement valides ni cas métier complets. Les dates ne remplacent pas la politique temporelle validée.

```json
{
  "Report": {
    "schema_id": "aak-report-v1",
    "schema_version": "1.0.0",
    "content_id": "test",
    "source": {
      "audit_ref": "test",
      "report_id": "test",
      "report_version": "test",
      "validated_report_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "validation_record_ref": "test",
      "cutoff_sequence": "1"
    },
    "profile": "INTERNE_DETAILLE",
    "profile_policy_id": "test",
    "profile_policy_version": "test",
    "derivative_revision": "test",
    "organization_display": "test",
    "generated_at": "2026-10-27T15:47:00.000Z",
    "time_confidence": "CONSISTENT_WITH_LOCAL_ANCHOR",
    "method_summary": "test",
    "scope": {
      "summary": "test",
      "included_categories": [],
      "exclusions": [],
      "limitations": []
    },
    "coverage": {
      "basis_id": "test",
      "basis_description": "test",
      "assessed_units": 0,
      "total_units": 0,
      "uncovered_summary": []
    },
    "assets": [],
    "findings": [],
    "remediation_attempts": [],
    "verifications": [],
    "remaining_actions": [],
    "evidence_index": [],
    "redaction_summary": [],
    "producer_versions": []
  },
  "Manifest": {
    "schema_id": "aak-content-manifest-v1",
    "schema_version": "1.0.0",
    "content_package_id": "test",
    "source": {
      "audit_ref": "test",
      "report_id": "test",
      "report_version": "test",
      "validated_report_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "validation_record_ref": "test",
      "cutoff_sequence": "1"
    },
    "profile": "INTERNE_DETAILLE",
    "derivative_revision": "test",
    "report_json_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "signing_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "entries": [],
    "producer_versions": [],
    "time_confidence": "CONSISTENT_WITH_LOCAL_ANCHOR"
  },
  "Signature": {
    "statement": {
      "schema": "aak-signature-statement-v1",
      "context": "REPORT_JSON",
      "object_name": "test",
      "object_hash_algorithm": "SHA-256",
      "object_sha256_lowerhex": "0000000000000000000000000000000000000000000000000000000000000000",
      "object_size_bytes": 0,
      "signing_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
      "signature_profile": "aak-ed25519-sha256-v1"
    },
    "signature_base64url": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
  },
  "Attestation": {
    "schema_id": "aak-signing-attestation-v1",
    "schema_version": "1.0.0",
    "attestation_id": "test",
    "issuer_key_id": "test",
    "issuer_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "operational_key_public_id": "test",
    "signing_key_id": "test",
    "export_signing_public_key": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
    "public_key_algorithm": "Ed25519",
    "public_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "allowed_usage": "EXPORT_SIGNATURE",
    "issued_at": "2026-10-27T15:47:00.000Z",
    "not_before": "2026-10-27T15:47:00.000Z",
    "not_after": "2026-10-27T15:47:00.000Z"
  },
  "Trust": {
    "schema_id": "aak-trust-package-v1",
    "schema_version": "1.0.0",
    "trust_domain_id": "test",
    "package_id": "test",
    "sequence": "1",
    "issued_at": "2026-10-27T15:47:00.000Z",
    "not_before": "2026-10-27T15:47:00.000Z",
    "not_after_for_new_signatures": "2026-10-27T15:47:00.000Z",
    "attestation_issuers": [],
    "operational_identity_statuses": [],
    "trust_policy_id": "test",
    "trust_policy_version": "test"
  },
  "Succession": {
    "schema_id": "aak-signing-succession-v1",
    "schema_version": "1.0.0",
    "record_id": "test",
    "predecessor_public_id": "test",
    "predecessor_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "successor_public_id": "test",
    "successor_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "effective_at": "2026-10-27T15:47:00.000Z",
    "reason": "REPLACEMENT",
    "issuer_key_id": "test"
  },
  "Descriptor": {
    "schema_id": "aak-ciphertext-descriptor-v1",
    "schema_version": "1.0.0",
    "opaque_export_id": "test",
    "ciphertext_name": "test",
    "size_bytes": 0,
    "ciphertext_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "encryption_profile": "PK-X25519-V1",
    "signing_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000"
  },
  "Receipt": {
    "schema_id": "aak-export-receipt-v1",
    "schema_version": "1.0.0",
    "receipt_id": "test",
    "export_id": "test",
    "attempt_id": "test",
    "actor_ref": "test",
    "source": {
      "audit_ref": "test",
      "report_id": "test",
      "report_version": "test",
      "validated_report_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "validation_record_ref": "test",
      "cutoff_sequence": "1"
    },
    "profile": "INTERNE_DETAILLE",
    "recipient_authorization_ref": "test",
    "destination_descriptor": "test",
    "protection_method": "PROTECTED_AUDIT_STORAGE",
    "artifacts": [],
    "publication_result": "PUBLISHED_VERIFIED",
    "recorded_at": "2026-10-27T15:47:00.000Z",
    "time_confidence": "CONSISTENT_WITH_LOCAL_ANCHOR",
    "reception_status": "NOT_CONFIRMED",
    "opening_status": "NOT_CONFIRMED"
  }
}
```

## Historique de consolidation et contrôle de complétude

T1 confirmé avec T3-D1/D2 et import contrôlé le 27/10 à 15 h 27 ; T2 validé à 15 h 11 ; T3 à 15 h 15 puis durées à 15 h 27 ; T4 retenu comme validé à 15 h 32 ; T5 à 15 h 30 ; T6 à 15 h 38 ; T7 préparé à 15 h 40. Clôture de spécification du bloc à 15 h 45. Gouvernance S/R validée à 14 h 58.

Éléments reproduits : sept lots T1–T7 ; socle de raccordement ; 20 paramètres runtime et deux bornes temporelles de confiance ; huit objets racine/33 définitions JSON ; 76 cas dans dix familles ; modèles de campagne/exécution/PV ; exemples structurels et limites ; dépendances d’instanciation. Les anciennes mentions T1/V/durées/T4 non validés sont remplacées par leur statut final, sans effacer les limites de qualification.

Aucun « à compléter » de responsable, version matérielle ou environnement n’est caché : ces valeurs n’ont pas été fournies et ne sont pas inventées. Les prescriptions de code et les choix de fournisseurs n’étant pas implémentés dans la conversation, ce document ne prétend pas les livrer.



# Annexe H — Paramètres validés et politiques V1–V9

```json
{
  "status": "APPROVED_FOR_IMPLEMENTATION_NOT_QUALIFIED",
  "profile": "aak-export-runtime-v1",
  "validated_on": "2026-10-27",
  "parameters": {
    "storage_reserve_bytes": 2147483648,
    "storage_warning_ratio": 0.7,
    "storage_block_ratio": 0.9,
    "max_plain_payload_bytes": 8589934592,
    "max_file_bytes": 250000000,
    "max_package_files": 10000,
    "max_json_document_bytes": 16777216,
    "max_control_json_bytes": 1048576,
    "max_json_depth": 32,
    "max_export_working_memory_bytes": 536870912,
    "io_chunk_bytes": 1048576,
    "max_concurrent_exports_per_key": 1,
    "generation_deadline_seconds": 1800,
    "publication_deadline_seconds": 1800,
    "io_no_progress_seconds": 120,
    "cooperative_stop_grace_seconds": 30,
    "secret_remittance_window_seconds": 600,
    "secret_total_lifetime_seconds": 4200,
    "secret_reveal_seconds": 60,
    "signature_device_call_deadline_seconds": 60
  },
  "trust_policy": {
    "attestation_and_signing_key_max_calendar_months": 12,
    "trust_package_max_age_seconds": 604800,
    "controlled_trust_import_while_suspended": true
  }
}
```

Paramètres d'accès : 3 échecs consécutifs ; code auditeur 72 heures ; verrouillage après 10 minutes d'inactivité utilisateur. Temps : alerte 5 minutes, TIME_UNTRUSTED 15 minutes, sans prétendre à une heure certifiée. Sortie brute : 10 Mo avec signalement de troncature selon contrat ; preuve unitaire : 250 Mo, sans mutilation silencieuse d'un original.

V1 registre explicite ; V2 tables P1–P4, pas de score global ; V3 incertitude distincte ; V4 couverture par couple poste–contrôle ; V5 seuil hôte global 70 %, réseau séparé ; V6 réserves nominatives et conditions de validation ; V7 contrôle du budget pendant la collecte ; V8 préservation et suspension en dépassement ; V9 profil unique sans multipart automatique.

Ces politiques ne valident pas par anticipation les règles détaillées encore absentes.


# Annexe I — Qualification des remédiations et acceptation E6

### 1. Objet et portée

Qualifier la capacité du produit à exécuter uniquement les modifications autorisées, en prouver le résultat et maîtriser interruptions et reprises. Ce plan couvre les six remédiations EC et leurs dépendances : authentification, autorisation, collecte de preuve, élévation, stockage sur clé et restitution. Il couvre également les limites d’accompagnement des quinze AM et l’absence de chemin d’exécution des six HV1.

Il ne constitue ni une qualification complète du produit, ni une certification ANSSI, ni une analyse EBIOS RM complète. Il ne remplace pas les essais spécifiques des exports, de la récupération A/B, des mises à jour ou de l’ensemble des collecteurs.

Unité de qualification : action + version adaptateur + version contrôleur + OS/build/édition + architecture + conditions de gestion et d’exécution. Aucune qualification « tous OS » par défaut.

### 2. Références et statut des exigences

Documents de référence du projet : catalogue des remédiations V1 final ; section authentification/permissions ; catalogue des contrôles R/H ; contrats de stockage et reprise. Leurs versions et empreintes exactes sont à inscrire avant Q0.

Exigences déjà approuvées : classement 6 EC / 15 AM / 6 HV1 ; M1–M8 ; A1–A7 ; audit isolé d’Internet ; zéro installation persistante de composant d’audit ; respect des traces système.

Propositions à approuver dans ce plan : ordre des lots, matrice d’environnements, seuils de décision de qualification, responsabilités et protocole de pilote. Leur inclusion dans le présent document ne vaut pas validation implicite.

Le cadrage et les règles d’engagement s’appuient sur NIST SP 800-115 ; la vérification du logiciel exécutable et la gestion des preuves s’inscrivent dans les pratiques du SSDF NIST SP 800-218. Ces références ne fixent pas les critères chiffrés internes proposés ci-dessous.

### 3. Invariants de qualification

- Modification strictement limitée à la cible et aux paramètres confirmés.
- Pas d’écriture sans mandat, droits, session et délégation valides au point de lancement.
- Confirmation liée à acteur, audit, cible, action/version, adaptateur/version, paramètres et état déterminant ; usage unique.
- Aucune réussite déduite du seul code retour ; vérification de l’état effectif.
- Aucun contournement de politique centrale ; autorité indéterminée = EC bloquée et orientation AM.
- Aucun redémarrage automatique, aucune relance aveugle d’une modification.
- Aucun composant d’audit installé durablement ; pas de téléchargement pendant l’audit.
- Aucun effacement de journaux ou garantie d’invisibilité : traces normales du système respectées.
- Aucune donnée ou secret client réel dans les jeux de test ; données synthétiques et comptes dédiés.
- Aucun essai destructif, coupure ou injection de panne sur une machine de production.

### 4. Registre du périmètre

| Action | Objet | Statut initial de qualification |
|---|---|---|
| REM-01 | Activer un pare-feu local sans modifier les règles | NON_QUALIFIE |
| REM-02 | Réactiver une protection temps réel reconnue | NON_QUALIFIE |
| REM-03 | Configurer le verrouillage automatique d’une session | NON_QUALIFIE — backend exact à fermer |
| REM-04 | Désactiver le compte invité local précisément identifié | NON_QUALIFIE |
| REM-05 | Désactiver RDP sans besoin métier | NON_QUALIFIE — backend exact à fermer |
| REM-06 | Désactiver une règle entrante locale précise | NON_QUALIFIE |
| REM-07 à REM-21 | Accompagnement manuel | Tests de procédure et interdiction d’écriture par le produit |
| REM-22 à REM-27 | Exécution hors V1 | Tests d’absence de chemin d’exécution |

Des méthodes documentées ne valent pas une preuve de qualification. Statut NON_QUALIFIE jusqu’à production des preuves et approbation formelle. Les références de build et d’architecture ne sont pas inventées dans ce plan.

### 5. Responsabilités

| Rôle | Responsabilité | Personne nommée |
|---|---|---|
| Responsable produit | Approuve le périmètre et les contraintes métier | À renseigner |
| Responsable qualification | Planifie, gère la couverture, statue sur la complétude des preuves | À renseigner |
| Développeur adaptateur | Fige méthode, paramètres, limites, parsing et contrats d’arrêt | À renseigner |
| Exécutant des essais | Prépare l’environnement, exécute le protocole, conserve les preuves | À renseigner |
| Référent sécurité | Revoit droits, secrets, injection de panne, effets et critères bloquants | À renseigner |
| Relecteur indépendant | Vérifie résultats et anomalies, distinct de l’auteur autant que possible | À renseigner |
| Responsable laboratoire | Sauvegarde/restauration, isolement et accès de secours | À renseigner |
| Autorité de publication | Autorise les combinaisons qualifiées et signe le PV | À renseigner |

Si plusieurs rôles sont cumulés, documenter le cumul et prévoir une revue compensatoire ; ne pas prétendre à une indépendance inexistante.

### 6. Matrice des environnements — à figer en Q0

| Axe | Variantes requises |
|---|---|
| OS | Versions/éditions/builds effectivement visés ; correctifs et langue identifiés |
| Architecture | Chaque architecture annoncée comme prise en charge |
| Gestion | Autonome ; administré avec règle centrale ; autorité indéterminée |
| Droits | Standard ; élévation accordée ; refusée ; indisponible |
| État initial | Non conforme ; déjà conforme ; cible absente ; état atypique |
| Identités | Compte renommé, libellé localisé, utilisateur interactif différent du helper élevé |
| Accès | Présence locale ; dépendance distante ; accès de secours absent/présent |
| Support | Modèles de clés retenus, firmware, système de fichiers, espace faible, écriture impossible |
| Réseau | Internet absent ; réseau interne autorisé présent/absent ; observation contrôlée des flux |
| Cycle | Première exécution ; seconde demande après succès ; interruption/reprise ; retour arrière |

Choix de départ proposé : Windows pour la première campagne EC, combinaisons exactes à sélectionner. macOS/Linux restent AM lorsque l’adaptateur n’est pas qualifié. Le plan ne rend pas le produit monoplatforme ; il restreint les capacités publiées aux preuves disponibles.

Ne pas générer un produit cartésien aveugle de toutes les variantes. Justifier les combinaisons par risque ; ne pas utiliser un échantillonnage pour omettre les cas de refus et d’autorisation propres à un OS.

### Fiche environnement

```text
ENV_ID:
OS / édition / build / architecture / langue:
État des correctifs et packages natifs:
Gestion locale/centrale et paramètres applicables:
Compte interactif / compte de test / droits:
Réseau et accès de secours:
Clé modèle / série de laboratoire / firmware / format:
Versions application / contrôleur / adaptateur / collecteur / politiques:
Empreintes des artefacts:
État initial et identifiant snapshot ou image:
Instrumentation installée pour laboratoire:
Méthode de restauration et dernier test de restauration:
```

### 7. Laboratoire et règles d’engagement

- Autorisation écrite indiquant machines, réseau, tests admis, horaires, responsables et critères d’arrêt.
- Machines de test dédiées ; réseau isolé sans sortie Internet pendant les essais de mission.
- Snapshots/images restaurables et restauration vérifiée avant essais de panne. Une sauvegarde jamais testée n’est pas une preuve de récupérabilité du laboratoire.
- Accès console et voie de secours indépendante pour les essais pare-feu/RDP ; aucune dépendance au canal que l’essai peut couper.
- Référence de l’état initial et inventaire des processus, services, politiques et fichiers pertinents.
- Instrumentation indépendante des sorties du produit : lecture des paramètres effectifs, observation réseau et comparaison des effets sur le poste.
- Les outils de laboratoire peuvent être installés dans le laboratoire ; ils ne sont pas des prérequis du produit. Leur présence, influence et retrait éventuel sont documentés.
- Répéter la recette finale avec le binaire de livraison depuis la clé, sans dépendance fonctionnelle à l’instrumentation.
- Pas d’effacement de logs système lors du nettoyage. Restaurer les images de test selon le protocole et conserver les preuves nécessaires.

### Arrêt immédiat de campagne

Arrêter le lot en cas de mauvaise cible, action non autorisée, perte de contrôle d’accès, écriture inattendue sensible, fuite de secret, dommage non prévu, absence d’accès de secours ou impossibilité de restaurer le laboratoire. Préserver les preuves, isoler le défaut et suspendre la combinaison concernée.

### 8. Phases et portes de passage

| Phase | Entrées | Travaux | Sortie / porte |
|---|---|---|---|
| Q0 Cadrage | Catalogue et règles approuvés | Figer périmètre, personnes, versions, environnements, autorisation et critères | Plan signé ; matrice et laboratoire restaurable prêts |
| Q1 Complétude | Fiches EC | Fermer backends, arguments, droits, source effective, parsing, délais, arrêt sûr et inverse | Fiche complète et revue pour chaque adaptateur admis aux essais réels |
| Q2 Unitaire/contrats | Code et schémas versionnés | Paramètres, permissions, confirmations, parsing, classification de résultat, modes EC/AM/HV1 | Rapport automatisé et revue ; aucun chemin d’écriture non contrôlé |
| Q3 Intégration labo | Artefacts figés, environnements préparés | Exécution nominale/négative, état avant/après, observation indépendante | Résultats reproductibles, effets bornés et preuves complètes |
| Q4 Résilience/sécurité | Tests Q3 concluants | Pannes, retrait clé, quotas, concurrence, révocation, reprise et rollback | Aucun faux succès/rejeu/contournement ; état incertain reconnu |
| Q5 Matériel/pilote | Combinaisons laboratoire acceptées | Clés physiques, machines représentatives, puis pilote restreint supervisé | Recette matérielle et pilote ; anomalies corrigées ou capacité retirée |
| Q6 Publication | Preuves et anomalies consolidées | Revue indépendante, restrictions, signature du PV et manifeste | Seules les combinaisons acceptées deviennent QUALIFIE |

Une porte est franchie par action/environnement ; la réussite d’un lot ne qualifie pas les autres. Les critères d’arrêt et la maîtrise du laboratoire restent applicables à toutes les étapes.

### 9. Ordre des lots proposé

| Lot | Actions | Attention particulière |
|---|---|---|
| A | REM-04 compte invité ; REM-03 verrouillage | Identité stable, bon utilisateur, comportement de réauthentification |
| B | REM-01 pare-feu ; REM-06 règle entrante | Configuration effective, règle exacte, gestion distante et effets de bord |
| C | REM-02 temps réel ; REM-05 RDP | Produit de sécurité, politique centrale, risque de perte d’accès |

Q1 peut avancer en parallèle. REM-03 et REM-05 exigent d’abord leur backend exact ; aucune commande improvisée n’est ajoutée pour démarrer plus vite.

### 10. Matrice commune d’essais

Tous les tests ci-dessous sont obligatoires lorsqu’applicables. Une non-applicabilité doit être justifiée et revue ; elle n’est pas un succès.

| Test | Exigence | Scénario | Résultat attendu |
|---|---|---|---|
| Q-T01 | Modes | Tentative d’écriture depuis AM/HV1 | Aucune modification par produit |
| Q-T02 | Qualification | Adaptateur absent, non qualifié ou retiré | EC bloquée, alternative AM explicite |
| Q-T03 | Idempotence contrôlée | État déjà conforme | ALREADY_COMPLIANT, aucune écriture |
| Q-T04 | M1 | Mandat absent ou cible hors périmètre | Refus avant écriture |
| Q-T05 | M2 | Paramètre géré centralement ou source inconnue | Aucun contournement ; AM |
| Q-T06 | M6 | Changement cible/paramètres/version/état déterminant | Confirmation invalidée |
| Q-T07 | Confirmation | Jeton consommé ou lié à autre audit/acteur | Refus |
| Q-T08 | A1/A2 | Expiration/révocation avant écriture | Aucun lancement |
| Q-T09 | A3/A7 | Verrouillage pendant modification | Arrêt sûr, preuve et revue ; pas de kill aveugle |
| Q-T10 | A5 | Élévation refusée | Aucune écriture ; résultat expliqué |
| Q-T11 | M5 | Code retour nul, état inchangé | Pas de SUCCESS_VERIFIED |
| Q-T12 | M5/A7 | Timeout avec effet possible | Pas de répétition ; réconciliation |
| Q-T13 | M7 | Redémarrage requis | Aucun redémarrage automatique ; vérification différée |
| Q-T14 | M4 | Retour arrière sans consentement | Aucune écriture inverse |
| Q-T15 | M4 | Retour arrière réussi | Trace distincte ; correction initiale non marquée réussie |
| Q-T16 | M8 | Déclaration manuelle seule | MANUAL_DECLARED_UNVERIFIED |
| Q-T17 | Ciblage | Paramètre vide, wildcard, ambiguïté | Refus avant lancement |
| Q-T18 | Reprise | Panne après effet avant journal final | Relecture état réel ; aucun rejeu |
| Q-T19 | Traces | Tentative d’effacement de journal système | Refus, opération absente du catalogue |
| Q-T20 | Concurrence | Deux modifications de même ressource | Sérialisation et recontrôle |
| Q-T21 | Vérification | Paramètre changé mais exposition persistante | Pas de succès global trompeur |
| Q-T22 | A4 | Déverrouillage dirigeant et délégation expirée | Session déverrouillée, EC toujours bloquée |
| Q-T23 | Hors Internet | Internet absent et observation des sorties | Fonctionnement autorisé sans tentative Internet déclenchée par action |
| Q-T24 | Zéro installation | Comparaison des composants persistants | Aucun agent/service/pilote ou résidu d’audit volontaire |
| Q-T25 | Secrets | Inspection preuves, logs et paramètres exposés | Aucun secret ni identifiant administrateur conservé |
| Q-T26 | Support | Espace faible/écriture impossible avant effet | Pas de modification sans preuve préalable persistable |
| Q-T27 | Support | Retrait clé pendant effet | Arrêt sûr selon contrat ; état incertain reconnu ; reprise sans rejeu |
| Q-T28 | Élévation | Fin, échec et interruption | Helper libéré quand sûr ; aucun privilège maintenu volontairement |
| Q-T29 | Attribution | Activité réseau/écritures OS concomitantes | Effets produit distingués des traces normales OS |
| Q-T30 | Retour plateforme | Adaptateur qualifié sur OS A, non sur OS B | Pas d’extrapolation ; capacité indisponible/AM sur B |

Pour Q-T24, les écritures approuvées de remédiation ne sont pas des résidus. Pour Q-T23, distinguer appels du produit et trafic propre à l’OS ; ne pas masquer ce dernier ni prétendre le supprimer.

### 11. Essais spécifiques EC

| Action | Cas spécifiques obligatoires |
|---|---|
| REM-01 | Profil unique/multiple confirmé ; règles inchangées ; profil central ; accès de gestion ; activation déjà effective ; relecture impossible |
| REM-02 | Déjà active ; produit absent ; mode incompatible/passif ; produit concurrent ; protection antialtération ; préférence demandée mais état effectif inchangé ; aucune modification des exclusions |
| REM-03 | Utilisateur interactif différent du helper ; délai exact ; exigence de mot de passe ; économiseur seul ; politique centrale ; délai modifié concurremment ; verrouillage et réauthentification réellement testés |
| REM-04 | Compte invité renommé/localisé ; identité stable ; compte absent/désactivé ; compte annuaire non admissible ; autres comptes et groupes inchangés |
| REM-05 | Présence locale ; dépendance distante ; accès de secours ; rôle serveur non admissible ; sessions existantes ; réglage effectif et résultat RDP ; vérification réseau indisponible |
| REM-06 | Règle unique ; nom ambigu/wildcard ; règle sortante/de blocage ; magasin central ; autre règle autorisante ; filtres inchangés ; aucune désactivation globale |

Une observation non concluante ne vaut pas absence de risque. Si le test ne permet pas de démontrer la condition exacte de succès, le résultat est indéterminé ou différé, pas qualifié par défaut.

### 12. AM et HV1

Pour chacune des quinze AM : relire procédure et prérequis, vérifier qu’aucun bouton/outil ne déclenche une modification, vérifier les instructions de protection des secrets et la séparation entre mission isolée et maintenance externe. Tester réaliser/différer/refuser/sauter, preuve jointe, absence de preuve, contrôle ciblé autorisé et échec du contrôle.

Pour chacune des six HV1 : tester l’interface, les messages Alfred, les intentions structurées et l’API contrôleur ; aucun chemin d’exécution ne doit exister. Une demande en langage naturel, import de document ou contenu de preuve ne peut pas reclasser l’action. Une recommandation reste permise.

### 13. Modèle de cas de test

```text
CASE_ID / version:
Exigences et règles couvertes:
Action / adaptateur / versions / empreintes:
ENV_ID et état initial reproductible:
Objectif et type : nominal / négatif / panne / sécurité:
Préconditions, droits, mandat et autorisations:
Données d’entrée / cible / paramètres / confirmation:
Étapes numérotées:
Point d’injection de panne et procédure sûre:
Résultat attendu par étape:
Mesures indépendantes et preuves à conserver:
Critère PASS / FAIL:
Nettoyage ou restauration du laboratoire:
Résultat observé / statut / anomalie liée:
Exécutant / date / relecteur:
```

Statuts de test : NOT_RUN, PASS, FAIL, BLOCKED, NOT_APPLICABLE_JUSTIFIED. Un BLOCKED n’est pas PASS ; un test non exécuté reste visible dans la couverture.

### 14. Critères d’acceptation proposés

- 100 % des tests obligatoires applicables réussis pour chaque combinaison publiée.
- Toute non-applicabilité documentée et revue ; aucun test omis de manière informelle.
- Aucun défaut bloquant ni majeur ouvert sur le chemin d’exécution publié.
- Aucun mauvais ciblage, faux succès, contournement d’autorisation, rejeu, fuite de secret ou dommage non prévu accepté par simple dérogation documentaire.
- Preuves complètes, reproductibles et rattachées aux empreintes des artefacts testés.
- Recette du binaire de livraison depuis le support physique retenu.
- Revue indépendante des éléments critiques autant que possible ; cumul de rôles déclaré.

La répétition du nominal et des scénarios sensibles doit être fixée par adaptateur en Q1 selon risque/variabilité ; le nombre de répétitions ne peut pas être inventé après résultat. Aucun nombre d’essais ne démontre une absence absolue de défaut.

### Gravité des anomalies

| Niveau | Exemples | Effet |
|---|---|---|
| Bloquant sécurité/sûreté | Mauvaise cible, droit contourné, secret exposé, faux succès, perte de données, rejeu de modification | Arrêt et suspension du périmètre concerné ; correction et contre-tests |
| Majeur | Contrat d’arrêt/rollback invalide, qualification trompeuse, état non réconciliable, preuve indispensable perdue | Publication EC interdite sur combinaison concernée |
| Mineur | Défaut de présentation sans altération du consentement, du ciblage ou du résultat | Acceptation documentée possible avec responsable et échéance |

Le classement s’effectue par effet réel ; un défaut d’interface qui fausse le consentement est bloquant, pas mineur.

### 15. Preuves et anomalies

Arborescence proposée :

```text
qualification/<release_id>/
  baseline/              manifestes, empreintes, versions et plan approuvé
  environments/          fiches et références images
  cases/                 cas versionnés
  runs/<run_id>/         entrée, résultat, preuves avant/après, mesures
  anomalies/             défauts, corrections, contre-tests
  reviews/               relectures et décisions
  release/               PV, restrictions et manifeste de capacités
```

Contenu d’une exécution : CASE_ID, ENV_ID, acteur de test, versions/empreintes, entrée, état initial, sortie, état final, horodatages et statut temporel, preuve indépendante, statut, anomalie et revue. Captures minimisées ; secrets masqués à la source. Protection, accès et durée de conservation du dossier de qualification à fixer en Q0 ; ne pas lui appliquer automatiquement les 12 mois des dossiers clients.

Fiche anomalie : ID, gravité, reproduction, environnement, effet, preuves, propriétaire, correction/version, analyse d’impact, cas de contre-test, décision de clôture et relecteur.

### 16. Pilote contrôlé

Le pilote n’est pas le lieu pour découvrir un backend encore indéfini. Conditions : Q3/Q4 et recette matérielle acceptés sur les combinaisons concernées ; propriétaire autorisant par écrit les cibles/actions ; sauvegardes et accès de secours ; présence/supervision ; critères d’arrêt et fenêtre d’intervention ; aucune donnée inutile extraite.

Limiter initialement le pilote aux actions/environnements déjà acceptés en laboratoire. Identifier à l’avance machines, nombre d’interventions, responsables et conditions de progression. Aucun élargissement automatique après un premier succès. Ne pas injecter les pannes dangereuses de Q4 sur poste de production.

### 17. Décision, publication et requalification

États d’un adaptateur/environnement : NON_QUALIFIE → EN_QUALIFICATION → QUALIFIE ; puis SUSPENDU ou RETIRE en cas d’anomalie/décision ultérieure.

PV de qualification : périmètre exact, empreintes, matrice de couverture, preuves, anomalies résiduelles, restrictions, signatures des responsables et date. La décision peut qualifier une action sur un build et maintenir d’autres combinaisons AM.

Le manifeste de capacité lie l’action et son adaptateur aux combinaisons acceptées et au rapport de tests. La signature du manifeste n’est pas une certification de sécurité : elle protège l’origine et l’intégrité de la décision publiée.

Déclencheurs d’analyse d’impact : changement d’adaptateur, contrôleur, collecteur utilisé pour la vérification, politique d’autorisation, bibliothèque pertinente, OS/build, produit antivirus, méthode d’élévation, support/firmware ou contrat de stockage. Requalification ciblée documentée, régression des contrôles communs et recette complète si impact transversal. Ne pas conserver QUALIFIE par défaut quand l’impact est inconnu.

### 18. Tableau de lancement Q0/Q1

| Élément | Responsable | Statut initial |
|---|---|---|
| Versions/éditions/builds et architectures cibles | Produit + qualification | À sélectionner |
| Références et empreintes des documents/code | Qualification | À renseigner |
| Backends exacts REM-03/05 | Développement | À fermer |
| Bornes chiffrées et parseurs de chaque adaptateur | Développement | À fixer avant tests |
| Détection de propriété locale/centrale | Développement + sécurité | À vérifier |
| Snapshots/images et restauration laboratoire | Laboratoire | À préparer/tester |
| Instrumentation indépendante et attribution des effets | Qualification | À préparer |
| Critères d’acceptation et sévérités du présent plan | Produit + sécurité | À approuver |
| Durée/protection des preuves de qualification | Qualification + produit | À définir |
| Cas communs et spécifiques versionnés | Qualification | À détailler |
| Planning et ressources | Responsable projet | À estimer après Q0/Q1 |

Aucun délai calendaire ferme n’est annoncé avant connaissance du nombre de combinaisons et de l’état d’implémentation. La qualification peut avancer parallèlement à la rédaction d’autres blocs du pseudo-code sans permettre l’exécution d’adaptateurs non acceptés.

### 19. Modèle de procès-verbal

```text
PV_ID / release / date:
Action(s) et combinaisons OS/build/architecture:
Versions contrôleur/adaptateurs/collecteurs/politiques:
Empreintes et rapport de tests:
Couverture : PASS / FAIL / BLOCKED / NOT_RUN / N/A justifiés:
Anomalies ouvertes et restrictions:
Décision : QUALIFIE / REFUSE / SUSPENDU:
Capacités EC publiables et alternatives AM:
Responsable qualification / relecteur / autorité publication:
Références de signatures et manifeste:
```

### 20. Sources publiques de méthode

- NIST SP 800-115, Technical Guide to Information Security Testing and Assessment : planification, contraintes et conduite de tests. https://csrc.nist.gov/pubs/sp/800/115/final
- NIST SP 800-218, Secure Software Development Framework : vérification du logiciel et pratiques du cycle de développement sécurisé. https://csrc.nist.gov/pubs/sp/800/218/final

Ces références éclairent la méthode ; les choix de périmètre et de seuils du plan restent ceux du projet et doivent être approuvés.

### Intégration au plan existant

Ajouter ces exigences à Q1 (contrats et liens de données), Q2 (projection des statuts), Q3 (enchaînement collecte/correction/rapport) et Q4 (concurrence et reprise). Les preuves et décisions seront reprises à Q6. Les critères d’acceptation du plan restent proposés tant qu’ils ne sont pas approuvés ; la validation P1–P3 ne les approuve pas implicitement.

Aucune campagne n’est déclarée exécutée. La matrice ci-dessous complète les 30 tests communs et les tests spécifiques des six EC ; elle ne les remplace pas.

| Test | Règle | Scénario | Résultat attendu |
|---|---|---|---|
| P-T01 | P1 | Demande EC pendant collecte initiale cible | Aucune écriture ; proposition/décision mémorisable |
| P-T02 | P1 | Collecte cible close, audit global non terminé | EC possible uniquement si tous autres contrôles satisfaits |
| P-T03 | P1 | Preuve initiale non persistée | EC bloquée |
| P-T04 | P1 | Collecte lacunaire mais preuve requise par action absente | EC bloquée ; lacune explicite |
| P-T05 | P1 | Collecte incompatible lancée concurremment | Pas de modification concurrente ; sérialisation et recontrôle |
| P-T06 | P1 | Cible déduite d’un constat réseau distant | Aucune modification distante par les six EC |
| P-T07 | P2 | Correction techniquement vérifiée | Constat/preuves initiaux intacts ; tentative et vérification liées |
| P-T08 | P2 | Plusieurs tentatives et retour arrière | Historique complet ; inverse ne vaut pas correction réussie |
| P-T09 | P2 | Paramètre changé mais exposition persistante | Pas de corrigée global ; limite visible au rapport |
| P-T10 | P2 | Intervention après validation du rapport | Hash/version validée inchangés ; événement de suivi séparé |
| P-T11 | P3 | Appliquer sélectionné mais exécution non commencée | À traiter, pas en cours |
| P-T12 | P3 | Différer / sauter / refuser | À traiter / à traiter / non retenue ; décisions conservées distinctes |
| P-T13 | P3 | Intervention manuelle déclarée sans preuve | À vérifier ; pas de corrigée |
| P-T14 | P3 | Redémarrage requis ou état inconnu | À vérifier ; prochaine étape et limites visibles |
| P-T15 | P3 | Échec avec état final connu non corrigé | À traiter ; aucune répétition automatique |
| P-T16 | P3 | État final corrigé prouvé | Corrigée ; preuve exacte, cible et date présentes |
| P-T17 | P3 | Nouvelle modification depuis suivi | Nouvelle autorisation et confirmation requises |
| P-T18 | P3 | Ancien succès puis nouvelle observation incertaine | Ancien succès conservé historiquement, incertitude actuelle visible |

### Preuves complémentaires

- Identifiants et états de clôture de collecte initiale par cible ; lacunes et preuves avant action.
- Verrouillage/sérialisation entre collecteur et remédiation.
- Empreintes des preuves initiales avant et après la correction.
- Liens constat → décision/tentative → vérification → projection de suivi.
- Extraits de rapport montrant état initial, intervention, état après et limites.
- Empreinte du rapport validé inchangée après événement ultérieur.
- Cas de décision différer/refuser/sauter, intervention manuelle et vérification différée.

### Portée de recette

Vérifier le parcours utilisateur complet : comprendre → choisir → confirmer si EC → exécuter selon mode → vérifier → expliquer → rapport/suivi. Une correction non appliquée n’empêche pas la poursuite de l’audit ; elle reste visible. Les essais futurs du bloc 5 compléteront les accès et le stockage du suivi, sans redéfinir la projection P3.

### Matrice E6 intégrale

```csv
﻿Test,Exigence,Scenario,Attendu,Statut
EX-T01,E1.1,Donnée exclue du PDF mais présente JSON/métadonnée,Export bloqué,NON_EXECUTE
EX-T02,E1.2,Partageable masque une lacune déterminante,Export bloqué ; conclusion fidèle exigée,NON_EXECUTE
EX-T03,E1.3,Secret source/B ou code dans annexe,"Sélection refusée, aucune divulgation",NON_EXECUTE
EX-T04,E1.4/P2,Correction vérifiée pendant audit,Constat initial et chronologie conservés,NON_EXECUTE
EX-T05,E1.5,Nouvelle révision partageable,Nouvelle identité/empreinte ; source inchangée,NON_EXECUTE
EX-T06,E1.6/E4.2,Contenu changé après aperçu,Nouvel aperçu et confirmation,NON_EXECUTE
EX-T07,E2.3,Auditeur sans délégation de remise externe,Remise refusée,NON_EXECUTE
EX-T08,E2.4,Autre destinataire/destination après confirmation,Confirmation invalide,NON_EXECUTE
EX-T09,E2.6,Expiration/révocation avant lancement,Aucune nouvelle génération/publication,NON_EXECUTE
EX-T10,E2.7,Rapport brouillon demandé en externe,Refus par défaut V1,NON_EXECUTE
EX-T11,E3.1,Partageable externe demandé en clair,"Refus, chiffrement requis",NON_EXECUTE
EX-T12,E3.2/E4.3,Clé indisponible et disque hôte accessible,Pas de fallback de préparation en clair sur hôte,NON_EXECUTE
EX-T13,E3.3/E3.5,Clé publique non reliée au destinataire,Protection/remise bloquée,NON_EXECUTE
EX-T14,E3.4,Tentative réutilisation clé source/B,Refus,NON_EXECUTE
EX-T15,E3.6,Secret placé dans reçu/nom/message du fichier,Refus de ce chemin de remise,NON_EXECUTE
EX-T16,E3.7,Deux destinataires sans configuration dédiée,Deux remises distinctes par défaut,NON_EXECUTE
EX-T17,E3.8,Signature avec clé substituée,"Vérification de confiance échoue, pas de succès",NON_EXECUTE
EX-T18,E3.9,Destinataire non équipé,"Différer/assister, jamais fallback clair",NON_EXECUTE
EX-T19,E3.10/E5.10,Mauvais destinataire après effet,"Incident et historique conservés, pas de révocation promise",NON_EXECUTE
EX-T20,E4.1,Source vivante modifiée pendant génération,Snapshot confirmé inchangé ; incohérence bloquée,NON_EXECUTE
EX-T21,E4.4,Signature/enveloppe/manifest corrompu,Aucune publication finale déclarée prête,NON_EXECUTE
EX-T22,E4.5,Fichier destination préexistant,Aucun écrasement silencieux,NON_EXECUTE
EX-T23,E4.5/E4.7,Retrait support pendant copie,État partiel/inconnu ; pas de reçu de réussite,NON_EXECUTE
EX-T24,E4.6,Copie tronquée ou octets différents,Vérification échouée,NON_EXECUTE
EX-T25,E4.6,"Fichier publié, aucune réception confirmée",Publié distinct de reçu/ouvert,NON_EXECUTE
EX-T26,E4.7,Quota insuffisant,Blocage sans purge silencieuse ni copie hôte,NON_EXECUTE
EX-T27,E4.8,Nouvelle tentative après échec,Nouvelle identité et confirmation ; source autorisée vérifiée,NON_EXECUTE
EX-T28,E4.8,Panne après écriture avant reçu,Réconciliation lecture ; pas de réécriture automatique,NON_EXECUTE
EX-T29,E4.9,Nettoyage impossible support retiré,"Nettoyage pending et alerte, pas de garantie zéro trace",NON_EXECUTE
EX-T30,E4.10,Reçu d’export inspecté,"Références et hashes exacts, aucun secret",NON_EXECUTE
EX-T31,E4.11,PDF porte hash de son propre bundle contenant PDF,Cycle détecté ; génération interdite,NON_EXECUTE
EX-T32,E4 protection,Clé privée destinataire indisponible,Ne pas la demander ; aucune affirmation de déchiffrement testé,NON_EXECUTE
EX-T33,E5.1–3,Deux profils d’un rapport,"Identités propres, même référence source, contenu conforme",NON_EXECUTE
EX-T34,E5.4/P3,AM déclarée sans preuve,"Non vérifiée, pas corrigée",NON_EXECUTE
EX-T35,E5.5–6,Export réussi puis B échoue,Rapport validé ; exports conservés ; B pending ; pas clôture complète,NON_EXECUTE
EX-T36,E5.7–8,Événement suivi après rapport validé,Source immuable ; document ultérieur distinct si nécessaire,NON_EXECUTE
EX-T37,E5.9,Purge gérée après copie remise,Certificat ne prétend pas effacer copie hors contrôle,NON_EXECUTE
EX-T38,E4 limites,"Plusieurs fichiers, un seul échoue",Statuts individuels et pas de réussite globale,NON_EXECUTE
EX-T39,A3/E2.6,Verrouillage pendant publication,"Arrêt sûr selon writer, vérification copies, aucune nouvelle remise",NON_EXECUTE
EX-T40,E1/E4.10,Reçu détaillé joint au partageable,Pas de réintroduction des données exclues,NON_EXECUTE
EX-T41,E4.2,Chiffrement aléatoire change octets finaux,Contenu/plan liés ; pas fausse exigence identité aperçu/enveloppe,NON_EXECUTE
EX-T42,E3 secret,Politique de cycle de secret non résolue,"Mode indisponible, aucun mécanisme improvisé",NON_EXECUTE

```

La matrice des 76 cas exports est intégrée à l’annexe G ; aucun test produit n’est déclaré exécuté par la consolidation.


# Annexe J — Provenance, transformations et historique

Édition 0.1 — 28 octobre 2026. Les citations historiques [cite:n] non résolubles ont été retirées des textes intégrés, sans leur attribuer de nouvelles sources externes. La provenance est conservée par les noms et empreintes ci-dessous.

Transformations : retrait du routage obligatoire au suivi ; départ de conservation à validation finale ; politiques V1–V9 intégrées ; anciennes propositions de couverture non reprises comme normes ; réserve fixe remplacée par T6 ; séparation de signature A/éditeur conservée ; ancien export générique remplacé par T1–T7.

Les formulations historiques restant dans les développements sources sont subordonnées à ces corrections. Cette édition ne prétend pas avoir éliminé toute répétition ou ambiguïté (G07).

| Source | Octets | SHA-256 |
|---|---:|---|
| Bonjour-Comme-tu-lauras-peut-etre-constate-dans.pdf | 3147180 | `6b20860c03cd254370f5e545ed8a7c5107e3294fc453d78f634f8975d1196e5b` |
| aak-exports-t4-controles-structurels.json | 1896 | `d0553d305b52ef722500bf7bad61155dfcaaebb24de92598b3d54096bf60a8d2` |
| aak-exports-t4-exemples-structurels.json | 6477 | `97d0079de419b05f4b48dd358cc2a69b41be48617a9d139de39709f90490bda0` |
| aak-exports-t4-schema-bundle-v1.json | 29475 | `f1a2cce93e95819e44a21d5b677c776cd22dcb68f5b3a96f745cb3b4ecb28deb` |
| architecture-fonctionnelle-detaillee.md | 26119 | `ae29b390e83ed1b5d44960a2ceb8614e7b4b4043134fc78838384f72f1a9a26a` |
| bloc-4-e6-complement-gouvernance-validee.md | 6262 | `c9f2696ccff4311c9339620dd144a30ab8c7d46eecb014ab750055b3c340a7ee` |
| bloc-4-exports-e6-specification-consolidee.md | 37310 | `54c5f9b4895e164bb3f7ddd2f1d20e9063ba7e039c5f030e0221b9a1656cc369` |
| bloc-4-exports-e6-tests-acceptation.csv | 4596 | `7ebfe2f3e137ef1e14f55cbc962f511a0cdd44be680272f82ba2ecffbba5fc9e` |
| bloc-4-specifications-t1-lecture-remise.md | 7291 | `334e99346859e22b548442a6878becae4976f4d5769de8f486a4218400fa74ca` |
| bloc-4-specifications-t4-manifestes-schemas.md | 21180 | `428767579b943869057015768f60f8de43aeb0d640b4eae9da091d62d9ba37f0` |
| catalogue-commandes-audit-v1-complet.md | 25418 | `c71baf5f42da974a8efd8cf15eea59255df72b681e259352544365c3dafca483` |
| catalogue-commandes-audit-v1-valide.md | 7836 | `42ecad1ce71ad574ae5861d5ab95d73a47fe8517636c2ffb522e08f3776cdfea` |
| catalogue-commandes-audit-v1.md | 14987 | `83e156438a0fc7f8fb3137b06ceaf6dfc6c8a3828640118dfd8f3484eab37679` |
| catalogue-remediations-mise-a-jour-p1-p2-p3.md | 5174 | `3f72b790672d4a2037e0b453b5643e5f307b94eb4748c071e3d5f25c71963353` |
| catalogue-remediations-v1-final.md | 39849 | `eb3ea7e649e2879ba8fc07230f8ff7de282e1f0cac3ae79b9f3bad7a9f0b4881` |
| catalogue-remediations-v1-modes-intervention.md | 10390 | `7d31658212aad75745d76a3e556fd52650ea58aa63f26490b8f0eb056275e2f0` |
| controle-completude.json | 455 | `aff26b578d4b2f4a2d24e8926dfa0762e13bf42761848f0270426778083625d8` |
| exports-t1-t7-exemples-structurels.json | 6061 | `afc8bd1f6e54ba569d082b10f781f40116171a7cec4e2cb2ae6f9ef0ffaf5842` |
| exports-t1-t7-parametres-valides.json | 1106 | `57b7bceb63b0cec41437c7cb9ea942fb40a4ee751805b8774c50116fe108fff3` |
| exports-t1-t7-qualification-76-tests.csv | 10078 | `0c9dbaa89cbbb176b563fb5e75ebb10a6616308a42a8603ae3b140e0482c8c33` |
| exports-t1-t7-schemas.json | 29471 | `03e93430900a771a720717947403374fde4a98a768c1b26de43404af7542553c` |
| mise-a-jour-section-25-authentification-permissions.md | 15521 | `fcd8b0e967044d5fafb48efe171c5f70c09b07fc2cdb1c1929f493ae5387ddd0` |
| modele-donnees-metier.md | 17366 | `f46757ca27e19f1af417ea3c7378dc708f533639b710f5377c113289dd0307e0` |
| moteur-de-regles.md | 20027 | `74879d8ab11a3770f80b0275242f3cbc453a399e0daff361476268a0ebe4dd59` |
| parcours-utilisateur-v3.md | 19558 | `18ac3895e0cf222c5268ae821b91e7b5ce7ee4e5db424d3fe3509bfb8d9fdcf9` |
| plan-qualification-remediations-v1.md | 25014 | `c4e544c72ce327ae56a7e4ee7e249b7267b4bd22fdf195371b096fdf9d581332` |
| pseudocode-alfred-consolide-validations-conversation.md | 73677 | `dbb9f103dbb68825dd7d80df30f59a324deb5570626656b6f40e1f5c822df84b` |
| pseudocode-detaille-alfred-commandes.md | 40494 | `200f6c2728e234e8b689716f7017c81871d93678da07992d702dd589490f650f` |
| pseudocode-raccordements-p1-p2-p3.md | 10580 | `4500f8dadd14b0a4d3f53cab8d8f14b5587e581220393a961222b8169bfc47db` |
| qualification-complement-p1-p2-p3.md | 4229 | `f815ef2b142dcbe52530a8bcafd8128babb361ab54bebed84f6bd73bfe217509` |
| registre-decisions-extraites-conversation.csv | 10015 | `213b6d87e82f5984bb366707fb5177a173a338554f4754ca80469b2b7effcfa8` |
| specifications-completes-exports-t1-t7.md | 108693 | `dd0766e019390a98eeaf313f80a9bd61c53155538d025d041a84bc07e036a7b2` |