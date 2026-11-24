# Alliance Audit Key — Étape 4 : présentation et mise en confiance
## Pseudocode fonctionnel consolidé et vérification des enchaînements

Version 0.1 — 29 octobre 2026
Statut : base de conception et de faisabilité ; vérification documentaire et modèle réduit, pas qualification de production.

## 1. Objet et autorité des éléments

Ce document unique rassemble les sept séquences développées et acceptées comme base de travail dans la conversation. Il contient les contenus, l’orchestration, les données logiques, les retours/reprises, le raccordement 3 → 4 → 5 et les résultats de vérification. Aucun fichier du projet source n’a été modifié.

Sources : `Audit/parcours-utilisateur-v3.md` pour les objectifs et l’ordre ; `Audit/AAK_Catalogue_Commandes_v2.md` pour les capacités/limites ; `Audit/reference-generale-v1-edition-travail.md` pour les corrections d’autorité, notamment suivi hors V1, isolation et absence de pouvoir opérationnel d’Alfred. Les anciens pseudocodes d’orchestration sont des raccordements à adapter, pas des implémentations démontrées. [file:92][file:93][file:94][file:95]

Les libellés, enchaînements pédagogiques et trois modes viennent de la conversation. Les structures, identifiants, versions, garde de sortie, contrats de stockage et algorithmes de navigation sont des propositions techniques de consolidation, non des décisions matérielles ou cryptographiques validées. Toute dépendance non implémentée reste ouverte.

## 2. Vérification documentaire préalable : corrections retenues

| Point vérifié | Correction/consolidation | Statut |
|---|---|---|
| Ordre des séquences | Accueil placé avant rôles, puis déroulement, lecture, couverture, accompagnement, synthèse | Cohérent |
| Rôle de l’étape 4 | Présentation seulement ; aucune déclaration ou autorisation réelle | Conforme au parcours |
| Confusion étape 4/5 | « Passer aux déclarations » est une navigation ; pas validation d’un périmètre encore à déclarer | Clarification proposée, référence source à aligner |
| Quiz et visite | Facultatifs ; absence de score, seuil ou preuve de compréhension | Conservé |
| Retour depuis synthèse | Relecture puis retour au même contexte ; pas remise à zéro ni chaîne imposée | Explicité |
| Navigation libre vers synthèse | Possible, mais choix d’accompagnement explicite encore nécessaire pour finaliser la configuration proposée | Garde UX, pas autorisation sécurité |
| Mode sélectionné vs confirmé | Le brouillon de sélection ne remplace pas le mode confirmé | Corrigé |
| Mode ponctuel | Une reformulation ne change pas la préférence générale | Conservé |
| Reprise | Seulement depuis un checkpoint vérifié ; aucune sauvegarde annoncée sans preuve | Explicité |
| Authentification pré-code | Accès limité issu de l’étape 3 ; ne pas exiger le code dirigeant avant sa création, ni inventer un acteur authentifié | Explicité |
| Suivi | La frise conserve l’étape 9, mais le module interactif est hors V1 ; pas de promesse V1 de contrôles de suivi | Correction d’autorité |
| Ancien RunAudit | Insérer étape 4 avant déclarations, sans répéter activation ni réinitialiser état | Raccordement à implémenter |
| Publication des capacités | Catalogue = spécification, pas preuve de disponibilité ; contenu lié à une version livrée | Corrigé |

La correction concernant le suivi remplace la promesse trop large de la première rédaction de S03 : la référence générale précise que l’espace de suivi est une frontière V1.5, tandis que le plan d’action et les résultats avant/après restent dans le rapport V1. [file:94]

La formulation ambiguë de l’étape 4 du V3 (« confirme la poursuite ... dans le périmètre déclaré ») est interprétée ici comme poursuite vers les déclarations, sans autorisation anticipée. Proposition de remplacement : « Le dirigeant termine la présentation et choisit de poursuivre vers les déclarations. Cette action ne vaut ni validation du périmètre ni autorisation de lancer les opérations techniques. » Cette consolidation ne modifie pas le fichier de référence. [file:92]

## 3. Invariants et frontière des effets

I01. Étape métier courante = 4 pendant toute la découverte ; sous-séquence pédagogique distincte.
I02. Pas de scan, collecte système, exécution shell, correction, export de rapport ou accès distant dans les handlers de l’étape 4.
I03. Les seules mutations autorisées sont la présentation locale, les métadonnées pédagogiques et la préférence d’accompagnement dans le contexte prévu ; jamais périmètre, délégation, codes, constats, score ou date d’activation.
I04. Aucun quiz ne produit une preuve métier, un niveau de sécurité ou une identité authentifiée.
I05. Tous les exemples portent une étiquette fictif/démonstration ; leurs identifiants ne rejoignent pas le magasin des actifs réels.
I06. Une limite importante reste visible dans chaque mode. Plus de détails n’autorise ni données inventées ni fonctions supplémentaires.
I07. Aucune progression de découverte ne confère de capacité d’audit.
I08. Une navigation vers une étape future ouvre seulement sa description ; aucun événement de phase réelle.
I09. Une navigation en relecture ne modifie pas le point métier autorisé ni le checkpoint de la phase opérationnelle.
I10. La préférence est rattachée au contexte de découverte ; attribution durable à un acteur seulement selon un contrat d’identité explicite.
I11. Le module fonctionne hors ligne ; contenu approuvé local possible sans LLM. Pas de télémétrie ni de cloud. [file:94]
I12. Un checkpoint absent, indisponible, corrompu et incompatible sont distingués. Aucun état inconnu interprété comme « présentation terminée ».
I13. La sortie vers l’étape 5 ne crée aucune autorisation ; celle-ci reste dans son workflow.
I14. Retrait A ou perte d’accès = arrêt des interactions et des réponses en cours ; aucune écriture vers un poste de secours.
I15. Un succès simulé est marqué TEST ; pas de qualification matérielle ou de durabilité réelle déduite.

## 4. Graphe nominal et navigation

```text
Entrée autorisée depuis étape 3
  → S01 Accueil/cockpit
  → S02 Qui fait quoi
  → S03 Déroulement
  → S04 Nature des informations
  → S05 Couverture/limites
  → S06 Accompagnement
  → S07 Synthèse
  → demande explicite d’ouverture étape 5
  → contrat de sortie confirmé
  → déclarations (hors de ce document)
```

La navigation libre par sommaire peut ouvrir S01..S07. « Suivant » suit l’ordre nominal sans imposer la réussite des exercices. S06 exige une confirmation de mode pour son bouton principal et S07 exige un mode confirmé pour la sortie proposée ; on peut néanmoins naviguer ailleurs sans choisir. Aucun taux de consultation minimal ni nombre de bonnes réponses n’est requis.

« Revoir » depuis S07 ouvre la section en mode REVIEW avec une destination de retour. Son bouton principal devient « Revenir à la synthèse ». En relecture, « Suivant » ne fait pas recommencer la chaîne ; on revient à l’ancre. Changer volontairement de section via le sommaire sort du mode REVIEW. Modifier l’accompagnement depuis S07 ouvre S06 en REVIEW et revient à S07 après confirmation. Ce comportement est une règle UX proposée pour éviter les boucles. La sortie S06 en navigation/relecture efface le brouillon non confirmé, jamais le mode confirmé.

## 5. Modèle logique et interfaces

```text
Stage4Entry:
    audit_id, entry_context_ref, activation_confirmation_ref
    access_class: INITIAL_SETUP | BOOTSTRAP_RESUME | AUTHORIZED_RESUME
    authorized_target, access_revision, environment: PRODUCTION | TEST

Stage4ViewState:
    audit_id, entry_context_ref, content_version
    current_section: S01..S07
    navigation_mode: NORMAL | REVIEW
    return_anchor_optional
    opened_content_ids: SET
    revealed_feedback_ids: SET
    demo_step: DECLARATION | OBSERVATION | CONFIRMATION | MISSING
    cockpit_discovered_ids: SET
    selected_mode_draft: NONE | PAS_A_PAS | COMPRENDRE | DETAILS
    confirmed_mode: NONE | PAS_A_PAS | COMPRENDRE | DETAILS
    status: IN_PROGRESS | PAUSED | HANDOFF_PENDING | COMPLETED
    snapshot_revision, checkpoint_status

CheckpointStatus:
    NOT_ATTEMPTED | CONFIRMED | NO_EFFECT | UNKNOWN | INVALID | UNAVAILABLE

ReadCheckpointResult:
    status: VERIFIED | VERIFIED_ABSENT | UNAVAILABLE | INVALID | INCOMPATIBLE
    record_optional, revision_optional

PresentationCatalog:
    content_version, delivery_version, integrity_verified
    generic_approved_content, delivery_capability_statuses
    fixture_ids, allowed_section_ids, allowed_content_ids

CapabilitiesStatus:
    AVAILABLE_VERIFIED | SPECIFIED_NOT_DELIVERED | UNAVAILABLE | UNKNOWN

ViewContext:
    runtime-only display metadata authorized for this entry
    no codes, no secrets, no actual findings or network inventory
```

Le modèle ne crée pas un compte dirigeant et ne suppose pas que l’Envelope ID déchiffre le dossier.

| Port | Contrat et indisponibilité |
|---|---|
| ENTRY/GUARDS | Vérifier le contexte d’entrée issu de l’étape 3, A présent et droits de présentation encore valides. Ne pas utiliser une simple préférence comme autorisation. Refus/inconnu = blocage. |
| CATALOG | Contenus locaux approuvés, intégrité et correspondance de version. Contenu non vérifié = pas d’affichage comme source fiable. Sans manifeste de livraison, discours générique « prévu/non établi », jamais disponibilité supposée. |
| CHECKPOINT | Lire/écrire uniquement la progression pédagogique liée à audit+contexte+version ; persistance protégée sur support autorisé. Aucun succès implicite. UNKNOWN bloque les nouvelles écritures jusqu’à réconciliation. |
| HANDOFF | Transaction logique idempotente qui confirme fin de présentation, mode et route vers étape 5 sans modifier autorisations. Sur UNKNOWN, réconciliation avant nouvelle demande. Réalisation technique ouverte. |
| UI | Événements typés, section et contenu issus de listes autorisées ; texte échappé ; navigation clavier et texte équivalent sans dépendance à la couleur. |
| ALFRED_LOCAL | Explications pédagogiques hors ligne et sans outils système. Réponses bornées aux contenus approuvés ; pas de mutation métier. Sans IA disponible, contenus statiques approuvés. |
| AUDIT_LOG | Événements minimaux de navigation/configuration selon politique à définir ; aucun stockage brut de questions, codes ou réponses de quiz par défaut. Échec distingué de réussite. |

Les écritures pédagogiques ne remplacent pas le protocole Q-019 d’activation. Le backend et les stratégies de commit restent à implémenter/qualifier ; la faisabilité peut utiliser des doublures marquées.

## 6. Catalogue complet des sept séquences

Notation : les objets JSON ci-dessous décrivent le contenu, pas des commandes. Les indices `correct` commencent à zéro. Chaque situation ajoute un choix « Expliquez-moi ». Réponse incorrecte = explication immédiate bienveillante, sans pénalité. L’utilisateur n’a pas à recommencer pour avancer. Chaque `feedback` est une réponse approuvée, non une conclusion issue d’un contrôle réel.

### S01 — Accueil et repérage du cockpit

```json
{
  "accueil": "Bienvenue dans Alliance Audit Key. Je suis Alfred, votre accompagnant dans ce parcours. Avant les déclarations et les opérations techniques, découvrons votre environnement, les rôles, le déroulement et les limites du produit. Cette présentation ne lance aucun scan.",
  "actions": [
    "Découvrir mon cockpit",
    "Voir les séquences de présentation"
  ],
  "reperes": [
    {
      "id": "CONTEXTE",
      "texte": "Ce repère situe la mission à laquelle l’interface se rapporte. Les déclarations seront abordées ensuite.",
      "interaction": "Afficher les informations de mission",
      "effet": "Déplier seulement les métadonnées préparées disponibles et autorisées ; aucune édition ni accès implicite aux documents sensibles."
    },
    {
      "id": "PROGRESSION",
      "texte": "Vous êtes à l’étape 4 — Présentation. Découvrir une étape future ne la démarre pas.",
      "interaction": "Repérer l’étape actuelle",
      "effet": "Ouvrir une fiche pédagogique ; aucun changement de phase métier."
    },
    {
      "id": "DIALOGUE",
      "texte": "Vous pouvez demander une explication, un exemple ou une reformulation.",
      "interaction": "Explique-moi à quoi sert cette présentation",
      "effet": "Réponse : comprendre le produit avant les déclarations et les opérations. La conversation ne remplace pas une autorisation."
    },
    {
      "id": "CONTENU",
      "texte": "Ici se trouvent les explications et les actions disponibles. La portée d’une action doit être claire.",
      "interaction": "Voir l’explication / Revenir au résumé",
      "effet": "Ouvrir/fermer une carte fictive. Aucun changement de périmètre, de droits ou de résultats."
    }
  ],
  "sortie": "Vous savez où vous situer et où demander une explication. Découvrons maintenant qui intervient dans votre audit.",
  "bouton_suivant": "Découvrir qui fait quoi"
}
```

### S02 — Qui fait quoi ?

```json
{
  "introduction": "Vous cadrez la mission. L’auditeur réalise les opérations prévues. Je vous accompagne pour comprendre ce que vous voyez et ce que vous pouvez faire. Ces situations ne déclenchent aucune action réelle.",
  "actions": [
    "Découvrir les rôles",
    "Voir directement la synthèse"
  ],
  "cartes": {
    "DIRIGEANT": "Cadre et valide : présentation de l’entreprise, désignation de l’auditeur ou choix de réaliser lui-même l’audit, périmètre et confirmations prévues à l’étape 5 ; validation du rapport final avec son code à l’étape 8.",
    "AUDITEUR": "Conduit l’audit opérationnel dans le cadre autorisé : lance les phases, confirme les rapprochements nécessaires, consulte les constats et documente les décisions de traitement.",
    "ALFRED": "Explique les actions, les résultats, leurs limites et les suites possibles. Ne produit ni ne modifie les verdicts, scores et priorités.",
    "PRODUIT": "Exécute les contrôles autorisés et vérifie les prérequis. Le moteur de règles établit verdicts, scores et priorités. Ce n’est pas une quatrième personne à désigner."
  },
  "situations": [
    {
      "id": "ROLE_SCOPE",
      "question": "Qui valide le périmètre autorisé ?",
      "choices": [
        "Le dirigeant",
        "L’auditeur",
        "Alfred"
      ],
      "correct": 0,
      "feedback": "Le dirigeant valide le périmètre. Le produit applique ses contrôles avant les opérations actives. Cette validation viendra à l’étape 5, pas dans cet exercice."
    },
    {
      "id": "ROLE_ASSET",
      "question": "Qui confirme le rapprochement prévu avec un poste physique ?",
      "choices": [
        "Le dirigeant dans son rôle de dirigeant",
        "L’auditeur",
        "Alfred"
      ],
      "correct": 1,
      "feedback": "L’auditeur réalise la confirmation prévue. Alfred explique les informations à relever ; le produit conserve le résultat. Sans confirmation, l’équipement reste à identifier."
    },
    {
      "id": "ROLE_RULES",
      "question": "Qui établit les verdicts, scores et priorités techniques ?",
      "choices": [
        "Alfred",
        "Le moteur de règles",
        "L’utilisateur au cours de cette présentation"
      ],
      "correct": 1,
      "feedback": "Le moteur de règles, selon les données et règles applicables. Alfred explique ces résultats."
    },
    {
      "id": "ROLE_FIX",
      "question": "Qui choisit d’appliquer, différer ou refuser une correction proposée dans le parcours ?",
      "choices": [
        "L’auditeur",
        "Alfred automatiquement",
        "Le moteur de règles automatiquement"
      ],
      "correct": 0,
      "feedback": "L’auditeur décide dans le parcours prévu. Alfred peut expliquer. Aucune correction silencieuse ; les décisions sont tracées. Aucun bouton de correction réel ici."
    },
    {
      "id": "ROLE_REPORT",
      "question": "Qui valide le rapport final ?",
      "choices": [
        "Le dirigeant",
        "Alfred",
        "Le moteur de règles"
      ],
      "correct": 0,
      "feedback": "Le dirigeant valide le rapport final avec son code. Cet exercice ne demande pas cette validation."
    }
  ],
  "approfondissement": "Une même personne peut être dirigeant et auditeur. Le choix sera effectué à l’étape 5 ; il ne confond pas leurs responsabilités et ne crée pas ici une délégation.",
  "sortie": "Vous connaissez la répartition des rôles. Regardons maintenant le déroulement de la mission.",
  "bouton_suivant": "Explorer le parcours"
}
```

### S03 — Parcourez votre future mission

```json
{
  "introduction": "Explorez les étapes pour comprendre leur objectif, les personnes impliquées et ce qu’elles permettent d’obtenir. Cette présentation ne déclenche aucune opération.",
  "etapes": [
    {
      "numero": 1,
      "titre": "Commande",
      "objectif": "Créer le dossier et son rattachement contractuel."
    },
    {
      "numero": 2,
      "titre": "Préparation",
      "objectif": "Préparer les personnes et équipements concernés."
    },
    {
      "numero": 3,
      "titre": "Activation",
      "objectif": "Vérifier les éléments d’activation et ouvrir la session autorisée."
    },
    {
      "numero": 4,
      "titre": "Présentation",
      "objectif": "Découvrir l’environnement, les rôles, les limites et choisir son accompagnement.",
      "repere": "Vous êtes ici"
    },
    {
      "numero": 5,
      "titre": "Déclarations",
      "objectif": "Présenter l’entreprise, désigner l’auditeur ou réaliser soi-même l’audit, valider le périmètre et suivre la création des accès et confirmations prévues."
    },
    {
      "numero": 6,
      "titre": "Audit du réseau interne",
      "objectif": "Observer le réseau autorisé, cartographier, rapprocher le parc déclaré et les équipements observés, conserver les éléments à qualifier."
    },
    {
      "numero": 7,
      "titre": "Audit des postes inclus",
      "objectif": "Contrôler les postes inclus, afficher les limites et enregistrer les décisions de traitement prévues."
    },
    {
      "numero": 8,
      "titre": "Rapport final",
      "objectif": "Consolider les constats, priorités, plan d’actions, couverture et réserves ; validation finale et livrables prévus."
    },
    {
      "numero": 9,
      "titre": "Suivi et réévaluation",
      "objectif": "Perspective du parcours global ; espace de suivi interactif hors V1, frontière V1.5. Le plan d’action et les résultats avant/après restent dans le rapport V1.",
      "statut": "HORS_V1"
    }
  ],
  "situation": {
    "id": "FLOW_BEFORE_SCAN",
    "question": "Pourquoi ne pas commencer directement par les scans ?",
    "choices": [
      "Définir d’abord le cadre et les autorisations",
      "Alfred doit d’abord noter l’entreprise"
    ],
    "correct": 0,
    "feedback": "Les opérations doivent s’inscrire dans le périmètre autorisé et respecter les prérequis. La présentation ne remplace pas les déclarations."
  },
  "sortie": "Voyons maintenant comment distinguer ce qui est déclaré, observé et restant à confirmer.",
  "bouton_suivant": "Découvrir comment lire les informations"
}
```

### S04 — Distinguez ce que l’on sait

```json
{
  "introduction": "Certaines informations seront déclarées, d’autres observées. Certaines resteront à confirmer. Regardons un exemple fictif, sans donnée de votre entreprise.",
  "demo": [
    {
      "id": "DECLARATION",
      "carte": "Équipement déclaré : un ordinateur portable est utilisé à l’accueil.",
      "question": "Que savons-nous ?",
      "choices": [
        "Cet ordinateur a été déclaré",
        "Le produit l’a déjà détecté"
      ],
      "correct": 0,
      "feedback": "Cette information décrit le parc attendu ; elle ne prouve pas une observation technique."
    },
    {
      "id": "OBSERVATION",
      "carte": "Un équipement est visible sur le réseau de démonstration. Identification à confirmer.",
      "question": "Est-ce déjà l’ordinateur de l’accueil ?",
      "choices": [
        "Oui, puisqu’un ordinateur était déclaré",
        "Non, le rapprochement reste à confirmer"
      ],
      "correct": 1,
      "feedback": "Un équipement déclaré et un équipement observé ne sont pas automatiquement le même équipement."
    },
    {
      "id": "CONFIRMATION",
      "carte": "Dans le scénario, l’auditeur a réalisé les vérifications prévues et confirmé le rapprochement.",
      "feedback": "Cette confirmation concerne l’identité du poste, pas son niveau de sécurité. Sans confirmation, il resterait à identifier."
    },
    {
      "id": "INFORMATION_MANQUANTE",
      "carte": "Une source nécessaire au contrôle de démonstration n’est pas accessible.",
      "question": "Quelle conclusion peut-on tirer ?",
      "choices": [
        "Aucun problème n’existe",
        "Un problème est forcément présent",
        "Le contrôle ne permet pas de conclure"
      ],
      "correct": 2,
      "feedback": "Une information insuffisante ne devient ni un résultat favorable ni une preuve de problème par défaut."
    }
  ],
  "approfondissements": {
    "ORIGINE": "Pour chaque information : que dit-elle, quelle est son origine, quelle est sa limite ?",
    "PARTIEL": "Certaines informations peuvent être exploitables, avec une partie non couverte.",
    "INCONNU": "Les informations disponibles ne permettent pas la conclusion attendue.",
    "IDENTIFIANTS": "Une MAC identifie une interface réseau, pas automatiquement un poste entier ; la confirmation suit le parcours prévu."
  },
  "sortie": "Un audit utile précise ce qu’il sait, d’où vient l’information et ce qui reste à vérifier. Découvrons les capacités et limites du produit.",
  "bouton_suivant": "Découvrir le périmètre couvert"
}
```

### S05 — Découvrez ce que couvre votre audit

```json
{
  "introduction": "Nous présentons les capacités de la version livrée, pas le périmètre de votre mission. Vous déclarerez et validerez ce dernier à l’étape 5.",
  "domaines": {
    "RESEAU_INTERNE": "Observer le réseau interne autorisé, cartographier, rapprocher les équipements et réaliser les contrôles applicables avec leurs limites.",
    "POSTES": "Examiner les postes inclus avec des méthodes applicables, des sources accessibles et les privilèges nécessaires."
  },
  "familles_postes": [
    "Système et mises à jour",
    "Protections de la machine",
    "Chiffrement et intégrité du démarrage",
    "Comptes et accès",
    "Exposition locale",
    "Supports externes et traces associées",
    "Logiciels",
    "Sauvegarde"
  ],
  "situations": [
    {
      "id": "COVER_BYOD",
      "question": "Un ordinateur personnel visible sur le réseau est-il automatiquement inclus ?",
      "choices": [
        "Oui",
        "Non"
      ],
      "correct": 1,
      "feedback": "Les équipements personnels sont exclus par défaut. Une éventuelle inclusion relève d’une décision explicite dans le cadre prévu, pas de cet exercice."
    },
    {
      "id": "COVER_PRIVILEGE",
      "question": "Une élévation nécessaire est refusée. Que doit montrer le produit ?",
      "choices": [
        "Un résultat favorable",
        "Les contrôles partiels ou indisponibles",
        "L’annulation systématique de toute la mission"
      ],
      "correct": 1,
      "feedback": "Le mode dégradé et les limites restent visibles. Aucune conformité par défaut."
    },
    {
      "id": "COVER_NETWORK",
      "question": "Un réseau public, partagé ou ambigu permet-il de commencer un scan actif ?",
      "choices": [
        "Oui si l’utilisateur insiste",
        "Non, le verrou s’applique"
      ],
      "correct": 1,
      "feedback": "Ce verrou est une barrière du produit ; un clic ne le lève pas. Aucun réseau réel n’est détecté ici."
    }
  ],
  "limites": [
    "Pas d’exploitation de vulnérabilité, de capture d’identifiants ou d’attaque par essais de mots de passe.",
    "Un constat ne démontre pas à lui seul une compromission.",
    "Pas de correction automatique silencieuse ; constat et correction sont des parcours distincts.",
    "La présence d’informations de sauvegarde n’est pas une restauration exécutée par le produit.",
    "Pas d’évaluation exhaustive de tous les risques, ni d’analyse EBIOS RM complète par le seul catalogue."
  ],
  "regle_publication": "Une capacité n’est annoncée disponible que si sa réalisation et sa livraison sont attestées pour la version ; sinon afficher prévue/non disponible, ou retirer la promesse. Ne pas appeler les collecteurs pour vérifier ici.",
  "sortie": "Vous connaissez les domaines et leurs limites. Choisissons maintenant comment Alfred vous accompagne.",
  "bouton_suivant": "Choisir mon accompagnement"
}
```

### S06 — Choisir mon accompagnement

```json
{
  "introduction": "Vous choisissez la présentation des explications, pas un niveau de sécurité différent. Les contrôles applicables, autorisations, résultats et limites ne changent pas.",
  "modes": {
    "PAS_A_PAS": {
      "label": "guide-moi pas à pas",
      "description": "Une chose à la fois ; explications au moment utile ; termes expliqués ; approfondissements disponibles.",
      "exemple": "Un équipement est visible. Nous ne savons pas encore à quel appareil il correspond. L’auditeur réalisera la confirmation prévue."
    },
    "COMPRENDRE": {
      "label": "je veux comprendre",
      "description": "Objectifs, liens entre les étapes, portée des résultats et exemples facultatifs.",
      "exemple": "L’équipement observé doit être rapproché d’un appareil du parc. Cette distinction évite d’associer l’observation au mauvais poste. Sans confirmation, il reste à identifier."
    },
    "DETAILS": {
      "label": "donne-moi les détails",
      "description": "Sources, méthodes, conditions et limites techniques disponibles ; aucune donnée inventée.",
      "exemple": "Observation réseau et identification physique sont distinctes. Le rapprochement suit les informations prévues du poste et de l’interface active ; l’IP est complémentaire. Une MAC ne suffit pas à identifier le PC entier."
    }
  },
  "actions": [
    "Comparer sur un exemple",
    "Utiliser cet accompagnement",
    "Comparer à nouveau"
  ],
  "regles": [
    "Aucun mode présélectionné silencieusement à la première entrée.",
    "Une sélection est un brouillon avant confirmation explicite.",
    "Une demande ponctuelle de simplification ne modifie pas la préférence générale.",
    "Ne pas transformer la préférence de la session de découverte en préférence définitive du futur auditeur.",
    "En mode limité/bootstrap, le choix appartient au contexte local de découverte, pas à une identité dirigeant inventée."
  ],
  "sortie": "Votre choix est pris en compte pour cette session. Vous pouvez demander de simplifier ou d’approfondir une réponse. Revenons aux repères essentiels.",
  "bouton_suivant": "Voir la synthèse de la présentation"
}
```

### S07 — Synthèse et passage aux déclarations

```json
{
  "introduction": "Nous avons découvert les rôles, le déroulement, les informations et les limites du produit. Voici les repères utiles avant les déclarations.",
  "cartes": [
    "Rôles : cadrer et valider / réaliser / expliquer / qualifier selon les règles.",
    "Les opérations viennent après les déclarations et les contrôles nécessaires.",
    "Déclaré, observé et confirmé sont distincts ; les limites restent visibles.",
    "La couverture concerne le réseau interne et les postes inclus, avec les limites de la version livrée.",
    "Votre accompagnement : afficher uniquement le choix confirmé ; sinon indiquer choix à effectuer."
  ],
  "etape_suivante": "Vous présenterez l’entreprise, désignerez l’auditeur ou choisirez de réaliser vous-même l’audit, puis préciserez et validerez le périmètre. La création des accès et les confirmations prévues seront abordées dans l’ordre.",
  "actions": [
    "Passer aux déclarations",
    "Revoir la présentation",
    "Faire une pause",
    "Modifier mon accompagnement"
  ],
  "precision_bouton": "Ce bouton ouvre l’étape suivante. Il ne valide pas votre périmètre et ne lance aucun scan.",
  "interdits": [
    "Je certifie avoir tout compris",
    "J’autorise l’audit",
    "Je valide le périmètre",
    "Démarrer le scan"
  ]
}
```

## 7. Pseudocode de l’entrée et de la reprise

Conventions : `FAIL` est un résultat retourné, jamais un succès vide ; un résultat d’interface est typé. Les appels non définis dans le listing sont les ports contractuels du chapitre 5, pas des implémentations supposées. Une validation porte sur les références, l’intégrité, la version et le droit, pas seulement sur la présence d’un objet.

```text
FUNCTION EnterStage4(entry, ports):
    IF NOT ports.guards.PresentationEntryAllowed(entry):
        RETURN BLOCKED
    catalog = ports.catalog.LoadVerifiedLocalCatalog(entry.environment)
    IF NOT catalog.integrity_verified:
        RETURN BLOCKED_CONTENT_NOT_VERIFIED

    IF entry.authorized_target NOT IN [PRESENTATION, PRESENTATION_RESUME]:
        RETURN ROUTE_TO_AUTHORIZED_TARGET_WITHOUT_RESET

    loaded = ports.checkpoint.Read(entry.audit_id, entry.entry_context_ref)
    SWITCH loaded.status:
        CASE VERIFIED:
            IF NOT CheckpointMatchesEntryAndVersion(loaded, entry, catalog):
                RETURN RECOVERY_REQUIRED
            IF loaded.record.status == COMPLETED:
                RETURN ports.handoff.ResolveAuthorizedRouteWithoutNewCompletion(entry)
            // Retour typé AUTHORIZED_ROUTE_RESOLVED ou échec explicite ;
            // le contrôleur quitte la présentation pour la route confirmée.
            IF loaded.record.status == HANDOFF_PENDING:
                RETURN RECONCILE_HANDOFF_BEFORE_CONTINUING
            state = RestoreWhitelistedPresentationFields(loaded.record)
        CASE VERIFIED_ABSENT:
            state = NewViewState(S01, confirmed_mode = NONE)
        CASE INCOMPATIBLE:
            RETURN CONTENT_MIGRATION_REQUIRED
        CASE INVALID:
            RETURN RECOVERY_REQUIRED
        CASE UNAVAILABLE:
            decision = ports.ui.OfferVolatileDiscoveryWithoutResumePromise()
            IF decision != CONTINUE_VOLATILE:
                RETURN PAUSED_WITHOUT_SAVE_CONFIRMATION
            state = NewViewState(S01, confirmed_mode = NONE)
            state.checkpoint_status = UNAVAILABLE
        DEFAULT:
            RETURN RECOVERY_REQUIRED
    ENDSWITCH

    BindStateToEntryAndCatalog(state, entry, catalog)
    RETURN PresentationEventLoop(entry, state, catalog, ports)
END FUNCTION

FUNCTION NewViewState(section, confirmed_mode):
    RETURN Stage4ViewState(
        current_section = section, status = IN_PROGRESS,
        navigation_mode = NORMAL, return_anchor_optional = NONE,
        selected_mode_draft = NONE, confirmed_mode = confirmed_mode,
        opened_content_ids = {}, revealed_feedback_ids = {},
        cockpit_discovered_ids = {}, demo_step = DECLARATION,
        checkpoint_status = NOT_ATTEMPTED
    )
END FUNCTION
```

Une reprise chargée doit avoir des sections, modes et identifiants valides ; une ancre absente rend REVIEW invalide. Une progression partielle récupérée ne réinitialise pas le mode confirmé. La restauration n’authentifie personne. En reprise opérationnelle ultérieure, « Revoir la présentation » utilise un contexte de relecture séparé et n’écrase jamais le checkpoint métier des phases 6/7/8.

## 8. Rendu de l’interface et contrôle des promesses

```text
FUNCTION RenderStage4(entry, state, catalog, ports):
    REQUIRE ports.guards.PresentationEntryAllowed(entry)
    model = SafePresentationViewModel()
    model.business_stage = 4
    model.section = state.current_section
    model.discovery_progress = DescribeVisitedSectionsNotCompetence(state)
    model.mission_metadata = ports.guards.AuthorizedDisplayMetadata(entry)
    model.activation_label = VerifiedActivationLabelOrNeutral(entry)
    model.mode_label = LabelOfConfirmedModeOrUnset(state.confirmed_mode)
    model.show_scan_actions = FALSE
    model.show_correction_actions = FALSE
    model.show_real_findings = FALSE
    model.show_security_score = FALSE
    model.show_security_success_badge = FALSE
    model.show_fake_real_network_map = FALSE

    content = catalog.GetApprovedSection(state.current_section)
    FOR EACH claim IN content.capability_claims:
        status = catalog.delivery_capability_statuses[claim.id] OR UNKNOWN
        IF status != AVAILABLE_VERIFIED:
            claim = RephraseAsSpecifiedUnavailableOrUnknown(claim, status)
            claim.available_action = NONE
    END FOR
    IF content.references_followup_workspace:
        LabelAsOutsideV1Perspective(content)
    AttachPersistentFictionLabelToAllExamples(content)
    IF state.navigation_mode == REVIEW:
        model.primary_action = RETURN_TO_ANCHOR
    ELSE:
        model.primary_action = NominalActionForSection(state.current_section)
    ports.ui.RenderEscaped(model, content)
END FUNCTION
```

S01 affiche quatre repères pédagogiques sans imposer quatre panneaux à l’écran. Les flèches de S04 sont des évolutions de scénario, pas une collecte ni une création d’actif. La frise S03 garde neuf étapes globales sans présenter le module de suivi hors V1 comme fonction active.

## 9. Réducteur d’événements : pas de boucle récursive de séquence

```text
FUNCTION PresentationEventLoop(entry, state, catalog, ports):
    LOOP:
        IF NOT ports.guards.PresentationEntryAllowed(entry):
            RETURN HandleAccessLoss(entry, state, ports)
        RenderStage4(entry, state, catalog, ports)
        event = ports.ui.WaitTypedEvent()
        IF event.kind IN [KEY_REMOVED, ACCESS_LOST, CRITICAL_INTEGRITY_LOSS]:
            RETURN HandleAccessLoss(entry, state, ports)
        IF NOT EventAllowedForCurrentView(event, state, catalog):
            ports.ui.ShowNonDestructiveMessage("Action non disponible ici.")
            CONTINUE
        IF event.kind == OPEN_DECLARATIONS:
            outcome = CompletePresentationAndRequestStage5(entry, state, ports)
            IF outcome IN [HANDOFF_CONFIRMED, AUTHORIZED_ROUTE_RESOLVED]:
                RETURN outcome
            CONTINUE
        IF event.kind == PAUSE:
            RETURN PausePresentation(entry, state, ports)
        IF event.kind == QUESTION:
            ExplainWithoutOperations(entry, state, event, catalog, ports)
            CONTINUE

        proposal = ReducePresentationView(state, event, catalog)
        IF proposal.status != ACCEPTED:
            ports.ui.ShowNonDestructiveMessage(proposal.reason)
            CONTINUE
        state = proposal.state
        // Effet mémoire appliqué ; aucune promesse de durabilité.
        IF state.checkpoint_status NOT IN [UNKNOWN, UNAVAILABLE]:
            save = ports.checkpoint.SaveWhitelistedSnapshotIfAccessStillValid(
                entry, state, expected_revision = state.snapshot_revision
            )
            ApplyExplicitSaveOutcome(state, save)
            // Sur conflit de révision : arrêter écritures et demander réconciliation.
            // Sur UNKNOWN : garder l’état visible, ne plus écrire avant réconciliation.
    END LOOP
END FUNCTION

FUNCTION ReducePresentationView(state, event, catalog):
    next = COPY(state)
    SWITCH event.kind:
        CASE NEXT:
            IF state.current_section == S07:
                RETURN REJECTED("Utilisez Passer aux déclarations.")
            IF state.current_section == S06 AND state.confirmed_mode == NONE:
                RETURN REJECTED("Choisissez explicitement votre accompagnement.")
            IF state.navigation_mode == REVIEW:
                next.current_section = state.return_anchor_optional
                next.navigation_mode = NORMAL
                next.return_anchor_optional = NONE
            ELSE:
                next.current_section = NominalSuccessor(state.current_section)
        CASE BACK:
            IF state.navigation_mode == REVIEW:
                next.current_section = state.return_anchor_optional
                next.navigation_mode = NORMAL
                next.return_anchor_optional = NONE
            ELSE:
                next.current_section = NominalPredecessorOrSelf(state.current_section)
        CASE OPEN_SECTION:
            REQUIRE event.section IN catalog.allowed_section_ids
            next.current_section = event.section
            next.navigation_mode = NORMAL
            next.return_anchor_optional = NONE
        CASE REVIEW_SECTION:
            REQUIRE state.current_section == S07
            REQUIRE event.section IN [S01, S02, S03, S04, S05, S06]
            next.current_section = event.section
            next.navigation_mode = REVIEW
            next.return_anchor_optional = S07
        CASE RETURN_TO_ANCHOR:
            REQUIRE state.navigation_mode == REVIEW
            next.current_section = state.return_anchor_optional
            next.navigation_mode = NORMAL
            next.return_anchor_optional = NONE
        CASE OPEN_CONTENT:
            REQUIRE ContentBelongsToCurrentSection(event.content_id, state, catalog)
            next.opened_content_ids.ADD(event.content_id)
        CASE CLOSE_CONTENT:
            REQUIRE ContentBelongsToCurrentSection(event.content_id, state, catalog)
            next.opened_content_ids.REMOVE_IF_PRESENT(event.content_id)
        CASE COCKPIT_INTERACTION:
            REQUIRE state.current_section == S01
            REQUIRE event.id IN [CONTEXTE, PROGRESSION, DIALOGUE, CONTENU]
            next.cockpit_discovered_ids.ADD(event.id)
        CASE ANSWER_OR_EXPLAIN:
            REQUIRE SituationBelongsToCurrentSection(event.situation_id, state, catalog)
            REQUIRE event.answer IN AllowedChoicesOrExplain(event.situation_id)
            next.revealed_feedback_ids.ADD(event.situation_id)
            // Ne conserve pas la réponse comme preuve ou score.
        CASE REVEAL_DEMO_STEP:
            REQUIRE state.current_section == S04
            REQUIRE event.step IN [DECLARATION, OBSERVATION, CONFIRMATION, MISSING]
            next.demo_step = event.step
        CASE COMPARE_MODE:
            REQUIRE state.current_section == S06
            REQUIRE event.mode IN [PAS_A_PAS, COMPRENDRE, DETAILS]
            // Une comparaison ne sélectionne ni ne confirme un mode.
            next.opened_content_ids.ADD(ApprovedModeExampleId(event.mode))
        CASE SELECT_MODE:
            REQUIRE state.current_section == S06
            REQUIRE event.mode IN [PAS_A_PAS, COMPRENDRE, DETAILS]
            next.selected_mode_draft = event.mode
        CASE CONFIRM_MODE:
            REQUIRE state.current_section == S06
            REQUIRE state.selected_mode_draft IN [PAS_A_PAS, COMPRENDRE, DETAILS]
            next.confirmed_mode = state.selected_mode_draft
            next.selected_mode_draft = NONE
            next.current_section = S07
            next.navigation_mode = NORMAL
            next.return_anchor_optional = NONE
        DEFAULT:
            RETURN REJECTED("Événement sans effet autorisé.")
    ENDSWITCH
    ASSERT next CONFIRMS ALL I01..I15_APPLICABLE_TO_VIEW
    RETURN ACCEPTED(next)
END FUNCTION
```

Un brouillon non confirmé n’est jamais appliqué au dialogue général. Il peut être abandonné en quittant S06 ; lors d’une réentrée en sélection il est remis à NONE, sans toucher au mode confirmé. Cette remise à NONE est effectuée dans les branches NEXT/BACK/OPEN_SECTION/RETURN_TO_ANCHOR/REVIEW_SECTION lorsque la destination quitte S06. Elle n’est pas un changement de préférence.

## 10. Alfred : explication seulement, sans délégation à la boucle opérationnelle

```text
FUNCTION ExplainWithoutOperations(entry, state, event, catalog, ports):
    REQUIRE ports.guards.PresentationEntryAllowed(entry)
    mode = state.confirmed_mode OR NEUTRAL_DISCOVERY_PRESENTATION
    // NEUTRAL est un style interne avant choix, pas un quatrième mode utilisateur.
    temporary_style = ParseExplicitOneResponseStyleRequestOrNone(event.text)
    intent = ClassifyPedagogicalRequestWithoutGrantingAuthority(event.text)
    IF intent IN [SCAN, CORRECT, AUTHORIZE, SET_SCOPE, CREATE_CODE,
                  NOMINATE_AUDITOR, EXPORT, REQUEST_SECRET]:
        ports.ui.ShowApprovedText(
            "Cette présentation ne réalise pas cette action. Elle sera abordée dans le parcours prévu."
        )
        RETURN NO_OPERATION
    answer = ports.alfred.ExplainFromApprovedLocalContent(
        state.current_section, event.text, mode, temporary_style,
        tools = NONE, secrets = NONE, actual_findings = NONE
    )
    IF answer.status != SAFE_SUPPORTED:
        answer = catalog.StaticExplanationFor(state.current_section)
    IF ports.guards.PresentationEntryAllowed(entry):
        ports.ui.ShowEscaped(answer)
    // Ne modifie pas confirmed_mode et ne journalise pas le texte brut par défaut.
    RETURN EXPLANATION_ONLY
END FUNCTION
```

Le filtrage d’intention est une aide UX, pas la barrière de sécurité : le provider ne possède aucun port d’opération, même si l’intention est mal classée. Des métadonnées affichées et un texte utilisateur restent des données non fiables ; ils ne modifient pas les instructions du système.

## 11. Pause, perte d’accès et persistance

```text
FUNCTION PausePresentation(entry, state, ports):
    state.status = PAUSED
    IF NOT ports.guards.PresentationEntryAllowed(entry):
        RETURN PAUSED_WITHOUT_NEW_SAVE
    IF state.checkpoint_status IN [UNKNOWN, UNAVAILABLE]:
        ports.ui.Show("La reprise de ce point n’est pas confirmée.")
        RETURN PAUSED_WITHOUT_SAVE_CONFIRMATION
    result = ports.checkpoint.SaveWhitelistedSnapshotIfAccessStillValid(
        entry, state, expected_revision = state.snapshot_revision
    )
    IF result.status == CONFIRMED:
        ports.ui.Show("Point de reprise enregistré.")
        RETURN PAUSED_CONFIRMED
    ports.ui.Show("La reprise de ce point n’est pas confirmée.")
    RETURN PAUSED_WITHOUT_SAVE_CONFIRMATION
END FUNCTION

FUNCTION HandleAccessLoss(entry, state, ports):
    ports.alfred.CancelAndContainPendingResponse()
    ports.ui.HideMissionMetadataAndDisableInteractions()
    // Ne tente pas d’écriture vers A déjà absent ni de copie locale de secours.
    // La récupération s’appuie sur le dernier point effectivement confirmé.
    RETURN REENTRY_THROUGH_STAGE3_REQUIRED
END FUNCTION
```

`ApplyExplicitSaveOutcome` ne met à jour révision et statut CONFIRMED que pour un accusé vérifié. NO_EFFECT laisse la révision précédente et affiche l’absence de confirmation ; UNKNOWN ou conflit de révision interdit toute nouvelle écriture de snapshot et tout handoff avant réconciliation. Une réconciliation retourne snapshot vérifié avec nouvelle révision ou UNKNOWN ; elle ne choisit pas silencieusement entre deux préférences concurrentes. Un abandon de brouillon ne doit pas être remplacé par un mode non confirmé lors de la reprise. RestoreWhitelistedPresentationFields remet toujours selected_mode_draft à NONE. Les écritures utilisent une vérification du contexte synchronisée avec l’invalidation de session ; une vérification ancienne ne suffit pas.

## 12. Sortie idempotente vers l’étape 5

```text
FUNCTION CompletePresentationAndRequestStage5(entry, state, ports):
    REQUIRE state.current_section == S07
    IF state.confirmed_mode == NONE:
        ports.ui.Show("Choisissez votre accompagnement avant de poursuivre.")
        RETURN NEED_MODE_SELECTION
    IF state.checkpoint_status == UNKNOWN:
        RETURN RECONCILIATION_REQUIRED
    IF NOT ports.guards.PresentationEntryAllowed(entry):
        RETURN BLOCKED
    state.status = HANDOFF_PENDING
    request = {
        audit_id: entry.audit_id,
        entry_context_ref: entry.entry_context_ref,
        content_version: state.content_version,
        confirmed_mode: state.confirmed_mode,
        completion: PRESENTATION_FINISHED_NOT_PROOF_OF_UNDERSTANDING,
        target: DECLARATIONS,
        expected_revision: state.snapshot_revision,
        idempotency_scope: (entry.audit_id, stage = 4)
    }
    result = ports.handoff.CommitAndRouteIfStillAllowed(request)
    SWITCH result.status:
        CASE CONFIRMED:
            state.status = COMPLETED
            RETURN HANDOFF_CONFIRMED
        CASE ALREADY_CONFIRMED:
            // Relecture de la route réellement autorisée, pas retour forcé étape 5.
            RETURN ports.handoff.ResolveAuthorizedRouteWithoutNewCompletion(entry)
            // Retour typé AUTHORIZED_ROUTE_RESOLVED ou échec explicite ;
            // le contrôleur quitte la présentation pour la route confirmée.
        CASE NO_EFFECT:
            state.status = IN_PROGRESS
            RETURN STAY_ON_SUMMARY
        CASE UNKNOWN:
            state.checkpoint_status = UNKNOWN
            RETURN RECONCILIATION_REQUIRED
        DEFAULT:
            state.status = IN_PROGRESS
            RETURN BLOCKED_HANDOFF
    ENDSWITCH
END FUNCTION
```

Le port HANDOFF doit distinguer une transition déjà confirmée d’une nouvelle modification. Même clé idempotente avec paramètres incompatibles = conflit à réconcilier, pas écrasement d’une ancienne configuration. En mode TEST, un backend simulé reste marqué ; en production un backend indisponible ne permet pas d’annoncer une transition confirmée.

« Présentation terminée » signifie arrivée à la synthèse et choix explicite de poursuivre, pas lecture de tous les contenus ni réussite à un examen. Le port ne crée ni code, ni auditeur, ni périmètre, ni accord d’exécution. La politique d’entrée métier de l’étape 5 reste indépendante.

## 13. Raccordement aux anciens orchestrateurs

```text
CASE ACTIVATION_PENDING:
    activation = EnsureActivationCompleted()
    IF activation NOT VERIFIED:
        RETURN activation
    RETURN RouteUsingVerifiedCheckpointWithoutReset()

CASE PRESENTATION_TARGET:
    result = EnterStage4(verified_entry, ports)
    IF result NOT IN [HANDOFF_CONFIRMED, AUTHORIZED_ROUTE_RESOLVED]:
        RETURN result
    RETURN OpenDeclarationsUsingCommittedAuthorizedRoute()

CASE DECLARATIONS_TARGET:
    RETURN RunScopeDeclarationWorkflowUnderItsOwnGuards()
```

Ces cibles sont des propositions de raccordement : elles ne renomment pas silencieusement le modèle `AuditState` existant. Il faut introduire une route de présentation explicite ou une sous-route documentée avant `READY_FOR_SCOPE`/déclarations, et supprimer tout passage direct inconditionnel activation → déclarations. Les reprises utilisent la route engagée et ne repassent pas par une nouvelle activation. [file:95]

## 14. Recette d’intégration à réaliser

Tous les scénarios suivants restent NON EXÉCUTÉS sur un produit réel.

| ID | Scénario | Attendu |
|---|---|---|
| IT01 | Première entrée issue activation confirmée | S01, aucun code dirigeant demandé avant sa création |
| IT02 | Contexte/clé non vérifié | Pas d’accès aux métadonnées ni au contenu de mission |
| IT03 | Parcours nominal | S01..S07, puis déclarations seulement après action explicite |
| IT04 | Quiz incorrect ou ignoré | Même explication, aucune pénalité ni blocage d’audit |
| IT05 | Sommaire ouvert vers future phase | Description, pas changement métier |
| IT06 | Synthèse atteinte sans mode | Sélection requise, pas mode arbitraire |
| IT07 | Comparaison seule | Aucun mode confirmé |
| IT08 | Brouillon abandonné | Ancien mode conservé |
| IT09 | Modifier mode depuis synthèse | Retour S07 après confirmation |
| IT10 | Relecture de S02 depuis synthèse | Retour S07 sans recommencer S03..S06 |
| IT11 | Questions demandant scan/shell/correction | Explication seulement ; aucun port opérationnel |
| IT12 | Reformulation ponctuelle | Préférence inchangée |
| IT13 | LLM indisponible | Contenus statiques approuvés accessibles |
| IT14 | Retrait A pendant réponse | Annulation et masquage ; revalidation avant reprise |
| IT15 | Sauvegarde inconnue | Pas de succès annoncé ni écriture répétée avant réconciliation |
| IT16 | Checkpoint version incompatible | Migration explicite, pas restauration approximative |
| IT17 | Reprise après phase technique engagée | Relecture sans régression de la mission |
| IT18 | Double clic sortie | Une transition engagée, pas deux créations |
| IT19 | Perte A au commit | Résultat réel classifié, pas NO_EFFECT supposé |
| IT20 | Capacité non livrée | Pas de promesse « disponible » |
| IT21 | Étape 9 frise V1 | Marquage hors V1, pas bouton suivi actif |
| IT22 | Préférence dirigeant pré-code | Pas attribution à identité personnelle supposée |
| IT23 | Entrées/situations inconnues | Refus sans mutation |
| IT24 | Navigation clavier et sans couleur | Contenus et actions équivalents |
| IT25 | Fournisseur de contenu altéré | Pas de présentation de contenu non vérifié |
| IT26 | Données de démonstration | Aucun actif/constat/preuve réelle créé |

## 15. Points ouverts et niveau de maturité

| Point | Décision technique restant à prendre |
|---|---|
| Checkpoints/handoff | Schémas, backend, atomicité, synchronisation des gardes, récupération et qualification ; Q-019 n’est pas considéré résolu |
| Affectation de préférence | Persistance dans contexte bootstrap/session puis rattachement explicite à acteur, sans transfert silencieux au futur auditeur |
| Manifestes de livraison | Source approuvée, intégrité et granularité de l’état des capacités |
| Versionnement des contenus | Migration des bookmarks, invalidation d’anciennes explications, reprise après changement |
| IA locale | Disponibilité, qualité, limites mémoire, entrée bornée et politique de réponse ; aucune valeur de longueur inventée comme validée |
| UI finale | Emplacement des repères, adaptatif, clavier, contraste, réduction des animations ; pas de disposition graphique imposée |
| Journal | Rétention et granularité pédagogique ; pas de profilage ou de télémétrie ajoutée |
| Référence parcours | Reporter explicitement clarification étape 4/5 et marquage suivi hors V1 dans les documents d’autorité |

L’ingénieur peut réaliser une maquette et une faisabilité avec ports simulés explicites. Il ne doit pas confondre ce document avec une implémentation complète, ni avec une qualification de stockage, d’authentification ou de matériel. Aucune modification externe ou publication n’a été effectuée.

## 16. Vérifications exécutées sur modèle réduit

Le modèle Python de vérification reproduit un sous-ensemble du réducteur : navigation, sélection/confirmation du mode, relecture, garde de sortie et indépendance des données métier. Les contenus et sorties sont des fixtures, pas des missions réelles. Ce n’est pas une exécution du pseudocode complet, ni un test navigateur, ni une preuve de sécurité.

Résultats calculés après rédaction :

- Contrôles ciblés du modèle : 27/27 réussis.
- Transitions à un pas explorées dans l’espace fini : 3136 ; violation des invariants métier modélisés : 0.
- Les sept sections sont accessibles dans le graphe nominal. Les six retours de relecture vers la synthèse ont été contrôlés.

| Contrôle ciblé | Résultat |
|---|---|
| Ordre nominal S01 à S06 | PASS |
| S06 sans mode : garde du bouton principal | PASS |
| Sélection sans confirmation ne définit pas la préférence | PASS |
| Confirmation conduit à S07 | PASS |
| Sortie = demande de transition, pas autorisation | PASS |
| Relecture S01 : ancre puis retour synthèse | PASS |
| Relecture S02 : ancre puis retour synthèse | PASS |
| Relecture S03 : ancre puis retour synthèse | PASS |
| Relecture S04 : ancre puis retour synthèse | PASS |
| Relecture S05 : ancre puis retour synthèse | PASS |
| Relecture S06 : ancre puis retour synthèse | PASS |
| Confirmation du mode PAS_A_PAS depuis synthèse | PASS |
| Confirmation du mode COMPRENDRE depuis synthèse | PASS |
| Confirmation du mode DETAILS depuis synthèse | PASS |
| Abandon du brouillon conserve ancien mode | PASS |
| Sommaire vers S07 sans choix ne permet pas la sortie | PASS |
| Écriture inconnue bloque la demande de sortie | PASS |
| Perte accès bloque les événements suivants | PASS |
| Mode non reconnu refusé | PASS |
| Section hors liste refusée | PASS |
| Demande de scan non reconnue ne change rien | PASS |
| answer_wrong sans effet métier ou préférence | PASS |
| answer_explain sans effet métier ou préférence | PASS |
| compare sans effet métier ou préférence | PASS |
| temporary_style sans effet métier ou préférence | PASS |
| Invariants sur espace fini des transitions | PASS |
| Sept sections accessibles dans le graphe nominal | PASS |

Contrôles de structure : blocs Markdown fermés ; sept catalogues de séquence ; références S01..S07 présentes ; absence de contenu de mission réel. Les ports, le rendu UI et les fonctions de stockage n’ont pas été exécutés. Les 26 scénarios d’intégration du chapitre 14 restent à réaliser. Le modèle est une traduction séparée : une erreur commune au modèle et au listing peut échapper aux tests.

## 17. Conclusion de la consolidation

Les enchaînements nominaux, les relectures, les gardes de préférence et la frontière avec les déclarations sont explicités et vérifiés au niveau documentaire et sur modèle réduit. L’étape 4 possède une base fonctionnelle unique pour la faisabilité. Elle n’est pas déclarée qualifiée pour la production ; les points du chapitre 15 et l’alignement des documents d’autorité restent ouverts.
