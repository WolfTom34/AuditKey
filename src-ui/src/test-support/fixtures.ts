/**
 * Test support shared by the cockpit Vitest suites.
 *
 * The DOM fixture is loaded from the real `src-ui/index.html` on purpose: the cockpit classes
 * resolve their elements by id at construction time, so any drift between the shipped markup and
 * the code must fail a test instead of silently passing.
 */
import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { vi } from "vitest";
import type { CockpitBridge } from "../bridge";
import type { MissionConfigDto, UiProjectionDto } from "../types";

/** Mission configuration equivalent to what the "Nouvelle mission" form produces. */
export const demoConfig: MissionConfigDto = {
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

/**
 * Secret-free projection used as a base for stub bridges.
 *
 * Every field is listed explicitly so that adding a field to `UiProjectionDto` breaks compilation
 * here rather than letting a stale fixture pass.
 */
export function baseProjection(overrides: Partial<UiProjectionDto> = {}): UiProjectionDto {
  return {
    phase: "ACTIVATION",
    orderStatus: "ABSENT",
    orderRecap: null,
    company: null,
    license: null,
    gates: [],
    routeStage: 3,
    actor: "NONE",
    accompanimentMode: "NONE",
    stage4Section: "S01",
    stage4ConfirmedMode: "NONE",
    stage5Completed: false,
    stage5D01Done: false,
    stage5D02Done: false,
    auditorMode: null,
    stage5D03Done: false,
    stage5D04Done: false,
    stage5D05Done: false,
    stage5D06Issued: false,
    stage5D06HandedOver: false,
    stage5D07Done: false,
    directorSessionActive: false,
    auditorSessionActive: false,
    auditorResumeAvailable: false,
    auditorCodeExpired: false,
    auditorRenewalRequired: false,
    recoveryRequired: false,
    recoveryIntentId: null,
    candidateDigest: "00".repeat(32),
    networkAssets: 0,
    networkTargets: 0,
    targetObservations: [],
    networkMode: "SIMULATED",
    networkPassState: "IDLE",
    networkPassIndex: 0,
    networkPairsDone: 0,
    networkPairsTotal: 0,
    hostOnlyPath: false,
    ecProposalPresent: false,
    ecProposalApproved: false,
    ecProposalConsumed: false,
    ecProposalApplied: false,
    ecQualification: {
      os: "macos",
      build: "26B131",
      evidenceDigest: null,
      actions: [],
      hostBuildMatches: true,
      helperAvailable: true
    },
    ecVerifiedCount: 0,
    ecRolledBackCount: 0,
    ecOutcomes: [],
    targetListDigest: null,
    hostIncluded: 0,
    hostSessions: [],
    parc: { rooms: [], devices: [] },
    rescan: { available: false, changes: [], exclusions: [] },
    reportSections: [],
    h26DeclarationPresent: false,
    h26DeclarationTestDateUtcS: null,
    h26DeclarationDeclaredAtUtcS: null,
    h26DeclarationDigest: null,
    findings: [],
    actions: [],
    hostCoverage: {
      numerator: 0,
      denominator: 0,
      scopeIntegrityValid: true,
      thresholdMet: false,
      provenUnfavorableCount: 0
    },
    reportState: "NOT_PREPARED",
    step8State: "PREPARATION",
    exportState: "NONE",
    backupBState: "NOT_STARTED",
    secretDeadlineMonoMs: null,
    secretRemainingMs: null,
    secretSessionActive: false,
    secretSessionRemainingMs: null,
    sessionLocked: false,
    notices: [],
    simulated: true,
    realEvidence: false,
    simulatedEvidence: false,
    networkPlanApproved: false,
    safePaused: false,
    r20Approvals: [],
    exportSecretAvailable: false,
    handoverPending: false,
    ...overrides
  };
}

/** Builds a fully stubbed bridge; every port is a fresh `vi.fn` unless overridden. */
export function makeBridge(overrides: Partial<CockpitBridge> = {}): CockpitBridge {
  return {
    runtimeProfile: vi.fn(async () => "test-harness" as const),
    createMission: vi.fn(async (_config: MissionConfigDto) => baseProjection()),
    openMission: vi.fn(async (_config: MissionConfigDto) => baseProjection()),
    listMissions: vi.fn(async (_keyADir: string) => []),
    setNextAuditDue: vi.fn(async () => undefined),
    archiveMission: vi.fn(async (_keyADir: string, _auditId: string) => undefined),
    purgeMission: vi.fn(async () => ({
      status: "PURGED" as const,
      planDigest: "00".repeat(32),
      verifiedLocations: []
    })),
    getProjection: vi.fn(async () => null),
    dispatch: vi.fn(async () => baseProjection()),
    submitSecret: vi.fn(async () => ({ slot: 0, generation: 1, kind: 1, roleTag: 1 })),
    readHandoverCode: vi.fn(async () => new TextEncoder().encode("12345678")),
    readVolumeRecoveryCode: vi.fn(async () =>
      new TextEncoder().encode("AAAA-BBBB-CCCC-DDDD-EEEE-FFFF-GGGG-HHHH")
    ),
    confirmVolumeRecoverySaved: vi.fn(async () => undefined),
    volumeRecoveryStatus: vi.fn(async () => true),
    restoreVolumeRecovery: vi.fn(async () => undefined),
    rotateVolumePassphrase: vi.fn(async () => undefined),
    readExportSecret: vi.fn(async () => new TextEncoder().encode("EXPORT-SECRET-DEMO")),
    readRecoveryKey: vi.fn(async () => new TextEncoder().encode("123456-789012-345678-901234-567890-123456-789012-345678")),
    openReportReader: vi.fn(async () => undefined),
    askAlfred: vi.fn(async () => ({
      contentId: "E3-ACT",
      mode: "COMPRENDRE",
      summaryFr: "Explication locale de test.",
      summaryEn: "Local test explanation.",
      limitsReminderFr: "Aucune conclusion de conformité.",
      limitsReminderEn: "No compliance conclusion."
    })),
    injectIncident: vi.fn(async (_kind: string) => baseProjection()),
    capabilityManifest: vi.fn(async () => ({ entries: [], simulated: true })),
    verifyExportAxes: vi.fn(async () => ({
      integrity: "VERIFIED",
      identity: "TEST_SOFTWARE",
      trust: "NOT_QUALIFIED",
      time: "NOT_VERIFIED",
      freshness: "UNKNOWN",
      disclosure: "CLEAR_REPORT",
      recipientBinding: "UNBOUND",
      osBuild: "TEST macOS",
      encryptionProfile: "SECRET-SCRYPT-V1"
    })),
    deliverExportPackage: vi.fn(async () => ({
      status: "DELIVERED_TEST_LOCAL",
      copiedFiles: 4
    })),
    onProjectionChanged: vi.fn(async () => () => undefined),
    ...overrides
  };
}

/**
 * Directory of this module, whether Vitest runs it through a `file:` URL (node environment) or an
 * `http:` one (jsdom environment).
 */
function startDirectory(): string {
  const url = new URL(".", import.meta.url);
  return url.protocol === "file:" ? fileURLToPath(url) : process.cwd();
}

/** Walks up from this module until `fileName` exists. */
function findUpward(fileName: string): string {
  let directory = startDirectory();
  for (let depth = 0; depth < 6; depth += 1) {
    const candidate = resolve(directory, fileName);
    if (existsSync(candidate)) {
      return candidate;
    }
    const parent = dirname(directory);
    if (parent === directory) {
      break;
    }
    directory = parent;
  }
  throw new Error(`${fileName} not found above ${startDirectory()}`);
}

/** Absolute path of a file relative to the `src-ui` project root. */
export function projectPath(relative: string): string {
  return resolve(dirname(findUpward("index.html")), relative);
}

const INDEX_HTML_PATH = projectPath("index.html");
let cachedIndexHtml: string | null = null;

/** Injects the real cockpit markup into the jsdom document. */
export function loadCockpitDocument(): void {
  cachedIndexHtml ??= readFileSync(INDEX_HTML_PATH, "utf8");
  const body = /<body[^>]*>([\s\S]*)<\/body>/i.exec(cachedIndexHtml)?.[1];
  if (body === undefined) {
    throw new Error("index.html: <body> element not found");
  }
  // Script tags inserted through innerHTML never run, but strip them anyway so jsdom cannot even
  // try to resolve the Vite module URL.
  document.body.innerHTML = body.replace(/<script[\s\S]*?<\/script>/gi, "");
}

/** Clears the document between tests so no listener or node survives. */
export function resetCockpitDocument(): void {
  document.body.innerHTML = "";
}

/** Drains the microtask queue enough times for one UI action to fully settle. */
export async function flush(times = 16): Promise<void> {
  for (let index = 0; index < times; index += 1) {
    await Promise.resolve();
  }
}

/** Labels of the decision buttons currently offered by the TUI. */
export function choiceLabels(): string[] {
  return Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
    (button) => (button.textContent ?? "").trim()
  );
}

/** Returns a decision button by its visible label, failing with the available labels. */
export function choice(label: string): HTMLButtonElement {
  const found = Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).find(
    (button) => (button.textContent ?? "").trim() === label
  );
  if (!found) {
    throw new Error(`no choice "${label}"; available: ${choiceLabels().join(" | ") || "<none>"}`);
  }
  return found;
}

/** Clicks a decision button and lets the async handler settle. */
export async function tapChoice(label: string): Promise<void> {
  choice(label).click();
  await flush();
}

/** Clicks any element by id and lets the async handler settle. */
export async function tapId(id: string): Promise<void> {
  const node = document.getElementById(id);
  if (!node) {
    throw new Error(`missing element #${id}`);
  }
  (node as HTMLButtonElement).click();
  await flush();
}

/** Types into an input/select by id (programmatic, bypasses `maxlength` on purpose). */
export function setValue(id: string, value: string): void {
  const node = document.getElementById(id);
  if (
    !(node instanceof HTMLInputElement) &&
    !(node instanceof HTMLSelectElement) &&
    !(node instanceof HTMLTextAreaElement)
  ) {
    throw new Error(`missing input #${id}`);
  }
  node.value = value;
}

/** Sets a checkbox by id. */
export function setChecked(id: string, checked: boolean): void {
  const node = document.getElementById(id);
  if (!(node instanceof HTMLInputElement)) {
    throw new Error(`missing checkbox #${id}`);
  }
  node.checked = checked;
}

/** Every live input value, used to prove no secret lingers in the form state. */
export function inputValues(): string[] {
  return Array.from(document.querySelectorAll<HTMLInputElement>("input, textarea, select")).map(
    (node) => node.value
  );
}

/** Full serialized markup of the cockpit body. */
export function markup(): string {
  return document.body.innerHTML;
}

/** Visible text of the cockpit body. */
export function visibleText(): string {
  return document.body.textContent ?? "";
}
