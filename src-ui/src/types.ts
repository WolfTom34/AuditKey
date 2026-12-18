export type Phase =
  | "ACTIVATION"
  | "PRESENTATION"
  | "DECLARATIONS"
  | "NETWORK"
  | "HOSTS"
  | "REPORT"
  | "CLOSED";

import type { LicenseRecordDto, ScreenGateDto } from "./v2465/license";

export type Mode = "NONE" | "PAS_A_PAS" | "COMPRENDRE" | "DETAILS";
export type Section = "S01" | "S02" | "S03" | "S04" | "S05" | "S06" | "S07";
export type ReportState =
  | "NOT_PREPARED"
  | "REVIEW_REQUIRED"
  | "DRAFT_READY"
  | "AWAITING_DIRECTOR_VALIDATION"
  | "VALIDATED";
export type Step8State =
  | "PREPARATION"
  | "REPORT_REVIEW"
  | "DIRECTOR_DECISION"
  | "DELIVERABLES"
  | "SECRET_REMITTANCE_PENDING"
  | "BACKUP_PENDING"
  | "CLOSURE_PENDING"
  | "SUSPENDED"
  | "CLOSED";
export type ExportState =
  | "NONE"
  | "AWAITING_CONFIRMATION"
  | "APPROVED"
  | "PUBLISHED_VERIFIED"
  | "FAILED_PARTIAL_OR_UNKNOWN"
  | "INTERRUPTED_RECONCILIATION_REQUIRED";
export type BackupState =
  | "NOT_STARTED"
  | "PENDING_CLIENT_KEY"
  | "RUNNING"
  | "VERIFIED"
  | "SIMULATED"
  | "FAILED"
  | "UNKNOWN";

export interface SecretHandleDto {
  slot: number;
  generation: number;
  kind: number;
  roleTag: number;
}

export interface RestoreVolumeRequest {
  keyADir: string;
  keyAId: string;
  recoveryCode: SecretHandleDto;
  newPassphrase: SecretHandleDto;
  confirmReplace: boolean;
}

export interface RotateVolumePassphraseRequest {
  keyADir: string;
  keyAId: string;
  oldPassphrase: SecretHandleDto;
  newPassphrase: SecretHandleDto;
}

export interface MissionConfigDto {
  auditId: string;
  keyAId: string;
  assetId: string;
  keyADir: string;
  keyBDir: string;
  envelopeId: string;
  environment: "TEST" | "PRODUCTION";
  targetOs: "MACOS" | "WINDOWS" | "OTHER";
  targetBuild?: string;
  networkMode: "SIMULATED" | "REAL";
  freeBytes: number;
  backupBRealTest: boolean;
  previousAuditId?: string | null;
}

export interface MissionSummaryDto {
  auditId: string;
  assetId: string;
  state: "ACTIVE" | "ARCHIVED" | "PURGED";
  createdAtUtcS: number;
  lastActivityUtcS: number;
  closedAtUtcS: number | null;
  retentionDeadlineUtcS: number;
  retentionBasis: string;
  displayName: string | null;
  /** v3 — séquence monotone, absente des anciens fixtures. */
  auditSequence?: number;
  /** v3 — audit précédent, hex. */
  previousAuditId?: string | null;
  /** v3 — licence liée. */
  licenseId?: string | null;
  /** v3 — prochain audit dû, UTC secondes. */
  nextAuditDueUtcS?: number | null;
  /** v3 — digest du rapport publié, hex. */
  reportDigest?: string | null;
  /** v3 — profil de clôture. */
  closureProfile?: string | null;
}

export interface PurgeMissionDto {
  status: "PURGED" | "UNKNOWN" | "REFUSED";
  planDigest: string;
  verifiedLocations: string[];
}

export interface CoverageDto {
  numerator: number;
  denominator: number;
  scopeIntegrityValid: boolean;
  thresholdMet: boolean;
  provenUnfavorableCount: number;
}

export interface FindingDto {
  hostAssetId?: string | null;
  module?: number;
  family?: "HOST" | "NETWORK";
  ruleId: number;
  controlCode: number;
  priorityCode: number;
  covered: boolean;
  unfavorable: boolean;
}

export interface ActionDto {
  actionId: number;
  findingRuleIds: number[];
  kindCode: number;
  kind: string;
  modeCode: number;
  mode: string;
  statusCode: number;
  status: string;
  proposalJustification: string | null;
  decisionJustification: string | null;
  confirmedBy: number | null;
  decidedBy?: number | null;
  hostAssetId?: string | null;
  confirmed: boolean;
  createdAtUtcS: number;
  updatedAtUtcS: number;
  manualDeclaredAtUtcS?: number | null;
  manualVerifiedAtUtcS?: number | null;
}

export interface HostSessionViewDto {
  slot: number;
  assetId: string;
  displayName: string;
  state: string;
  status: string;
  recordLen: number;
  reviewMask: number;
  identityVerified?: boolean;
}

export interface ParcRoomViewDto {
  id: number;
  name: string;
  order: number;
  x?: number | null;
  y?: number | null;
  floor?: number | null;
  tone?: number | null;
  alertCount?: number | null;
}

export interface ParcDeviceViewDto {
  id: number;
  roomId: number;
  label: string;
  deviceType?: string;
  assetId: string | null;
  ipv4: string | null;
  mac: string | null;
  serial: string | null;
  source: string;
  state: string;
  exclusionReason: string | null;
}

export interface ReportSectionViewDto {
  id: string;
  title: string;
  lines: string[];
}

export interface ParcViewDto {
  rooms: ParcRoomViewDto[];
  devices: ParcDeviceViewDto[];
}

export interface RescanChangeDto {
  kind: string;
  name: string;
  detail: string;
}

export interface RescanExclusionDto {
  deviceId: number;
  name: string;
  reason: string;
  matched: boolean;
  review: "keep" | "lift" | null;
}

export interface RescanDto {
  available: boolean;
  changes: RescanChangeDto[];
  exclusions: RescanExclusionDto[];
}

export interface OrderRecapDto {
  orderId: string;
  company: string;
  director: string;
  contractReference: string;
  documents: number;
  product: string;
  licenseDays: number;
}

/** Profil entreprise V2 exposé par la projection. */
export interface CompanyProfileDto {
  legalName: string;
  siret: string;
  sector: string;
  directorFirstName: string;
  directorLastName: string;
  directorRole: string;
  directorRoleOther: string | null;
  directorEmail: string;
  directorPhone: string | null;
  employees: number;
  sites: Array<{ name: string; city: string }>;
  estimatedWorkstations: number | null;
  management: string;
  activity: string;
  perceivedRiskLevel: string;
  perceivedRiskNote: string | null;
  orderReference: string;
  contractSignedAt: string;
  termsVersion: string;
  termsAcceptedAt: string;
  product: string;
  licenseDays: number;
}

export interface EcOutcomeViewDto {
  remediation: string;
  status: string;
  verified: boolean;
  rolledBack: boolean;
  evidenceSha: string;
}

export interface UiProjectionDto {
  phase: Phase;
  orderStatus: string;
  orderRecap: OrderRecapDto | null;
  company: CompanyProfileDto | null;
  license: LicenseRecordDto | null;
  gates: ScreenGateDto[];
  routeStage: number;
  actor: string;
  accompanimentMode: Mode;
  stage4Section: Section;
  stage4ConfirmedMode: Mode;
  stage5Completed: boolean;
  stage5D01Done: boolean;
  stage5D02Done: boolean;
  auditorMode: string | null;
  stage5D03Done: boolean;
  stage5D04Done: boolean;
  stage5D05Done: boolean;
  stage5D06Issued: boolean;
  stage5D06HandedOver: boolean;
  stage5D07Done: boolean;
  directorSessionActive: boolean;
  auditorSessionActive: boolean;
  auditorResumeAvailable: boolean;
  auditorCodeExpired: boolean;
  auditorRenewalRequired: boolean;
  recoveryRequired: boolean;
  recoveryIntentId: number | null;
  candidateDigest: string;
  networkAssets: number;
  networkTargets: number;
  networkMode: "SIMULATED" | "REAL";
  elevated?: boolean;
  networkPassState: "IDLE" | "RUNNING" | "PAUSED_AWAITING_DECISION" | "COMPLETED";
  networkPassIndex: number;
  networkPairsDone: number;
  networkPairsTotal: number;
  hostOnlyPath: boolean;
  ecProposalPresent: boolean;
  ecProposalApproved: boolean;
  ecProposalConsumed: boolean;
  ecProposalApplied: boolean;
  ecProposalRiskClass?: number | null;
  ecProposalTargetKind?: number | null;
  ecProposalTarget?: EcTargetDto | null;
  ecQualification: EcQualificationDto;
  ecVerifiedCount: number;
  ecRolledBackCount: number;
  ecOutcomes: EcOutcomeViewDto[];
  recoveryKeyPending?: boolean;
  targetObservations: Array<{
    ipv4: string;
    mac: string | null;
    status: "CONFIRMED" | "CONFLICT" | "TO_QUALIFY" | "OBSERVED_CONFIRMED" | "TO_IDENTIFY" | "EXCLUDED";
  }>;
  targetListDigest: string | null;
  hostIncluded: number;
  hostSessions: HostSessionViewDto[];
  parc: ParcViewDto;
  rescan: RescanDto;
  reportSections: ReportSectionViewDto[];
  h26DeclarationPresent: boolean;
  h26DeclarationTestDateUtcS: number | null;
  h26DeclarationDeclaredAtUtcS: number | null;
  h26DeclarationDigest: string | null;
  findings: FindingDto[];
  actions: ActionDto[];
  hostCoverage: CoverageDto;
  reportState: ReportState;
  step8State: Step8State;
  exportState: ExportState;
  backupBState: BackupState;
  secretDeadlineMonoMs: number | null;
  secretRemainingMs: number | null;
  secretSessionActive: boolean;
  secretSessionRemainingMs: number | null;
  sessionLocked: boolean;
  volumeRecoveryHandle?: SecretHandleDto | null;
  notices: string[];
  simulated: boolean;
  realEvidence: boolean;
  simulatedEvidence: boolean;
  networkPlanApproved: boolean;
  safePaused: boolean;
  r20Approvals: Array<{
    approvalId: number;
    targetIpv4: string;
    scopeVersion: number;
    createdAtUtcS: number;
    consumedAtUtcS?: number | null;
  }>;
  exportSecretAvailable: boolean;
  handoverPending: boolean;
  closureProfile?: "DEMO" | "COMPLETE";
  closureGates?: ClosureGateDto[];
  closureReserves?: number[];
  closureRecordPresent?: boolean;
  closureClosedAtUtcS?: number | null;
  closureRetentionExpiresUtcS?: number | null;
  updateCheckPerformed?: boolean;
  updateCheckStatus?: "UPDATES_AVAILABLE" | "NO_UPDATES_FOUND" | "SOURCE_UNREACHABLE" | "ERROR" | "NOT_CHECKED";
  updateCheckCount?: number;
  updateCheckSource?: string;
  supportStatus?: "SUPPORTED" | "SUPPORT_ENDED" | "ACTIVE_SECURITY_UPDATES" | "UNKNOWN";
  lifecycleFinding?: "SUPPORT_ENDED_UPGRADE_AVAILABLE" | "SUPPORT_ENDED_NO_UPGRADE_PATH" | null;
}

export interface ClosureGateDto {
  gate: string;
  status: "PASSED" | "PASSED_WITH_RESERVE" | "DEFERRED" | "MISSING" | "FAILED" | "NOT_APPLICABLE";
  detailCode: number;
}

export interface CapabilityEntryDto {
  control: string;
  macos: string;
  macosReason: number | null;
  windows: string;
  windowsReason: number | null;
}

export interface CapabilityManifestDto {
  entries: CapabilityEntryDto[];
  simulated: boolean;
}

export interface ReaderAxesDto {
  integrity: string;
  identity: string;
  trust: string;
  time: string;
  freshness: string;
  disclosure: string;
  recipientBinding: string;
  osBuild: string;
  encryptionProfile: string;
}

export interface ExportDeliveryDto {
  status: string;
  copiedFiles: number;
}

export interface InternalReportDto {
  json: string;
  markdown: string;
  reportDigest: string;
  entries: string[];
}

export interface AlfredBlockDto {
  contentId: string;
  mode: string;
  summaryFr: string;
  summaryEn: string;
  limitsReminderFr: string;
  limitsReminderEn: string;
}

export type Stage4EventDto =
  | { type: "next" }
  | { type: "jumpToSection"; section: Section }
  | { type: "reviewFromSynthesis"; section: Section }
  | { type: "selectModeDraft"; mode: Exclude<Mode, "NONE"> }
  | { type: "confirmMode" }
  | { type: "pedagogicalInteractionOnly" }
  | { type: "requestStage5Handoff" };

export interface EcQualificationDto {
  os: string;
  build: string;
  evidenceDigest?: string | null;
  actions: string[];
  hostBuildMatches: boolean;
  helperAvailable: boolean;
}

export interface EcTargetDto {
  kind: number;
  profile?: number | null;
  sid?: string | null;
  ruleName?: string | null;
  account?: string | null;
  timeoutS?: number | null;
  packageRef?: string | null;
  volumeRef?: string | null;
  accountName?: string | null;
  shareName?: string | null;
  service?: number | null;
  protocol?: number | null;
  policy?: number | null;
  browser?: number | null;
  browserProfile?: string | null;
  extensionId?: string | null;
  targetRef?: string | null;
  vendor?: string | null;
  model?: string | null;
  currentVersion?: string | null;
  targetVersion?: string | null;
}

export type UiEventDto =
  | { type: "activate"; envelopeId: string }
  | {
      type: "stage3UnlockOrder";
      orderPassphrase: SecretHandleDto;
    }
  | { type: "stage4"; event: Stage4EventDto }
  | { type: "stage5D01"; risk: string }
  | { type: "stage5D02"; designation: string }
  | {
      type: "stage5D03";
      hasContradiction: boolean;
      includeByod: boolean;
      authorizedCidrs: string[];
    }
  | { type: "stage5D04"; directorSecret: SecretHandleDto }
  | { type: "stage5D05"; confirmed: boolean }
  | { type: "stage5D06IssueAuditor" }
  | { type: "stage5D06Handover"; handover: string }
  | { type: "stage5D07AuditorEntry"; auditorSecret: SecretHandleDto }
  | { type: "resumeDirector"; directorSecret: SecretHandleDto }
  | { type: "resumeAuditor"; auditorSecret: SecretHandleDto }
  | { type: "reconcileDispatch" }
  | { type: "unlockSession"; directorSecret: SecretHandleDto }
  | { type: "stage5RequestNetworkPreparation" }
  | { type: "stage6ApproveNetworkPlan" }
  | { type: "stage6ImportTargets"; content: number[] }
  | { type: "stage6ObserveTargets" }
  | { type: "stage6ConfirmTargets"; addresses: string[] }
  | { type: "stage6RunNetwork" }
  | { type: "stage6ApproveR20Probe"; address: string }
  | { type: "stage6ExecuteR20Probe"; approvalId: number }
  | { type: "stage6ExcludeTargets"; addresses: string[] }
  | { type: "stage6ResolveMacConflict"; address: string; adoptObserved: boolean }
  | { type: "stage6CloseNetworkPartial" }
  | { type: "stage6DeclareHostOnly"; reasonCode: number }
  | { type: "stage6AddRoom"; name: string }
  | {
      type: "stage6SetRoomLayout";
      roomId: number;
      x?: number | null;
      y?: number | null;
      floor?: number | null;
      tone?: number | null;
      alertCount?: number | null;
    }
  | {
      type: "stage6AddDeclaredDevice";
      roomId: number;
      label: string;
      deviceType?: string;
      ipv4?: string;
      mac?: string;
      serial?: string;
    }
  | { type: "stage6ConfirmParcDevice"; deviceId: number; assetId?: string }
  | { type: "stage6MoveParcDevice"; deviceId: number; roomId: number }
  | { type: "stage6RenameParcDevice"; deviceId: number; label: string }
  | { type: "stage6ExcludeParcDevice"; deviceId: number; reason: string }
  | { type: "stage6SyncParc" }
  | { type: "stage6ReviewExclusion"; deviceId: number; review: "keep" | "lift" }
  | {
      type: "stage7SubmitH26Declaration";
      backupRef: string;
      testDateUtcS: number;
      evidenceRef?: string;
      result: string;
      scope: string;
    }
  | {
      type: "stage7IncludeHost";
      assetId: string;
      displayName: string;
      hostname: string;
      hardwareId: string;
    }
  | { type: "stage7ReviewModule"; slot: number; module: number }
  | {
      type: "stage7RecordDecision";
      slot: number;
      ruleId: number;
      decision: "FIX_NOW" | "LATER" | "DO_NOT_FIX";
      justification?: string;
    }
  | { type: "stage7CheckUpdates" }
  | { type: "stage7RunBaseline" }
  | {
      type: "stage7ProposeEc";
      remediation: number;
      profile?: string | null;
      sid?: string | null;
      ruleName?: string | null;
    }
  | {
      type: "stage7ProposeEcTarget";
      remediation: number;
      target: EcTargetDto;
    }
  | { type: "stage7ApproveEc" }
  | { type: "stage7AttestNoPolicyConflict"; sourceRef: string }
  | { type: "stage7ExecuteEc" }
  | { type: "stage7RollbackEc" }
  | { type: "pauseSafe" }
  | { type: "resumeSafe" }
  | { type: "stage7DeclareManualAction"; actionId: number }
  | { type: "stage7RecontrolManualAction"; actionId: number }
  | { type: "stage8PrepareReport" }
  | {
      type: "stage8RecordAction";
      findingRuleIds: number[];
      kind: string;
      mode: string;
      justification?: string;
    }
  | { type: "stage8ConfirmAction"; actionId: number }
  | { type: "stage8DirectorConfirmAction"; actionId: number; directorSecret: SecretHandleDto }
  | { type: "stage8RefuseAction"; actionId: number; justification: string }
  | { type: "stage8DeferAction"; actionId: number; justification: string }
  | { type: "stage8SubmitCandidate" }
  | {
      type: "stage8ValidateDirector";
      presentedCandidateDigest: string;
      directorSecret: SecretHandleDto;
    }
  | { type: "stage8PrepareDeliverables" }
  | { type: "stage8PublishDeliverables" }
  | { type: "stage8RevealExportSecret" }
  | { type: "stage8CloseExportSecret" }
  | { type: "stage8BackupAndClose" }
  | {
      type: "stage8BackupAndCloseWithPassphrase";
      backupPassphrase: import("./types").SecretHandleDto;
    };

// Contrats R1b — miroirs typés, l'autorité reste Rust.
export type { LicenseRecordDto, LicenseState, ScreenGateDto } from "./v2465/license";
export type { OrderV2, OrderV2Recap } from "./v2465/order-v2";
