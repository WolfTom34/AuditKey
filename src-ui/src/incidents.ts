import type { CockpitBridge } from "./bridge";
import { escapeHtml } from "./dom";
import { t, translateDocument } from "./i18n";
import type { UiProjectionDto } from "./types";
import { DialogFocus } from "./dialog-focus";
import { formatError } from "./errors";

const INCIDENTS: Array<{ kind: string; label: string; hint: string }> = [
  { kind: "KEY_REMOVED", label: "KEY_REMOVED", hint: "Retrait de Clé A, arrêt sûr." },
  { kind: "COMMIT_UNKNOWN", label: "COMMIT_UNKNOWN", hint: "Prochaine écriture incertaine." },
  { kind: "INACTIVITY_10M", label: "INACTIVITY_10M", hint: "Verrou de session 10 min." },
  { kind: "NETWORK_REFUSED", label: "NETWORK_REFUSED", hint: "Refus du contexte réseau." },
  { kind: "ELEVATION_REFUSED", label: "ELEVATION_REFUSED", hint: "Refus d’élévation locale." },
  { kind: "BACKUP_B_FAILED", label: "BACKUP_B_FAILED", hint: "Échec vérifié de Backup B." }
];

function el<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (!found) {
    throw new Error(`missing element #${id}`);
  }
  return found as T;
}

export class IncidentConsole {
  private readonly drawer = el<HTMLDivElement>("incidentDrawer");
  private readonly grid = el<HTMLDivElement>("incidentGrid");
  private readonly closeButton = el<HTMLButtonElement>("incidentClose");
  private readonly focus = new DialogFocus(this.drawer);

  constructor(
    private readonly bridge: CockpitBridge,
    private readonly onProjection: (projection: UiProjectionDto) => void,
    private readonly onError: (message: string) => void
  ) {
    this.closeButton.addEventListener("click", () => this.hide());
    document.addEventListener("keydown", (event) => {
      if (!this.focus.isOpen) {
        return;
      }
      this.focus.trap(event);
      if (event.key === "Escape") {
        this.hide();
      }
    });
    this.grid.innerHTML = "";
    for (const incident of INCIDENTS) {
      const button = document.createElement("button");
      button.type = "button";
      button.innerHTML = `<strong>${escapeHtml(incident.label)}</strong><br><span>${escapeHtml(t(incident.hint))}</span>`;
      button.addEventListener("click", async () => {
        try {
          const projection = await this.bridge.injectIncident?.(incident.kind);
          if (!projection) {
            this.onError("TEST_HARNESS_DISABLED");
            return;
          }
          this.onProjection(projection);
          this.hide();
        } catch (error) {
          this.onError(formatError(error));
        }
      });
      this.grid.appendChild(button);
    }
    translateDocument(this.drawer);
  }

  show(): void {
    this.focus.open(this.closeButton);
  }

  hide(): void {
    this.focus.close();
  }
}
