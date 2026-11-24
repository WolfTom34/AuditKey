# Alliance Audit Key — Étape 7 / Phase 2 : audit local des postes
## Pseudocode complet fonctionnel pour faisabilité, traçabilité et vérification

Édition 0.1 — 30 octobre 2026
Statut : document de faisabilité ; non gelé techniquement, aucune qualification de production revendiquée.

## 1. Objet, périmètre et statut

Le document couvre l’entrée sur le poste, premier audit/reprise/nouvelle exécution, privilèges, huit modules H01–H26, clôture de collecte initiale, décisions de traitement, six remédiations EC, parcours AM/HV1, vérifications, incidents, bilan du poste, poste suivant et passage conditionnel à la préparation du rapport global.

Les huit modules ont été décrits dans la conversation. Les séquences communes de correction et de sortie, encore non développées écran par écran, sont ici traduites depuis les contrats existants ; les libellés/UI, structures, identifiants et algorithmes nouveaux sont des propositions de consolidation, pas des validations utilisateur antérieures. « Complet » signifie couverture du parcours fonctionnel, pas fourniture d’adaptateurs exécutables ou de tous les prédicats de sécurité.

Ce livrable ne corrige pas et ne clôt pas implicitement la revue de conformité encore ouverte du document d’étape6. Il consomme une sortie réseau vérifiée ou un blocage/réserve autorisant la voie poste seul. Aucune opération sur un poste réel ni connexion réseau n’est exécutée pour cette rédaction. Aucun fichier source du projet n’a été modifié.

## 2. Références et autorité

| Référence | Utilisation |
|---|---|
| Audit/parcours-utilisateur-v3.md | Ordre, responsabilités, huit modules, décisions, critiques/Aide Alfred, statuts poste |
| Audit/AAK_Catalogue_Commandes_v2.md | H01–H26, preuves et limites de collecte |
| Audit/AAK_Catalogue_Remediations_v2.md | 27 actions, six EC, M1–M8/A1–A7, P1–P3 et vérification |
| Audit/reference-generale-v1-edition-travail.md | Authentification, autorité, ressources, limites et lacunes G01–G07 |
| Audit/AAK_Moteur_de_Regles.md | Faits → règles → constats → priorités → actions |
| Audit/pseudocode-alfred-consolide-validations-conversation.md | Raccordements d’orchestration et seuil rapport final, sans remplacer les contrats spécialisés |

Le parcours prévaut sur l’expérience ; décisions ultérieures sur leur objet ; catalogues spécialisés sur leurs contrats. Une source historique candidate ne remplace pas une décision ultérieure. [file:92][file:93][file:99][file:94][file:100][file:95]

Attention aux propositions anciennes « six modules sur huit » ou conservation à l’activation : elles ne sont pas réintroduites comme règles acquises depuis l’architecture ancienne. La référence générale corrige l’autorité des sources, la conservation et le suivi. Le module de suivi exécutable est hors V1 ; les résultats et actions avant/après restent au rapport. [file:94]

## 3. Graphe consolidé et corrections de raccordement

```text
Sortie phase réseau confirmée OU voie poste seul autorisée avec réserves
  → HST01 poste local + dossier + contexte réseau + accès auditeur
  → HST02 premier audit / reprise / nouvelle exécution ; rapport réseau facultatif
  → HST03 préparation modules et élévation à l’opération
  → M01..M08 collecte initiale (sauts/limites explicites)
  → HST04 bilan et clôture enregistrée de la collecte initiale de CE poste
  → HST05 décisions et plans d’actions (EC / AM / HV1)
  → HST06 exécution autorisée / déclaration manuelle / report/refus/saut
  → HST07 vérification indépendante et éventuel retour arrière autorisé
  → HST08 synthèse poste + statut calculé selon politique applicable
  → pause sûre / autre poste à identifier / préparation rapport global
```

| Raccordement | Vérification/correction intégrée |
|---|---|
| Entrée sur poste | Authentification d’accès avant exposition du dossier ; lectures locales minimales distinctes des modules |
| Réseau secondaire | Signalé ; aucun nouveau scan implicite ; contrôles locaux et sondes de vérification séparés |
| Reprise | État de collecte/correction relu ; aucune modification rejouée automatiquement |
| Nouvelle exécution | Nouveau run_id, même asset_id si identité établie ; historique non écrasé |
| Élévation | Demande seulement pour opération cataloguée ; aucun privilège permanent ni code auditeur assimilé à mot de passe OS |
| Fin d’un module | Pas statut poste ni permission automatique de correction |
| P1 | Collecte initiale de la cible clôturée et preuves persistées avant écriture corrective ; pas besoin d’attendre tous les postes |
| P2 | Constat initial immuable ; tentative et vérification séparées |
| P3 | Décision, résultat technique et reste à traiter distincts |
| Finalisation | Statut poste et couverture globale distincts ; pas rapport final automatiquement signé/exporté |

Le moment d’intervention P1 et les six EC sont des décisions acquises du référentiel, pas de nouvelles exceptions inventées. [file:99]

## 4. Invariants

I01. Le collecteur hôte examine uniquement la machine où A est exécutée ; aucune collecte distante libre.
I02. Poste identifié et inclus, A/intégrité/session/délégation établis avant opérations.
I03. Aucune correction n’est un effet de la collecte ou de la consultation.
I04. Aucun téléchargement, accès Internet requis, installation persistante d’agent/pilote, ou recherche distante de correctifs.
I05. Pas mots de passe/hash, contenu documents, navigation, cookies ou contenus de profils dans preuves, UI de synthèse ou Alfred.
I06. Données inconnues/partielles/non applicables/non exécutées distinctes ; aucun conforme par défaut.
I07. Élévation auditeur liée à l’opération ; secrets OS non conservés ; pas helper privilégié volontairement maintenu après usage.
I08. Aucun délai de verrouillage du poste déduit des 10 minutes de l’application.
I09. Règles/version/preuves justifient les constats et priorités ; Alfred n’en invente pas.
I10. P1 : collecte initiale du poste clôturée, acquis persisté, lacunes connues et absence concurrence incompatible avant mutation corrective.
I11. Chaque action conserve ses preuves nécessaires propres ; une collecte lacunaire ne dispense pas de préconditions.
I12. Pas contournement politique centrale ; pas reclassement AM/HV1 en EC par accord général.
I13. Confirmation exacte, à usage unique, liée acteur/mission/poste/action/adaptateur/versions/paramètres/état préalable déterminant.
I14. Réservation par ressource ; état revérifié avant effet ; timeout ne prouve pas absence de modification.
I15. P2 : état initial jamais écrasé ; après correction/rollback, nouvelles preuves et résultats distincts.
I16. Aucun redémarrage automatique ; vérification différée n’est pas corrigé.
I17. Perte d’autorisation pendant modification = arrêt sûr du contrat, pas kill brutal ni nouvelle écriture de compensation improvisée.
I18. Résultat d’écriture/effet inconnu = réconciliation et revue, pas rejeu automatique.
I19. Identifiant interne et nom d’audit distincts du hostname OS ; pas renommage, confusion ou fusion silencieuse.
I20. Complet ≠ sécurisé ≠ toutes corrections appliquées ; statut subordonné au profil exact.
I21. Aide Alfred disponible pour critique avant décision, refus/report conservé sans masquer constat.
I22. Politique nécessitant achatlicence OS/protection : signalement Importante selon règle parcours, pas réparation pendant audit ni achat supposé.
I23. Clôturer le poste ne valide pas le rapport final ; réserves des phases précédentes conservées.
I24. TEST isolé explicitement ; aucune preuve de qualification matérielle déduite du modèle.

## 5. Modèle logique proposé (accès aux champs explicite)

```text
HostRun:
  audit_id, asset_id, run_id, revision
  execution_kind: FIRST | RESUME | NEW
  state: PREPARING | COLLECTING | BASELINE_REVIEW | BASELINE_CLOSED |
         TREATING | VERIFYING | POST_SUMMARY | PAUSED | RECOVERY_REQUIRED
  entry: {scope_version, identity_link_ref, local_identity_ref,
          auth_session_ref, delegation_epoch, network_context_ref,
          secondary_network_flag, network_phase_evidence_refs}
  modules: MAP(M01..M08 → ModuleRun)
  baseline: {status: OPEN | CLOSED_VERIFIED,
             snapshot_ref_optional, close_receipt_ref_optional}
  findings: VERSIONED_REFS
  attempts: MAP(attempt_id → RemediationAttempt)
  work_items: {unknown_writes[], unresolved_effects[], active_resources[]}
  summary: {status: NONE | VERIFIED_STORED,
            evidence_snapshot_ref, coverage_profile_ref,
            post_status: UNDETERMINED | COMPLET | A_TERMINER,
            reasons[], receipt_ref}
  route: {status: NONE | PAUSED_CONFIRMED | OTHER_HOST_PREPARATION |
                  GLOBAL_REPORT_PREPARATION, receipt_ref_optional}

ModuleRun:
  module_id, plan_ref_optional
  disposition: NOT_REVIEWED | COLLECTED | SKIPPED | UNAVAILABLE
  controls: MAP(H01..H26 applicable au module → ControlOutcome)

ControlOutcome:
  control_id, adapter_ref, operation_ref, evidence_refs
  execution: NOT_STARTED | RUNNING | SUCCEEDED | FAILED |
             INTERRUPTED | NOT_EXECUTED
  data_quality: VALID | PARTIAL | UNKNOWN | UNSUPPORTED
  applicability: APPLICABLE | NOT_APPLICABLE_WITH_REASON | UNDETERMINED
  conclusion_ref_optional, source_time_and_limits
  // Ces axes ne sont pas un unique statut de conformité.

RemediationAttempt:
  attempt_id, finding_ref, decision, decision_actor_ref
  action_id, action_version, mode: EC | AM | HV1
  exact_asset_and_resource_ref, adapter_ref_optional
  public_parameter_digest, before_state_digest, approval_ref_optional
  execution_status, technical_outcome, verification_refs[], rollback_refs[]
  business_projection, review_required

Approval:
  approval_id, actor_id, audit_id, asset_id, finding_ref
  action_and_adapter_versions, exact_resource_ref, parameter_digest
  before_state_digest, rollback_consent_scope, freshness_policy_ref
  consumption: AVAILABLE | CONSUMED | INVALIDATED

WriteResult:
  CONFIRMED(verified_state, receipt_ref)
  | ALREADY_CONFIRMED(verified_existing_effect)
  | NO_EFFECT(reason) | UNKNOWN(operation_ref) | CONFLICT(revision_ref)
```

Les champs sont utilisés selon cette hiérarchie dans le pseudocode. « Initial vide » est vérifié, pas déduit d’un fichier manquant. Les sources, événements et anciennes versions sont préservés. Les handles de secrets vivent hors des snapshots/événements conversationnels.

## 6. Ports nécessaires et comportement si non réalisés

| Port | Obligation |
|---|---|
| ENTRY / IDENTITY | Lien mission/actif/poste physique, preuve minimale locale, exclusions ; candidat ambigu → revue |
| AUTH | Session auditeur, délégation 72h selon politique acquise, blocage3échecs persistants, inactivité10min, déverrouillage dirigeant indépendant du renouvellement |
| LOCAL_ADAPTERS | Méthodes OS/build/architecture versionnées, parses bornés, sources minimisées, pas d’effet caché |
| PRIVILEGE | Demande native ciblée ; contexte utilisateur interactif préservé ; arrêt/relecture après opération |
| POLICY | Bornes, prédicats, suffisance des preuves, identité, couverture/statut, délais et impacts ; manque → limite ou blocage de fonction |
| STORE / RECOVERY | Transactions conditionnelles, journal A, idempotence, anti-rejeu confirmations, compteurs et effets ; inconnue → récupération |
| RULES | Évaluation déterministe à partir faits applicables, preuves, versions, référentiels CVE/EOL locaux |
| REMEDIATIONS | Registre approuvé, adaptateurs qualifiés, arrêt sûr/rollback/vérification par action ; aucun EC par défaut si non qualifié |
| SUPERVISOR | Contrôle indépendant des workers, droits, A, arrêt, budgets et réservations ; pas UI bloquée incapable de voir retrait A |
| CAPACITY | Quotas source/dossier/espace finalisation avant ajout ; aucune suppression/troncature automatique de preuve valide |
| UI / ALFRED | Contenu local approuvé, données non fiables échappées, pas shell/secrets/autorité ; repli statique si IA absente |
| ROUTER | Pause sûre, autreposte à revalider, préparation rapport sous politique globale ; pas lancement automatique des phases |

L’absence d’un port critique interdit l’effet concerné en production. Une doublure TEST peut servir à la faisabilité, avec hypothèses explicites. Ces contrats ne résolvent pas Q012/Q019, les lacunes G01/G02/G03/G04 de la référence ni le point de départ des 72h encore non arbitré dans la conception étape5. [file:94]

## 7. HST01/HST02 — Entrée, identification et choix de contexte

```text
FUNCTION EnterHostStage(entry, ports):
  ctx = ports.entry.VerifyMissionAndAllowedHostRoute(entry)
  IF ctx NOT VERIFIED: RETURN BLOCKED
  REQUIRE KeyAndProductAndBundleIntegrityEstablished(ctx)
  // Lecture minimale d’identité ; pas déclenchement implicite H01..H26.
  local = ports.identity.ReadMinimalLocalIdentityWithoutSecrets()
  candidate = ports.identity.ResolveExactAssetWithinAuthorizedScope(ctx, local)
  IF candidate IS EXCLUDED: RETURN BLOCKED_EXCLUDED
  IF candidate NOT UNIQUE_AND_SUFFICIENT: RETURN IDENTITY_REVIEW_REQUIRED
  actor = ports.auth.RequireUnlockedValidAuditorForMission(ctx)
  IF actor NOT VERIFIED: RETURN AUTH_OR_DIRECTOR_UNLOCK_OR_RENEWAL_REQUIRED
  REQUIRE AssetInScopeAndNoBlockingIncident(candidate)
  net = ports.entry.ReadLocalNetworkContextWithoutDiscovery()
  ShowSecondaryNetworkIfEstablishedWithoutAuthorizingScan(net)
  OfferReadOnlyPhase1ReportOrVerifiedBlockedPhaseRecordIfAvailable()

  choice = ports.ui.ChooseFirstResumeOrNewFromActualHistory(candidate)
  IF choice == FIRST:
    REQUIRE VerifiedAbsenceOfExistingHostRun(candidate)
    run = CreateExplicitNewRun(candidate, execution_kind = FIRST)
  ELSE IF choice == RESUME:
    run = ports.store.ReadVerifiedLastAuthorizedRun(candidate)
    REQUIRE run IS VERIFIED
    IF run.work_items HasUnknownWriteOrEffect:
      RETURN ReconcileHostWithoutReplayingEffects(run)
  ELSE IF choice == NEW:
    REQUIRE ExplicitNewExecutionConfirmationPreservingHistory()
    run = CreateExplicitNewRun(candidate, execution_kind = NEW)
  ELSE:
    RETURN PENDING_CHOICE
  REQUIRE NoIncompatibleLiveRunForSameAsset()
  RETURN RunHostEventLoop(ctx, actor, run, ports)
END FUNCTION
```

Le nom d’affichage est un repère, pas une preuve d’identité. Un poste non présent en cartographie peut être admissible après identification/périmètre établis ; ne pas fabriquer un lien réseau. Réseau secondaire/public/ambigu ne déclenche aucun scan ; chaque lecture locale et tout futur test réseau suivent leurs contrats distincts. Réseau bloqué antérieur = réserves conservées, pas obstacle automatique à tout contrôle local. [file:92][file:94]

En cas de RESUME, l’autorisation, le poste et la source sont revalidés ; une modification interrompue n’est jamais exécutée à nouveau automatiquement. Une nouvelle exécution n’efface pas le rapport ou le baseline d’une ancienne exécution. CreateExplicitNewRun doit être une création conditionnelle persistée avec reçu vérifié, audit/asset exacts et exclusion d’un autre run incompatible ; UNKNOWN bloque la suite. Les compteurs d’authentification appartiennent aux identités de mission, pas au nouveau run : créer une exécution ne les remet pas à zéro.

## 8. HST03 — Préparation et privilèges

```text
FUNCTION PrepareHostModules(ctx, run, ports):
  REQUIRE CurrentValidAuditorAndExactLocalAsset(ctx, run)
  registry = ports.catalog.ApprovedHostControlsH01ThroughH26()
  availability = ports.adapters.ResolveDeliveredMethodsForActualPlatform()
  FOR EACH module IN M01..M08:
    plan = NewReadOnlyModulePlan(module, run.asset_id, run.run_id)
    FOR EACH control IN ControlsOf(module):
      item = MatchAvailabilityApplicabilitySourceAndPrivacy(control, availability)
      IF item.method_unqualified_or_missing:
        plan.RecordNotExecutableWithReason(item)
      ELSE IF NOT item.RespectsAllowedDataBoundary:
        plan.RecordBlockedPrivacyOrContractUnresolved(item)
      ELSE:
        REQUIRE BoundedMethodParametersAndOutputSchemaEstablished(item)
        plan.AddExactReadOnlyOperationWithPrivilegeNeed(item)
    ShowPlanWithoutRunningCollectors(plan)
  RETURN MODULE_OVERVIEW
END FUNCTION

FUNCTION ObtainPrivilegeForExactOperation(ctx, run, operation, ports):
  REQUIRE OperationAndSessionStillAllowed(ctx, run, operation)
  IF NativePrivilegesAlreadySufficientUnderPolicy(operation): RETURN CURRENT_ACCESS
  ShowExactNeedDataAndConsequencesOfRefusal(operation)
  decision = ports.ui.RequestNativeElevationForThisOperation()
  IF decision != REQUEST:
    RETURN DEGRADED_WITH_EXPLICIT_MISSING_INFORMATION
  result = ports.privilege.RequestThroughQualifiedNativeMechanism(operation)
  IF result NOT SUFFICIENT:
    RETURN DEGRADED_WITH_ACTUAL_REFUSAL_OR_ERROR_REASON
  REQUIRE ElevatedContextTargetsCorrectUserAssetAndOperation()
  RETURN SCOPED_PRIVILEGE_HANDLE
END FUNCTION
```

Aucun mot de passe administrateur conservé ni fourni à Alfred. Le rôle dirigeant ou le code auditeur ne remplace pas les droits OS. Refus, politique restrictive, mécanisme absent et erreur sont distingués. Une perte d’autorisation/intégrité n’est pas classée simple mode dégradé. Aucun délai OS de verrouillage n’est tiré du verrou applicatif de10min.

## 9. Catalogue complet H01–H26

` supported_v1 ` est un statut de spécification, pas une preuve de qualification de l’adaptateur ni un résultat conforme. Les quatre axes exécution/qualité/applicabilité/conclusion restent séparés. Sources et limites du catalogue conservées. [file:93]

| Contrôle | Module | Objet | Source/méthode prévue | Limites et statut spécifié |
|---|---|---|---|---|
| H-01 | M01 | Version du système | Sources natives Windows, sw_vers macOS, os-release Linux | supported_v1 ; identification exacte avant dépendances. |
| H-02 | M01 | Fin de support | Comparaison de version certaine avec table EOL locale datée/versionnée | supported_v1 ; pas correspondance ou conclusion temporelle inventée. |
| H-03 | M01 | Redémarrage en attente | Indicateurs registre Windows, indicateur local Linux lorsqu’il existe | Windows/Linux supported_v1 ; macOS unknown par défaut ; aucun reboot. |
| H-04 | M01 | État local mises à jour | État/historique local seulement | partial_v1 ; aucun accès éditeur/dépôt, recherche, installation ; pas poste à jour sans preuve. |
| H-05 | M02 | Pare-feu local | État par profil/mécanisme local | supported_v1 si source disponible ; pas généralisation aux accès réseau. |
| H-06 | M02 | Antivirus/EDR | Produit et état reconnus par source locale | Windows supported_v1 ; macOS/Linux partial_v1 ; non-détection ne prouve pas absence. |
| H-07 | M02 | Temps réel et signatures | État et informations localement exposées | Windows supported_v1 ; macOS/Linux partial_v1 ; valeurs absentes unknown ; pas mise à jour. |
| H-08 | M03 | Chiffrement disque système | Sources BitLocker, FileVault, LUKS/équivalent | Windows/macOS supported_v1, Linux partial_v1 ; pas jugement de gestion clés ni extrapolation autres volumes. |
| H-09 | M03 | Démarrage et puce | Secure Boot et TPM/Secure Enclave séparément | Secure Boot selon compatibilité ; puce partial_v1 ; aucune configuration firmware/secret. |
| H-10 | M04 | Administrateurs locaux | Appartenances locales accessibles par OS | supported_v1 ; métadonnées nécessaires, pas revue exhaustive annuaire. |
| H-11 | M04 | Indicateurs comptes sans mot de passe | Métadonnées/politiques locales, méthode respectant interdiction des secrets | Windows/Linux supported_v1 spécifié ; macOS partial_v1. Tension shadow/hash non résolue : méthode non démontrée conforme inexécutable. |
| H-12 | M04 | Non-expiration mots de passe | Paramètres locaux accessibles | supported_v1 sous réserve droits ; pas verdict automatique sur qualité/compromission ou durée imposée. |
| H-13 | M04 | Compte invité local | Identité et état du compte natif | Windows supported_v1 ; macOS/Linux partial_v1 ; pas sélection par simple libellé. |
| H-14 | M04 | Verrouillage poste | Paramètres effectifs du poste et source | Windows/macOS supported_v1 ; Linux partial_v1. Distinct du verrou AAK10min ; économiseur seul insuffisant. |
| H-15 | M04 | UAC Windows | Lecture EnableLUA | Windows supported_v1 ; non applicable ailleurs, pas équivalent inventé. |
| H-16 | M05 | Ports locaux en écoute | Sockets : protocole, adresse, port, processus/service si exposé | supported_v1 ; pas scan distant ni accessibilité universelle inférée. |
| H-17 | M05 | Partages locaux | Existence et type par sources natives | supported_v1 si source ; aucun contenu, montage ou test anonyme ajouté. |
| H-18 | M05 | Connexions actives | Instantané local des tables de sockets | supported_v1 ; pas historique complet, légitimité/suspicion sans référentiel validé interdites. |
| H-19 | M06 | Historique supports USB | Indices USBSTOR et série/dates disponibles Windows | Windows supported_v1 ; macOS/Linux not_supported_v1 ; pas preuve complète copie/usage. |
| H-20 | M06 | Politique USB | Blocage/chiffrement observables par source locale | Windows supported_v1 ; macOS/Linux partial_v1 ; config ne prouve pas test de tous usages. |
| H-21 | M06 | Indices accès depuis support | Sources Windows Jump Lists/éléments récents minimisés | Windows partial_v1 ; macOS/Linux not_supported_v1 ; ni contenu ni nom complet document personnel ; pas DLP. |
| H-22 | M07 | Inventaire logiciels | Sources locales Uninstall/WMI Windows, Applications/pkgutil macOS, paquets Linux | supported_v1 ; adaptateur choisi doit respecter absence effet système ; pas historique exhaustif promis. |
| H-23 | M07 | Correspondances CVE | Produit/version certains et base locale datée/versionnée | supported_v1 si identification fiable sinon unknown ; aucune approximation, Internet ou exploitation. |
| H-24 | M07 | Extensions navigateurs | Identifiant, version et activation seulement | partial_v1 ; aucun historique, favori, cookie ou contenu de profil collecté. |
| H-25 | M08 | Configuration sauvegarde | Sources locales Windows Backup/tâches, TimeMachine, outils/fichiers Linux | Windows/macOS supported_v1 ; Linux partial_v1 ; config ne prouve pas exécution/restaurabilité. |
| H-26 | M08 | Documentation test restauration | Preuve locale explicite ou déclaration structurée attribuée | declarative_v1 ; preuve et déclaration distinctes ; aucune restauration ni import libre de contenu. |

## 10. Catalogue UX des huit modules

Les textes ci-dessous sont les versions courtes consolidées. Chaque fiche ouvre objectif, sources, privilèges, limites et preuves minimales. Chaque module propose « Voir le plan », « Lancer les contrôles présentés », « Sauter ce module », « Revoir les résultats » et « Pause ». Le bouton suivant n’exécute ni module suivant ni correction.

### M01 — Système et mises à jour

```json
{
  "titre": "Système et mises à jour",
  "controles": [
    "H-01",
    "H-02",
    "H-03",
    "H-04"
  ],
  "alfred": "Nous examinons le système et ses informations locales. Aucun téléchargement, correctif ou redémarrage n’est lancé.",
  "remediations_referencees": [
    "REM-07",
    "REM-08"
  ],
  "donnees": "Seulement les métadonnées minimales et sources admises par les fiches.",
  "sortie": "Préparer le module suivant sans le lancer"
}
```

### M02 — Protections de la machine

```json
{
  "titre": "Protections de la machine",
  "controles": [
    "H-05",
    "H-06",
    "H-07"
  ],
  "alfred": "Nous distinguons pare-feu, produit reconnu, temps réel et signatures. Une information inaccessible ne prouve pas une absence de protection.",
  "remediations_referencees": [
    "REM-01",
    "REM-02",
    "REM-22"
  ],
  "donnees": "Seulement les métadonnées minimales et sources admises par les fiches.",
  "sortie": "Préparer le module suivant sans le lancer"
}
```

### M03 — Chiffrement et intégrité du démarrage

```json
{
  "titre": "Chiffrement et intégrité du démarrage",
  "controles": [
    "H-08",
    "H-09"
  ],
  "alfred": "Chiffrement, démarrage sécurisé et puce sont examinés séparément. Ne saisissez aucune clé de récupération dans la conversation.",
  "remediations_referencees": [
    "REM-09",
    "REM-10",
    "REM-23"
  ],
  "donnees": "Seulement les métadonnées minimales et sources admises par les fiches.",
  "sortie": "Préparer le module suivant sans le lancer"
}
```

### M04 — Comptes et accès

```json
{
  "titre": "Comptes et accès",
  "controles": [
    "H-10",
    "H-11",
    "H-12",
    "H-13",
    "H-14",
    "H-15"
  ],
  "alfred": "Nous examinons des métadonnées locales. Aucun mot de passe n’est lu ou testé. Le verrouillage du poste est distinct de celui de l’application.",
  "remediations_referencees": [
    "REM-03",
    "REM-04",
    "REM-11"
  ],
  "donnees": "Seulement les métadonnées minimales et sources admises par les fiches.",
  "sortie": "Préparer le module suivant sans le lancer"
}
```

### M05 — Exposition locale du poste

```json
{
  "titre": "Exposition locale du poste",
  "controles": [
    "H-16",
    "H-17",
    "H-18"
  ],
  "alfred": "Nous lisons les sockets et partages locaux. Aucun scan distant ni contenu de partage ; une connexion ne devient pas suspecte sans référentiel.",
  "remediations_referencees": [
    "REM-05",
    "REM-06",
    "REM-12"
  ],
  "donnees": "Seulement les métadonnées minimales et sources admises par les fiches.",
  "sortie": "Préparer le module suivant sans le lancer"
}
```

### M06 — Supports externes et fuites de données

```json
{
  "titre": "Supports externes et fuites de données",
  "controles": [
    "H-19",
    "H-20",
    "H-21"
  ],
  "alfred": "Nous examinons politiques et indices locaux, pas une preuve automatique de fuite ni une attribution à une personne. Aucun contenu ni historique n’est effacé.",
  "remediations_referencees": [
    "REM-19",
    "REM-26"
  ],
  "donnees": "Seulement les métadonnées minimales et sources admises par les fiches.",
  "sortie": "Préparer le module suivant sans le lancer"
}
```

### M07 — Logiciels

```json
{
  "titre": "Logiciels",
  "controles": [
    "H-22",
    "H-23",
    "H-24"
  ],
  "alfred": "Inventaire, CVE et extensions sont distincts. Aucun historique de navigation ou contenu de profil, aucune mise à jour ou désinstallation.",
  "remediations_referencees": [
    "REM-07",
    "REM-20",
    "REM-26"
  ],
  "donnees": "Seulement les métadonnées minimales et sources admises par les fiches.",
  "sortie": "Préparer le module suivant sans le lancer"
}
```

### M08 — Sauvegarde

```json
{
  "titre": "Sauvegarde",
  "controles": [
    "H-25",
    "H-26"
  ],
  "alfred": "Configuration présente, exécution réussie et restauration testée sont distinctes. Le produit n’exécute aucune sauvegarde ou restauration.",
  "remediations_referencees": [
    "REM-21",
    "REM-25"
  ],
  "donnees": "Seulement les métadonnées minimales et sources admises par les fiches.",
  "sortie": "Bilan des huit modules et clôture collecte initiale"
}
```

### 10.1 Raccordements et ambiguïtés à conserver

- M01 : H02 dépend de H01 fiable/tableEOL/temps exploitable ; H04 n’utilise pas une API en mode recherche distante pour compléter un manque.
- M02 : profils et mécanismes distincts ; produit présent, actif, temps réel et signatures distincts ; pas d’analyse antivirus ajoutée.
- M03 : volume système seulement, chiffrement/protection et processus en cours selon valeurs réellement exposées ; aucune clé de récupération ; B audit n’est pas le coffre de clés disque.
- M04 : H11 contradiction shadow/hash maintenue ; méthode non démontrée conforme reste inexécutable. Pas mot de passe vide testé. Invité exact, pas nom traduit arbitraire. UAC Windows pas transposé à autres OS.
- M05 : écoute locale ≠ accessibilité depuis tout réseau ; services/processus inconnus non inventés ; H18 instantané pas surveillance ni réputation en ligne ; aucun partage parcouru.
- M06 : conserver titre de référence « Supports externes et fuites de données », avec explication des limites plutôt que renommage tacitement validé ; dates selon signification de la source, aucun responsable/exfiltration inférés. Traces liées à A annotables seulement si rattachement établi, jamais effacées.
- M07 : « historique » du parcours ne justifie pas inventaire rétrospectif exhaustif ; H22 inventorie les sources actuelles. H24 collecte seulement ID/version/activation, pas profil brut pour filtrer après stockage.
- M08 : H26 garde son statut déclaratif ; « test déclaré », « preuve référencée » et « restauration faite par produit » non confondus. Rattachement preuve/sauvegarde/poste requis ; pas périodicité universelle inventée ni collecte de contenus sauvegardés.

## 11. Orchestration et écritures

```text
FUNCTION CommitHostMutation(ctx, run, action, payload, authority, ports):
  REQUIRE run.work_items.unknown_writes IS EMPTY
  REQUIRE NoUnresolvedEffectConflictingWith(action, run)
  REQUIRE ports.auth.ActionAllowedNow(ctx, run, action, authority)
  REQUIRE ExactAuditAssetRunAndDependencyVersionsMatch(payload, run)
  result = ports.store.CommitWithExpectedRevisionAndSynchronizedGuards(
      run.revision, ctx, action, payload, authority)
  SWITCH result.status:
    CASE CONFIRMED, ALREADY_CONFIRMED:
      RETURN VerifiedReadbackOrRecovery(result)
    CASE NO_EFFECT: RETURN STAY_WITHOUT_SUCCESS
    CASE UNKNOWN, CONFLICT: RETURN RECOVERY_REQUIRED(result.operation_ref)
    DEFAULT: RETURN BLOCKED
  ENDSWITCH
END FUNCTION

FUNCTION RunHostEventLoop(ctx, actor, run, ports):
  LOOP:
    IF NOT MissionAndAssetContextUsable(ctx, run):
      RETURN HandleHostIncident(ctx, run, CONTEXT_LOST, ports)
    event = ports.ui.RenderAndWait(CurrentUsefulView(run))
    IF event == QUESTION:
      ports.alfred.ExplainApprovedDataWithoutToolsSecretsOrAuthority(event)
      CONTINUE
    IF event == REVIEW:
      ShowAuthorizedExistingDataWithoutOperations(event)
      CONTINUE
    IF event IS LOSS_OR_INACTIVITY_OR_STOP:
      RETURN HandleHostIncident(ctx, run, event.reason, ports)
    IF event == PAUSE: RETURN PauseHostSafely(ctx, run, ports)
    IF NOT EventWhitelistedAndBoundToCurrentView(event):
      ShowRefusalWithoutMutation()
      CONTINUE
    result = DispatchHostAction(ctx, run, event, ports)
    IF result IS RECOVERY_OR_TERMINAL_ROUTE: RETURN result
    IF result HAS verified_run: run = result.verified_run
    ELSE: ShowExplicitResultWithoutAssumingSuccess(result)
  END LOOP
END FUNCTION
```

Dispatcher fermé : PREPARE_MODULE, EXECUTE_MODULE, SKIP_MODULE, RECORD_H26_DECLARATION_OR_EVIDENCE, PREVIEW_BASELINE, CLOSE_BASELINE, PREPARE_ACTION, RECORD_DECISION, CONFIRM_EC, RECORD_MANUAL_COMPLETION, VERIFY_ACTION, REQUEST_ROLLBACK, PREVIEW_POST_SUMMARY, FINALIZE_POST, REQUEST_NEXT_POST_OR_REPORT.

REQUIRE est une garde avec résultat de refus géré, pas une exception laissant un écran de succès. Le superviseur reçoit les pertes d’accès/arrêts pendant les opérations, pas seulement entre deux écrans. Les réservations perdurent si STOP_PENDING/UNKNOWN ; sortir d’une fonction n’autorise pas un second effet incompatible.

## 12. Exécuter un module de lecture

```text
FUNCTION ExecuteModule(ctx, run, module_plan, click, ports):
  REQUIRE run.baseline.status == OPEN
  REQUIRE click == LAUNCH_EXACT_MODULE_PLAN
  REQUIRE ExactFrozenReadOnlyPlanAndActorAndVersionsValid(module_plan)
  reservation = ports.supervisor.ReserveCollectionResources(module_plan)
  IF reservation NOT ACQUIRED: RETURN BUSY
  TRY:
    started = CommitHostMutation(ctx, run, START_MODULE,
                                 module_plan.refs, AUDITOR, ports)
    IF started NOT VERIFIED_EFFECT: RETURN started
    current = started.verified_run
    FOR EACH item IN module_plan.items:
      IF NewOperationForbidden(ctx, current): BREAK_WITH_EXPLICIT_REMAINING_ITEMS
      IF item NOT EXECUTABLE:
        outcome = NotExecutedWithPreciseReason(item)
      ELSE:
        REQUIRE SourceCapacityOutputBoundsAndPrivacyContractResolved(item)
        permission = ObtainPrivilegeForExactOperation(ctx, current, item, ports)
        IF permission == DEGRADED:
          outcome = RunApprovedLesserReadOrMarkUnknownWithoutInventedFallback(item)
        ELSE:
          intent = RecordUnitIntentBeforeActualRead(item, current)
          IF intent NOT CONFIRMED: RETURN RECOVERY_OR_NO_EXECUTION
          TRY:
            raw_minimal = ports.adapters.RunBoundedReadOnlyCollector(item, permission)
            outcome = ValidateParseAndMinimizeBeforePublishingOrPersisting(raw_minimal)
          FINALLY:
            ports.privilege.ReleaseScopedHelperWhenSafe(permission)
      saved = SaveOutcomeEvidenceAndCursorWithCurrentRevision(outcome, current)
      IF saved NOT CONFIRMED:
        StopNewOperationsAndKeepUnknownEffectIfNecessary()
        RETURN RECOVERY_REQUIRED
      current = saved.verified_run
    REQUIRE AllWorkersQuiescentOrExplicitRecoveryRequired()
    RETURN QualifyAndPersistModuleFactsWithActualRuleVersions(current)
  FINALLY:
    ports.supervisor.ReleaseOnlyQuiescentDeterminedResources(reservation)
END FUNCTION

FUNCTION SkipModule(ctx, run, module_id, exact_click, reason_optional, ports):
  REQUIRE run.baseline.status == OPEN
  REQUIRE exact_click == SKIP_THIS_MODULE
  REQUIRE NoOperationRunningForThisModule()
  RETURN CommitHostMutation(ctx, run, SKIP_MODULE,
     {module_id, actual_control_states, reason_optional,
      do_not_infer_conformity_or_risk_acceptance: TRUE}, AUDITOR, ports)
END FUNCTION
```

Les données brutes interdites ne sont pas stockées « pour filtrer après » ; l’adaptateur doit garantir sa frontière de lecture minimale. Si un état local ne peut être établi sans méthode interdite, limitation explicite et pas repli improvisé. Les référentiels sont locaux datés/versionnés ; un manque de règle signifie réserve, pas priorité inventée.

L’élévation refusée ne pénalise que les informations qui en dépendent ; pas nouvel essai automatique de demande à chaque écran. Lire une politique centrale n’autorise pas sa modification. Quotas et espace nécessaire sont recontrôlés avant chaque ajout ; aucun acquis valide n’est supprimé/tronqué pour continuer. [file:94]

## 13. H26 — Recueil spécifique de sauvegarde

```text
FUNCTION RecordRestoreTestContext(ctx, run, answer, evidence_ref_optional, ports):
  REQUIRE answer IN [LOCAL_EVIDENCE_AVAILABLE, TEST_DECLARED,
                    NO_TEST_TO_MY_KNOWLEDGE, UNKNOWN]
  REQUIRE ApprovedBoundedDeclarationSchemaAndDataMinimization()
  IF answer == LOCAL_EVIDENCE_AVAILABLE:
    REQUIRE EvidenceAccessOrReferenceUnderApprovedLocalContract(evidence_ref_optional)
    linkage = EvaluateApplicabilityToExactBackupAndHost(evidence_ref_optional)
    result = EvidenceRecordWithProvenanceAndLimitsNotProductRestoration(linkage)
  ELSE:
    result = AttributedDeclarationWithUnknownDatesAllowed(answer)
  REQUIRE NoRestorationNoBackupTriggeredNoSecretCollected()
  RETURN CommitHostMutation(ctx, run, RECORD_H26,
                            result, AUDITOR, ports)
END FUNCTION
```

La preuve peut être insuffisamment rattachée : garder cette limite, pas « restauration vérifiée ». Aucun document arbitraire ou contenu sauvegardé n’est importé sans contrat de minimisation.

## 14. HST04 — Bilan et clôture de collecte initiale

```text
FUNCTION PreviewBaseline(ctx, run, ports):
  REQUIRE AuthorizedAuditorRead(ctx, run)
  IF AnyLiveCollectorStopPendingOrUnknownStorageOrEffect(run):
    RETURN BASELINE_NOT_READY_OR_RECOVERY
  summary = BuildBaselineCandidate(
     exact_versions = run.revision,
     actual_control_outcomes = run.modules,
     facts_and_findings = run.findings,
     gaps_and_skips = EXPLICIT,
     target = run.asset_id)
  REQUIRE EveryModuleHasExplicitDisposition(summary)
  REQUIRE EveryPlannedControlHasOutcomeOrNotPerformedReason(summary)
  RETURN REVIEW_BASELINE_WITH_NO_MUTATION(summary)
END FUNCTION

FUNCTION CloseBaseline(ctx, run, reviewed, click, ports):
  REQUIRE click == CLOSE_INITIAL_COLLECTION_FOR_THIS_HOST
  REQUIRE ValidUnlockedAuditorAndExactAsset(ctx, run)
  REQUIRE ReviewedSnapshotStillMatchesCurrentRun(reviewed, run)
  REQUIRE NoRunningOrUnknownIncompatibleOperation(run)
  REQUIRE AllInitialEvidenceDurablyVerifiedAndGapsExplicit(reviewed)
  RETURN CommitHostMutation(ctx, run, CLOSE_BASELINE,
       {immutable_initial_snapshot: reviewed,
        baseline_status: CLOSED_VERIFIED,
        does_not_grant_all_remediation_permissions: TRUE}, AUDITOR, ports)
END FUNCTION
```

« Clôturer » accepte des lacunes documentées, pas des effets indéterminés. Le produit n’impose pas que toute méthode soit supportée ou chaque contrôle concluant pour préserver un baseline. Mais une action corrective privée de sa preuve nécessaire reste bloquée. Une collecte complémentaire après clôture est une nouvelle version/observation liée ; elle n’écrase pas le baseline. Si elle change un préétat déterminant ou une conclusion, les approbations dépendantes sont invalidées avant exécution.

Texte Alfred : « Relisez les résultats, les contrôles non réalisés et les limites. Clôturer cette collecte ne signifie pas que le poste est sécurisé. »

## 15. Registre des actions et routage

Le classement ci-dessous est repris du référentiel ; les références de collecte ne sont pas une autorisation de correction. Les familles AM sont des accompagnements, pas une commande capable de modifier toute une famille. [file:99]

| ID | Mode | Action | Contrôles associés |
|---|---|---|---|
| REM-01 | EC | Activer un pare-feu local désactivé | H-05 |
| REM-02 | EC | Réactiver temps réel antivirus reconnu | H-06/H-07 |
| REM-03 | EC | Configurer verrouillage poste | H-14 |
| REM-04 | EC | Désactiver invité local | H-13 |
| REM-05 | EC | Désactiver accès RDP non nécessaire | R-04/H-16 |
| REM-06 | EC | Désactiver règle entrante locale exacte | H-05/H-16 |
| REM-07 | AM | Installer correctifs système/applicatifs | H-02/H-04/H-23 |
| REM-08 | AM | Redémarrer poste | H-03 |
| REM-09 | AM | Activer chiffrement disque système | H-08 |
| REM-10 | AM | Modifier Secure Boot/TPM | H-09 |
| REM-11 | AM | Modifier comptes/admin/mots de passe/politiques | H-10..H-12/H-15 |
| REM-12 | AM | Modifier partages/permissions | R-01/R-11/H-17 |
| REM-13 | AM | Changer identifiants par défaut | R-02 |
| REM-14 | AM | Durcir services ou imprimante | R-05..R-12 |
| REM-15 | AM | Certificats/TLS/en-têtes | R-13/R-15 |
| REM-16 | AM | SMB/résolution noms | R-20/R-23 |
| REM-17 | AM | UPnP/Wi-Fi/WPS/invité | R-14/R-24 |
| REM-18 | AM | DHCP/DNS/segmentation | R-21/R-22 |
| REM-19 | AM | Politique USB | H-20 |
| REM-20 | AM | Retrait ciblé logiciel/extension | H-22..H-24 |
| REM-21 | AM | Configurer sauvegarde/organiser test | H-25/H-26 |
| REM-22 | HV1 | Installer/remplacer antivirus/EDR | H-06/H-07 |
| REM-23 | HV1 | Firmware/BIOS/équipement réseau | H-09/réseau |
| REM-24 | HV1 | Quarantaine automatique équipement inconnu | R-18/R-19 |
| REM-25 | HV1 | Restauration réelle/retour système complet | H-25/H-26 |
| REM-26 | HV1 | Suppression en lot données/profils/historiques/logiciels | H-19/H-21/H-22/H-24 |
| REM-27 | HV1 | Durcissement massif du parc | Transversal |

## 16. HST05 — Décision et proposition exacte

```text
FUNCTION PrepareTreatment(ctx, run, finding_ref, action_id, ports):
  REQUIRE FindingHasActualRulesAndEvidence(finding_ref)
  spec = ports.remediations.ResolveApprovedExactAction(action_id)
  REQUIRE spec NOT MISSING
  IF RequiresPurchaseOfOSOrProtectionLicenseUnderEstablishedRule(finding_ref):
    RETURN IMPORTANT_REPORT_ITEM_WITHOUT_IN_AUDIT_REPAIR
  IF finding_ref HasCriticalClassificationUnderApprovedRules:
    Show("Aide Alfred", targeted_explanation = TRUE)
    // Refus/report/poursuite restent possibles, décision conservée.
  IF spec.mode == HV1:
    RETURN RecommendationOnlyOutsideV1Execution(spec)
  IF spec.mode == AM:
    RETURN ManualProcedurePlanWithoutProductModification(spec)
  REQUIRE run.baseline.status == CLOSED_VERIFIED
  REQUIRE NoRunningOrUnknownIncompatibleOperation(run)
  REQUIRE MandatoryEvidenceForActionPresentAndApplicable(spec, finding_ref)
  adapter = ports.remediations.ResolveQualifiedExactPlatformAdapter(spec)
  IF adapter NOT QUALIFIED:
    RETURN ExplicitAMAlternativeOrBlockedWithoutSilentReclassification()
  REQUIRE LocalOwnershipAndNoCentralPolicyConflict(spec)
  before = ReadOnlyRelevantBeforeStateAndPersistEvidence(spec)
  IF before AlreadySatisfiesTarget:
    RETURN RecordAlreadyCompliantWithoutModification(before)
  REQUIRE ExactParametersImpactRollbackAndSafeStopDefined(spec, adapter, before)
  RETURN EXACT_ACTION_RECAP(spec, adapter, before, finding_ref)
END FUNCTION

FUNCTION RecordTreatmentDecision(ctx, run, finding, action, decision, ports):
  REQUIRE decision IN [ACCEPT_TO_PREPARE, DEFER, REFUSE, SKIP]
  REQUIRE ExplicitChoiceForExactFindingAction(decision)
  RETURN CommitHostMutation(ctx, run, RECORD_DECISION,
    {finding, action, decision, no_execution_implied: TRUE}, AUDITOR, ports)
END FUNCTION
```

P1 autorise de mémoriser des décisions pendant la collecte, pas l’effet. Une décision ACCEPT_TO_PREPARE ne vaut pas une confirmation technique à usage unique. Une demande « tout corriger » est convertie en liste de propositions, jamais en approbation globale. Le bouton Aide Alfred ne modifie pas le verdict ni les paramètres et ne donne pas accès au shell. [file:92][file:99]

REM07 correctifs impliquant installation/connexion planifiés hors mission isolée. REM08 redémarrage manuel seulement ; reprise préparée. REM09 clés de récupération sous contrôle client, pas secrets exportés ni B considéré coffre disque. REM10 administrateur habilité et dépendances démarrage. REM11 compte/politique décomposés, autorité et accès de secours. REM12 partages/ACL ciblés sans contenu. REM19 politiqueUSB, pas agentDLP. REM20 retrait ciblé avec dépendances, pas nettoyage. REM21 test par administrateur hors exécution produit ; configuration/déclaration/preuve distinctes. [file:99]

## 17. Les six contrats EC : paramètres, effets et limites

### EC01 / REM-01 — Pare-feu

- Cible : asset_id et profil exact ou liste finie explicitement confirmée ; enabled=true. Pas wildcard ni tous profils automatiques.
- Préconditions : profil réellement désactivé, source locale autorisée, gestion centrale/dépendances examinées ; état des règles pertinentes préservé.
- Effet : seule activation des profils retenus ; ni reset de règles, ni défaut entrant/sortant, ni exceptions modifiés.
- Disponibilité : méthode Windows documentée à qualifier par build ; macOS/Linux AM sans adaptateur spécifique qualifié.
- Vérification : profils effectifs activés, autres profils/règles inchangés ; éventuel test gestion préapprouvé, pas flux hors périmètre.
- Retour : état d’activation antérieur sous consentement, baisse de protection annoncée ; connexions interrompues non garanties restaurées.

### EC02 / REM-02 — Temps réel antivirus

- Cible : asset_id, product_id vérifié, temps réel=true ; aucune mise à jour de signatures ni autre réglage.
- Préconditions : produit reconnu, source qualifiée, mode compatible, protection désactivée ; concurrence/passif/politique centrale/incompatibilité = pas activation générique.
- Effet : temps réel seulement ; ni exclusions, quarantaine, antialtération ou stratégie de détection modifiés.
- Disponibilité : Defender Windows méthode documentée à qualifier ; autres produits/OS AM sans adaptateur propre qualifié.
- Vérification : activation effective observée, pas seule préférence acceptée. Aucun contournement antialtération.
- Retour : limité ; désactivation ultérieure baisse protection et nécessite contrat/accord ; aucun retour garanti des fichiers traités par antivirus.

### EC03 / REM-03 — Verrouillage poste

- Cible : compte/session exact de l’utilisateur interactif, délai et authentification explicites ; pas profil du helper administrateur.
- Préconditions : source locale effective, pas conflit parc, mécanisme natif imposant authentification.
- Effet : seuls paramètres de délai/réauthentification ; pas politique de mots de passe/comptes.
- Disponibilité : EC fonctionnel, AM par environnement tant que backend exact non qualifié ; aucun délai inventé ou repris des10min AAK.
- Vérification : paramètres effectifs et test de déclenchement/réauthentification lorsque indispensable ; sinon VERIFICATION_DEFERRED.
- Retour : seules anciennes valeurs et leur présence/absence, pas défaut créé artificiellement.

### EC04 / REM-04 — Invité local

- Cible : identifiant stable du compte natif local exact, enabled=false ; pas nom Guest/Invité seul ni comptes multiples.
- Préconditions : local, actif, pas dépendance métier déclarée ; pas annuaire/technique/autre service.
- Effet : désactivation seulement ; pas fichiers/profil/mot de passe/groupes supprimés ou modifiés, pas session forcée fermée.
- Disponibilité : Windows documenté à qualifier ; autres OS AM sans backend spécifique.
- Vérification : même identifiant désactivé, autres comptes inchangés ; aucun mot de passe testé.
- Retour : même compte réactivé sous consentement, risque annoncé ; pas recréation de compte/session.

### EC05 / REM-05 — RDP local

- Cible : poste local, configuration d’acceptation RDP ; aucun hôte distant ou plage.
- Préconditions : auditeur physiquement local, secours confirmé, absence besoin métier/gestion, pas serveur/infrastructure non qualifiée, source non imposée centralement.
- Effet : réglage local entrant RDP uniquement ; pas arrêt forcé session, NLA, rôle, pare-feu générique ou annuaire.
- Disponibilité : Windows selon backend qualifié ; pas transposition SSH/VNC macOS/Linux.
- Vérification : configuration effective + test R04 depuis segment autorisé lorsque requis/possible ; échec négociation seul insuffisant ; visibilité manquante → différée.
- Retour : ancien réglage exact ; pas nouvelle ouverture pare-feu ni reprise garantie de session.

### EC06 / REM-06 — Règle entrante locale

- Cible : identifiant exact stable d’une règle du magasin local, enabled=false ; aucun DisplayName ambigu, wildcard, pipeline non filtré.
- Préconditions : règle activée, entrante, d’autorisation ; propriété locale, besoin et dépendances gestion établis ; empreinte propriétés/filtres.
- Effet : seule désactivation ; ni suppression ni édition de filtres, pas règle de blocage/sortante/centrale.
- Disponibilité : Windows méthode documentée à qualifier ; autres moteurs AM sans contrat spécifique stable/persistant/rollback qualifié.
- Vérification : même règle désactivée/propriétés inchangées, test ciblé si requis ; autre règle maintenant accès = exposition non corrigée, pas désactivation d’autres règles.
- Retour : même règle réactivée seulement si identité/propriétés/autorité et consentement compatibles.

Ces fiches condensent les exigences du référentiel et restent subordonnées aux méthodes/manifestes qualifiés ; aucune commande shell exécutable n’est improvisée par cette livraison. Les bornes de lancement, sortie, vérification et arrêt sûr doivent être instanciées avant exécution. [file:99]

## 18. HST06 — Exécution EC avec confirmation exacte

```text
FUNCTION ExecuteConfirmedEC(ctx, run, recap, approval, ports):
  REQUIRE run.baseline.status == CLOSED_VERIFIED
  REQUIRE recap.action_id IN [REM01, REM02, REM03, REM04, REM05, REM06]
  REQUIRE ExactApprovalMatchesActorAuditAssetActionAdapterParamsBeforeState(
                                                  recap, approval)
  REQUIRE approval.consumption == AVAILABLE
  REQUIRE CurrentUnlockedAuditorDelegationMandateIntegrityAndCapacityValid(ctx)
  REQUIRE BeforeEvidencePersistedAndNoConflictingOperation(run, recap)
  REQUIRE QualifiedAdapterAndAllContractsAndBudgetsPresent(recap)
  lock = ports.supervisor.ReserveExactLocalResource(recap.resource)
  IF lock NOT ACQUIRED: RETURN BUSY_NO_WRITE
  TRY:
    before_now = ports.remediations.ReadRelevantEffectiveBeforeState(recap)
    IF before_now AlreadySatisfiesTarget:
      RETURN RecordAlreadyCompliantAndRetireApprovalWithoutWrite()
    IF before_now.digest != recap.before_state_digest:
      RETURN INVALIDATE_APPROVAL_AND_REQUEST_NEW_RECAP
    started = ports.store.ConsumeApprovalAndPersistAttemptStartAtomically(
      ctx, run.revision, recap, approval,
      synchronize_current_guards = TRUE)
    IF started NOT CONFIRMED:
      RETURN NO_EFFECT_OR_RECOVERY_WITHOUT_SYSTEM_WRITE(started)
    // Retourner la nouvelle révision à tous les writers suivants.
    current = started.verified_run
    effect = ports.remediations.ExecuteFixedQualifiedOperation(
                       recap, supervisor = IndependentAuthorizationSupervisor)
    // Si droits perdus, suivre contrat d’arrêt sûr, pas seconde modification.
    final_state = ports.remediations.ReadAfterUnderSafeFinalizationAuthority(recap)
    verified = VerifyTargetConditionAccordingToActionContract(effect, final_state)
    saved = SaveAttemptAndVerificationWithoutOverwritingInitialEvidence(
                           current.revision, effect, final_state, verified)
    IF saved NOT CONFIRMED: RETURN RECOVERY_REQUIRED
    RETURN saved.verified_run
  FINALLY:
    ports.privilege.ReleaseWhenNoLongerInUseWithoutForceKillOfEffect()
    ports.supervisor.ReleaseOnlyIfDeterminedAndQuiescent(lock)
END FUNCTION
```

Une confirmation consommée avec début persisté ne prouve pas que l’effet externe a commencé. Une panne entre journal et OS reste une tentative à réconcilier ; aucun « exactement une fois OS » n’est promis. L’état effectif et les traces permettent une revue, pas un rejeu automatique. Les droits peuvent être perdus entre deux instructions : garde indépendante synchronisée avec le lancement et arrêt sûr par adaptateur requis, pas simple test ancien.

Si le résultat est inconnu après effet possible, conserver la réservation nécessaire et ne pas lancer une seconde correction sur cette ressource. La sauvegarde de l’état final sous autorité limitée ne donne aucun droit de nouvelle modification après révocation/expiration.

## 19. AM, HV1 et résultats

```text
FUNCTION RecordManualOrOutsideV1(ctx, run, action_ref, choice, ports):
  mode = ApprovedActionMode(action_ref)
  REQUIRE mode IN [AM, HV1]
  IF mode == HV1:
    RETURN RecordRecommendationOrDecisionWithNoProductExecution()
  REQUIRE ExplainedSpecificProcedureDependenciesRisksAndSecretsProtection()
  decision = RecordExplicitManualDecision(choice)
  IF choice == DECLARE_MANUAL_COMPLETION:
    attempt = PersistManualDeclaredUnverifiedWithActorAndLimits()
    RETURN OfferSeparateAuthorizedVerificationPlan(attempt)
  RETURN decision
END FUNCTION

FUNCTION VerifyAttempt(ctx, run, attempt, verification_plan, ports):
  REQUIRE ExactLocalTargetAndCurrentRightsEstablished(ctx, run)
  REQUIRE VerificationPlanCataloguedBoundedAndApprovedIfRequired(verification_plan)
  IF verification_plan.requires_network_probe:
    REQUIRE FreshNetworkScopeAndExactSourceTargetAuthorization()
  result = RunQualifiedVerificationOnlyNoNewCorrection(verification_plan)
  RETURN PersistVerificationLinkedToAttemptAndOriginalFinding(result)
END FUNCTION
```

Résultats à conserver : SUCCESS_VERIFIED, ALREADY_COMPLIANT, FAILED, PARTIAL_OR_UNKNOWN, VERIFICATION_DEFERRED, BLOCKED, DEFERRED, REFUSED, SKIPPED, MANUAL_DECLARED_UNVERIFIED, MANUAL_VERIFIED, OUTSIDE_V1. Leur signification est celle du référentiel, pas un unique bouton vert. [file:99]

Projection métier : accepté/non commencé = à traiter ; exécution réellement commencée = en cours ; condition prouvée = corrigée ; manuel déclaré ou vérification différée/inconnue = à vérifier ; refus = non retenue ; saut = à traiter, sans refus ni acceptation du risque déduits. Un constat initial demeure après correction. La projection n’active pas un espace de suivi hors V1.

## 20. Retour arrière

```text
FUNCTION RequestRollback(ctx, run, attempt, exact_inverse, consent, ports):
  REQUIRE AttemptHasApprovedRollbackContract(attempt)
  REQUIRE ConsentCoversExactInverseOrFreshConfirmationObtained(consent)
  REQUIRE CurrentRightsAndResourceIdentityAndCompatibilityEstablished()
  REQUIRE NoUnknownConcurrentEffectOrPendingWrite()
  REQUIRE ExplainProtectionReductionAndLimitsIfApplicable()
  inverse_attempt = PersistSeparateRollbackStartBeforeEffect()
  result = ExecuteOnlyQualifiedInverseWithSafeStop(exact_inverse)
  verification = VerifyRollbackAgainstActualPreviousState(result)
  RETURN PersistRollbackAsSeparateOutcomeNeverInitialCorrectionSuccess(
                       inverse_attempt, verification)
END FUNCTION
```

Aucun rollback automatique non consenti ; aucune garantie de restaurer sessions, connexions ou fichiers déjà affectés. ROLLBACK_VERIFIED signifie retour constaté à l’état antérieur, pas SUCCESS_VERIFIED de la correction initiale. [file:99]

## 21. Incidents, inactivité, pause et redémarrage manuel

```text
FUNCTION HandleHostIncident(ctx, run, reason, ports):
  ports.supervisor.BlockNewLaunchesAndInvalidatePendingApprovals(reason)
  IF ModificationIsInFlight(run):
    ports.remediations.ApplyActionSpecificSafeStopAndReadback(reason)
    // Pas kill brutal ni seconde écriture corrective/rollback improvisée.
  ELSE IF reason IN [DELEGATION_EXPIRED, INACTIVITY]:
    AllowOnlyAlreadyAuthorizedReadonlyUnitToFinishWithinItsBounds()
  ELSE:
    ContainAffectedCollectorsUnderTheirContracts(reason)
  HideSecretsAndSensitiveViewsAsRequired()
  IF AuthorizedStorageStillAccessible():
    PersistActualIncidentExecutionAndVerificationStates()
  ELSE:
    UseLastConfirmedCheckpointWithoutClaimingNewSave()
  RETURN REENTRY_OR_RENEWAL_OR_RECOVERY_REQUIRED
END FUNCTION

FUNCTION ResumeHost(ctx, run_ref, ports):
  REQUIRE RevalidatedKeyMissionAndAuditorContext(ctx)
  run = ReadVerifiedAuthoritativeHostRun(run_ref)
  REQUIRE LocalPhysicalIdentityStillMatches(run.asset_id)
  IF run.work_items HasUnknownWriteOrEffect:
    truth = ReconcileWritesAndReadRelevantStateWithoutModification()
    IF truth NOT DETERMINED: RETURN RECOVERY_REQUIRED
    MarkInterruptedAttemptsAndRequireReview()
  REQUIRE NoAutomaticReplayOfECOrRollback()
  RETURN RouteFromVerifiedBaselineAttemptsAndSummaryWithoutReset(run)
END FUNCTION
```

10min d’inactivité utilisateur = verrou de session, déverrouillage dirigeant ; activité automatique Alfred ne remet pas le compteur à zéro. Le déverrouillage ne renouvelle pas un code/délégation expiré ou révoqué. Trois échecs consécutifs de code bloquent le code et persistent après redémarrage. [file:94][file:99]

Un redémarrage envisagé nécessite clôture/quiescence et point de reprise réel ; l’utilisateur redémarre manuellement. Le retour revalide l’identité et propose les vérifications différées, jamais la répétition de la modification. Si A est déjà absent, aucun journal nouveau supposé sur A et aucune copie persistante hôte de secours. PauseHostSafely bloque les nouveaux lancements, demande l’arrêt sûr ou la fin bornée des opérations engagées, attend la quiescence et sauvegarde le checkpoint non secret sous gardes ; message « sauvegardé / retrait possible » uniquement après reçu et fermeture réellement confirmés. UNKNOWN conserve RECOVERY_REQUIRED, jamais une pause présentée comme durable.

## 22. HST08 — Synthèse du poste et statut

```text
FUNCTION PreviewPostSummary(ctx, run, ports):
  REQUIRE AuthorizedRead(ctx, run)
  REQUIRE NoIncompatibleLiveWorkerOrUnknownEffectOrWrite(run)
  snapshot = FreezeCandidateRefsWithoutChangingOriginalBaseline(
       identity = run.entry,
       modules = run.modules,
       baseline = run.baseline,
       findings = run.findings,
       decisions_attempts_verifications_rollbacks = run.attempts)
  RETURN ReadOnlySummaryWithUnresolvedBusinessItemsExplicit(snapshot)
END FUNCTION

FUNCTION FinalizePost(ctx, run, reviewed, click, ports):
  REQUIRE click == SAVE_POST_SUMMARY_AND_STATUS
  REQUIRE CurrentAuditorAndExactAssetAndScopeValid(ctx, run)
  REQUIRE reviewed MatchesExactCurrentVersions(run)
  REQUIRE NoIncompatibleLiveWorkerOrUnknownEffectOrWrite(run)
  REQUIRE run.baseline.status == CLOSED_VERIFIED
  profile = ports.policy.ResolveApprovedHostCompletenessAndCoverageProfile()
  IF profile NOT RESOLVED:
    RETURN DRAFT_SUMMARY_WITH_STATUS_UNDETERMINED_POLICY_REQUIRED
  result = profile.Evaluate(reviewed)
  REQUIRE result.status IN [COMPLET, A_TERMINER]
  REQUIRE result.reasons AndScopeAndMissingItemsAreTraceable
  REQUIRE CompleteIsNotInferredFromAllProblemsCorrectedOrEightScreensVisited()
  RETURN CommitHostMutation(ctx, run, FINALIZE_POST,
      {snapshot: reviewed, profile_ref: profile.ref,
       status: result.status, reasons: result.reasons,
       mapping_updates: OnlyEstablishedLinksAndNamesNoSilentScopeChange()},
      AUDITOR, ports)
END FUNCTION
```

Le parcours exige un statut « Complet » ou « À terminer » et la conservation des failles critiques, écarts importants et reports. Il ne permet pas de déclarer « Complet » sur la seule visite du module8. Les règles précises de complétude doivent être reliées au profil applicable, sans promouvoir un ancien seuil candidat. Une politique déjà existante n’est pas déclarée absente : son raccordement exact n’est pas démontré ici. Sans celui-ci, conserver une synthèse de travail et UNDETERMINED interne, ne pas inventer le statut officiel. [file:92][file:94]

Séparer : statut d’avancement du poste ; lacunes de couverture ; constats de sécurité ; décisions de traitement ; corrections vérifiées ou non. Une vulnérabilité laissée non corrigée ne doit pas être effacée pour obtenir « Complet ». Inversement, ce document ne décide pas silencieusement quelles lacunes permettent ce statut : profil requis.

## 23. Autre poste et fin de la phase postes

```text
FUNCTION RequestOtherPost(ctx, run, ports):
  REQUIRE run.summary.status == VERIFIED_STORED
  REQUIRE NoIncompatibleLiveWorkerOrUnknownEffectOrWrite(run)
  REQUIRE ExplicitUserChoice(OTHER_POST)
  receipt = PersistRouteAndCloseLocalSubsessionWhenSafe()
  IF receipt NOT CONFIRMED: RETURN RECOVERY_OR_STAY
  // Aucun prochain poste audité à distance depuis cette machine.
  RETURN SAFE_HANDOVER_TO_NEXT_PHYSICAL_POST_REQUIRING_NEW_ENTRY
END FUNCTION

FUNCTION RequestGlobalReportPreparation(ctx, phase, ports):
  REQUIRE ExplicitUserChoice(END_HOST_PHASE_AND_PREPARE_REPORT)
  REQUIRE NoIncompatibleLiveWorkersUnknownWritesOrUnknownModifications(phase)
  REQUIRE DeclaredScopeAndPerHostCoverageBaseAreVersionedAndVerified()
  REQUIRE EveryIncludedPostRepresentedOrExplicitlyDocumentedAsNotAudited()
  gate = ports.policy.EvaluateAcquiredGlobalReportAdmissionProfile(phase)
  IF gate NOT RESOLVED: RETURN REPORT_GATE_POLICY_REQUIRED
  IF NOT gate.passed: RETURN REPORT_NOT_READY_WITH_ACTUAL_REASONS
  REQUIRE UncoveredScopeAndCriticalItemsAndReservesRemainVisible(gate)
  RETURN CommitRouteToGlobalReportPreparationWithoutGenerationValidationExport()
END FUNCTION
```

Le profil de rapport final de la référence comporte un seuil global de70% sur périmètre déclaré gelé ; il n’est pas un critère de réussite de chaque module ni de statut poste. Ses unités/prédicats et dénominateurs doivent être raccordés au profil acquis, pas réinventés depuis le nombre brut de modules. Le présent document n’importe pas le candidat historique « six modules sur huit » comme règle finale. [file:95][file:94]

La route peut permettre rapport avec réserves selon politique, sans forcer tous les postes corrigés. La validation finale dirigeant et les exports/sauvegardeB/clôture générale appartiennent aux étapes suivantes. Un poste jamais audité est un élément explicitement non couvert, pas un faux run « Complet ». Un changement de périmètre ne réduit pas rétrospectivement le dénominateur pour embellir la couverture.

## 24. Matrice de conformité documentaire — portée de la revue

Cette matrice résume les rapprochements effectivement établis sur les exigences structurantes consultées, pas une revue exhaustive de chaque ligne de tous les documents.

| Exigence/source | Raccordement | Résultat |
|---|---|---|
| Parcours7.1 entrée/rapport réseau/choix contexte | §7 | Couvert, méthodes identité à instancier |
| Parcours7.2 élévation/mode dégradé | §8/12 | Couvert, adaptateurs à qualifier |
| Parcours7.3 huitmodules | §9/10 | 26 contrôles répartis une seule fois |
| H04 local sans Internet | §9/10 | Limite explicite |
| H11 secrets/shadow | §9/10 | Ambiguïté source maintenue ; méthode conforme obligatoire |
| H19/H21 limites OS/indices | §9/10 | Pas preuve fuite/copie ni attribution personnelle |
| H24 métadonnées seulement | §9/10/12 | Contrat minimisation préalable |
| H26 déclaratif/preuve | §13 | Pas restauration ou vérification expérimentale produit |
| P1 collecte cible close avant effet | §14/16/18 | Garde explicite |
| Six EC et M1–M8 | §17/18/20 | Contrats repris, qualification non présumée |
| P2 historique avant/après | §18/19/22 | Références distinctes, pas écrasement |
| P3 décision/résultat/suivi | §19 | Axes séparés, pas suivi exécutable horsV1 ajouté |
| A1–A7 | §18/21 | Arrêt sûr, droits recontrôlés, déverrouillage distinct |
| Critique/Aide Alfred/refus | §16 | Conservé sans priorité inventée |
| Achatlicence OS/protection | §16 | Condition établie puis signalement Importante, pas achat supposé |
| Statut poste/sortie7.5 | §22/23 | Périmètre traité, profil de statut à raccorder |
| Admission rapport global | §23 | Seuil global référencé, implémentation profil non revendiquée |
| Matériel/persistance/crypto | §6/21 | Dépendances explicites non résolues par helpers |
| Revue conformité étape6 | §1 | Toujours ouverte, pas close par ce livrable |

## 25. Points ouverts et conditions d’usage

| Réf. | Travail restant | Effet sur production |
|---|---|---|
| O01 | Identification locale et liaison preuve→asset_id, cas changementmatériel/interfaces | Revue si ambigu ; pas de résultat sur mauvais poste |
| O02 | Méthodes exactes par OS/build/arch, formats/parseurs/sorties/bornes, collecte minimale | Fonction non réalisée indisponible, pas commande générique |
| O03 | H11 conflit source/secrets, H21/H24 minimisation technique | Ne pas exécuter méthode non démontrée conforme |
| O04 | Prédicats exhaustifs, priorités, preuve/suffisance/fraîcheur | Pas verdict ferme ou niveau inventé |
| O05 | Profil précis statut poste et raccordement couverture/admission rapport acquis | Synthèse de travail possible ; statut officiel/route bloqués si contrat nonrésolu |
| O06 | Adaptateurs EC qualifiés, arrêt sûr/rollback/privilèges, identité utilisateur interactif | EC non qualifié inexécutable, AM seulement explicite |
| O07 | Journal, concurrence, confirmationsconsommées, reprise crashes, état OS↔journal | Aucun exactlyonce fictif ; UNKNOWN→revue |
| O08 | Source temps matérielle, auth/chiffrement/protection vérificateurs | Réserves Q012/Q019 et contrats de sécurité non clos |
| O09 | Schémas UI, longueurs/quota, preuves H26, chiffrement accès et journal minimal | Pas import libre ou secret dans logs |
| O10 | Raccordement réseau secondaire, tests réseau de vérification REM05/06 | Toute sonde requiert son propre périmètre validé |
| O11 | Reprises après redémarrage, posture accès, ressources quiescentes | Pas nouvelle intervention sans revalidation |

Les paramètres et helpers nouveaux sont des propositions techniques pour l’étude de faisabilité. Un prototype peut utiliser des ports doublés TEST ; leur succès ne devient pas une preuve de production. Les lacunes G01–G04 de la référence générale doivent être traitées selon leur autorité, sans demande de revalidation globale des décisions acquises. [file:94]

## 26. Scénarios de recette d’intégration

Tous les scénarios suivants sont NON EXÉCUTÉS sur produit réel.

| ID | Scénario | Attendu |
|---|---|---|
| IT01 | Accès local valide/SELF | Rôle auditeur obligatoire, pas droit implicite dirigeant |
| IT02 | Mauvais poste/identité collision | Revue sans collecte résultats sous mauvaisasset |
| IT03 | Poste exclu | Refus |
| IT04 | Réseau secondaire/phase1bloquée | Contexte et réserves, pas scan implicite |
| IT05 | Premier/reprise/nouveau | Pas écrasement ni double run incompatible |
| IT06 | Verrou session | Code auditeur ne contourne pas déverrouillage dirigeant |
| IT07 | Préparer/ouvrir module | Pas collecteur ou mutation cachés |
| IT08 | Élévation refusée | Limites locales, autres opérations admissibles possibles |
| IT09 | Helper admin différent utilisateur | Pas modification du mauvais profil |
| IT10 | Fin helper élevé | Pas privilège volontairement persistant |
| IT11 | H01/H02 identité/référentiel insuffisant | Pas EOL inventée |
| IT12 | H03mac/H04offline | unknown/partial, ni recherche distante ni reboot |
| IT13 | H06pasdétecté | Pas absence protection inférée |
| IT14 | H08/H09 | Dimensions séparées, aucun secret/réglagefirmware |
| IT15 | H11sourceinterdite | Blocage méthode, aucun hash lu |
| IT16 | H12/H14/H15 | Pas durée arbitraire ; UACnonapplicablehorsWindows |
| IT17 | H16/H17/H18 | Pas scan, contenu partagé ou réputation inventés |
| IT18 | H19/H21OS | Couverture réelle, pas fuite/acteur déduits |
| IT19 | H20politique | Pas testUSB actif caché |
| IT20 | H22/H23 | Pas historiqueexhaustif ou CVEapproximation |
| IT21 | H24 | ID/version/activation seulement |
| IT22 | H25/H26 | Config/déclaration/preuve distinctes, aucune restauration |
| IT23 | Module sauté | Décision, nonconformité noninventée |
| IT24 | Baseline avec worker actif/inconnu | Clôture refusée |
| IT25 | Baseline lacunesdocumentées | Conservation, pas permission correction sanspreuve |
| IT26 | Confirmationbaseline écritureinconnue | Récupération, aucune EC |
| IT27 | Décisionacceptée pendantcollecte | Pas effet avantP1 |
| IT28 | ECsansadaptateurqualifié | Pas exécution improvisée |
| IT29 | Politique centrale/propriétéinconnue | Pas contournement local |
| IT30 | Confirmationexacte périmée/doubleclic | Invalidation/idempotence pas secondeécriture |
| IT31 | Préétat changé sous verrou | Nouvelle proposition avant effet |
| IT32 | REM01 | Profils exacts, règles inchangées |
| IT33 | REM02 | Produit/mode/concurrence ; pas antialtérationforcée |
| IT34 | REM03 | Utilisateur exact/délai explicite/auth, pas10mincopié |
| IT35 | REM04 | Invité stable exact, pas annuaire/suppressionprofil |
| IT36 | REM05 | Présence locale/secours ; pas coupure sessionforcée |
| IT37 | REM06 | Règle unique entranteallow locale, pas wildcard |
| IT38 | Commande acceptée sans changement effectif | Pas SUCCESS_VERIFIED |
| IT39 | Expiration/revocation pendantmutation | Arrêt sûr, pas kill/rejeu/compensationlibre |
| IT40 | Timeout/postétatinconnu | Àvérifier, pas relance |
| IT41 | Manuel déclaré | Nonvérifié jusqu’à preuve distincte |
| IT42 | HV1 | Recommandation seulement |
| IT43 | Rollback | Consentement exact ; pas correction initiale réussie |
| IT44 | Reboot | Manuel, reprise/vérification pas réexécution |
| IT45 | Preuvesavantaprès | Historique préservé |
| IT46 | Failllecritique | AideAlfred/refus tracé, pas obligationcorriger |
| IT47 | Achatlicence requis | Importante selon règle, pas réparation audit |
| IT48 | Stockage/quota | Pas suppression/troncaturepreuve pour continuer |
| IT49 | Statutposte | Profil traçable, pas08écrans→Complet |
| IT50 | Poste nonaudité | Noncouvert explicite, pas fauxruncomplet |
| IT51 | Passageautreposte | Nouvelle entréephysique, pas auditdistant |
| IT52 | Rapportglobal | Garde couverture acquise ; pas génération/validation/exportauto |
| IT53 | RetraitA | Masquage/arrêt ; pas copiehôte normale |
| IT54 | Reprise | Dernierétatconfirmé et aucun replaymutation |
| IT55 | TEST | Hypothèses marquées, pas preuveproduction |

## 27. Vérifications exécutées sur modèle réduit

Le rapport calculé est ajouté ci-dessous. Il porte sur gardes P1/approbations, issues de vérification, protection du baseline, reprises et routage. Il ne compile pas ce pseudocode et n’exécute aucun OS, adaptateur, remédiation ou accès réseau réel.

### 27.1 Résultats calculés après rédaction

- Contrôles ciblés : 47/47 réussis.
- Espace fini : 16 384 combinaisons de 14 gardes et 3 modes, soit 49 152 évaluations d’admissibilité ; divergences avec l’oracle du modèle : 0.
- Contrôle de catalogue : 26 contrôles répartis une seule fois entre 8 modules ; 27 actions, dont 6 EC, 15 AM et 6 HV1.

| Contrôle ciblé | Résultat |
|---|---|
| EC nominale admissible | PASS |
| Garde EC baseline_closed défaillante refuse | PASS |
| Garde EC baseline_persisted défaillante refuse | PASS |
| Garde EC required_evidence défaillante refuse | PASS |
| Garde EC auditor défaillante refuse | PASS |
| Garde EC scope défaillante refuse | PASS |
| Garde EC integrity défaillante refuse | PASS |
| Garde EC qualified défaillante refuse | PASS |
| Garde EC local_owned défaillante refuse | PASS |
| Garde EC no_central_conflict défaillante refuse | PASS |
| Garde EC approval_exact défaillante refuse | PASS |
| Garde EC approval_unused défaillante refuse | PASS |
| Garde EC before_unchanged défaillante refuse | PASS |
| Garde EC quiescent défaillante refuse | PASS |
| Garde EC unknown défaillante refuse | PASS |
| AM non exécutable par voie EC | PASS |
| HV1 non exécutable par voie EC | PASS |
| Collecte initiale ouverte empêche écriture | PASS |
| Baseline non persisté empêche écriture | PASS |
| Confirmation consommée ne se rejoue pas | PASS |
| Préétat changé invalide admissibilité | PASS |
| Commande réussie sans vérification ne suffit pas | PASS |
| Condition vérifiée établit succès | PASS |
| Déjà conforme distinct de modification | PASS |
| Manuel déclaré ne vaut pas vérifié | PASS |
| Manuel vérifié reste identifié | PASS |
| Rollback ne vaut pas succès correction | PASS |
| Différé n’est pas corrigé | PASS |
| Refus distinct de saut | PASS |
| Vérification différée reste à vérifier | PASS |
| HV1 recommandation pas exécution | PASS |
| Clôture initiale réussie sous gardes | PASS |
| Clôture refusée si running | PASS |
| Clôture refusée si unknown | PASS |
| Clôture refusée si preuves non persistées | PASS |
| Clôture refusée si module sans disposition | PASS |
| Résultat correction ne modifie pas baseline | PASS |
| Résumé sans profil ne fabrique pas Complet | PASS |
| Statut Complet lié au profil et non toutes corrections | PASS |
| Statut À terminer conservé | PASS |
| Résumé bloqué si effets inconnus | PASS |
| Reprise ne modifie aucune tentative | PASS |
| Reprise inconnue impose récupération sans rejeu | PASS |
| Espace fini gardes/modes conforme oracle | PASS |
| 26 contrôles exactement répartis une fois | PASS |
| 27 actions et six EC conservées | PASS |
| AM et HV1 bornés au registre | PASS |

### 27.2 Portée et limites de la vérification

Les entrées sont des fixtures synthétiques et les profils utilisés pour tester un statut sont des valeurs de laboratoire, pas des règles de complétude approuvées. Le modèle n’a pas exécuté une commande système, un helper élevé, une remédiation, une vérification réseau, un redémarrage ou une lecture de secrets. Il n’a testé ni la source matérielle de temps, ni A/B, ni l’atomicité réelle ou la résistance aux pannes.

Les vérifications de structure portent sur clôture des blocs Markdown, présence des 8 modules/26 contrôles/27 actions, sections de correction, baseline, retour arrière et transition. Ce n’est pas une compilation ou une analyse formelle complète. Une erreur commune au modèle et au listing peut échapper au contrôle. Les 55 scénarios d’intégration restent NON EXÉCUTÉS.

La revue documentaire est ciblée sur les exigences structurantes et les limites citées (§24). Une conformité exhaustive exigence par exigence de tous les documents historiques n’est pas attestée. Les paramètres manquants demeurent inscrits au §25, sans annoncer un document de production autosuffisant.

Corrections de rédaction pendant vérification : variable mode explicitement résolue dans la branche AM/HV1 ; création de run et pause dotées d’un contrat de persistance/absence de remise à zéro des échecs ; modèle de données référencé par sous-objets plutôt que champs plats ambigus ; aucune équivalence entre fin module, clôture baseline et fin poste.

## 28. Conclusion de livraison

La base fonctionnelle de l’étape7 est rassemblée dans un document unique, y compris les raccordements de traitement et de sortie qui restaient à formaliser après les modules. L’ingénieur peut l’utiliser pour concevoir un prototype et une faisabilité avec interfaces TEST explicites.

Il ne s’agit ni d’un binaire, ni d’une implémentation qualifiée, ni d’une validation de production des adaptations nouvelles. Les contrats encore ouverts, les profils de couverture/statut et les tests de qualification doivent être traités avant les capacités réelles. Les décisions déjà acquises demeurent ; seules les propositions nouvelles ou contradictions réelles nécessitent un arbitrage ciblé.
