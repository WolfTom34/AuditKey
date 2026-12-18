import type { CockpitBridge } from "./bridge";
import type {
  AlfredBlockDto,
  CapabilityEntryDto,
  CapabilityManifestDto,
  ExportDeliveryDto,
  MissionConfigDto,
  MissionSummaryDto,
  PurgeMissionDto,
  ReaderAxesDto,
  SecretHandleDto,
  UiEventDto,
  UiProjectionDto
} from "./types";

const initial = (): UiProjectionDto => ({
  phase: "ACTIVATION",
  orderStatus: "ABSENT",
  orderRecap: null,
  company: null,
  license: null,
  gates: [],
  routeStage: 3,
  actor: "NONE",
  accompanimentMode: "NONE",
  stage4Section: "S01",
  stage4ConfirmedMode: "NONE",
  stage5Completed: false,
  stage5D01Done: false,
  stage5D02Done: false,
  auditorMode: null,
  stage5D03Done: false,
  stage5D04Done: false,
  stage5D05Done: false,
  stage5D06Issued: false,
  stage5D06HandedOver: false,
  stage5D07Done: false,
  directorSessionActive: false,
  auditorSessionActive: false,
  auditorResumeAvailable: false,
  auditorCodeExpired: false,
  auditorRenewalRequired: false,
  recoveryRequired: false,
  recoveryIntentId: null,
  candidateDigest: "00".repeat(32),
  networkAssets: 0,
  networkTargets: 0,
  targetObservations: [],
  networkMode: "SIMULATED",
  networkPassState: "IDLE",
  networkPassIndex: 0,
  networkPairsDone: 0,
  networkPairsTotal: 0,
  hostOnlyPath: false,
  ecProposalPresent: false,
  ecProposalApproved: false,
  ecProposalConsumed: false,
  ecProposalApplied: false,
  ecQualification: {
    os: "macos",
    build: "26B131",
    evidenceDigest: null,
    actions: [],
    hostBuildMatches: true,
    helperAvailable: true
  },
  ecVerifiedCount: 0,
  ecRolledBackCount: 0,
  ecOutcomes: [],
  targetListDigest: null,
  hostIncluded: 0,
  hostSessions: [],
  parc: { rooms: [], devices: [] },
  rescan: { available: false, changes: [], exclusions: [] },
  reportSections: [],
  h26DeclarationPresent: false,
  h26DeclarationTestDateUtcS: null,
  h26DeclarationDeclaredAtUtcS: null,
  h26DeclarationDigest: null,
  findings: [],
  actions: [],
  hostCoverage: {
    numerator: 0,
    denominator: 0,
    scopeIntegrityValid: true,
    thresholdMet: false,
    provenUnfavorableCount: 0
  },
  reportState: "NOT_PREPARED",
  step8State: "PREPARATION",
  exportState: "NONE",
  backupBState: "NOT_STARTED",
  secretDeadlineMonoMs: null,
  secretRemainingMs: null,
  secretSessionActive: false,
  secretSessionRemainingMs: null,
  sessionLocked: false,
  notices: [],
  simulated: true,
  realEvidence: false,
  simulatedEvidence: false,
  networkPlanApproved: false,
  safePaused: false,
  r20Approvals: [],
  exportSecretAvailable: false,
  handoverPending: false
});

export class MockBridge implements CockpitBridge {
  runtimeProfile(): Promise<"production" | "test-harness"> {
    return Promise.resolve("test-harness");
  }

  private projection: UiProjectionDto | null = null;
  private missions: MissionSummaryDto[] = [];
  private handoverRead = false;
  private exportSecretRead = false;

  async createMission(config: MissionConfigDto): Promise<UiProjectionDto> {
    this.projection = { ...initial(), notices: ["Mission de démonstration créée."] };
    const now = Math.floor(Date.now() / 1000);
    this.missions = [
      ...this.missions.filter((mission) => mission.auditId !== config.auditId),
      {
        auditId: config.auditId,
        assetId: config.assetId,
        state: "ACTIVE",
        createdAtUtcS: now,
        lastActivityUtcS: now,
        closedAtUtcS: null,
        retentionDeadlineUtcS: now + 31_536_000,
        retentionBasis: "LAST_ACTIVITY",
        displayName: null
      }
    ];
    return this.copy();
  }

  async openMission(config: MissionConfigDto): Promise<UiProjectionDto> {
    return this.createMission(config);
  }

  async listMissions(_keyADir: string): Promise<MissionSummaryDto[]> {
    return this.missions.map((mission) => ({ ...mission }));
  }

  async setNextAuditDue(
    _keyADir: string,
    auditId: string,
    dueUtcS: number
  ): Promise<void> {
    this.missions = this.missions.map((mission) =>
      mission.auditId === auditId ? { ...mission, nextAuditDueUtcS: dueUtcS } : mission
    );
  }

  async archiveMission(_keyADir: string, auditId: string): Promise<void> {
    this.missions = this.missions.map((mission) =>
      mission.auditId === auditId ? { ...mission, state: "ARCHIVED" } : mission
    );
  }

  async purgeMission(
    _keyADir: string,
    auditId: string,
    _directorSecret: import("./types").SecretHandleDto,
    confirmed: boolean
  ): Promise<PurgeMissionDto> {
    if (!confirmed) {
      return { status: "REFUSED", planDigest: "00".repeat(32), verifiedLocations: [] };
    }
    this.missions = this.missions.map((mission) =>
      mission.auditId === auditId ? { ...mission, state: "PURGED" } : mission
    );
    return { status: "PURGED", planDigest: "11".repeat(32), verifiedLocations: [] };
  }

  async getProjection(): Promise<UiProjectionDto | null> {
    return this.projection ? this.copy() : null;
  }

  async dispatch(event: UiEventDto): Promise<UiProjectionDto> {
    if (!this.projection) {
      throw new Error("no mission created yet");
    }
    const p = this.projection;
    switch (event.type) {
      case "activate":
        p.phase = "PRESENTATION";
        p.routeStage = 4;
        p.actor = "BOOTSTRAP";
        p.notices = ["Activation confirmée sur Clé A."];
        break;
      case "stage4":
        if (event.event.type === "requestStage5Handoff") {
          p.phase = "DECLARATIONS";
          p.routeStage = 5;
          p.stage4ConfirmedMode = "COMPRENDRE";
          p.accompanimentMode = "COMPRENDRE";
        }
        break;
      case "stage5D01":
        p.stage5D01Done = true;
        break;
      case "stage5D02":
        p.stage5D02Done = true;
        break;
      case "stage5D03":
        p.stage5D03Done = true;
        break;
      case "pauseSafe":
        p.safePaused = true;
        break;
      case "resumeSafe":
        p.safePaused = false;
        break;
      case "stage5D04":
        p.stage5D04Done = true;
        p.directorSessionActive = true;
        p.actor = "DIRECTOR";
        break;
      case "stage5D05":
        p.stage5D05Done = true;
        break;
      case "stage5D06IssueAuditor":
        p.stage5D06Issued = true;
        p.stage5D06HandedOver = false;
        p.stage5D07Done = false;
        p.handoverPending = true;
        p.auditorResumeAvailable = false;
        p.auditorCodeExpired = false;
        p.auditorRenewalRequired = false;
        break;
      case "stage5D06Handover":
        p.stage5D06HandedOver = true;
        p.handoverPending = false;
        break;
      case "stage5D07AuditorEntry":
        p.stage5D07Done = true;
        p.auditorSessionActive = true;
        p.auditorResumeAvailable = true;
        p.auditorCodeExpired = false;
        p.auditorRenewalRequired = false;
        p.actor = "AUDITOR";
        break;
      case "resumeDirector":
        p.directorSessionActive = true;
        p.actor = "DIRECTOR";
        break;
      case "resumeAuditor":
        p.auditorSessionActive = true;
        p.actor = "AUDITOR";
        break;
      case "reconcileDispatch":
        p.recoveryRequired = false;
        p.recoveryIntentId = null;
        break;
      case "stage5RequestNetworkPreparation":
        p.stage5Completed = true;
        p.phase = "NETWORK";
        p.routeStage = 6;
        break;
      case "stage6ApproveNetworkPlan":
        p.networkPlanApproved = true;
        p.notices = ["Plan réseau approuvé en mode TEST."];
        break;
      case "stage6ApproveR20Probe": {
        if (
          !p.r20Approvals.some(
            (approval) =>
              approval.consumedAtUtcS == null &&
              approval.targetIpv4 === event.address
          )
        ) {
          p.r20Approvals = [
            ...p.r20Approvals,
            {
              approvalId: p.r20Approvals.length + 1,
              targetIpv4: event.address,
              scopeVersion: 1,
              createdAtUtcS: 1_700_000_000,
              consumedAtUtcS: null
            }
          ];
        }
        break;
      }
      case "stage6ExecuteR20Probe":
        p.r20Approvals = p.r20Approvals.map((approval) =>
          approval.approvalId === event.approvalId
            ? { ...approval, consumedAtUtcS: 1_700_000_001 }
            : approval
        );
        break;
      case "stage6RunNetwork":
        p.networkAssets = 1;
        p.phase = "HOSTS";
        p.routeStage = 7;
        break;
      case "stage7SubmitH26Declaration":
        p.h26DeclarationPresent = true;
        p.h26DeclarationTestDateUtcS = event.testDateUtcS;
        p.h26DeclarationDeclaredAtUtcS = 1_700_000_000;
        p.h26DeclarationDigest = "cd".repeat(32);
        p.notices = ["Déclaration H26 enregistrée (DÉCLARATIF_SANS_VERDICT)."];
        break;
      case "stage7RunBaseline":
        p.hostIncluded = 1;
        p.hostCoverage = {
          numerator: 22,
          denominator: 25,
          scopeIntegrityValid: true,
          thresholdMet: true,
          provenUnfavorableCount: 2
        };
        p.realEvidence = true;
        p.simulatedEvidence = true;
        p.phase = "REPORT";
        p.routeStage = 8;
        break;
      case "stage8RecordAction":
        p.actions = [
          ...p.actions,
          {
            actionId: p.actions.length + 1,
            findingRuleIds: event.findingRuleIds,
            kindCode: event.kind === "ACCEPTATION_DE_RISQUE" ? 4 : 1,
            kind: event.kind,
            modeCode: event.mode === "EC" ? 2 : event.mode === "HV1" ? 3 : 1,
            mode: event.mode,
            statusCode: 1,
            status: "Proposee",
            proposalJustification: event.justification ?? null,
            decisionJustification: null,
            confirmedBy: null,
            confirmed: false,
            createdAtUtcS: 1_700_000_000,
            updatedAtUtcS: 1_700_000_000
          }
        ];
        p.notices = ["Action proposée ; confirmation explicite requise."];
        break;
      case "stage8ConfirmAction":
        p.actions = p.actions.map((action) =>
          action.actionId === event.actionId
            ? { ...action, statusCode: 3, status: "Approuvee", confirmedBy: 1, confirmed: true }
            : action
        );
        break;
      case "stage8DirectorConfirmAction":
        p.actions = p.actions.map((action) =>
          action.actionId === event.actionId
            ? { ...action, statusCode: 3, status: "Approuvee", confirmedBy: 2, confirmed: true }
            : action
        );
        break;
      case "stage8RefuseAction":
        p.actions = p.actions.map((action) =>
          action.actionId === event.actionId
            ? { ...action, statusCode: 4, status: "Refusee", decisionJustification: event.justification, confirmed: false, confirmedBy: null }
            : action
        );
        break;
      case "stage8DeferAction":
        p.actions = p.actions.map((action) =>
          action.actionId === event.actionId
            ? { ...action, statusCode: 5, status: "Differee", decisionJustification: event.justification, confirmed: false, confirmedBy: null }
            : action
        );
        break;
      case "stage8PrepareReport":
        p.reportState = "DRAFT_READY";
        p.step8State = "REPORT_REVIEW";
        p.candidateDigest = "ab".repeat(32);
        break;
      case "stage8SubmitCandidate":
        p.reportState = "AWAITING_DIRECTOR_VALIDATION";
        p.step8State = "DIRECTOR_DECISION";
        break;
      case "stage8ValidateDirector":
        p.reportState = "VALIDATED";
        p.step8State = "DELIVERABLES";
        break;
      case "stage8PrepareDeliverables":
        p.exportState = "AWAITING_CONFIRMATION";
        p.step8State = "DELIVERABLES";
        break;
      case "stage8PublishDeliverables":
        p.exportState = "PUBLISHED_VERIFIED";
        p.step8State = "SECRET_REMITTANCE_PENDING";
        p.exportSecretAvailable = true;
        p.secretSessionActive = true;
        p.secretSessionRemainingMs = 600_000;
        break;
      case "stage8RevealExportSecret":
        this.exportSecretRead = false;
        p.secretDeadlineMonoMs = 60_000;
        p.secretRemainingMs = 60_000;
        break;
      case "stage8CloseExportSecret":
        p.step8State = "BACKUP_PENDING";
        p.exportSecretAvailable = false;
        p.secretDeadlineMonoMs = null;
        p.secretRemainingMs = null;
        p.secretSessionActive = false;
        p.secretSessionRemainingMs = null;
        break;
      case "stage8BackupAndClose":
        p.backupBState = "SIMULATED";
        p.step8State = "CLOSED";
        p.phase = "CLOSED";
        p.routeStage = 9;
        break;
      default:
        break;
    }
    return this.copy();
  }

  async submitSecret(purpose: string, _bytes: Uint8Array): Promise<SecretHandleDto> {
    if (purpose === "DIRECTOR_CODE") {
      return { slot: 0, generation: 1, kind: 1, roleTag: 1 };
    }
    if (purpose === "AUDITOR_CODE") {
      return { slot: 1, generation: 1, kind: 2, roleTag: 2 };
    }
    if (purpose === "ORDER_PASSPHRASE") {
      return { slot: 3, generation: 1, kind: 7, roleTag: 1 };
    }
    return { slot: 3, generation: 1, kind: 3, roleTag: 2 };
  }

  async readHandoverCode(): Promise<Uint8Array> {
    if (this.handoverRead) {
      throw new Error("handover code already read");
    }
    this.handoverRead = true;
    return new TextEncoder().encode("12345678");
  }

  async readVolumeRecoveryCode(): Promise<Uint8Array> {
    return new TextEncoder().encode(
      "AAAA-BBBB-CCCC-DDDD-EEEE-FFFF-GGGG-HHHH-IIII-JJJJ-KKKK-LLLL"
    );
  }

  async confirmVolumeRecoverySaved(): Promise<void> {
    return Promise.resolve();
  }

  async volumeRecoveryStatus(): Promise<boolean> {
    return true;
  }

  async restoreVolumeRecovery(_request: import("./types").RestoreVolumeRequest): Promise<void> {
    return Promise.resolve();
  }

  async rotateVolumePassphrase(
    _request: import("./types").RotateVolumePassphraseRequest
  ): Promise<void> {
    return Promise.resolve();
  }

  async readExportSecret(): Promise<Uint8Array> {
    if (
      this.exportSecretRead ||
      !this.projection?.exportSecretAvailable ||
      !this.projection.secretSessionActive
    ) {
      throw new Error("no export secret available");
    }
    this.exportSecretRead = true;
    // Mirror the backend: a single read destroys the buffer and ends the remittance session.
    this.projection.exportSecretAvailable = false;
    this.projection.secretSessionActive = false;
    this.projection.secretRemainingMs = null;
    this.projection.secretDeadlineMonoMs = null;
    this.projection.step8State = "BACKUP_PENDING";
    return new TextEncoder().encode("EXPORT-SECRET-DEMO");
  }

  async openReportReader(): Promise<void> {
    return undefined;
  }

  async readRecoveryKey(): Promise<Uint8Array> {
    if (!this.projection?.recoveryKeyPending) {
      throw new Error("no recovery key pending");
    }
    this.projection.recoveryKeyPending = false;
    return new TextEncoder().encode("123456-789012-345678-901234-567890-123456-789012-345678");
  }

  async askAlfred(_contentId: string, mode: string): Promise<AlfredBlockDto> {
    return {
      contentId: "DEMO",
      mode,
      summaryFr: "Explication locale de démonstration, sans accès réseau ni secret.",
      summaryEn: "Local demonstration explanation, with no network or secret access.",
      limitsReminderFr:
        "Limite importante : démonstration TEST, aucune conclusion de conformité n’est créée.",
      limitsReminderEn:
        "Important limit: TEST demonstration, no compliance conclusion is created."
    };
  }

  async injectIncident(kind: string): Promise<UiProjectionDto> {
    if (!this.projection) {
      throw new Error("no mission created yet");
    }
    this.projection.notices = [`Incident ${kind} injecté en mode TEST.`];
    return this.copy();
  }

  async onProjectionChanged(
    _handler: (projection: UiProjectionDto) => void
  ): Promise<() => void> {
    return () => undefined;
  }

  async capabilityManifest(): Promise<CapabilityManifestDto> {
    const entries: CapabilityEntryDto[] = Array.from({ length: 26 }, (_, index) => {
      const number = index + 1;
      const control = `H${String(number).padStart(2, "0")}`;
      const implementedOnMac = [
        1, 4, 5, 6, 7, 8, 10, 12, 13, 14, 16, 17, 18, 22, 24, 25, 26
      ].includes(number);
      const implementedOnWindows = [
        1, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21,
        22, 24, 25, 26
      ].includes(number);
      const macosNotApplicable = [15, 19, 21].includes(number);
      const macosUnavailable = number === 3 ? 30 : number === 20 ? 1120 : null;
      const declared = number === 26;
      return {
        control,
        macos: declared
          ? "DECLARED"
          : macosUnavailable
            ? "UNAVAILABLE"
            : macosNotApplicable
              ? "NOT_APPLICABLE_WITH_REASON"
              : implementedOnMac
                ? "IMPLEMENTED_UNTESTED"
                : "SPECIFIED_NOT_DELIVERED",
        macosReason: declared ? null : macosUnavailable ?? (macosNotApplicable ? number : null),
        windows: declared
          ? "DECLARED"
          : implementedOnWindows
            ? "IMPLEMENTED_UNTESTED"
            : "SPECIFIED_NOT_DELIVERED",
        windowsReason: null
      };
    });
    return { entries, simulated: true };
  }

  async verifyExportAxes(): Promise<ReaderAxesDto> {
    return {
      integrity: "VERIFIED",
      identity: "TEST_SOFTWARE",
      trust: "NOT_QUALIFIED",
      time: "NOT_VERIFIED",
      freshness: "UNKNOWN",
      disclosure: "CLEAR_REPORT",
      recipientBinding: "UNBOUND",
      osBuild: "TEST macOS",
      encryptionProfile: "SECRET-SCRYPT-V1"
    };
  }

  async deliverExportPackage(): Promise<ExportDeliveryDto> {
    return { status: "DELIVERED_TEST_LOCAL", copiedFiles: 4 };
  }

  private copy(): UiProjectionDto {
    return JSON.parse(JSON.stringify(this.projection)) as UiProjectionDto;
  }
}
