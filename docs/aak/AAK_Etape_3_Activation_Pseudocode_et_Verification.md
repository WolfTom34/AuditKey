# Alliance Audit Key — Pseudocode consolidé de l’étape 3 : activation

Version de travail 0.1 — 29 octobre 2026

## 1. Objet, statut et frontière

**Document de consolidation fonctionnelle : relu, mais non gelé et non qualifié pour la production.**

Le document couvre l’entrée dans l’application locale, la prise en charge d’une mission préparée, le rapprochement de l’Envelope ID, la première activation et les entrées ultérieures. Il s’arrête à la remise du contexte à l’étape 4 ou au parcours de reprise approprié. Il ne développe pas la présentation, les déclarations, les scans, les corrections ou les exports.

Le parcours prévoit insertion de la clé, lancement, vérification de la clé et des éléments contractuels, saisie de l’information contractuelle, puis ouverture de la session. Il sépare cette information de la licence et des accès utilisateur. [file:20]

Autorité documentaire : parcours V3 pour l’expérience, complété par les décisions explicites de cette conversation. Les anciennes fonctions `EnsureActivationCompleted` et `RunAudit` ne remplacent pas cette consolidation ; leur existence textuelle ne démontre pas leurs sous-contrats. [file:21]

L’option B est retenue : commande et préparation sont externes. Le matériel et l’horloge (Q-012), ainsi que le protocole de persistance réel (Q-019), sont reportés pour le test de faisabilité. Le report ne crée ni reconnaissance matérielle de secours ni garantie de durabilité en production.

Le listing ci-dessous est une orchestration fonctionnelle à interfaces explicites. Les nouveaux noms, types, versions de lecture et références de tentative sont des propositions de traduction technique ; ils ne sont pas présentés comme un schéma de stockage déjà approuvé. Aucun fichier du projet n’a été modifié.

## 2. Décisions acquises et traçabilité

| Référence | Décision retenue | Application |
|---|---|---|
| Option B | Application locale ; système amont externe | Contrats de mission préparée, pas de site de commande |
| Q-013 | Une mission courante sur A, sans import manuel initial | E3-02 |
| Q-014 | L’élément saisi est le DocuSign Envelope ID | E3-03 |
| Q-015 | Retrait des espaces ASCII U+0020 extérieurs ; casse ASCII ignorée ; pas de correction interne ; nouvelle saisie sans blocage définitif | E3-03 |
| Q-016, volet date | Aucune date limite spécifique de première activation | E3-01/E3-04 ; ne supprime pas les autres validités |
| Q-017 | Première activation distincte de la reprise ; codes si créés ; sinon reprise limitée par Envelope ID | E3-05 |
| PG-030 | Préparation d’activation sans droits d’audit | E3-04 |
| Q-018 | Activation initiale unique ; réussite après confirmation durable ; incertitude réconciliée | E3-04/E3-06 |
| Q-019 | Protocole réel de stockage reporté pour la faisabilité | Interface DEP-STORAGE |
| Q-012 | Sélection et qualification du matériel/horloge reportées | Interface DEP-KEY |

Les détails « mission suspendue/annulée » et la totalité de la politique de licence n’ont pas été explicitement validés par la seule réponse « aucune date limite ». Le contrôle de droit reste donc un contrat externe non entièrement instancié, jamais un succès implicite.

## 3. Invariants

1. Une seule mission courante ; zéro ou plusieurs missions empêchent l’entrée nominale.
2. La mission, la clé, les contrôles et l’activation concernent le même audit et le même contexte de lancement.
3. L’absence d’un fichier d’activation ne prouve pas une première utilisation : l’état initial doit être vérifiable.
4. L’Envelope ID est un rapprochement contractuel, pas une preuve d’identité personnelle ni une clé de déchiffrement.
5. Le code dirigeant n’est pas exigé avant sa création. Le parcours place cette création dans les déclarations, après la présentation. [file:20]
6. Les codes existants ne sont ni recréés ni contournés par l’Envelope ID.
7. Aucun scan ou remédiation n’est autorisé par cette étape. La validation du périmètre et l’accès auditeur interviennent ultérieurement. [file:20]
8. Une première activation ne réinitialise pas une activation existante ; une reprise conserve dates, données, codes et progression.
9. Une écriture incertaine interdit une nouvelle écriture avant réconciliation.
10. Environnement de test et production sont distincts ; aucun résultat simulé ne devient une preuve réelle.
11. Pas d’accès Internet dans l’orchestration locale. L’Envelope ID n’est pas vérifié par un appel à DocuSign pendant la mission.
12. La conservation des données et la fraîcheur des documents de confiance ne se confondent pas avec une limite de première activation.

## 4. Données d’entrée et résultats

### 4.1 Structures logiques

```text
ControlResult:
    decision: ACCEPTED | DENIED | UNAVAILABLE | UNKNOWN
    audit_id_optional, operational_key_A_id
    launch_context_ref, input_revision_optional
    proof_ref, origin: REAL | SIMULATED
    reason_code_optional

PreparedMission:
    audit_id, organisation_ref, organisation_display
    mission_display_ref, operational_key_A_id
    envelope_id_expected
    verified_revision, integrity_status

ExistingState:
    audit_id, verified_revision, integrity_status
    activation_state:
        NEVER_ACTIVATED | ACTIVATED | UNCERTAIN | INCONSISTENT
    initial_activation_optional
    director_credential_state: ABSENT | PRESENT | UNKNOWN
    protected_resume_ref_optional

InitialActivation:
    audit_id, operational_key_A_id
    contract_match_ref, control_refs
    activation_time, time_source, time_confidence
    control_origins
    initial_resume_target: PRESENTATION

StorageResult:
    status:
        CREATED_VERIFIED | EXISTING_VERIFIED |
        NO_EFFECT_VERIFIED | UNKNOWN | INCONSISTENT
    verified_activation_optional
    verified_state_optional
    durable_confirmation_ref_optional

EntryResult:
    status: WAIT_INPUT | CANCELLED | BLOCKED | RECOVERY_REQUIRED | READY
    audit_id_optional, activation_ref_optional
    entry_mode_optional:
        INITIAL_SETUP | BOOTSTRAP_RESUME | DIRECTOR_RESUME | AUDITOR_RESUME
    target_optional, allowed_capabilities
    environment: PRODUCTION | TEST
    qualification: NOT_ESTABLISHED
```

`verified_revision` et les références de contexte évitent de réutiliser un résultat pour un autre dossier ou une autre version. Le mécanisme technique de protection de ces références reste à implémenter.

### 4.2 Contrats des dépendances

| Interface | Entrée → sortie / obligation | Statut |
|---|---|---|
| DEP-KEY | Contexte local → présence, identité et contrôle RC-A ; invalidation au retrait | Matériel reporté Q-012 |
| DEP-INTEGRITY | Composants livrés → résultat d’intégrité | Réalisation à instancier ; pas de confiance fondée sur la seule présence des fichiers |
| DEP-MISSION | A → liste bornée des missions courantes et éléments vérifiés | Schéma, protection, droits de lecture et bornes ouverts |
| DEP-STATE | Audit → état protégé d’activation, des codes et de reprise | Distinguer état initial, absence, corruption et incertitude |
| DEP-RIGHT | Mission, clé, état → contrôle explicite du droit d’activation ou d’entrée | Politique exacte ouverte ; ne déduit pas un droit de l’Envelope ID |
| DEP-TIME | Observation → instant, source et confiance | Réalisation matérielle reportée ; aucune heure certifiée inventée |
| DEP-AUTH | Mission/rôle/code → acteur et droits vérifiés ou refus | Réutilise les règles du module d’authentification ; implémentation séparée |
| DEP-STORE | Projet + version attendue + contrôles → résultat d’enregistrement unique | Réalisation reportée Q-019 |
| DEP-RECONCILE | Audit → état vérifié après lecture/récupération, sans réactivation automatique | Réalisation reportée Q-019 |
| UI | Écran → événement explicite ; aucune entrée ne confère seule des droits | Interface à développer |

Ces interfaces sont des dépendances déclarées, pas des fonctions secrètement considérées comme implémentées. Une interface indispensable indisponible retourne `UNAVAILABLE` et bloque la production. Dans le test, elle peut être remplacée par une doublure explicitement marquée.

DEP-STORE doit exclure les concurrents, relire l’état faisant autorité, conserver un existant cohérent, et rendre cohérents activation/événement/point de reprise avant confirmation. Une exception après effet possible est `UNKNOWN`, pas `NO_EFFECT_VERIFIED`. Un existant retourné après concurrence doit être réauthentifié selon Q-017 avant ouverture.

Convention de pseudocode : les résultats typés portent un discriminant de succès/erreur ; après contrôle `IS SUCCESS`, leurs données sont utilisées directement sans écrire `.value` à chaque ligne. `StateMatchesMission` exige intégrité vérifiée, audit et révision cohérents ; `ActivationMatchesMission` exige même audit et même A. Un champ inconnu ne satisfait pas une garde. Ces prédicats ne réparent aucune donnée.

## 5. E3-01 — Orchestration complète de l’étape 3

```text
FUNCTION EnterStage3(environment, ports):
    context = NewTransientLaunchContext()
    context.audit_operations_allowed = FALSE
    context.session_open = FALSE

    boot = ports.boot.CheckKeyAndApplicationIntegrity(context)
    IF NOT ControlsAcceptedForContext(boot, context, environment):
        RETURN Blocked("BOOT_NOT_ESTABLISHED")

    read = ports.missions.ReadPreparedMissions(boot.key_ref)
    mission = SelectPreparedMission(read, boot.key_id)
    IF mission IS NOT SUCCESS:
        RETURN mission

    state = ports.state.ReadVerifiedState(mission.audit_id)
    IF NOT StateMatchesMission(state, mission):
        RETURN RecoveryRequired("STATE_UNAVAILABLE_OR_INCONSISTENT")

    IF state.activation_state == UNCERTAIN:
        RETURN RecoveryRequired("RECONCILE_BEFORE_NEW_WRITE")
    IF state.activation_state == INCONSISTENT:
        RETURN Blocked("ACTIVATION_STATE_INCONSISTENT")

    IF state.activation_state == ACTIVATED:
        RETURN ResumeExistingMission(mission, state, boot, environment, ports)
    IF state.activation_state != NEVER_ACTIVATED:
        RETURN Blocked("UNKNOWN_ACTIVATION_STATE")

    right = ports.rights.CheckInitialActivation(mission, state, boot)
    IF NOT ControlAcceptedForMission(right, mission, context, environment):
        RETURN Blocked("ACTIVATION_RIGHT_NOT_ESTABLISHED")

    match = RequestEnvelopeMatch(mission, ports.ui)
    IF match IS NOT SUCCESS:
        RETURN match

    observation = ports.time.ObserveForActivation(context)
    IF observation IS ABSENT OR observation.source IS ABSENT OR
       observation.confidence IS ABSENT OR observation.instant IS ABSENT:
        RETURN Blocked("ACTIVATION_TIME_PROVENANCE_INCOMPLETE")

    fresh_controls = ports.guards.RecheckBeforeActivationWrite(
        context, mission.verified_revision, state.verified_revision,
        boot, right, match
    )
    IF NOT ControlsAcceptedForContext(fresh_controls, context, environment):
        RETURN Blocked("PREWRITE_REVALIDATION_FAILED")

    record = PrepareInitialRecord(mission, match, fresh_controls, observation)
    stored = ports.storage.CreateActivationIfAbsent(
        record, expected_state_revision = state.verified_revision,
        expected_mission_revision = mission.verified_revision,
        launch_context = context
    )
    RETURN HandleStorageResult(stored, mission, boot, environment, ports)
END FUNCTION
```

`ControlsAcceptedForContext` exige des résultats présents, des références cohérentes et `ACCEPTED`, pas une simple valeur vraie. En production, toute origine `SIMULATED` est refusée. Le contrôle pré-écriture et la création sont synchronisés avec l’invalidation des gardes ; un simple contrôle préalable ne suffit pas contre une modification concurrente.

Il n’y a pas de nouvelle demande de code dirigeant dans la branche initiale. L’Envelope ID n’attribue pas le rôle authentifié `DIRECTOR`.

## 6. E3-02 — Prise en charge de la mission

```text
FUNCTION SelectPreparedMission(read, key_id):
    IF read.status != SUCCESS:
        RETURN Blocked("MISSION_READ_FAILED")
    IF COUNT(read.current_missions) == 0:
        RETURN Blocked("NO_PREPARED_MISSION")
    IF COUNT(read.current_missions) > 1:
        RETURN Blocked("MULTIPLE_CURRENT_MISSIONS")

    m = read.current_missions[0]
    IF m.integrity_status != VERIFIED:
        RETURN Blocked("MISSION_NOT_VERIFIED")
    FOR EACH field IN [audit_id, organisation_ref, operational_key_A_id,
                       envelope_id_expected, verified_revision]:
        IF m[field] IS ABSENT:
            RETURN Blocked("MISSION_INCOMPLETE", field)
    IF m.operational_key_A_id != key_id:
        RETURN Blocked("MISSION_KEY_MISMATCH")
    RETURN Success(m)
END FUNCTION
```

Les données affichables sont minimisées. Aucun dossier de résultats existant n’est montré avant l’accès autorisé. Le contrat d’accès aux seules métadonnées de démarrage, alors que le dossier est chiffré, reste à définir.

## 7. E3-03 — Saisie et rapprochement de l’Envelope ID

```text
FUNCTION NormalizeEnvelopeReference(value):
    REQUIRE value IS STRING
    RETURN ASCII_LOWERCASE(TRIM_U0020_AT_BOTH_ENDS(value))
END FUNCTION

FUNCTION CompareEnvelope(supplied, expected):
    IF expected IS NOT STRING:
        RETURN CONFIGURATION_ERROR
    normalized_expected = NormalizeEnvelopeReference(expected)
    IF normalized_expected == "":
        RETURN CONFIGURATION_ERROR
    IF supplied IS NOT STRING:
        RETURN INPUT_REQUIRED
    normalized_supplied = NormalizeEnvelopeReference(supplied)
    IF normalized_supplied == "":
        RETURN INPUT_REQUIRED
    IF normalized_supplied != normalized_expected:
        RETURN MISMATCH
    RETURN MATCH
END FUNCTION

FUNCTION RequestEnvelopeMatch(mission, ui):
    IF CompareEnvelope("", mission.envelope_id_expected) == CONFIGURATION_ERROR:
        RETURN Blocked("CONTRACT_REFERENCE_INVALID")

    LOOP:
        event = ui.Request(
            organisation = mission.organisation_display,
            mission_reference = mission.mission_display_ref,
            label = "Identifiant d’enveloppe DocuSign — Envelope ID",
            actions = [CONTINUE, CANCEL]
        )
        IF event.kind == KEY_REMOVED:
            RETURN Blocked("KEY_REMOVED")
        IF event.kind == CANCEL:
            RETURN Cancelled()
        IF event.kind != CONTINUE:
            RETURN WaitInput()

        comparison = CompareEnvelope(event.value, mission.envelope_id_expected)
        IF comparison == INPUT_REQUIRED:
            ui.ShowFieldError("Renseignez l’Envelope ID pour continuer.")
            CONTINUE
        IF comparison == MISMATCH:
            ui.ShowFieldError(
                "Cet Envelope ID ne correspond pas à la mission préparée sur cette clé."
            )
            RecordContractOutcomeWithoutRawInputIfAvailable(MISMATCH)
            CONTINUE
        IF comparison != MATCH:
            RETURN Blocked("CONTRACT_REFERENCE_INVALID")

        RETURN ContractMatch(
            audit_id = mission.audit_id,
            mission_revision = mission.verified_revision,
            outcome = CONFIRMED
        )
END FUNCTION
```

Aucun retrait des tabulations, espaces insécables ou espaces internes ; aucune correction des tirets ou caractères ressemblants ; aucun changement de casse Unicode. Pas de règle UUID nouvelle ajoutée. La saisie ne remplace jamais la référence préparée.

La boucle ne verrouille pas définitivement la mission après plusieurs erreurs et ne touche pas aux compteurs de codes. Le contrat de saisie bornée (longueur maximale) reste à fixer ; une maquette ne doit pas être présentée comme un parseur de production sûr sans ce paramètre. La journalisation ne bloque pas arbitrairement le parcours si aucun journal durable n’est encore disponible : son obligation détaillée préactivation reste ouverte. Aucun succès durable n’est inventé.

## 8. E3-04 — Préparation et résultat de l’enregistrement

```text
FUNCTION PrepareInitialRecord(mission, match, controls, observation):
    REQUIRE match.outcome == CONFIRMED
    REQUIRE match.audit_id == mission.audit_id
    REQUIRE match.mission_revision == mission.verified_revision
    REQUIRE controls.decision == ACCEPTED

    RETURN InitialActivation(
        audit_id = mission.audit_id,
        operational_key_A_id = mission.operational_key_A_id,
        contract_match_ref = match,
        control_refs = controls.references,
        activation_time = observation.instant,
        time_source = observation.source,
        time_confidence = observation.confidence,
        control_origins = controls.origins,
        initial_resume_target = PRESENTATION
    )
END FUNCTION

FUNCTION HandleStorageResult(result, mission, boot, environment, ports):
    SWITCH result.status:
        CASE CREATED_VERIFIED:
            IF result.durable_confirmation_ref IS ABSENT OR
               NOT ActivationMatchesMission(result.verified_activation, mission):
                RETURN RecoveryRequired("COMMIT_PROOF_INCOMPLETE")
            // L'existant contrôlé doit encore correspondre au lancement.
            IF NOT ports.guards.EntryStillAllowed(boot, mission):
                RETURN Blocked("ACTIVATED_BUT_ENTRY_NO_LONGER_ALLOWED")
            RETURN Ready(
                mode = INITIAL_SETUP,
                audit_id = mission.audit_id,
                activation_ref = result.verified_activation,
                target = PRESENTATION,
                capabilities = ONBOARDING_ONLY,
                environment = environment
            )
        CASE EXISTING_VERIFIED:
            // Concurrence ou tentative répétée : pas d'ouverture initiale implicite.
            RETURN ResumeExistingMission(
                mission, result.verified_state, boot, environment, ports
            )
        CASE NO_EFFECT_VERIFIED:
            RETURN Blocked("ACTIVATION_NOT_RECORDED")
        CASE UNKNOWN:
            RETURN RecoveryRequired("ACTIVATION_WRITE_UNCERTAIN")
        CASE INCONSISTENT:
            RETURN Blocked("ACTIVATION_RECORD_INCONSISTENT")
        DEFAULT:
            RETURN RecoveryRequired("STORAGE_OUTCOME_UNCLASSIFIED")
    ENDSWITCH
END FUNCTION
```

Aucun appel automatique de nouvelle écriture depuis le traitement d’un résultat incertain. Si l’activation est durable mais l’accès n’est plus permis, elle reste enregistrée : le refus d’entrée ne l’annule pas.

`ONBOARDING_ONLY` n’est pas un rôle dirigeant authentifié et ne permet pas d’auditer. L’ouverture effective du dossier chiffré et les facteurs nécessaires restent une dépendance distincte ; aucune déduction d’une clé de chiffrement à partir de l’Envelope ID n’est autorisée par ce document.

## 9. E3-05 — Reprise d’une mission déjà activée

```text
FUNCTION ResumeExistingMission(mission, state, boot, environment, ports):
    IF NOT StateMatchesMission(state, mission) OR
       state.activation_state != ACTIVATED:
        RETURN RecoveryRequired("EXISTING_STATE_NOT_ESTABLISHED")
    IF NOT ActivationMatchesMission(state.initial_activation, mission):
        RETURN Blocked("EXISTING_ACTIVATION_MISMATCH")

    right = ports.rights.CheckExistingEntry(mission, state, boot)
    IF right.decision != ACCEPTED:
        RETURN Blocked("EXISTING_ENTRY_RIGHT_NOT_ESTABLISHED")

    SWITCH state.director_credential_state:
        CASE ABSENT:
            IF NOT ports.state.ResumeIsLimitedToUnfinishedOnboarding(state):
                RETURN Blocked("BOOTSTRAP_STATE_INCONSISTENT")
            match = RequestEnvelopeMatch(mission, ports.ui)
            IF match IS NOT SUCCESS:
                RETURN match
            access = BOOTSTRAP_RESUME
        CASE PRESENT:
            actor = ports.auth.RequestExistingCredentialForMission(mission)
            IF actor.status != AUTHENTICATED:
                RETURN Blocked("EXISTING_AUTHENTICATION_NOT_ESTABLISHED")
            IF actor.role == DIRECTOR:
                access = DIRECTOR_RESUME
            ELSE IF actor.role == AUDITOR AND actor.delegation_valid == TRUE:
                access = AUDITOR_RESUME
            ELSE:
                RETURN Blocked("ROLE_OR_DELEGATION_DENIED")
        DEFAULT:
            RETURN RecoveryRequired("CREDENTIAL_STATE_UNKNOWN")
    ENDSWITCH

    IF NOT ports.guards.RecheckExistingEntry(mission, state, boot, access):
        RETURN Blocked("EXISTING_ENTRY_CHANGED")

    RETURN Ready(
        mode = access,
        audit_id = mission.audit_id,
        activation_ref = state.initial_activation,
        target = state.protected_resume_ref,
        capabilities = LIMITED_BY_ACCESS_AND_SAVED_STATE,
        environment = environment
    )
END FUNCTION
```

La reprise limitée ne peut atteindre que la présentation ou les déclarations inachevées et ne confère aucun droit d’audit. Le checkpoint initial doit référencer la présentation. Le choix précis des champs modifiables en reprise pré-code est ouvert : ne pas assimiler connaissance de l’Envelope ID et vérification personnelle du dirigeant.

Un dossier clôturé n’est pas réouvert comme mission active par ce listing : la politique de consultation et les routes permises restent à définir dans DEP-RIGHT. Un code bloqué ou une délégation expirée ne se traite jamais par un retour au bootstrap. L’absence d’un fichier de code n’est pas une preuve suffisante d’un état `ABSENT` légitime.

## 10. E3-06 — Réconciliation après incertitude

```text
FUNCTION ReconcileStage3(mission, ports):
    result = ports.recovery.ReadAndReconcileActivation(mission.audit_id)
    SWITCH result.status:
        CASE EXISTING_VERIFIED:
            RETURN ENTRY_MUST_RESTART_WITH_VERIFIED_EXISTING_STATE
        CASE NEVER_ACTIVATED_VERIFIED:
            RETURN INITIAL_ENTRY_MAY_RESTART_WITH_FRESH_CONTROLS
        CASE INCONSISTENT:
            RETURN Blocked("RECOVERY_INCONSISTENT")
        DEFAULT:
            RETURN RecoveryRequired("RECOVERY_NOT_RESOLVED")
    ENDSWITCH
END FUNCTION
```

Ce bloc ne rejoue ni une écriture ni une ancienne autorisation. Il détermine la route à réexaminer. Q-019 reporte la réalisation de DEP-RECONCILE, pas cette distinction fonctionnelle.

## 11. Sortie de l’étape et interface vers l’étape 4

`READY/INITIAL_SETUP` remet un contexte d’accueil limité, après enregistrement confirmé. Le rendu du cockpit n’est pas ici confondu avec l’authentification d’un dirigeant ni le déverrouillage cryptographique complet du dossier.

Le contrôleur de navigation consomme le résultat : première activation → présentation ; reprise → point autorisé déjà enregistré. Il ne lance pas Alfred, ne choisit pas le niveau d’accompagnement et ne présente pas de résultat technique dans l’étape 3. Ces traitements appartiennent à l’étape 4. [file:20]

Si le résultat est `BLOCKED`, `RECOVERY_REQUIRED`, `WAIT_INPUT` ou `CANCELLED`, aucune sortie de succès n’est affichée. Les messages et événements ne contiennent pas les codes, les saisies brutes ou les secrets de déchiffrement.

## 12. Annexe — Contrats RC-A conservés, réalisation reportée

Cette annexe préserve les décisions de la conversation sans les promouvoir en matériel disponible. Elle ne reproduit pas toutes les tranches exploratoires PG-001 à PG-023 ; l’orchestrateur de l’étape 3 appelle DEP-KEY, dont les obligations ci-dessous restent explicites.

| Contrat | Contenu acquis |
|---|---|
| RC-A-01 | Stockage et composant sécurisé intégrés avec liaison vérifiable ; clé dédiée ; défi-réponse hors ligne ; refus si une preuve manque, aucun repli logiciel |
| RC-A-01-P1 | Ed25519 ; défi CSPRNG de 32 octets ; réponse de 64 octets ; tentative unique ; reconnexion = nouveau défi |
| RC-A-01-T1 | Autorité dédiée, ancrages dans distribution authentifiée, pas d’auto-import d’autorité, rotation par mise à jour approuvée hors cycle |
| RC-A-01-A1 | Enveloppe fermée statement/signature_base64url ; huit champs ; JCS ; Ed25519 ; 16 Kio ; contrôles base64url stricts |
| RC-A-01-C1 | Document séparé de statut ; domaine dédié ; ACTIVE seulement ; cible exacte ; séquence anti-retour ; import local contrôlé ; fraîcheur max 168 h sans grâce |
| RC-A-01-H1 | Horloge protégée autonome ; heure produite par A ; preuve de temps signée sous contexte distinct |
| RC-A-01-H1-P1 | Défi temps distinct de 32 octets ; réponse de sept champs ; six états ; signature dédiée par contexte ; enveloppe 16 Kio |
| RC-A-01-H1-T1 | d ≤ 5 000 ms ; u+d ≤ 60 000 ms ; intervalle à réception [t−u, t+u+d] |
| RC-A-01-H1-R1 | Initialisation contrôlée ; maintenance authentifiée hors mission ; génération protégée ; borne d’erreur justifiable ; perte de garantie = inutilisable |

### 12.1 Messages signés

```text
Reconnaissance P1 :
ASCII("AAK-RECOGNITION-V1") || 0x00 || nonce_32
|| SHA256(enveloppe_attestation_exacte)
|| SHA256(descripteur_liaison_exact)

Attestation A1 :
ASCII("AAK-RECOGNITION-ATTESTATION-V1") || 0x00
|| UTF8(JCS(statement))

Preuve de temps H1 :
ASCII("AAK-AUTHENTICATED-TIME-V1") || 0x00
|| UTF8(JCS(statement))
```

A1 possède exactement : format_version, attestation_id, issuer_id, operational_key_A_id, authentication_public_key, key_usage, recognition_profile, hardware_profile_id. Version RC-A-01-A1-V1 ; usage AAK_RECOGNITION ; profil RC-A-01-P1. Les quatre identifiants sont des chaînes ASCII de 1 à 128 caractères dans `[A-Za-z0-9._-]`. Clé décodée 32 octets, signature 64 ; base64url sans bourrage avec réencodage identique. UTF-8 sans BOM, doublons et champs supplémentaires refusés. Le défi utilise l’enveloppe complète capturée une fois, signature comprise.

H1 possède exactement : format_version, operational_key_A_id, nonce_base64url, utc_ms, clock_status, clock_generation, uncertainty_ms. Version RC-A-01-H1-P1 ; états VALID, UNINITIALIZED, POWER_LOSS_DETECTED, TAMPER_DETECTED, UNCERTAINTY_EXCEEDED, FAULT. Temps et incertitude null si non exploitables ; pour VALID, valeurs requises. Valeurs numériques en chaînes décimales sans signe ni zéros initiaux ; bornes exactes encore ouvertes. Signature et nonce corrects ne suffisent pas à justifier l’incertitude.

### 12.2 Temps et fraîcheur

```text
deadline = MIN(signed_expiry, signed_issue + 604800 seconds)
REQUIRE signed_expiry > signed_issue
REQUIRE all_arithmetic_checked

IF now_max < signed_issue: NOT_YET_VALID
ELSE IF now_min >= deadline: EXPIRED
ELSE IF now_min < signed_issue OR now_max >= deadline: TIME_UNCERTAIN
ELSE: FRESH_AT_THIS_INSTANT
```

La lecture H1 est elle-même liée au défi et à A ; son temps est échantillonné après réception de la requête et avant émission de la réponse. Son intervalle vaut à réception complète. Utilisation ultérieure : borne de progression à définir ou nouvelle lecture. Ni les seuils historiques 5/15 minutes de dérive du poste ni les douze mois de conservation ne remplacent ces règles.

Le schéma de C1, son autorité précise d’émission, son anti-retour réel, la liaison stockage/composant et les mécanismes de maintenance restent ouverts. Une incohérence de confiance ne peut pas être contournée dans la production. Le test peut seulement injecter des résultats explicitement simulés dans un environnement isolé.

## 13. Scénarios de recette de l’étape 3

Tous les scénarios d’intégration ci-dessous sont NON EXÉCUTÉS. Ils ne doivent pas être confondus avec les tests unitaires de modèle du chapitre 15.

| ID | Scénario | Attendu |
|---|---|---|
| E3-T01 | Clé absente ou contrôle non disponible | Pas de session |
| E3-T02 | Intégrité de l’application non établie | Blocage |
| E3-T03 | Aucune mission courante | Pas de création spontanée |
| E3-T04 | Deux missions courantes | Blocage sans choix arbitraire |
| E3-T05 | Mission rattachée à une autre A | Refus |
| E3-T06 | État d’activation absent/corrompu | Pas de conclusion « jamais activée » |
| E3-T07 | Envelope ID vide ou incorrect | Correction possible sans blocage définitif |
| E3-T08 | Espaces U+0020 extérieurs/casse ASCII | Correspondance selon Q-015 |
| E3-T09 | Ponctuation, espace interne ou caractère Unicode différent | Pas de réparation implicite |
| E3-T10 | Ancienne commande mais tous droits actuels établis | Aucun refus pour date limite spécifique |
| E3-T11 | Droit d’activation inconnu | Pas d’autorisation implicite |
| E3-T12 | Annulation de la saisie | Aucune activation écrite |
| E3-T13 | Première activation confirmée | Une activation et point PRESENTATION |
| E3-T14 | Deux écritures concurrentes | Au plus un initial ; perdant routé vers accès existant |
| E3-T15 | Écriture sans effet démontré | Pas de succès |
| E3-T16 | Panne après effet possible | UNKNOWN, réconciliation avant nouvelle écriture |
| E3-T17 | Retour après commit mais avant affichage | Activation retrouvée ; pas de nouvelle date |
| E3-T18 | Reprise avant code dirigeant | Envelope ID ; accueil/déclarations inachevées uniquement |
| E3-T19 | Code déjà créé mais Envelope ID connu | Pas de retour au bootstrap |
| E3-T20 | Code bloqué ou délégation expirée | Règles d’accès applicables, aucun contournement |
| E3-T21 | Retrait A pendant saisie ou écriture | Arrêt/reprise adaptée ; pas de faux NO_EFFECT |
| E3-T22 | Changement de mission/droits entre contrôle et commit | Revalidation et refus si garde invalide |
| E3-T23 | Résultat simulé en production | Refus |
| E3-T24 | Parcours de test avec doublures | Marquage TEST ; aucune qualification matérielle revendiquée |
| E3-T25 | Besoin de déchiffrement sans facteur disponible | Pas de dérivation depuis l’Envelope ID |
| E3-T26 | Mission clôturée | Pas de réactivation automatique |

## 14. Vérification documentaire — constats et limites

Relecture de cohérence effectuée lors de cette consolidation, contre les décisions de la conversation et le parcours V3. Il s’agit d’une analyse documentaire, pas d’un audit indépendant ni d’une compilation.

| Contrôle | Résultat |
|---|---|
| Cinq actions de l’étape 3 du V3 | Couvertes au niveau fonctionnel ; insertion/lancement comme déclencheurs, contrôles via interfaces, saisie et sortie |
| Pas de code avant création | Respecté ; entrée initiale limitée |
| Envelope ID distinct d’une clé cryptographique | Corrigé et explicite |
| Première activation vs reprise | Branches séparées ; une reprise ne demande pas systématiquement l’Envelope ID |
| Activation conservée après panne | Q-018 intégré, résultat incertain distinct |
| Concurrence | Existant renvoyé vers Q-017, pas de passage direct au cockpit initial |
| Conditions de licence | Non complètes ; absence de date spécifique n’est pas absence de licence |
| Simulation vs production | Séparation explicitée comme proposition technique de réalisation du test |
| Contrats matériels historiques | Conservés en annexe et marqués reportés, pas supprimés |
| Étape 4 | Frontière définie sans développement de son contenu |

Corrections éditoriales apportées aux fragments : harmonisation `mission_candidate`/mission ; fourniture de `contract_match_ref` manquante dans PG-030 ; suppression des succès assimilant « mission chargée » et « activée » ; absence d’état interprétée comme incertitude ; refus d’ouverture initiale après course à l’écriture ; horodatage qualifié par sa source ; reprise pré-code sans attribution du rôle authentifié dirigeant.

### Points encore ouverts

| ID | Point | Conséquence |
|---|---|---|
| O-01 | Politique exacte de licence, de suspension/annulation et d’accès à un dossier clôturé | DEP-RIGHT ne peut pas être simulé en succès en production |
| O-02 | Schéma/protection du paquet mission et accès aux métadonnées avant déchiffrement | DEP-MISSION/STATE à instancier |
| O-03 | Longueur maximale de saisie et schéma complet Envelope ID | Entrées production pas totalement spécifiées |
| O-04 | Protocole transactionnel et récupération | Q-019 reporté ; pas de preuve de résistance aux pannes |
| O-05 | Matériel/horloge/liaison A et stockage | Q-012 reporté ; pas de garantie matérielle démontrée |
| O-06 | Facteurs de déchiffrement et bootstrap sécurisé | L’Envelope ID seul n’authentifie pas la personne ; aucun contournement implicite |
| O-07 | Journalisation avant accès durable et identité de l’acteur initial | Ne pas inventer un acteur authentifié ou un événement durable |
| O-08 | Bornes numériques et schémas C1/H1, authenticité de distribution et interfaces | Contrats RC-A non entièrement implémentables |
| O-09 | Champs modifiables et actions précises du bootstrap avant code | Limiter aux opérations explicitement spécifiées, sans droits d’audit |

Conclusion de la vérification : cohérence fonctionnelle consolidée sous les dépendances et limites indiquées. Couverture d’ensemble de l’étape 3, mais pas référence technique autosuffisante de production. Aucune nouvelle politique commerciale, aucun mécanisme matériel et aucun backend n’ont été choisis silencieusement.

## 15. Vérifications exécutées sur un modèle réduit

Un modèle Python réduit a été exécuté après rédaction, indépendamment du listing. Les entrées sont des fixtures de test artificielles, pas des données de mission. Le modèle vérifie seulement normalisation, sélection de mission, routage et traitement des résultats de stockage ; il ne valide ni interfaces, ni UI, ni cryptographie, ni stockage réel.

Résultat : 35/35 cas PASS, 0 FAIL. Le CSV joint fournit chaque scénario, attendu et observé. Il s’agit de tests unitaires du modèle réduit, pas de l’exécution du pseudocode complet. Une erreur commune au modèle et au listing peut échapper à ce contrôle.

| Catégorie | Cas exécutés | PASS |
|---|---:|---:|
| Envelope ID | 13 | 13 |
| Mission | 7 | 7 |
| Routage | 6 | 6 |
| Persistance modélisée | 9 | 9 |

Contrôles de structure exécutés : paires de clôtures de blocs Markdown, présence des six sections E3-01 à E3-06, présence des décisions Q-013 à Q-019 (Q-014/Q-015 incluses), et absence de section développant l’étape 4. Ces contrôles ne sont ni un compilateur de pseudocode ni une preuve de sécurité.
