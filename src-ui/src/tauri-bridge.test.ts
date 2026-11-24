import { existsSync, readFileSync } from "node:fs";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { TauriBridge } from "./tauri-bridge";
import { baseProjection, demoConfig, projectPath } from "./test-support/fixtures";

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));

const COMMANDS_RS = projectPath("../src-tauri/src/commands.rs");
const LIB_RS = projectPath("../src-tauri/src/lib.rs");
const RUST_SURFACE_AVAILABLE = existsSync(COMMANDS_RS) && existsSync(LIB_RS);

/** Every command the TypeScript bridge is allowed to call, in registration order. */
const BRIDGE_COMMANDS = [
  "create_mission",
  "open_mission",
  "get_projection",
  "dispatch_ui_event",
  "submit_secret_ui",
  "read_handover_code",
  "read_export_secret",
  "ask_alfred",
  "inject_lab_incident",
  "get_capability_manifest",
  "verify_export_axes",
  "deliver_export_package"
] as const;

/** Debug-only commands intentionally absent from the production TypeScript bridge. */
const DEBUG_ONLY_COMMANDS = new Set(["run_f1_replay"]);
const ALL_COMMANDS = [...BRIDGE_COMMANDS, ...DEBUG_ONLY_COMMANDS];

function declaredCommands(): string[] {
  const source = readFileSync(COMMANDS_RS, "utf8");
  return [...source.matchAll(/#\[command\]\s*pub fn (\w+)/g)].map((match) => match[1]!);
}

function registeredCommands(): string[] {
  const source = readFileSync(LIB_RS, "utf8");
  const block = /generate_handler!\[([\s\S]*?)\]\)/.exec(source)?.[1] ?? "";
  return [...block.matchAll(/commands::(\w+)/g)].map((match) => match[1]!);
}

function debugOnlyDeclared(): string[] {
  const source = readFileSync(COMMANDS_RS, "utf8");
  return [...source.matchAll(/#\[cfg\(debug_assertions\)\]\s*#\[command\]\s*pub fn (\w+)/g)].map(
    (match) => match[1]!
  );
}

function debugOnlyRegistered(): string[] {
  const source = readFileSync(LIB_RS, "utf8");
  const block = /generate_handler!\[([\s\S]*?)\]\)/.exec(source)?.[1] ?? "";
  return [...block.matchAll(/#\[cfg\(debug_assertions\)\]\s*commands::(\w+)/g)].map(
    (match) => match[1]!
  );
}

/** Returns the exact argument list of the single recorded invoke call. */
function lastCall(): unknown[] {
  const call = invokeMock.mock.calls.at(-1);
  if (!call) {
    throw new Error("invoke was never called");
  }
  return call;
}

let bridge: TauriBridge;

beforeEach(() => {
  invokeMock.mockReset();
  bridge = new TauriBridge();
});

describe("TauriBridge — command names and payloads", () => {
  it("creates a mission with create_mission and a camelCase config", async () => {
    invokeMock.mockResolvedValue(baseProjection());

    await bridge.createMission(demoConfig);

    expect(lastCall()).toEqual(["create_mission", { config: demoConfig }]);
    expect(JSON.stringify(lastCall())).toContain('"keyAId"');
    expect(JSON.stringify(lastCall())).not.toContain("key_a_id");
  });

  it("reads the projection with no argument at all", async () => {
    invokeMock.mockResolvedValue(baseProjection());

    await bridge.getProjection();

    expect(lastCall()).toEqual(["get_projection"]);
  });

  it("forwards the typed event verbatim under dispatch_ui_event", async () => {
    invokeMock.mockResolvedValue(baseProjection());

    await bridge.dispatch({ type: "stage5D03", hasContradiction: true, includeByod: false });

    expect(lastCall()).toEqual([
      "dispatch_ui_event",
      { event: { type: "stage5D03", hasContradiction: true, includeByod: false } }
    ]);
  });

  it("nests a Stage 4 event without flattening it", async () => {
    invokeMock.mockResolvedValue(baseProjection());

    await bridge.dispatch({
      type: "stage4",
      event: { type: "jumpToSection", section: "S04" }
    });

    expect(lastCall()).toEqual([
      "dispatch_ui_event",
      { event: { type: "stage4", event: { type: "jumpToSection", section: "S04" } } }
    ]);
  });

  it("sends the standard camelCase serialization of every event the cockpit emits", async () => {
    invokeMock.mockResolvedValue(baseProjection());
    const events = [
      { type: "activate", envelopeId: "ENV-2026-001" },
      { type: "stage5D01", risk: "MODERE" },
      { type: "stage5D02", designation: "SELF" },
      { type: "stage5D04", directorSecret: { slot: 0, generation: 1, kind: 1, roleTag: 1 } },
      { type: "stage5D05", confirmed: true },
      { type: "stage5D06IssueAuditor" },
      { type: "stage5D06Handover", handover: "DECLARED_DELIVERED" },
      { type: "stage5D07AuditorEntry", auditorSecret: { slot: 1, generation: 1, kind: 2, roleTag: 2 } },
      { type: "unlockSession", directorSecret: { slot: 0, generation: 1, kind: 1, roleTag: 1 } },
      { type: "stage5RequestNetworkPreparation" },
      { type: "stage6ApproveNetworkPlan" },
      { type: "stage6RunNetwork" },
      { type: "stage7RunBaseline" },
      { type: "stage8PrepareReport" },
      { type: "stage8SubmitCandidate" },
      { type: "stage8ValidateDirector", presentedCandidateDigest: "ab".repeat(32), directorSecret: { slot: 0, generation: 1, kind: 1, roleTag: 1 } },
      { type: "stage8PublishDeliverables" },
      { type: "stage8RevealExportSecret" },
      { type: "stage8CloseExportSecret" },
      { type: "stage8BackupAndClose" }
    ] as const;

    for (const event of events) {
      await bridge.dispatch(event);
    }

    expect(invokeMock).toHaveBeenCalledTimes(events.length);
    for (const [index, event] of events.entries()) {
      expect(invokeMock.mock.calls[index]?.[1]).toEqual({ event });
    }
  });

  it("stages a secret as a byte array wrapped in a request object", async () => {
    let captured: unknown[] = [];
    invokeMock.mockImplementation(async (command, payload) => {
      captured = [command, JSON.parse(JSON.stringify(payload))];
      return { slot: 0, generation: 1, kind: 1, roleTag: 1 };
    });
    const bytes = new Uint8Array([0, 1, 127, 128, 255]);

    await bridge.submitSecret("DIRECTOR_CODE", bytes);

    expect(captured).toEqual([
      "submit_secret_ui",
      { request: { purpose: "DIRECTOR_CODE", bytes: [0, 1, 127, 128, 255] } }
    ]);
  });

  it("preserves every byte value across the IPC boundary", async () => {
    let captured: { request: { purpose: string; bytes: number[] } } | undefined;
    invokeMock.mockImplementation(async (_command, payload) => {
      captured = JSON.parse(JSON.stringify(payload));
      return { slot: 0, generation: 1, kind: 1, roleTag: 1 };
    });
    const allBytes = Uint8Array.from({ length: 256 }, (_, index) => index);

    await bridge.submitSecret("AUDITOR_CODE", allBytes);

    expect(captured!.request.purpose).toBe("AUDITOR_CODE");
    expect(captured!.request.bytes).toEqual(
      Array.from({ length: 256 }, (_, index) => index)
    );
    expect(captured!.request.bytes).toHaveLength(256);
  });

  it("never turns secret bytes into a base64 string", async () => {
    invokeMock.mockResolvedValue({ slot: 0, generation: 1, kind: 1, roleTag: 1 });

    await bridge.submitSecret("DIRECTOR_CODE", new TextEncoder().encode("Dir#2026"));

    const payload = lastCall()[1] as { request: { bytes: unknown } };
    expect(Array.isArray(payload.request.bytes)).toBe(true);
    expect(JSON.stringify(payload)).not.toContain(btoa("Dir#2026"));
  });

  it("reads the handover code and converts the number array to bytes", async () => {
    invokeMock.mockResolvedValue([49, 50, 51]);

    const bytes = await bridge.readHandoverCode();

    expect(lastCall()).toEqual(["read_handover_code"]);
    expect(bytes).toBeInstanceOf(Uint8Array);
    expect(Array.from(bytes)).toEqual([49, 50, 51]);
  });

  it("reads the export secret and converts the number array to bytes", async () => {
    invokeMock.mockResolvedValue([69, 88, 80]);

    const bytes = await bridge.readExportSecret();

    expect(lastCall()).toEqual(["read_export_secret"]);
    expect(bytes).toBeInstanceOf(Uint8Array);
    expect(new TextDecoder().decode(bytes)).toBe("EXP");
  });

  it("asks Alfred with a nested camelCase request", async () => {
    invokeMock.mockResolvedValue({
      contentId: "E3-ACT",
      mode: "COMPRENDRE",
      summaryFr: "s",
      summaryEn: "s",
      limitsReminderFr: "l",
      limitsReminderEn: "l"
    });

    await bridge.askAlfred("E3-ACT", "COMPRENDRE");

    expect(lastCall()).toEqual([
      "ask_alfred",
      { request: { contentId: "E3-ACT", mode: "COMPRENDRE" } }
    ]);
  });

  it("injects a lab incident by its kind string", async () => {
    invokeMock.mockResolvedValue(baseProjection());

    await bridge.injectIncident("COMMIT_UNKNOWN");

    expect(lastCall()).toEqual(["inject_lab_incident", { incident: "COMMIT_UNKNOWN" }]);
  });

  it("requests the capability manifest with no argument", async () => {
    invokeMock.mockResolvedValue({ entries: [], simulated: true });

    await bridge.capabilityManifest();

    expect(lastCall()).toEqual(["get_capability_manifest"]);
  });

  it("propagates a backend refusal instead of swallowing it", async () => {
    invokeMock.mockRejectedValue("no mission created yet");

    await expect(bridge.getProjection()).rejects.toBe("no mission created yet");
  });

  it("propagates a refusal from a secret read", async () => {
    invokeMock.mockRejectedValue("no export secret available");

    await expect(bridge.readExportSecret()).rejects.toBe("no export secret available");
  });
});

/** Calls every method of the bridge once so the observed command set can be compared. */
async function exerciseBridge(target: TauriBridge): Promise<void> {
  invokeMock.mockImplementation(async (command: string) =>
    command.startsWith("read_") ? [1, 2, 3] : baseProjection()
  );
  await target.createMission(demoConfig);
  await target.openMission(demoConfig);
  await target.getProjection();
  await target.dispatch({ type: "stage8BackupAndClose" });
  await target.submitSecret("DIRECTOR_CODE", new Uint8Array([1]));
  await target.readHandoverCode();
  await target.readExportSecret();
  await target.askAlfred("E3-ACT", "COMPRENDRE");
  await target.injectIncident("KEY_REMOVED");
  await target.capabilityManifest();
  await target.verifyExportAxes();
  await target.deliverExportPackage();
}

/** Command names actually sent through `invoke`, deduplicated. */
function invokedCommands(calls: unknown[][]): string[] {
  return [...new Set(calls.map((call) => String(call[0])))].sort();
}

describe("TauriBridge — Rust surface parity", () => {
  it("invokes exactly the documented command set, no more and no less", async () => {
    await exerciseBridge(bridge);

    expect(invokedCommands(invokeMock.mock.calls)).toEqual([...BRIDGE_COMMANDS].sort());
  });

  it.skipIf(!RUST_SURFACE_AVAILABLE)("calls only commands declared with #[command]", () => {
    expect([...declaredCommands()].sort()).toEqual([...ALL_COMMANDS].sort());
    expect(debugOnlyDeclared()).toEqual([...DEBUG_ONLY_COMMANDS]);
  });

  it.skipIf(!RUST_SURFACE_AVAILABLE)("calls only commands registered in generate_handler!", () => {
    expect([...registeredCommands()].sort()).toEqual([...ALL_COMMANDS].sort());
    expect(debugOnlyRegistered()).toEqual([...DEBUG_ONLY_COMMANDS]);
  });

  it.skipIf(!RUST_SURFACE_AVAILABLE)("keeps debug-only commands out of the production bridge", () => {
    const bridgeSource = readFileSync(projectPath("src/tauri-bridge.ts"), "utf8");
    for (const command of DEBUG_ONLY_COMMANDS) {
      expect(bridgeSource).not.toContain(command);
    }
  });
});
