import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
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

function toBytes(values: number[]): Uint8Array {
  return new Uint8Array(values);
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
    const payload = Array.from(bytes);
    return invoke<SecretHandleDto>("submit_secret_ui", {
      request: { purpose, bytes: payload }
    }).finally(() => payload.fill(0));
  }

  readHandoverCode(): Promise<Uint8Array> {
    return invoke<number[]>("read_handover_code").then(toBytes);
  }

  readExportSecret(): Promise<Uint8Array> {
    return invoke<number[]>("read_export_secret").then(toBytes);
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
