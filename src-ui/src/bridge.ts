import type {
  AlfredBlockDto,
  ExportDeliveryDto,
  ReaderAxesDto,
  CapabilityManifestDto,
  MissionConfigDto,
  SecretHandleDto,
  UiEventDto,
  UiProjectionDto
} from "./types";

export interface CockpitBridge {
  runtimeProfile(): Promise<"production" | "test-harness">;
  createMission(config: MissionConfigDto): Promise<UiProjectionDto>;
  openMission(config: MissionConfigDto): Promise<UiProjectionDto>;
  getProjection(): Promise<UiProjectionDto | null>;
  dispatch(event: UiEventDto): Promise<UiProjectionDto>;
  submitSecret(purpose: string, bytes: Uint8Array): Promise<SecretHandleDto>;
  promptSecret?(purpose: "DIRECTOR_CODE" | "AUDITOR_CODE", title: string): Promise<SecretHandleDto | null>;
  readHandoverCode(): Promise<Uint8Array>;
  readExportSecret(): Promise<Uint8Array>;
  openSecretWindow?(kind: "handover" | "export", remainingMs?: number | null): Promise<void>;
  askAlfred(contentId: string, mode: string): Promise<AlfredBlockDto>;
  injectIncident?(kind: string): Promise<UiProjectionDto>;
  capabilityManifest(): Promise<CapabilityManifestDto>;
  verifyExportAxes(): Promise<ReaderAxesDto>;
  deliverExportPackage(): Promise<ExportDeliveryDto>;
  onProjectionChanged(handler: (projection: UiProjectionDto) => void): Promise<() => void>;
}

export const textEncoder = new TextEncoder();
