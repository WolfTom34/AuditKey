/** Navigation V24.6.5 : écrans réellement implémentés et écran d'entrée par phase. */

import type { UiProjectionDto } from "../../types";
import type { ScreenId } from "../shell";

export const IMPLEMENTED_SCREENS: readonly ScreenId[] = [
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

export function defaultScreen(projection: UiProjectionDto): ScreenId {
  const state = projection.license?.status;
  if (state === "EXPIRED" || state === "TIME_UNAVAILABLE") return "expired";
  switch (projection.phase) {
    case "ACTIVATION":
      return "commande";
    case "PRESENTATION":
      return "entreprise";
    case "DECLARATIONS":
      return projection.stage5D07Done ? "login" : "auditeur";
    case "NETWORK":
      return projection.stage5D03Done ? "scan" : "declaration";
    case "HOSTS":
      return "postes";
    case "REPORT":
      return "cloture";
    case "CLOSED":
      return "rapport";
    default:
      return "commande";
  }
}
