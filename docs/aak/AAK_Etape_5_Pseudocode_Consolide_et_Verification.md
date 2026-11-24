# Alliance Audit Key — Étape 5 : déclarations du dirigeant et entrée de l’auditeur
## Document unique de pseudocode consolidé et vérification

Version 0.1 — 30 octobre 2026
Statut : base fonctionnelle pour faisabilité, non gelée ; vérification documentaire et sur modèle réduit, aucune qualification produit revendiquée.

## 1. Objet et frontière

Ce document réunit les sept séquences développées dans la conversation, leur catalogue de contenus, la machine d’orchestration, les mutations contrôlées, les branches d’échec et reprise, le raccordement 4 → 5 → 6, les points ouverts et la vérification. Il ne lance aucun scan et ne réalise pas les contrôles de la phase réseau. Aucun fichier de référence du projet n’a été modifié.

Sources : `Audit/parcours-utilisateur-v3.md` pour l’ordre et les responsabilités ; `Audit/reference-generale-v1-edition-travail.md`, chapitre 11, pour les règles d’accès acquises ; les anciennes fonctions globales de déclaration servent de raccordements à remplacer/compléter, et non de preuves d’implémentation. [file:92][file:94][file:96]

Autorité : une proposition de formulaire ou d’algorithme dans cette consolidation ne devient pas une décision de sécurité anciennement validée. Les structures, noms de ports, statuts et règles conservatoires de changement introduits ici sont des traductions techniques proposées, identifiées comme telles. Les choix de paramètres encore ouverts empêchent d’annoncer une réalisation de production complète.

## 2. Règles acquises et propositions non acquises

| Élément | Statut | Conséquence |
|---|---|---|
| Ordre entreprise → auditeur → périmètre → code dirigeant → information → code auditeur → entrée auditeur | Parcours de référence | Pas de réordonnancement silencieux |
| Risque perçu avant restitution technique | Acquis | Aucune note technique présentée à cette étape |
| Une personne peut être dirigeant et auditeur | Acquis | Deux rôles distincts, pas de droit de collecte par le seul rôle dirigeant |
| Un auditeur actif par mission | Acquis | Pas de seconde délégation simultanée créée |
| Équipements personnels exclus par défaut | Acquis | Inclusion seulement par décision explicite selon contrat à compléter |
| Trois échecs consécutifs bloquent le code concerné ; compteurs persistants | Acquis | Redémarrer ne remet pas le compteur à zéro |
| Authentification réussie : compteur d’échecs remis à zéro | Référence d’authentification | Mutation persistée avant succès annoncé |
| Code auditeur 72 heures ; renouvellement dirigeant, ancien invalidé | Acquis | Pas d’extension au déverrouillage ni à la connexion |
| 10 minutes d’inactivité, verrou, code dirigeant pour déverrouiller | Acquis avec raccordement pré-code incomplet | Avant premier code, reprise de bootstrap spécifique encore à définir |
| Aucune génération de code par Alfred ; aucun secret en clair dans les journaux | Acquis | UI dédiée et contrôleur indépendant |
| Reset dirigeant par autorisation signée et contrôle opérateur hors application | Référence d’authentification | Pas de reset direct par simple Envelope ID ; pas de déchiffrement contourné |
| Échelle Faible/Modéré/Élevé/Très élevé/Ne sait pas | Proposition UX | Paramètre à valider, pas une échelle normative acquise |
| Prénom/nom/fonction auditeur, site/description/groupes | Proposition de schéma | Types et champs obligatoires à valider |
| Début des 72 heures à génération confirmée | Proposition NON arbitrée | Politique obligatoire explicite avant génération réelle |
| Remise/révélation/réaffichage code auditeur | Ouvert | Pas d’emprunt automatique des règles de secrets d’export |
| Confirmation entrée liée exactement à la version de périmètre présentée | Proposition de raccordement | Évite extension implicite lors d’une modification |

Les règles d’accès ci-dessus proviennent de la référence générale. La vérification de la signature d’un jeton de réinitialisation ne remplace pas les facteurs de déchiffrement. [file:94]

## 3. Résultat de la vérification des enchaînements avant rédaction

Le chemin nominal respecte le parcours et n’a pas été réordonné. Les corrections suivantes sont intégrées :

1. Avant code dirigeant : ni code inexistant exigé, ni autorité personnelle inventée ; toutes les écritures D01–D04 dépendent d’un contrat bootstrap explicite.
2. Avant premier code, inactivité : arrêt sûr et reprise via contexte revalidé ; le mécanisme exact reste ouvert et ne sert pas de voie de déverrouillage après création du code.
3. Accès créés ≠ déclarations terminées ≠ session ouverte ≠ scan permis.
4. D05 négatif/incertain : information non confirmée ; génération D06 impossible.
5. D06 : création, état de remise et première utilisation sont séparés. La réception n’est pas déduite d’un clic de remise.
6. D07 : authentification puis confirmation explicite de l’entrée ; aucune nouvelle durée de code à la connexion.
7. Retour de consultation : aucun effet métier. Retour pour modification : plan d’impacts avant écriture, contrôle d’autorité, historique conservé.
8. Le périmètre reste déclaratif à l’étape 5 ; le verrou réseau technique relève de l’entrée de phase réseau avant scan.
9. Écritures, compteurs, révocations et handoff : résultats CONFIRMED/NO_EFFECT/UNKNOWN distincts ; aucun rejeu automatique après incertitude.
10. Aucun test d’intégration ou de résistance physique aux pannes n’est déduit de cette consolidation.

## 4. Graphe et règles de navigation

```text
Fin d’étape 4 confirmée, cible autorisée DECLARATIONS
  → D01 Entreprise / risque perçu
  → D02 Désignation auditeur (SELF ou OTHER)
  → D03 Périmètre déclaré validé
  → D04 Première création code dirigeant (ou branche code déjà existant)
  → D05 Déclaration d’information confirmée avec code dirigeant
  → D06 Génération puis traitement de la remise du code auditeur
  → D07 Authentification auditeur, récapitulatif et confirmation d’entrée
  → Sortie déclarative confirmée, routage vers préparation phase réseau
```

La consultation d’une fiche antérieure n’annule rien. Le bouton « modifier » ouvre un brouillon, pas une écriture. Un saut par l’interface n’autorise pas une mutation dont les préconditions manquent. Le premier point incomplet sert de suggestion de reprise ; les actions réelles réévaluent toujours leurs propres préconditions.

Une reprise ne rejoue ni création de code, ni déclaration positive, ni événement d’entrée. Après une phase technique engagée, les modifications nécessitent un workflow dédié, pas une réouverture automatique de toute l’étape 5.

## 5. Modèle logique proposé

```text
Stage5Context:
    audit_id, organisation_ref, entry_context_ref, access_revision
    activation_ref, stage4_completion_ref
    declared_actor_context_ref  // pas une preuve d’identité civile
    environment: PRODUCTION | TEST

Stage5Snapshot:
    audit_id, revision, integrity_status
    company: ABSENT | VERIFIED(version, activity, perceived_risk, schema_version)
    auditor_designation: ABSENT | VERIFIED(version, SELF|OTHER, person_ref)
    scope: ABSENT | VERIFIED(version, inclusions, exclusions,
                            byod_decisions, unresolved_technical_points)
    director_credential: ABSENT_VERIFIED | PRESENT_VERIFIED | BLOCKED | UNKNOWN
    information_confirmation: NONE | PENDING | CONFIRMED(scope_version,
                                  declaration_version, auth_ref, time_ref)
    auditor_credential: NONE | ACTIVE | EXPIRED | BLOCKED | REVOKED | UNKNOWN
    delegation_ref, designation_version_bound
    information_ref_bound, credential_epoch
    handover: NOT_HANDLED | DECLARED_DELIVERED | SELF_ACCESS_PREPARED
    auditor_entry: NONE | CONFIRMED(scope_version, designation_version,
                         delegation_epoch, auth_ref, statement_version)
    completion: NONE | CONFIRMED(route_ref)
    pending_write: NONE | UNKNOWN(operation_ref)

CredentialVerifierRecord:
    credential_id, audit_id, role, actor_ref, protected_verifier_ref
    credential_epoch, consecutive_failures, blocked, revoked
    valid_from_ref_optional, expires_at_ref_optional, time_policy_ref
    // Pas de secret brut dans cet objet, les snapshots ou les journaux.

TransientUI:
    screen, review_return_anchor, selected_draft
    displayed_revision_refs, statement_version
    secret_handles  // hors conversation et hors sauvegarde de l’UI

MutationPlan:
    audit_id, operation_id, expected_snapshot_revision
    actor_or_bootstrap_authority_ref
    exact_public_payload, dependency_versions, approved_effects
    operation_reference, environment

WriteOutcome:
    CONFIRMED(new_verified_revision, receipt_ref)
    | ALREADY_CONFIRMED(existing_effect_refs)
    | NO_EFFECT(reason)
    | UNKNOWN(operation_ref)
    | CONFLICT(authoritative_revision_optional)

EntryOutcome:
    DECLARATIONS_COMPLETED_NEXT_NETWORK_PREPARATION
    | PENDING_INPUT | PAUSED | BLOCKED | RECOVERY_REQUIRED
```

Tous les champs VERIFIED exigent une lecture protégée intègre et une cohérence audit/références ; un fichier manquant n’est pas une absence vérifiée. Les versions sont des propositions de réalisation, pas un schéma de stockage gelé. Un état inconnu ne satisfait jamais une précondition.

## 6. Dépendances : contrats requis, pas implémentations supposées

| Port | Obligation | Si absent/inconnu |
|---|---|---|
| ENTRY | Valider activation, fin étape 4 et route autorisée ; contrôler A et intégrité | Bloquer accès mission |
| BOOTSTRAP | Autorité limitée pour D01–D04 avant création du code ; contexte mission exact ; reprise pré-code et déchiffrement séparés | Pas d’écriture initiale en production ; doublure TEST possible |
| AUTH | Vérificateurs protégés, comptage persistant, blocage, rôle, session, déverrouillage, état code existant | Pas d’accès implicitement accepté |
| POLICY | Schémas formulaires, robustesse codes, génération, temps72h, BYOD, remise, effets des changements | Retour POLICY_UNRESOLVED pour action concernée |
| TIME | Instant, source, confiance ; échéances vérifiables sans prolongation sur recul d’horloge | Pas d’acceptation d’un code dont l’expiration ne peut être établie |
| STORE | Lecture protégée, écriture conditionnelle cohérente, idempotence, références et reçus vérifiables | Pas de succès ni de nouvelle écriture après UNKNOWN |
| RECOVERY | Réconcilier opération et version ; ne pas rejouer automatiquement les secrets ou confirmations | Maintenir RECOVERY_REQUIRED |
| SECRET_UI | Saisie protégée, génération/affichage/remise selon politique ; handles hors Alfred | Pas de code actif prétendument remis par défaut |
| ALFRED | Explications locales approuvées, sans shell, sans secrets, sans mutation directe | Contenu statique approuvé si possible |
| ROUTER | Route métier confirmée sans scan et sans régression au redémarrage | Pas de transition annoncée |

Les ports réévaluent et synchronisent les gardes au moment de l’effet : une vérification préalable seule n’empêche pas révocation ou retrait de clé entre contrôle et écriture. L’implémentation technique de cette synchronisation demeure ouverte. Q-012 et Q-019 ne sont pas résolus par ces noms de fonctions.

## 7. Invariants

I01. Aucune découverte active, collecte poste, correction, export ou requête distante depuis cette étape.
I02. Aucun secret dans Alfred, les déclarations, le magasin des faits ou les journaux.
I03. Donnée manquante ≠ conforme ; code absent inconnu ≠ première création autorisée.
I04. Au plus un auditeur actif et un code auditeur courant pour sa délégation ; ancien code invalidé au renouvellement confirmé.
I05. La durée 72h n’est pas une durée de session ni une validité redémarrée à chaque authentification.
I06. Validation initiale du périmètre avant code = acte déclaratif rattaché au bootstrap autorisé, pas signature par code prétendument effectuée.
I07. L’information est une déclaration du dirigeant, pas une preuve automatique de remise ou de consentement individuel généralisé.
I08. Exclusion explicite ne devient pas inclusion par détection ; BYOD exclu par défaut.
I09. Le risque perçu est antérieur aux restitutions techniques et ne pilote pas un verdict implicite.
I10. Inactivité/verrouillage ne se contournent pas par une autre entrée ; déverrouillage et validité de délégation indépendants.
I11. Relecture sans modification = aucun effet ; toute mutation déterminante lie ses confirmations à des versions exactes.
I12. Historique et reçus conservés ; invalidation d’efficacité n’efface pas les actes passés.
I13. UNKNOWN/CONFLICT interdit les mutations suivantes jusqu’à réconciliation.
I14. Fin déclarations ne donne jamais network_scope_valid ou scan_allowed.
I15. TEST isolé avec politiques/horloge/auth simulés marqués ; aucun succès de test promu preuve réelle.

## 8. Catalogue des sept séquences

Les objets suivants sont des contenus d’interface, pas des instructions exécutables. Les formulations et champs proposés restent soumis aux politiques indiquées ; les secrets sont collectés par SECRET_UI, jamais par un champ conversationnel générique.

### D01 — Présenter l’entreprise

```json
{
  "introduction": "Nous passons aux déclarations réelles de la mission. Présentez votre entreprise et votre perception du risque avant toute restitution technique. Aucun scan n’est lancé.",
  "champs": [
    {
      "id": "organisation",
      "regle": "Identité préparée affichée ; signaler une incohérence ne remplace pas l’identité contractuelle."
    },
    {
      "id": "activite",
      "regle": "Description de l’activité principale ; ne déduit ni autorisation ni exigences automatiques."
    },
    {
      "id": "risque_percu",
      "regle": "Réponse explicite avant restitution technique ; échelle soumise à politique validée."
    },
    {
      "id": "motif_facultatif",
      "regle": "Précision facultative ; aucune note automatique."
    }
  ],
  "echelle_proposee_non_acquise": [
    "Faible",
    "Modéré",
    "Élevé",
    "Très élevé",
    "Je ne sais pas l’évaluer"
  ],
  "relecture": "Organisation, activité, risque perçu et précision facultative. Une perception n’est pas un verdict technique.",
  "actions": [
    "Corriger mes réponses",
    "Enregistrer et passer au choix de l’auditeur"
  ],
  "erreurs": [
    "Organisation incohérente : résolution explicite, pas rattachement libre.",
    "Valeur absente : préciser ; Je ne sais pas ne devient jamais risque faible.",
    "Écriture incertaine : ne pas annoncer Informations enregistrées."
  ]
}
```

### D02 — Désigner l’auditeur

```json
{
  "introduction": "Qui réalisera l’audit ? Vous-même ou une autre personne. Les accès et le périmètre seront traités séparément.",
  "options": [
    "Je réalise moi-même l’audit",
    "Je désigne une autre personne"
  ],
  "donnees_proposees": {
    "SELF": "Référence de la personne établie si disponible ; sinon contrat d’identité à compléter. Pas d’identité personnelle déduite du nom de l’entreprise.",
    "OTHER": "Prénom, nom, fonction/relation à l’entreprise : champs proposés, schéma à valider."
  },
  "relecture": "Auditeur désigné, mais accès non créé. Une même personne peut exercer les rôles dirigeant et auditeur, qui restent distincts.",
  "actions": [
    "Modifier mon choix",
    "Enregistrer et définir le périmètre"
  ],
  "limites": [
    "Aucun envoi automatique, invitation ou code.",
    "Un seul auditeur actif par mission.",
    "Remplacement après délégation existante : workflow de révocation, pas modification de libellé."
  ]
}
```

### D03 — Définir et valider le périmètre

```json
{
  "introduction": "Précisons où l’auditeur pourra intervenir et ce qui est exclu. Cette déclaration ne lance aucune observation technique.",
  "champs_proposes": [
    "Site/lieu",
    "Description du réseau interne concerné",
    "Équipements ou groupes suffisamment délimités",
    "Observation réseau et contrôles locaux distingués",
    "Exclusions explicites",
    "Décisions particulières sur équipements personnels",
    "Points techniques restant à préciser"
  ],
  "aides": [
    "Pas de CIDR obligatoire inventé pour un utilisateur novice ; information technique inconnue conservée comme telle.",
    "Inventaire technique détaillé et rapprochement du parc se poursuivent dans la phase réseau.",
    "Les équipements personnels sont exclus par défaut ; une éventuelle inclusion relève d’une décision explicite dont les conditions restent à définir."
  ],
  "coherence": [
    "Contradiction inclusion/exclusion : résolution explicite.",
    "Description trop vague : précision avant validation déclarative.",
    "Inconnu ne signifie jamais plage autorisée sans limite.",
    "Réseau public/partagé/ambigu : pas de promesse de scan après simple clic."
  ],
  "relecture": "Organisation, environnement, réseaux, inclusions, exclusions, BYOD et points ouverts. Valider ici retient cette version déclarative, sans verrou technique déjà acquis.",
  "actions": [
    "Modifier le périmètre",
    "Valider ce périmètre et poursuivre"
  ],
  "limites": [
    "Le code dirigeant n’existe pas encore à la première validation.",
    "La preuve du contexte de bootstrap doit être définie séparément ; ne pas appeler cela signature personnelle authentifiée par code."
  ]
}
```

### D04 — Créer le code dirigeant

```json
{
  "introduction": "Créez le code dirigeant dans les champs dédiés, jamais dans la conversation. Il est distinct de la référence DocuSign et du code auditeur.",
  "champs": [
    "Votre code dirigeant",
    "Confirmez votre code dirigeant"
  ],
  "regles": [
    "Politique de format/robustesse/protection requise ; aucun PIN arbitraire.",
    "Saisie masquée, commande afficher/masquer locale selon politique UI.",
    "Mauvaise confirmation de création : erreur de formulaire, pas tentative d’authentification sur code existant.",
    "Aucun code créé ne remplace silencieusement un code existant."
  ],
  "etats": {
    "ABSENT_VERIFIED": "Première création selon bootstrap autorisé.",
    "PRESENT_VERIFIED": "Accès existant, pas de recréation.",
    "BLOCKED": "Procédure de recréation autorisée séparée.",
    "UNKNOWN": "Réconciliation, pas absence supposée."
  },
  "actions": [
    "Enregistrer mon code dirigeant",
    "Revenir au récapitulatif du périmètre"
  ],
  "sortie": "Code créé seulement après confirmation d’enregistrement. Cela ne confirme pas l’information des personnes et n’autorise aucun scan."
}
```

### D05 — Confirmer l’information des personnes

```json
{
  "introduction": "Confirmez que les personnes concernées par le périmètre déclaré ont été correctement informées. Il s’agit d’une déclaration du dirigeant, pas d’une vérification de remise réalisée par le produit.",
  "recapitulatif": [
    "Mission",
    "Organisation",
    "Version exacte du périmètre",
    "Décisions particulières sur équipements personnels"
  ],
  "options": [
    "Oui, je peux le confirmer",
    "Non, l’information reste à compléter",
    "Je dois vérifier avant de confirmer"
  ],
  "texte_confirmation": "Pour la mission [référence] et le périmètre affiché [version], je confirme que les personnes concernées ont été correctement informées de la réalisation de l’audit.",
  "confirmation": "Champ code dirigeant dédié puis Confirmer et enregistrer ma déclaration. Même avec une session déjà ouverte, cette séquence conserve la confirmation par code prévue au parcours.",
  "regles": [
    "Non ou incertain : ne pas ouvrir la génération du code auditeur ; pause ou retour à la préparation.",
    "Pas de liste nominative, preuve de réception, envoi ou attestation générale de conformité juridique ajoutés.",
    "Information préalable distincte d’un consentement individuel généralisé.",
    "Nouvelle version déterminante du périmètre : pas de confirmation silencieusement étendue."
  ],
  "etat_affiche": "Information des personnes : confirmée par le dirigeant.",
  "actions": [
    "Revoir le périmètre",
    "Comprendre ce que je confirme",
    "Confirmer et enregistrer ma déclaration",
    "Préparer le code auditeur"
  ]
}
```

### D06 — Générer et remettre le code auditeur

```json
{
  "introduction": "Préparons l’accès de l’auditeur désigné. Durée de validité : 72 heures. Ce code ne donne pas les pouvoirs du dirigeant et ne lance aucun contrôle.",
  "recapitulatif": [
    "Mission",
    "Auditeur désigné",
    "Version de périmètre",
    "Confirmation de l’information des personnes",
    "État du code et de la délégation existants"
  ],
  "actions": [
    "Générer le code auditeur",
    "Générer un nouveau code et invalider l’ancien",
    "Je confirme avoir remis le code à l’auditeur désigné",
    "Passer à l’entrée de l’auditeur"
  ],
  "regles": [
    "Authentification dirigeant valide requise ; pas de nouvelle saisie systématique ajoutée sans politique.",
    "Renouvellement = ancien code invalidé dans la même transition cohérente.",
    "Durée de 72 heures acquise ; départ à la génération confirmée seulement proposé, pas arbitré.",
    "Pas d’affirmation de code à usage unique.",
    "Code révélé dans une vue dédiée selon politique encore à définir ; jamais dans Alfred.",
    "Pas de canal courriel/SMS automatique ou de connexion Internet ajouté.",
    "Remise déclarée et première utilisation distinctes.",
    "SELF : accès auditeur distinct, pas de remise fictive à une autre personne."
  ],
  "parametres_ouverts": [
    "Format/génération/protection",
    "Point de départ des 72 heures",
    "Source de temps et traitement de l’incertitude",
    "Révélation/réaffichage",
    "Canal de remise"
  ],
  "erreurs": [
    "Résultat inconnu : réconciliation avant nouvelle génération.",
    "Secret perdu sans réaffichage permis : remplacement autorisé, pas lecture en clair improvisée."
  ]
}
```

### D07 — Confirmer l’entrée de l’auditeur

```json
{
  "introduction": "Si une autre personne est désignée, elle poursuit avec son code auditeur. Si vous réalisez vous-même l’audit, vous poursuivez dans ce rôle. Aucun scan n’est lancé.",
  "preauth": [
    "Référence minimale de mission",
    "Organisation seulement si affichage autorisé",
    "Champ Code auditeur"
  ],
  "actions": [
    "Vérifier mon accès",
    "Revenir sans entrer",
    "Signaler un point à clarifier",
    "Confirmer mon entrée dans la mission",
    "Passer à la préparation de l’audit réseau"
  ],
  "controle": [
    "Code correct pour mission et auditeur désigné",
    "Délégation non expirée/non révoquée",
    "Code non bloqué/non remplacé",
    "Validité temporelle établie",
    "Session non verrouillée et contexte A/dossier valide",
    "Déclarations préalables courantes"
  ],
  "postauth": [
    "Récapitulatif du périmètre et des exclusions",
    "Points techniques à confirmer",
    "État et échéance de délégation"
  ],
  "texte_confirmation": "Je confirme entrer dans la mission d’audit [référence], dans le rôle d’auditeur, pour le périmètre présenté [version] et avec ses exclusions.",
  "limites": [
    "Authentification par code ne prouve pas indépendamment l’identité civile.",
    "Annuler après authentification ne crée pas l’événement d’entrée.",
    "Un verrou d’inactivité existant exige le déverrouillage dirigeant ; une saisie auditeur ne le contourne pas.",
    "Une entrée confirmée ne vaut pas réseau techniquement autorisé.",
    "Ne pas demander à nouveau le code à l’étape 6 si la session reste valide et la politique le permet ; recontrôler les gardes."
  ]
}
```

## 9. Contrat commun de mutation

```text
FUNCTION CommitStage5Action(ctx, snapshot, action, payload, auth_or_bootstrap, ports):
    IF snapshot.pending_write != NONE:
        RETURN RECOVERY_REQUIRED
    IF NOT ports.entry.ContextStillAllowed(ctx):
        RETURN BLOCKED
    IF NOT ActionPreconditions(action, snapshot, auth_or_bootstrap, ports.policy):
        RETURN BLOCKED_OR_POLICY_UNRESOLVED
    plan = BuildExactVersionBoundPlan(ctx, snapshot, action, payload,
                                     auth_or_bootstrap)
    // Le plan couvre aussi les invalidations et révocations, pas un second write.
    result = ports.store.CommitIfVersionsAndGuardsStillMatch(plan)
    SWITCH result.status:
        CASE CONFIRMED:
            RETURN VerifiedReloadAndReceipt(result)
        CASE ALREADY_CONFIRMED:
            RETURN VerifiedExistingEffectWithoutReplay(result)
        CASE NO_EFFECT:
            RETURN STAY_WITHOUT_SUCCESS
        CASE UNKNOWN, CONFLICT:
            ports.ui.Show("L’état doit être vérifié avant de poursuivre.")
            RETURN RECOVERY_REQUIRED
        DEFAULT:
            RETURN BLOCKED
    ENDSWITCH
END FUNCTION
```

`ActionPreconditions` est détaillé dans les fonctions D01–D07 ci-dessous et les chapitres 16–18. La lecture de retour exige le même audit et les versions attendues. Si un reçu existe mais que la relecture échoue, classer RECOVERY_REQUIRED, pas réexécuter. La référence d’opération est conservée pour réconcilier ; une nouvelle tentative idempotente avec un contenu différent est un conflit, pas une autorisation d’écrasement.

Les handlers retournent des résultats typés ; aucun `REQUIRE` ne doit provoquer une exception non traitée laissant une UI de succès. Chaque échec de garde produit un refus explicite. Le pseudocode utilise `REQUIRE` comme notation abrégée de cette convention.

## 10. Entrée, route et orchestration événementielle

```text
FUNCTION EnterStage5(entry, ports):
    ctx = ports.entry.VerifyFromStage4OrAuthorizedResume(entry)
    IF ctx NOT VERIFIED:
        RETURN BLOCKED
    snapshot = ports.store.ReadVerifiedStage5(ctx.audit_id)
    IF snapshot.status NOT IN [VERIFIED, VERIFIED_INITIAL_EMPTY]:
        RETURN RECOVERY_REQUIRED
    IF snapshot.pending_write != NONE:
        RETURN ports.recovery.ReconcileWithoutReplay(snapshot.pending_write)
    IF snapshot.completion == CONFIRMED:
        RETURN ports.router.ResolveCurrentAuthorizedRouteWithoutReset(ctx)

    authority = EstablishDeclarationContextWithoutInventedIdentity(ctx, snapshot, ports)
    IF authority NOT VERIFIED:
        RETURN BLOCKED_OR_BOOTSTRAP_CONTRACT_REQUIRED
    view = ViewForFirstIncompleteDependency(snapshot)
    LOOP:
        IF NOT ports.entry.ContextStillAllowed(ctx):
            RETURN StopAndReenter(ctx, ports)
        inactivity = HandleInactivity(ctx, snapshot, authority, ports)
        IF inactivity != CONTINUE:
            RETURN inactivity
        ports.ui.RenderReadOnlySnapshotAndDraft(view, snapshot)
        event = ports.ui.WaitTypedEvent()
        IF event.kind IN [KEY_REMOVED, ACCESS_LOST, CRITICAL_INTEGRITY_LOSS]:
            RETURN StopAndReenter(ctx, ports)
        IF event.kind == PAUSE:
            RETURN SaveNonSecretDraftOnlyIfAllowedElsePauseWithoutPromise()
        IF event.kind == QUESTION:
            ports.alfred.ExplainFromApprovedContentWithoutToolsOrSecrets(event)
            CONTINUE
        IF event.kind == REVIEW:
            view = ReadOnlyAuthorizedReview(event.target, return_anchor = view)
            CONTINUE
        IF event.kind == EDIT:
            view = DraftEditorWithNoImmediateMutation(event.target)
            CONTINUE
        IF NOT EventBelongsToCurrentView(event, view):
            ports.ui.Show("Action non disponible ici.")
            CONTINUE

        result = DispatchStage5Action(event, ctx, snapshot, authority, ports)
        IF result == RECOVERY_REQUIRED:
            RETURN result
        IF result == DECLARATIONS_COMPLETED_NEXT_NETWORK_PREPARATION:
            RETURN result
        IF result IS AUDITOR_ENTRY_CHALLENGE:
            view = AuthorizedEntryRecap(result)
            CONTINUE
        IF result HAS verified_snapshot:
            snapshot = result.verified_snapshot
            authority = RevalidateAuthorityAfterMutation(ctx, snapshot, ports)
            view = ViewForFirstIncompleteDependency(snapshot)
        ELSE:
            ports.ui.ShowExplicitOutcomeWithoutAssumingSuccess(result)
    END LOOP
END FUNCTION
```

Le résultat AUDITOR_ENTRY_CHALLENGE transporte les références de la vue à confirmer, jamais le code, et change l’écran sans rejouer l’authentification. L’action suivante porte ces références exactes. Les opérations de remise et de révélation ont des événements distincts ; afficher un code ne déclare pas sa réception.

Le dispatcher appelle D01_SAVE, D02_SAVE, D03_VALIDATE, D04_CREATE, D05_CONFIRM, D06_CREATE_OR_RENEW/HANDOVER, D07_AUTH/ENTER et HANDOFF. Aucun nom de commande inconnu n’est exécuté. Une préférence de l’étape 4 ne donne aucun droit. Une saisie de code n’est pas transportée par l’événement de dialogue : le handler reçoit un handle de saisie via SECRET_UI.

Si code dirigeant ABSENT_VERIFIED : BOOTSTRAP limité aux déclarations initiales et à la création ; après création, AUTH prend le relais selon contexte revalidé. Si PRESENT/BLOCKED : jamais retour au bootstrap pour contourner code ou verrou. Si UNKNOWN : récupération obligatoire.

## 11. D01 — Entreprise et perception du risque

```text
FUNCTION SaveCompany(ctx, s, draft, authority, ports):
    REQUIRE authority AllowsInitialDeclarationOrDirectorEdit
    schema = ports.policy.RequireApprovedCompanySchema()
    IF schema IS UNRESOLVED:
        RETURN POLICY_UNRESOLVED
    REQUIRE draft Matches schema
    REQUIRE OrganisationMatchesPreparedMission(draft.organisation_ref, ctx)
    REQUIRE draft.activity IS EXPLICIT
    REQUIRE draft.perceived_risk IS EXPLICIT_IN_SCHEMA
    REQUIRE NoTechnicalRestitutionHasPrecededInitialRiskCapture(s)
    REQUIRE UserReviewedExactDraft(draft)
    IF ExistingCompanyWouldChange(s, draft):
        RETURN ApplyReviewedChangePlan(COMPANY, draft, ctx, s, authority, ports)
    RETURN CommitStage5Action(ctx, s, SAVE_COMPANY, draft, authority, ports)
END FUNCTION
```

« Ne sait pas » est une valeur déclarative explicite si le schéma la retient, jamais une absence convertie en faible. Un changement de raison sociale ne remplace pas le rattachement contractuel : route de résolution séparée, sans mutation libre de la mission.

## 12. D02 — Désignation de l’auditeur

```text
FUNCTION SaveAuditorDesignation(ctx, s, draft, authority, ports):
    REQUIRE s.company IS VERIFIED
    REQUIRE authority AllowsInitialDeclarationOrDirectorEdit
    REQUIRE draft.kind IN [SELF, OTHER]
    REQUIRE ports.policy.RequireApprovedDesignationSchema() IS RESOLVED
    REQUIRE draft.person_ref IsEstablishedAsRequiredByIdentityContract
    REQUIRE UserReviewedExactDraft(draft)
    IF DesignationChangesExistingPersonOrRole(s, draft):
        RETURN ApplyReviewedChangePlan(AUDITOR, draft, ctx, s, authority, ports)
    RETURN CommitStage5Action(ctx, s, SAVE_DESIGNATION, draft, authority, ports)
END FUNCTION
```

SELF ne crée pas une seconde personne. Le dossier référence la même personne si elle est établie, mais des permissions distinctes. Une référence nominale n’est pas une preuve indépendante d’identité ou de compétence. Aucun courriel, invitation ou délégation n’est émis à cette action.

## 13. D03 — Validation initiale du périmètre

```text
FUNCTION ValidateDeclaredScope(ctx, s, draft, authority, ports):
    REQUIRE s.company IS VERIFIED AND s.auditor_designation IS VERIFIED
    REQUIRE authority AllowsInitialScopeDeclarationOrDirectorEdit
    schema = ports.policy.RequireApprovedScopeSchema()
    REQUIRE schema IS RESOLVED
    REQUIRE draft Matches schema
    REQUIRE NoUnresolvedInclusionExclusionContradiction(draft)
    REQUIRE BoundariesSufficientForDeclarativeMeaning(draft)
    REQUIRE BYODExcludedUnlessExplicitDecisionMeetsApprovedPolicy(draft)
    REQUIRE UnknownTechnicalDataDoesNotCreateUnlimitedAuthorization(draft)
    REQUIRE NoNetworkCollectorInvokedByThisForm()
    REQUIRE UserReviewedExactDraftAndExclusions(draft)
    IF ExistingScopeWouldChange(s, draft):
        RETURN ApplyReviewedChangePlan(SCOPE, draft, ctx, s, authority, ports)
    payload = VersionedDeclaredScope(draft,
        technical_network_lock = NOT_PERFORMED,
        scan_authorization = NONE,
        bootstrap_or_director_context_ref = authority.ref)
    RETURN CommitStage5Action(ctx, s, VALIDATE_DECLARED_SCOPE,
                             payload, authority, ports)
END FUNCTION
```

La description peut rester accompagnée de points techniques à confirmer ; la suffisance déclarative ne prouve pas un réseau techniquement autorisé. Un environnement public/partagé/ambigu n’est jamais rendu scannable par la validation de ce formulaire. Une exclusion est une barrière, pas un simple commentaire ignoré lors de la construction des cibles.

## 14. D04 — Première création du code dirigeant

```text
FUNCTION CreateDirectorCredential(ctx, s, input_handles, authority, ports):
    REQUIRE s.company AND s.auditor_designation AND s.scope ARE VERIFIED
    REQUIRE s.director_credential == ABSENT_VERIFIED
    REQUIRE authority IsApprovedFirstCreationBootstrapForExactAudit(ctx.audit_id)
    REQUIRE ports.policy.RequireDirectorCredentialPolicy() IS RESOLVED
    TRY:
        comparison = ports.secret_ui.CompareTwoCreationInputs(input_handles)
        IF comparison != MATCH:
            RETURN FORM_ERROR_WITHOUT_AUTH_FAILURE_INCREMENT
        protected = ports.auth.PrepareVerifierFromCreationInput(
            input_handles, ports.policy.director_credential_policy)
        IF protected NOT VERIFIED:
            RETURN NO_CREDENTIAL_CREATED
        // Aucun secret brut dans le plan ; seulement référence de préparation protégée.
        plan = FirstDirectorCredentialPlan(protected.ref,
                  authority.ref, expected_absence = ABSENT_VERIFIED)
        result = CommitStage5Action(ctx, s, CREATE_DIRECTOR,
                                   plan, authority, ports)
        RETURN result
    FINALLY:
        ports.secret_ui.ClearTransientHandlesAsSupported(input_handles)
END FUNCTION
```

Absence protégée et garde de création sont recontrôlées dans la transaction : deux créations concurrentes ne produisent pas deux accès ni un écrasement. Une reprise après succès retrouve le code existant, sans retour au formulaire initial. Un code bloqué utilise le reset autorisé distinct ; la connaissance d’une référence DocuSign n’est pas un mot de passe de secours. [file:94]

## 15. D05 — Information des personnes confirmée avec le code

```text
FUNCTION ConfirmPeopleInformation(ctx, s, choice, statement, code_handle, ports):
    REQUIRE s.scope IS VERIFIED AND s.director_credential == PRESENT_VERIFIED
    IF choice IN [NO, NEED_TO_CHECK]:
        // La non-confirmation ne fabrique aucune déclaration positive.
        RETURN INFORMATION_NOT_CONFIRMED_NO_D06
    REQUIRE choice == YES
    REQUIRE statement.audit_id == ctx.audit_id
    REQUIRE statement.scope_version == s.scope.version
    REQUIRE statement.text_version IsApproved
    actor = ports.auth.AuthenticateDirectorThroughDedicatedInput(code_handle)
    IF actor NOT AUTHENTICATED_DIRECTOR_FOR_THIS_MISSION:
        RETURN DENIED
    REQUIRE ExplicitConfirmationForExactStatement(statement)
    time = ports.time.RequireQualifiedObservationForThisEvent()
    REQUIRE time IS ESTABLISHED_UNDER_POLICY
    payload = DeclarationRecord(statement, actor.auth_ref, time)
    RETURN CommitStage5Action(ctx, s, CONFIRM_INFORMATION,
                             payload, actor, ports)
END FUNCTION
```

L’authentification et le contrôle des versions restent valides au commit, pas seulement à l’affichage. Déclaration enregistrée ≠ produit ayant vérifié chaque remise, consentement ou conformité juridique. Les documents de préparation sont des informations préalables, non un consentement individuel généralisé. [file:92]

Le secret est effacé selon les garanties disponibles par AUTH/SECRET_UI même lors d’un refus. Si une déclaration positive existe et que le dirigeant dit désormais ne plus pouvoir confirmer pour le contexte courant, il faut un acte explicite de retrait/correction et un plan d’impacts ; ne pas laisser la confirmation ancienne efficace tout en affichant « non confirmé ». La règle technique détaillée de retrait est une dépendance ouverte, pas un simple choix UI qui efface un événement historique.

## 16. D06 — Création, renouvellement et remise du code auditeur

```text
FUNCTION GenerateAuditorCredential(ctx, s, request, ports):
    REQUIRE CurrentBaseDeclarationsAreVerified(s)
    REQUIRE CurrentInformationConfirmationMatchesScope(s)
    director = ports.auth.RequireValidDirectorAuthentication(ctx)
    REQUIRE director IS VALID
    policy = ports.policy.RequireAuditorCredentialAndDeliveryPolicy()
    IF policy IS UNRESOLVED:
        RETURN POLICY_UNRESOLVED
    REQUIRE policy.duration == 72 HOURS
    REQUIRE policy.start_event IS EXPLICIT_APPROVED
    REQUIRE policy.reveal_and_handover_rules ARE APPROVED
    REQUIRE request.designation_version == s.auditor_designation.version
    REQUIRE request.scope_version == s.scope.version
    REQUIRE ExplicitGenerateOrReplaceConfirmation(request)
    IF s.auditor_credential EXISTS:
        REQUIRE request.kind == REPLACE_OR_RENEW
        REQUIRE request.explicit_old_code_invalidation == TRUE

    time = ports.time.EstablishValidityWindow(policy)
    IF time NOT ESTABLISHED:
        RETURN BLOCKED_TIME_UNCERTAIN
    prepared = ports.auth.GenerateAuditorSecretAndProtectedVerifier(policy)
    IF prepared NOT VERIFIED:
        RETURN NO_GENERATION
    TRY:
        payload = DelegationPlan(
            designation = s.auditor_designation.ref,
            scope = s.scope.ref,
            information_ref = s.information_confirmation.ref,
            new_verifier_ref = prepared.verifier_ref,
            validity = time.window,
            invalidate_old_credential = request.kind == REPLACE_OR_RENEW,
            invalidate_old_entry = request.kind == REPLACE_OR_RENEW,
            handover_state = NOT_HANDLED)
        result = CommitStage5Action(ctx, s, GENERATE_OR_RENEW_AUDITOR,
                                   payload, director, ports)
        IF result IS VERIFIED_EFFECT:
            ports.secret_ui.OfferRevealUnderPolicy(prepared.secret_handle, result)
        ELSE:
            ports.secret_ui.DoNotRevealUncommittedSecret(prepared.secret_handle)
        RETURN result
    FINALLY:
        ports.secret_ui.ReleaseOrExpireHandleUnderPolicy(prepared.secret_handle)
END FUNCTION

FUNCTION RecordHandover(ctx, s, explicit_event, ports):
    REQUIRE s.auditor_credential IS CURRENT_VERIFIED
    director = ports.auth.RequireValidDirectorAuthentication(ctx)
    REQUIRE director IS VALID
    IF s.auditor_designation.kind == SELF:
        REQUIRE explicit_event == SELF_ACCESS_PREPARED
        status = SELF_ACCESS_PREPARED
    ELSE:
        REQUIRE explicit_event == DECLARE_DELIVERED_TO_DESIGNATED_AUDITOR
        status = DECLARED_DELIVERED
    payload = HandoverDeclaration(status, s.credential_epoch,
                                  s.auditor_designation.version)
    RETURN CommitStage5Action(ctx, s, RECORD_HANDOVER, payload, director, ports)
END FUNCTION
```

Le traitement de la remise est séparé du succès de création. Avant ouverture initiale D07, la politique de parcours retenue ici exige NOT_HANDLED résolu par SELF_ACCESS_PREPARED ou DECLARED_DELIVERED ; c’est une garde de workflow proposée, pas une preuve technique de réception. Si l’auditeur détient déjà un code valide sans déclaration de remise disponible, le traitement de ce cas doit être explicitement arbitré et non contourné par une valeur de statut fabriquée.

Un code créé mais non affiché après panne peut être actif : consulter l’état. S’il n’est pas réaffichable selon la politique, utiliser un renouvellement autorisé, pas une lecture du vérificateur comme secret. Le renouvellement met fin à l’efficacité de l’entrée liée à l’ancien epoch, conserve l’historique et exige une nouvelle authentification appropriée ; pas de nouvelle déclaration d’information si la version du périmètre et sa confirmation n’ont pas changé.

## 17. D07 — Authentification et confirmation d’entrée

```text
FUNCTION AuthenticateAuditorForEntry(ctx, s, code_handle, ports):
    REQUIRE CurrentBaseDeclarationsAreVerified(s)
    REQUIRE CurrentInformationConfirmationMatchesScope(s)
    REQUIRE CurrentDesignationMatchesDelegation(s)
    REQUIRE HandoverHandledAccordingToApprovedWorkflow(s)
    IF ports.auth.SessionIsInactivityLocked(ctx):
        RETURN DIRECTOR_UNLOCK_REQUIRED
    actor = ports.auth.AuthenticateAuditorAndCheckDelegation(
                ctx.audit_id, s.credential_epoch, code_handle)
    IF actor NOT AUTHENTICATED_AUDITOR_WITH_VALID_DELEGATION:
        RETURN DENIED
    RETURN AUDITOR_ENTRY_CHALLENGE(
        actor.auth_ref, ctx.audit_id, s.scope.version,
        s.auditor_designation.version, s.credential_epoch,
        approved_entry_statement_version)
END FUNCTION

FUNCTION ConfirmAuditorEntry(ctx, s, challenge, explicit_click, ports):
    REQUIRE explicit_click == CONFIRM_ENTRY
    REQUIRE challenge MatchesExactCurrentAuditScopeDesignationAndEpoch(s)
    actor = ports.auth.RevalidateUnlockedAuditorSession(challenge.auth_ref)
    REQUIRE actor IS CURRENT_VALID_AUDITOR
    REQUIRE CurrentBaseDeclarationsAreVerified(s)
    REQUIRE CurrentInformationConfirmationMatchesScope(s)
    payload = EntryRecord(challenge, actor.ref,
                          ports.time.RequireQualifiedEventObservation())
    REQUIRE payload.time IS ESTABLISHED_UNDER_POLICY
    RETURN CommitStage5Action(ctx, s, CONFIRM_AUDITOR_ENTRY,
                             payload, actor, ports)
END FUNCTION
```

L’écran avant authentification affiche seulement les métadonnées autorisées. L’écran après authentification affiche le périmètre exact et les exclusions. La possession d’un code est une authentification d’accès selon la politique, pas une vérification indépendante d’identité civile. Annuler après authentification n’enregistre pas l’entrée. Le seul clic « passer à l’auditeur » ne crée pas une session.

## 18. Authentification et inactivité : obligations de raccordement

```text
FUNCTION AuthenticateCredential(credential_ref, supplied_secret_handle, ports):
    TRY:
        RETURN ports.auth.VerifyAndPersistAttemptAtomically(
            credential_ref, supplied_secret_handle,
            deny_if = [BLOCKED, REVOKED, EXPIRED, EXPIRY_UNVERIFIABLE],
            on_invalid = INCREMENT_CONSECUTIVE_FAILURES_AND_BLOCK_AT_3,
            on_valid = RESET_CONSECUTIVE_FAILURES_TO_0,
            keep_counts_across_restart = TRUE)
    FINALLY:
        ports.secret_ui.ClearTransientHandlesAsSupported(supplied_secret_handle)
END FUNCTION

FUNCTION HandleInactivity(ctx, s, authority, ports):
    IF ports.auth.UserInactivityDuration(ctx) < 10 MINUTES:
        RETURN CONTINUE
    ports.auth.LockAndInvalidatePendingApprovals(ctx)
    ports.secret_ui.HideAllSecretViews()
    IF s.director_credential == ABSENT_VERIFIED:
        // Dépendance OPEN-PRECODE, pas un faux déverrouillage dirigeant.
        RETURN BOOTSTRAP_REENTRY_REQUIRED_POLICY_NOT_YET_COMPLETE
    IF s.director_credential IN [PRESENT_VERIFIED, BLOCKED]:
        RETURN DIRECTOR_UNLOCK_REQUIRED
    RETURN RECOVERY_REQUIRED
END FUNCTION
```

Seuls les événements utilisateur réinitialisent le compteur ; l’activité automatique d’Alfred ne l’empêche pas d’expirer. Déverrouiller par dirigeant ne rend pas valide une délégation expirée/révoquée. Les règles acquises viennent du chapitre 11 de la référence générale. [file:94]

Si la persistance du compteur ou de son reset échoue ou reste incertaine, pas de succès authentifié annoncé ; réconciliation avant nouvelle tentative. La procédure de reset dirigeant ne fait pas partie de la création initiale D04 : elle exige le workflow d’autorisation signée prévu, avec facteurs de déchiffrement indépendants.

## 19. Changements et invalidations : plan explicite, pas effacement

Les règles suivantes sont des propositions conservatoires de raccordement à valider. Une politique complète de changement est requise en production ; en son absence, les modifications après validations dépendantes sont bloquées avec explication plutôt qu’acceptées silencieusement.

| Changement | Traitement proposé |
|---|---|
| Consultation, navigation, style d’Alfred | Aucun changement de version métier ni invalidation |
| Correction descriptive sans effet déterminant démontré | Nouvelle version selon politique ; pas d’invalidation inventée si la classification reste incertaine : demander revue |
| Identité contractuelle/organisation différente | Route de résolution ; pas modification locale libre |
| Auditeur remplacé après création de délégation | Révocation de l’ancienne délégation/code/confirmations d’entrée et remise ; nouvelle génération après autorisation ; une seule personne active |
| Périmètre déterminant modifié | Ancienne confirmation d’information et entrée rendues non applicables au nouveau contexte ; suspendre/révoquer droits dépendants selon politique explicite avant nouvel accès |
| Renouvellement seul de code auditeur | Ancien code/entrée d’epoch invalidés ; périmètre et déclaration d’information inchangés si toujours applicables |
| Retrait explicite de la déclaration d’information | Marquer retrait/non-confirmé ; empêcher utilisation des accès dépendants selon plan autorisé |
| Modification après début phase technique | Workflow spécifique hors du formulaire initial ; pas régression de la mission |

```text
FUNCTION ApplyReviewedChangePlan(kind, draft, ctx, s, authority, ports):
    REQUIRE authority AllowsChangeOf(kind)
    IF ports.entry.TechnicalPhaseAlreadyStarted(ctx):
        RETURN DEDICATED_AMENDMENT_WORKFLOW_REQUIRED
    impact = ports.policy.ClassifyAndPlanChange(kind, s, draft)
    IF impact IN [UNRESOLVED, AMBIGUOUS]:
        RETURN CHANGE_POLICY_REQUIRED
    REQUIRE UserReviewedExactChangesAndDependentEffects(impact)
    // Une même transaction protège mise à jour + invalidations/révocations + journal.
    // Si cela n’est pas possible, ne pas appliquer de mise à jour partielle.
    RETURN CommitStage5Action(ctx, s, APPLY_DECLARATION_CHANGE,
                             impact.complete_plan, authority, ports)
END FUNCTION
```

Aucune invalidation ne supprime les anciennes preuves de validation. Un changement peut exiger relecture/reconfirmation sans prétendre que les actes passés n’ont jamais existé. L’auditeur n’édite pas librement les déclarations dirigeant à partir du bouton « signaler un point à clarifier ».

## 20. Pause, reprise et réconciliation

```text
FUNCTION StopAndReenter(ctx, ports):
    ports.secret_ui.HideAndClearTransientHandlesAsSupported()
    ports.alfred.CancelPendingReply()
    ports.ui.HideSensitiveMissionContext()
    RETURN REENTRY_THROUGH_VERIFIED_CONTEXT_REQUIRED

FUNCTION ReconcilePendingStage5(ctx, operation_ref, ports):
    REQUIRE ports.entry.ContextStillAllowed(ctx)
    result = ports.recovery.ReadAuthoritativeEffect(operation_ref, ctx.audit_id)
    IF result == VERIFIED_EFFECT:
        RETURN ReloadVerifiedSnapshotAndRouteWithoutReplay()
    IF result == VERIFIED_NO_EFFECT:
        RETURN OfferFreshExplicitAttemptWithFreshGuards()
    RETURN RECOVERY_REQUIRED
END FUNCTION
```

Ne pas écrire sur A déjà absent, ni créer une copie de secours normale sur disque hôte. « Point sauvegardé » seulement après reçu vérifié. Les brouillons persistables excluent tous les codes, handles et confirmations non explicitement engagées. Une reprise ne réutilise pas une ancienne approbation transitoire ; elle recharge les actes effectivement enregistrés et demande de nouvelles gardes si nécessaire.

## 21. Clôture déclarative et passage à l’étape 6

```text
FUNCTION RequestNetworkPreparation(ctx, s, ports):
    REQUIRE s.pending_write == NONE
    REQUIRE CurrentBaseDeclarationsAreVerified(s)
    REQUIRE CurrentInformationConfirmationMatchesScope(s)
    REQUIRE CurrentDesignationMatchesDelegation(s)
    REQUIRE HandoverHandledAccordingToApprovedWorkflow(s)
    REQUIRE AuditorEntryMatchesCurrentScopeDesignationAndEpoch(s)
    actor = ports.auth.RequireCurrentUnlockedAuditorWithValidDelegation(ctx)
    REQUIRE actor IS VALID
    REQUIRE ExplicitNavigationClick("Passer à la préparation de l’audit réseau")
    payload = {
        company_version: s.company.version,
        designation_version: s.auditor_designation.version,
        scope_version: s.scope.version,
        information_confirmation_ref: s.information_confirmation.ref,
        delegation_epoch: s.credential_epoch,
        auditor_entry_ref: s.auditor_entry.ref,
        target: NETWORK_PREPARATION,
        network_lock: NOT_PERFORMED,
        scan_started: FALSE
    }
    result = CommitStage5Action(ctx, s, COMPLETE_DECLARATIONS_AND_ROUTE,
                               payload, actor, ports)
    IF result IS VERIFIED_EFFECT:
        RETURN DECLARATIONS_COMPLETED_NEXT_NETWORK_PREPARATION
    RETURN result
END FUNCTION
```

Le port transactionnel recontrôle l’accès et les versions au commit. Une transition déjà engagée est résolue vers la route métier courante, sans recréer une entrée auditeur ni renvoyer une mission avancée à son commencement. À l’étape 6, présence de A, session/délégation et périmètre local sont vérifiés de nouveau. Un contexte valide peut éviter une double saisie inutile, jamais un contrôle de droit. Tout scan reste séparé et explicite. [file:92]

L’ancien `RunScopeDeclarationWorkflow` générique doit être remplacé/raccordé à ce workflow complet : ne pas passer directement de simples réponses à un état prêt au scan. Les noms d’états de cette consolidation sont logiques ; leur correspondance aux états globaux du produit reste une tâche d’intégration. [file:96]

## 22. Recette d’intégration à réaliser

Les scénarios ci-dessous sont NON EXÉCUTÉS sur le produit réel.

| ID | Scénario | Attendu |
|---|---|---|
| IT01 | Première entrée depuis étape4 | D01, aucune réactivation |
| IT02 | Données initiales protégées absentes/inconnues | Absence vérifiée distincte d’erreur de lecture |
| IT03 | Perception non renseignée/Ne sait pas | Pas de faible par défaut |
| IT04 | Changement identité organisation | Résolution distincte |
| IT05 | SELF | Rôles distincts, pas droit de collecte dirigeant implicite |
| IT06 | OTHER remplacé | Ancien accès inutilisable après plan confirmé |
| IT07 | Inclusion/exclusion contradictoires | Validation refusée avant résolution |
| IT08 | BYOD sans décision explicite | Reste exclu |
| IT09 | Réseau décrit mais non contrôlé | Pas de scan ni verrou réseau réussi |
| IT10 | D03 avant code dirigeant | Bootstrap explicite ou blocage, pas code inexistant |
| IT11 | Deux créations D04 concurrentes | Au plus une, pas d’écrasement |
| IT12 | Confirmation code différente | Erreur formulaire, pas échec authentification |
| IT13 | Code déjà créé au redémarrage | Accès existant, pas création initiale |
| IT14 | D05 Non/Doit vérifier | Pas de déclaration positive ni génération D06 |
| IT15 | D05 changement périmètre après affichage | Nouvelle relecture, confirmation ancienne non étendue |
| IT16 | Troisième code incorrect et redémarrage | Blocage persistant |
| IT17 | Succès auth mais compteur non persisté | Pas succès prématuré |
| IT18 | D06 politique 72h départ absente | POLICY_UNRESOLVED, pas date inventée |
| IT19 | Deux générations concurrentes | Une transition/version effective |
| IT20 | Renouvellement | Ancien code/epoch invalidé, historique conservé |
| IT21 | Code créé puis panne avant affichage | État relu, pas secret reconstruit depuis vérificateur |
| IT22 | Remise déclarée OTHER | Pas assimilation à identité authentifiée |
| IT23 | SELF remise | Pas de destinataire fictif |
| IT24 | D07 code correct, délégation expirée/révoquée | Refus |
| IT25 | D07 authentifié puis annulation | Pas entrée confirmée |
| IT26 | Échéance non vérifiable | Refus, pas prolongation sur recul horloge |
| IT27 | Inactivité après code créé | Verrou dirigeant, code auditeur ne contourne pas |
| IT28 | Inactivité pré-code | Arrêt sûr et contrat bootstrap, pas déverrouillage fictif |
| IT29 | Invalidation entre contrôle et commit | Pas mutation autorisée sur ancienne garde |
| IT30 | Résultat d’écriture UNKNOWN | Réconciliation avant nouvelle mutation |
| IT31 | Double clic entrée/handoff | Pas événements métier dupliqués |
| IT32 | Relecture simple | Aucune mutation/invalidation |
| IT33 | Mutation déterminante | Plan complet atomique ou refus |
| IT34 | Retour après phase6 commencée | Pas retour forcé à D01 |
| IT35 | Retrait A | Masquage, pas copie de secours hôte |
| IT36 | Inspection UI/Alfred/logs | Aucun code/secret en clair |
| IT37 | Sortie étape5 | Préparation réseau seulement, pas scan |
| IT38 | Test avec doublures | Marquage TEST, aucune preuve production |

## 23. Points ouverts à fermer ou à simuler explicitement pour faisabilité

| ID | Point | Conséquence |
|---|---|---|
| OPEN-BOOTSTRAP | Autorité de première saisie/validation/création, identité personnelle et facteurs d’accès aux données | Production bloquée pour mutation initiale sans contrat |
| OPEN-PRECODE | Reprise après inactivité avant code dirigeant | Arrêt sûr défini ; mécanisme de reprise à spécifier |
| OPEN-SCHEMAS | Champs, types, longueurs, échelle risque perçu, identité auditeur et granularité périmètre | Pas de parseur de production complet revendiqué |
| OPEN-BYOD | Conditions/justificatifs des inclusions personnelles | Maintien exclusion par défaut si non résolu |
| OPEN-CREDENTIALS | Format/génération/robustesse/vérificateurs/protection et paramètres | Pas d’algorithme cryptographique choisi silencieusement |
| OPEN-72H | Événement de départ de la durée 72h | Génération réelle bloquée tant que non arbitré |
| OPEN-TIME | Source, confiance, validité et bornes | Durée et événements non qualifiés par simple heure affichée |
| OPEN-DELIVERY | Révélation, réaffichage, remise, cas de code détenu sans déclaration de remise | Pas de canal sécurisé inventé |
| OPEN-CHANGE | Classification, invalidations précises et amendements | Changements dépendants refusés si politique absente |
| OPEN-STORE | Atomicité, compteurs anti-rejeu, crash, idempotence, cohérence multiobjets | Q-019 et garanties réelles restent ouverts |
| OPEN-ROUTES | Correspondance états globaux/états D01..D07 et initialisation session | Contrôleurs à intégrer |

Les doublures TEST peuvent fournir des réponses pour vérifier l’orchestration. Leurs politiques et fixtures sont des hypothèses de test identifiées, non des décisions acquises ou des règles de production.

## 24. Vérification exécutée après rédaction

Le rapport ci-dessous est ajouté après exécution d’un modèle réduit indépendant. Il teste les dépendances de progression, l’authentification modélisée et certaines invalidations ; il ne compile pas ce pseudocode et ne teste aucun port matériel, cryptographique, réseau ou UI réelle.

### 24.1 Résultats calculés

- Contrôles ciblés : 32 sur 32 réussis.
- Exploration finie : 2 048 combinaisons de 11 indicateurs, 9 opérations et 4 résultats d’écriture, soit 73 728 transitions à un pas (séparateurs de milliers).
- Violations des invariants modélisés : 0.
- Certaines combinaisons explorées sont volontairement incohérentes pour tester les refus ; elles ne constituent pas toutes des états atteignables par le parcours nominal.

| Contrôle ciblé | Résultat |
|---|---|
| Chemin nominal : neuf actions sous-jacentes aux sept séquences | PASS |
| Aucun scan après sortie | PASS |
| Première création ne remplace pas code existant | PASS |
| Précondition manquante company bloque designation | PASS |
| Précondition manquante designation bloque scope | PASS |
| Précondition manquante scope bloque director | PASS |
| Précondition manquante director bloque information | PASS |
| Précondition manquante information bloque credential | PASS |
| Précondition manquante credential bloque entry | PASS |
| Précondition manquante handover bloque entry | PASS |
| Précondition manquante entry bloque handoff | PASS |
| Périmètre version différente bloque génération | PASS |
| Périmètre version différente bloque sortie | PASS |
| Ancien epoch entrée bloque sortie | PASS |
| Absence politique bloque génération | PASS |
| Absence accès bloque confirmation entrée | PASS |
| UNKNOWN bloque toutes les actions | PASS |
| Renouvellement change epoch et invalide entrée/remise | PASS |
| Renouvellement conserve information et périmètre | PASS |
| UNKNOWN ne crée pas de code | PASS |
| NO_EFFECT conserve état | PASS |
| CONFLICT nécessite récupération | PASS |
| Troisième échec bloque | PASS |
| Blocage conservé au redémarrage modèle | PASS |
| Succès remet compteur à zéro | PASS |
| Erreur persistance compteur refuse succès | PASS |
| Révocation refuse même code correct | PASS |
| Expiration refuse même code correct | PASS |
| Temps inconnu refuse même code correct | PASS |
| Fixture changement déterminant : accès dépendant suspendu | PASS |
| Fixture remplacement auditeur : ancienne entrée inutilisable | PASS |
| Invariants espace fini transitions | PASS |

### 24.2 Portée et limites

Le modèle emploie uniquement des fixtures synthétiques : états booléens, versions et epochs fictifs, résultats de persistance injectés. Il n’a généré aucun vrai code et n’a pas calculé une validité temporelle réelle. Les règles conservatoires de changement testées restent des hypothèses de modèle, pas une approbation de politique métier.

La vérification structurelle contrôle les blocs Markdown, sept catalogues D01..D07, les fonctions de séquence, les garde-fous UNKNOWN et l’absence de secrets réels. Elle n’est pas un compilateur ni une analyse formelle complète. Les ports, l’UI, la cryptographie, le matériel et le stockage réel n’ont pas été exécutés. Les 38 scénarios du chapitre 22 restent NON EXÉCUTÉS.

Corrections apportées au cours de la vérification : retour d’authentification D07 transformé en résultat typé de changement de vue ; confirmation d’entrée séparée de la connexion ; renouvellement séparé de la remise ; validation pré-code et inactivité traitées comme contrats ouverts plutôt que succès implicites ; politique de départ des 72 heures non promue en décision acquise.

## 25. Conclusion et usage par l’ingénieur

L’ensemble des sept séquences est regroupé et son ordre documentaire vérifié. Le document fournit une base fonctionnelle pour la faisabilité avec interfaces explicites et doublures TEST. Il ne ferme pas les décisions de sécurité encore ouvertes et ne constitue pas une qualification de production.

Les contrôles exécutés apportent des indications sur les gardes et les transitions du modèle réduit, pas la preuve que le produit implémenté respecte ces invariants. Avant production : arbitrer les paramètres, réaliser les ports, intégrer les états globaux puis exécuter la recette, les tests de concurrence/panne et la qualification de sécurité appropriés.
