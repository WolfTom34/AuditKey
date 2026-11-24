// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CockpitApp } from "./cockpit-app";
import {
  baseProjection,
  flush,
  loadCockpitDocument,
  makeBridge,
  resetCockpitDocument,
  tapChoice,
  tapId,
  visibleText
} from "./test-support/fixtures";

beforeEach(() => {
  loadCockpitDocument();
});

afterEach(() => {
  resetCockpitDocument();
});

describe("1A-05 recovery UI", () => {
  it("refreshes the projection and shows the recovery banner after a dispatch error", async () => {
    const recovery = {
      ...baseProjection(),
      recoveryRequired: true,
      recoveryIntentId: 42
    };
    const getProjection = vi
      .fn()
      .mockResolvedValueOnce(null)
      .mockResolvedValue(recovery);
    const bridge = makeBridge({
      getProjection,
      dispatch: vi.fn(async () => {
        throw new Error("commit inconnu");
      })
    });

    const app = new CockpitApp(bridge);
    await app.start();
    await flush();
    await tapId("createMissionBtn");
    await flush();
    await tapChoice("Activer la mission");
    await flush();

    expect(getProjection).toHaveBeenCalledTimes(2);
    expect(visibleText()).toContain("Réconciliation requise");
    expect(visibleText()).toContain("Réconcilier l’interruption");
    expect(visibleText()).toContain("42");
  });
});
