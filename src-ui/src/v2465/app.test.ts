// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import type { CockpitBridge } from "../bridge";
import { baseProjection } from "../test-support/fixtures";
import type { LicenseRecordDto, MissionSummaryDto, UiProjectionDto } from "../types";
import { V2465App } from "./app";

const license = (status: LicenseRecordDto["status"]): LicenseRecordDto => ({
  schema: "AAK-LICENSE-V1",
  licenseId: "LIC-1",
  startedAtUtcS: 1,
  expiresAtUtcS: 2,
  graceExpiresAtUtcS: 3,
  timeSource: "LOCAL_ANCHORED",
  anchorCounter: 0,
  status,
  firstAuditId: "A1",
  lastVerifiedAtUtcS: 1
});

function bridgeFor(
  projection: UiProjectionDto | null,
  missions: readonly MissionSummaryDto[] = []
): CockpitBridge {
  return {
    getProjection: async () => projection,
    onProjectionChanged: async () => () => {},
    listMissions: async () => [...missions]
  } as unknown as CockpitBridge;
}

beforeEach(() => {
  document.body.innerHTML = "";
  document.body.classList.remove("aak-v2465-host");
  window.localStorage.clear();
});

describe("application V24.6.5 — vague 1", () => {
  it("affiche la commande et la licence active", async () => {
    const projection = baseProjection({
      orderRecap: {
        orderId: "CMD-1",
        company: "Exemple SAS",
        director: "Camille Martin",
        contractReference: "CMD-2026-001",
        documents: 3,
        product: "CLE-V1",
        licenseDays: 365
      },
      license: license("ACTIVE")
    });
    const app = new V2465App(bridgeFor(projection));
    await app.start();

    expect(document.querySelector("[data-screen='commande']")).not.toBeNull();
    expect(document.body.textContent).toContain("Exemple SAS");
    expect(document.body.textContent).toContain("Licence active");
    expect(document.querySelector("input[type='password']")).toBeNull();
    expect(document.querySelector("[data-secret]")).toBeNull();
  });

  it("bascule sur l'écran expiré quand la licence est expirée", async () => {
    const projection = baseProjection({ license: license("EXPIRED") });
    const app = new V2465App(bridgeFor(projection));
    await app.start();

    expect(document.querySelector("[data-screen='expired']")).not.toBeNull();
    expect(document.body.textContent).toContain("ne permet plus de nouvel audit");
  });

  it("affiche les missions sans projection", async () => {
    const app = new V2465App(bridgeFor(null));
    await app.start();

    expect(document.querySelector("[data-screen='missions']")).not.toBeNull();
    expect(document.body.textContent).toContain("Aucune mission");
    expect(document.body.textContent).toContain("Revenir au cockpit classique");
  });

  it("liste les missions depuis le chemin de la Clé A", async () => {
    const mission: MissionSummaryDto = {
      auditId: "11".repeat(16),
      assetId: "42".repeat(16),
      state: "ACTIVE",
      createdAtUtcS: 1,
      lastActivityUtcS: 2,
      closedAtUtcS: null,
      retentionDeadlineUtcS: 3,
      retentionBasis: "LAST_ACTIVITY",
      displayName: "Mission A",
      auditSequence: 1,
      previousAuditId: null,
      licenseId: "LIC-1",
      nextAuditDueUtcS: null,
      reportDigest: null,
      closureProfile: null
    };
    const app = new V2465App(bridgeFor(null, [mission]));
    await app.start();

    const input = document.querySelector("input[aria-label='Chemin de la Clé A']") as HTMLInputElement;
    input.value = "/tmp/aak-a";
    input.dispatchEvent(new Event("input", { bubbles: true }));
    const list = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Lister"
    ) as HTMLButtonElement;
    list.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(document.body.textContent).toContain("Mission A");
    expect(document.body.textContent).toContain("1");
  });
});
