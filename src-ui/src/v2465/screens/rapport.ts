/** Écran `rapport` : neuf sections publiques et lecteur U11. */

import { button, card, notice, tiles } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";
import { axesContent, stateChips } from "./report-shared";

export function rapportContent(ctx: ScreenContext): readonly Node[] {
  const p = ctx.projection;
  const coverage = p.hostCoverage;
  const items: Node[] = [
    card(
      "Couverture",
      tiles([
        { value: `${coverage.numerator}/${coverage.denominator}`, label: "Couples couverts" },
        { value: coverage.thresholdMet ? "Atteint" : "Non atteint", label: "Seuil 70 %" },
        { value: String(coverage.provenUnfavorableCount), label: "Défavorables prouvés" }
      ])
    ),
    h("div", { class: "row" }, stateChips(ctx))
  ];
  if (p.reportSections.length === 0) {
    items.push(
      notice(
        "info",
        "Le rapport n'est pas encore préparé. Préparez-le depuis l'écran Clôture."
      )
    );
  } else {
    for (const section of p.reportSections) {
      items.push(
        card(
          section.title,
          h(
            "div",
            { class: "stack" },
            section.lines.map((line) => h("p", { class: "body-text" }, line))
          )
        )
      );
    }
  }
  if (p.exportState === "PUBLISHED_VERIFIED") {
    items.push(
      card(
        "Rapport interne U11",
        h(
          "div",
          { class: "stack" },
          notice(
            "info",
            "L'annexe interne reste dans U11. Elle n'est jamais incluse dans le paquet partageable ni dans un PDF clair."
          ),
          h(
            "div",
            { class: "row" },
            button("Ouvrir le rapport interne (U11)", () => void ctx.openInternalReport(), {
              variant: "primary"
            })
          )
        )
      )
    );
  } else {
    items.push(
      notice(
        "warn",
        "Le lecteur U11 sera disponible après publication vérifiée par relecture."
      )
    );
  }
  items.push(
    notice(
      "info",
      "Aucun PDF clair ni impression navigateur n'est produit en PRODUCTION."
    )
  );
  return [...items, ...axesContent(ctx)];
}
