import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { CockpitBridge } from "./bridge";
import type {
  AlfredBlockDto,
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

function toBytes(buffer: ArrayBuffer | number[]): Uint8Array {
  return buffer instanceof ArrayBuffer ? new Uint8Array(buffer) : new Uint8Array(buffer);
}

function secretPurposeCode(purpose: string): number {
  switch (purpose) {
    case "DIRECTOR_CODE":
      return 1;
    case "AUDITOR_CODE":
      return 2;
    case "EXPORT_SECRET":
      return 3;
    case "KEY_PASSPHRASE":
      return 4;
    case "BACKUP_PASSPHRASE":
      return 5;
    case "ORDER_PASSPHRASE":
      return 7;
    default:
      throw new Error(`unknown secret purpose: ${purpose}`);
  }
}

export class TauriBridge implements CockpitBridge {
  runtimeProfile(): Promise<"production" | "test-harness"> {
    return invoke<"production" | "test-harness">("runtime_profile");
  }

  createMission(config: MissionConfigDto): Promise<UiProjectionDto> {
    return invoke<UiProjectionDto>("create_mission", { config });
  }

  openMission(config: MissionConfigDto): Promise<UiProjectionDto> {
    return invoke<UiProjectionDto>("open_mission", { config });
  }

  listMissions(keyADir: string): Promise<MissionSummaryDto[]> {
    return invoke<MissionSummaryDto[]>("list_missions", { request: { keyADir } });
  }

  setNextAuditDue(keyADir: string, auditId: string, dueUtcS: number): Promise<void> {
    return invoke("set_next_audit_due", { request: { keyADir, auditId, dueUtcS } });
  }

  archiveMission(keyADir: string, auditId: string): Promise<void> {
    return invoke("archive_mission", { request: { keyADir, auditId } });
  }

  purgeMission(
    keyADir: string,
    auditId: string,
    directorSecret: import("./types").SecretHandleDto,
    confirmed: boolean
  ): Promise<PurgeMissionDto> {
    return invoke<PurgeMissionDto>("purge_mission", {
      request: { keyADir, auditId, directorSecret, confirmed }
    });
  }

  getProjection(): Promise<UiProjectionDto | null> {
    return invoke<UiProjectionDto | null>("get_projection");
  }

  dispatch(event: UiEventDto): Promise<UiProjectionDto> {
    return invoke<UiProjectionDto>("dispatch_ui_event", { event });
  }

  async promptSecret(
    purpose:
      | "DIRECTOR_CODE"
      | "AUDITOR_CODE"
      | "KEY_PASSPHRASE"
      | "BACKUP_PASSPHRASE"
      | "ORDER_PASSPHRASE"
      | "VOLUME_RECOVERY_CODE"
      | "VOLUME_NEW_PASSPHRASE"
      | "VOLUME_OLD_PASSPHRASE",
    _title: string
  ): Promise<SecretHandleDto | null> {
    const request =
      globalThis.crypto?.randomUUID?.() ??
      `${Date.now()}-${Math.random().toString(36).slice(2)}`;
    const event = `secret-handle-${request}`;
    return new Promise<SecretHandleDto | null>(async (resolve, reject) => {
      let unlisten: (() => void) | undefined;
      let settled = false;
      const finish = (value: SecretHandleDto | null): void => {
        if (settled) {
          return;
        }
        settled = true;
        unlisten?.();
        resolve(value);
      };
      const timer = setTimeout(() => finish(null), 60_000);
      try {
        unlisten = await listen<SecretHandleDto>(event, (message) => {
          clearTimeout(timer);
          finish(message.payload);
        });
        await invoke("open_secret_window", {
          kind: "input",
          mode: "input",
          purpose,
          request,
          remainingMs: null
        });
      } catch (error) {
        clearTimeout(timer);
        finish(null);
        reject(error);
      }
    });
  }

  submitSecret(purpose: string, bytes: Uint8Array): Promise<SecretHandleDto> {
    // Prefix the raw IPC body with the purpose code; no JSON/number[] copy is created.
    const payload = new Uint8Array(bytes.length + 1);
    payload[0] = secretPurposeCode(purpose);
    payload.set(bytes, 1);
    return invoke<SecretHandleDto>("submit_secret_ui", payload).finally(() => {
      payload.fill(0);
      bytes.fill(0);
    });
  }

  submitKeyPassphrase(bytes: Uint8Array): Promise<SecretHandleDto> {
    const payload = new Uint8Array(bytes.length + 1);
    payload[0] = secretPurposeCode("KEY_PASSPHRASE");
    payload.set(bytes, 1);
    return invoke<SecretHandleDto>("submit_key_passphrase", payload).finally(() => {
      payload.fill(0);
      bytes.fill(0);
    });
  }

  readHandoverCode(): Promise<Uint8Array> {
    return invoke<ArrayBuffer>("read_handover_code").then(toBytes);
  }

  readVolumeRecoveryCode(): Promise<Uint8Array> {
    return invoke<ArrayBuffer>("read_volume_recovery_code").then(toBytes);
  }

  confirmVolumeRecoverySaved(): Promise<void> {
    return invoke("confirm_volume_recovery_saved");
  }

  volumeRecoveryStatus(): Promise<boolean> {
    return invoke<boolean>("volume_recovery_status");
  }

  restoreVolumeRecovery(request: import("./types").RestoreVolumeRequest): Promise<void> {
    return invoke("restore_volume_recovery", { request });
  }

  rotateVolumePassphrase(
    request: import("./types").RotateVolumePassphraseRequest
  ): Promise<void> {
    return invoke("rotate_volume_passphrase", { request });
  }

  readExportSecret(): Promise<Uint8Array> {
    return invoke<ArrayBuffer>("read_export_secret").then(toBytes);
  }

  readRecoveryKey(): Promise<Uint8Array> {
    return invoke<ArrayBuffer>("read_recovery_key").then(toBytes);
  }

  openReportReader(): Promise<void> {
    return invoke("open_report_reader");
  }

  async openSecretWindow(
    kind: "handover" | "export" | "recovery",
    remainingMs?: number | null
  ): Promise<void> {
    await invoke("open_secret_window", {
      kind,
      remainingMs: remainingMs ?? null
    });
  }

  askAlfred(contentId: string, mode: string): Promise<AlfredBlockDto> {
    return invoke<AlfredBlockDto>("ask_alfred", { request: { contentId, mode } });
  }

  capabilityManifest(): Promise<CapabilityManifestDto> {
    return invoke<CapabilityManifestDto>("get_capability_manifest");
  }

  verifyExportAxes(): Promise<ReaderAxesDto> {
    return invoke<ReaderAxesDto>("verify_export_axes");
  }

  deliverExportPackage(): Promise<ExportDeliveryDto> {
    return invoke<ExportDeliveryDto>("deliver_export_package");
  }

  onProjectionChanged(
    handler: (projection: UiProjectionDto) => void
  ): Promise<() => void> {
    return listen<UiProjectionDto>("projection-changed", (event) => handler(event.payload));
  }
}
