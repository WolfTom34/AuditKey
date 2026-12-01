// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { IncidentConsole } from "./incidents";
import type { CockpitBridge } from "./bridge";
import type { UiProjectionDto } from "./types";
import {
  baseProjection,
  flush,
  loadCockpitDocument,
  makeBridge,
  resetCockpitDocument
} from "./test-support/fixtures";

const INCIDENT_KINDS = [
  "KEY_REMOVED",
  "COMMIT_UNKNOWN",
  "INACTIVITY_10M",
  "NETWORK_REFUSED",
  "ELEVATION_REFUSED",
  "BACKUP_B_FAILED"
];

function drawer(): HTMLDivElement {
  return document.getElementById("incidentDrawer") as HTMLDivElement;
}

function isOpen(): boolean {
  return !drawer().classList.contains("hidden");
}

function buttons(): HTMLButtonElement[] {
  return Array.from(document.querySelectorAll<HTMLButtonElement>("#incidentGrid button"));
}

function button(kind: string): HTMLButtonElement {
  const found = buttons().find((node) => node.querySelector("strong")?.textContent === kind);
  if (!found) {
    throw new Error(`no incident button "${kind}"`);
  }
  return found;
}

let bridge: CockpitBridge;
let onProjection: ReturnType<typeof vi.fn<(projection: UiProjectionDto) => void>>;
let onError: ReturnType<typeof vi.fn<(message: string) => void>>;
let incidentConsole: IncidentConsole;

beforeEach(() => {
  loadCockpitDocument();
  bridge = makeBridge({ injectIncident: vi.fn(async () => baseProjection({ notices: ["injected"] })) });
  onProjection = vi.fn<(projection: UiProjectionDto) => void>();
  onError = vi.fn<(message: string) => void>();
  incidentConsole = new IncidentConsole(bridge, onProjection, onError);
});

afterEach(() => {
  resetCockpitDocument();
  vi.restoreAllMocks();
});

describe("IncidentConsole — laboratory surface", () => {
  it("lists exactly the six TEST-lab incidents", () => {
    expect(buttons().map((node) => node.querySelector("strong")?.textContent)).toEqual(
      INCIDENT_KINDS
    );
    expect(isOpen()).toBe(false);
  });

  it("shows the drawer on demand and hides it again", () => {
    incidentConsole.show();
    expect(isOpen()).toBe(true);

    incidentConsole.hide();
    expect(isOpen()).toBe(false);
  });

  it("injects the selected incident, forwards the projection and closes the drawer", async () => {
    incidentConsole.show();

    button("COMMIT_UNKNOWN").click();
    await flush();

    expect(bridge.injectIncident).toHaveBeenCalledWith("COMMIT_UNKNOWN");
    expect(onProjection).toHaveBeenCalledTimes(1);
    expect(onProjection.mock.calls[0]?.[0]).toMatchObject({ notices: ["injected"] });
    expect(onError).not.toHaveBeenCalled();
    expect(isOpen()).toBe(false);
  });

  it("reports a refusal and keeps the drawer open for a retry", async () => {
    bridge = makeBridge({
      injectIncident: vi.fn(async () => {
        throw new Error("incident requires TEST mode");
      })
    });
    incidentConsole = new IncidentConsole(bridge, onProjection, onError);
    incidentConsole.show();

    button("BACKUP_B_FAILED").click();
    await flush();

    expect(onProjection).not.toHaveBeenCalled();
    expect(onError).toHaveBeenCalledWith(expect.stringContaining("TEST mode"));
    expect(isOpen()).toBe(true);
  });

  it("traps Tab and restores the trigger on close", () => {
    const trigger = document.createElement("button");
    trigger.id = "incidentTrigger";
    document.body.appendChild(trigger);
    trigger.focus();

    incidentConsole.show();
    expect(document.activeElement?.id).toBe("incidentClose");

    const all = buttons();
    all[all.length - 1]!.focus();
    drawer().dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true }));
    expect(document.activeElement?.id).toBe("incidentClose");

    drawer().dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    expect(document.activeElement).toBe(trigger);
  });

  it("closes on the explicit close button and on Escape", () => {
    incidentConsole.show();
    (document.getElementById("incidentClose") as HTMLButtonElement).click();
    expect(isOpen()).toBe(false);

    incidentConsole.show();
    drawer().dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    expect(isOpen()).toBe(false);
  });
});
