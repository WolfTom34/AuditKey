import { describe, expect, it } from "vitest";
import { MockBridge } from "./mock-bridge";
import type { MissionConfigDto } from "./types";

const config: MissionConfigDto = {
  auditId: "11".repeat(16),
  keyAId: "a1".repeat(16),
  assetId: "42".repeat(16),
  keyADir: "/tmp/aak-a",
  keyBDir: "/tmp/aak-b",
  envelopeId: "ENV-2026-001",
  environment: "TEST",
  targetOs: "MACOS",
  networkMode: "SIMULATED",
  freeBytes: 10_485_760,
  backupBRealTest: false
};

describe("cockpit bridge contract", () => {
  it("runs the six-stage flow without leaking secrets in projections", async () => {
    const bridge = new MockBridge();
    let projection = await bridge.createMission(config);
    expect(projection.phase).toBe("ACTIVATION");

    projection = await bridge.dispatch({ type: "activate", envelopeId: "ENV-2026-001" });
    expect(projection.phase).toBe("PRESENTATION");

    projection = await bridge.dispatch({
      type: "stage4",
      event: { type: "requestStage5Handoff" }
    });
    expect(projection.phase).toBe("DECLARATIONS");

    const director = await bridge.submitSecret("DIRECTOR_CODE", new TextEncoder().encode("Dir#2026"));
    expect(director.slot).toBe(0);
    expect(director.kind).toBe(1);
    expect(JSON.stringify(director)).not.toContain("Dir#2026");

    projection = await bridge.dispatch({ type: "stage5D01", risk: "MODERE" });
    projection = await bridge.dispatch({ type: "stage5D02", designation: "OTHER" });
    projection = await bridge.dispatch({
      type: "stage5D03",
      hasContradiction: false,
      includeByod: false,
      authorizedCidrs: ["192.168.1.0/24"]
    });
    projection = await bridge.dispatch({ type: "stage5D04", directorSecret: director });
    projection = await bridge.dispatch({ type: "stage5D05", confirmed: true });
    projection = await bridge.dispatch({ type: "stage5D06IssueAuditor" });
    projection = await bridge.dispatch({
      type: "stage5D06Handover",
      handover: "DECLARED_DELIVERED"
    });
    const auditor = await bridge.submitSecret("AUDITOR_CODE", new TextEncoder().encode("12345678"));
    projection = await bridge.dispatch({ type: "stage5D07AuditorEntry", auditorSecret: auditor });
    projection = await bridge.dispatch({ type: "stage5RequestNetworkPreparation" });
    expect(projection.phase).toBe("NETWORK");

    projection = await bridge.dispatch({ type: "stage6ApproveNetworkPlan" });
    projection = await bridge.dispatch({ type: "stage6RunNetwork" });
    expect(projection.phase).toBe("HOSTS");
    projection = await bridge.dispatch({ type: "stage7RunBaseline" });
    expect(projection.phase).toBe("REPORT");
    expect(projection.hostCoverage.thresholdMet).toBe(true);

    projection = await bridge.dispatch({ type: "stage8PrepareReport" });
    expect(projection.reportState).toBe("DRAFT_READY");
    projection = await bridge.dispatch({ type: "stage8SubmitCandidate" });
    projection = await bridge.dispatch({
      type: "stage8ValidateDirector",
      presentedCandidateDigest: projection.candidateDigest,
      directorSecret: { slot: 0, generation: 1, kind: 1, roleTag: 1 }
    });
    expect(projection.reportState).toBe("VALIDATED");
    projection = await bridge.dispatch({ type: "stage8PublishDeliverables" });
    expect(projection.exportSecretAvailable).toBe(true);
    const exportSecret = await bridge.readExportSecret();
    expect(new TextDecoder().decode(exportSecret)).toBe("EXPORT-SECRET-DEMO");

    projection = await bridge.dispatch({ type: "stage8RevealExportSecret" });
    projection = await bridge.dispatch({ type: "stage8CloseExportSecret" });
    projection = await bridge.dispatch({ type: "stage8BackupAndClose" });
    expect(projection.phase).toBe("CLOSED");
    expect(projection.backupBState).toBe("SIMULATED");

    const serialized = JSON.stringify(projection);
    expect(serialized).not.toContain("Dir#2026");
    expect(serialized).not.toContain("12345678");
    expect(serialized).not.toContain("EXPORT-SECRET-DEMO");
    expect(serialized).not.toContain("ENV-2026-001");
  });

  it("exposes H01..H26 capability entries without secret fields", async () => {
    const bridge = new MockBridge();
    const manifest = await bridge.capabilityManifest();
    expect(manifest.entries).toHaveLength(26);
    expect(manifest.entries[0]?.control).toBe("H01");
    expect(manifest.entries[25]?.control).toBe("H26");
    const serialized = JSON.stringify(manifest).toLowerCase();
    expect(serialized).not.toContain("secret");
    expect(serialized).not.toContain("token");
    expect(serialized).not.toContain("password");
  });
});
