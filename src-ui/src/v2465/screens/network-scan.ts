/** Écran `scan` : plan de découverte, cibles observées et progression. */

import { button, card, chip, notice, table } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";

export function scanContent(ctx: ScreenContext): readonly Node[] {
  const projection = ctx.projection;
  const items: Node[] = [];
  items.push(
    card(
      "Plan de découverte",
      h(
        "div",
        { class: "stack" },
        h(
          "div",
          { class: "row" },
          chip(
            projection.networkPlanApproved ? "Plan approuvé" : "Plan non approuvé",
            projection.networkPlanApproved ? "ok" : "warn"
          ),
          chip(`${projection.networkTargets} cibles`, "muted"),
          chip(`${projection.networkAssets} actifs`, "muted")
        ),
        !projection.networkPlanApproved
          ? notice(
              "warn",
              "Aucun paquet actif avant l'approbation explicite du plan de découverte."
            )
          : null,
        h(
          "div",
          { class: "row" },
          button(
            "Approuver le plan",
            () => void ctx.dispatch({ type: "stage6ApproveNetworkPlan" }),
            { variant: "primary", disabled: projection.networkPlanApproved }
          ),
          button("Observer les voisins", () => void ctx.dispatch({ type: "stage6ObserveTargets" }))
        )
      )
    )
  );

  const confirmations: { address: string; input: HTMLInputElement }[] = [];
  const observations =
    projection.targetObservations.length > 0
      ? table(
          ["IPv4", "MAC", "Statut", "Confirmer"],
          projection.targetObservations.map((row) => {
            const confirmable = row.status === "TO_IDENTIFY" || row.status === "TO_QUALIFY";
            const input = confirmable
              ? h("input", {
                  attrs: { type: "checkbox", "aria-label": `Confirmer ${row.ipv4}` }
                })
              : "—";
            if (confirmable) {
              confirmations.push({ address: row.ipv4, input: input as HTMLInputElement });
            }
            return [row.ipv4, row.mac ?? "—", row.status, input];
          })
        )
      : notice("info", "Aucune observation pour l'instant.");
  items.push(
    card(
      "Cibles observées",
      h(
        "div",
        { class: "stack" },
        observations,
        h(
          "div",
          { class: "row" },
          button(
            "Confirmer les cibles cochées",
            () => {
              const addresses = confirmations
                .filter((entry) => entry.input.checked)
                .map((entry) => entry.address);
              if (addresses.length > 0) {
                void ctx.dispatch({ type: "stage6ConfirmTargets", addresses });
              }
            },
            { variant: "primary" }
          )
        )
      )
    )
  );

  const total = Math.max(1, projection.networkPairsTotal);
  const done = Math.min(projection.networkPairsDone, total);
  items.push(
    card(
      "Scan réseau",
      h(
        "div",
        { class: "stack" },
        h(
          "div",
          { class: "row" },
          chip(projection.networkPassState, projection.networkPassState === "RUNNING" ? "info" : "muted"),
          chip(`${done}/${projection.networkPairsTotal} couples`, "muted")
        ),
        h("div", { class: "bar" }, h("span", { style: `width:${(done / total) * 100}%` })),
        h(
          "div",
          { class: "row" },
          button(
            projection.networkPassState === "PAUSED_AWAITING_DECISION"
              ? "Continuer le scan"
              : "Lancer le scan",
            () => void ctx.dispatch({ type: "stage6RunNetwork" }),
            { variant: "primary", disabled: !projection.networkPlanApproved }
          ),
          projection.networkMode === "REAL" && projection.networkPairsDone > 0
            ? button("Clôturer avec couverture partielle", () =>
                void ctx.dispatch({ type: "stage6CloseNetworkPartial" })
              )
            : null
        ),
        !projection.networkPlanApproved || projection.networkAssets === 0
          ? h(
              "div",
              { class: "row" },
              button(
                "Poursuivre en poste seul (réserve)",
                () => void ctx.dispatch({ type: "stage6DeclareHostOnly", reasonCode: 1 }),
                { variant: "ghost" }
              )
            )
          : null
      )
    )
  );
  return items;
}
