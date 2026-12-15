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
    card(
      "R20 · sonde active séparée",
      h(
        "div",
        { class: "stack" },
        notice(
          "warn",
          "R20 est une sonde active distincte du plan de découverte. Elle exige une approbation explicite par adresse."
        ),
        field("Adresse cible", address),
        h(
          "div",
          { class: "row" },
          button(
            "Sonder R20",
            () => {
              if (address.value.trim()) {
                void ctx.dispatch({
                  type: "stage6ApproveR20Probe",
                  address: address.value.trim()
                });
              }
            },
            { variant: "primary" }
          )
        )
      )
    ),
    projection.hostOnlyPath
      ? notice(
          "warn",
          "Voie poste seul : la couverture réseau est déclarée incomplète et ne compense jamais la couverture hôte."
        )
      : null
  ].filter((value): value is HTMLElement => value !== null);
}
