/** Écran `poste` : baseline P1, constats par module et décisions. */

import { button, card, chip, kv, notice } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";
import { countBits, HOST_READY, selectedHost } from "./hosts-shared";

const MODULES = [
  "Système et mises à jour",
  "Protections de la machine",
  "Chiffrement et démarrage",
  "Comptes et accès",
  "Exposition locale",
  "Médias et fuites",
  "Logiciels",
  "Sauvegarde"
] as const;

export function posteContent(ctx: ScreenContext): readonly Node[] {
  const host = selectedHost(ctx);
  if (!host) {
    return [notice("info", "Aucun poste inclus. Incluez un poste depuis l'écran Postes.")];
  }
  const findings = ctx.projection.findings.filter(
    (finding) => finding.hostAssetId === host.assetId
  );
  const baselineReady = HOST_READY.has(host.state);
  const items: Node[] = [
    card(
      "Poste actif",
      kv([
        { term: "Nom", value: host.displayName },
        { term: "Asset", value: host.assetId, mono: true },
        { term: "État", value: host.state },
        { term: "Statut", value: host.status },
        { term: "Identité", value: host.identityVerified ? "Confirmée" : "À confirmer" },
        { term: "Modules revus", value: `${countBits(host.reviewMask)}/8` }
      ])
    ),
    card(
      "Baseline P1",
      h(
        "div",
        { class: "stack" },
        h(
          "div",
          { class: "row" },
          chip(host.state, baselineReady ? "ok" : "warn"),
          chip(`${host.recordLen} contrôles`, "muted")
        ),
        notice(
          "info",
          "La baseline initiale doit être close avant toute EC. Elle n'est jamais écrasée par les corrections."
        ),
        h(
          "div",
          { class: "row" },
          button(
            "Lancer la baseline",
            () => void ctx.dispatch({ type: "stage7RunBaseline" }),
            { variant: "primary", disabled: baselineReady }
          ),
          button("Vérifier les mises à jour", () =>
            void ctx.dispatch({ type: "stage7CheckUpdates" })
          )
        )
      )
    )
  ];
  for (let module = 1; module <= 8; module += 1) {
    const moduleFindings = findings.filter((finding) => finding.module === module);
    const reviewed = (host.reviewMask & (1 << (module - 1))) !== 0;
    const rows = moduleFindings.map((finding) => {
      const action = ctx.projection.actions.find(
        (candidate) =>
          candidate.hostAssetId === host.assetId &&
          candidate.findingRuleIds.includes(finding.ruleId)
      );
      const justification = h("input", {
        attrs: {
          type: "text",
          placeholder: "Justification si report/refus…",
          "aria-label": `Justification — règle ${finding.ruleId}`,
          autocomplete: "off"
        }
      });
      const decide = (decision: "FIX_NOW" | "LATER" | "DO_NOT_FIX"): void => {
        const text = justification.value.trim();
        if ((decision === "LATER" || decision === "DO_NOT_FIX") && !text) {
          ctx.setError("Une justification est requise pour reporter ou ne pas corriger.");
          return;
        }
        void ctx.dispatch({
          type: "stage7RecordDecision",
          slot: host.slot,
          ruleId: finding.ruleId,
          decision,
          justification: text || undefined
        });
      };
      return h(
        "div",
        { class: "finding" },
        h(
          "div",
          { class: "row spread" },
          h(
            "strong",
            {},
            `H${String(finding.controlCode).padStart(2, "0")} · règle ${finding.ruleId} · P${finding.priorityCode}`
          ),
          chip(
            finding.unfavorable ? "Défavorable" : "Couvert",
            finding.unfavorable ? "risk" : "ok"
          )
        ),
        action ? h("span", { class: "muted tiny" }, `Action : ${action.status}`) : null,
        justification,
        h(
          "div",
          { class: "row" },
          button("Corriger", () => decide("FIX_NOW"), { small: true, variant: "primary" }),
          button("Plus tard", () => decide("LATER"), { small: true }),
          button("Ne pas corriger", () => decide("DO_NOT_FIX"), { small: true, variant: "danger" })
        )
      );
    });
    items.push(
      card(
        `M0${module} · ${MODULES[module - 1]}`,
        h(
          "div",
          { class: "stack" },
          rows.length > 0 ? rows : notice("info", "Aucun constat pour ce module."),
          h(
            "div",
            { class: "row" },
            button(
              reviewed ? "Module revu" : "Marquer revu",
              () =>
                void ctx.dispatch({
                  type: "stage7ReviewModule",
                  slot: host.slot,
                  module: module - 1
                }),
              { small: true, disabled: reviewed }
            )
          )
        ),
        { actions: chip(reviewed ? "Revu" : "À revoir", reviewed ? "ok" : "warn") }
      )
    );
  }
  return items;
}
