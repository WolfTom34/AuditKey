// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { baseProjection } from "../test-support/fixtures";
import { toUiEvent, toView } from "./adapter";
import type { CockpitCommand } from "./contracts";

const projection = baseProjection({
  phase: "HOSTS",
  orderRecap: {
    orderId: "CMD-1",
    company: "Exemple SAS",
    director: "Camille Martin",
    contractReference: "CMD-2026-001",
    documents: 3,
    product: "CLE-V1",
    licenseDays: 365
  },
  findings: [
    { ruleId: 5, module: 2, controlCode: 6, priorityCode: 1, covered: true, unfavorable: true }
  ],
  actions: [
    {
      actionId: 1,
      findingRuleIds: [5],
      kindCode: 1,
      kind: "FIX",
      modeCode: 1,
      mode: "EC",
      statusCode: 1,
      status: "PROPOSED",
      proposalJustification: "Preuve",
      decisionJustification: null,
      confirmedBy: null,
      confirmed: false,
      createdAtUtcS: 1,
      updatedAtUtcS: 2
    }
  ],
  parc: {
    rooms: [{ id: 1, name: "Bureau", order: 1 }],
    devices: [
      {
        id: 10,
        roomId: 1,
        label: "PC-1",
        assetId: null,
        ipv4: "192.168.1.10",
        mac: null,
        serial: null,
        source: "DECLARED",
        state: "CONFIRMED",
        exclusionReason: null
      }
    ]
  },
  hostSessions: [
    {
      slot: 1,
      assetId: "42".repeat(16),
      displayName: "P1",
      state: "DONE",
      status: "COMPLETE",
      recordLen: 0,
      reviewMask: 0,
      identityVerified: true
    }
  ],
  reportSections: [{ id: "1", title: "Synthèse", lines: ["ok"] }],
  hostCoverage: {
    numerator: 18,
    denominator: 25,
    scopeIntegrityValid: true,
    thresholdMet: true,
    provenUnfavorableCount: 1
  },
  reportState: "VALIDATED",
  step8State: "CLOSED",
  exportState: "PUBLISHED_VERIFIED",
  backupBState: "VERIFIED",
  gates: [
    {
      screen: "nouvelAudit",
      allowed: false,
      reasonCode: "LICENSE_GRACE_CLOSE_ONLY",
      reasonText: "Grâce limitée"
    }
  ]
});

function eventFor(command: CockpitCommand): string {
  const result = toUiEvent(command);
  expect(result.ok).toBe(true);
  if (!result.ok) throw new Error(result.error.message);
  return result.event.type;
}

describe("adaptateur V24.6.5", () => {
  it("mappe la projection sans inventer de risque, score ou licence", () => {
    const view = toView(projection, "poste");
    expect(view.screen).toBe("poste");
    expect(view.phase).toBe("HOSTS");
    expect(view.company?.name).toBe("Exemple SAS");
    expect(view.company?.siret).toBeNull();
    expect(view.license).toBeNull();
    expect(view.risk).toBeNull();
    expect(view.score).toBeNull();
    expect(view.coverage.numerator).toBe(18);
    expect(view.coverage.thresholdMet).toBe(true);
    expect(view.findings[0]?.module).toBe(2);
    expect(view.actions[0]?.justification).toBe("Preuve");
    expect(view.parc.devices[0]?.ipv4).toBe("192.168.1.10");
    expect(view.hosts[0]?.identityVerified).toBe(true);
    expect(view.report.reportState).toBe("VALIDATED");
    expect(view.unavailable).toContain("license");
    expect(view.unavailable).toContain("risk");
    expect(view.unavailable).toContain("score");
    expect(view.gates.nouvelAudit).toBe("Grâce limitée");
    expect(view.unavailable).toContain("company.siret");
  });

  it("nomme l'absence d'entreprise sans fabriquer de bloc", () => {
    const view = toView(baseProjection(), "commande");
    expect(view.company).toBeNull();
    expect(view.unavailable).toContain("company");
    expect(view.license).toBeNull();
    expect(view.risk).toBeNull();
  });

  it("signale une gate dont l'écran est inconnu", () => {
    const view = toView(
      baseProjection({
        gates: [
          {
            screen: "inconnu",
            allowed: false,
            reasonCode: "UNKNOWN",
            reasonText: null
          }
        ]
      }),
      "commande"
    );
    expect(view.unavailable).toContain("gates.inconnu");
  });

  it("ne contient aucun code ni secret", () => {
    const view = toView(projection, "auditeur");
    expect(Object.keys(view.auditor)).not.toContain("code");
    const text = JSON.stringify(view);
    expect(text).not.toContain('"code"');
    expect(text).not.toContain('"secret"');
    expect(text).not.toContain('"demoHints"');
    expect(text).not.toContain('"provisioning"');
  });

  it("mappe uniquement les commandes autorisées", () => {
    expect(eventFor({ type: "activateKey", envelopeId: "abc" })).toBe("activate");
    expect(eventFor({ type: "approveNetworkPlan" })).toBe("stage6ApproveNetworkPlan");
    expect(eventFor({ type: "runNetwork" })).toBe("stage6RunNetwork");
    expect(
      eventFor({
        type: "includeHost",
        assetId: "42".repeat(16),
        displayName: "P1",
        hostname: "pc-1",
        hardwareId: "hw-1"
      })
    ).toBe("stage7IncludeHost");
    expect(eventFor({ type: "reviewModule", slot: 1, module: 2 })).toBe("stage7ReviewModule");
    expect(eventFor({ type: "attestPolicyConflict", sourceRef: "GPO" })).toBe(
      "stage7AttestNoPolicyConflict"
    );
    expect(
      eventFor({ type: "recordDecision", slot: 1, ruleId: 5, decision: "FIX_NOW" })
    ).toBe("stage7RecordDecision");
    expect(eventFor({ type: "prepareReport" })).toBe("stage8PrepareReport");
    expect(eventFor({ type: "publishDeliverables" })).toBe("stage8PublishDeliverables");
    expect(eventFor({ type: "backupAndClose" })).toBe("stage8BackupAndClose");
  });

  it("refuse les commandes de démonstration et l'action en un clic", () => {
    for (const command of [
      { type: "demo", action: "expire" },
      { type: "applyAction", actionId: "a1" },
      { type: "importCompanyFile", fileName: "f.json", size: 10, content: "{}" }
    ] satisfies CockpitCommand[]) {
      const result = toUiEvent(command);
      expect(result.ok).toBe(false);
      if (!result.ok) expect(result.error.code).toBe("NOT_IMPLEMENTED");
    }
  });

  it("exige SECRET_UI pour les commandes à secret", () => {
    for (const command of [
      { type: "resumeDirector" },
      { type: "resumeAuditor" },
      { type: "unlockSession" },
      { type: "validateDirector", presentedCandidateDigest: "00".repeat(32) },
      { type: "backupAndCloseWithPassphrase" }
    ] satisfies CockpitCommand[]) {
      const result = toUiEvent(command);
      expect(result.ok).toBe(false);
      if (!result.ok) expect(result.error.code).toBe("SECRET_REQUIRED");
    }
  });
});
