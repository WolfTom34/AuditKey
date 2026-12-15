import { describe, expect, it } from "vitest";
import { textEncoder } from "./bridge";
import { MockBridge } from "./mock-bridge";
import type { SecretHandleDto, UiEventDto, UiProjectionDto } from "./types";
import { demoConfig } from "./test-support/fixtures";

const DIRECTOR_CODE = "Dir#2026";
const AUDITOR_CODE = "12345678";
const EXPORT_SECRET = "EXPORT-SECRET-DEMO";

function encode(value: string): Uint8Array {
  return textEncoder.encode(value);
}

/** Drives the demo flow up to the report phase and returns every projection produced. */
async function driveToReport(bridge: MockBridge): Promise<UiProjectionDto[]> {
  const projections: UiProjectionDto[] = [];
  const step = async (event: UiEventDto): Promise<UiProjectionDto> => {
    const projection = await bridge.dispatch(event);
    projections.push(projection);
    return projection;
  };

  projections.push(await bridge.createMission(demoConfig));
  await step({ type: "activate", envelopeId: demoConfig.envelopeId });
  await step({ type: "stage4", event: { type: "requestStage5Handoff" } });
  const director = await bridge.submitSecret("DIRECTOR_CODE", encode(DIRECTOR_CODE));
  await step({ type: "stage5D01", risk: "MODERE" });
  await step({ type: "stage5D02", designation: "OTHER" });
  await step({ type: "stage5D03", hasContradiction: false, includeByod: false, authorizedCidrs: ["192.168.1.0/24"] });
  await step({ type: "stage5D04", directorSecret: director });
  await step({ type: "stage5D05", confirmed: true });
  await step({ type: "stage5D06IssueAuditor" });
  await step({ type: "stage5D06Handover", handover: "DECLARED_DELIVERED" });
  const auditor = await bridge.submitSecret("AUDITOR_CODE", encode(AUDITOR_CODE));
  await step({ type: "stage5D07AuditorEntry", auditorSecret: auditor });
  await step({ type: "stage5RequestNetworkPreparation" });
  await step({ type: "stage6ApproveNetworkPlan" });
  await step({ type: "stage6RunNetwork" });
  await step({ type: "stage7RunBaseline" });
  return projections;
}

describe("MockBridge — mission lifecycle guard", () => {
  it("reports no projection before a mission exists", async () => {
    const bridge = new MockBridge();

    await expect(bridge.getProjection()).resolves.toBeNull();
  });

  it("rejects dispatch and incident injection before a mission exists", async () => {
    const bridge = new MockBridge();

    await expect(bridge.dispatch({ type: "activate", envelopeId: demoConfig.envelopeId })).rejects.toThrow(
      /no mission created yet/
    );
    await expect(bridge.injectIncident("KEY_REMOVED")).rejects.toThrow(/no mission created yet/);
  });

  it("starts any new mission at ACTIVATION and forgets the previous one", async () => {
    const bridge = new MockBridge();
    await bridge.createMission(demoConfig);
    await bridge.dispatch({ type: "activate", envelopeId: demoConfig.envelopeId });

    const projection = await bridge.createMission({ ...demoConfig, envelopeId: "ENV-OTHER" });

    expect(projection.phase).toBe("ACTIVATION");
    expect(projection.routeStage).toBe(3);
    expect(projection.stage5Completed).toBe(false);
  });

  it("returns a defensive copy so callers cannot mutate bridge state", async () => {
    const bridge = new MockBridge();
    const projection = await bridge.createMission(demoConfig);
    projection.phase = "CLOSED";
    projection.notices.push("tampered");

    const reread = await bridge.getProjection();

    expect(reread?.phase).toBe("ACTIVATION");
    expect(reread?.notices).toEqual(["Mission de démonstration créée."]);
  });

  it("keeps the projection handed to a dispatch caller independent of the next dispatch", async () => {
    const bridge = new MockBridge();
    await bridge.createMission(demoConfig);
    const before = await bridge.dispatch({ type: "activate", envelopeId: demoConfig.envelopeId });

    await bridge.dispatch({ type: "stage4", event: { type: "requestStage5Handoff" } });

    expect(before.phase).toBe("PRESENTATION");
  });
});

describe("MockBridge — secret containment", () => {
  it("returns only opaque numeric fields from submitSecret", async () => {
    const bridge = new MockBridge();
    await bridge.createMission(demoConfig);

    const handle = await bridge.submitSecret("DIRECTOR_CODE", encode(DIRECTOR_CODE));

    expect(Object.keys(handle).sort()).toEqual(["generation", "kind", "roleTag", "slot"]);
    for (const value of Object.values(handle)) {
      expect(Number.isInteger(value)).toBe(true);
    }
    expect(JSON.stringify(handle)).not.toContain(DIRECTOR_CODE);
    expect(JSON.stringify(handle)).not.toContain("RGlyIzIwMjY=");
  });

  it("never echoes a submitted secret in any projection of the flow", async () => {
    const bridge = new MockBridge();
    const projections = await driveToReport(bridge);

    expect(projections).toHaveLength(15);
    for (const projection of projections) {
      const serialized = JSON.stringify(projection);
      expect(serialized).not.toContain(DIRECTOR_CODE);
      expect(serialized).not.toContain(AUDITOR_CODE);
      expect(serialized).not.toContain(EXPORT_SECRET);
      expect(serialized).not.toContain(btoa(DIRECTOR_CODE));
    }
  });

  it("never leaks the export secret into the projection that announces it", async () => {
    const bridge = new MockBridge();
    await driveToReport(bridge);
    await bridge.dispatch({ type: "stage8PrepareReport" });
    await bridge.dispatch({ type: "stage8SubmitCandidate" });
    const validated = await bridge.dispatch({
      type: "stage8ValidateDirector",
      presentedCandidateDigest: "ab".repeat(32),
      directorSecret: { slot: 0, generation: 1, kind: 1, roleTag: 1 }
    });
    const published = await bridge.dispatch({ type: "stage8PublishDeliverables" });

    expect(validated.reportState).toBe("VALIDATED");
    expect(published.exportSecretAvailable).toBe(true);
    expect(JSON.stringify(published)).not.toContain(EXPORT_SECRET);
  });

  it("serves the handover code exactly once", async () => {
    const bridge = new MockBridge();
    await bridge.createMission(demoConfig);

    const first = await bridge.readHandoverCode();

    expect(new TextDecoder().decode(first)).toBe(AUDITOR_CODE);
    await expect(bridge.readHandoverCode()).rejects.toThrow(/already read/);
  });

  it("refuses to read an export secret that was never published", async () => {
    const bridge = new MockBridge();
    await bridge.createMission(demoConfig);

    await expect(bridge.readExportSecret()).rejects.toThrow(/no export secret available/);
  });

  it("serves the export secret while the session is active, then revokes on close", async () => {
    const bridge = new MockBridge();
    await driveToReport(bridge);
    await bridge.dispatch({ type: "stage8PrepareReport" });
    await bridge.dispatch({ type: "stage8SubmitCandidate" });
    await bridge.dispatch({ type: "stage8ValidateDirector", presentedCandidateDigest: "ab".repeat(32), directorSecret: { slot: 0, generation: 1, kind: 1, roleTag: 1 } });
    await bridge.dispatch({ type: "stage8PublishDeliverables" });

    const secret = await bridge.readExportSecret();
    const projection = await bridge.getProjection();

    expect(new TextDecoder().decode(secret)).toBe(EXPORT_SECRET);
    expect(projection?.exportSecretAvailable).toBe(false);
    expect(projection?.secretSessionActive).toBe(false);
    expect(projection?.step8State).toBe("BACKUP_PENDING");
    await expect(bridge.readExportSecret()).rejects.toThrow(/no export secret available/);
    await bridge.dispatch({ type: "stage8CloseExportSecret" });
    await expect(bridge.readExportSecret()).rejects.toThrow(/no export secret available/);
  });
});

describe("MockBridge — capability manifest", () => {
  it("declares H01..H26 in order with the known macOS gap on H02", async () => {
    const bridge = new MockBridge();

    const manifest = await bridge.capabilityManifest();

    expect(manifest.simulated).toBe(true);
    expect(manifest.entries.map((entry) => entry.control)).toEqual(
      Array.from({ length: 26 }, (_, index) => `H${String(index + 1).padStart(2, "0")}`)
    );
    expect(manifest.entries[1]?.macos).toBe("SPECIFIED_NOT_DELIVERED");
    expect(manifest.entries[1]?.windows).toBe("SPECIFIED_NOT_DELIVERED");
    expect(manifest.entries[0]?.macos).toBe("IMPLEMENTED_UNTESTED");
    expect(manifest.entries[0]?.windows).toBe("IMPLEMENTED_UNTESTED");
    expect(manifest.entries[2]?.macos).toBe("UNAVAILABLE");
    expect(manifest.entries[2]?.macosReason).toBe(30);
    expect(manifest.entries[2]?.windows).toBe("IMPLEMENTED_UNTESTED");
    expect(manifest.entries[8]?.macos).toBe("SPECIFIED_NOT_DELIVERED");
    expect(manifest.entries[8]?.windows).toBe("IMPLEMENTED_UNTESTED");
    expect(manifest.entries[9]?.macos).toBe("IMPLEMENTED_UNTESTED");
    expect(manifest.entries[9]?.windows).toBe("IMPLEMENTED_UNTESTED");
    expect(manifest.entries[14]?.macos).toBe("NOT_APPLICABLE_WITH_REASON");
    expect(manifest.entries[14]?.macosReason).toBe(15);
    expect(manifest.entries[14]?.windows).toBe("IMPLEMENTED_UNTESTED");
    expect(manifest.entries[18]?.macos).toBe("NOT_APPLICABLE_WITH_REASON");
    expect(manifest.entries[18]?.macosReason).toBe(19);
    expect(manifest.entries[19]?.macos).toBe("UNAVAILABLE");
    expect(manifest.entries[19]?.macosReason).toBe(1120);
    expect(manifest.entries[20]?.macos).toBe("NOT_APPLICABLE_WITH_REASON");
    expect(manifest.entries[20]?.macosReason).toBe(21);
    expect(manifest.entries[25]?.macos).toBe("DECLARED");
    expect(manifest.entries[25]?.windows).toBe("DECLARED");
  });

  it("exposes no secret-shaped field in the manifest", async () => {
    const bridge = new MockBridge();

    const serialized = JSON.stringify(await bridge.capabilityManifest()).toLowerCase();

    for (const forbidden of ["secret", "token", "password", "pin", "hash"]) {
      expect(serialized).not.toContain(forbidden);
    }
  });
});

describe("MockBridge — incident injection", () => {
  it("records the injected incident as a notice without mutating the phase", async () => {
    const bridge = new MockBridge();
    await bridge.createMission(demoConfig);
    await bridge.dispatch({ type: "activate", envelopeId: demoConfig.envelopeId });

    const projection = await bridge.injectIncident("COMMIT_UNKNOWN");

    expect(projection.phase).toBe("PRESENTATION");
    expect(projection.notices).toEqual(["Incident COMMIT_UNKNOWN injecté en mode TEST."]);
  });
});

describe("SecretHandleDto contract", () => {
  it("uses the camelCase roleTag key expected by the Rust boundary", () => {
    const handle: SecretHandleDto = { slot: 0, generation: 1, kind: 1, roleTag: 1 };

    expect(Object.keys(handle)).toContain("roleTag");
    expect(Object.keys(handle)).not.toContain("role_tag");
  });
});

describe("MockBridge — E4c reader and delivery", () => {
  it("returns T1.1 axes separately and a local TEST delivery status", async () => {
    const bridge = new MockBridge();
    const axes = await bridge.verifyExportAxes();
    expect(axes.integrity).toBe("VERIFIED");
    expect(axes.identity).toBe("TEST_SOFTWARE");
    expect(axes.disclosure).toBe("CLEAR_REPORT");
    const delivery = await bridge.deliverExportPackage();
    expect(delivery.status).toBe("DELIVERED_TEST_LOCAL");
    expect(delivery.copiedFiles).toBe(4);
  });
});
