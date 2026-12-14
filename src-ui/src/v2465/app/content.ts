/** Sélection du contenu d'écran. Aucun écran ne calcule de verdict ni d'autorisation. */

import type { MissionsContext, ScreenContext } from "../screens/context";
import { auditorContent, loginContent } from "../screens/auditor";
import { expiredContent } from "../screens/expired";
import { nouvelAuditContent, suiviContent } from "../screens/followup";
import { posteContent, postesContent, remediationContent } from "../screens/hosts";
import { missionsContent } from "../screens/missions";
import {
  cartContent,
  declarationContent,
  scanContent,
  securityContent
} from "../screens/network";
import { activationContent, companyContent, orderContent } from "../screens/order";
import { clotureContent, rapportContent } from "../screens/report";
import type { ScreenId } from "../shell";

export function screenContent(
  screen: ScreenId,
  ctx: ScreenContext,
  missionsCtx: MissionsContext
): readonly Node[] {
  switch (screen) {
    case "missions":
      return missionsContent(missionsCtx);
    case "expired":
      return expiredContent(ctx);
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
    default:
      return orderContent(ctx);
  }
}
