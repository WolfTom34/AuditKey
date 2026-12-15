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
  "runtime_profile",
  "create_mission",
  "open_mission",
  "list_missions",
  "set_next_audit_due",
  "archive_mission",
  "purge_mission",
  "get_projection",
  "dispatch_ui_event",
  "submit_secret_ui",
  "submit_key_passphrase",
  "open_secret_window",
  "read_handover_code",
  "read_volume_recovery_code",
  "confirm_volume_recovery_saved",
  "volume_recovery_status",
  "restore_volume_recovery",
  "rotate_volume_passphrase",
  "read_export_secret",
  "read_recovery_key",
  "open_report_reader",
  "ask_alfred",
  "get_capability_manifest",
  "verify_export_axes",
  "deliver_export_package"
] as const;

/** Test-harness commands; `run_f1_replay` is absent from the production bridge. */
const READER_ONLY_COMMANDS = ["read_internal_report", "submit_pre_mission_secret"] as const;
const TEST_HARNESS_COMMANDS = ["inject_lab_incident", "run_f1_replay"] as const;
const DEBUG_ONLY_COMMANDS = new Set(["run_f1_replay"]);
const ALL_COMMANDS = [...BRIDGE_COMMANDS, ...READER_ONLY_COMMANDS, ...TEST_HARNESS_COMMANDS];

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
  return [...source.matchAll(/#\[cfg\(feature = "test-harness"\)\]\s*#\[command\]\s*pub fn (\w+)/g)].map(
    (match) => match[1]!
  );
}

function debugOnlyRegistered(): string[] {
  const source = readFileSync(LIB_RS, "utf8");
  const block = /generate_handler!\[([\s\S]*?)\]\)/.exec(source)?.[1] ?? "";
  return [...block.matchAll(/#\[cfg\(feature = "test-harness"\)\]\s*commands::(\w+)/g)].map(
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

    await bridge.dispatch({ type: "stage5D03", hasContradiction: true, includeByod: false, authorizedCidrs: ["192.168.1.0/24"] });

    expect(lastCall()).toEqual([
      "dispatch_ui_event",
      { event: { type: "stage5D03", hasContradiction: true, includeByod: false, authorizedCidrs: ["192.168.1.0/24"] } }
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

  it("stages a secret as a raw body with a purpose prefix", async () => {
    let captured: Uint8Array | undefined;
    invokeMock.mockImplementation(async (_command, payload) => {
      captured = new Uint8Array(payload as Uint8Array);
      return { slot: 0, generation: 1, kind: 1, roleTag: 1 };
    });
    const bytes = new Uint8Array([0, 1, 127, 128, 255]);

    await bridge.submitSecret("DIRECTOR_CODE", bytes);

    expect(captured).toBeInstanceOf(Uint8Array);
    expect(Array.from(captured!)).toEqual([1, 0, 1, 127, 128, 255]);
  });

  it("preserves every byte value across the IPC boundary", async () => {
    let captured: Uint8Array | undefined;
    invokeMock.mockImplementation(async (_command, payload) => {
      captured = new Uint8Array(payload as Uint8Array);
      return { slot: 0, generation: 1, kind: 1, roleTag: 1 };
    });
    const allBytes = Uint8Array.from({ length: 256 }, (_, index) => index);
    const expected = Array.from(allBytes);

    await bridge.submitSecret("AUDITOR_CODE", allBytes);

    expect(captured!.length).toBe(257);
    expect(captured![0]).toBe(2);
    expect(Array.from(captured!.slice(1))).toEqual(expected);
  });

  it("never turns secret bytes into a base64 string", async () => {
    invokeMock.mockResolvedValue({ slot: 0, generation: 1, kind: 1, roleTag: 1 });

    await bridge.submitSecret("DIRECTOR_CODE", new TextEncoder().encode("Dir#2026"));

    const payload = lastCall()[1];
    expect(payload).toBeInstanceOf(Uint8Array);
    expect(JSON.stringify(payload)).not.toContain(btoa("Dir#2026"));
  });

  it("reads the handover code as an ArrayBuffer", async () => {
    invokeMock.mockResolvedValue(new Uint8Array([49, 50, 51]).buffer);

    const bytes = await bridge.readHandoverCode();

    expect(lastCall()).toEqual(["read_handover_code"]);
    expect(bytes).toBeInstanceOf(Uint8Array);
    expect(Array.from(bytes)).toEqual([49, 50, 51]);
  });

  it("reads the one-time volume recovery code", async () => {
    invokeMock.mockResolvedValue(new Uint8Array([65, 66]).buffer);
    const bytes = await bridge.readVolumeRecoveryCode();
    expect(lastCall()).toEqual(["read_volume_recovery_code"]);
    expect(new TextDecoder().decode(bytes)).toBe("AB");
  });

  it("confirms that the recovery code was saved", async () => {
    await bridge.confirmVolumeRecoverySaved();
    expect(lastCall()).toEqual(["confirm_volume_recovery_saved"]);
  });

  it("reads the export secret as an ArrayBuffer", async () => {
    invokeMock.mockResolvedValue(new Uint8Array([69, 88, 80]).buffer);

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

  it("does not expose the lab incident command in the production bridge", () => {
    expect((bridge as { injectIncident?: unknown }).injectIncident).toBeUndefined();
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
    command.startsWith("read_") ? new Uint8Array([1, 2, 3]).buffer : baseProjection()
  );
  await target.runtimeProfile();
  await target.createMission(demoConfig);
  await target.openMission(demoConfig);
  await target.listMissions("/Volumes/AAK-A");
  await target.setNextAuditDue("/Volumes/AAK-A", "11".repeat(16), 1_700_000_000);
  await target.archiveMission("/Volumes/AAK-A", "11".repeat(16));
  await target.purgeMission("/Volumes/AAK-A", "11".repeat(16), {
    slot: 0,
    generation: 1,
    kind: 1,
    roleTag: 1
  }, true);
  await target.getProjection();
  await target.dispatch({ type: "stage8BackupAndClose" });
  await target.submitSecret("DIRECTOR_CODE", new Uint8Array([1]));
  await target.submitKeyPassphrase(new Uint8Array([2, 3]));
  await target.openSecretWindow("handover", 60_000);
  await target.readHandoverCode();
  await target.readVolumeRecoveryCode();
  await target.confirmVolumeRecoverySaved();
  await target.volumeRecoveryStatus();
  await target.restoreVolumeRecovery({
    keyADir: "/Volumes/AAK-A",
    keyAId: "11".repeat(16),
    recoveryCode: { slot: 0, generation: 1, kind: 8, roleTag: 3 },
    newPassphrase: { slot: 1, generation: 1, kind: 9, roleTag: 3 },
    confirmReplace: true
  });
  await target.rotateVolumePassphrase({
    keyADir: "/Volumes/AAK-A",
    keyAId: "11".repeat(16),
    oldPassphrase: { slot: 2, generation: 1, kind: 10, roleTag: 3 },
    newPassphrase: { slot: 1, generation: 1, kind: 9, roleTag: 3 }
  });
  await target.readExportSecret();
  await target.readRecoveryKey();
  await target.openReportReader();
  await target.askAlfred("E3-ACT", "COMPRENDRE");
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
    expect(debugOnlyDeclared().sort()).toEqual([...TEST_HARNESS_COMMANDS].sort());
  });

  it.skipIf(!RUST_SURFACE_AVAILABLE)("calls only commands registered in generate_handler!", () => {
    expect([...registeredCommands()].sort()).toEqual([...ALL_COMMANDS].sort());
    expect(debugOnlyRegistered().sort()).toEqual([...TEST_HARNESS_COMMANDS].sort());
  });

  it.skipIf(!RUST_SURFACE_AVAILABLE)("keeps debug-only commands out of the production bridge", () => {
    const bridgeSource = readFileSync(projectPath("src/tauri-bridge.ts"), "utf8");
    for (const command of DEBUG_ONLY_COMMANDS) {
      expect(bridgeSource).not.toContain(command);
    }
  });
});
