# Moteur de règles — Parcours d’audit de sécurité

## Objet du document

Ce document formalise le moteur de règles du parcours d’audit de sécurité à partir du backbone utilisateur de référence, du modèle de données métier déjà stabilisé et des décisions fonctionnelles déjà intégrées au projet.[cite:7]

Le moteur de règles est structuré selon la chaîne suivante : **Facts → Rules → Findings → Priorities → Actions**.[cite:7] Son objectif est de transformer des données collectées ou déclarées en constats, priorités et actions explicables, traçables et compatibles avec une restitution de rapport audit-able.[cite:7]

Le moteur appartient à la couche d’audit du produit, distincte de la couche de génération de rapport et de l’espace de suivi.[cite:7] Il produit la vérité structurée sur laquelle les autres couches s’appuient.[cite:7]

## Principes de conception

Le moteur ne doit jamais fonctionner comme une boîte noire.[cite:7] Toute sortie utile — constat, priorité, action, réserve ou blocage — doit pouvoir être reliée à une règle identifiée, à des faits d’entrée, à des preuves et à un contexte d’exécution documenté.[cite:7]

Le moteur doit également rester modulaire, explicable, déterministe dans ses évaluations de conformité et prudent lorsqu’il rencontre des données incomplètes, contradictoires, obsolètes ou hors périmètre.[cite:7] L’incertitude doit être représentée comme telle et non masquée derrière un résultat artificiellement ferme.[cite:7]

L’assistance d’IA conversationnelle peut aider à expliquer, reformuler, résumer et guider l’utilisateur, mais elle ne remplace pas le raisonnement de règles portant la qualification métier finale.[cite:7]

## Position dans l’architecture

Le moteur de règles se situe au centre de la couche d’audit.[cite:7] Il reçoit les données du parcours déclaratif, des collecteurs locaux, des modules de cartographie, des contrôles poste, des validations humaines et du contexte de périmètre.[cite:7]

Il alimente ensuite les modules de génération de constats, de priorisation, de recommandations, de correction contrôlée et de production du rapport.[cite:7]

| Couche | Rôle du moteur |
|---|---|
| Couche audit | Normaliser les faits, exécuter les règles, produire constats, priorités, actions et réserves [cite:7] |
| Couche rapport | Consommer les sorties consolidées et les rendre lisibles [cite:7] |
| Espace de suivi | Réutiliser les actions, leur état et leur historique après clôture [cite:7] |

## Chaîne décisionnelle

| Étape | Entrées | Traitement | Sorties |
|---|---|---|---|
| **Facts** | Collectes, réponses déclaratives, contexte session, périmètre, métadonnées d’actifs | Normalisation, validation, rattachement, qualification de fiabilité | Faits structurés et preuves liées [cite:7] |
| **Rules** | Faits, contexte audit, version de règle, politique de périmètre | Évaluation déterministe, gestion des préconditions et incertitudes | Résultats de règles [cite:7] |
| **Findings** | Résultats de règles, preuves, actifs, réserves | Création ou mise à jour de constats | Constats confirmés, à confirmer, informatifs ou écartés [cite:7] |
| **Priorities** | Constats, criticité d’actif, impact, exposition, confiance | Scoring, regroupement, tri et justification | Priorités ordonnées [cite:7] |
| **Actions** | Priorités, constats, politiques, capacités de l’environnement | Proposition, confirmation, exécution autorisée ou suivi | Plan d’actions traçable [cite:7] |

## Facts

### Rôle

Un **fait** est une information métier ou technique atomique, structurée et contextualisée.[cite:7] Il peut provenir d’un collecteur local, d’un parcours déclaratif, d’une saisie humaine, d’une détection poste, d’une observation réseau ou d’un résultat de correction.[cite:7]

Un fait ne vaut pas encore constat ; il constitue une donnée exploitable par les règles.[cite:7]

### Données d’entrée

Les faits peuvent être dérivés de plusieurs sources :

- Réponses du dirigeant ou de l’auditeur au parcours déclaratif.[cite:7]
- Données d’identification d’un poste ou d’un actif.[cite:7]
- Résultats de scans ou d’observations autorisées sur le réseau.[cite:7]
- Informations locales système sur Windows, macOS ou Linux.[cite:7]
- Informations issues d’une action corrective ou d’un contrôle de revalidation.[cite:7]
- Contexte de session, périmètre, état de la clé et état de connectivité.[cite:7]

### Normalisation

Chaque fait est converti dans une structure homogène comprenant au minimum :

- `fact_id`.[cite:7]
- `audit_id`.[cite:7]
- `session_id`.[cite:7]
- `asset_id` si applicable.[cite:7]
- type de fait.[cite:7]
- valeur ou état observé.[cite:7]
- source.[cite:7]
- horodatage.[cite:7]
- preuve associée.[cite:7]
- niveau de confiance.[cite:7]
- état de validité.[cite:7]

### États possibles d’un fait

| État | Signification |
|---|---|
| **Valide** | Fait cohérent, complet et exploitable [cite:7] |
| **Incomplet** | Fait partiellement renseigné ou sans contexte suffisant [cite:7] |
| **Contradictoire** | Fait incompatible avec une autre information jugée fiable [cite:7] |
| **Obsolète** | Fait dépassant la durée de fraîcheur admissible [cite:7] |
| **Hors périmètre** | Fait collecté ou déclaré pour un actif ou un espace non autorisé [cite:7] |
| **Non exploitable** | Fait rejeté pour erreur de collecte, absence d’intégrité ou source inconnue [cite:7] |

### Règles de traitement des faits

Un fait hors périmètre ne doit jamais alimenter un constat ni une action.[cite:7] Un fait contradictoire ne doit pas être arbitré silencieusement ; il doit déclencher soit une réserve, soit une revue humaine, soit une collecte complémentaire.[cite:7]

Un fait obsolète peut être conservé dans le journal mais ne doit être utilisé que si la règle autorise explicitement une fraîcheur plus faible.[cite:7]

## Rules

### Rôle

Une **règle** formalise une logique déterministe permettant d’interpréter des faits dans un contexte donné.[cite:7] Elle est versionnée, identifiée, documentée et rejouable.[cite:7]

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

Une règle ne doit pas s’exécuter si ses préconditions ne sont pas remplies.[cite:7] Les préconditions typiques sont :

- actif dans le périmètre autorisé ;[cite:7]
- type d’actif compatible avec la règle ;[cite:7]
- phase d’audit autorisée ;[cite:7]
- droits suffisants ;[cite:7]
- connectivité ou contexte local compatible ;[cite:7]
- identité du poste suffisamment fiable.[cite:7]

### Résultats possibles

| Résultat | Signification |
|---|---|
| **Conforme** | Les conditions attendues sont satisfaites [cite:7] |
| **Non conforme** | Les conditions attendues ne sont pas satisfaites [cite:7] |
| **Incertain** | Les faits disponibles ne permettent pas une conclusion suffisamment sûre [cite:7] |
| **Non applicable** | La règle ne s’applique pas à l’actif ou au contexte [cite:7] |
| **Bloquant** | La règle détecte une condition empêchant de poursuivre une phase [cite:7] |

### Exécution des règles

Les règles doivent être exécutées de manière traçable, avec conservation :

- des faits d’entrée réellement utilisés ;[cite:7]
- de la version exacte de la règle ;[cite:7]
- du résultat calculé ;[cite:7]
- du niveau de confiance associé ;[cite:7]
- des preuves et du contexte ayant servi au calcul.[cite:7]

## Findings

### Rôle

Un **constat** est un résultat métier interprété dérivé d’un ou plusieurs résultats de règles.[cite:7] Il décrit un écart, une faiblesse, une exposition, une réserve ou un point conforme à signaler.[cite:7]

### Création de constat

Un constat est créé lorsqu’une règle retourne un résultat utile à la lecture de l’audit, notamment :

- non-conformité confirmée ;[cite:7]
- non-conformité probable mais nécessitant confirmation ;[cite:7]
- absence d’information critique ;[cite:7]
- impossibilité d’évaluer correctement une zone importante ;[cite:7]
- point de conformité majeur utile pour le rapport.[cite:7]

### États métier du constat

| Statut | Signification |
|---|---|
| **Brouillon** | Constat encore en cours de qualification [cite:7] |
| **Confirmé** | Preuves suffisantes et confiance acceptable [cite:7] |
| **À confirmer** | Données insuffisantes, ambiguës ou contradictoires [cite:7] |
| **Informatif** | Point utile mais non priorisable [cite:7] |
| **Écarté** | Résultat finalement rejeté [cite:7] |
| **Accepté** | Risque connu et accepté humainement [cite:7] |
| **Traité** | Le constat a reçu une action validée ou une mesure compensatoire [cite:7] |

### Logique de qualification

| Résultat de règle | Niveau de preuve | Sortie métier |
|---|---|---|
| Non conforme | Suffisant | Constat confirmé [cite:7] |
| Non conforme | Insuffisant | Constat à confirmer + réserve ou vérification [cite:7] |
| Conforme | Suffisant | Point conforme ou aucune sortie selon politique [cite:7] |
| Incertain | Partiel | Réserve ou constat à confirmer [cite:7] |
| Non applicable | N/A | Pas de constat, éventuellement justification [cite:7] |
| Bloquant | Suffisant | Blocage de phase + explication + procédure de résolution [cite:7] |

## Priorities

### Rôle

Une **priorité** transforme un ou plusieurs constats en ordre de traitement métier.[cite:7] Elle permet d’organiser la restitution, les recommandations et le plan d’action selon le risque, l’urgence et la faisabilité.[cite:7]

### Entrées de priorisation

La priorité est calculée à partir des éléments suivants :

- gravité du constat ;[cite:7]
- impact métier potentiel ;[cite:7]
- criticité déclarée ou observée de l’actif ;[cite:7]
- exposition ou surface d’attaque ;[cite:7]
- étendue du problème ;[cite:7]
- confiance dans les faits et preuves ;[cite:7]
- existence ou non de compensations ;[cite:7]
- urgence opérationnelle ou réglementaire.[cite:7]

### Sortie de priorisation

Une priorité doit produire au minimum :

- un niveau lisible ;[cite:7]
- un rang ou score relatif ;[cite:7]
- une justification ;[cite:7]
- la liste des constats sources ;[cite:7]
- les réserves ou incertitudes affectant cette priorisation.[cite:7]

### Revue humaine

Toute priorisation modifiée manuellement doit conserver :

- l’auteur de la revue ;[cite:7]
- le motif ;[cite:7]
- l’état précédent ;[cite:7]
- les éléments justifiant la modification.[cite:7]

## Actions

### Rôle

Une **action** traduit une priorité ou un constat en traitement concret.[cite:7] Elle peut être corrective, organisationnelle, investigatrice, de suivi ou de décision de risque.[cite:7]

### Types d’actions

| Type | Finalité |
|---|---|
| **Correction technique** | Modifier l’état d’un système ou d’un poste [cite:7] |
| **Mesure organisationnelle** | Modifier une pratique, un contrôle ou une procédure [cite:7] |
| **Contrôle complémentaire** | Lever une réserve ou confirmer un constat [cite:7] |
| **Acceptation de risque** | Reconnaître un écart sans correction immédiate [cite:7] |
| **Report** | Différer l’action avec justification [cite:7] |
| **Vérification de suivi** | Contrôler l’état après traitement [cite:7] |

### Règles d’exécution

Aucune action de correction exécutable ne doit être lancée sans confirmation explicite.[cite:7] Le système peut préparer, expliquer et proposer, mais pas exécuter silencieusement.[cite:7]

Toute action exécutée doit conserver :

- l’acteur ayant confirmé ;[cite:7]
- l’acteur ou module ayant exécuté ;[cite:7]
- les paramètres appliqués ;[cite:7]
- le résultat ;[cite:7]
- les preuves avant et après ;[cite:7]
- les éventuels journaux techniques.[cite:7]

### États métier de l’action

| Statut | Signification |
|---|---|
| **Proposée** | Action calculée mais non encore arbitrée [cite:7] |
| **À confirmer** | Action exécutable en attente d’accord explicite [cite:7] |
| **Approuvée** | Action validée pour exécution ou planification [cite:7] |
| **Refusée** | Action rejetée humainement [cite:7] |
| **Différée** | Action reportée avec justification [cite:7] |
| **En cours** | Action en cours d’exécution ou de mise en œuvre [cite:7] |
| **Réussie** | Résultat conforme à l’objectif [cite:7] |
| **Échouée** | Action lancée mais non aboutie [cite:7] |
| **Vérifiée** | Contrôle post-action réalisé [cite:7] |
| **Clôturée** | Action terminée et figée [cite:7] |

## Niveaux de confiance

### Rôle

Le moteur doit exprimer la confiance dans ses conclusions.[cite:7] Une conclusion sans mesure de confiance n’est pas suffisamment exploitable dans un audit traçable.[cite:7]

### Sources de confiance

Le niveau de confiance dépend notamment :

- de la qualité de la source ;[cite:7]
- de l’intégrité de la preuve ;[cite:7]
- de la fraîcheur du fait ;[cite:7]
- de la cohérence avec d’autres sources ;[cite:7]
- de la complétude des faits requis ;[cite:7]
- de la qualité d’identification de l’actif concerné.[cite:7]

### Effets métier

| Niveau de confiance | Effet attendu |
|---|---|
| **Élevé** | Le constat peut être confirmé si les autres conditions sont remplies [cite:7] |
| **Moyen** | Le constat peut être présenté avec réserve ou priorisé avec prudence [cite:7] |
| **Faible** | La revue humaine, la collecte complémentaire ou la réserve sont privilégiées [cite:7] |
| **Insuffisant** | Aucune conclusion ferme ; blocage ou vérification complémentaire [cite:7] |

## Gestion des données incomplètes, contradictoires ou incertaines

Le moteur doit gérer explicitement les situations suivantes.[cite:7]

| Situation | Réponse attendue du moteur |
|---|---|
| Fait manquant | Réserve, baisse de couverture, demande de complément [cite:7] |
| Sources contradictoires | Constat à confirmer, conservation des sources concurrentes, escalade possible [cite:7] |
| Preuve non intègre | Rejet du fait et journalisation [cite:7] |
| Périmètre ambigu | Blocage de la phase concernée, explication et procédure de résolution [cite:7] |
| Actif non identifié | Réserve ou constat à identifier, sans action destructive [cite:7] |
| Confiance insuffisante | Pas de conclusion ferme, revue humaine ou contrôle complémentaire [cite:7] |

L’incertitude n’est pas un défaut d’implémentation ; c’est un état métier que le moteur doit exposer clairement.[cite:7]

## Cas spécifique du réseau ambigu

Lorsque le réseau observé est public, partagé, non qualifié ou ambigu, la phase 1 doit être bloquée.[cite:7] Ce blocage n’est pas un simple message d’erreur : il constitue une sortie métier du moteur de règles.[cite:7]

Le moteur doit alors produire :

- le motif de blocage ;[cite:7]
- le risque associé ;[cite:7]
- les critères manquants ou contradictoires ;[cite:7]
- la procédure de résolution ;[cite:7]
- l’état de blocage de la phase.[cite:7]

La résolution du blocage doit ensuite être journalisée comme événement de reprise.[cite:7]

## Revue humaine et escalade

Une revue humaine est requise lorsque la décision dépasse la seule observation technique ou lorsque l’incertitude est trop forte.[cite:7]

### Cas typiques d’escalade

- périmètre ambigu, incomplet ou contradictoire ;[cite:7]
- preuves insuffisantes pour un constat important ;[cite:7]
- contradiction entre collecte système et déclaration humaine ;[cite:7]
- modification manuelle d’une priorité ;[cite:7]
- acceptation de risque ;[cite:7]
- report d’action sensible ;[cite:7]
- exécution d’une correction ;[cite:7]
- validation finale du rapport.[cite:7]

### Données de revue à conserver

Toute revue humaine doit conserver :

- l’identité de l’acteur ;[cite:7]
- le motif ;[cite:7]
- les éléments examinés ;[cite:7]
- la décision prise ;[cite:7]
- les effets sur les états métier ;[cite:7]
- l’horodatage ;[cite:7]
- les éventuelles actions ou réserves dérivées.[cite:7]

## Traçabilité et explicabilité

Le moteur doit pouvoir répondre, pour chaque sortie utile, aux questions suivantes :

1. Quelle règle a été appliquée et dans quelle version ?[cite:7]
2. Quels faits d’entrée ont été utilisés ?[cite:7]
3. Quelles preuves soutiennent ces faits ?[cite:7]
4. Quelles préconditions étaient satisfaites ou non ?[cite:7]
5. Quel résultat logique a été obtenu ?[cite:7]
6. Quel niveau de confiance a été retenu et pourquoi ?[cite:7]
7. Quel constat a été créé, confirmé, réservé ou écarté ?[cite:7]
8. Quelle priorité a été calculée et selon quels critères ?[cite:7]
9. Quelle action a été proposée, confirmée, exécutée, refusée ou différée ?[cite:7]
10. Quelle décision humaine a modifié ou validé le flux ?[cite:7]

Cette exigence d’explicabilité garantit que le moteur reste audit-able, maintenable et défendable, y compris en cas de contestation du résultat ou de relecture postérieure.[cite:7]

## Sorties du moteur

Le moteur de règles peut produire les objets de sortie suivants :

- faits qualifiés ;[cite:7]
- résultats de règles ;[cite:7]
- constats ;[cite:7]
- réserves ;[cite:7]
- blocages de phase ;[cite:7]
- priorités ;[cite:7]
- actions ;[cite:7]
- événements de revue humaine ;[cite:7]
- données structurées pour le rapport.[cite:7]

Ces sorties doivent être persistées dans le modèle métier et réutilisables aussi bien pour le rapport final que pour l’espace de suivi.[cite:7]

## Intégration avec le modèle de données

Le moteur s’appuie directement sur les entités métier déjà définies :

- **Audit** pour le contexte racine ;[cite:7]
- **Session** pour le contexte d’exécution ;[cite:7]
- **Acteur** pour les validations et revues ;[cite:7]
- **Actif** pour le rattachement technique et métier ;[cite:7]
- **Preuve** pour la justification ;[cite:7]
- **Constat** pour la restitution des résultats ;[cite:7]
- **Priorité** pour l’ordonnancement ;[cite:7]
- **Action** pour le traitement ;[cite:7]
- **Rapport** pour la restitution finale.[cite:7]

Il exploite également les entités transverses recommandées : **Fait**, **Règle**, **Décision**, **Réserve**, **Couverture**, **Journal d’événements** et **Périmètre**.[cite:7]

## Synthèse

Le moteur de règles proposé constitue le cœur logique de la couche d’audit.[cite:7] Il transforme des données observées ou déclarées en sorties métier robustes, traçables, explicables et compatibles avec une architecture modulaire.[cite:7]

Sa valeur principale est de produire une vérité structurée sans boîte noire : les constats, priorités, réserves, blocages et actions sont tous rattachés à des règles identifiées, à des faits normalisés, à des preuves conservées et à des décisions humaines explicitement journalisées.[cite:7]

Cette formalisation fournit une base suffisamment stable pour rédiger ensuite le pseudocode global du parcours, le pseudocode détaillé des modules principaux et la logique d’orchestration du traitement des erreurs, reprises et contrôles de cohérence.[cite:7]
