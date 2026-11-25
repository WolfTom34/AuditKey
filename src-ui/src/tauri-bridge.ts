import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { CockpitBridge } from "./bridge";
import type {
  AlfredBlockDto,
  CapabilityManifestDto,
  ExportDeliveryDto,
  MissionConfigDto,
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
    default:
      throw new Error(`unknown secret purpose: ${purpose}`);
  }
}

export class TauriBridge implements CockpitBridge {
  createMission(config: MissionConfigDto): Promise<UiProjectionDto> {
    return invoke<UiProjectionDto>("create_mission", { config });
  }

  openMission(config: MissionConfigDto): Promise<UiProjectionDto> {
    return invoke<UiProjectionDto>("open_mission", { config });
  }

  getProjection(): Promise<UiProjectionDto | null> {
    return invoke<UiProjectionDto | null>("get_projection");
  }

  dispatch(event: UiEventDto): Promise<UiProjectionDto> {
    return invoke<UiProjectionDto>("dispatch_ui_event", { event });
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

  readHandoverCode(): Promise<Uint8Array> {
    return invoke<ArrayBuffer>("read_handover_code").then(toBytes);
  }

  readExportSecret(): Promise<Uint8Array> {
    return invoke<ArrayBuffer>("read_export_secret").then(toBytes);
  }

  async openSecretWindow(kind: "handover" | "export"): Promise<void> {
    const label = kind === "export" ? "secret-export" : "secret-handover";
    const existing = await WebviewWindow.getByLabel(label).catch(() => null);
    if (existing) {
      await existing.setFocus().catch(() => undefined);
      return;
    }
    const window = new WebviewWindow(label, {
      url: `secret.html?kind=${kind}`,
      title:
        kind === "export"
          ? "Secret d’export — 60 s"
          : "Code auditeur — remise séparée",
      width: 520,
      height: 320,
      minWidth: 420,
      minHeight: 260,
      resizable: false,
      alwaysOnTop: true,
      center: true
    });
    await new Promise<void>((resolve, reject) => {
      window.once("tauri://created", () => resolve());
      window.once("tauri://error", (event) => reject(event.payload));
    });
  }

  askAlfred(contentId: string, mode: string): Promise<AlfredBlockDto> {
    return invoke<AlfredBlockDto>("ask_alfred", { request: { contentId, mode } });
  }

  injectIncident(kind: string): Promise<UiProjectionDto> {
    return invoke<UiProjectionDto>("inject_lab_incident", { incident: kind });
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
