// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CockpitBridge } from "../bridge";
import { setLanguage } from "../i18n";
import { baseProjection } from "../test-support/fixtures";
import type {
  CompanyProfileDto,
  FindingDto,
  HostSessionViewDto,
  LicenseRecordDto,
  MissionConfigDto,
  MissionSummaryDto,
  SecretHandleDto,
  UiEventDto,
  UiProjectionDto
} from "../types";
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
  missions: readonly MissionSummaryDto[] = [],
  overrides: Partial<CockpitBridge> = {}
): CockpitBridge {
  return {
    getProjection: async () => projection,
    onProjectionChanged: async () => () => {},
    listMissions: async () => [...missions],
    ...overrides
  } as unknown as CockpitBridge;
}

const companyProfile = (): CompanyProfileDto => ({
  legalName: "Exemple SAS",
  siret: "73282932000074",
  sector: "Industrie",
  directorFirstName: "Camille",
  directorLastName: "Martin",
  directorRole: "GERANT",
  directorRoleOther: null,
  directorEmail: "camille@example.fr",
  directorPhone: "+33612345678",
  employees: 24,
  sites: [{ name: "Siège", city: "Lyon" }],
  estimatedWorkstations: 18,
  management: "MIXTE",
  activity: "Atelier de fabrication et de pose de menuiseries sur mesure.",
  perceivedRiskLevel: "MODERE",
  perceivedRiskNote: "Vigilance sur les accès distants",
  orderReference: "CMD-2026-001",
  contractSignedAt: "2026-12-09T15:00:00Z",
  termsVersion: "2026-12",
  termsAcceptedAt: "2026-12-09T15:00:00Z",
  product: "CLE-V1",
  licenseDays: 365
});

const missionSummary = (): MissionSummaryDto => ({  auditId: "11".repeat(16),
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
});

beforeEach(() => {
  document.body.innerHTML = "";
  document.body.classList.remove("aak-v2465-host");
  window.localStorage.clear();
  setLanguage("fr");
});

const hostSession = (overrides: Partial<HostSessionViewDto> = {}): HostSessionViewDto => ({
  slot: 1,
  assetId: "42".repeat(16),
  displayName: "PC-1",
  state: "BASELINE_CLOSED",
  status: "COMPLET",
  recordLen: 26,
  reviewMask: 0,
  identityVerified: true,
  ...overrides
});

const hostFinding = (): FindingDto => ({
  hostAssetId: "42".repeat(16),
  ruleId: 5,
  module: 2,
  controlCode: 6,
  priorityCode: 1,
  covered: true,
  unfavorable: true
});

const closedMission = (): MissionSummaryDto => ({
  ...missionSummary(),
  state: "ARCHIVED",
  closedAtUtcS: 100
});

describe("application V24.6.5 — vagues 1 à 3", () => {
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
    const app = new V2465App(bridgeFor(null, [missionSummary()]));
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

  it("affiche le profil entreprise V2 en lecture seule", async () => {
    const projection = baseProjection({
      phase: "PRESENTATION",
      company: companyProfile()
    });
    const app = new V2465App(bridgeFor(projection));
    await app.start();

    expect(document.querySelector("[data-screen='entreprise']")).not.toBeNull();
    expect(document.body.textContent).toContain("73282932000074");
    expect(document.body.textContent).toContain("Camille Martin");
    expect(document.body.textContent).toContain("lecture seule");
  });

  it("propose D02 en phase déclarations", async () => {
    const projection = baseProjection({
      phase: "DECLARATIONS",
      company: companyProfile(),
      stage5D03Done: true
    });
    const app = new V2465App(bridgeFor(projection));
    await app.start();

    expect(document.querySelector("[data-screen='auditeur']")).not.toBeNull();
    expect(document.body.textContent).toContain("D02");
    expect(document.body.textContent).toContain("Enregistrer la désignation");
  });

  it("passe par SECRET_UI pour créer le code dirigeant", async () => {
    const handle: SecretHandleDto = { slot: 0, generation: 1, kind: 1, roleTag: 1 };
    const promptSecret = vi.fn(async () => handle);
    const dispatch = vi.fn(async (_event: UiEventDto) =>
      baseProjection({
        phase: "DECLARATIONS",
        company: companyProfile(),
        stage5D02Done: true,
        stage5D03Done: true,
        stage5D04Done: true
      })
    );
    const projection = baseProjection({
      phase: "DECLARATIONS",
      company: companyProfile(),
      stage5D02Done: true,
      stage5D03Done: true
    });
    const app = new V2465App(bridgeFor(projection, [], { promptSecret, dispatch }));
    await app.start();

    const create = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Créer le code dirigeant"
    ) as HTMLButtonElement;
    create.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(promptSecret).toHaveBeenCalledWith("DIRECTOR_CODE", "Créer le code dirigeant");
    expect(dispatch).toHaveBeenCalledWith({ type: "stage5D04", directorSecret: handle });
    expect(document.querySelector("input[type='password']")).toBeNull();
  });

  it("ouvre une mission depuis la liste", async () => {
    const openMission = vi.fn(async (_config: import("../types").MissionConfigDto) =>
      baseProjection({ phase: "ACTIVATION" })
    );
    const app = new V2465App(
      bridgeFor(null, [missionSummary()], { openMission } as Partial<CockpitBridge>)
    );
    await app.start();

    const pathInput = document.querySelector(
      "input[aria-label='Chemin de la Clé A']"
    ) as HTMLInputElement;
    pathInput.value = "/tmp/aak-a";
    pathInput.dispatchEvent(new Event("input", { bubbles: true }));
    const list = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Lister"
    ) as HTMLButtonElement;
    list.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    const choose = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Choisir"
    ) as HTMLButtonElement;
    choose.click();

    const path = document.querySelector(
      "input[aria-label='Chemin de la Clé A']"
    ) as HTMLInputElement;
    path.value = "/tmp/aak-a";
    path.dispatchEvent(new Event("input", { bubbles: true }));
    const keyAId = document.querySelector(
      "input[placeholder='32 caractères hexadécimaux']"
    ) as HTMLInputElement;
    keyAId.value = "a1".repeat(16);
    keyAId.dispatchEvent(new Event("input", { bubbles: true }));
    const keyBDir = document.querySelector(
      "input[placeholder='/Volumes/CLE-B']"
    ) as HTMLInputElement;
    keyBDir.value = "/tmp/aak-b";
    keyBDir.dispatchEvent(new Event("input", { bubbles: true }));
    const envelope = document.querySelector(
      "input[placeholder='Envelope ID du contrat']"
    ) as HTMLInputElement;
    envelope.value = "ENV-2026-001";
    envelope.dispatchEvent(new Event("input", { bubbles: true }));

    const open = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Ouvrir"
    ) as HTMLButtonElement;
    open.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(openMission).toHaveBeenCalledWith(
      expect.objectContaining({
        auditId: "11".repeat(16),
        assetId: "42".repeat(16),
        keyAId: "a1".repeat(16),
        keyADir: "/tmp/aak-a",
        keyBDir: "/tmp/aak-b",
        envelopeId: "ENV-2026-001"
      })
    );
  });

  it("affiche D03 puis passe au scan", async () => {
    const dispatch = vi.fn(async (_event: UiEventDto) =>
      baseProjection({ phase: "NETWORK", stage5D03Done: true })
    );
    const app = new V2465App(
      bridgeFor(baseProjection({ phase: "NETWORK" }), [], { dispatch })
    );
    await app.start();

    expect(document.querySelector("[data-screen='declaration']")).not.toBeNull();
    expect(document.body.textContent).toContain("D03 · Périmètre");
    const ranges = document.querySelector("textarea") as HTMLTextAreaElement;
    ranges.value = "192.168.1.0/24\n10.0.0.0/8";
    const confirm = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Confirmer le périmètre"
    ) as HTMLButtonElement;
    confirm.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith({
      type: "stage5D03",
      hasContradiction: false,
      includeByod: false,
      authorizedCidrs: ["192.168.1.0/24", "10.0.0.0/8"]
    });
  });

  it("approuve le plan de découverte", async () => {
    const dispatch = vi.fn(async (_event: UiEventDto) =>
      baseProjection({
        phase: "NETWORK",
        stage5D03Done: true,
        networkPlanApproved: true
      })
    );
    const app = new V2465App(
      bridgeFor(baseProjection({ phase: "NETWORK", stage5D03Done: true }), [], { dispatch })
    );
    await app.start();

    expect(document.querySelector("[data-screen='scan']")).not.toBeNull();
    const approve = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Approuver le plan"
    ) as HTMLButtonElement;
    approve.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith({ type: "stage6ApproveNetworkPlan" });
  });

  it("affiche la carte puis la sécurité et sonde R20 en deux étapes", async () => {
    let projection = baseProjection({
      phase: "NETWORK",
      stage5D03Done: true,
      networkPlanApproved: true,
      networkMode: "REAL",
      networkPairsDone: 5,
      networkPairsTotal: 10,
      networkPassState: "COMPLETED",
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
            source: "OBSERVED",
            state: "TO_QUALIFY",
            exclusionReason: null
          }
        ]
      }
    });
    const dispatch = vi.fn(async (event: UiEventDto) => {
      if (event.type === "stage6ApproveR20Probe") {
        projection = {
          ...projection,
          r20Approvals: [
            {
              approvalId: 1,
              targetIpv4: event.address,
              scopeVersion: 1,
              createdAtUtcS: 1_700_000_000,
              consumedAtUtcS: null
            }
          ]
        };
      } else if (event.type === "stage6ExecuteR20Probe") {
        projection = {
          ...projection,
          r20Approvals: projection.r20Approvals.map((approval) => ({
            ...approval,
            consumedAtUtcS: 1_700_000_001
          }))
        };
      }
      return projection;
    });
    const app = new V2465App(bridgeFor(projection, [], { dispatch }));
    await app.start();

    const carte = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Voir la carte"
    ) as HTMLButtonElement;
    carte.click();
    expect(document.querySelector("[data-screen='carte']")).not.toBeNull();
    expect(document.body.textContent).toContain("PC-1");

    const securite = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Passer à la sécurité"
    ) as HTMLButtonElement;
    securite.click();
    expect(document.querySelector("[data-screen='securite']")).not.toBeNull();
    expect(document.body.textContent).toContain("R20");

    const address = document.querySelector(
      "input[aria-label='Adresse pour R20']"
    ) as HTMLInputElement;
    address.value = "192.168.1.10";
    const approve = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Demander l’accord R20"
    ) as HTMLButtonElement;
    approve.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith({
      type: "stage6ApproveR20Probe",
      address: "192.168.1.10"
    });

    const execute = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Sonder R20"
    ) as HTMLButtonElement;
    expect(execute).toBeDefined();
    execute.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith({
      type: "stage6ExecuteR20Probe",
      approvalId: 1
    });
    expect(document.body.textContent).toContain("Dernier accord R20 consommé");
  });

  it("affiche les postes et ouvre le bilan", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      hostSessions: [hostSession()],
      findings: [hostFinding()]
    });
    const app = new V2465App(bridgeFor(projection));
    await app.start();

    expect(document.querySelector("[data-screen='postes']")).not.toBeNull();
    expect(document.body.textContent).toContain("PC-1");
    const open = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Ouvrir"
    ) as HTMLButtonElement;
    open.click();

    expect(document.querySelector("[data-screen='poste']")).not.toBeNull();
    expect(document.body.textContent).toContain("Baseline P1");
    expect(document.body.textContent).toContain("M01");
  });

  it("enregistre une décision de poste", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      hostSessions: [hostSession()],
      findings: [hostFinding()]
    });
    const dispatch = vi.fn(async (_event: UiEventDto) => projection);
    const app = new V2465App(bridgeFor(projection, [], { dispatch }));
    await app.start();
    const open = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Ouvrir"
    ) as HTMLButtonElement;
    open.click();

    const fix = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Corriger"
    ) as HTMLButtonElement;
    fix.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith(
      expect.objectContaining({
        type: "stage7RecordDecision",
        slot: 1,
        ruleId: 5,
        decision: "FIX_NOW"
      })
    );
  });

  it("lance la baseline du poste", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      hostSessions: [hostSession({ state: "INCLUDED" })],
      findings: [hostFinding()]
    });
    const dispatch = vi.fn(async (_event: UiEventDto) => projection);
    const app = new V2465App(bridgeFor(projection, [], { dispatch }));
    await app.start();
    const open = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Ouvrir"
    ) as HTMLButtonElement;
    open.click();

    const baseline = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Lancer la baseline"
    ) as HTMLButtonElement;
    baseline.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith({ type: "stage7RunBaseline" });
  });

  it("propose une EC depuis la remédiation", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      hostSessions: [hostSession()],
      ecQualification: {
        os: "macos",
        build: "26B131",
        evidenceDigest: null,
        actions: ["REM01"],
        hostBuildMatches: true,
        helperAvailable: true
      }
    });
    const dispatch = vi.fn(async (_event: UiEventDto) => projection);
    const app = new V2465App(bridgeFor(projection, [], { dispatch }));
    await app.start();
    const remediation = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Voir la remédiation"
    ) as HTMLButtonElement;
    remediation.click();

    expect(document.querySelector("[data-screen='remediation']")).not.toBeNull();
    expect(document.body.textContent).toContain("1 · Proposer");
    const propose = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Proposer l'EC"
    ) as HTMLButtonElement;
    propose.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith(
      expect.objectContaining({ type: "stage7ProposeEc", remediation: 1 })
    );
  });

  it("approuve une EC en attente", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      hostSessions: [hostSession()],
      ecProposalPresent: true,
      ecProposalApproved: false
    });
    const dispatch = vi.fn(async (_event: UiEventDto) => projection);
    const app = new V2465App(bridgeFor(projection, [], { dispatch }));
    await app.start();
    const remediation = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Voir la remédiation"
    ) as HTMLButtonElement;
    remediation.click();

    expect(document.body.textContent).toContain("2 · Approuver");
    const approve = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Approuver l'EC"
    ) as HTMLButtonElement;
    approve.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith({ type: "stage7ApproveEc" });
  });

  it("affiche la clôture et sa checklist", async () => {
    const projection = baseProjection({
      phase: "REPORT",
      reportSections: [{ id: "1", title: "Synthèse", lines: ["ok"] }],
      closureGates: [{ gate: "COVERAGE", status: "PASSED", detailCode: 0 }],
      closureReserves: []
    });
    const app = new V2465App(bridgeFor(projection));
    await app.start();

    expect(document.querySelector("[data-screen='cloture']")).not.toBeNull();
    expect(document.body.textContent).toContain("Checklist de clôture");
    expect(document.body.textContent).toContain("COVERAGE");
  });

  it("prépare le rapport depuis la clôture", async () => {
    const projection = baseProjection({ phase: "REPORT", reportState: "NOT_PREPARED" });
    const dispatch = vi.fn(async (_event: UiEventDto) => projection);
    const app = new V2465App(bridgeFor(projection, [], { dispatch }));
    await app.start();

    const prepare = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Préparer le rapport"
    ) as HTMLButtonElement;
    prepare.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith({ type: "stage8PrepareReport" });
  });

  it("valide le candidat avec SECRET_UI", async () => {
    const handle: SecretHandleDto = { slot: 0, generation: 1, kind: 1, roleTag: 1 };
    const promptSecret = vi.fn(async () => handle);
    const projection = baseProjection({
      phase: "REPORT",
      reportState: "AWAITING_DIRECTOR_VALIDATION",
      candidateDigest: "ab".repeat(32)
    });
    const dispatch = vi.fn(async (_event: UiEventDto) => projection);
    const app = new V2465App(bridgeFor(projection, [], { promptSecret, dispatch }));
    await app.start();

    const validate = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Valider le candidat"
    ) as HTMLButtonElement;
    validate.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(promptSecret).toHaveBeenCalledWith(
      "DIRECTOR_CODE",
      "Valider le rapport en tant que dirigeant"
    );
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage8ValidateDirector",
      presentedCandidateDigest: "ab".repeat(32),
      directorSecret: handle
    });
  });

  it("affiche le rapport 9 sections et ouvre U11", async () => {
    const openReportReader = vi.fn(async () => undefined);
    const projection = baseProjection({
      phase: "REPORT",
      reportState: "VALIDATED",
      exportState: "PUBLISHED_VERIFIED",
      reportSections: [{ id: "1", title: "Synthèse", lines: ["ok"] }]
    });
    const app = new V2465App(
      bridgeFor(projection, [], { openReportReader } as Partial<CockpitBridge>)
    );
    await app.start();

    const see = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Voir le rapport"
    ) as HTMLButtonElement;
    see.click();
    expect(document.querySelector("[data-screen='rapport']")).not.toBeNull();
    expect(document.body.textContent).toContain("Synthèse");
    expect(document.body.textContent).toContain("U11");

    const open = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Ouvrir le rapport interne (U11)"
    ) as HTMLButtonElement;
    open.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(openReportReader).toHaveBeenCalled();
  });

  it("ferme le secret d'export", async () => {
    const projection = baseProjection({
      phase: "REPORT",
      step8State: "SECRET_REMITTANCE_PENDING"
    });
    const dispatch = vi.fn(async (_event: UiEventDto) => projection);
    const app = new V2465App(bridgeFor(projection, [], { dispatch }));
    await app.start();

    const close = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Fermer et détruire le secret"
    ) as HTMLButtonElement;
    close.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith({ type: "stage8CloseExportSecret" });
  });

  it("affiche le suivi depuis le rapport", async () => {
    const projection = baseProjection({
      phase: "CLOSED",
      closureRecordPresent: true,
      license: license("ACTIVE")
    });
    const app = new V2465App(bridgeFor(projection));
    await app.start();

    expect(document.querySelector("[data-screen='rapport']")).not.toBeNull();
    const suivi = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Voir le suivi"
    ) as HTMLButtonElement;
    suivi.click();

    expect(document.querySelector("[data-screen='suivi']")).not.toBeNull();
    expect(document.body.textContent).toContain("Prochain audit");
    expect(document.body.textContent).toContain("Licence active");
  });

  it("planifie le prochain audit dans le registre", async () => {
    const setNextAuditDue = vi.fn(async () => undefined);
    const projection = baseProjection({
      phase: "CLOSED",
      closureRecordPresent: true,
      license: license("ACTIVE")
    });
    const app = new V2465App(
      bridgeFor(projection, [closedMission()], {
        setNextAuditDue
      } as Partial<CockpitBridge>)
    );
    await app.start();
    const suivi = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Voir le suivi"
    ) as HTMLButtonElement;
    suivi.click();

    const path = document.querySelector(
      "input[aria-label='Chemin de la Clé A']"
    ) as HTMLInputElement;
    path.value = "/tmp/aak-a";
    path.dispatchEvent(new Event("input", { bubbles: true }));
    const list = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Lister"
    ) as HTMLButtonElement;
    list.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    const date = document.querySelector(
      "input[aria-label='Date du prochain audit']"
    ) as HTMLInputElement;
    date.value = "2026-12-31";
    const plan = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Planifier"
    ) as HTMLButtonElement;
    plan.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(setNextAuditDue).toHaveBeenCalledWith(
      "/tmp/aak-a",
      closedMission().auditId,
      Math.floor(Date.parse("2026-12-31T00:00:00Z") / 1000)
    );
  });

  it("crée un nouvel audit lié à l'audit précédent", async () => {
    const closed = closedMission();
    const createMission = vi.fn(async (_config: MissionConfigDto) =>
      baseProjection({ phase: "ACTIVATION" })
    );
    const projection = baseProjection({
      phase: "CLOSED",
      closureRecordPresent: true,
      license: license("ACTIVE")
    });
    const app = new V2465App(
      bridgeFor(projection, [closed], { createMission } as Partial<CockpitBridge>)
    );
    await app.start();
    const suivi = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Voir le suivi"
    ) as HTMLButtonElement;
    suivi.click();

    const path = document.querySelector(
      "input[aria-label='Chemin de la Clé A']"
    ) as HTMLInputElement;
    path.value = "/tmp/aak-a";
    path.dispatchEvent(new Event("input", { bubbles: true }));
    const list = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Lister"
    ) as HTMLButtonElement;
    list.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    const newAudit = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Préparer un nouvel audit"
    ) as HTMLButtonElement;
    newAudit.click();
    expect(document.querySelector("[data-screen='nouvelAudit']")).not.toBeNull();

    const keyB = document.querySelector("input[aria-label='Clé B']") as HTMLInputElement;
    keyB.value = "/tmp/aak-b";
    const keyAId = document.querySelector("input[aria-label='Key A ID']") as HTMLInputElement;
    keyAId.value = "a1".repeat(16);
    const envelope = document.querySelector(
      "input[aria-label='Envelope ID']"
    ) as HTMLInputElement;
    envelope.value = "ENV-NOUVEAU";
    const create = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Créer le nouvel audit"
    ) as HTMLButtonElement;
    create.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(createMission).toHaveBeenCalledWith(
      expect.objectContaining({
        keyADir: "/tmp/aak-a",
        keyBDir: "/tmp/aak-b",
        envelopeId: "ENV-NOUVEAU",
        previousAuditId: closed.auditId
      })
    );
  });

  it("affiche le rescan et enregistre la revue d'exclusion", async () => {
    const projection = baseProjection({
      phase: "NETWORK",
      stage5D03Done: true,
      networkPlanApproved: true,
      networkPairsDone: 5,
      networkPairsTotal: 10,
      rescan: {
        available: true,
        changes: [{ kind: "nouveau", name: "PC-1", detail: "Absent de l'audit précédent" }],
        exclusions: [
          {
            deviceId: 7,
            name: "PC-OLD",
            reason: "Hors périmètre",
            matched: true,
            review: null
          }
        ]
      }
    });
    const dispatch = vi.fn(async (_event: UiEventDto) => projection);
    const app = new V2465App(bridgeFor(projection, [], { dispatch }));
    await app.start();

    const carte = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Voir la carte"
    ) as HTMLButtonElement;
    carte.click();
    expect(document.body.textContent).toContain("Rescan");
    expect(document.body.textContent).toContain("PC-OLD");

    const lift = [...document.querySelectorAll("button")].find(
      (button) => button.textContent === "Lever"
    ) as HTMLButtonElement;
    lift.click();
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(dispatch).toHaveBeenCalledWith({
      type: "stage6ReviewExclusion",
      deviceId: 7,
      review: "lift"
    });
  });

  it("traduit les écrans en anglais", async () => {
    setLanguage("en");
    const projection = baseProjection({
      phase: "ACTIVATION",
      orderRecap: {
        orderId: "CMD-1",
        company: "Exemple SAS",
        director: "Camille Martin",
        contractReference: "CMD-2026-001",
        documents: 3,
        product: "CLE-V1",
        licenseDays: 365
      }
    });
    const app = new V2465App(bridgeFor(projection));
    await app.start();

    expect(document.body.textContent).toContain("Your order");
    expect(document.body.textContent).toContain("Host coverage");
  });

  it("place le focus sur le titre et expose un lien d'évitement", async () => {
    const projection = baseProjection({ phase: "ACTIVATION" });
    const app = new V2465App(bridgeFor(projection));
    await app.start();

    expect(document.activeElement?.id).toBe("screenTitle");
    expect(document.querySelector("a.skip-link")?.getAttribute("href")).toBe("#screenTitle");
  });

  it("conserve le focus et la saisie lors d'un changement de langue", async () => {
    const app = new V2465App(bridgeFor(null));
    await app.start();
    const input = document.querySelector<HTMLInputElement>(
      'input[placeholder="/Volumes/CLE-A"]'
    );
    expect(input).not.toBeNull();
    input!.value = "abc";
    input!.dispatchEvent(new Event("input", { bubbles: true }));
    input!.focus();
    input!.setSelectionRange(1, 2);

    const english = [...document.querySelectorAll("button")].find(
      (candidate) => candidate.textContent?.trim() === "EN"
    );
    expect(english).toBeDefined();
    english!.click();

    const rerendered = document.querySelector<HTMLInputElement>(
      'input[placeholder="/Volumes/CLE-A"]'
    );
    expect(document.activeElement).toBe(rerendered);
    expect(rerendered?.value).toBe("abc");
    expect(rerendered?.selectionStart).toBe(1);
  });
});
