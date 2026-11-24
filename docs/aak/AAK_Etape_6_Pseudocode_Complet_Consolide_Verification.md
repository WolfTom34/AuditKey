# Alliance Audit Key — Étape 6 / Phase 1 : audit du réseau interne
## Pseudocode complet de l’orchestration fonctionnelle, catalogue et vérification

Édition 0.1 — 30 octobre 2026
Statut : base consolidée pour faisabilité ; non gelée techniquement, non qualifiée pour production.

## 1. Portée et sources

Ce document unique couvre l’entrée dans la phase réseau, la pédagogie et le parc connu, le verrou réseau, la découverte, l’examen, le rapprochement/nommage, les écarts, les contrôles complémentaires, le bilan, le rapport intermédiaire et la transition/pause. Les dix sous-séquences N01..N10 organisent les échanges de conception ; elles ne remplacent pas les neuf étapes globales du parcours.

Sources : `Audit/parcours-utilisateur-v3.md` ; `Audit/reference-generale-v1-edition-travail.md`, chapitres accès/périmètre/phase réseau ; `Audit/AAK_Catalogue_Commandes_v2.md` ; `Audit/AAK_Moteur_de_Regles.md` ; `Audit/AAK_Catalogue_Remediations_v2.md`. Les décisions explicites de la conversation, dont le nommage validé, sont conservées sur leur objet. [file:92][file:94][file:93][file:100][file:99]

« Complet » désigne ici la couverture fonctionnelle de l’ensemble de l’étape et ses interfaces ; ce n’est ni du code compilable ni une spécification achevée de tous les protocoles réseau. Un helper/port sans implémentation demeure une dépendance ouverte. La découverte et les contrôles sont locaux à la mission ; aucune opération réelle ni aucun paquet réseau n’a été émis pour produire ce document.

Aucun fichier du projet source n’a été modifié. Les noms de types/états/ports, le mécanisme de versions et les formes transactionnelles ci-dessous sont des propositions de réalisation, non des décisions cryptographiques ou matérielles déjà validées.

## 2. Vérification préalable et corrections de cohérence

| Point | Règle consolidée |
|---|---|
| Accès puis pédagogie puis verrou détaillé | Un éventuel contrôle initial est réutilisé seulement s’il reste applicable ; pas de scan avant verrou et journal confirmés |
| Une découverte n’autorise pas tout R01–R24 | Deux plans distincts, avec leurs accords et bornes propres |
| NET07 | Écoute passive bornée, aucune requête ; R20 actif est séparé |
| NET08/classification et auto-rattachement | OUI/nom/type probable seuls ne confirment pas ; auto-rattachement aux identifiants concordants est une fonction distincte, selon la règle explicite du chapitre conflits |
| Confirmation physique | Chemin humain obligatoire en cas de manque, divergence, collision ou preuve insuffisante ; pas systématiquement répétée si auto-rattachement conforme déjà établi |
| Nommage | Décision utilisateur intégrée : libellé d’audit unique, pas renommage OS ; identifiant interne et preuves inchangés |
| Inattendu et exclusions | Pas de nouvelle permission par observation ou commentaire ; amendements séparés |
| Exécution/qualité/conclusion | Dimensions séparées ; terminé n’équivaut pas à conforme, absence d’erreur n’équivaut pas à absence d’exposition |
| R06/R12 | Pas conclusion plus forte que la preuve autorisée ; ambiguïté technique = inconnu, pas dialogue/sonde supplémentaire improvisé |
| Contrôles locaux/dérivés R14/R17/R18/R19/R24 | Sources exactes et données existantes ; pas collecte cachée ou répétition de confirmations |
| Remédiations | Aucun droit distant issu d’un constat réseau ; EC locales distinctes |
| Fin de phase | Validation auditeur → couverture → rapport ; reprise de génération sans nouveau scan ni nouvelle validation automatique |
| Phase bloquée | Bilan de blocage et réserves, éventuelle voie poste seul autorisée ; aucun succès réseau fabriqué |
| Couverture | Pas d’import d’un seuil de rapport final dans la fermeture de phase1 ; ratios seulement selon profil explicite |

Le rapprochement automatique exige nom d’hôte et identifiant matériel concordants, candidat unique et aucune contradiction ; revue humaine en cas de manque, divergence ou collision. L’enrichissement OUI et la classification ne remplacent pas cette preuve. [file:94]

## 3. Décisions acquises et paramètres ouverts

Acquis : accès auditeur temporaire et recontrôlé ; périmètre et exclusions ; refus public/partagé/ambigu ; ARP primaire directement connecté, ICMP complémentaire borné, annonces passives ; preuve minimale ; règles déterministes ; états inconnus/partiels visibles ; confirmation et nommage décrits ; rapport intermédiaire et interruption propre possibles. [file:92][file:93][file:94]

Décision de conversation NOM-PC-V1 : identifiant interne stable ; nom technique observé séparé ; nom d’affichage unique dans la mission, attribué/confirmé par l’auditeur après rapprochement ; historique ; aucun renommage système ; aucune autorisation implicite ; repère provisoire si identité non établie. Les bornes et la normalisation des noms restent ouvertes.

Pas de valeurs inventées pour les débits, durées, tailles, tentatives, ports supplémentaires, fraîcheurs, seuils de confiance ou règles de collision. Toute opération dépendant d’un paramètre non instancié retourne POLICY_UNRESOLVED avant émission. La durée de code auditeur est 72h ; le point de départ exact non encore arbitré à l’étape5 reste une dépendance d’AUTH/TIME, pas résolu ici.

## 4. Invariants

I01. Aucune sollicitation active avant cible autorisée, verrou applicable, confirmation et journal préalables confirmés.
I02. Une adresse privée n’est pas une preuve d’autorité ; une exclusion ne se lève pas par clic.
I03. Toutes les émissions sont liées à interface, contexte, cible et opération bornée du plan confirmé.
I04. NET07 passif n’émet aucune requête ; R20 est une opération active distincte.
I05. Alfred explique sans outils système, secrets, autorité d’exécution ni verdict improvisé.
I06. Observations, interfaces et appareils physiques sont distincts ; aucune fusion par seul nom/IP.
I07. Auto-rattachement = identifiants admissibles + candidat unique + sources cohérentes ; sinon revue.
I08. NOM-PC-V1 ne change ni hostname OS, ni identifiant interne, ni périmètre ni autorisation.
I09. Identifié, inclus et exposé sont des dimensions séparées.
I10. Preuves initiales et sources concurrentes préservées ; inconnue/non exécuté jamais favorable par défaut.
I11. Pas d’opération active ajoutée librement par une réponse, une annonce, un lien HTTP ou une demande conversationnelle.
I12. Pas de bruteforce, exploitation, lecture de contenus métier, capture d’identifiants, montage, impression ou correction silencieuse. [file:93]
I13. Pas de modification distante issue d’un constat réseau ; workflow de remédiation local distinct. [file:99]
I14. Écritures inconnues/conflits bloquent les nouvelles mutations dépendantes et lancements, pas de rejeu automatique.
I15. Expiration/verrouillage : pas nouvelle opération, collecte lecture seule déjà engagée bornée selon contrat ; perte de contexte réseau = stop des nouvelles sollicitations dépendantes.
I16. Pas de copie normale sur disque hôte ni cloud ; retirer A ne permet pas de prétendre sauvegarder sur un support absent.
I17. Gel interdit pendant opération incompatible en cours, état indéterminé ou preuve d’intégrité manquante.
I18. Fin de phase ne signifie pas couverture exhaustive, rapport final validé, export publié ni phase2 lancée.
I19. Reprises rechargent effets confirmés et état d’exécution ; jamais scans, confirmations ou noms rejoués automatiquement.
I20. Doublures et données synthétiques TEST restent identifiées ; aucun test de modèle ne prouve compatibilité réseau ou durabilité matérielle.

## 5. Modèle de données logique

```text
NetworkPhase:
  audit_id, phase_id, generation, revision, content_policy_versions
  status: PREPARING | DISCOVERY_READY | DISCOVERY_RUNNING | REVIEWING |
          CONTROLS_READY | CONTROLS_RUNNING | CLOSING | ENDED |
          BLOCKED | PAUSED | RECOVERY_REQUIRED
  authorized_entry_ref, declaration_version, credential_epoch
  declared_inventory_version, network_context_revision
  scope_guard_ref_optional, discovery_plan_ref_optional, control_plan_ref_optional
  closure_ref_optional, coverage_ref_optional, intermediate_report_ref_optional
  pending_writes, unresolved_execution_refs

NetworkContext:
  context_id, revision, source_interface_id
  local_ipv4, mask, gateway, link_type, local_routes_ref
  directly_connected_subnets, qualification_evidence_refs

ScopeGuard:
  audit_id, scope_version, context_revision, exact_target_set_ref
  exclusions_ref, admission_policy_ref, allowed_methods_ref
  private_and_authorized, not_public_shared_ambiguous
  explicit_confirmation_ref, persisted_receipt_ref, validity_policy_ref

OperationPlan:
  plan_id, version, audit_id, phase_id, scope_guard_ref
  context_revision, target_refs, excluded_refs
  operation_units[], dependencies[], data_source_refs
  method_versions, budget_profile_ref, capability_manifest_ref
  required_special_approvals[], semantic_digest, confirmation_ref

OperationUnit:
  operation_id, method_id, target_or_source_target_ref, parameters
  mode: ACTIVE | PASSIVE | LOCAL_DERIVATION | LOCAL_API
  preconditions, budget_ref, output_schema_ref, expected_evidence
  execution_status, data_quality, conclusion_optional, reason_optional
  // ces dimensions ne sont pas un unique voyant de conformité

Observation:
  observation_id, run_id, source_method, context_revision, observed_at
  ip_optional, mac_optional, hostname_optional, service_claims[]
  provenance_refs, quality, interpretation_limits

AssetLink:
  asset_id, observation_refs[], method: AUTO_IDENTIFIERS | HUMAN_PHYSICAL
  identity_claim_refs, rationale, actor_or_controller_ref, confirmed_at
  declared_asset_ref_optional, scope_status, identity_status

PCNames:
  asset_id, technical_name_claim_refs[], display_name
  comparison_key, naming_policy_ref, name_history[]

ClosureSnapshot:
  snapshot_id, audit_id, phase_id, exact_data_versions, operation_outcomes
  links_and_name_versions, unresolved_items, scope_and_executions_refs
  rules_and_catalog_versions, integrity_refs

PhaseArtifacts:
  closure_status: NONE | CONFIRMED
  coverage_status: NONE | READY | POLICY_UNRESOLVED | FAILED
  report_status: NONE | GENERATING | VERIFIED_STORED | UNKNOWN | FAILED
  route_status: NONE | PAUSED_CONFIRMED | HOST_PREPARATION_CONFIRMED

WriteResult: CONFIRMED | ALREADY_CONFIRMED | NO_EFFECT | UNKNOWN | CONFLICT
```

Absence vérifiée, indisponibilité et corruption sont distinguées. Aucune structure ne stocke de secret brut. Un candidat de rapprochement n’est pas un lien confirmé. Une adresse changeante n’est pas la clé primaire d’un actif.

## 6. Ports et dépendances

| Port | Contrat requis et limites |
|---|---|
| ENTRY/AUTH | Mission/clé/intégrité/session/délégation/route ; rôle auditeur même si dirigeant ; 3 échecs persistants et verrou10min ; aucune validation implicite |
| LOCAL_CONTEXT | API locales NET00/01, pas de scan pour sélectionner l’interface ; adaptateurs OS réellement disponibles |
| SCOPE | Qualification et preuve de rattachement, construction de cibles/exclusions ; privé seul insuffisant ; amendement explicite |
| CATALOG/CAPABILITIES | Catalogue versionné et méthodes livrées/qualifiées ; ne pas confondre supported_v1 spécifié et implémentation disponible |
| POLICY | Bornes/paramètres, périmètre, incidents, nommage, sources d’identification, assertions protocolaires et couverture |
| STORE/RECOVERY | Journal A, preuves, versions, idempotence et réconciliation ; reçu confirmé distinct d’effet réseau |
| EXECUTOR | Unités cataloguées bornées, source/cible imposées, superviseur d’arrêt, pas shell libre ; aucun pouvoir de modification |
| IDENTIFICATION | Outil local approuvé de lecture et provenance vers observation ; transport/rattachement à la mission à spécifier sans agent distant inventé |
| RULES | Faits intègres, comparables, applicables, règle/version/preuves ; résultat incertain si préconditions insuffisantes |
| REPORT/COVERAGE | Snapshot figé, calculs traçables, rapport intermédiaire local vérifié ; pas d’export automatique |
| UI/ALFRED | Affichage échappé, données réseau non fiables, contenus locaux, pas instruction exécutée depuis bannière/nom réseau |
| ROUTER | Pause/phaseposte autorisée sans lancement automatique, route courante idempotente |

Toute indisponibilité indispensable = blocage ou limite explicite selon le contrat. En TEST, les ports peuvent être doublés, sans émettre sur un réseau réel. Q-012 matériel/temps et Q-019 stockage ne sont pas clos par cette consolidation.

## 7. Catalogue UX des dix sous-séquences

Les objets suivants contiennent l’ensemble des interactions fonctionnelles consolidées. Les champs et textes d’interface sont des propositions de réalisation, sauf NOM-PC-V1 explicitement validée.

### N01 — Entrée et prérequis

```json
{
  "alfred": "Nous préparons la phase réseau. Votre accès et le contexte seront vérifiés. Aucun scan n’est lancé par cet écran.",
  "action": "Préparer la phase réseau",
  "gardes": [
    "Fin déclarative/route confirmée ou reprise autorisée",
    "A présent, intégrité dossier/produit",
    "Session/délégation auditeur valide ou authentification requise",
    "Verrou inactivité non contourné par code auditeur"
  ],
  "sortie": "Comprendre le réseau et décrire le parc connu"
}
```

### N02 — Pédagogie et parc connu

```json
{
  "alfred": "Décrivons ce que vous connaissez. Une estimation reste une estimation ; les observations seront recueillies séparément.",
  "contenus": [
    "Box/routeur, équipements de liaison, points d’accès, répéteurs",
    "Postes fixes/portables, tablettes, téléphones professionnels et équipements admis",
    "Utilité et limites de la découverte, pas preuve d’inventaire exhaustif"
  ],
  "formulaire_propose": [
    "Désignation",
    "Type",
    "Localisation/usage",
    "Groupe/quantité connue ou estimée",
    "Identifiants facultatifs déjà connus",
    "Incertitudes"
  ],
  "regles": [
    "Reprendre les déclarations disponibles avec leur provenance",
    "Aucun CIDR/MAC/série obligatoire arbitraire pour décrire un élément",
    "Aucun scan pour remplir le formulaire",
    "Ajouter un élément ne modifie pas l’autorisation ; amendement séparé si nécessaire",
    "Je ne connais pas le parc = limite explicite, pas parc vide certain"
  ],
  "action": "Enregistrer la description et poursuivre",
  "sortie": "Vérifier le périmètre réseau local"
}
```

### N03 — Contrôle et verrou du contexte réseau

```json
{
  "alfred": "Nous lisons les paramètres locaux et les rapprochons du périmètre autorisé. Une adresse privée n’est pas une preuve d’autorisation.",
  "lectures": "Interfaces IPv4, masques, passerelles, routage local, type liaison et sous-réseaux directement connectés ; pas requête de découverte.",
  "resultats": [
    "Contexte établi pour un périmètre précis",
    "Informations insuffisantes/ambiguës",
    "Environnement refusé"
  ],
  "resolutions": [
    "Autre interface candidate puis recontrôle",
    "Connexion au réseau autorisé",
    "Clarification/amendement du sous-réseau",
    "Pause",
    "Voie poste seul autorisée avec réserves, sans réussite réseau fabriquée"
  ],
  "action": "Confirmer ce cadre et préparer l’observation",
  "sortie": "Préparer l’observation réseau"
}
```

### N04 — Plan et découverte initiale

```json
{
  "alfred": "Relisez interface, périmètre, méthodes et bornes. Seul le plan présenté sera exécuté.",
  "methodes": [
    "ARP primaire directement connecté",
    "ICMP complémentaire borné",
    "NET-07 écoute passive bornée mDNS/NetBIOS/SSDP, aucune requête de découverte"
  ],
  "plan": [
    "Version périmètre/verrou",
    "Interface/contexte",
    "Cibles/exclusions",
    "Méthodes disponibles",
    "Bornes définies",
    "Limites et statut journal"
  ],
  "actions": [
    "Voir le plan de découverte",
    "Lancer la découverte réseau",
    "Arrêter la découverte"
  ],
  "progression": "Temps et unités mesurables ; nombre provisoire d’observations ; aucun 100% du parc.",
  "sortie": "Examiner les équipements observés"
}
```

### N05 — Examen des observations

```json
{
  "alfred": "Voici les informations effectivement recueillies dans cette exécution. Une observation n’est pas encore l’identité d’un PC.",
  "colonnes": [
    "Référence observation",
    "IP",
    "MAC si disponible",
    "Nom réseau éventuel",
    "Type probable",
    "Identification",
    "Rattachement périmètre",
    "Date/source/exécution"
  ],
  "fiche": [
    "Faits observés",
    "Propositions et confiance",
    "Éléments restant à établir"
  ],
  "regles": [
    "Pas requête réseau à l’ouverture/tri/filtre",
    "Services annoncés distincts de l’accessibilité vérifiée",
    "Non examinés différent de aucun service",
    "Compter observations/interfaces/appareils séparément",
    "Ne pas fusionner silencieusement doublons ou contradictions"
  ],
  "actions": [
    "Examiner cette observation",
    "Préparer la confirmation de cet équipement"
  ],
  "sortie": "Rapprocher et confirmer les équipements"
}
```

### N06 — Rapprochement, confirmation et nommage

```json
{
  "alfred": "Les identifiants concordants peuvent permettre un rattachement sans ambiguïté. Sinon, vérifions le poste physique. Le nom d’audit ne renomme jamais son système.",
  "auto": "Nom d’hôte + identifiant matériel admissible concordants, candidat unique, sources valides/comparables et aucune contradiction ; justification journalisée.",
  "manuel": [
    "Se rendre devant le PC et lancer l’outil approuvé indiqué",
    "Relever nom, IP et MAC de l’interface active correspondant au réseau audité",
    "Comparer avec observation datée ; IP complémentaire",
    "Voie numéro de série si lien probant disponible, sinon à identifier"
  ],
  "nommage_valide": [
    "Identifiant interne stable",
    "Nom technique observé et sa source conservés séparément",
    "Nom d’affichage unique dans la mission choisi/confirmé par auditeur après lien établi",
    "Suggestion possible d’un nom déclaré applicable",
    "Historique des changements, même identifiant interne",
    "Aucun renommage OS, aucune autorisation implicite",
    "Repère provisoire si identité non résolue"
  ],
  "actions": [
    "Identifier ce PC",
    "Revoir le rapprochement",
    "Enregistrer l’identification et le nom",
    "Enregistrer le nom d’affichage"
  ],
  "sortie": "Examiner les écarts"
}
```

### N07 — Écarts déclaré/observé

```json
{
  "alfred": "Examinons les différences sans transformer une explication en preuve ni modifier silencieusement le périmètre.",
  "vues": [
    "Déclarés sans observation rapprochée",
    "Observés non rattachés au parc",
    "Identifications incertaines",
    "Informations contradictoires"
  ],
  "regles": [
    "Non-observé ne prouve ni disparition ni absence",
    "Explication auditeur reste déclarative",
    "Inattendu ne signifie pas malveillant ni autorisé",
    "Comparaison groupe estimé/interfaces/PC pas arithmétique naïve",
    "Sources contradictoires préservées ; priorité local>réseau>déclaré seulement entre affirmations comparables/valides/actuelles",
    "Exclusions et amendements dans leur propre workflow"
  ],
  "actions": [
    "Ajouter une explication",
    "Revoir les candidats",
    "Laisser à vérifier",
    "Examiner le rattachement au périmètre"
  ],
  "sortie": "Préparer les contrôles réseau applicables"
}
```

### N08 — Préparer le plan de contrôles R01–R24

```json
{
  "alfred": "Les contrôles applicables sont proposés par le produit selon le catalogue, le contexte et les capacités livrées. Une autorisation de découverte ne couvre pas toutes ces opérations.",
  "fiche": [
    "Objectif",
    "Cible/contexte",
    "Méthode active/passive/analyse locale",
    "Prérequis et accords particuliers",
    "Bornes",
    "Preuves minimales",
    "Limites",
    "Disponibilité livrée"
  ],
  "etats_UI": [
    "Prêt à proposer",
    "Autorisation particulière requise",
    "Information manquante",
    "Non disponible",
    "Hors périmètre",
    "Analyse déjà disponible"
  ],
  "regles": [
    "Pas note ou verdict depuis un état de préparation",
    "R02 accord exact et identification suffisante",
    "R20 distinct de NET07",
    "R21 référentiel attendu",
    "R22 source/cible/politique explicites",
    "R18/R19 réutilisent données/rapprochements, pas opérations dupliquées"
  ],
  "sortie": "Passer à la confirmation de lancement"
}
```

### N09 — Exécuter et lire les contrôles

```json
{
  "alfred": "Seuls les contrôles présentés et autorisés seront lancés. Une opération terminée ne produit pas nécessairement une conclusion exploitable.",
  "actions": [
    "Lancer les contrôles présentés",
    "Arrêter les contrôles",
    "Voir preuves et limites",
    "Signaler une incohérence",
    "Préparer une vérification complémentaire"
  ],
  "affichage": [
    "Avancement opération",
    "Complétude/fiabilité des informations",
    "Conclusion de règle si exploitable",
    "Motif de non-exécution ou interruption"
  ],
  "regles": [
    "Pas ajout libre de sondes en fonction d’un résultat",
    "Unknown/partial/non réalisé distincts",
    "Faits→règles→constats→priorités→actions, règles identifiées et preuves",
    "Aucune remédiation distante implicite ; six EC visent poste local et workflow propre",
    "Pas même contrôle rejoué automatiquement après perte résultat"
  ],
  "sortie": "Voir la synthèse de la phase réseau"
}
```

### N10 — Bilan, fin de phase, couverture, rapport et transition

```json
{
  "alfred": "Relisez les identifications, écarts, contrôles et limites. Terminer ne signifie ni audit exhaustif ni validation du rapport final.",
  "bilan": [
    "Cadres/exécutions et versions",
    "Cartographie/identifications/noms",
    "Contrôles réalisés et non réalisés",
    "Constats et preuves",
    "Points ouverts"
  ],
  "ordre": [
    "Relecture",
    "Confirmation auditeur de fin sur snapshot exact",
    "Calcul couverture sur snapshot figé",
    "Génération/vérification/persistance rapport intermédiaire",
    "Pause sûre ou préparation phase postes"
  ],
  "actions": [
    "Revoir le bilan",
    "Terminer la phase réseau et préparer le rapport intermédiaire",
    "Consulter le rapport",
    "Préparer l’audit des postes",
    "Faire une pause"
  ],
  "regles": [
    "Aucune opération en cours/état indéterminé incompatible avec gel",
    "Réserve métier distincte d’intégrité ou écriture incertaine",
    "Pas seuil global de couverture inventé pour fermer phase1",
    "Génération rapport distincte de validation et route",
    "Pas export externe ni sauvegardeB/finalisation globale déclenchés ici",
    "Branche bloquée documente blocage, jamais observation réussie"
  ],
  "sortie": "Préparation phase2 sous ses propres gardes, pas audit local automatique"
}
```

## 8. Matrice de traçabilité des 24 contrôles

Les fiches ci-dessous reprennent le catalogue ; elles ne constituent pas des commandes exécutées. Tout port/service hors de ces contrats exige un plan et une autorisation appropriés. Règle de preuve insuffisante : unknown/partial, jamais conclusion plus forte. [file:93]

| ID | Objet | Méthode prévue | Limites/prérequis spécifiques |
|---|---|---|---|
| R-01 | SMB anonyme | Négociation SMB TCP445 et session nulle strictement limitée | Aucune écriture, lecture de fichier, téléchargement ou mot de passe ; implémentation SMB disponible requise. |
| R-02 | Identifiants par défaut | Identification préalable suffisante puis un seul couple connu explicitement autorisé et lié au fabricant/modèle | Aucun essai sur identification insuffisante ; ni dictionnaire, répétition, secret affiché ou enregistré ; autorité d’accord à instancier. |
| R-03 | Base de données sans authentification | Connexion protocolaire minimale, santé/version/métadonnée non intrusive ; MySQL/MariaDB3306, SQLServer1433, PostgreSQL5432, MongoDB27017, Redis6379, Elasticsearch/OpenSearch9200 | Aucun contenu métier, identifiant, jeton, création, modification ou suppression. |
| R-04 | RDP accessible | TCP3389 et négociation RDP minimale | Aucun compte testé, aucune ouverture de session ; accessibilité ne prouve pas compromission. |
| R-05 | Telnet | TCP23 et bannière/négociation minimale | Aucune authentification. |
| R-06 | FTP anonyme | TCP21, USER anonymous, puis arrêt immédiat selon catalogue | Aucun listage/transfert/dépôt/suppression ; conclusion limitée à la réponse obtenue, pas d’échange supplémentaire improvisé. |
| R-07 | VNC sans protection | Négociation RFB minimale TCP5900 | Annonce de méthode de sécurité, pas session graphique. |
| R-08 | SNMP communauté public | Une requête UDP161 bornée, métadonnée système minimale | Aucun parcours MIB étendu ni modification. |
| R-09 | RTSP accessible | OPTIONS TCP554 puis arrêt | Aucun visionnage, capture ou conservation de flux. |
| R-10 | Impression/admin accessible | Bannière TCP9100 et paramètres Web publiquement accessibles | Aucun document envoyé à l’impression. |
| R-11 | NFS exposé | Interrogation RPC/NFS limitée sur2049 | Aucun montage ni lecture de fichiers. |
| R-12 | Configuration SSH pré-authentification | Bannière/négociation TCP22 | Pas de compte/mot de passe testé ; source insuffisante sur mécanisme d’auth = inconnu, pas essai supplémentaire ; indicateur de configuration, pas compromission. |
| R-13 | TLS/certificat | Négociation TLS et certificat/dates/protocoles/suites selon politique | Pas déchiffrement des échanges ; expiration exige temps exploitable ; paramètres cryptographiques versionnés. |
| R-14 | UPnP annoncé | Analyse des annonces SSDP passivement recueillies | Pas de nouvelle interrogation ; absence d’annonce = unknown, pas not_exposed. |
| R-15 | En-têtes Web | HEAD ou GET minimal sans authentification | Pas exploration applicative/formulaire ; limites réponse/redirections/cibles à instancier. |
| R-16 | Version de service | Bannière ou réponse minimale fiable | Version ambiguë = unknown ; réutiliser réponse existante applicable si possible. |
| R-17 | Correspondance CVE | Analyse locale produit/version fiables et base embarquée datée/versionnée | Pas Internet ; approximation ou version absente = unknown ; pas preuve d’exploitation. |
| R-18 | Classification | Analyse OUI, ports, services, annonces et bannières disponibles | Type probable et confiance, pas identité physique certaine ; aucune collecte cachée pour compléter les entrées. |
| R-19 | Inconnu/inattendu | Rapprochement parc déclaré/observé et confirmation physique si nécessaire | Réutiliser N06/N07, pas seconde identité ni nouvelles requêtes ; MAC = interface, pas PC. |
| R-20 | Résolution de noms spécifique | Requête bornée sur nom aléatoire non lié à un actif réel | Distinct de NET-07 passif ; ni empoisonnement, réponses aux postes ni capture d’identifiants. |
| R-21 | Référentiel DHCP/DNS | Requête de test et comparaison aux serveurs attendus | Référentiel absent = unknown ; aucun changement de bail ou DNS. |
| R-22 | Segmentation | Accessibilité entre source/cible représentatives déclarées et autorisées | Couple et politique de segmentation requis ; aucun franchissement/cible hors périmètre. |
| R-23 | Signature SMB | Négociation SMB pré-authentification | Pas relais d’authentification ; dépendance SMB qualifiée ; pas déduction depuis nom du poste. |
| R-24 | Wi-Fi observé | API Wi-Fi native du poste connecté ; séparation invité seulement si réseau déclaré et accessible | partial_v1 ; WPS unknown sans source fiable ; un point d’accès ne représente pas tous les AP ; toute sonde intersegment suit R22. |

### 8.1 Points techniques à qualifier, sans extension silencieuse

- R06 : USER anonymous suivi d’arrêt n’autorise pas l’affirmation d’une session complète si la réponse n’en apporte pas la preuve ; ne pas ajouter PASS ou listage pour « compléter ».
- R12 : ne pas prétendre connaître l’autorisation de mot de passe si la méthode pré-authentification retenue ne le démontre pas ; aucun compte ne sera testé pour compenser.
- R13 : un temps non exploitable empêche les conclusions calendaires certaines, sans supprimer les autres faits TLS exploitables.
- R15 : les redirections et destinations calculées depuis une réponse ne deviennent jamais de nouvelles cibles autorisées ; politique de suivi à instancier.
- NET05 et exclusions : ARP/broadcast/annonces peuvent être reçus hors des cibles unicast ; ne pas promettre absence physique totale de trafic vers tout appareil exclu. Si une exclusion exige zéro sollicitation et que la méthode ne peut l’assurer, blocage/réduction du plan. Traitement des données incidentes minimales à définir.
- R02 : pas de budget d’essai remis à zéro par timeout, crash, double clic ou nouvel identifiant de tentative. Le registre d’essai effectif et les règles de récupération doivent empêcher une répétition interdite. Résultat inconnu après émission = revue/récupération, pas rejeu.

## 9. Orchestrateur principal

```text
FUNCTION EnterNetworkPhase(entry, ports):
  ctx = ports.entry.VerifyStage5CompletionOrAuthorizedResume(entry)
  IF ctx NOT VERIFIED: RETURN BLOCKED
  state = ports.store.ReadAuthoritativePhase(ctx.audit_id)
  IF state NOT VERIFIED_OR_VERIFIED_INITIAL: RETURN RECOVERY_REQUIRED
  IF state.pending_writes OR state.unresolved_execution_refs:
    RETURN ReconcileNetworkPhase(ctx, state, ports)
  IF state.route_status == HOST_PREPARATION_CONFIRMED:
    RETURN ports.router.ResolveCurrentAuthorizedRouteWithoutReset(ctx)
  IF state.closure_status == CONFIRMED:
    RETURN ResumeArtifactsAfterClosure(ctx, state, ports)

  view = FirstUsefulNetworkViewWithoutReplayingOperations(state)
  LOOP:
    IF NOT ports.entry.MissionContextUsable(ctx):
      RETURN HandleNetworkIncident(ctx, state, ACCESS_LOSS, ports)
    event = ports.ui.RenderAndWait(view, state)
    IF event IS QUESTION:
      ports.alfred.ExplainApprovedContextWithoutToolsSecretsOrVerdictMutation(event)
      CONTINUE
    IF event IS READ_ONLY_REVIEW:
      view = OpenExistingDataOnly(event, state)
      CONTINUE
    IF event IS KEY_OR_RIGHTS_OR_CONTEXT_CHANGE:
      RETURN HandleNetworkIncident(ctx, state, event.reason, ports)
    IF event IS PAUSE:
      RETURN PauseNetworkPhaseSafely(ctx, state, ports)
    result = DispatchAllowedNetworkAction(ctx, state, view, event, ports)
    IF result IS TERMINAL_OR_RECOVERY: RETURN result
    IF result HAS VERIFIED_STATE: state = result.state
    view = NextViewForConfirmedEffectsOrExplainRefusal(result, state)
  END LOOP
END FUNCTION
```

Dispatcher fermé : SAVE_KNOWN_INVENTORY, CHECK_LOCAL_SCOPE, CONFIRM_SCOPE_FRAME, BUILD_DISCOVERY, CONFIRM_AND_RUN_DISCOVERY, REQUEST_STOP, REVIEW_OBSERVATIONS, PROPOSE_LINK, CONFIRM_PHYSICAL_LINK, SAVE_PC_NAME, ANNOTATE_DISCREPANCY, REQUEST_SCOPE_AMENDMENT, BUILD_CONTROL_PLAN, CONFIRM_AND_RUN_CONTROLS, PREVIEW_CLOSURE, CONFIRM_CLOSURE, RESUME_ARTIFACTS, REQUEST_HOST_PREPARATION. Un message utilisateur ou réseau ne crée jamais un nouvel operation_id libre.

## 10. Mutations et reçus : contrat commun

```text
FUNCTION CommitNetworkMutation(ctx, state, action, exact_payload, authority, ports):
  REQUIRE NoUnknownWriteOrUnresolvedConflictingExecution(state)
  REQUIRE ports.entry.ActionAllowedNow(ctx, action, authority)
  REQUIRE DependenciesAndVersionsMatch(state, exact_payload)
  result = ports.store.CommitWithSynchronizedGuardsAndExpectedRevision(
      ctx, state.revision, action, exact_payload, authority)
  SWITCH result.status:
    CASE CONFIRMED, ALREADY_CONFIRMED:
      RETURN VerifiedReadbackOfExactEffectOrRecovery(result)
    CASE NO_EFFECT:
      RETURN STAY_WITHOUT_SUCCESS
    CASE UNKNOWN, CONFLICT:
      RETURN RECOVERY_REQUIRED_WITH_OPERATION_REF(result.operation_ref)
    DEFAULT:
      RETURN BLOCKED
  ENDSWITCH
END FUNCTION
```

Un reçu d’écriture ne prouve pas qu’un paquet est parti, ni qu’il n’est pas parti. Les journaux STARTED et FINISHED sont distincts ; panne entre journal et effet réseau = état d’exécution à réconcilier. Aucune garantie « exactly once réseau » n’est revendiquée. REQUIRE désigne un refus typé géré par le contrôleur ; pas exception non traitée laissant un écran de succès.

## 11. N01/N02 — Entrée et parc connu

```text
FUNCTION PrepareAuditorSession(ctx, ports):
  IF ports.auth.InactivityLocked(ctx): RETURN DIRECTOR_UNLOCK_REQUIRED
  IF ports.auth.ExistingUnlockedAuditorSessionValid(ctx):
    RETURN RevalidateExistingSessionWithoutUnnecessaryCodePrompt()
  RETURN ports.auth.AuthenticateAuditorWithDedicatedInputAndCheckDelegation(ctx)
END FUNCTION

FUNCTION SaveKnownInventory(ctx, state, draft, ports):
  REQUIRE ValidAuditorContext(ctx)
  REQUIRE ports.policy.InventorySchema IS APPROVED
  REQUIRE draft HasExplicitSourcesAndKnownEstimatedUnknownQuantities
  REQUIRE NoUnknownValueConvertedToZeroOrConfirmedIdentity(draft)
  REQUIRE NoCollectorWasInvokedToPopulateThisForm()
  REQUIRE ReusePreparedDeclarationsWithoutChangingTheirProvenance(draft)
  changes = CompareToExistingInventoryAndScope(draft, state)
  IF changes RequireAuthorizationAmendment:
    RETURN SCOPE_AMENDMENT_REQUIRED_WITH_DRAFT_PRESERVED
  REQUIRE UserReviewedExactDraft(draft)
  RETURN CommitNetworkMutation(ctx, state, SAVE_KNOWN_INVENTORY,
                               VersionedDeclaredInventory(draft), AUDITOR, ports)
END FUNCTION
```

SELF conserve des rôles distincts. La saisie du parc enrichit le déclaratif ; elle ne change ni les exclusions ni les confirmations du dirigeant. Les amendements autorisés de l’auditeur concernent l’organisation déjà autorisée, sans levée d’exclusion, avec journal sensible pour ajout de sous-réseau. L’impact sur les autres confirmations doit suivre le contrat d’amendement et ne peut être supposé nul.

## 12. N03 — Lecture locale et verrou

```text
FUNCTION CheckLocalScope(ctx, state, selected_interface_optional, ports):
  REQUIRE ValidAuditorContext(ctx)
  local = ports.local_context.ReadNativeParametersWithoutDiscoveryPackets()
  IF local NOT VERIFIED: RETURN CONTEXT_UNAVAILABLE
  candidate = SelectExplicitCandidateOrSingleUnambiguousInterface(local,
                                       selected_interface_optional)
  IF candidate NOT ESTABLISHED: RETURN INTERFACE_REVIEW_REQUIRED
  REQUIRE ports.policy.ScopeAdmissionAndExclusionPolicy IS APPROVED
  qualified = ports.scope.CompareToAuthorizedScope(candidate, state.scope_version)
  IF qualified IS PUBLIC_OR_SHARED_OR_AMBIGUOUS_OR_OUTSIDE_SCOPE:
    RETURN BLOCKED_WITH_REASONS_AND_SAFE_RESOLUTION
  IF qualified NOT ESTABLISHED: RETURN SCOPE_CLARIFICATION_REQUIRED
  REQUIRE qualified.private AND qualified.authorized
  REQUIRE MethodCompatibleWithDirectConnectionAndExclusionSemantics(qualified)
  RETURN SCOPE_FRAME_TO_REVIEW(qualified, local.revision)
END FUNCTION

FUNCTION ConfirmScopeFrame(ctx, state, frame, explicit_click, ports):
  REQUIRE explicit_click == CONFIRM_SCOPE_FRAME
  REQUIRE frame ContainsExactAuditScopeContextTargetsExclusions
  REQUIRE FrameStillMatchesCurrentLocalContextAndScope(frame)
  REQUIRE ConfirmationAndJournalPolicyResolved()
  RETURN CommitNetworkMutation(ctx, state, CONFIRM_SCOPE_FRAME,
                               frame, AUDITOR, ports)
END FUNCTION
```

Un contexte privé n’est jamais automatiquement interne autorisé. Plusieurs routes/VPN/interfaces ne sont pas sélectionnés arbitrairement. L’algorithme de qualification doit établir ses preuves ; demander « faites-vous confiance au réseau ? » ne résout pas seul une ambiguïté technique. Le cadre confirmé est ensuite utilisé comme ScopeGuard seulement si son reçu est vérifié et sa validité toujours établie.

## 13. N04 — Construire et lancer la découverte

```text
FUNCTION BuildDiscoveryPlan(ctx, state, ports):
  REQUIRE CurrentScopeGuardIsVerifiedAndApplicable(state)
  methods = ports.catalog.DeliveredMethodsFor([NET05, NET06, NET07])
  REQUIRE MandatoryMethodAvailabilityPolicySatisfied(methods)
  REQUIRE BudgetProfilesResolvedForEachMethod(methods)
  plan = FrozenPlan(
      active_units = BoundedARPDirectlyConnectedPlusICMPWithinScope(methods),
      passive_units = BoundedListenOnlyMDNSNetBIOSSSDP(methods),
      targets = state.scope_guard.exact_targets,
      exclusions = state.scope_guard.exclusions,
      context = state.network_context_revision)
  REQUIRE EveryActiveUnitFitsApprovedExclusionSemantics(plan)
  RETURN PLAN_FOR_REVIEW_WITHOUT_EMISSION(plan)
END FUNCTION

FUNCTION ConfirmAndRunDiscovery(ctx, state, plan, click, ports):
  REQUIRE click == LAUNCH_EXACT_DISCOVERY_PLAN
  approval = BindExplicitClickToExactFrozenPlanAndCurrentActor(plan)
  REQUIRE RevalidatedAdmission(ctx, state, plan, approval)
  RETURN RunBoundedPlan(ctx, state, plan, approval, ports)
END FUNCTION
```

RevalidatedAdmission vérifie A, intégrité, session ouverte/délégation/temps, scope privé autorisé, refus public/partagé/ambigu, versions/cibles/exclusions, budget, disponibilité, capacités et absence d’opération incompatible. Échec = refus avant émission. Le bouton « voir le plan » n’appelle pas l’exécuteur.

## 14. Moteur commun d’exécution bornée

```text
FUNCTION RunBoundedPlan(ctx, state, plan, approval, ports):
  REQUIRE ExactPlanAndApprovalValidAndCurrent(ctx, state, plan, approval)
  reservation = ports.executor.ReserveExclusiveExecutionContext(plan)
  IF reservation NOT ACQUIRED: RETURN BUSY_NO_EMISSION
  TRY:
    start = CommitNetworkMutation(ctx, state, PLAN_START_AUTHORIZED,
        plan.refs_and_approval_without_secrets, AUDITOR, ports)
    IF start NOT VERIFIED_EFFECT: RETURN NO_LAUNCH_OR_RECOVERY(start)
    run_state = start.state
    FOR EACH unit IN TopologicallyOrderedUnits(plan):
      IF StopRequestedOrNewLaunchForbidden(ctx, run_state):
        RecordRemainingAsNotExecutedWithReasonIfWritable()
        BREAK
      IF NOT UnitPreconditionsAndCurrentGuardsHold(unit, ctx, run_state):
        outcome = NOT_EXECUTED_WITH_REASON
      ELSE IF unit.mode == LOCAL_DERIVATION:
        outcome = DeriveFromVerifiedApplicableExistingSourcesOnly(unit)
      ELSE:
        IF NOT UnitApprovedInExactPlanWithSpecialApprovalIfRequired(unit, approval):
          outcome = NOT_EXECUTED_AUTHORIZATION_REQUIRED
        ELSE:
          issued = ports.store.RecordUnitIntentBeforeEffectIfAllowed(unit)
          IF issued NOT CONFIRMED:
            RETURN RECOVERY_OR_NO_EMISSION(issued)
          outcome = ports.executor.ExecuteCataloguedBoundedUnit(
              unit, source_interface = plan.context.source_interface,
              policy_guard = LiveIndependentGuard,
              no_shell = TRUE, no_free_redirect_targets = TRUE)
      normalized = ValidateNormalizeAndMinimizeEvidence(unit, outcome)
      saved = ports.store.SaveUnitOutcomeEvidenceAndRunCursorWithGuards(
                                  run_state.revision, normalized)
      IF saved NOT CONFIRMED:
        StopNewLaunchesAndContainActiveUnits()
        RETURN RECOVERY_REQUIRED
      run_state = saved.verified_state
      PublishMeasuredProgressNotSecurityScore(run_state)
    END FOR
    REQUIRE NoUnitStillRunningOrUnknown()
    RETURN PersistPlanOutcomeFromActualUnitOutcomesWithConfirmedReadback(run_state)
  FINALLY:
    // STOP_PENDING/UNKNOWN conserve la réservation logique nécessaire.
    ports.executor.ReleaseOnlyIfExecutionDeterminedAndQuiescent(reservation)
END FUNCTION
```

Le journal START_AUTHORIZED est lié à une référence de tentative stable. Avant même l’enregistrement, réserver/dédupliquer la demande de lancement ; après panne, un journal d’intention sans effet établi demeure à réconcilier, jamais traité comme preuve de non-émission.

La sauvegarde de résultats d’une unité déjà autorisée après expiration/verrouillage possède une autorité de finalisation limitée distincte du droit de lancer une nouvelle unité. Elle conserve les bornes et références de la collecte initiale, ne contourne pas un support inaccessible et n’autorise aucune suite active. Si cette finalisation ne peut être effectuée, signaler l’incertitude.

Les écritures du moteur portent toujours les références audit/phase/run/unit et la révision issue du dernier commit, pas un snapshot initial périmé. Les dérivations locales n’émettent pas de paquets. L’adaptateur ne peut suivre une réponse réseau vers une autre cible hors du plan ; bornes de parsing/tailles/temps obligatoires.

L’ordonnancement exact séquentiel ou parallèle est une décision d’implémentation soumise aux bornes globales et par unité. Le listing séquentiel n’autorise pas des workers non bornés. En UI réelle, le superviseur reçoit de manière asynchrone demandes d’arrêt, retrait A, changements réseau et droits pendant ExecuteCataloguedBoundedUnit ; le thread d’affichage ne doit pas attendre la fin d’un appel bloquant pour détecter ces événements. Ce superviseur indépendant est une dépendance obligatoire. Une « unité déjà engagée » pour expiration/inactivité doit être définie précisément ; cela ne donne pas droit à toutes les unités restantes du plan.

## 15. N05 — Examen des observations sans effet réseau

```text
FUNCTION ReviewObservations(ctx, state, filter, ports):
  REQUIRE AuthorizedReadAccess(ctx)
  observations = ReadVerifiedObservationsForRunsAndContext(state)
  view = ProjectOnlyAvailableValuesAndExplicitUnknowns(observations)
  view.Separate([OBSERVED_FACT, PROBABLE_CLASSIFICATION,
                 PHYSICAL_IDENTITY_STATUS, SCOPE_STATUS])
  view.LabelServicesAs([ANNOUNCED, ACCESS_TESTED, NOT_EXAMINED])
  view.CountUnitsExplicitly([OBSERVATIONS, INTERFACES, ESTABLISHED_ASSETS])
  REQUIRE NoNetworkExecutorInvoked()
  RETURN RenderEscapedReadOnly(view, filter)
END FUNCTION
```

Nom réseau et bannière sont des données non fiables : pas de commande ou d’instruction de modèle issue de leur contenu. Ouvrir, trier, filtrer ou afficher une carte ne sonde pas l’équipement. Toute classification reste probable et liée aux sources effectivement disponibles.

## 16. N06 — Rapprochement automatique ou physique

```text
FUNCTION ResolveAttachment(observation, candidates, policy):
  REQUIRE policy.IdentifierComparabilityAndFreshnessRules ARE RESOLVED
  claims = ValidComparableCurrentClaims(observation, candidates)
  IF MissingHostnameOrAdmissibleHardwareIdentifier(claims):
    RETURN HUMAN_REVIEW_REQUIRED
  matching = CandidatesWithMatchingHostnameAndHardwareId(claims)
  IF Count(matching) != 1: RETURN HUMAN_REVIEW_REQUIRED
  IF ContradictionOrCollisionPresent(claims): RETURN HUMAN_REVIEW_REQUIRED
  RETURN AUTO_ATTACHMENT_CANDIDATE_WITH_EXACT_EVIDENCE(matching[0], claims)
END FUNCTION

FUNCTION CommitAutomaticAttachment(ctx, state, resolution, ports):
  REQUIRE resolution IsUniqueContradictionFreeVerifiedIdentifierMatch
  REQUIRE ExactClaimsAndAssetStillCurrentAndUnlinkedIncompatibly(resolution)
  RETURN CommitNetworkMutation(ctx, state, ATTACH_BY_IDENTIFIERS,
       LinkWithMethodAndRationale(resolution, AUTO_IDENTIFIERS), CONTROLLER, ports)
END FUNCTION

FUNCTION PreparePhysicalConfirmation(ctx, state, observation, ports):
  REQUIRE AuthorizedAuditorAndPermittedLocalIdentificationWorkflow(ctx)
  local = ports.identification.ReadApprovedToolOutputFromPhysicalPC()
  REQUIRE local.HasProvenanceAndCorrectActiveInterfaceForAuditedNetwork
  comparison = CompareObservedAndLocalClaimsWithoutInventedValues(
                         observation, local)
  IF comparison.HasCollisionOrContradiction:
    RETURN HUMAN_REVIEW_WITH_SOURCES
  IF comparison.HostnameAndRelevantMACConcordant:
    RETURN PHYSICAL_CONFIRMATION_RECAP(comparison, ip_role = COMPLEMENTARY)
  IF comparison.RequiresSerialRoute:
    proof = ports.identification.EstablishSerialToExactObservationLink()
    IF proof IS SUFFICIENT_UNDER_APPROVED_POLICY:
      RETURN PHYSICAL_CONFIRMATION_RECAP(proof)
  RETURN KEEP_TO_IDENTIFY
END FUNCTION

FUNCTION ConfirmPhysicalLink(ctx, state, reviewed_comparison, click, ports):
  REQUIRE click == CONFIRM_EXACT_PHYSICAL_LINK
  REQUIRE SourcesAndObservationVersionsStillMatch(reviewed_comparison)
  REQUIRE EvidenceSufficientNoCollisionNoContradiction(reviewed_comparison)
  RETURN CommitNetworkMutation(ctx, state, ATTACH_PHYSICALLY,
       LinkWithMethodActorAndEvidence(reviewed_comparison), AUDITOR, ports)
END FUNCTION
```

MAC pertinente = Wi-Fi ou Ethernet réellement utilisée, pas VPN/virtuelle/non connectée. MAC aléatoire, nom manquant ou série localement lisible ne justifient pas à eux seuls une association arbitraire ; si le lien probant vers l’observation manque, garder à identifier. Le choix outil/OS, transport des preuves, contrôles anti-substitution et déplacement éventuel de A restent à spécifier sans postuler un agent distant.

## 17. NOM-PC-V1 — Nommer sans renommer l’OS

```text
FUNCTION SavePCDisplayName(ctx, state, asset_ref, proposed_name, ports):
  REQUIRE ValidAuditorContext(ctx)
  REQUIRE EstablishedIdentityLinkFor(asset_ref)
  policy = ports.policy.RequireApprovedPCNamingParameters()
  IF policy IS UNRESOLVED: RETURN NAMING_PARAMETERS_REQUIRED
  checked = ValidateDisplayNameAndDeriveComparisonKey(proposed_name, policy)
  IF checked NOT VALID: RETURN FIELD_ERROR
  REQUIRE UserReviewedDisplayOnlyMeaning(checked.display)
  payload = {
    asset_id: asset_ref.id,
    display_name: checked.display,
    comparison_key: checked.key,
    expected_asset_and_name_versions: asset_ref.versions,
    preserve_technical_name_and_evidence: TRUE,
    preserve_previous_names: TRUE,
    rename_operating_system: FALSE
  }
  RETURN ports.store.CommitUniqueNameWithinAuditWithSameGuards(
      ctx, state.revision, payload,
      duplicate_key_other_asset = DENY,
      same_asset_same_effect = IDEMPOTENT,
      collision_race = CONFLICT)
END FUNCTION
```

Un contrôle d’unicité avant saisie ne suffit pas : contrainte au commit pour deux noms concurrents. La normalisation des comparaisons, accents/casse/espaces et taille maximale doivent être définies, pas supposées. Avant identité établie, utiliser un repère provisoire système qui ne fait pas croire à une confirmation. Si lien et nom sont confirmés par le même écran, le plan couvre leurs effets cohérents ; si nom seul après auto-rattachement, ne recrée pas le lien.

Renommer le libellé conserve asset_id, résultats, historique et autorisations inchangés. La validité de l’identification n’est pas fabriquée par le nom unique.

## 18. N07 — Écarts et amendements

```text
FUNCTION BuildDiscrepancyView(state):
  RETURN CompareDeclaredAndObservedUsingEstablishedLinks(
      expected_without_link = NOT_OBSERVED_IN_THIS_RUN,
      observed_without_declared_match = TO_QUALIFY,
      unresolved_identity = TO_IDENTIFY,
      contradictory_claims = REVIEW_REQUIRED,
      groups_and_interfaces = KEEP_DISTINCT)
END FUNCTION

FUNCTION AnnotateDiscrepancy(ctx, state, item, declaration, ports):
  REQUIRE ValidAuditorContext(ctx)
  REQUIRE declaration IsBoundedAndExplicitlyDeclaredNotMeasured
  RETURN CommitNetworkMutation(ctx, state, ADD_DECLARATIVE_EXPLANATION,
       {item_ref, exact_versions, declaration, preserve_original_claims = TRUE},
       AUDITOR, ports)
END FUNCTION

FUNCTION RequestScopeAmendment(ctx, state, change, ports):
  REQUIRE ValidAuthorityForExactChange(ctx, change)
  REQUIRE NoExplicitDirectorExclusionLifted(change)
  REQUIRE change BelongsToAlreadyAuthorizedOrganisationOrPermittedSubnetProcess
  impact = ports.scope.PlanVersionedAmendmentAndDependentInvalidations(change)
  IF impact NOT RESOLVED: RETURN AMENDMENT_POLICY_REQUIRED
  REQUIRE UserReviewedExactChangeAndSensitiveEffects(impact)
  RETURN CommitNetworkMutation(ctx, state, AMEND_SCOPE,
          impact.WithSensitiveJournalAndGuardPlanInvalidations(), AUDITOR, ports)
END FUNCTION
```

Ne pas supprimer du dénominateur un poste déclaré pour embellir la couverture. Préserver historique/explications, pas d’hypothèse « éteint » transformée en preuve. La priorité de source local>réseau>déclaré ne s’applique qu’à des affirmations comparables valides/actuelles ; contradiction au même rang = revue. Une identité établie ne résout pas automatiquement un rattachement d’autorisation.

## 19. N08 — Construire le plan des contrôles applicables

```text
FUNCTION BuildControlPlan(ctx, state, ports):
  REQUIRE ApplicableVerifiedScopeGuard(state)
  specs = ports.catalog.LoadApprovedR01ThroughR24()
  plan = NewPlanBoundToCurrentVersions(state)
  FOR EACH spec IN specs:
    FOR EACH candidate_context IN RelevantContextsNotAssumedAllHosts(spec, state):
      availability = ports.capabilities.VerifiedAvailability(spec, candidate_context)
      eligibility = EvaluatePrerequisitesAndAuthority(spec, candidate_context)
      IF availability NOT AVAILABLE_OR_QUALIFIED_FOR_EXECUTION:
        plan.RecordNotExecutable(spec, reason = CAPABILITY_NOT_ESTABLISHED)
      ELSE IF eligibility NOT ESTABLISHED:
        plan.RecordMissingPrerequisiteOrApproval(spec, eligibility)
      ELSE IF spec IN [R14, R17, R18, R19] AND ApplicableEvidenceAlreadyAvailable():
        plan.AddLocalDerivationOrExistingResultReference(spec)
      ELSE:
        REQUIRE ParametersAndBudgetsResolved(spec)
        plan.AddExactCataloguedUnit(spec, candidate_context)
    END FOR
  END FOR
  REQUIRE EveryActiveUnitHasExactAllowedTargetsAndExclusions(plan)
  REQUIRE R02IdentityAndExplicitOnePairApprovalOrNoAttempt(plan)
  REQUIRE R20NotSubstitutedForPassiveListening(plan)
  REQUIRE R21ReferenceResolvedOrUnknownWithoutFalseRogueVerdict(plan)
  REQUIRE R22ExactSourceTargetAndPolicyOrNoTest(plan)
  REQUIRE R24PartialAndBoundToActualHostWiFiContext(plan)
  RETURN FrozenPlanForReview(plan)
END FUNCTION
```

Pas d’identifiants par défaut affichés/enregistrés en clair : le plan R02 référence un descripteur protégé approuvé ; la manière dont l’autorité habilitée valide exactement l’essai reste à instancier. L’ajout d’une sonde préliminaire pour satisfaire une précondition exige qu’elle soit elle-même décrite et autorisée ; pas de « probe caché » dans EvaluatePrerequisites.

Pour les prérequis manquants : le plan documente la limite. Si aucune unité n’est exécutable, ne pas lancer un faux run : proposer bilan documenté des non-réalisations. L’éligibilité n’est pas une conformité.

## 20. N09 — Exécuter, normaliser, qualifier et expliquer

```text
FUNCTION ConfirmAndRunControls(ctx, state, plan, explicit_click, ports):
  REQUIRE explicit_click == LAUNCH_PRESENTED_CONTROLS
  approval = BindToExactPlanActorTargetsParametersAndVersions(plan)
  REQUIRE RevalidatedAdmission(ctx, state, plan, approval)
  run = RunBoundedPlan(ctx, state, plan, approval, ports)
  IF run RequiresRecovery: RETURN run
  RETURN QualifyPersistedRun(ctx, run.verified_state, run.refs, ports)
END FUNCTION

FUNCTION QualifyPersistedRun(ctx, state, run_refs, ports):
  facts = ReadVerifiedMinimizedFacts(run_refs)
  applicable = FilterByIntegrityScopeFreshnessComparability(facts)
  REQUIRE UnusableFactsRemainTraceableWithoutFalseFindings()
  evaluation = ports.rules.EvaluateVersionedRulesWithActualInputReferences(applicable)
  REQUIRE EveryFindingTracesToActualRuleAndEvidence(evaluation)
  REQUIRE NoConclusionStrongerThanAllowedEvidence(evaluation)
  RETURN CommitNetworkMutation(ctx, state, STORE_RULE_RESULTS,
      evaluation.WithReservesAndReasonsForUnperformedControls(), CONTROLLER, ports)
END FUNCTION
```

Préserver séparément : exécution (planifié/en cours/terminé/échoué/interrompu/non réalisé), qualité (valide/partielle/inconnue), conclusion métier (exposed/not_exposed si démontrée, informatif/incertain selon règle). Le statut supported_v1 est une capacité spécifiée, pas un résultat de conformité ni une qualification d’adaptateur.

Ouvrir une preuve ou demander une explication n’exécute aucune nouvelle unité. Une vérification complémentaire repasse par un plan ; pas de scan automatique depuis une réponse d’Alfred. Le contrôleur limite la collecte aux métadonnées/réponses minimales prévues. Les constats et preuves initiaux restent distincts de toute intervention/vérification ultérieure. [file:99][file:100]

Pas de bouton « corriger le réseau ». Les six EC actuelles ne concernent que le poste local identifié et nécessitent leur propre workflow qualifié ; AM/HV1 ne deviennent pas EC par accord général. Les références d’actions peuvent figurer au bilan sans lancer de modification. [file:99]

## 21. Arrêts, incidents et reprise

```text
FUNCTION HandleNetworkIncident(ctx, state, reason, ports):
  ports.executor.BlockNewOperationLaunches()
  ports.secret_ui.HideIfAnySpecialApprovalView()
  ports.alfred.CancelPendingReplyIfAccessLost()
  IF reason IN [DELEGATION_EXPIRED, INACTIVITY_LOCK]:
    ports.executor.AllowOnlyPreviouslyAuthorizedReadonlyUnitToFinishWithinBounds()
    ports.auth.ApplyLockOrRenewalRequirement(reason)
  ELSE:
    ports.executor.ContainOrStopAffectedUnitsUnderTheirSafeStopContracts(reason)
  IF reason == NETWORK_CONTEXT_CHANGED:
    InvalidateApplicableScopeGuardPlansAndPendingApprovals()
  IF reason == DELEGATION_REVOKED:
    RevokePendingApprovalsAndLockAuditorSession()
  IF StorageStillAccessibleAndAuthorized():
    RecordIncidentAndActualExecutionStatesWithoutClaimingAllResultsSaved()
  ELSE:
    KeepLastConfirmedCheckpointAsOnlyDurableAnchor()
  RETURN INCIDENT_OR_RECOVERY_REQUIRED
END FUNCTION

FUNCTION ReconcileNetworkPhase(ctx, state, ports):
  REQUIRE RevalidatedMissionContextBeforeRecovery(ctx)
  truth = ports.recovery.ReadWritesAndExecutionLedgerWithoutActiveProbes(state)
  IF truth IS UNKNOWN_OR_INCONSISTENT: RETURN RECOVERY_REQUIRED
  REQUIRE NoAutomaticReplayOfUncertainUnitsEspeciallyR02()
  MarkInterruptedOrUnresolvedOperationsWithActualEvidence(truth)
  RETURN VerifiedSafeResumeRouteAndFreshGuardsRequired(truth)
END FUNCTION
```

L’application peut perdre l’interface ou la possibilité de journaliser pendant un arrêt ; aucun succès de sauvegarde universel n’est promis. Un verrou global STOP_PENDING empêche un second run incompatible même si la fonction appelante a rendu la main. Une pause demande l’arrêt des nouvelles opérations, attend un état maîtrisé, puis enregistre un point non secret si possible. Si retrait A, ne pas tenter d’écriture sur un support absent et ne pas créer de copie persistante hôte de secours.

Une reprise peut proposer de nouvelles opérations explicites après état établi et gardes fraîches ; elle ne réinitialise pas le compteur de tentative d’un contrôle interdisant une répétition.

## 22. N10 — Bilan, gel et validation de fin

```text
FUNCTION PreviewPhaseClosure(ctx, state, ports):
  REQUIRE AuthorizedReadAccess(ctx)
  IF AnyRunningStopPendingUnknownOrIncompatibleOperation(state):
    RETURN CLOSURE_NOT_READY
  IF AnyUnresolvedStorageOrIntegrityProblem(state):
    RETURN RECOVERY_REQUIRED
  snapshot = BuildVersionBoundClosureCandidate(state)
  RETURN REVIEW_BILAN_WITH_LIMITATIONS(snapshot)
END FUNCTION

FUNCTION ConfirmPhaseClosure(ctx, state, reviewed_snapshot, click, ports):
  REQUIRE ValidUnlockedAuditorWithCurrentDelegation(ctx)
  REQUIRE click == END_NETWORK_PHASE_AND_PREPARE_INTERMEDIATE_REPORT
  REQUIRE NoRunningStopPendingUnknownOperation()
  REQUIRE ExactSnapshotStillMatchesAuthoritativeState(reviewed_snapshot)
  REQUIRE SnapshotIntegrityAndNecessaryEventTimesEstablished()
  payload = ClosureWithFrozenSnapshotAndExplicitOpenItems(reviewed_snapshot)
  closed = CommitNetworkMutation(ctx, state, CONFIRM_PHASE_END,
                                payload, AUDITOR, ports)
  IF closed NOT VERIFIED_EFFECT: RETURN closed
  RETURN ResumeArtifactsAfterClosure(ctx, closed.state, ports)
END FUNCTION
```

La confirmation ne prétend ni que tous les actifs sont identifiés ni que tous les contrôles ont conclu. Réserve métier documentée peut rester ouverte ; état d’intégrité/stockage/exécution non maîtrisé empêche une fin confirmée. Pas nouveau code auditeur systématique si session valide, mais contrôle effectif des droits.

## 23. Couverture et rapport intermédiaire

```text
FUNCTION ResumeArtifactsAfterClosure(ctx, state, ports):
  REQUIRE state.closure_status == CONFIRMED
  REQUIRE FrozenSnapshotIntegrityVerified(state.closure_ref)
  IF state.pending_writes OR state.unresolved_execution_refs:
    RETURN RECOVERY_REQUIRED
  IF state.coverage_status != READY:
    profile = ports.policy.ApprovedPhase1CoverageProfile()
    IF profile IS UNRESOLVED: RETURN COVERAGE_PROFILE_REQUIRED
    coverage = ports.coverage.ComputeFromFrozenSnapshot(state.closure_ref, profile)
    REQUIRE CountsHaveNamedUnitsAndExplicitNumeratorDenominatorExclusions(coverage)
    REQUIRE UnknownDenominatorDoesNotBecome100Percent(coverage)
    saved = CommitNetworkMutation(ctx, state, STORE_COVERAGE,
                                  coverage, SYSTEM_UNDER_AUTHORIZED_CONTEXT, ports)
    IF saved NOT VERIFIED_EFFECT: RETURN saved
    state = saved.state
  IF state.report_status != VERIFIED_STORED:
    report = ports.report.BuildIntermediateReportOnly(
       frozen_snapshot = state.closure_ref,
       coverage_ref = state.coverage_ref,
       distinguish = [IDENTIFIED, PARTIAL, UNKNOWN, NOT_PERFORMED],
       no_external_export = TRUE)
    REQUIRE MandatoryIntermediateSectionsPresentAndFactsTraceable(report)
    stored = ports.report.WriteVerifyAndPublishInternalArtifactWithGuards(report)
    IF stored NOT VERIFIED_EFFECT: RETURN REPORT_RETRY_OR_RECOVERY(stored)
    state = stored.verified_state
  RETURN INTERMEDIATE_REPORT_AVAILABLE(state)
END FUNCTION
```

La relecture du bilan est prévalidation ; l’état officiel de couverture et le rapport sont produits après la confirmation selon l’ordre du parcours. La couverture présente séparément observation, identification, opérations et réserves. Le profil doit préciser ses unités/bases et la gestion des amendements sans réécrire l’historique. Aucun seuil de rapport final (notamment 70%) n’est transféré en seuil de fermeture de phase1.

Le présent document n’affirme pas que toute politique de couverture du projet est absente : le raccordement exact du profil applicable au rapport intermédiaire et de ses paramètres doit être vérifié dans l’implémentation. Si les règles numériques précises ne sont pas instanciées, le produit peut afficher un bilan factuel de comptages nommés mais ne prétend pas avoir calculé une couverture normative validée. Le rapport officiel reste en attente du contrat requis. La preuve d’une politique existante devra être raccordée explicitement, sans en réinventer le dénominateur.

Sections rapport : mission et caractère intermédiaire ; contexte/périmètre/exclusions/versions ; méthodes/exécutions ; cartographie/noms et méthodes de rattachement ; écarts ; opérations et non-réalisations ; constats/preuves/règles ; couverture et limites ; points ouverts ; référence de validation de phase. Pas de validation finale dirigeant, de sceau ou export imposés silencieusement par ce document.

Génération, écriture et publication interne sont des états séparés. Si le fichier est écrit mais le reçu incertain, réconcilier avant de recréer. Une panne de rendu reprend depuis snapshot confirmé, sans scans ni double validation. Modification du snapshot après fin = réouverture/version contrôlée requise, pas altération du rapport existant.

## 24. Phase bloquée et sortie vers les postes

```text
FUNCTION ResolveBlockedNetworkPhase(ctx, state, blocked_reason, decision, ports):
  REQUIRE VerifiedBlockingReason(blocked_reason)
  IF decision == RETRY_AFTER_RESOLUTION:
    RETURN FreshContextAndScopeReviewWithoutBypass()
  IF decision == PAUSE:
    RETURN PauseSafelyWithNoFalseSavePromise()
  IF decision == HOST_ONLY:
    REQUIRE ports.policy.HostOnlyPathExplicitlyAllowed(ctx, state)
    record = BuildBlockedPhaseRecordWithRealEvidenceAndCoverageReserves()
    stored = CommitNetworkMutation(ctx, state, RECORD_BLOCKED_NETWORK_PHASE,
                                   record, AUDITOR, ports)
    IF stored NOT VERIFIED_EFFECT: RETURN stored
    RETURN PrepareAuthorizedHostRouteWithBlockedPhaseRecord(stored.state)
  RETURN PENDING_DECISION
END FUNCTION

FUNCTION RequestHostPreparation(ctx, state, click, ports):
  REQUIRE click == PREPARE_HOST_AUDIT
  REQUIRE ValidAuditorAndMissionContext(ctx)
  REQUIRE NoIncompatibleRunningOrUnknownOperation(state)
  IF state.status == BLOCKED:
    REQUIRE VerifiedBlockedPhaseRecordAndApprovedHostOnlyPath(state)
  ELSE:
    REQUIRE state.closure_status == CONFIRMED
    REQUIRE state.coverage_status == READY
    REQUIRE state.report_status == VERIFIED_STORED
  RETURN CommitNetworkMutation(ctx, state, ROUTE_TO_HOST_PREPARATION,
      {current_data_refs, target = HOST_PREPARATION, host_audit_started = FALSE},
      AUDITOR, ports)
END FUNCTION
```

La référence permet la phaseposte si la phase réseau est bloquée avec réserves. La branche HOST_ONLY enregistre les faits et limites ; la forme du document de blocage à publier reste un contrat distinct à préciser. Elle ne marque jamais découverte réussie ni rapport réseau nominal généré. La phaseposte applique sa propre identification locale, session/délégation et autorisations. Un code n’est pas redemandé sans nécessité si son contexte reste valide.

La pause après bilan/rapport conserve une route confirmée et un point de reprise. « Vous pouvez retirer la clé » exige fermeture/quiescence/écritures effectivement confirmées par l’implémentation ; pas simple texte de navigation.

## 25. Paramètres ouverts et conditions de faisabilité

| Réf. | Contrat à instancier | Conséquence sans résolution |
|---|---|---|
| O01 | Admission réseau preuves privé/organisation/public/partagé/ambigu, multi-interface/VPN | Pas de scan si autorité non établie |
| O02 | Bornes exactes par protocole/opération et globales, tailles, parsing, redirections | Unité concernée inexécutable |
| O03 | Sémantique exclusions/broadcast et données incidentes | Réduire/refuser méthode si garantie requise impossible |
| O04 | Confirmation exacte et autorité habilitée R02, registre anti-répétition | Aucun essai R02 sans preuve |
| O05 | Preuve R06, source R12, temps R13, référentiels R21 et couple R22 | Résultat inconnu ou contrôle non réalisé, pas méthode inventée |
| O06 | Identifiants matériels admissibles, normalisation/comparabilité/fraîcheur et série→observation | Revue humaine, pas auto-rattachement approximatif |
| O07 | Outil identification par OS, transfert des preuves, mouvement éventuel de A et reprise | Confirmation physique dépendante, pas agent installé supposé |
| O08 | Paramètres noms : taille, caractères, normalisation, unicité transactionnelle | Fonction nommage de production pas achevée malgré principe validé |
| O09 | Couverture officielle phase1, dénominateurs et amendements ; document blocage | Pas de pourcentage inventé ni faux rapport officiel |
| O10 | Journal/stockage/quiescence/reprise/anti-rejeu/temps matériel | Q012/Q019 et risques réels non qualifiés |
| O11 | Adaptateurs disponibles et qualifiés OS/build/matériel | Catalogue spécifié ne suffit pas à activer exécution |
| O12 | Correspondance avec états globaux/orchestrateur, remise phase5→6→7 | Pas de saut inconditionnel au scan ou à l’auditposte |

Une dépendance ouverte n’est pas une fonctionnalité retirée : elle est un travail explicite de réalisation/qualification. Les doublures TEST peuvent permettre d’étudier l’UX et l’orchestration sans déclarer les garanties satisfaites en production.

## 26. Recette d’intégration à réaliser

Tous les cas ci-dessous sont NON EXÉCUTÉS sur produit réel.

| ID | Scénario | Attendu |
|---|---|---|
| IT01 | Entrée directe ou autre poste | Session réutilisée seulement si valide, sinon auth appropriée |
| IT02 | Session verrouillée | Code auditeur ne contourne pas verrou dirigeant |
| IT03 | Pédagogie/formulaire parc | Aucun paquet réseau et provenance déclarative conservée |
| IT04 | Parc inconnu/estimé/groupe | Pas zéro inventé ni PC fictifs |
| IT05 | Plusieurs interfaces/VPN | Pas de sélection arbitraire |
| IT06 | IP privée sans preuve organisation | Pas de verrou autorisé |
| IT07 | Public/partagé/ambigu | Refus sans bouton ignorer |
| IT08 | Journal préalable inconnu | Pas de scan |
| IT09 | Changement contexte après aperçu | Plan/accord réévalués |
| IT10 | Exclusion et broadcast incompatible | Réduction/refus selon contrat, pas promesse impossible |
| IT11 | NET07 | Aucune requête active sur trace réseau |
| IT12 | Double clic découverte | Une réservation et pas deux runs |
| IT13 | Bornes absentes | Pas unité lancée |
| IT14 | Non-réponse ICMP | Pas absence d’hôte prouvée |
| IT15 | Fiche tri/filtre | Aucun appel exécuteur |
| IT16 | Annonce service | Pas accessible testé par défaut |
| IT17 | Type OUI/probable | Pas identité physique certaine |
| IT18 | Deux identifiants et candidat unique | Auto-rattachement avec preuves/méthode |
| IT19 | Identifiant manquant/divergent/collision | Revue humaine |
| IT20 | MAC virtuelle/inactive | Pas substituée à MAC pertinente |
| IT21 | Série sans lien observation | Reste à identifier |
| IT22 | Nom affichage créé | Aucune modification hostname OS |
| IT23 | Deux noms concurrents égaux | Unicité au commit, conflit explicite |
| IT24 | Nom modifié | Même asset_id, historique et constats conservés |
| IT25 | Non-observé déclaré | Pas suppression ou absence prouvée |
| IT26 | Inattendu/exclu | Aucune nouvelle permission automatique |
| IT27 | Amendement sousréseau | Journal sensible et anciennes gardes invalidées |
| IT28 | Contrôles R01–R24 | Chaque précondition et limite vérifiée par adaptateur |
| IT29 | R02 identification/accord manquant | Zéro essai |
| IT30 | R02 résultat perdu après émission | Pas répétition automatique |
| IT31 | R06 réponse non concluante | Pas session anonyme supposée |
| IT32 | R12 preuve insuffisante | Pas compte testé ni verdict ferme |
| IT33 | R13 heure inexploitable | Conclusion calendrier inconnue, autres faits séparés |
| IT34 | R14 absence SSDP | unknown, pas not_exposed |
| IT35 | R15 redirection hors plan | Pas de nouvelle cible implicite |
| IT36 | R17 version ambiguë/base locale | Pas CVE approximative ni Internet |
| IT37 | R18/R19 déjà établis | Pas collecte/lien dupliqués |
| IT38 | R20 demandé comme écoute | Opération active distincte ou refus |
| IT39 | R21 sans référentiel | Pas serveur rogue inventé |
| IT40 | R22 cible non autorisée | Pas sonde |
| IT41 | R24 un seul AP | Pas généralisation à tout WiFi |
| IT42 | Expiration/inactivité | Pas nouvelle unité, collecte engagée bornée seulement |
| IT43 | Révocation/changement réseau | Nouvelles sollicitations bloquées, état conservé |
| IT44 | Retrait A/perte journal | Pas faux reçu ni copie normale hôte |
| IT45 | Preuve corrompue/hors périmètre | Pas constat ferme basé dessus |
| IT46 | Demande Alfred corriger/scanner | Pas commande libre ni remédiation distante |
| IT47 | Run fini qualité inconnue | Pas conformité affichée |
| IT48 | Fermeture avec worker STOP_PENDING | Refus du gel |
| IT49 | Validation puis panne couverture | Reprise artefact, pas scans |
| IT50 | Rapport écrit reçu perdu | Réconciliation, pas doublon automatique |
| IT51 | Couverture dénominateur inconnu | Pas100% ni seuil final appliqué |
| IT52 | Phase bloquée voieposte | Réserves et route propres, pas succès réseau |
| IT53 | Finphase nominale | Rapport intermédiaire, pas export/finalisation globale |
| IT54 | Reprise après phaseposte engagée | Pas retour au début ni remise à zéro |
| IT55 | Pause puis retraitA | Retrait autorisé seulement après conditions réelles établies |
| IT56 | TEST simulation | Aucun trafic réel ni qualification revendiquée |

## 27. Vérifications sur modèle réduit (rapport calculé après rédaction)

Les tests Python concernent un modèle indépendant et synthétique des gardes, rattachements, noms et transitions de fin. Ils n’exécutent aucun adaptateur et ne compilent pas ce pseudocode. Aucune observation de réseau, clé, OS ou stockage réel n’est une donnée de test.

### 27.1 Résultats calculés

- Contrôles ciblés : 49/49 réussis.
- Combinaisons de 13 gardes de lancement : 8 192, aucune divergence avec l’oracle booléen.
- Transitions d’artefacts explorées : 1 152, violations des invariants testés : 0.

| Vérification ciblée | Résultat |
|---|---|
| Garde nominale complète autorise proposition de lancement | PASS |
| Garde défaillante access interdit lancement | PASS |
| Garde défaillante key interdit lancement | PASS |
| Garde défaillante integrity interdit lancement | PASS |
| Garde défaillante private interdit lancement | PASS |
| Garde défaillante authorized interdit lancement | PASS |
| Garde défaillante unambiguous interdit lancement | PASS |
| Garde défaillante scope_current interdit lancement | PASS |
| Garde défaillante context_current interdit lancement | PASS |
| Garde défaillante journal_confirmed interdit lancement | PASS |
| Garde défaillante approval_current interdit lancement | PASS |
| Garde défaillante budgets interdit lancement | PASS |
| Garde défaillante capability interdit lancement | PASS |
| Garde défaillante unknown interdit lancement | PASS |
| Identifiants concordants candidat unique | PASS |
| Nom absent | PASS |
| Matériel absent | PASS |
| Aucun candidat | PASS |
| Deux candidats | PASS |
| Contradiction interdit auto-rattachement | PASS |
| Sources non comparables interdisent auto-rattachement | PASS |
| Renommage libellé conserve identifiant et nombre actifs | PASS |
| Doublon autre actif refusé selon politique fixture | PASS |
| Même nom même actif idempotent | PASS |
| Libellé vide refusé | PASS |
| R14 sans annonce reste inconnu | PASS |
| R14 annonce permet seul constat prévu | PASS |
| R17 version inconnue ne produit pas correspondance | PASS |
| R17 correspondance exacte locale | PASS |
| R21 référentiel absent reste inconnu | PASS |
| R13 temps inexploitable empêche expiration certaine | PASS |
| R06 demande mot de passe ne prouve pas accès anonyme | PASS |
| Qualité partielle ne produit pas verdict ferme dans modèle | PASS |
| Gel refusé si running | PASS |
| Gel refusé si stop_pending | PASS |
| Gel refusé si unknown | PASS |
| Gel refusé si intégrité non établie | PASS |
| Gel refusé sur version obsolète | PASS |
| Validation confirmée avant couverture/rapport | PASS |
| Double validation conserve état | PASS |
| Rapport avant couverture refusé | PASS |
| Couverture sans profil refuse pourcentage inventé | PASS |
| Chaîne gel couverture rapport route réussie | PASS |
| Chaîne artefacts ne lance pas de nouveau scan | PASS |
| Rapport inconnu nécessite récupération sans scan | PASS |
| Route après écritures inconnues refusée | PASS |
| Fin exécution seule ne route pas aux postes | PASS |
| Toutes combinaisons de gardes comparées à oracle simple | PASS |
| Invariants espace fini des artefacts | PASS |

### 27.2 Limites de ces résultats

Les règles de noms du test (trim/casefold) sont une fixture de comparaison, NON une normalisation approuvée pour production. L’algorithme matériel d’identification, les paquets de protocoles, le matériel A, l’horloge, les clés, le rendu UI, les workers et la persistance réelle n’ont pas été testés. Les données synthétiques ne contiennent aucun identifiant réel de machine.

Le modèle de résultat utilise volontairement des conclusions conservatoires ; il ne remplace pas la totalité du moteur de règles. Le test d’artefacts inclut des états volontairement incohérents pour vérifier les refus ; le nombre de combinaisons n’est ni une couverture exhaustive des comportements du produit ni un nombre d’essais réseau.

Contrôles de structure : dix catalogues N01..N10 ; 24 lignes R01..R24 uniques ; blocs Markdown fermés ; fonctions de nommage, incident, clôture et voie dégradée présentes ; paramètres ouverts explicites. Pas de compilation de pseudocode, de test navigateur ou de revue indépendante revendiqués. Les 56 scénarios d’intégration du chapitre 26 restent NON EXÉCUTÉS.

Corrections explicitées pendant vérification : autorité limitée de finalisation d’une collecte après perte du droit de lancement ; superviseur asynchrone requis pour recevoir les incidents ; pas d’équivalence entre intention journalisée et émission réseau ; couverture officielle rattachée à un profil plutôt qu’un seuil inventé ; auto-rattachement distinct de la classification ; noms de PC jamais utilisés comme clés d’autorisation.

## 28. Conclusion et statut de livraison

L’étape 6 est consolidée sur l’ensemble de son parcours fonctionnel, avec catalogue, frontières d’autorité, pseudocode des séquences, cas d’incident, clôture et rapport. La décision de nommage validée est intégrée sans prétendre que ses paramètres techniques sont tous fixés.

La vérification documentaire et le modèle réduit soutiennent une base de faisabilité ; ils ne qualifient pas une implémentation de production. L’ingénieur peut réaliser un prototype avec doublures TEST explicites puis instancier et tester les ports. Les points ouverts du chapitre 25, la recette réseau/OS/matériel et les garanties de stockage restent nécessaires avant activation réelle des capacités.
