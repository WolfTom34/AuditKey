# Architecture fonctionnelle détaillée — Parcours d’audit de sécurité

## Objet du document

Ce document formalise l’architecture fonctionnelle détaillée du parcours d’audit de sécurité à partir du backbone utilisateur V3, enrichi par les arbitrages complémentaires fournis ensuite sur la clé physique, le périmètre, la poursuite de la phase 2, le suivi, la conservation, l’interdiction de copie locale et la sauvegarde d’urgence.[cite:7]

L’objectif est de traduire, point par point, le parcours utilisateur en composants techniques, responsabilités, flux d’entrée et de sortie, états, dépendances, interactions et exceptions, sans encore entrer dans le modèle de données détaillé ni dans le pseudocode d’exécution.[cite:7]

## Principes structurants

L’architecture repose sur un exécutable unique multiplateforme, associé à une clé physique qui contient l’exécutable, les rapports et l’intégralité du dossier de travail.[cite:7] La présence physique de la clé est une condition d’usage du produit, les copies locales persistantes sur les postes sont interdites, et un retrait de clé en cours de session doit déclencher une tentative de sauvegarde d’urgence avant bascule en incident contrôlé.[cite:7]

Quatre séparations fonctionnelles structurent le système : contrat et activation d’un côté, licence et contrôle d’usage de la clé de l’autre ; autorité du dirigeant distincte de la délégation auditeur ; assistant conversationnel Alfred distinct du moteur de décision ; parcours d’audit distinct de l’espace de suivi post-audit.[cite:7]

Le backbone impose aussi une logique de barrières successives : activation contractuelle, verrouillage du périmètre, contrôle de sous-réseau avant tout scan actif, exécution d’audit traçable, génération de rapport sous condition de couverture, puis validation finale du rapport par le dirigeant.[cite:7] L’architecture recommandée est donc modulaire, pilotée par états, et traversée par une couche de journalisation et de traçabilité commune.[cite:7]

## Vue d’ensemble des modules

| Module | Responsabilité principale | Entrées | Sorties |
|---|---|---|---|
| Orchestrateur d’application | Piloter le cycle global, les écrans, les transitions et les préconditions | Événements UI, état session, état clé | Navigation, changements d’état, appels de modules [cite:7] |
| Gestion de clé et support sécurisé | Détecter la clé, contrôler sa présence, lire/écrire le dossier, lancer la sauvegarde d’urgence | Présence matérielle, métadonnées clé, opérations de lecture/écriture | État clé, accès dossier, incident critique, sauvegarde d’urgence [cite:7] |
| Activation contractuelle | Vérifier mission, contrat, référence DocuSign et ouvrir la session | Référence contractuelle, état clé, mission préparée | Session activée, refus d’activation, traces contractuelles [cite:7] |
| Identités et autorisations | Gérer dirigeant, auditeur unique, codes, délégation temporaire | Code dirigeant, code auditeur, contexte session | Autorisation, refus, délégation active, journal d’authentification [cite:7] |
| Gestion du périmètre | Enregistrer, verrouiller et amender le périmètre autorisé | Déclarations dirigeant, ajouts auditeur, exclusions, sous-réseaux | Périmètre versionné, verrous actifs, modifications sensibles [cite:7] |
| Cockpit et accompagnement | Présenter le parcours, les aides, les explications d’Alfred et le niveau d’accompagnement | État session, choix UX, étape courante | Explications, confirmations, guidage [cite:7] |
| Audit réseau — Phase 1 | Observer le réseau autorisé, cartographier et rapprocher déclaré/observé | Périmètre réseau, code auditeur, état sous-réseau | Inventaire observé, cartographie, couverture phase 1, rapport intermédiaire [cite:7] |
| Audit poste — Phase 2 | Exécuter les contrôles techniques poste par poste | Actif ciblé, code auditeur, droits locaux, état session | Faits, statuts de poste, décisions de correction, éléments de rapport [cite:7] |
| Moteur de corrections guidées | Exécuter certaines actions après confirmation explicite | Constat, action éligible, confirmation auditeur | Action appliquée, différée, refusée ou échouée, avec preuve [cite:7] |
| Moteur de règles | Transformer les faits en constats, priorités et actions | Faits consolidés, contexte, preuves | Findings, priorités, actions, réserves, confiance [cite:7] |
| Génération de rapport | Produire le rapport interne, le rapport partageable et les vues de restitution | Faits, findings, priorités, plan d’action, réserves | Rapport final, export interne, export expurgé, aperçu [cite:7] |
| Espace de suivi | Gérer le plan d’action, les vérifications ciblées et la comparaison dans le temps | Dossier clôturé, présence clé, actions et constats historiques | Statuts d’action, synthèse de progression, contrôles ciblés [cite:7] |
| Journalisation et traçabilité | Enregistrer les événements métier et système | Événements de tous les modules | Journaux, traces, éléments d’auditabilité [cite:7] |
| Politique de conservation | Gérer la conservation de tout le dossier pendant 12 mois à partir de l’activation | Date d’activation, état du dossier, horodatage | Alertes, éligibilité à purge, suppression logique/physique [cite:7] |

## Correspondance explicite entre parcours utilisateur et traduction technique

| Étape utilisateur | Traduction technique principale | Résultat technique attendu |
|---|---|---|
| 1. Commande | Création d’un dossier logique d’audit, rattachement contractuel et préparation de l’activation | Dossier créé, rattaché, activable [cite:7] |
| 2. Préparation | Enregistrement des prérequis organisationnels et du périmètre initial | Périmètre préparé, exclusions connues, audit prêt [cite:7] |
| 3. Activation | Vérification de la clé, de la mission, du contrat et de la référence contractuelle | Session activée dans un cockpit sécurisé [cite:7] |
| 4. Présentation | Initialisation du cockpit, du niveau d’accompagnement et de la confirmation de poursuite | Mode d’accompagnement enregistré, audit confirmé [cite:7] |
| 5. Déclarations | Enregistrement de l’entreprise, du risque perçu, de l’auditeur, des codes et du périmètre verrouillé | Autorité métier, délégation auditeur et périmètre versionnés [cite:7] |
| 6. Phase 1 | Contrôle sous-réseau, scan réseau, cartographie, rapprochement déclaré/observé | Actifs observés et classifiés, couverture calculée [cite:7] |
| 7. Phase 2 | Audit poste multi-OS, élévation éventuelle, collecte de faits, décisions de correction | Constats techniques par poste, statuts de complétude, reports et actions [cite:7] |
| 8. Phase 3 | Consolidation, moteur de règles, construction du plan d’actions, génération et validation finale | Rapport actionnable, traçable, exportable [cite:7] |
| 9. Suivi | Gestion du plan d’action, vérification ciblée et comparaison temporelle | Progression mesurable, réévaluation et relance possible [cite:7] |

Cette correspondance constitue la matrice de traçabilité fonctionnelle : chaque étape utilisateur produit un changement technique identifiable, persistant et journalisé.[cite:7]

## Description détaillée des modules

### 1. Orchestrateur d’application

Ce module pilote la machine à états globale, choisit les écrans à afficher, contrôle les transitions autorisées et impose les préconditions d’entrée dans chaque étape.[cite:7] Il ne décide ni les verdicts, ni les scores, ni les priorités, ni les corrections ; il orchestre uniquement l’exécution du flux et la coordination des autres modules.[cite:7]

### 2. Gestion de clé et support sécurisé

Ce module détecte la clé, contrôle sa présence continue, monte le dossier de travail, vérifie sa cohérence interne et fournit les primitives d’accès en lecture/écriture à l’ensemble du système.[cite:7] Comme la clé porte l’exécutable, les rapports et tout le dossier d’audit, elle devient la dépendance critique transversale de la session.[cite:7]

En cas de retrait de clé, ce module doit tenter une sauvegarde d’urgence du contexte en cours, puis faire basculer la session dans un état d’incident récupérable ou de reprise contrôlée.[cite:7] Cette logique existe précisément parce que la conservation du dossier sur les postes est interdite comme stockage local normal.[cite:7]

### 3. Activation contractuelle

Ce module traduit l’étape d’activation en contrôle combiné : présence physique de la clé, état de la licence embarquée, rattachement à une mission valide et présence d’une preuve contractuelle exploitable issue de la signature électronique.[cite:7] Il doit aussi empêcher toute confusion d’interface entre une référence d’activation contractuelle et un mot de passe utilisateur réutilisable.[cite:7]

### 4. Identités et autorisations

Ce module matérialise la séparation entre identité contractuelle, autorité du dirigeant et accès opérationnel de l’auditeur.[cite:7] Il gère un seul auditeur par mission, les codes distincts, la délégation temporaire, son expiration éventuelle et les confirmations critiques nécessaires à l’ouverture de mission et à la clôture finale.[cite:7]

### 5. Gestion du périmètre

Ce module enregistre le périmètre initial déclaré par le dirigeant, les exclusions explicites, les équipements autorisés, les sous-réseaux autorisés et l’historique de leurs modifications.[cite:7] Le périmètre peut être amendé par l’auditeur uniquement pour des actifs appartenant à l’organisation déjà autorisée ou pour un autre sous-réseau, sans jamais lever une exclusion explicite décidée par le dirigeant.[cite:7]

Chaque ajout de sous-réseau doit être inscrit comme modification sensible dans le dossier, avec journalisation dédiée et impact potentiel sur les réserves du rapport final.[cite:7]

### 6. Cockpit et accompagnement

Ce module porte l’expérience conversationnelle, les niveaux d’accompagnement et les contenus pédagogiques.[cite:7] Il présente le déroulé de l’audit, le rôle des acteurs, le périmètre couvert, les limites de version et les explications contextuelles délivrées par Alfred.[cite:7]

Il doit cependant rester strictement séparé du moteur de décision : Alfred explique, guide et contextualise, mais ne produit pas les verdicts, scores ni priorités finaux.[cite:7]

### 7. Audit réseau — Phase 1

Ce module exécute l’audit du réseau interne autorisé dans les limites du périmètre verrouillé.[cite:7] Il contrôle le sous-réseau avant toute observation active, bloque les environnements publics, partagés ou ambigus, puis, si le contexte est autorisé, réalise le scan, la cartographie et le rapprochement entre le parc déclaré et les équipements observés.[cite:7]

Il distingue explicitement les états déclaré, observé, confirmé, à qualifier et à identifier pour chaque actif détecté.[cite:7] L’identification d’un poste peut reposer sur l’adresse MAC et le nom du poste, avec IP comme contrôle complémentaire, et peut être dégradée vers le numéro de série ou l’état « à identifier » si la correspondance n’est pas fiable.[cite:7]

Le module produit enfin un état de couverture de phase 1, un rapport intermédiaire et une cartographie exploitable pour la phase 2.[cite:7] Si la phase 1 est bloquée, l’audit peut néanmoins se poursuivre vers la phase 2, sous réserve d’inscription explicite de cette situation dans les réserves de couverture.[cite:7]

### 8. Audit poste — Phase 2

Ce module exécute les contrôles techniques poste par poste sur Windows, macOS et Linux.[cite:7] Il vérifie l’identité locale du poste, l’état du dossier, la validité de l’accès auditeur et propose un choix entre reprise, premier audit ou nouvel audit du poste.[cite:7]

Lorsque certains contrôles exigent une élévation de privilèges, il demande cette élévation et bascule en mode dégradé si elle est refusée ou impossible.[cite:7] Les contrôles couverts en V1 portent sur le système, les mises à jour, les protections, le chiffrement, les comptes et accès, l’exposition locale, les supports externes, les logiciels et la sauvegarde.[cite:7]

Ce module produit des faits techniques exploitables, un statut de complétude du poste et les éléments nécessaires à la phase de rapport.[cite:7] Il enrichit également le mapping réseau avec les résultats issus de l’audit poste.[cite:7]

### 9. Moteur de corrections guidées

Ce module prend en charge les corrections actionnables que le produit est autorisé à exécuter, à condition qu’elles soient comprises et confirmées explicitement par l’auditeur.[cite:7] Aucune correction automatique silencieuse n’est autorisée en V1, et toute décision — appliquer, différer, refuser, sauter — doit être conservée dans le dossier d’audit.[cite:7]

Chaque action doit déboucher au minimum sur un état final parmi : appliquée, différée, refusée ou échouée, chacun accompagné de traces, d’un acteur responsable et d’un horodatage.[cite:7]

### 10. Moteur de règles

Ce module transforme les faits consolidés en constats, priorités et actions dans une logique déterministe, explicable et traçable.[cite:7] Il doit être totalement distinct d’Alfred et conserver, pour chaque sortie, les faits sources, les règles appliquées, les preuves associées et le niveau de confiance ou de réserve lorsque nécessaire.[cite:7]

Il constitue le point d’articulation entre collecte technique et restitution métier.[cite:7]

### 11. Génération de rapport

Ce module vérifie les conditions minimales d’entrée du rapport, consolide les résultats, demande la qualification par le moteur de règles, génère les vues de restitution, puis soumet le rapport à validation finale du dirigeant.[cite:7] Il produit deux sorties : une version interne détaillée et une version partageable expurgée des éléments sensibles, avec aperçu avant export.[cite:7]

Si la couverture minimale est atteinte mais que l’audit reste incomplet, le rapport doit être produit avec réserves, en explicitant la part non couverte et l’impact de cette incomplétude sur les conclusions.[cite:7]

### 12. Espace de suivi

Ce module constitue un espace dédié dans l’application, distinct du parcours d’audit principal, mais toujours conditionné à la présence de la clé.[cite:7] Il permet au dirigeant et à l’auditeur de piloter le plan d’action, de changer le statut des recommandations, de lancer des vérifications ciblées et de comparer deux états du dossier dans le temps.[cite:7]

Les contrôles techniques utilisés dans cet espace sont les mêmes que ceux de la phase 2, mais exécutés dans un contexte de vérification ciblée.[cite:7]

### 13. Journalisation et traçabilité

Ce module enregistre tous les événements métier et système significatifs : activation, authentification, changement de périmètre, scan, élévation, correction, validation, export, reprise, incident clé et clôture.[cite:7] Il constitue le socle de l’explicabilité, de l’auditabilité, de la reprise et de la reconstitution des décisions.[cite:7]

### 14. Politique de conservation

Ce module applique la rétention de tout le dossier pendant 12 mois à compter de l’activation du produit.[cite:7] Il doit suivre l’état du dossier dans le temps, produire des alertes d’expiration si nécessaire, puis déclencher l’effacement selon la politique de conservation applicable.[cite:7]

## États métier

| Objet | États métier recommandés |
|---|---|
| Audit | Créé, Préparé, Activable, Actif, En cours d’audit, En rapport, Clôturé, En suivi, Expiré, Supprimé [cite:7] |
| Session | Ouverte, Suspendue, Reprise, Clôturée, Clôturée avec réserves, Interrompue sur incident [cite:7] |
| Périmètre | Brouillon, Déclaré, Verrouillé, Amendé, Bloqué, Clôturé [cite:7] |
| Actif | Déclaré, Observé, Confirmé, À qualifier, À identifier, Audité partiellement, Audité complètement, Hors périmètre [cite:7] |
| Poste | Non démarré, En audit, En mode dégradé, À terminer, Complet [cite:7] |
| Rapport | Non générable, Générable avec réserves, Générable, Prévisualisé, Validé, Exporté interne, Exporté partageable [cite:7] |

Ces états métier traduisent les résultats attendus par le backbone : session activée, actifs confirmés ou inconnus, postes complets ou à terminer, rapport générable ou généré avec réserves, puis suivi dans le temps.[cite:7]

## États système

| Domaine | États système |
|---|---|
| Clé | Absente, Détectée, Montée, Invalide, Verrouillée, Disponible, Retirée en cours d’opération, Sauvegarde d’urgence en cours [cite:7] |
| Autorisation | Non authentifié, Dirigeant authentifié, Auditeur authentifié, Délégation expirée, Refusé [cite:7] |
| Réseau | Non vérifié, Autorisé, Ambigu, Public ou partagé refusé, Secondaire détecté [cite:7] |
| Exécution locale | Standard, Élévation requise, Élévation accordée, Élévation refusée, Mode dégradé [cite:7] |
| Dossier | Intègre, Incomplet, En écriture, En reprise, Corrompu suspecté, Expiré [cite:7] |

La distinction entre états métier et états système est nécessaire, car un audit peut être métierment actif alors qu’un composant système est en incident, en mode dégradé ou en récupération d’urgence.[cite:7]

## Dépendances entre modules

Le noyau de dépendances est structuré par quelques relations fortes.[cite:7]

- L’orchestrateur dépend de la gestion de clé, des autorisations et de l’état de session.[cite:7]
- Le cockpit dépend du contexte de session et de l’orchestrateur, mais non du moteur de règles pour ses explications génériques.[cite:7]
- La phase 1 dépend du périmètre verrouillé, de l’authentification auditeur et de la disponibilité de la clé.[cite:7]
- La phase 2 dépend du périmètre, de la clé, de l’état du poste et de l’auditeur ; elle peut continuer même si la phase 1 a été bloquée, mais avec réserves accrues.[cite:7]
- Le moteur de corrections dépend des constats issus de la phase 2 et d’un registre d’actions autorisées.[cite:7]
- Le moteur de règles dépend des faits consolidés par les phases 1 et 2 et par les décisions enregistrées.[cite:7]
- La génération de rapport dépend du moteur de règles, de la couverture calculée et de la validation finale dirigeant.[cite:7]
- L’espace de suivi dépend d’un dossier clôturé, de la présence de la clé et des mêmes modules techniques que la phase 2.[cite:7]
- Tous les modules dépendent de la journalisation et de la traçabilité.[cite:7]

## Interactions entre acteurs et système

| Acteur | Interaction | Réponse système |
|---|---|---|
| Dirigeant | Active la mission avec la clé et la référence de signature | Vérifie la mission, le contrat, la clé et ouvre la session [cite:7] |
| Dirigeant | Déclare l’entreprise, le risque perçu, l’auditeur, le périmètre et les exclusions | Versionne le contexte métier et les autorisations [cite:7] |
| Dirigeant | Crée son code et confirme l’information préalable | Enregistre l’autorité métier et la preuve de confirmation [cite:7] |
| Auditeur | Entre avec son code auditeur | Vérifie la délégation temporaire et ouvre l’accès opératoire [cite:7] |
| Auditeur | Lance la phase 1 | Contrôle le sous-réseau, autorise ou bloque le scan [cite:7] |
| Auditeur | Confirme ou nomme des actifs | Met à jour la cartographie et l’état des actifs [cite:7] |
| Auditeur | Lance la phase 2 sur un poste | Vérifie le contexte local et propose reprise, premier audit ou nouvel audit [cite:7] |
| Auditeur | Accepte, diffère, refuse ou saute une correction | Enregistre une décision traçable avec issue et justification [cite:7] |
| Dirigeant | Valide le rapport final avec son code | Clôture la session et autorise les exports finaux [cite:7] |
| Dirigeant / Auditeur | Suivent les actions et relancent des contrôles ciblés | Ouvrent un flux de vérification dans l’espace de suivi [cite:7] |

## Transitions, conditions de passage et cas d’exception

### Transitions nominales

1. **Créé → Activable** : contrat signé, mission rattachée et clé préparée.[cite:7]
2. **Activable → Session ouverte** : clé présente, activation validée, référence contractuelle reconnue.[cite:7]
3. **Session ouverte → Périmètre verrouillé** : déclarations terminées, codes créés, autorisations confirmées.[cite:7]
4. **Périmètre verrouillé → Phase 1** : auditeur authentifié et réseau local conforme.[cite:7]
5. **Phase 1 → Phase 2** : phase 1 réalisée, interrompue ou bloquée de manière explicitement gérée.[cite:7]
6. **Phase 2 → Rapport** : couverture minimale atteinte selon la politique de couverture applicable.[cite:7]
7. **Rapport → Clôturé** : validation finale par le dirigeant.[cite:7]
8. **Clôturé → Suivi** : dossier clôturé, clé présente, espace dédié accessible.[cite:7]

### Conditions de passage

| Transition | Conditions de passage |
|---|---|
| Activation | Clé présente, support lisible, mission rattachée, référence contractuelle valide [cite:7] |
| Entrée phase 1 | Code auditeur valide, délégation active, périmètre réseau connu [cite:7] |
| Scan réseau actif | Sous-réseau autorisé, environnement non public et non ambigu [cite:7] |
| Entrée phase 2 | Actif ciblé dans le périmètre, auditeur valide, poste accessible [cite:7] |
| Contrôle privilégié | Besoin confirmé, élévation accordée ou bascule explicite en mode dégradé [cite:7] |
| Génération rapport | Identité validée, périmètre connu, phase déclarative clôturée, couverture minimale atteinte, statut compatible [cite:7] |
| Export final | Rapport validé par le dirigeant [cite:7] |

### Cas d’exception majeurs

| Cas | Comportement attendu |
|---|---|
| Clé absente au démarrage | Refus d’ouverture et aucun flux nominal [cite:7] |
| Clé retirée en cours de session | Tentative de sauvegarde d’urgence, gel de l’opération, passage en incident récupérable [cite:7] |
| Réseau public, partagé ou ambigu | Blocage de la phase 1, explication, résolution proposée, possibilité de poursuivre vers la phase 2 avec réserve [cite:7] |
| Délégation auditeur expirée | Refus des actions opératoires et demande de renouvellement [cite:7] |
| Élévation refusée | Mode dégradé et marquage des contrôles partiels ou indisponibles [cite:7] |
| Actif non identifiable | Maintien de l’état « à identifier » sans fausse confirmation [cite:7] |
| Couverture insuffisante | Rapport non générable ou générable avec réserves selon le seuil atteint [cite:7] |
| Sous-réseau ajouté par l’auditeur | Amendement limité au périmètre autorisé et journalisation comme modification sensible [cite:7] |
| Exclusion explicite du dirigeant | Refus strict de levée par l’auditeur [cite:7] |

## Politique de couverture minimale proposée à validation

Le backbone impose qu’un niveau de couverture minimal soit atteint avant génération du rapport final, mais ne fixe pas les seuils précis.[cite:7] La politique ci-dessous est donc une proposition d’architecture fonctionnelle à valider, et non un élément déjà confirmé.[cite:7]

| Domaine | Minimum proposé |
|---|---|
| Identité et déclaratif | 100 % des données d’identité, codes et périmètre obligatoires complétés [cite:7] |
| Phase 1 réseau | Soit phase 1 réalisée et clôturée, soit blocage justifié documenté avec réserve automatique [cite:7] |
| Actifs critiques | 100 % des actifs explicitement marqués critiques par le dirigeant traités ou réservés nominativement [cite:7] |
| Audit poste | Au moins un statut final par poste inclus : Complet ou À terminer motivé [cite:7] |
| Modules de contrôle | Pour chaque poste, au moins 6 modules sur 8 tentés, avec justification des modules non exécutables [cite:7] |
| Traçabilité | 100 % des corrections, refus, reports et sauts journalisés [cite:7] |
| Rapport | Réserves obligatoires dès qu’une partie du périmètre n’est pas observée ou confirmée [cite:7] |

Cette proposition vise à autoriser un rapport exploitable dans des conditions terrain imparfaites, sans créer une illusion de complétude.[cite:7]

## Hypothèses explicitement ouvertes

Les points suivants restent ouverts et ne doivent pas être interprétés comme figés par cette architecture.[cite:7]

- La politique de connectivité de l’application et le rôle réseau exact d’Alfred restent à arbitrer.[cite:7]
- Le mécanisme détaillé de sauvegarde d’urgence lors du retrait de clé reste à spécifier au niveau technique fin.[cite:7]
- Les mécanismes cryptographiques concrets, les types de clés et la stratégie d’authentification détaillée restent à arbitrer.[cite:7]
- La liste exacte des corrections autorisées en exécution directe reste à définir.[cite:7]
- Les seuils définitifs de couverture minimale restent à valider.[cite:7]

## Synthèse

L’architecture fonctionnelle cible est celle d’un système d’audit piloté par états, centré sur une clé physique porteuse du dossier, avec un noyau de session, un contrôle strict du périmètre, deux moteurs opérationnels distincts pour le réseau et les postes, un moteur de règles séparé d’Alfred, un générateur de rapport et un espace de suivi réutilisant les contrôles de phase 2.[cite:7]

Sa propriété essentielle est la traçabilité complète : chaque étape utilisateur, chaque blocage, chaque réserve, chaque modification sensible et chaque action corrective produit un effet technique identifiable, un état, une preuve et une inscription explicite dans le dossier d’audit.[cite:7]
