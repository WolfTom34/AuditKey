import type {
  AlfredBlockDto,
  ExportDeliveryDto,
  ReaderAxesDto,
  CapabilityManifestDto,
  MissionConfigDto,
  MissionSummaryDto,
  PurgeMissionDto,
  RestoreVolumeRequest,
  RotateVolumePassphraseRequest,
  SecretHandleDto,
  UiEventDto,
  UiProjectionDto
} from "./types";

export interface CockpitBridge {
  runtimeProfile(): Promise<"production" | "test-harness">;
  createMission(config: MissionConfigDto): Promise<UiProjectionDto>;
  openMission(config: MissionConfigDto): Promise<UiProjectionDto>;
  listMissions(keyADir: string): Promise<MissionSummaryDto[]>;
  setNextAuditDue(keyADir: string, auditId: string, dueUtcS: number): Promise<void>;
  archiveMission(keyADir: string, auditId: string): Promise<void>;
  purgeMission(
    keyADir: string,
    auditId: string,
    directorSecret: SecretHandleDto,
    confirmed: boolean
  ): Promise<PurgeMissionDto>;
  getProjection(): Promise<UiProjectionDto | null>;
  dispatch(event: UiEventDto): Promise<UiProjectionDto>;
  submitSecret(purpose: string, bytes: Uint8Array): Promise<SecretHandleDto>;
  submitKeyPassphrase?(bytes: Uint8Array): Promise<SecretHandleDto>;
  promptSecret?(purpose: "DIRECTOR_CODE" | "AUDITOR_CODE" | "KEY_PASSPHRASE" | "BACKUP_PASSPHRASE" | "ORDER_PASSPHRASE" | "VOLUME_RECOVERY_CODE" | "VOLUME_NEW_PASSPHRASE" | "VOLUME_OLD_PASSPHRASE", title: string): Promise<SecretHandleDto | null>;
  readHandoverCode(): Promise<Uint8Array>;
  readVolumeRecoveryCode(): Promise<Uint8Array>;
  confirmVolumeRecoverySaved(): Promise<void>;
  volumeRecoveryStatus(): Promise<boolean>;
  restoreVolumeRecovery(request: RestoreVolumeRequest): Promise<void>;
  rotateVolumePassphrase(request: RotateVolumePassphraseRequest): Promise<void>;
  readExportSecret(): Promise<Uint8Array>;
  readRecoveryKey(): Promise<Uint8Array>;
  openReportReader(): Promise<void>;
  openSecretWindow?(kind: "handover" | "export" | "recovery", remainingMs?: number | null): Promise<void>;
  askAlfred(contentId: string, mode: string): Promise<AlfredBlockDto>;
  injectIncident?(kind: string): Promise<UiProjectionDto>;
  capabilityManifest(): Promise<CapabilityManifestDto>;
  verifyExportAxes(): Promise<ReaderAxesDto>;
  deliverExportPackage(): Promise<ExportDeliveryDto>;
  onProjectionChanged(handler: (projection: UiProjectionDto) => void): Promise<() => void>;
}

export const textEncoder = new TextEncoder();
