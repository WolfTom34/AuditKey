/** Barre d'actions de l'écran courant. */

import type { MissionSummaryDto, UiProjectionDto } from "../../types";
import { button } from "../components";
import { h } from "../dom";
import { setV2465 } from "../flag";
import type { ScreenId } from "../shell";

export interface ScreenActionsInput {
  readonly screen: ScreenId;
  readonly projection: UiProjectionDto | null;
  readonly missions: readonly MissionSummaryDto[];
  readonly onNavigate: (screen: ScreenId) => void;
}

export function screenActions(input: ScreenActionsInput): Node {
  const { screen, projection, missions, onNavigate } = input;
  const back = button(
    "Revenir au cockpit classique",
    () => {
      setV2465(false);
      window.location.reload();
    },
    { variant: "ghost" }
  );
  if (screen === "missions") {
    return h(
      "div",
      { class: "row" },
      projection
        ? button("Voir la commande", () => onNavigate("commande"), { variant: "primary" })
        : null,
      back
    );
  }
  if (screen === "expired") {
    return h(
      "div",
      { class: "row" },
      projection &&
        (projection.reportSections.length > 0 ||
          projection.exportState === "PUBLISHED_VERIFIED")
        ? button("Voir le rapport", () => onNavigate("rapport"), {
            variant: "primary"
          })
        : null,
      button("Voir les missions", () => onNavigate("missions")),
      back
    );
  }
  if (screen === "activation") {
    return h(
      "div",
      { class: "row" },
      projection && projection.phase !== "ACTIVATION"
        ? button("Continuer", () => onNavigate("entreprise"), { variant: "primary" })
        : null,
      button("Voir les missions", () => onNavigate("missions")),
      back
    );
  }
  if (screen === "entreprise") {
    return h(
      "div",
      { class: "row" },
      projection &&
      (projection.phase === "DECLARATIONS" ||
        projection.phase === "NETWORK" ||
        projection.phase === "HOSTS" ||
        projection.phase === "REPORT")
        ? button("Désigner l'auditeur", () => onNavigate("auditeur"), {
            variant: "primary"
          })
        : null,
      back
    );
  }
  if (screen === "auditeur") {
    return h(
      "div",
      { class: "row" },
      projection && !projection.stage5D07Done
        ? button("Aller à la connexion", () => onNavigate("login"))
        : null,
      back
    );
  }
  if (screen === "login") {
    return h("div", { class: "row" }, back);
  }
  if (screen === "commande") {
    return h(
      "div",
      { class: "row" },
      projection && projection.phase === "ACTIVATION"
        ? button("Passer à l'activation", () => onNavigate("activation"), {
            variant: "primary"
          })
        : null,
      button("Voir les missions", () => onNavigate("missions")),
      back
    );
  }
  if (screen === "declaration") {
    return h(
      "div",
      { class: "row" },
      projection?.stage5D03Done
        ? button("Passer au scan", () => onNavigate("scan"), { variant: "primary" })
        : null,
      button("Voir la carte", () => onNavigate("carte")),
      back
    );
  }
  if (screen === "scan") {
    return h(
      "div",
      { class: "row" },
      projection && projection.networkPairsDone > 0
        ? button("Voir la carte", () => onNavigate("carte"), { variant: "primary" })
        : null,
      projection && projection.networkPassState === "COMPLETED"
        ? button("Voir la sécurité", () => onNavigate("securite"))
        : null,
      back
    );
  }
  if (screen === "carte") {
    return h(
      "div",
      { class: "row" },
      button("Passer à la sécurité", () => onNavigate("securite"), {
        variant: "primary"
      }),
      back
    );
  }
  if (screen === "securite") {
    return h(
      "div",
      { class: "row" },
      button("Voir la carte", () => onNavigate("carte"), { variant: "primary" }),
      back
    );
  }
  if (screen === "postes") {
    return h(
      "div",
      { class: "row" },
      button("Voir la remédiation", () => onNavigate("remediation"), {
        variant: "primary"
      }),
      button("Voir la sécurité", () => onNavigate("securite")),
      back
    );
  }
  if (screen === "poste") {
    return h(
      "div",
      { class: "row" },
      button("Retour aux postes", () => onNavigate("postes"), { variant: "primary" }),
      button("Voir la remédiation", () => onNavigate("remediation")),
      back
    );
  }
  if (screen === "remediation") {
    return h(
      "div",
      { class: "row" },
      button("Retour aux postes", () => onNavigate("postes"), { variant: "primary" }),
      back
    );
  }
  if (screen === "cloture") {
    return h(
      "div",
      { class: "row" },
      projection &&
        (projection.reportSections.length > 0 ||
          projection.reportState === "VALIDATED" ||
          projection.exportState === "PUBLISHED_VERIFIED")
        ? button("Voir le rapport", () => onNavigate("rapport"), { variant: "primary" })
        : null,
      back
    );
  }
  if (screen === "rapport") {
    return h(
      "div",
      { class: "row" },
      projection && !projection.closureRecordPresent
        ? button("Retour à la clôture", () => onNavigate("cloture"), {
            variant: "primary"
          })
        : null,
      projection?.closureRecordPresent
        ? button("Voir le suivi", () => onNavigate("suivi"), { variant: "primary" })
        : null,
      back
    );
  }
  if (screen === "suivi") {
    const closed = missions.some(
      (mission) => mission.closedAtUtcS !== null && mission.state !== "PURGED"
    );
    return h(
      "div",
      { class: "row" },
      projection?.license?.status === "ACTIVE" && closed
        ? button("Préparer un nouvel audit", () => onNavigate("nouvelAudit"), {
            variant: "primary"
          })
        : null,
      back
    );
  }
  if (screen === "nouvelAudit") {
    return h(
      "div",
      { class: "row" },
      button("Retour au suivi", () => onNavigate("suivi"), { variant: "primary" }),
      back
    );
  }
  return h(
    "div",
    { class: "row" },
    button("Voir les missions", () => onNavigate("missions"), { variant: "primary" }),
    back
  );
}
