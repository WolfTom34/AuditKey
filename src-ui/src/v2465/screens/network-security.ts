/** Écran `securite` : couverture, constats réseau et sonde R20. */

import { button, card, field, notice, table, tiles } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";

export function securityContent(ctx: ScreenContext): readonly HTMLElement[] {
  const projection = ctx.projection;
  const networkFindings = projection.findings.filter(
    (finding) => finding.family === "NETWORK" || finding.controlCode >= 201
  );
  const findings =
    networkFindings.length > 0
      ? table(
          ["Règle", "Module", "Contrôle", "Priorité", "Couvert", "Défavorable"],
          networkFindings.map((finding) => [
            String(finding.ruleId),
            "Réseau",
            `R${String(finding.controlCode - 200).padStart(2, "0")}`,
            finding.priorityCode > 0 ? `P${finding.priorityCode}` : "—",
            finding.covered ? "Oui" : "Non",
            finding.unfavorable ? "Oui" : "Non"
          ])
        )
      : notice("info", "Aucun constat réseau pour l'instant.");
  const address = h("input", {
    attrs: {
      type: "text",
      placeholder: "192.168.1.10",
      "aria-label": "Adresse pour R20",
      autocomplete: "off",
      spellcheck: "false"
    }
  });
  const pendingApprovals = projection.r20Approvals.filter(
    (approval) => approval.consumedAtUtcS == null
  );
  const consumedApprovals = projection.r20Approvals.filter(
    (approval) => approval.consumedAtUtcS != null
  );
  const r20Card = card(
    "R20 · sonde active séparée",
    h(
      "div",
      { class: "stack" },
      notice(
        "warn",
        "R20 est une sonde active distincte du plan de découverte. Elle exige une approbation explicite par adresse, à usage unique."
      ),
      projection.networkMode !== "REAL"
        ? notice(
            "info",
            "R20 exige le mode réseau réel ; la sonde est désactivée en mode simulé."
          )
        : null,
      field("Adresse cible", address),
      h(
        "div",
        { class: "row" },
        button(
          "Demander l’accord R20",
          () => {
            if (address.value.trim()) {
              void ctx.dispatch({
                type: "stage6ApproveR20Probe",
                address: address.value.trim()
              });
            } else {
              ctx.setError("Adresse cible requise pour demander l’accord R20.");
            }
          },
          {
            variant: "primary",
            disabled: projection.networkMode !== "REAL"
          }
        )
      ),
      pendingApprovals.length > 0
        ? table(
            ["Accord", "Cible", "État", "Action"],
            pendingApprovals.map((approval) => [
              `#${approval.approvalId}`,
              approval.targetIpv4,
              "En attente",
              button(
                "Sonder R20",
                () =>
                  void ctx.dispatch({
                    type: "stage6ExecuteR20Probe",
                    approvalId: approval.approvalId
                  }),
                {
                  variant: "primary",
                  disabled: projection.networkMode !== "REAL"
                }
              )
            ])
          )
        : notice("info", "Aucun accord R20 en attente."),
      consumedApprovals.length > 0
        ? notice(
            "info",
            `Dernier accord R20 consommé : #${consumedApprovals[consumedApprovals.length - 1]?.approvalId ?? "—"}. Un nouvel accord est requis pour une nouvelle sonde.`
          )
        : null
    )
  );
  return [
    card(
      "Couverture",
      tiles([
        {
          value: `${projection.hostCoverage.numerator}/${projection.hostCoverage.denominator}`,
          label: "Couples hôte couverts"
        },
        {
          value: projection.hostCoverage.thresholdMet ? "Atteint" : "Non atteint",
          label: "Seuil 70 %"
        },
        {
          value: String(projection.hostCoverage.provenUnfavorableCount),
          label: "Défavorables prouvés"
        }
      ])
    ),
    card("Constats réseau", findings),
    r20Card,
    projection.hostOnlyPath
      ? notice(
          "warn",
          "Voie poste seul : la couverture réseau est déclarée incomplète et ne compense jamais la couverture hôte."
        )
      : null
  ].filter((value): value is HTMLElement => value !== null);
}
