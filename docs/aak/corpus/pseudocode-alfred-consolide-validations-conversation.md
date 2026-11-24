# Pseudocode détaillé — Alfred, orchestration et commandes

> Version consolidée avec décisions extraites de la conversation — 22 octobre 2026.
> Sections 1 à 31 conservées, sections 32 à 39 ajoutées. Les pages citées renvoient au PDF de conversation fourni. Une validation fonctionnelle ne constitue pas une qualification technique.

## Objet

Ce document décrit le pseudocode détaillé du fonctionnement d’Alfred, de l’orchestrateur d’audit et du registre des commandes. Il ne remplace pas l’architecture fonctionnelle : il l’opérationnalise en séquences, contrôles, décisions, erreurs, reprises et vérifications.

Le document est structuré pour rester fidèle au backbone : chaque interaction utilisateur doit provoquer un impact technique identifiable, observable et journalisable.

## Principes de traduction en pseudocode

1. **Aucune exécution libre.** Toute action système doit passer par un `operation_id` connu.
2. **Aucune hypothèse silencieuse.** Toute donnée absente produit `UNKNOWN`, `INCOMPLETE`, `UNSUPPORTED` ou `ACCESS_DENIED`.
3. **Aucune confusion entre Alfred et le moteur de décision.** Alfred dialogue ; le moteur de règles décide.
4. **Aucune correction implicite.** Toute opération modifiante suit un workflow distinct avec confirmation explicite.
5. **Toute sortie est traçable.** Un journal d’exécution est produit avant, pendant et après chaque opération.

## Conventions de pseudocode

- `REQUIRE` : précondition bloquante.
- `IF / ELSE / ENDIF` : branche conditionnelle.
- `FOR EACH / END FOR` : itération.
- `TRY / CATCH / FINALLY` : gestion d’erreur.
- `EMIT` : émission d’un événement ou d’un fait.
- `RETURN` : sortie de fonction.
- `SET STATE` : mise à jour d’état métier ou système.
- `ASSERT` : contrôle interne de cohérence.
- `LOCK / UNLOCK` : verrou logique de séquence ou de ressource.

## États principaux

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

## Pseudocode global du parcours d’audit

```text
FUNCTION RunAudit(audit_id):
  audit_context = LoadAuditContext(audit_id)
  REQUIRE audit_context EXISTS
  CALL EnsureAuditKeyMounted(audit_context)
  CALL EnsureExecutableIntegrity(audit_context)
  CALL EnsureAuthorizedUnlockedSession(audit_context)
  WHILE audit_context.state NOT IN [SUSPENDED, CLOSED, FOLLOW_UP_EXTERNALIZED]:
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
        CALL RouteToFollowUpSpace(audit_context)
        CALL TransitionAuditState(audit_context, FOLLOW_UP_EXTERNALIZED)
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

## Pseudocode d’Alfred

## 1. Boucle conversationnelle principale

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

## 2. Construction d’une intention structurée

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

## 3. Collecte déclarative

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

## 4. Explication de blocage réseau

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

## Orchestrateur d’opérations

## 5. Validation d’intention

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

## 6. Pipeline complet d’exécution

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

## 7. Pré-vérifications d’opération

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

## Pseudocode du moteur de règles

## 8. Pipeline Facts -> Rules -> Findings -> Priorities -> Actions

```text
FUNCTION SubmitFactsToRuleEngine(audit_context, facts):
  REQUIRE facts NOT EMPTY

  FOR EACH fact IN facts:
    CALL StoreFactVersion(audit_context, fact)
  END FOR

  candidate_rules = ResolveApplicableRules(audit_context, facts)
  findings = []

  FOR EACH rule IN candidate_rules:
    evaluation = EvaluateRule(rule, audit_context, facts)

    IF evaluation.status == "TRIGGERED" THEN
      finding = BuildFinding(rule, evaluation, facts)
      APPEND findings, finding
      EMIT Event("RULE_TRIGGERED", audit_context.audit_id, rule.rule_id)
    ELSE IF evaluation.status == "INSUFFICIENT_EVIDENCE" THEN
      CALL RegisterEvidenceGap(audit_context, rule, evaluation)
    ELSE IF evaluation.status == "CONTRADICTORY_FACTS" THEN
      CALL RegisterConflict(audit_context, rule, evaluation)
    ENDIF
  END FOR

  priorities = DerivePriorities(findings, audit_context)
  actions = DeriveActions(priorities, audit_context)

  CALL PersistFindingsPrioritiesActions(audit_context, findings, priorities, actions)
  CALL MakeResultsAvailableToAlfred(audit_context, findings, priorities, actions)
END FUNCTION
```

```text
FUNCTION EvaluateRule(rule, audit_context, facts):
  required_inputs = rule.required_fact_patterns
  matched_facts = MatchFacts(required_inputs, audit_context.fact_store, facts)

  IF MissingRequiredFacts(matched_facts) THEN
    RETURN InsufficientEvidence(rule.rule_id, matched_facts)
  ENDIF

  IF ContradictionDetected(matched_facts) THEN
    RETURN ContradictoryFacts(rule.rule_id, matched_facts)
  ENDIF

  score = ComputeRuleScore(rule, matched_facts)
  confidence = ComputeRuleConfidence(rule, matched_facts)

  IF score >= rule.trigger_threshold THEN
    RETURN Triggered(rule.rule_id, score, confidence, matched_facts)
  ENDIF

  RETURN NotTriggered(rule.rule_id, score, confidence)
END FUNCTION
```

## Pseudocode des sous-phases du parcours

## 9. Déclaration de périmètre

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

## 10. Phase 1 — réseau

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

## 11. Rapprochement hôte observé / actif déclaré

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

## 12. Phase 2 — audit poste par poste

```text
FUNCTION RunHostPhase(audit_context):
  REQUIRE audit_context.state IN [HOST_PHASE_READY, NETWORK_PHASE_COMPLETED, NETWORK_SCOPE_BLOCKED]

  SET STATE audit_context TO HOST_PHASE_RUNNING
  included_assets = GetIncludedAssetsForHostAudit(audit_context)

  FOR EACH asset IN included_assets:
    IF asset.type NOT IN SupportedHostAssetTypes THEN
      CALL RegisterUnsupportedAsset(audit_context, asset)
      CONTINUE
    ENDIF

    CALL OpenHostSubsession(audit_context, asset)
    CALL ConfirmPhysicalPresenceIfRequired(audit_context, asset)

    host_operations = ResolveValidatedHostControlPlan(asset, audit_context.platform_matrix)

    FOR EACH control_id IN host_operations:
      CALL ExecuteValidatedControl(audit_context, control_id, asset)
    END FOR

    CALL CloseHostSubsession(audit_context, asset)
  END FOR

  SET STATE audit_context TO HOST_PHASE_COMPLETED
  EMIT Event("HOST_PHASE_COMPLETED", audit_context.audit_id)
END FUNCTION
```

## 13. Rapport final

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

## 14. Validation finale du rapport

```text
FUNCTION RequestFinalReportValidation(audit_context):
  REQUIRE audit_context.state == REPORT_READY_FOR_FINAL_VALIDATION
  audit_context.report.final_validation = FALSE
  IF CriticalIncidentUnresolved(audit_context) OR NOT VerifiedRulesAndAuditBundleIntegrity(audit_context) THEN
    RETURN Blocked("INTEGRITY_OR_INCIDENT")
  ENDIF
  coverage = ComputeCoverageAgainstFrozenDeclaredScope(audit_context)
  IF coverage.ratio < 0.70 THEN
    RETURN Blocked("MINIMUM_COVERAGE_NOT_REACHED")
  ENDIF
  CALL IncludeUncoveredScopeAndLimitationsInReport(audit_context, coverage)
  CALL PresentFinalValidationSummary(audit_context)
  IF AskAuthorizedUserFinalValidationDecision(audit_context) == "VALIDATE" THEN
    audit_context.report.final = FreezeReportVersion(audit_context.report.draft)
    audit_context.report.final_validation = TRUE
    CALL PersistSignedFinalValidationWithSourceTimeAndReportHash(audit_context)
  ELSE
    EMIT Event("REPORT_VALIDATION_DEFERRED", audit_context.audit_id)
  ENDIF
END FUNCTION
```

## Pseudocode du registre de commandes

## 15. Registre et résolution d’adaptateur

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

## 16. Exemple générique d’adaptateur lecture seule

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

## 17. Exemple de parseur à sorties nuancées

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

## Pseudocode des corrections contrôlées

## 18. Proposition d’action corrective

```text
FUNCTION RunRemediationProposalFlow(audit_context, inferred_goal):
  related_finding = ResolveFindingFromGoal(inferred_goal)
  candidate_actions = FindActionsForFinding(related_finding)

  IF candidate_actions IS EMPTY THEN
    CALL ExplainNoRemediationAvailable(audit_context, related_finding)
    RETURN
  ENDIF

  FOR EACH action IN candidate_actions:
    CALL ExplainActionImpact(audit_context, action)
  END FOR

  selected_action = AskUserToSelectAction(candidate_actions)
  CALL CreateRemediationConfirmation(audit_context, selected_action)
END FUNCTION
```

## 19. Exécution d’une correction confirmée

```text
FUNCTION ExecuteConfirmedRemediation(audit_context, action_id, approval_token):
  REQUIRE action_id IN RemediationRegistry
  spec = RemediationRegistry[action_id]
  actor = RequireAuthenticatedUnlockedActor(audit_context)
  REQUIRE ExactApprovalValidForActorAuditTargetVersionParameters(approval_token, actor, audit_context, spec)
  REQUIRE RemediationPermissionAllowed(actor, audit_context, spec)
  REQUIRE NoBlockingIncidentAndVerifiedProductIntegrity(audit_context)
  precheck = RunPreVerificationForRemediation(audit_context, spec)
  IF precheck.status != "OK" THEN
    RETURN RemediationDenied(precheck)
  ENDIF
  CALL ConsumeApprovalTokenAtomically(approval_token)
  CALL PersistModificationStartBeforeExecution(audit_context, spec)
  result = RunBoundedRemediationAdapter(spec)
  verification = RunPostVerificationForRemediation(audit_context, spec)
  IF verification.status == "CONFIRMED" THEN
    outcome = "SUCCESS"
  ELSE IF result.status == "SUCCESS" THEN
    outcome = "PARTIAL_OR_UNKNOWN"
  ELSE
    outcome = "FAILED"
  ENDIF
  CALL RegisterRemediationOutcome(audit_context, spec, outcome)
  CALL IncludeElevationAndModificationInReport(audit_context, actor, spec, outcome)
  RETURN outcome
END FUNCTION
```

## Pseudocode de reprise et de suspension

## 20. Suspension involontaire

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

## 21. Reprise d’audit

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

## Compléments de sécurité et de robustesse

Les sections suivantes complètent le pseudocode initial. Elles couvrent la sécurité du produit, la robustesse d’exécution et la conservation probante des artefacts.

## 22. Mise à jour sécurisée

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

## 23. Intégrité au démarrage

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

## 24. Gestion détaillée des secrets

### Recommandation retenue

| Point | Statut |
|---|---|
| Secrets autorisés hors ligne après activation | Recommandé : uniquement ceux strictement nécessaires au fonctionnement local après activation |
| Support de coffre-fort OS (Keychain, DPAPI, libsecret) | Choix technique à qualifier selon la portabilité ; aucune persistance de secret chez l’opérateur |
| Politique de rotation et de révocation des clés physiques | Recommandé : révocation immédiate en cas de compromission suspectée ; rotation non périodique mais capacité prévue |
| Séparation ou non entre clés de chiffrement dossier et clés de signature | Recommandé : séparation stricte des usages cryptographiques |

### Décisions techniques dérivées

- La clé privée de signature des versions n’est jamais stockée sur la clé d’audit.
- Les clés publiques approuvées sont embarquées dans le manifeste signé.
- La clé de chiffrement du dossier d’audit est distincte des mécanismes de signature.
- Aucun secret de service distant n’est requis pendant l’audit isolé ; tout stockage OS éventuel est soumis aux exigences de portabilité et d’absence de trace persistante non autorisée.

```text
FUNCTION LoadOperationalSecrets(runtime_context):
  ASSERT SigningPrivateKeyIsNotStoredOnAuditKey()

  secret_descriptors = LoadSecretPolicy()

  FOR EACH descriptor IN secret_descriptors:
    IF descriptor.storage_backend == "OS_KEYSTORE" THEN
      secret_value = ReadFromOSKeystore(descriptor)
    ELSE IF descriptor.storage_backend == "AUDIT_KEY_ENCRYPTED" THEN
      secret_value = ReadEncryptedSecretFromAuditKey(descriptor)
    ELSE
      RETURN "SECRET_BACKEND_UNSUPPORTED"
    ENDIF

    IF secret_value == MISSING THEN
      RETURN FailSecretLoad(descriptor.name, "MISSING")
    ENDIF

    IF SecretRevoked(descriptor, secret_value) THEN
      EMIT SecurityIncident("SECRET_REVOKED", descriptor.name)
      RETURN FailSecretLoad(descriptor.name, "REVOKED")
    ENDIF

    CALL PlaceSecretInProtectedMemory(descriptor.name, secret_value)
  END FOR

  RETURN "SECRETS_READY"
END FUNCTION
```

## 25. Authentification, sessions et permissions

Source : pages 31 à 32.

- Un auditeur par mission ; code auditeur valable 72 heures, renouvelable par le dirigeant.
- Trois échecs consécutifs bloquent le code dirigeant ou auditeur concerné.
- Nouveau code dirigeant via recréation autorisée ; nouveau code auditeur généré par le dirigeant.
- Dix minutes d’inactivité : session verrouillée ; reprise par code dirigeant.
- Actions sensibles identifiées : élévation et purge.
- Élévation réservée à l’auditeur, résultat et impact sur la couverture consignés au rapport ; refus = mode dégradé.
- Tous les événements d’autorisation sont conservés, jamais les codes/secrets en clair.
- La référence DocuSign peut encadrer la recréation ; elle n’est pas exposée comme mot de passe réutilisable.

```text
FUNCTION AuthenticateWithCode(code_id, supplied_code):
  record = LoadCodeRecord(code_id)
  IF record.blocked OR record.revoked OR CodeExpired(record) THEN
    RETURN Denied("CODE_UNAVAILABLE")
  ENDIF
  IF NOT VerifyCodeWithoutLoggingSecret(record, supplied_code) THEN
    ATOMIC INCREMENT record.consecutive_failures
    IF record.consecutive_failures >= 3 THEN
      record.blocked = TRUE
    ENDIF
    CALL PersistCodeRecord(record)
    CALL JournalAuthorization(record.actor_id, "AUTHENTICATE", "DENIED")
    RETURN Denied("INVALID_CODE")
  ENDIF
  record.consecutive_failures = 0
  CALL PersistCodeRecord(record)
  RETURN CreateAuthorizedSession(record)
END FUNCTION

FUNCTION EnforceSessionLock(session):
  IF MonotonicNow() - session.last_user_activity >= 10 MINUTES THEN
    session.locked = TRUE
    CALL InvalidatePendingSensitiveApprovals(session)
    CALL RequireDirectorCodeToUnlock(session)
  ENDIF
  RETURN session.locked
END FUNCTION

FUNCTION CheckPermission(actor, audit_state, operation_id, scope):
  IF actor IS MISSING OR actor.session.locked OR actor.session.expired THEN
    RETURN "DENIED_SESSION"
  ENDIF
  entry = PermissionMatrix[actor.role][audit_state][operation_id]
  IF entry DOES NOT EXIST THEN
    RETURN "DENIED_NOT_MAPPED"
  ENDIF
  IF scope.type NOT IN entry.allowed_scope_types THEN
    RETURN "DENIED_SCOPE_TYPE"
  ENDIF
  IF IsElevationOperation(operation_id) AND actor.role != "AUDITOR" THEN
    RETURN "DENIED_AUDITOR_ONLY"
  ENDIF
  IF entry.requires_explicit_confirmation AND NOT ExactCurrentConfirmationValid(operation_id, scope) THEN
    RETURN "DENIED_CONFIRMATION_REQUIRED"
  ENDIF
  RETURN "ALLOWED"
END FUNCTION
```

La matrice exhaustive et la procédure technique de recréation restent à spécifier. Une confirmation est liée à l’acteur, l’audit, la cible, l’opération/version et les paramètres exacts, avec expiration et usage unique. L’expiration du code n’accorde jamais une extension implicite des droits.


## 26. Réconciliation des conflits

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

## 27. Gestion d’horloge — validation restituée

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

Qualification : « heure de la clé » n’implique pas qu’une clé USB dispose d’une horloge matérielle. L’ancre doit être définie et documentée ; une cohérence locale ne prouve pas l’heure absolue. Les temps monotones de deux démarrages différents ne sont pas comparés directement.


## 28. Quotas et saturation — valeurs retrouvées

Source : pages 1 à 3.

| Paramètre | Restitution |
|---|---|
| Preuve unitaire | 250 Mo maximum par défaut |
| Sortie brute | 10 Mo maximum ; troncature signalée et empreinte |
| Occupation dossier | Alerte à 70 %, blocage des nouvelles collectes à 90 % |
| Saturation | Export/archivage autorisé, sinon lecture seule ; journal conservé |
| Suppression | Jamais de suppression automatique d’une preuve validée |
| Réserve | Proposition initiale max(10 % de la capacité, 2 Go), puis demande de « valeur fixe » ; valeur absolue définitive non précisée |

Les valeurs de 250/10 Mo et 70/90 % sont reprises de la proposition et de sa synthèse validée. La réserve reste ambiguë : ne pas transformer la formule initiale en décision finale, ni inventer 2 Go comme montant fixe validé. La base des pourcentages et les unités binaires/décimales doivent être explicitées dans la politique technique.

```text
FUNCTION CheckStorageAndQuotaBeforePersist(resource_kind, estimated_size):
  policy = LoadSignedQuotaPolicy()
  REQUIRE policy.max_evidence_size == 250 MB
  REQUIRE policy.max_raw_output == 10 MB
  IF NOT FixedReserveAndCapacityBasisResolved(policy) THEN
    RETURN "BLOCKED_RESERVE_CONFIGURATION_UNRESOLVED"
  ENDIF
  LOCK AuditStorageReservationLedger
  TRY:
    projected = AuditBytesIncludingReservations() + estimated_size
    ratio = projected / policy.capacity_basis
    IF ratio >= 0.70 THEN
      EMIT Event("STORAGE_WARNING", ratio)
    ENDIF
    IF resource_kind == "NEW_COLLECTION" AND ratio >= 0.90 THEN
      RETURN "DENIED_NEW_COLLECTION"
    ENDIF
    IF estimated_size > MaxItemSize(resource_kind, policy) THEN
      RETURN "DENIED_ITEM_TOO_LARGE"
    ENDIF
    IF AvailableBytes() - estimated_size < policy.fixed_reserve_bytes THEN
      RETURN "DENIED_RESERVE_PROTECTED"
    ENDIF
    RETURN ReserveStorageAtomically(resource_kind, estimated_size)
  FINALLY:
    UNLOCK AuditStorageReservationLedger
END FUNCTION
```

Traduction de robustesse : bornage en flux, réservation et commit vérifié. Une sortie tronquée est PARTIAL ; l’empreinte précise si elle porte sur le contenu capturé ou sur un flux intégral effectivement haché. Aucune empreinte de contenu non lu n’est prétendue.


## 29. Alfred local et mode dégradé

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


## 30. Export contrôlé — triptyque restitué

Source : pages 2 à 3.

| Élément | Décision |
|---|---|
| Formats | PDF de lecture, JSON signé, bundle chiffré du dossier complet |
| Chiffrement | Obligatoire pour le bundle de preuves/journaux ; PDF/JSON selon canal de remise |
| Signature | Bundle et JSON signés ; empreinte visible dans le PDF |
| Destination | Clé physique par défaut ; externe après confirmation explicite |
| Publication | Écriture temporaire, scellement/signature, vérification, publication finale |

```text
FUNCTION ExportControlledAuditBundle(audit_context):
  REQUIRE audit_context.state == REPORT_VALIDATED
  REQUIRE audit_context.report.final_validation == TRUE
  REQUIRE NOT CriticalIncidentUnresolved(audit_context)
  REQUIRE VerifiedRulesAndAuditBundleIntegrity(audit_context)
  policy = LoadTechnicalPolicyForValidatedExportTriptych()
  IF NOT TechnicalExportPolicyComplete(policy) THEN
    RETURN ExportResult("EXPORT_POLICY_INCOMPLETE")
  ENDIF
  plan = BuildExportPlan(audit_context, policy)
  REQUIRE ExplicitlyAuthorizedDestination(plan.destination)
  REQUIRE ValidatedReportHashMatchesCurrentReport(audit_context)
  temporary = CreateProtectedTemporaryExportOnAuditKey(plan)
  TRY:
    CALL GenerateReadingPDFAndTraceableJSON(temporary, audit_context)
    CALL AddEvidenceIndexAndExecutionJournal(temporary, audit_context)
    CALL ApplyMaskingAndDeliveryChannelEncryptionPolicy(temporary, policy)
    CALL SignJSONAndSealAndEncryptFullBundle(temporary, policy)
    CALL EmbedDefinedNonCircularFingerprintInPDF(temporary, policy)
    IF NOT VerifyAllExportArtifacts(temporary) THEN
      RETURN ExportResult("EXPORT_INTEGRITY_FAILED")
    ENDIF
    result = PublishAtomicallyToAuthorizedDestination(temporary, plan)
    IF NOT VerifyPublishedArtifacts(result) THEN
      RETURN ExportResult("EXPORT_WRITE_OR_VERIFICATION_FAILED")
    ENDIF
    CALL JournalExportReceiptAndArtifactHashes(audit_context, result)
    RETURN ExportResult("EXPORT_COMPLETED", result)
  FINALLY:
    CALL RemoveTemporaryProtectedExportMaterial(temporary)
END FUNCTION
```

Le graphe des empreintes, l’ordre exact chiffrement/signature et les formats de signature sont à qualifier ; aucune dépendance circulaire entre empreinte PDF et bundle n’est autorisée. L’export ne crée pas de synchronisation pendant l’audit. Un export client conservé hors produit peut dépasser 12 mois sous sa responsabilité, hors certificat de purge du produit (pages 24 à 25).


## 31. Incident de sécurité produit — classification restituée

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


## Matrice de décisions techniques visibles dans le pseudocode

| Sujet | Traitement en pseudocode |
|---|---|
| Alfred | Assistant guidant, jamais exécuteur libre |
| Moteur de règles | Pipeline séparé, déterministe, traçable |
| Commandes | Registre fermé, paramètres typés, adaptateurs par OS |
| Réseau ambigu | Blocage explicite de la phase 1 avec explication et options de résolution |
| Sous-sessions | Gérées par actif ou séquence de travail |
| Corrections | Workflow distinct avec approbation, vérification et statut final nuancé |
| Rapport | Validation uniquement en fin de parcours |
| Suivi | Externalisé après validation finale |
| Conservation | Dossier complet journalisé et scellé |
| Mises à jour | Automatiques hors audit actif ou suspendu, avec rollback sur dernier checkpoint validé |
| Intégrité initiale | Vérification EdDSA des composants initiaux de la clé |
| Auto-rattachement | Autorisé seulement si nom d’hôte + identifiant matériel concordent sans contradiction |

## État de clôture après lecture de la conversation

Les sections 27 à 31 ont été complétées depuis le PDF. L’authentification est intégrée ; Alfred et le stockage A/B sont clos fonctionnellement ; le catalogue de 50 contrôles est validé fonctionnellement. Les définitions qui suivent n’attestent pas une implémentation qualifiée.

Restent réellement à détailler : registre de règles et priorisation, catalogue de remédiations, espace de suivi, matrice exhaustive des permissions, arguments/parseurs/timeout/débit selon OS, formats cryptographiques et méthodes matérielles de reset. La réserve fixe de stockage reste ambiguë dans la source. Le seuil de couverture 70 % est repris des décisions antérieures, hors de ce PDF ; son dénominateur reste à formaliser.

## 32. Stockage, récupération client et fin de vie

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

## 33. Catalogue fonctionnel validé — socle réseau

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

## 34. Catalogue réseau R-01 à R-24

Sources : pages 44 à 48 ; validation d’ensemble pages 48 et 55. Synthèse des contrats fonctionnels, pas commandes exécutables prêtes à livrer. Tout timeout, réponse ambiguë ou absence de preuve produit un résultat inconnu/non observé approprié, pas un verdict inventé.

| ID | Contrôle | Méthode et limites | Pages PDF |
|---|---|---|---|
| R-01 | SMB anonyme | 445 ; négociation et session nulle bornée ; accès/énumération non triviale sans authentification ; aucune écriture. Implémentation SMB embarquée. | 44 |
| R-02 | Identifiants par défaut | 80/443/8080 ; fabricant/modèle suffisamment identifié ; au plus un couple correspondant, aucun dictionnaire ni répétition ; aucun secret dans la preuve. | 44–45 |
| R-03 | Bases de données | 3306/1433/5432/27017/6379/9200 ; santé/version/métadonnée minimale sans identifiant ni données métier. Exposition seulement si information utile sans authentification. | 45 |
| R-04 | RDP | 3389 ; négociation minimale, sécurité/version si observable ; aucune connexion de compte. Constat d’accessibilité depuis le segment. | 45 |
| R-05 | Telnet | 23 ; bannière/négociation seulement. | 46 |
| R-06 | FTP anonyme | 21 ; USER anonymous puis arrêt, sans listage ni transfert ; ne pas confondre demande de mot de passe et acceptation effective. | 46 |
| R-07 | VNC sans authentification | 5900 ; négociation RFB minimale, type de sécurité annoncé ; aucune session graphique. | 46 |
| R-08 | SNMP public | Une requête UDP 161 avec communauté public, métadonnée système minimale ; pas d’énumération étendue. | 46 |
| R-09 | RTSP | 554 ; OPTIONS puis arrêt. La réponse prouve le service accessible, pas la lecture effective d’un flux vidéo. | 46 |
| R-10 | Imprimante | 9100 et interface web détectée ; bannières/modèle/paramètres publiquement accessibles ; jamais de document imprimé. | 46 |
| R-11 | NFS | RPC/NFS, interrogation limitée des exports, aucun montage ; distinguer export listé et contenu réellement accessible. | 46 |
| R-12 | SSH | 22 ; bannière et pré-authentification sans compte testé ; version selon base embarquée ; mot de passe autorisé seulement si réellement observable, indicateur non preuve de compromission. | 46 |
| R-13 | TLS | Négociation, certificat, dates, protocoles et suites observés ; évaluation selon politique embarquée et confiance temporelle. | 47 |
| R-14 | UPnP | Annonce SSDP observée passivement, aucune requête supplémentaire ; absence d’annonce = non observé. | 47 |
| R-15 | En-têtes web | HEAD ou GET minimale sans authentification ; exigences selon politique embarquée. | 47 |
| R-16 | Version de service | Bannière/réponse protocolaire minimale ; fait d’identification, pas vulnérabilité automatique. | 47 |
| R-17 | Correspondance CVE | Version fiable et base embarquée datée/versionnée ; correspondance explicite uniquement ; ambiguïté = unknown. | 47 |
| R-18 | Classification appareil | OUI, ports, annonces et bannières ; type probable avec confiance, sans certitude automatique. | 47 |
| R-19 | Appareil inconnu | Comparaison au parc déclaré et confirmation physique ; distinguer déclaré, observé, confirmé, à identifier, à qualifier, exclu. | 47 |
| R-20 | Surface LLMNR/NBT-NS/mDNS | Requête de nom aléatoire sans actif réel ; observation des réponses ; aucune réponse aux postes, capture d’identifiants ou empoisonnement. Verdict de surface, pas attaque en cours. | 47–48 |
| R-21 | DHCP/DNS inattendu | Test borné sans changement de bail/configuration ; comparer au référentiel validé ; référentiel absent = unknown. | 48 |
| R-22 | Segmentation invités/IoT | Depuis segment déclaré vers cible représentative explicitement autorisée ; aucun franchissement hors périmètre. | 48 |
| R-23 | Signature SMB | Négociation pré-authentification ; capacités et exigences de signature ; aucun relais ni authentification ; SMB embarqué à qualifier. | 48 |
| R-24 | Wi-Fi | API native du poste connecté ; SSID/chiffrement/paramètres accessibles ; partial_v1. WPS unknown sauf source fiable autorisée ; pas d’extrapolation à tous les points d’accès. | 48 |

Les expressions exposed/not_exposed de la conversation décrivent le résultat du contrôle précis, pas un risque métier complet. L’absence d’une bannière n’exclut pas le service. Les cas RTSP, FTP, NFS et SSH conservent le périmètre validé mais exigent un parseur qui ne surinterprète pas une réponse minimale.

## 35. Catalogue hôte H-01 à H-26

Sources : pages 49 à 53, synthèse finale page 55. Les méthodes sont des sources natives candidates, sous réserve d’absence d’effet modifiant et de qualification multi-OS. Une méthode absente ne déclenche pas d’installation.

| ID | Contrôle | Source / limite | Couverture V1 | Pages PDF |
|---|---|---|---|---|
| H-01 | Version OS | Registre/API Windows ; sw_vers ; /etc/os-release. | supported_v1 | 49 |
| H-02 | Fin de support | Version locale et table EOL embarquée datée. | supported_v1 | 49 |
| H-03 | Redémarrage requis | Registre Windows ; /var/run/reboot-required si présent ; macOS unknown par défaut. | Windows/Linux conditionnel ; macOS unknown | 49 |
| H-04 | État local des mises à jour | Historique/état local, jamais Windows Update en ligne, softwareupdate -l ou apt/dnf check-update. | partial_v1 | 49 |
| H-05 | Pare-feu | Get-NetFirewallProfile ; socketfilterfw ; ufw/firewalld si présents. | supported_v1 sinon unknown | 49–50 |
| H-06 | Antivirus/EDR | Get-MpComputerStatus / Security Center local ; autres OS : sources locales reconnues. Non-détection ≠ absence. | Windows supported_v1 ; autres partial_v1 | 49–50 |
| H-07 | Protection temps réel/signatures | Sources locales du produit ; fiabilité/ancienneté explicitée. | Windows supported_v1 ; autres partial_v1 | 49–50 |
| H-08 | Chiffrement système | manage-bde/Get-BitLockerVolume ; fdesetup status ; lsblk/cryptsetup si disponibles. Pas de verdict sur la gestion des clés. | Windows/macOS supported_v1 ; Linux partial_v1 | 50 |
| H-09 | Secure Boot / puce | Confirm-SecureBootUEFI, TPM ; données Apple locales ; mokutil/TPM si disponibles. Deux faits distincts. | Secure Boot conditionnel ; puce partial_v1 | 50 |
| H-10 | Administrateurs | Get-LocalGroupMember ; dscl admin ; getent sudo/wheel. | supported_v1 | 50–51 |
| H-11 | Comptes sans mot de passe | Métadonnées natives uniquement ; pwpolicy si exploitable ; passwd -S/source privilégiée médiatisée sans exporter hash. | Windows/Linux conditionnel ; macOS partial_v1 | 50–51 |
| H-12 | Non-expiration mot de passe | Get-LocalUser ; pwpolicy ; chage -l ; sous réserve de source et droits. | supported_v1 conditionnel | 50–51 |
| H-13 | Invité actif | Get-LocalUser Guest ; autres sources natives à qualifier. | Windows supported_v1 ; autres partial_v1 | 50–51 |
| H-14 | Verrouillage session | Registre/GPO ; préférences macOS ; environnement graphique Linux. | Windows/macOS conditionnel ; Linux partial_v1 | 50–51 |
| H-15 | UAC | Registre EnableLUA. | Windows supported_v1 ; autres not_applicable | 50–51 |
| H-16 | Ports en écoute | IP Helper Windows ; tables sockets locales ; processus si accessible sans élévation excessive. | supported_v1 | 51 |
| H-17 | Partages | Get-SmbShare ; sharing ; smb.conf/exports ou équivalent. Aucun contenu de fichier partagé. | supported_v1 si source présente | 51 |
| H-18 | Connexions sortantes | Tables sockets ; instantané seulement ; sans référentiel pas de jugement légitime/suspect. | supported_v1 | 51 |
| H-19 | Historique USB | USBSTOR, série et dates disponibles ; indices limités. | Windows supported_v1 ; autres not_supported_v1 | 51–52 |
| H-20 | Politique USB | Registre/GPO ; profils macOS ; règles udev locales présentes. | Windows supported_v1 ; autres partial_v1 | 51–52 |
| H-21 | Indices accès support | Jump Lists/éléments récents Windows ; aucun contenu ni nom complet de document personnel ; pas de preuve d’exfiltration. | Windows partial_v1 ; autres not_supported_v1 | 51–52 |
| H-22 | Logiciels | Registre Uninstall et sources natives non modificatrices ; Applications/pkgutil ; dpkg ou rpm -qa. | supported_v1 | 52 |
| H-23 | Versions vulnérables | Produit/version certains et base CVE embarquée datée ; aucune imputation approximative. | supported_v1 si fiable sinon unknown | 52 |
| H-24 | Extensions navigateur | Seulement identifiant, version, état ; aucun historique, favoris, cookies ou contenu du profil. | partial_v1 | 52 |
| H-25 | Sauvegarde configurée | Tâches/Windows Backup ; tmutil/Time Machine ; configurations locales Linux. Ne prouve ni exécution ni restaurabilité. | Windows/macOS supported_v1 ; Linux partial_v1 | 52 |
| H-26 | Restauration attestée | Preuve locale explicite ou déclaration structurée tracée ; jamais de restauration déclenchée. | declarative_v1 ; provenance séparée | 52–53 |

Les sources mentionnées, notamment WMI, doivent être sélectionnées au niveau de leur API exacte : aucune requête ne doit déclencher de réparation, reconfiguration, téléchargement ou écriture persistante. Les données de comptes restent des métadonnées ; aucun mot de passe, hash ou contenu utilisateur n’est exporté. Les bases EOL/CVE sont datées, versionnées, signées et actualisées hors audit.

## 36. Contrat commun de collecte et raccordement au pseudo-code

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

## 37. Périmètre de restitution et EBIOS RM

Source : pages 53 à 55. Le module déclaratif EBIOS RM proposé a été explicitement exclu de V1. Le produit collecte des faits techniques traçables et aide à prioriser, sans prétendre réaliser une analyse EBIOS RM complète ni obtenir une certification ANSSI.

La collecte déclarative de périmètre et la déclaration tracée H-26 restent nécessaires : l’exclusion concerne le module méthodologique EBIOS RM, pas toute déclaration utilisateur.

Le prochain bloc identifié à la fin de la conversation est le registre de règles et de priorisation Facts → Findings → Priorities → Actions. Il n’est pas inventé dans cette consolidation. Les exports/suivi et remédiations ne sont pas déclarés entièrement spécifiés du seul fait de la validation du catalogue.

## 38. Traçabilité documentaire et décisions remplacées

| Sujet | Décision finale retenue | Source PDF | Ce qui n’est pas repris comme acquis |
|---|---|---|---|
| Temps | UTC ms, 5/15 minutes, source explicitée | 1–3, 6 | NTP pendant l’audit |
| Quotas | 250 Mo, 10 Mo, seuils 70/90 %, pas de suppression | 1–3 | Réserve fixe définitive non chiffrée |
| Exports | PDF + JSON signé + bundle chiffré/signé | 2–3 | Formats alternatifs inventés |
| Alfred | Laya/ONNX + Gemma GGUF/llama.cpp | 12–16 | Qwen/Mistral standard V1, Jev cloud |
| Récupération | B client, copie chiffrée, aucun escrow opérateur | 20–25 | Option B « escrow entreprise » de la page 18 |
| Fin de vie | Purge, retour A/B, reset et vérification | 24–25 | Destruction physique systématique chez le client |
| Authentification | 3 échecs, 10 minutes, 72 h, élévation auditeur | 31–32 | Matrice complète supposée déjà écrite |
| Catalogue | Socle + 24 réseau + 26 hôte, limites explicites | 42–55 | Compatibilité OS ou parseurs non testés |
| EBIOS RM | Aucun module déclaratif EBIOS RM en V1 | 54–55 | Proposition de module obligatoire |

Les réponses « oui », « ok » et validations par lots sont rattachées au bloc immédiatement concerné. Une proposition antérieure contredite par la décision ultérieure n’est pas cumulée avec celle-ci. Les précisions de sûreté ajoutées dans cette révision sont des traductions techniques proposées, non de nouvelles validations historiques.

## 39. Vérifications de non-régression à réaliser

| Cas | Résultat attendu |
|---|---|
| Reprise après collecte partielle | Pas de remise à zéro du périmètre ; modifications interrompues non rejouées |
| Rapport non validé | Aucun export final ni routage au suivi |
| Export échoué | Rapport reste validé, reprise contrôlée possible |
| Timeout/troncature | Pas de succès complet ni conformité implicite |
| Trois codes erronés | Code bloqué, renouvellement selon autorité prévue |
| Dix minutes d’inactivité | Session verrouillée, code dirigeant requis |
| Confirmation autre cible/paramètres modifiés | Refus, nouveau consentement nécessaire |
| Source réseau seule | Actif observé, non confirmé automatiquement |
| Identifiant matériel absent | Revue humaine |
| Écoute SSDP silencieuse | Non observé, jamais absent |
| IA indisponible | Repli déterministe, aucun appel cloud |
| Audit suspendu | Aucune mise à jour recherchée/téléchargée/appliquée |
| Dérive de 15 minutes | TIME_UNTRUSTED, indication au rapport ; pas de blocage automatique de l’audit |
| Incident critique | Validation et export finaux bloqués |
| A perdue avant sauvegarde B | Aucune promesse de récupération de données jamais copiées |
| Clé non restituée | Certificat limité, aucun reset prétendu |
| Réserve fixe non configurée | Blocage explicite, pas de valeur inventée |

Tests spécifiés, non exécutés. Les helpers sont des contrats à implémenter, pas du code livré.

## Historique

Révision du 22 octobre 2026 à partir du pseudo-code fourni et du PDF de 65 pages de conversation. Pages 1 à 55 : échanges fonctionnels ; pages suivantes : références de l’ancienne conversation, non réauditées ici. Le fichier est une consolidation documentaire et non une attestation de conformité technique.
