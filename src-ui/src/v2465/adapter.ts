/**
 * Adaptateur `CockpitEngineAdapter` — mapping seul.
 *
 * - `UiProjectionDto` → `CockpitView` : aucune valeur favorable inventée, les champs absents
 *   sont nommés dans `unavailable`.
 * - `CockpitCommand` → `UiEventDto` : allowlist stricte. Toute commande non mappée retourne
 *   `NOT_IMPLEMENTED` ; toute commande à secret retourne `SECRET_REQUIRED` et doit passer par
 *   `SECRET_UI`.
 */

import type { UiProjectionDto } from "../types";
import {
  mapAction,
  mapDevice,
  mapFinding,
  mapHost,
  mapRoom,
  type AdapterResult,
  type CockpitCommand,
  type CockpitView
} from "./contracts";
import { isScreenId, type ScreenId } from "./shell";

const BASE_UNAVAILABLE: readonly string[] = ["risk", "score", "auditor.name"];

/** Traduit la projection réelle en vue d'affichage, sans calcul métier. */
export function toView(projection: UiProjectionDto, screen: ScreenId): CockpitView {
  const profile = projection.company;
  const company = profile
    ? {
        name: profile.legalName,
        director: `${profile.directorFirstName} ${profile.directorLastName}`.trim(),
        contractReference: profile.orderReference,
        product: profile.product,
        licenseDays: profile.licenseDays,
        siret: profile.siret,
        sector: profile.sector,
        activity: profile.activity,
        perceivedRisk: profile.perceivedRiskLevel,
        perceivedRiskNote: profile.perceivedRiskNote,
        directorFirstName: profile.directorFirstName,
        directorLastName: profile.directorLastName,
        directorRole: profile.directorRole,
        directorRoleOther: profile.directorRoleOther,
        directorEmail: profile.directorEmail,
        directorPhone: profile.directorPhone,
        employees: profile.employees,
        sites: profile.sites,
        estimatedWorkstations: profile.estimatedWorkstations,
        management: profile.management,
        orderReference: profile.orderReference,
        contractSignedAt: profile.contractSignedAt,
        termsVersion: profile.termsVersion,
        termsAcceptedAt: profile.termsAcceptedAt
      }
    : projection.orderRecap
      ? {
          name: projection.orderRecap.company,
          director: projection.orderRecap.director,
          contractReference: projection.orderRecap.contractReference,
          product: projection.orderRecap.product,
          licenseDays: projection.orderRecap.licenseDays,
          siret: null,
          sector: null,
          activity: null,
          perceivedRisk: null,
          perceivedRiskNote: null,
          directorFirstName: null,
          directorLastName: null,
          directorRole: null,
          directorRoleOther: null,
          directorEmail: null,
          directorPhone: null,
          employees: null,
          sites: [],
          estimatedWorkstations: null,
          management: null,
          orderReference: projection.orderRecap.contractReference,
          contractSignedAt: null,
          termsVersion: null,
          termsAcceptedAt: null
        }
      : null;
  const unavailable = [...BASE_UNAVAILABLE];
  if (!company) unavailable.push("company");
  if (!profile) {
    unavailable.push(
      "company.siret",
      "company.sector",
      "company.activity",
      "company.perceivedRisk"
    );
  }
  if (!projection.license) unavailable.push("license");
  const gates: Partial<Record<ScreenId, string>> = {};
  for (const gate of projection.gates ?? []) {
    if (!isScreenId(gate.screen)) {
      unavailable.push(`gates.${gate.screen}`);
      continue;
    }
    if (!gate.allowed) {
      gates[gate.screen] = gate.reasonText ?? gate.reasonCode ?? "Indisponible";
    }
  }
  return {
    screen,
    phase: projection.phase,
    actor: projection.actor,
    simulated: projection.simulated,
    locked: projection.sessionLocked,
    notices: projection.notices,
    company,
    auditor: {
      loggedIn: projection.auditorSessionActive,
      directorCodeCreated: projection.stage5D04Done,
      codeIssued: projection.stage5D06Issued,
      codeHandedOver: projection.stage5D06HandedOver,
      name: null
    },
    license: projection.license?.status ?? null,
    risk: null,
    score: null,
    coverage: {
      numerator: projection.hostCoverage.numerator,
      denominator: projection.hostCoverage.denominator,
      thresholdMet: projection.hostCoverage.thresholdMet,
      scopeIntegrityValid: projection.hostCoverage.scopeIntegrityValid,
      provenUnfavorableCount: projection.hostCoverage.provenUnfavorableCount
    },
    findings: projection.findings.map(mapFinding),
    actions: projection.actions.map(mapAction),
    parc: {
      rooms: projection.parc.rooms.map(mapRoom),
      devices: projection.parc.devices.map(mapDevice)
    },
    hosts: projection.hostSessions.map(mapHost),
    report: {
      reportState: projection.reportState,
      step8State: projection.step8State,
      exportState: projection.exportState,
      backupBState: projection.backupBState,
      sections: projection.reportSections
    },
    gates,
    unavailable
  };
}

function notImplemented(command: string): AdapterResult {
  return {
    ok: false,
    error: {
      code: "NOT_IMPLEMENTED",
      message: `Commande non mappée : ${command}.`
    }
  };
}

function secretRequired(command: string): AdapterResult {
  return {
    ok: false,
    error: {
      code: "SECRET_REQUIRED",
      message: `La commande ${command} exige SECRET_UI ; aucun secret n'est accepté ici.`
    }
  };
}

/** Traduit une commande UI en événement IPC réel, ou refuse explicitement. */
export function toUiEvent(command: CockpitCommand): AdapterResult {
  switch (command.type) {
    case "activateKey":
      return { ok: true, event: { type: "activate", envelopeId: command.envelopeId } };
    case "issueAuditorCode":
      return { ok: true, event: { type: "stage5D06IssueAuditor" } };
    case "handOverAuditorCode":
      return {
        ok: true,
        event: { type: "stage5D06Handover", handover: command.handover }
      };
    case "approveNetworkPlan":
      return { ok: true, event: { type: "stage6ApproveNetworkPlan" } };
    case "runNetwork":
      return { ok: true, event: { type: "stage6RunNetwork" } };
    case "includeHost":
      return {
        ok: true,
        event: {
          type: "stage7IncludeHost",
          assetId: command.assetId,
          displayName: command.displayName,
          hostname: command.hostname,
          hardwareId: command.hardwareId
        }
      };
    case "reviewModule":
      return {
        ok: true,
        event: { type: "stage7ReviewModule", slot: command.slot, module: command.module }
      };
    case "recordDecision":
      return {
        ok: true,
        event: {
          type: "stage7RecordDecision",
          slot: command.slot,
          ruleId: command.ruleId,
          decision: command.decision,
          justification: command.justification
        }
      };
    case "proposeEc":
      return {
        ok: true,
        event: {
          type: "stage7ProposeEc",
          remediation: command.remediation,
          profile: command.profile,
          sid: command.sid,
          ruleName: command.ruleName
        }
      };
    case "approveEc":
      return { ok: true, event: { type: "stage7ApproveEc" } };
    case "attestPolicyConflict":
      return {
        ok: true,
        event: { type: "stage7AttestNoPolicyConflict", sourceRef: command.sourceRef }
      };
    case "executeEc":
      return { ok: true, event: { type: "stage7ExecuteEc" } };
    case "rollbackEc":
      return { ok: true, event: { type: "stage7RollbackEc" } };
    case "prepareReport":
      return { ok: true, event: { type: "stage8PrepareReport" } };
    case "recordAction":
      return {
        ok: true,
        event: {
          type: "stage8RecordAction",
          findingRuleIds: command.findingRuleIds,
          kind: command.kind,
          mode: command.mode,
          justification: command.justification
        }
      };
    case "confirmAction":
      return {
        ok: true,
        event: { type: "stage8ConfirmAction", actionId: command.actionId }
      };
    case "refuseAction":
      return {
        ok: true,
        event: {
          type: "stage8RefuseAction",
          actionId: command.actionId,
          justification: command.justification
        }
      };
    case "deferAction":
      return {
        ok: true,
        event: {
          type: "stage8DeferAction",
          actionId: command.actionId,
          justification: command.justification
        }
      };
    case "submitCandidate":
      return { ok: true, event: { type: "stage8SubmitCandidate" } };
    case "prepareDeliverables":
      return { ok: true, event: { type: "stage8PrepareDeliverables" } };
    case "publishDeliverables":
      return { ok: true, event: { type: "stage8PublishDeliverables" } };
    case "backupAndClose":
      return { ok: true, event: { type: "stage8BackupAndClose" } };
    case "resumeDirector":
    case "resumeAuditor":
    case "unlockSession":
    case "validateDirector":
    case "backupAndCloseWithPassphrase":
      return secretRequired(command.type);
    case "importCompanyFile":
      return notImplemented(command.type);
    case "applyAction":
      return notImplemented(command.type);
    case "demo":
      return notImplemented(command.type);
  }
}
