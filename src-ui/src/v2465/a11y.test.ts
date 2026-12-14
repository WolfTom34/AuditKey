// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { baseProjection } from "../test-support/fixtures";
import type { MissionConfigDto, MissionSummaryDto, SecretHandleDto, UiEventDto, UiProjectionDto } from "../types";
import { toView } from "./adapter";
import { shell, type ScreenId } from "./shell";
import { auditorContent, loginContent } from "./screens/auditor";
import type { ScreenContext } from "./screens/context";
import { expiredContent } from "./screens/expired";
import { nouvelAuditContent, suiviContent } from "./screens/followup";
import { posteContent, postesContent, remediationContent } from "./screens/hosts";
import { missionsContent } from "./screens/missions";
import {
  cartContent,
  declarationContent,
  scanContent,
  securityContent
} from "./screens/network";
import { activationContent, companyContent, orderContent } from "./screens/order";
import { clotureContent, rapportContent } from "./screens/report";

const ALL_SCREENS: readonly ScreenId[] = [
  "commande",
  "activation",
  "entreprise",
  "auditeur",
  "login",
  "declaration",
  "scan",
  "carte",
  "securite",
  "postes",
  "poste",
  "remediation",
  "cloture",
  "rapport",
  "suivi",
  "nouvelAudit",
  "missions",
  "expired"
];

function contextFor(projection: UiProjectionDto, screen: ScreenId): ScreenContext {
  const openForm = {
    auditId: "",
    assetId: "",
    keyAId: "",
    keyBDir: "",
    envelopeId: "",
    environment: "TEST" as const,
    targetOs: "MACOS" as const,
    networkMode: "SIMULATED" as const
  };
  const noop = (): void => {};
  return {
    projection,
    view: toView(projection, screen),
    language: "fr",
    envelope: "",
    designation: "SELF",
    handover: "DECLARED_DELIVERED",
    selectedHostSlot: null,
    exportAxes: null,
    exportDelivery: null,
    missions: [],
    missionError: null,
    keyADir: "",
    openForm,
    setKeyADir: noop,
    setOpenForm: <K extends keyof typeof openForm>(_key: K, _value: (typeof openForm)[K]) => {},
    selectMission: (_mission: MissionSummaryDto) => {},
    loadMissions: async () => {},
    openSelectedMission: async () => {},
    setNextAuditDue: async (_id: string, _due: number) => {},
    createNewAudit: async (_config: MissionConfigDto) => {},
    restoreVolumeRecovery: async (_id: string, _confirm: boolean) => {},
    rotateVolumePassphrase: async (_id: string) => {},
    archiveMission: async (_id: string) => {},
    purgeMission: async (_id: string) => {},
    render: noop,
    setEnvelope: noop,
    setDesignation: noop,
    setHandover: noop,
    selectHost: (_slot: number) => {},
    setError: (_message: string | null) => {},
    navigate: (_screen: ScreenId) => {},
    dispatch: async (_event: UiEventDto) => {},
    promptSecret: async () => null as SecretHandleDto | null,
    activate: async () => {},
    unlockOrder: async () => {},
    createDirectorCode: async () => {},
    auditorEntry: async () => {},
    renewAuditorCode: async () => {},
    openHandover: async () => {},
    importTargets: async (_file: File) => {},
    validateCandidate: async () => {},
    revealExportSecret: async () => {},
    openInternalReport: async () => {},
    verifyExportAxes: async () => {},
    deliverExportPackage: async () => {},
    backupWithPassphrase: async () => {}
  };
}

function contentFor(screen: ScreenId, ctx: ScreenContext): readonly Node[] {
  switch (screen) {
    case "commande":
      return orderContent(ctx);
    case "activation":
      return activationContent(ctx);
    case "entreprise":
      return companyContent(ctx);
    case "auditeur":
      return auditorContent(ctx);
    case "login":
      return loginContent(ctx);
    case "declaration":
      return declarationContent(ctx);
    case "scan":
      return scanContent(ctx);
    case "carte":
      return cartContent(ctx);
    case "securite":
      return securityContent(ctx);
    case "postes":
      return postesContent(ctx);
    case "poste":
      return posteContent(ctx);
    case "remediation":
      return remediationContent(ctx);
    case "cloture":
      return clotureContent(ctx);
    case "rapport":
      return rapportContent(ctx);
    case "suivi":
      return suiviContent(ctx);
    case "nouvelAudit":
      return nouvelAuditContent(ctx);
    case "missions":
      return missionsContent(ctx);
    case "expired":
      return expiredContent(ctx);
  }
}

function assertA11y(root: HTMLElement, screen: string): void {
  const errors: string[] = [];
  const controls = [...root.querySelectorAll<HTMLElement>("input,select,textarea")];
  for (const control of controls) {
    const id = control.getAttribute("id");
    const labelled =
      control.closest("label") !== null ||
      Boolean(control.getAttribute("aria-label")) ||
      Boolean(control.getAttribute("aria-labelledby")) ||
      (id !== null &&
        [...root.querySelectorAll("label")].some((label) => label.htmlFor === id));
    if (!labelled) errors.push(`${screen}: unlabeled ${control.tagName.toLowerCase()}`);
  }
  for (const button of root.querySelectorAll("button")) {
    const name = button.getAttribute("aria-label")?.trim() ?? button.textContent?.trim() ?? "";
    if (!name) errors.push(`${screen}: button without name`);
  }
  for (const anchor of root.querySelectorAll("a[href]")) {
    const name = anchor.getAttribute("aria-label")?.trim() ?? anchor.textContent?.trim() ?? "";
    if (!name) errors.push(`${screen}: link without name`);
  }
  for (const table of root.querySelectorAll("table")) {
    if (!table.querySelector("caption")) errors.push(`${screen}: table without caption`);
  }
  const h1 = root.querySelectorAll("h1");
  if (h1.length !== 1) errors.push(`${screen}: expected exactly one h1, got ${h1.length}`);
  const headings = [...root.querySelectorAll<HTMLElement>("h1,h2,h3,h4,h5,h6")];
  let previous = 0;
  for (const heading of headings) {
    const level = Number(heading.tagName[1]);
    if (previous > 0 && level > previous + 1) {
      errors.push(`${screen}: heading jump h${previous} -> h${level}`);
    }
    previous = level;
  }
  const ids = [...root.querySelectorAll<HTMLElement>("[id]")].map((element) => element.id);
  for (const id of new Set(ids)) {
    if (ids.filter((candidate) => candidate === id).length > 1) {
      errors.push(`${screen}: duplicate id ${id}`);
    }
  }
  for (const hidden of root.querySelectorAll<HTMLElement>('[aria-hidden="true"]')) {
    if (hidden.querySelector("button,a[href],input,select,textarea,[tabindex]:not([tabindex='-1'])") !== null) {
      errors.push(`${screen}: aria-hidden contains a focusable element`);
    }
  }
  expect(errors).toEqual([]);
}

beforeEach(() => {
  document.body.innerHTML = "";
});

describe("a11y DOM invariants", () => {
  it("couvre les 16 écrans métier et les deux écrans shell", () => {
    for (const screen of ALL_SCREENS) {
      const projection = baseProjection();
      const ctx = contextFor(projection, screen);
      const root = shell({
        screen,
        language: "fr",
        theme: "light",
        allowRailNavigation: true,
        children: contentFor(screen, ctx)
      });
      document.body.append(root);
      assertA11y(root, screen);
    }
  });
});
