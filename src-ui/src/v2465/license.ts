/**
 * Miroir TypeScript de la licence et des gates d'écran.
 *
 * L'état, les bornes et les gates sont calculés par Rust. Ce module ne fait que typer le DTO,
 * mapper les libellés et les tons d'affichage. Il ne calcule ni état, ni droit, ni échéance.
 */

export type LicenseState = "ABSENT" | "ACTIVE" | "GRACE" | "EXPIRED" | "TIME_UNAVAILABLE";

/** Enregistrement de licence tel que sérialisé par Rust. */
export interface LicenseRecordDto {
  schema: "AAK-LICENSE-V1";
  licenseId: string;
  startedAtUtcS: number;
  expiresAtUtcS: number;
  graceExpiresAtUtcS: number;
  timeSource: "LOCAL_ANCHORED";
  anchorCounter: number;
  status: LicenseState;
  firstAuditId: string;
  lastVerifiedAtUtcS: number;
  protection?: "UNPROTECTED" | "K_MAC";
}

/** Gate d'écran calculée par Rust. */
export interface ScreenGateDto {
  screen: string;
  allowed: boolean;
  reasonCode: string | null;
  reasonText: string | null;
}

/** Libellés d'affichage, jamais utilisés pour décider. */
export const LICENSE_LABELS: Readonly<Record<LicenseState, { readonly fr: string; readonly en: string }>> = {
  ABSENT: { fr: "Licence inconnue", en: "Licence unknown" },
  ACTIVE: { fr: "Licence active", en: "Licence active" },
  GRACE: { fr: "Grâce de 15 jours", en: "15-day grace" },
  EXPIRED: { fr: "Licence expirée", en: "Licence expired" },
  TIME_UNAVAILABLE: { fr: "Temps non qualifié", en: "Time unavailable" }
};

export type LicenseTone = "ok" | "warn" | "risk" | "muted";

/** Ton visuel associé à l'état fourni par Rust. */
export function licenseTone(state: LicenseState): LicenseTone {
  switch (state) {
    case "ACTIVE":
      return "ok";
    case "GRACE":
      return "warn";
    case "EXPIRED":
    case "TIME_UNAVAILABLE":
      return "risk";
    case "ABSENT":
      return "muted";
  }
}

/** Vrai si la gate autorise l'écran ; aucune autre interprétation. */
export function gateAllowed(gate: ScreenGateDto | undefined): boolean {
  return gate?.allowed === true;
}

/** Motif d'affichage d'une gate refusée, jamais un motif inventé. */
export function gateReason(gate: ScreenGateDto): string {
  return gate.reasonText ?? gate.reasonCode ?? "";
}
