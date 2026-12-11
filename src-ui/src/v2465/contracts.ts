/**
 * Contrats de l'adaptateur V24.6.5.
 *
 * Le view model ne remplace pas la projection Rust : il en expose uniquement les champs
 * disponibles et marque explicitement les champs absents dans `unavailable`. Aucun risque,
 * score, verdict ou droit n'est calculé ici.
 */

import type {
  ActionDto,
  FindingDto,
  HostSessionViewDto,
  ParcDeviceViewDto,
  ParcRoomViewDto,
  ReportSectionViewDto,
  UiEventDto
} from "../types";
import type { LicenseState } from "./license";
import type { ScreenId } from "./shell";

/** Champ absent de la projection, nommé explicitement. */
export type UnavailableField = string;

export interface CompanyView {
  readonly name: string;
  readonly director: string;
  readonly contractReference: string;
  readonly product: string;
  readonly licenseDays: number;
  readonly siret: string | null;
  readonly sector: string | null;
  readonly activity: string | null;
  readonly perceivedRisk: string | null;
  readonly perceivedRiskNote: string | null;
  readonly directorFirstName: string | null;
  readonly directorLastName: string | null;
  readonly directorRole: string | null;
  readonly directorRoleOther: string | null;
  readonly directorEmail: string | null;
  readonly directorPhone: string | null;
  readonly employees: number | null;
  readonly sites: readonly { readonly name: string; readonly city: string }[];
  readonly estimatedWorkstations: number | null;
  readonly management: string | null;
  readonly orderReference: string | null;
  readonly contractSignedAt: string | null;
  readonly termsVersion: string | null;
  readonly termsAcceptedAt: string | null;
}

export interface AuditorView {
  readonly loggedIn: boolean;
  readonly directorCodeCreated: boolean;
  readonly codeIssued: boolean;
  readonly codeHandedOver: boolean;
  /** Le nom n'est pas encore exposé par la projection. */
  readonly name: string | null;
}

export interface CoverageView {
  readonly numerator: number;
  readonly denominator: number;
  readonly thresholdMet: boolean;
  readonly scopeIntegrityValid: boolean;
  readonly provenUnfavorableCount: number;
}

export interface FindingView {
  readonly ruleId: number;
  readonly module: number | null;
  readonly controlCode: number;
  readonly priorityCode: number;
  readonly covered: boolean;
  readonly unfavorable: boolean;
}

export interface ActionView {
  readonly actionId: number;
  readonly kind: string;
  readonly mode: string;
  readonly status: string;
  readonly confirmed: boolean;
  readonly justification: string | null;
}

export interface ParcRoomView {
  readonly id: number;
  readonly name: string;
  readonly order: number;
}

export interface ParcDeviceView {
  readonly id: number;
  readonly roomId: number;
  readonly label: string;
  readonly ipv4: string | null;
  readonly mac: string | null;
  readonly source: string;
  readonly state: string;
  readonly exclusionReason: string | null;
}

export interface HostView {
  readonly slot: number;
  readonly assetId: string;
  readonly displayName: string;
  readonly state: string;
  readonly status: string;
  readonly identityVerified: boolean;
}

export interface ReportView {
  readonly reportState: string;
  readonly step8State: string;
  readonly exportState: string;
  readonly backupBState: string;
  readonly sections: readonly ReportSectionViewDto[];
}

/** Vue consommée par les écrans V24.6.5. */
export interface CockpitView {
  readonly screen: ScreenId;
  readonly phase: string;
  readonly actor: string;
  readonly simulated: boolean;
  readonly locked: boolean;
  readonly notices: readonly string[];
  readonly company: CompanyView | null;
  readonly auditor: AuditorView;
  /** La licence n'est pas encore dans la projection ; `null` n'est pas `ACTIVE`. */
  readonly license: LicenseState | null;
  /** Le risque D21 n'est pas encore calculé par le moteur. */
  readonly risk: null;
  /** Le score D21 n'est pas encore calculé par le moteur. */
  readonly score: null;
  readonly coverage: CoverageView;
  readonly findings: readonly FindingView[];
  readonly actions: readonly ActionView[];
  readonly parc: {
    readonly rooms: readonly ParcRoomView[];
    readonly devices: readonly ParcDeviceView[];
  };
  readonly hosts: readonly HostView[];
  readonly report: ReportView;
  /** Gates fournies par Rust ; vide tant qu'elles ne sont pas exposées. */
  readonly gates: Readonly<Partial<Record<ScreenId, string>>>;
  readonly unavailable: readonly UnavailableField[];
}

/** Commandes autorisées par l'adaptateur. */
export type CockpitCommand =
  | { readonly type: "activateKey"; readonly envelopeId: string }
  | { readonly type: "issueAuditorCode" }
  | { readonly type: "handOverAuditorCode"; readonly handover: string }
  | { readonly type: "approveNetworkPlan" }
  | { readonly type: "runNetwork" }
  | {
      readonly type: "includeHost";
      readonly assetId: string;
      readonly displayName: string;
      readonly hostname: string;
      readonly hardwareId: string;
    }
  | { readonly type: "reviewModule"; readonly slot: number; readonly module: number }
  | {
      readonly type: "recordDecision";
      readonly slot: number;
      readonly ruleId: number;
      readonly decision: "FIX_NOW" | "LATER" | "DO_NOT_FIX";
      readonly justification?: string;
    }
  | {
      readonly type: "proposeEc";
      readonly remediation: number;
      readonly profile?: string | null;
      readonly sid?: string | null;
      readonly ruleName?: string | null;
    }
  | { readonly type: "approveEc" }
  | { readonly type: "attestPolicyConflict"; readonly sourceRef: string }
  | { readonly type: "executeEc" }
  | { readonly type: "rollbackEc" }
  | { readonly type: "prepareReport" }
  | {
      readonly type: "recordAction";
      readonly findingRuleIds: number[];
      readonly kind: string;
      readonly mode: string;
      readonly justification?: string;
    }
  | { readonly type: "confirmAction"; readonly actionId: number }
  | { readonly type: "refuseAction"; readonly actionId: number; readonly justification: string }
  | { readonly type: "deferAction"; readonly actionId: number; readonly justification: string }
  | { readonly type: "submitCandidate" }
  | { readonly type: "prepareDeliverables" }
  | { readonly type: "publishDeliverables" }
  | { readonly type: "backupAndClose" }
  | { readonly type: "resumeDirector" }
  | { readonly type: "resumeAuditor" }
  | { readonly type: "unlockSession" }
  | { readonly type: "validateDirector"; readonly presentedCandidateDigest: string }
  | { readonly type: "backupAndCloseWithPassphrase" }
  | {
      readonly type: "importCompanyFile";
      readonly fileName: string;
      readonly size: number;
      readonly content: string;
    }
  | { readonly type: "applyAction"; readonly actionId: string }
  | {
      readonly type: "demo";
      readonly action: "completeHosts" | "toggleLate" | "expire" | "cancelExpiry" | "relaunch";
    };

export type AdapterErrorCode = "NOT_IMPLEMENTED" | "SECRET_REQUIRED";

export interface AdapterError {
  readonly code: AdapterErrorCode;
  readonly message: string;
}

export type AdapterResult =
  | { readonly ok: true; readonly event: UiEventDto }
  | { readonly ok: false; readonly error: AdapterError };

export function mapFinding(value: FindingDto): FindingView {
  return {
    ruleId: value.ruleId,
    module: value.module ?? null,
    controlCode: value.controlCode,
    priorityCode: value.priorityCode,
    covered: value.covered,
    unfavorable: value.unfavorable
  };
}

export function mapAction(value: ActionDto): ActionView {
  return {
    actionId: value.actionId,
    kind: value.kind,
    mode: value.mode,
    status: value.status,
    confirmed: value.confirmed,
    justification: value.decisionJustification ?? value.proposalJustification
  };
}

export function mapRoom(value: ParcRoomViewDto): ParcRoomView {
  return { id: value.id, name: value.name, order: value.order };
}

export function mapDevice(value: ParcDeviceViewDto): ParcDeviceView {
  return {
    id: value.id,
    roomId: value.roomId,
    label: value.label,
    ipv4: value.ipv4,
    mac: value.mac,
    source: value.source,
    state: value.state,
    exclusionReason: value.exclusionReason
  };
}

export function mapHost(value: HostSessionViewDto): HostView {
  return {
    slot: value.slot,
    assetId: value.assetId,
    displayName: value.displayName,
    state: value.state,
    status: value.status,
    identityVerified: value.identityVerified === true
  };
}
