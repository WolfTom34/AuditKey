# Modèle de données métier — Parcours d’audit de sécurité

## Objet du document

Ce document formalise le modèle de données métier du parcours d’audit de sécurité à partir du backbone utilisateur V3 et des arbitrages complémentaires déjà retenus sur la clé physique, le périmètre, la poursuite de la phase 2, le suivi, la conservation et la traçabilité des décisions.[cite:7]

Le modèle est structuré autour des entités métier imposées : **Audit**, **Session**, **Acteur**, **Actif**, **Preuve**, **Constat**, **Priorité**, **Action** et **Rapport**.[cite:7] Il vise à fournir une base cohérente pour la persistance métier, la traçabilité, le moteur de règles, la génération du rapport et le suivi post-audit.[cite:7]

Les points encore non arbitrés sont exclus du présent document comme sujets de décision ultérieure ; ils ne bloquent pas la formalisation du modèle de données métier de référence.[cite:7]

## Principes de modélisation

Le modèle doit préserver la chaîne complète de valeur du produit : **audit → collecte de faits et preuves → constats → priorités → actions → rapport → suivi**.[cite:7] Il doit également permettre la reprise de session, l’identification précise des actifs, l’enregistrement des réserves de couverture et la reconstitution de toute décision humaine ou système.[cite:7]

Chaque donnée persistante utile est rattachée à un audit unique, journalisée, versionnable et replacée dans son contexte d’exécution : session, acteur, actif, état du périmètre, état de la clé, état du poste et niveau de couverture.[cite:7]

## Vue relationnelle d’ensemble

| Entité | Relations principales |
|---|---|
| **Audit** | Possède des sessions, acteurs, actifs, constats, priorités, actions et rapports [cite:7] |
| **Session** | Appartient à un audit ; est ouverte par un acteur ; peut contenir des sous-sessions [cite:7] |
| **Acteur** | Intervient dans un audit et réalise, confirme ou valide des événements, preuves, décisions et actions [cite:7] |
| **Actif** | Appartient à un audit et peut être couvert par plusieurs sessions, preuves, constats et actions [cite:7] |
| **Preuve** | Est liée à un actif, une session, un constat ou une action [cite:7] |
| **Constat** | Est construit à partir de faits et de preuves et porte sur un actif ou sur le périmètre global [cite:7] |
| **Priorité** | Qualifie un ou plusieurs constats et ordonne le traitement [cite:7] |
| **Action** | Répond à un ou plusieurs constats ; peut être confirmée, exécutée, refusée ou suivie [cite:7] |
| **Rapport** | Consolide les constats, priorités, actions, réserves et niveau de couverture [cite:7] |

## Entité Audit

| Élément | Définition |
|---|---|
| Rôle | Dossier métier racine représentant une mission d’audit complète |
| Attributs principaux | `audit_id`, référence mission, organisation, date de création, date d’activation, état, version de périmètre, couverture, date d’expiration |
| Relations | 1 Audit → N Sessions, Acteurs, Actifs, Constats, Priorités, Actions, Rapports |
| Cycle de vie | Créé → Préparé → Activable → Actif → En audit → En rapport → Clôturé → En suivi → Expiré → Supprimé |
| Règles d’intégrité | Une mission ne peut avoir qu’un seul auditeur actif ; la conservation démarre à l’activation ; l’audit ne peut être clôturé sans rapport validé |
| Traçabilité | Référence contractuelle, identité de l’organisation, état de la clé, événements d’activation, versions de périmètre, couverture calculée |

L’entité **Audit** est l’agrégat principal de tout le modèle.[cite:7] Aucune session, preuve, action ou sortie de rapport ne peut exister sans rattachement à un audit unique.[cite:7]

Elle porte également les informations nécessaires à la conservation, à la clôture, à l’ouverture du suivi et à la synthèse globale de couverture de mission.[cite:7]

## Entité Session

| Élément | Définition |
|---|---|
| Rôle | Unité d’exécution horodatée correspondant à un parcours complet ou à une partie de parcours |
| Attributs principaux | `session_id`, `audit_id`, type, `parent_session_id`, acteur initiateur, début, fin, état, poste ou actif cible, contexte réseau, état clé |
| Relations | N Sessions → 1 Audit ; 1 Session → N sous-sessions, preuves, événements et résultats |
| Cycle de vie | Ouverte → En cours → Suspendue / Interrompue → Reprise → Clôturée |
| Règles d’intégrité | Toute sous-session référence une session parente ; une session ne peut écrire que dans son audit ; une session interrompue doit avoir un motif |
| Traçabilité | Horodatages, acteur, machine ou actif concerné, version applicative, état clé, droits utilisés, motif de suspension ou reprise |

Une session peut contenir des sous-sessions, par exemple pour un audit de poste, une correction, un contrôle ciblé ou une reprise après incident.[cite:7] Cette granularité permet de reconstituer l’ordre exact des opérations sans confondre la mission complète avec une exécution locale.[cite:7]

## Entité Acteur

| Élément | Définition |
|---|---|
| Rôle | Personne ou rôle système ayant une responsabilité, une autorisation ou une décision dans l’audit |
| Attributs principaux | `actor_id`, `audit_id`, type, nom affiché, statut, empreinte d’authentification, délégation, date d’expiration, niveau d’autorisation |
| Types | Dirigeant, Auditeur, Système, Service technique |
| Relations | 1 Acteur → N sessions initiées, validations, décisions, actions, événements |
| Cycle de vie | Invité / Déclaré → Actif → Expiré / Révoqué → Archivé |
| Règles d’intégrité | Un seul acteur de type Auditeur actif par audit ; le dirigeant est requis pour l’activation finale et la validation du rapport |
| Traçabilité | Création, authentifications réussies ou échouées, délégation, expiration, révocation, actions réalisées |

Le rôle **Auditeur** a une cardinalité métier de 1 par audit, tandis que le **Dirigeant** conserve l’autorité sur l’activation, la déclaration initiale et la validation finale du rapport.[cite:7]

## Entité Actif

| Élément | Définition |
|---|---|
| Rôle | Équipement, système, compte ou composant inclus, observé ou exclu du périmètre |
| Attributs principaux | `asset_id`, `audit_id`, type, nom, propriétaire, criticité déclarée, état de périmètre, statut d’identification, MAC, nom d’hôte, IP, numéro de série, OS, réseau |
| Relations | 1 Actif → N preuves, constats, sessions d’audit poste et actions |
| Cycle de vie | Déclaré → Observé → Confirmé / À qualifier / À identifier → Audité partiellement / Complètement → Hors périmètre / Archivé |
| Règles d’intégrité | Un actif exclu ne peut être audité ; une MAC ou un numéro de série ne peut être dupliqué dans un même audit sans alerte de rapprochement |
| Traçabilité | Source de découverte, date et heure d’observation, attributs observés, rapprochements, confirmations humaines, historique de périmètre |

L’identification d’un actif poste repose prioritairement sur l’adresse MAC et le nom du poste, avec l’adresse IP comme contrôle complémentaire et le numéro de série comme voie de confirmation secondaire lorsque la correspondance n’est pas suffisamment fiable.[cite:7]

## Entité Preuve

| Élément | Définition |
|---|---|
| Rôle | Élément probant brut ou dérivé, rattaché à une collecte, une décision, une correction ou un constat |
| Attributs principaux | `evidence_id`, `audit_id`, `session_id`, `asset_id`, type, source, contenu ou référence, horodatage, empreinte d’intégrité, niveau de confiance, sensibilité |
| Types | Résultat de contrôle, journal, configuration observée, capture, document, déclaration humaine, résultat de correction |
| Relations | N Preuves → 1 Audit ; 1 Preuve peut alimenter N constats ; 1 Action peut produire N preuves |
| Cycle de vie | Capturée → Validée / Contestée → Archivée → Expirée / Supprimée |
| Règles d’intégrité | Une preuve doit avoir une source, un horodatage et une empreinte d’intégrité ; une preuve sensible ne peut pas apparaître dans le rapport partageable |
| Traçabilité | Collecteur ou acteur source, version du collecteur, contexte d’exécution, hash, chaîne de conservation, accès et exportations |

La preuve constitue la base de l’explicabilité : aucun constat présenté comme factuel ne doit exister sans au moins une preuve ou une déclaration explicitement marquée comme telle.[cite:7]

## Entité Constat

| Élément | Définition |
|---|---|
| Rôle | Résultat interprété décrivant une faiblesse, un écart, une exposition, une réserve ou un point conforme |
| Attributs principaux | `finding_id`, `audit_id`, `asset_id` optionnel, catégorie, titre, description, statut, gravité, confiance, impact, exposition, règle source |
| Relations | N Constats → 1 Audit ; 1 Constat peut être lié à N preuves, N priorités et N actions |
| Cycle de vie | Brouillon → Évalué → Confirmé / À confirmer → Traité / Accepté / Écarté → Archivé |
| Règles d’intégrité | Un constat confirmé doit contenir une règle source et au moins une preuve ; un constat accepté, écarté ou non retenu doit être motivé |
| Traçabilité | Faits d’entrée, identifiant de règle, version de règle, preuves, acteur de qualification, historique de statut |

Le modèle doit permettre d’exprimer explicitement l’incertitude : un constat peut être négatif, positif ou en attente de confirmation, sans que l’absence de certitude soit artificiellement transformée en gravité technique.[cite:7]

## Entité Priorité

| Élément | Définition |
|---|---|
| Rôle | Qualification de l’ordre de traitement d’un ou plusieurs constats |
| Attributs principaux | `priority_id`, `audit_id`, niveau, rang, justification, impact métier, urgence, exploitabilité, confiance, statut |
| Relations | 1 Priorité peut regrouper N constats et ordonner N actions |
| Cycle de vie | Calculée → Revue → Confirmée → Repriorisée → Clôturée |
| Règles d’intégrité | Toute priorité doit référencer les constats qu’elle compose ; toute modification manuelle doit être justifiée |
| Traçabilité | Méthode de calcul, règles, variables d’entrée, auteur de la revue, historique des changements |

La priorité ne se confond pas avec la gravité brute : elle doit conserver la justification de l’ordre de traitement, notamment l’impact métier, l’urgence, l’exposition, la criticité déclarée et la confiance accordée aux faits observés.[cite:7]

## Entité Action

| Élément | Définition |
|---|---|
| Rôle | Mesure corrective, décision de traitement ou vérification à réaliser |
| Attributs principaux | `action_id`, `audit_id`, titre, description, type, propriétaire, échéance, statut, confirmation requise, résultat, preuves d’exécution |
| Types | Correction technique, mesure organisationnelle, contrôle complémentaire, acceptation de risque, report, vérification de suivi |
| Relations | 1 Action peut répondre à N constats et produire N preuves ; 1 Action peut être suivie par N sessions ciblées |
| Cycle de vie | Proposée → À confirmer → Approuvée / Refusée / Différée → En cours → Réussie / Échouée / Vérifiée → Clôturée |
| Règles d’intégrité | Une action exécutable doit exiger une confirmation explicite ; une action refusée, différée ou échouée doit comporter une justification |
| Traçabilité | Créateur, approbateur, exécuteur, horodatages, paramètres, résultat, journal système, preuve avant ou après |

Les actions de correction ne peuvent pas être exécutées silencieusement : elles doivent être comprises, confirmées et journalisées, avec distinction explicite entre action appliquée, différée, refusée et échouée.[cite:7]

## Entité Rapport

| Élément | Définition |
|---|---|
| Rôle | Restitution figée et traçable de l’état de l’audit, des réserves, des constats, des priorités et des actions |
| Attributs principaux | `report_id`, `audit_id`, version, type, statut, couverture, pourcentage non couvert, réserves, résumé, date de génération, date de validation |
| Types | Interne détaillé, partageable expurgé, aperçu de validation, comparaison de suivi |
| Relations | 1 Rapport → N constats, priorités, actions et réserves ; 1 Audit → N versions de rapport |
| Cycle de vie | Non générable → Générable avec réserves / Générable → Prévisualisé → Validé → Exporté → Archivé |
| Règles d’intégrité | Un rapport final requiert la validation du dirigeant ; un rapport partageable ne doit pas contenir de preuve sensible ; un rapport doit exposer explicitement les réserves |
| Traçabilité | Version de données, règles employées, couverture, validation du dirigeant, export, horodatages, empreinte du document |

Le rapport final est validé une seule fois, à la fin du parcours, par le dirigeant.[cite:7] Il doit faire apparaître la couverture, la part non couverte et les réserves associées afin d’éviter toute confusion entre périmètre partiel et évaluation exhaustive.[cite:7]

## Entités transverses recommandées

Les neuf entités principales sont nécessaires mais insuffisantes pour garantir une implémentation robuste, traçable et explicable.[cite:7] Les entités transverses suivantes sont recommandées pour compléter le modèle fonctionnel.[cite:7]

| Entité transverse | Rôle |
|---|---|
| **Périmètre** | Versionner le périmètre, les exclusions, les sous-réseaux et les amendements [cite:7] |
| **Fait** | Stocker un résultat brut normalisé avant interprétation par le moteur de règles [cite:7] |
| **Règle** | Identifier la logique ayant transformé des faits en constats [cite:7] |
| **Décision** | Conserver une confirmation, un refus, un report ou une validation humaine [cite:7] |
| **Journal d’événements** | Porter l’historique système et métier immuable et horodaté [cite:7] |
| **Réserve** | Formaliser les zones non observées, incertaines ou dégradées [cite:7] |
| **Couverture** | Calculer la complétude par phase, actif, module et audit global [cite:7] |
| **Périphérique clé** | Représenter l’état, la licence, l’intégrité et les incidents du support physique [cite:7] |

Ces entités ne remplacent pas les neuf objets métier imposés ; elles apportent les structures nécessaires au moteur de règles, à la traçabilité complète et à la gestion des états complexes.[cite:7]

## Règles d’intégrité transverses

- Toute donnée persistante doit être rattachée à un `audit_id`.[cite:7]
- Toute modification métier significative doit produire un événement de journal horodaté.[cite:7]
- Toute décision humaine doit référencer un acteur authentifié.[cite:7]
- Toute décision sensible doit conserver son motif, son contexte et son état antérieur.[cite:7]
- Toute preuve doit contenir sa source, son horodatage, son niveau de confiance et une empreinte d’intégrité.[cite:7]
- Tout constat confirmé doit référencer une règle et au moins une preuve.[cite:7]
- Toute action exécutée doit porter une confirmation explicite, un acteur exécuteur et un résultat.[cite:7]
- Toute donnée collectée hors périmètre doit être rejetée ou marquée comme non exploitable.[cite:7]
- Toute réserve doit se propager jusqu’au rapport tant qu’elle n’est pas levée.[cite:7]
- Toute suppression issue de la politique de conservation doit être journalisée.[cite:7]

## Données minimales de traçabilité

Chaque objet métier doit inclure, directement ou via un journal lié, les informations minimales suivantes.[cite:7]

- Identifiant stable.[cite:7]
- `audit_id`.[cite:7]
- Créateur ou source.[cite:7]
- Date de création et date de dernière modification.[cite:7]
- Version ou révision.[cite:7]
- État courant et historique des transitions.[cite:7]
- Contexte d’exécution : session, actif, poste, réseau, version applicative.[cite:7]
- Justification de la décision, lorsqu’un objet résulte d’une action humaine.[cite:7]
- Références aux preuves, règles, actions et rapports qui en dépendent.[cite:7]

Cette structure de traçabilité permet de reconstituer de bout en bout : qui a fait quoi, sur quel actif, à quel moment, à partir de quelle preuve, selon quelle règle, avec quelle décision et quel résultat.[cite:7]

## Synthèse

Le modèle de données métier proposé fournit une base cohérente pour représenter l’audit comme agrégat principal, structurer les exécutions en sessions, qualifier les acteurs, modéliser les actifs, conserver les preuves, produire les constats, hiérarchiser les priorités, piloter les actions et figer la restitution dans des rapports versionnés.[cite:7]

Sa propriété essentielle est la traçabilité complète et explicable : chaque objet métier possède un rôle clair, des relations cohérentes, un cycle de vie, des règles d’intégrité et les informations nécessaires à la reconstitution du parcours, des décisions et des réserves.[cite:7]
