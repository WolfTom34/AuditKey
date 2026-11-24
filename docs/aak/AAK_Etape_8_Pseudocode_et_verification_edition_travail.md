# Étape 8 — Rapport, livrables et finalisation V1

Révision de rédaction : 0.1 — 30 octobre 2026
Statut : proposition de consolidation, non gelée, non exécutée et non qualifiée.

Ce document reprend le pseudocode de bout en bout et sa vérification documentaire. Les noms internes proposés ne modifient pas les schémas d’artefacts existants. Les composants spécialisés restent soumis à leurs contrats et qualifications. Le suivi interactif post-audit est hors V1.

## 1. Conventions et états

```text
REQUIRE condition:
  si faux, arrêter avec un motif explicite, jamais un succès.

COMMIT_REQUIRED(change):
  utiliser le protocole de persistance protégé;
  retourner COMMITTED ou COMMIT_UNKNOWN;
  COMMIT_UNKNOWN impose une réconciliation.

Toutes opérations:
  rattachées à audit_id et à l’acteur;
  respectent session, permissions, périmètre et intégrité;
  journalisent sans secret;
  aucune copie de travail en clair volontaire sur le poste.

ReportState:
  NOT_PREPARED | CONSOLIDATING | REVIEW_REQUIRED | DRAFT_READY
  AWAITING_DIRECTOR_VALIDATION | VALIDATED

Step8State:
  PREPARATION | REPORT_REVIEW | DIRECTOR_DECISION | DELIVERABLES
  SECRET_REMITTANCE_PENDING | BACKUP_PENDING | CLOSURE_PENDING
  SUSPENDED | CLOSED

ExportState:
  PREPARING | PREVIEW_READY | AWAITING_CONFIRMATION | APPROVED
  GENERATING | VERIFYING_PREPUBLICATION | READY_TO_PUBLISH
  PUBLISHING | VERIFYING_WRITTEN_ARTIFACTS | PUBLISHED_VERIFIED
  BLOCKED | FAILED | INTERRUPTED_RECONCILIATION_REQUIRED | CANCELLED

BackupState:
  NOT_STARTED | PENDING_CLIENT_KEY | RUNNING | VERIFIED | FAILED | UNKNOWN

Step8Context:
  audit_id, report_state, step8_state, consolidation_ref,
  draft_ref, draft_digest, report_review_refs,
  validated_report_ref, validation_record_ref, export_plan_refs,
  mandatory_deliverable_policy_ref, secret_session_refs,
  backup_ref, resume_checkpoint_ref, unresolved_issue_refs
```

## 2. Orchestration générale

```text
FUNCTION RunStep8(audit_id, user_event):
  context = LoadLastCommittedStep8Context(audit_id)
  REQUIRE context EXISTS
  REQUIRE AuditKeyAPresentAndAccessible()
  REQUIRE ProductAndAuditIntegrityAcceptable(context)
  REQUIRE AuthorizedUnlockedSession(context)
  IF UncertainPreviousWriteOrExecution(context):
    RETURN ReconcileStep8(context)
  IF BlockingSecurityIncident(context):
    RETURN Blocked("BLOCKING_SECURITY_INCIDENT")
  IF context.step8_state == CLOSED:
    RETURN ShowRecordedClosureReadOnly(context)
  IF context.step8_state == SUSPENDED:
    RETURN ResumeStep8(context)
  SWITCH user_event.type:
    CASE PREPARE_REPORT: RETURN PrepareReport(context)
    CASE REVIEW_PRIORITIES: RETURN ReviewPrioritiesAndActions(context)
    CASE PREVIEW_REPORT: RETURN PreviewWorkingReport(context, user_event.profile)
    CASE REQUEST_REPORT_REVISION: RETURN RequestReportRevision(context, user_event)
    CASE SUBMIT_TO_DIRECTOR: RETURN PrepareDirectorDecision(context)
    CASE DIRECTOR_DECISION: RETURN DecideFinalReportValidation(context, user_event)
    CASE PREPARE_DELIVERABLE_PLAN:
      RETURN PrepareDeliverablePlan(context, user_event.request)
    CASE CONFIRM_DELIVERABLE_PLAN:
      RETURN ConfirmDeliverablePlan(context, user_event)
    CASE EXECUTE_APPROVED_PLAN:
      RETURN GenerateVerifyPublish(context, user_event.plan_ref)
    CASE HANDLE_SECRET_REMITTANCE:
      RETURN HandleSecretRemittance(context, user_event)
    CASE PREPARE_BACKUP_B:
      RETURN PrepareAndRunBackupB(context, user_event)
    CASE CLOSE_STEP8: RETURN CloseStep8(context)
    CASE PAUSE: RETURN SuspendStep8(context, "USER_REQUEST")
    DEFAULT: RETURN ExplainAvailableAuthorizedActions(context)
END FUNCTION
```

L’orchestrateur reçoit des événements structurés ; un message ambigu ne vaut jamais autorisation.

## 3. Couverture et admissibilité

```text
FUNCTION ComputeReportCoverage(scope_version, control_results):
  expected_pairs = ExpectedHostControlPairsWithinVersionedScope(scope_version)
  applicable_pairs = []
  FOR EACH pair IN expected_pairs:
    IF JustifiedNonApplicabilityRecorded(pair):
      RecordNonApplicabilityReference(pair)
      CONTINUE
    APPEND applicable_pairs, pair
  denominator = COUNT(applicable_pairs)
  IF denominator == 0:
    RETURN Coverage(0, 0, UNDEFINED, threshold_met=FALSE)
  numerator = 0
  FOR EACH pair IN applicable_pairs:
    result = ResolveApplicableResultWithoutSilentLatestWins(pair)
    IF EvidenceSufficientForPreciseConclusion(result, pair):
      numerator += 1
    ELSE:
      RecordUncoveredPairAndReason(pair, result)
  RETURN Coverage(
    numerator=numerator, denominator=denominator,
    ratio=numerator/denominator,
    threshold_met=(10*numerator >= 7*denominator),
    by_host=ComputeInformationalHostCoverage(),
    by_domain=ComputeInformationalDomainCoverage(),
    network=ComputeSeparateNetworkCoverage())
END FUNCTION

FUNCTION CheckReportEligibility(context, source):
  REQUIRE OrganizationIdentityValidated(context)
  REQUIRE ScopeKnownAndVersioned(source)
  REQUIRE DeclarativePhaseClosed(context)
  REQUIRE ProductAndAuditIntegrityAcceptable(context)
  REQUIRE NOT BlockingSecurityIncident(context)
  coverage = ComputeReportCoverage(source.scope_version, source.control_results)
  REQUIRE EveryHostHasExplicitAssessmentStatus(source)
  REQUIRE CriticalUncoveredAssetsHaveNamedReservations(source)
  IF NOT coverage.threshold_met:
    RETURN ProgressOnly("HOST_COVERAGE_THRESHOLD_NOT_REACHED", coverage)
  REQUIRE DossierCompatibleWithFinalReportOrReportWithReservations(context)
  RETURN Eligible(coverage)
END FUNCTION
```

Seuil hôte global : 70 % des couples poste–contrôle applicables. Le réseau ne compense pas la couverture hôte. Refus, échecs, inconnus et absence de collecteur restent au dénominateur. Un résultat défavorable suffisamment prouvé compte comme couvert, pas comme conforme. Partiel : seulement si suffisant pour la conclusion précise. H-26 déclaratif complet et tracé : provenance distincte. Aucun seuil supplémentaire de 70 % par poste.

## 4. Consolidation et rapport de travail

```text
FUNCTION PrepareReport(context):
  REQUIRE MayPrepareReport(CurrentActor(), context)
  REQUIRE context.report_state != VALIDATED
  REQUIRE NoIncompatibleOperationAffectingSelectedSources(context)
  source = CaptureCoherentVersionedWorkingSource(context)
  IF source.status != COHERENT: RETURN ReviewRequired(source.issues)
  eligibility = CheckReportEligibility(context, source)
  IF eligibility.kind == ProgressOnly:
    RETURN BuildProtectedInternalProgressView(source, eligibility)
  inputs = ResolveRunsResumptionsAndVerificationsByExplicitPolicy(source)
  IF inputs.has_unresolved_selection_conflict:
    RETURN RegisterReviewRequired(inputs.conflicts)
  REQUIRE SourceReferencesResolve(inputs)
  REQUIRE EvidenceIntegrityAcceptable(inputs)
  qualification = EvaluateWithVersionedDeterministicRules(inputs)
  FOR EACH evaluation IN qualification:
    IF evaluation.missing_required_evidence: PreserveEvidenceGap(evaluation)
    ELSE IF evaluation.contradictory_inputs:
      PreserveConflictAndRestrictConclusion(evaluation)
    ELSE: PreserveFindingAndRuleTraceability(evaluation)
  priorities = DerivePrioritiesOnlyWhereApplicablePolicyIsDefined(qualification)
  actions = ResolveCataloguedActionsAndRecordedTreatmentHistory(qualification)
  REQUIRE NoPriorityInventedForMissingPolicy(priorities)
  REQUIRE NoManualDeclarationPromotedToVerifiedCorrection(actions)
  REQUIRE NoRefusalPromotedToFormalRiskAcceptance(actions)
  draft = BuildReport(
    scope=source.scope, method=source.method, coverage=eligibility.coverage,
    findings=qualification, priorities=priorities, actions=actions,
    limitations=CollectAllMaterialLimitations(source, qualification),
    traceability=BuildAuthorizedTraceability(source))
  REQUIRE MandatorySectionsPresent(draft)
  REQUIRE ReportedConclusionsTraceToAuthorizedSources(draft)
  REQUIRE InitialDecisionInterventionVerificationHistoryPreserved(draft)
  REQUIRE CriticalCoverageReservationsPresent(draft)
  REQUIRE NoForbiddenSecretsInReport(draft)
  result = COMMIT_REQUIRED(NewConsolidationAndDraftVersion(
    source_refs=inputs.references,
    rules_and_policy_versions=qualification.versions, draft=draft))
  IF result != COMMITTED: RETURN ReconciliationRequired("DRAFT_COMMIT_UNKNOWN")
  context.report_state = DRAFT_READY
  context.step8_state = REPORT_REVIEW
  RETURN DraftReadyWithReservationsIfAny(draft)
END FUNCTION
```

Alfred explique ; le moteur déterministe qualifie. Aucun constat ne disparaît du seul fait d’une correction ou d’un refus.

## 5. Revue et prévisualisation du rapport

```text
FUNCTION ReviewPrioritiesAndActions(context):
  REQUIRE CurrentDraftExistsAndIsConsistent(context)
  REQUIRE MayReadSelectedReportData(CurrentActor(), context)
  RETURN Show(findings_with_sources, calculated_priorities_with_justifications,
    unresolved_qualification_limits, recorded_decisions, execution_results,
    verified_conditions, remaining_actions)
END FUNCTION

FUNCTION PreviewWorkingReport(context, profile):
  REQUIRE context.report_state IN [DRAFT_READY, AWAITING_DIRECTOR_VALIDATION]
  REQUIRE MayPreviewProfile(CurrentActor(), context, profile)
  REQUIRE DraftStillMatchesItsConsolidation(context)
  projection = ApplyVersionedDisclosurePolicy(context.draft_ref, profile)
  REQUIRE ConclusionsAndMaterialReservationsPreserved(projection)
  REQUIRE NoForbiddenFieldsOrIndirectDisclosure(projection)
  REQUIRE CrossReferencesConsistentWithinProfile(projection)
  preview = RenderProtectedWorkingPreview(projection)
  REQUIRE NoAutomaticExternalDraftCopy(preview)
  RETURN ShowWithLabel(preview,
    "VERSION DE TRAVAIL — NON VALIDÉE — AUCUNE REMISE EXTERNE")
END FUNCTION

FUNCTION RequestReportRevision(context, request):
  REQUIRE MayRequestReview(CurrentActor(), context)
  IF context.report_state == VALIDATED:
    RETURN RequireExplicitNewVersionOrSupplementContract()
  review = ClassifyReviewRequest(request)
  SWITCH review.kind:
    CASE EDITORIAL:
      REQUIRE ChangeDoesNotAlterTechnicalMeaning(review)
      proposal = PrepareTrackedEditorialRevision(review)
    CASE DECLARATION:
      RETURN RouteToAuthorizedDeclarationRevisionWorkflow(review)
    CASE FINDING_OR_PRIORITY:
      RETURN RouteToEvidenceAndRuleReviewWorkflow(review)
    CASE NEW_CONTROL_OR_REMEDIATION:
      RETURN RouteToSeparateAuthorizedOperationWorkflow(review)
    CASE DISCLOSURE:
      proposal = PrepareDisclosurePolicyCompliantRevision(review)
    DEFAULT: RETURN ClarificationRequired()
  REQUIRE AuthorizedRevision(proposal)
  COMMIT_REQUIRED(proposal)
  InvalidateDependentDraftPreviewsAndPendingDecisions(context)
  RETURN ReportRepreparationRequired()
END FUNCTION
```

Aucune correction technique n’est exécutée depuis la consultation du rapport.

## 6. Validation finale du dirigeant

```text
FUNCTION PrepareDirectorDecision(context):
  REQUIRE CurrentDraftExistsAndIsConsistent(context)
  REQUIRE NoUnresolvedIssuePreventingReliableValidation(context)
  eligibility = CheckReportEligibility(context, LoadDraftSource(context))
  REQUIRE eligibility.kind == Eligible
  candidate = FreezeValidationCandidate(
    draft_ref=context.draft_ref, draft_digest=context.draft_digest,
    source_refs=context.consolidation_ref, coverage=eligibility.coverage)
  COMMIT_REQUIRED(candidate)
  context.report_state = AWAITING_DIRECTOR_VALIDATION
  context.step8_state = DIRECTOR_DECISION
  RETURN PresentCandidateAndReservationsToDirector(candidate)
END FUNCTION

FUNCTION DecideFinalReportValidation(context, decision):
  REQUIRE context.report_state == AWAITING_DIRECTOR_VALIDATION
  director = AuthenticateDirectorThroughDedicatedSecureComponent()
  REQUIRE DirectorAuthorityValidForMission(director, context)
  REQUIRE CandidateStillMatchesPresentedVersion(context, decision)
  REQUIRE CheckReportEligibility(context, LoadCandidateSource(context)).kind == Eligible
  IF decision.kind == REQUEST_REVISION:
    COMMIT_REQUIRED(DirectorRevisionRequest(decision))
    context.report_state = REVIEW_REQUIRED
    RETURN ReviewRequired()
  IF decision.kind == DEFER:
    COMMIT_REQUIRED(DirectorValidationDeferred(decision))
    RETURN AwaitingDirectorDecision()
  REQUIRE decision.kind == VALIDATE
  REQUIRE ExplicitDecisionBoundToCandidate(
    director, context.audit_id, context.validation_candidate_ref)
  validation = BuildValidationRecord(
    director_ref=director.reference,
    report_ref=context.validation_candidate_ref,
    report_digest=DigestOfExactCandidate(),
    source_refs=CandidateSourceReferences(),
    temporal_information=AvailableTimeWithConfidence(),
    authentication_reference_without_secret=director.session_ref)
  result = COMMIT_REQUIRED(FreezeReportAndValidationAndRetentionStart(validation))
  IF result != COMMITTED:
    RETURN ReconciliationRequired("VALIDATION_COMMIT_UNKNOWN")
  context.report_state = VALIDATED
  context.step8_state = DELIVERABLES
  RETURN ReportValidated(no_automatic_external_authorization=TRUE,
    no_automatic_closure=TRUE)
END FUNCTION
```

Conservation : douze mois à compter de la validation finale. Code dirigeant dans le composant sécurisé, jamais dans Alfred. La validation applicative n’est pas annoncée comme une signature juridiquement qualifiée.

## 7. Plan de livrables et aperçu exact

```text
FUNCTION PrepareDeliverablePlan(context, request):
  REQUIRE context.report_state == VALIDATED
  REQUIRE MayPrepareProfile(CurrentActor(), request.profile)
  REQUIRE FinalValidationAndIntegrityVerified(context)
  REQUIRE NOT BlockingSecurityIncident(context)
  source = LoadOrFreezeExportSnapshotMatchingValidatedReport(context)
  REQUIRE SnapshotMatchesValidatedReport(source)
  plan = BuildTypedExportPlan(source, request)
  IF plan.operation == INTERNAL:
    REQUIRE InternalDestinationContractResolved(plan)
    REQUIRE DestinationIsAuthorizedProtectedStorage(plan)
    REQUIRE NoFictitiousRecipientInserted(plan)
  ELSE IF plan.operation == EXTERNAL:
    REQUIRE RecipientIdentityAndAuthorizationResolved(plan)
    REQUIRE DestinationResolved(plan)
    REQUIRE ActorMayRemitExactProfileRecipientDestination(plan)
    REQUIRE ExternalEncryptionRequired(plan)
    REQUIRE ProtectionIndependentFromSourceAndBackupB(plan)
    REQUIRE RecipientReadingConditionsResolved(plan)
  ELSE: RETURN Blocked("UNKNOWN_EXPORT_OPERATION")
  REQUIRE MandatoryDeliverablesPolicySatisfiedOrExplicitlyPending(plan)
  REQUIRE QualifiedFormatsKeysLimitsAndResourcesAvailable(plan)
  REQUIRE AnnexSelectionAuthorized(plan)
  REQUIRE NoSourceSecretOrRecoveryMaterialSelected(plan)
  content = BuildAuthorizedProjection(source, plan)
  REQUIRE DisclosureParityAcrossPDFJSONMetadataAndAnnexes(content)
  REQUIRE MaterialConclusionsAndReservationsPreserved(content)
  REQUIRE TreatmentHistoryAndReferencesConsistent(content)
  REQUIRE NoForbiddenSecretOrPrivateContent(content)
  preview = RenderExactPreviewAndDisclosureSummary(content, plan)
  plan.preview_content_digest = DigestCanonicalProjection(content)
  plan.plan_digest = DigestCanonicalPlanWithoutSecret(plan)
  result = COMMIT_REQUIRED(ProtectedPlanAndPreview(plan, preview))
  IF result != COMMITTED:
    RETURN ReconciliationRequired("EXPORT_PLAN_COMMIT_UNKNOWN")
  RETURN AwaitingExactConfirmation(plan)
END FUNCTION
```

Profils distincts des formats. Livrables de base : PDF de lecture, JSON signé, bundle complet chiffré/signé, selon politique. Copie sur disque hôte = chemin externe explicite. Aperçu du contenu sémantique, pas promesse d’identité binaire avec une enveloppe chiffrée à venir.

## 8. Confirmation à usage unique

```text
FUNCTION ConfirmDeliverablePlan(context, decision):
  plan = LoadProtectedPlan(decision.plan_ref)
  REQUIRE CurrentActorMayGenerateAndIfNeededRemit(context, plan)
  REQUIRE SourcePlanPreviewStillUnchanged(plan)
  REQUIRE DestinationAndProtectionStillMatch(plan)
  IF decision.kind IN [DEFER, REFUSE, CANCEL]:
    COMMIT_REQUIRED(RecordedNonApproval(plan, decision))
    RETURN NoExecutionAuthorized()
  REQUIRE decision.kind == CONFIRM
  REQUIRE DecisionIdentifiesExactPlan(decision, plan)
  approval = NewSingleUseApproval(
    actor_ref=CurrentActorReference(), audit_id=context.audit_id,
    source_snapshot_ref=plan.source_snapshot_ref, plan_digest=plan.plan_digest,
    credential_and_delegation_generations=CurrentAuthorityVersions(),
    issued_at=AvailableTimeWithConfidence(),
    expiry=ExpiryUnderApplicablePolicy(), consumed=FALSE)
  result = COMMIT_REQUIRED(ApprovalWithoutSecret(approval))
  IF result != COMMITTED:
    RETURN ReconciliationRequired("APPROVAL_COMMIT_UNKNOWN")
  RETURN ApprovedButNotYetExecuted(approval)
END FUNCTION
```

Changement déterminant : aperçu et confirmation à renouveler. Aucun rejeu. Pas de nouvelle saisie générale du code dirigeant sans exigence du contrat applicable.

## 9. Génération, contrôles et publication

```text
FUNCTION GenerateVerifyPublish(context, plan_ref):
  plan = LoadProtectedPlan(plan_ref)
  approval = LoadAssociatedApproval(plan)
  workspace = NONE
  LOCK ExportAndDestinationReservation(plan)
  TRY:
    REQUIRE SessionMandateDelegationStillValid(context, plan)
    REQUIRE CurrentActorMayGenerateAndIfNeededRemit(context, plan)
    REQUIRE ExactCurrentUnconsumedApproval(plan, approval)
    REQUIRE SourcePlanPreviewDestinationStillMatch(plan)
    REQUIRE FinalValidationAndIntegrityVerified(context)
    REQUIRE NOT BlockingSecurityIncident(context)
    REQUIRE SigningIdentityTrustAndTechnicalProfileUsable(plan)
    REQUIRE QuotaAndResourceReservationsSatisfied(plan)
    result = COMMIT_REQUIRED(
      PreparedAttemptAndSingleUseApprovalConsumption(plan, approval))
    IF result != COMMITTED:
      RETURN ReconciliationRequired("ATTEMPT_OR_APPROVAL_COMMIT_UNKNOWN")
    workspace = CreateProtectedWorkspaceOnA(plan)
    SetAndRecordExportState(plan, GENERATING)
    content = LoadFrozenProjection(plan)
    REQUIRE DigestCanonicalProjection(content) == plan.preview_content_digest
    IF UsesDedicatedSecretProtection(plan):
      secret_owner = StartControlledEphemeralSecretForApprovedAttempt(plan)
      REQUIRE SecretNeverSerializable(secret_owner)
    artifacts = GenerateSignEncryptAccordingToQualifiedContract(
      content, plan, workspace, optional_secret_handle=OpaqueHandleOnly())
    SetAndRecordExportState(plan, VERIFYING_PREPUBLICATION)
    REQUIRE SemanticsAndDisclosureValid(artifacts, plan)
    REQUIRE SignaturesAndExpectedSigningIdentityValid(artifacts, plan)
    REQUIRE EnvelopeInventoryAndHashesValid(artifacts, plan)
    REQUIRE NoCircularIntegrityReferences(artifacts)
    COMMIT_REQUIRED(ExpectedPublishedObjectsAndHashes(plan, artifacts))
    SetAndRecordExportState(plan, READY_TO_PUBLISH)
    REQUIRE SessionMandateDelegationStillValid(context, plan)
    REQUIRE CurrentActorMayGenerateAndIfNeededRemit(context, plan)
    REQUIRE DestinationIdentityStillMatchesApprovedPlan(plan)
    REQUIRE NoSilentOverwriteOrDestinationSubstitution(plan)
    SetAndRecordExportState(plan, PUBLISHING)
    write_result = WriteControlledArtifactsWithoutUniversalAtomicityClaim(
      artifacts, plan.destination)
    SetAndRecordExportState(plan, VERIFYING_WRITTEN_ARTIFACTS)
    observed = ReadBackExpectedDestinationObjects(plan)
    IF NOT CompleteFinalSetMatchesExpectedBytesAndStructures(observed, plan):
      RecordPartialMissingOrUnknownPublication(plan, write_result, observed)
      RETURN FailedPartialOrUnknownFromEvidence()
    receipt = BuildInternalProtectedReceiptWithoutSecret(plan, observed)
    result = COMMIT_REQUIRED(ReceiptAndPublishedVerifiedState(plan, receipt))
    IF result != COMMITTED:
      RETURN ReconciliationRequired("PUBLICATION_RECORD_COMMIT_UNKNOWN")
    IF UsesDedicatedSecretProtection(plan):
      MarkSecretAvailableForAuthorizedSeparateChannelRemittance(plan)
    RETURN PUBLISHED_VERIFIED(reception=NOT_CONFIRMED, opening=NOT_CONFIRMED)
  CATCH authorization_loss OR interruption:
    MaskSecretImmediatelyAndDenyNewAccess(plan)
    SafelyStopInFlightOperations(plan)
    RecordPossibleExternalCopiesWhenStorageAvailable(plan)
    MarkInterruptedReconciliationRequiredWhenPossible(plan)
    RETURN INTERRUPTED_RECONCILIATION_REQUIRED
  CATCH error:
    MaskSecretImmediatelyAndDenyNewAccess(plan)
    SafelyStopInFlightOperations(plan)
    RecordFailureWithoutAssumingNoExternalSideEffect(plan, error)
    RETURN FailedPartialOrUnknownFromEvidence()
  FINALLY:
    CleanupWorkspaceWhenSafeOrRecordPending(workspace, plan)
    ReleaseReservationsOnlyWhenSafeOtherwiseRetainBlocked(plan)
    UNLOCK ExportAndDestinationReservation(plan)
END FUNCTION
```

Le reçu reste interne, hors paquet déjà signé. Pas de promesse de publication atomique universelle. Succès uniquement après relecture des objets écrits.

## 10. Secret de remise

```text
FUNCTION HandleSecretRemittance(context, event):
  owner = ResolveControlledSecretOwner(event.attempt_ref)
  REQUIRE owner EXISTS
  REQUIRE PublicationVerifiedForAttempt(owner.attempt_ref)
  REQUIRE CurrentActorAuthorizedForSecretSession(context, owner)
  SWITCH event.kind:
    CASE REVEAL:
      REQUIRE SecretSessionWithinResolvedLifetimeLimits(owner)
      RevealThroughQualifiedSecureViewForAtMost60Seconds(owner)
      MaskOnDeadlineLockAuthorizationLossOrInterruption(owner)
      RETURN TemporarilyRevealedWithoutLoggingValue()
    CASE RECORD_SEPARATE_CHANNEL_REMITTANCE:
      REQUIRE ExplicitActorDeclaration(event)
      COMMIT_REQUIRED(RemittanceDeclarationWithoutSecretValue(event))
      RETURN DeclaredRemittanceNotRecipientReceipt()
    CASE CLOSE_SECRET_SESSION:
      MaskImmediatelyAndDenyNewRequests(owner)
      stop_result = StopAllControlledUses(owner)
      IF stop_result != CONFIRMED_STOPPED:
        RETURN SecretClosurePendingWithResourcesBlocked()
      DestroyControlledSecretBuffersAccordingToQualifiedContract(owner)
      COMMIT_REQUIRED(SecretSessionClosedWithoutValue(owner))
      RETURN SecretSessionClosed()
    DEFAULT: RETURN UnsupportedSecretAction()
END FUNCTION
```

Aucun secret dans plans, reçus, journaux ou B. Pas de récupération prétendue depuis B si le secret n’est plus disponible. Les bornes et le cycle de vie complet T5 restent applicables.

## 11. Réconciliation, suspension et reprise

```text
FUNCTION ReconcileStep8(context):
  REQUIRE AuditKeyAPresentAndAccessible()
  REQUIRE AuthorizedUnlockedSession(context)
  REQUIRE CheckpointAndJournalIntegrityAcceptable(context)
  uncertain = LoadUncertainCommittedOperations(context)
  FOR EACH operation IN uncertain:
    IF operation.kind IN [DRAFT_COMMIT, VALIDATION_COMMIT,
      APPROVAL_COMMIT, BACKUP_COMMIT, CLOSURE_COMMIT]:
      ResolveFromCommittedRecordsWithoutAssumingSuccess(operation)
      CONTINUE
    IF operation.kind == EXPORT_PUBLICATION:
      REQUIRE DestinationIdentifiedAndReadAccessAuthorized(operation)
      observed = ReadExistingDestinationObjectsWithoutModification(operation)
      IF ExactFinalSetMatchesStoredExpectedHashes(observed, operation):
        COMMIT_REQUIRED(
          RecoveredVerifiedPublicationWithoutArtifactRewrite(operation))
      ELSE:
        RecordPartialMissingOrUnknown(operation, observed)
        RequireNewPlanAndNewApprovalBeforeFurtherPublication(operation)
  REQUIRE NoModifyingOperationAutomaticallyReplayed()
  RETURN ResumeFromLastProvenStateOrRemainBlocked(context)
END FUNCTION

FUNCTION SuspendStep8(context, reason):
  StopLaunchingNewOperations()
  MaskSecretsAndDenyNewSecretAccess()
  SafeStopOrContainRunningOperations()
  IF ProtectedStorageWritable():
    COMMIT_REQUIRED(CheckpointWithPendingOperations(context, reason))
  ELSE: PreserveLastCommittedRecoveryAnchor()
  RETURN SuspendedWithoutAssumingInFlightSuccess()
END FUNCTION

FUNCTION ResumeStep8(context):
  REQUIRE AuditKeyAPresentAndAccessible()
  REQUIRE AuthorizedUnlockedSession(context)
  REQUIRE CheckpointAndJournalIntegrityAcceptable(context)
  RETURN ReconcileStep8(context)
END FUNCTION
```

## 12. Sauvegarde B

```text
FUNCTION PrepareAndRunBackupB(context, event):
  REQUIRE context.report_state == VALIDATED
  REQUIRE MandatoryDeliverablesPublishedAndVerified(context)
  REQUIRE NoIncompatibleOperationOrSecretSessionActive(context)
  REQUIRE MayPrepareBackupB(CurrentActor(), context)
  IF event.kind == REQUEST_PREPARATION:
    backup_plan = PrepareBackupPlanUnderDedicatedBContract(context)
    REQUIRE BackupBIsDistinctFromExternalRemittanceProtection(backup_plan)
    REQUIRE NoExportRemittanceSecretIncluded(backup_plan)
    IF NOT SuitableClientSupportBPresent(backup_plan):
      RETURN BackupPendingClientSupport()
    REQUIRE BackupAuthorizationAndProtectionResolved(backup_plan)
    COMMIT_REQUIRED(ProtectedBackupPlan(backup_plan))
    RETURN PresentBackupPlanForRequiredConfirmation(backup_plan)
  REQUIRE event.kind == CONFIRM_AND_RUN
  REQUIRE ExactBackupPlanConfirmationValid(event)
  result = ExecuteAndVerifyBackupAccordingToDedicatedBContract(event)
  COMMIT_REQUIRED(BackupResultWithoutSecret(result))
  IF result.status != VERIFIED:
    context.step8_state = BACKUP_PENDING
    RETURN BackupPending(preserve_verified_exports=TRUE,
      automatic_external_redelivery=FALSE)
  context.step8_state = CLOSURE_PENDING
  RETURN BackupVerified()
END FUNCTION
```

Formats, facteurs de récupération et vérification de B restent soumis à son contrat spécialisé.

## 13. Clôture V1

```text
FUNCTION CloseStep8(context):
  REQUIRE context.report_state == VALIDATED
  REQUIRE ValidationRecordAndValidatedReportIntegrityVerified(context)
  REQUIRE MandatoryDeliverablesPublishedAndVerified(context)
  REQUIRE BackupBVerified(context)
  REQUIRE NOT BlockingSecurityIncident(context)
  REQUIRE NoIncompatibleOperationActive(context)
  REQUIRE NoActiveSecretSessionPreventingClosure(context)
  REQUIRE NoUnreconciledPersistenceOrPublicationOutcome(context)
  REQUIRE MayFinalizeMission(CurrentActor(), context)
  closure = BuildClosureRecord(
    validated_report_ref=context.validated_report_ref,
    verified_deliverable_refs=VerifiedMandatoryDeliverableReferences(),
    backup_verification_ref=context.backup_ref,
    limitations_and_pending_cleanup=ExplicitResidualLimits(),
    temporal_information=AvailableTimeWithConfidence())
  result = COMMIT_REQUIRED(ClosureAndFinalCheckpoint(closure))
  IF result != COMMITTED:
    RETURN ReconciliationRequired("CLOSURE_COMMIT_UNKNOWN")
  context.step8_state = CLOSED
  RETURN Closed(no_automatic_external_delivery=TRUE,
    no_recipient_receipt_assumed=TRUE, no_recipient_opening_assumed=TRUE,
    no_automatic_purge=TRUE, no_interactive_follow_up_module_opened=TRUE)
END FUNCTION
```

## 14. Contrats spécialisés et dépendances ouvertes

- Persistance protégée : écritures confirmées, états incertains, intégrité et reprise.
- Moteur de règles : règles versionnées, preuves, qualification, priorités et réserves.
- Droits : identité, session, mandat, délégation et révocation.
- Génération/protection : formats, signatures, chiffrement et inventaires selon le document maître.
- Secrets : mémoire contrôlée, révélation, masquage, arrêt sûr et destruction.
- Writer/lecteur : écriture bornée, non-écrasement et relecture effective.
- B : préparation, autorisation, protection, vérification et récupération selon contrat.

Dépendances non résolues par la seule présente rédaction : contrat interne H-03 ; protocole concret de COMMIT_REQUIRED ; mapping aux identifiants et états réels ; politiques de sélection des exécutions ; raccordement B ; disponibilité et qualification des capacités techniques. Aucun helper nommé ne vaut implémentation.

## 15. Vérification documentaire après rédaction

Nature : revue des exigences et des enchaînements, sans exécution ni qualification.

| Contrôle | Résultat de lecture |
|---|---|
| Seuil hôte 70 %, couples applicables | Présent |
| Pas de compensation réseau ni seuil supplémentaire par poste | Présent |
| Inconnus/refus au dénominateur ; nul non assimilé à 100 % | Présent |
| Validation dirigeant, version précise, conservation depuis validation | Présent |
| Version validée immuable | Présent |
| Profil distinct du format, source validée correspondante | Présent |
| Accord exact et usage unique | Présent |
| Droits revérifiés avant écriture externe | Présent |
| Chiffrement externe et absence de secrets exportés | Présent |
| Parité PDF/JSON, métadonnées, annexes | Présent |
| Succès après relecture des objets écrits | Présent |
| Publication distincte de réception et ouverture | Présent |
| Réconciliation sans recopie automatique | Présent |
| Échec B sans export répété | Présent |
| Clôture distincte de validation, suivi interactif hors V1 | Présent |

### Parcours défavorables examinés par lecture

| Scénario | Comportement attendu |
|---|---|
| Couverture 69 % | Restitution interne d’avancement seulement |
| Conclusion défavorable suffisamment étayée | Couverte, non assimilée à conforme |
| Changement du candidat avant décision | Refus de décision sur ancienne version |
| Révocation avant écriture | Arrêt sûr et réconciliation |
| Copie partielle | Aucun PUBLISHED_VERIFIED |
| Copie complète, enregistrement du reçu incertain | Réconciliation sans réécriture des artefacts |
| Échec après consommation d’accord | Pas de rejeu ; nouvelle approbation pour nouvelle publication |
| Secret détruit avant remise | Pas de récupération prétendue depuis B |
| B échoue après export | Export conservé, clôture en attente |
| A retirée pendant écriture | Dernier état confirmé conservé comme ancrage |

### Limites de la vérification

Aucune contradiction manifeste n’a été relevée par cette revue avec les exigences principales examinées. Ce constat ne prouve ni la complétude de chaque contrat auxiliaire, ni l’absence de défaut d’implémentation. Les dépendances de la section 14 restent ouvertes. Cette version n’est ni gelée, ni immédiatement exécutable, ni qualifiée.

## 16. Références documentaires utilisées

- Audit/reference-generale-v1-edition-travail.md : couverture, rapport, validation, B, clôture et orchestration.
- Audit/AAK_Export_v2.md : document maître des exports, révision 2.0, 29 octobre 2026 ; préparation, confirmation, publication, secrets et réconciliation.
- Audit/bloc-6-revue-corpus-et-reference-consolidation.md : hiérarchie du corpus et corrections de consolidation.

Cette livraison est une mise en document de la rédaction proposée dans l’échange. Elle ne modifie aucun fichier source du projet et ne constitue pas une nouvelle validation utilisateur des choix proposés.
