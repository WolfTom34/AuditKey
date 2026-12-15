/**
 * Contexte partagé par les écrans V24.6.5.
 *
 * Les écrans sont des fonctions de rendu pures : elles lisent le contexte et appellent des
 * actions typées. Aucun écran ne calcule de verdict, de priorité, de risque ou d'autorisation.
 */

import type {
  ExportDeliveryDto,
  MissionConfigDto,
  MissionSummaryDto,
  ReaderAxesDto,
  SecretHandleDto,
  UiEventDto,
  UiProjectionDto
} from "../../types";
import type { CockpitView } from "../contracts";
import type { ScreenId } from "../shell";

export type Language = "fr" | "en";
export type Designation = "SELF" | "OTHER";
export type Handover = "DECLARED_DELIVERED" | "SELF_ACCESS_PREPARED";
export type SecretPurpose =
  | "DIRECTOR_CODE"
  | "AUDITOR_CODE"
  | "KEY_PASSPHRASE"
  | "ORDER_PASSPHRASE"
  | "BACKUP_PASSPHRASE"
  | "VOLUME_RECOVERY_CODE"
  | "VOLUME_NEW_PASSPHRASE"
  | "VOLUME_OLD_PASSPHRASE";

export interface OpenForm {
  auditId: string;
  assetId: string;
  keyAId: string;
  keyBDir: string;
  envelopeId: string;
  environment: "TEST" | "PRODUCTION";
  targetOs: "MACOS" | "WINDOWS" | "OTHER";
  networkMode: "SIMULATED" | "REAL";
}

/** Contexte minimal de l'écran `missions`, disponible même sans projection. */
export interface MissionsContext {
  readonly missions: readonly MissionSummaryDto[];
  readonly missionError: string | null;
  readonly keyADir: string;
  readonly openForm: OpenForm;
  setKeyADir(value: string): void;
  setOpenForm<K extends keyof OpenForm>(key: K, value: OpenForm[K]): void;
  selectMission(mission: MissionSummaryDto): void;
  loadMissions(): Promise<void>;
  openSelectedMission(): Promise<void>;
  setNextAuditDue(auditId: string, dueUtcS: number): Promise<void>;
  createNewAudit(config: MissionConfigDto): Promise<void>;
  restoreVolumeRecovery(keyAId: string, confirmReplace: boolean): Promise<void>;
  rotateVolumePassphrase(keyAId: string): Promise<void>;
  archiveMission(auditId: string): Promise<void>;
  purgeMission(auditId: string): Promise<void>;
  render(): void;
}

/** Contexte complet d'un écran avec projection. */
export interface ScreenContext extends MissionsContext {
  readonly projection: UiProjectionDto;
  readonly view: CockpitView;
  readonly language: Language;
  readonly envelope: string;
  readonly designation: Designation;
  readonly handover: Handover;
  readonly selectedHostSlot: number | null;
  readonly exportAxes: ReaderAxesDto | null;
  readonly exportDelivery: ExportDeliveryDto | null;
  setEnvelope(value: string): void;
  setDesignation(value: Designation): void;
  setHandover(value: Handover): void;
  selectHost(slot: number): void;
  setError(message: string | null): void;
  navigate(screen: ScreenId): void;
  dispatch(event: UiEventDto): Promise<void>;
  promptSecret(purpose: SecretPurpose, title: string): Promise<SecretHandleDto | null>;
  activate(): Promise<void>;
  unlockOrder(): Promise<void>;
  createDirectorCode(): Promise<void>;
  auditorEntry(): Promise<void>;
  renewAuditorCode(): Promise<void>;
  openHandover(): Promise<void>;
  importTargets(file: File): Promise<void>;
  validateCandidate(): Promise<void>;
  revealExportSecret(): Promise<void>;
  openInternalReport(): Promise<void>;
  verifyExportAxes(): Promise<void>;
  deliverExportPackage(): Promise<void>;
  backupWithPassphrase(): Promise<void>;
}
