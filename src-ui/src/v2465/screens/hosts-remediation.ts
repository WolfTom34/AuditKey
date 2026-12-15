/** Écran `remediation` : EC qualifiées, proposition, approbation, exécution. */

import { button, card, field, kv, notice, table, tiles } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";
import { HOST_READY, riskLabel, selectedHost } from "./hosts-shared";

export function remediationContent(ctx: ScreenContext): readonly Node[] {
  const projection = ctx.projection;
  const host = selectedHost(ctx);
  const hostReady = host ? HOST_READY.has(host.state) : false;
  const items: Node[] = [];
  if (!host) {
    items.push(notice("info", "Aucun poste inclus. La remédiation exige un poste local."));
  } else if (!hostReady) {
    items.push(
      notice(
        "warn",
        "P1 : la baseline du poste doit être close avant de proposer une EC. Terminez la baseline dans l'écran Poste."
      )
    );
  }
  items.push(
    card(
      "EC qualifiées",
      tiles([
        { value: String(projection.ecVerifiedCount), label: "Vérifiées" },
        { value: String(projection.ecRolledBackCount), label: "Rollbacks" },
        { value: String(projection.ecQualification.actions.length), label: "Actions qualifiées" }
      ])
    )
  );
  items.push(
    projection.ecOutcomes.length > 0
      ? table(
          ["Remédiation", "Statut", "Vérifiée", "Rollback", "Preuve"],
          projection.ecOutcomes.map((outcome) => [
            outcome.remediation,
            outcome.status,
            outcome.verified ? "Oui" : "Non",
            outcome.rolledBack ? "Oui" : "Non",
            outcome.evidenceSha.slice(0, 12)
          ])
        )
      : notice("info", "Aucun historique EC pour cette session.")
  );
  if (!projection.ecProposalPresent) {
    const codes = projection.ecQualification.actions;
    if (codes.length === 0) {
      items.push(
        notice(
          "warn",
          "Aucune EC qualifiée n'est disponible sur ce build ou ce poste. La proposition est désactivée."
        )
      );
    } else {
      const remediation = h(
        "select",
        { class: "inp", attrs: { "aria-label": "Code de remédiation" } },
        codes.map((code) =>
          h("option", { value: String(Number(code.replace("REM", ""))) }, code)
        )
      );
      const profile = h("input", {
        attrs: {
          type: "text",
          placeholder: "Profil (si requis)…",
          autocomplete: "off",
          spellcheck: "false"
        }
      });
      const sid = h("input", {
        attrs: {
          type: "text",
          placeholder: "SID (si requis)…",
          autocomplete: "off",
          spellcheck: "false"
        }
      });
      const ruleName = h("input", {
        attrs: {
          type: "text",
          placeholder: "Nom de règle (si requis)…",
          autocomplete: "off",
          spellcheck: "false"
        }
      });
      items.push(
        card(
          "1 · Proposer",
          h(
            "div",
            { class: "stack" },
            notice(
              "info",
              "La proposition est liée au digest de pré-état et ne s'exécute jamais en un clic."
            ),
            !projection.ecQualification.hostBuildMatches ||
              !projection.ecQualification.helperAvailable
              ? notice(
                  "warn",
                  "La qualification du build ou le helper privilégié n'est pas disponible : l'exécution sera refusée."
                )
              : null,
            field("Remédiation", remediation),
            field("Profil", profile),
            field("SID", sid),
            field("Règle", ruleName),
            h(
              "div",
              { class: "row" },
              button(
                "Proposer l'EC",
                () =>
                  void ctx.dispatch({
                    type: "stage7ProposeEc",
                    remediation: Number(remediation.value),
                    profile: profile.value.trim() || undefined,
                    sid: sid.value.trim() || undefined,
                    ruleName: ruleName.value.trim() || undefined
                  }),
                { variant: "primary", disabled: !hostReady }
              )
            )
          )
        )
      );
    }
  } else {
    items.push(
      card(
        "EC en attente",
        h(
          "div",
          { class: "stack" },
          kv([
            { term: "Risque", value: riskLabel(projection.ecProposalRiskClass ?? null) },
            { term: "Cible", value: String(projection.ecProposalTargetKind ?? "—") },
            { term: "Approuvée", value: projection.ecProposalApproved ? "Oui" : "Non" },
            { term: "Exécutée", value: projection.ecProposalConsumed ? "Oui" : "Non" },
            { term: "Appliquée", value: projection.ecProposalApplied ? "Oui" : "Non" }
          ]),
          projection.ecProposalTarget
            ? h("pre", { class: "cmds" }, JSON.stringify(projection.ecProposalTarget, null, 2))
            : null
        )
      )
    );
    if (!projection.ecProposalApproved) {
      const conflictSource = h("input", {
        attrs: {
          type: "text",
          placeholder: "Source consultée (GPO, MDM, EDR…)",
          autocomplete: "off"
        }
      });
      items.push(
        card(
          "2 · Approuver",
          h(
            "div",
            { class: "stack" },
            notice(
              "warn",
              "L'approbation est à usage unique et liée à la proposition affichée. En production, une EC hors navigateur exige une attestation d'absence de conflit avec les règles de l'entreprise."
            ),
            field("Absence de conflit de politique", conflictSource),
            h(
              "div",
              { class: "row" },
              button(
                "Attester l'absence de conflit",
                () =>
                  void ctx.dispatch({
                    type: "stage7AttestNoPolicyConflict",
                    sourceRef: conflictSource.value.trim()
                  }),
                { variant: "ghost" }
              ),
              button("Approuver l'EC", () => void ctx.dispatch({ type: "stage7ApproveEc" }), {
                variant: "primary"
              })
            )
          )
        )
      );
    } else if (!projection.ecProposalConsumed) {
      items.push(
        card(
          "3 · Exécuter et vérifier",
          h(
            "div",
            { class: "stack" },
            notice(
              "info",
              "L'exécution est suivie d'une relecture indépendante. Un code retour seul ne vaut pas succès."
            ),
            h(
              "div",
              { class: "row" },
              button("Exécuter et vérifier", () => void ctx.dispatch({ type: "stage7ExecuteEc" }), {
                variant: "primary"
              })
            )
          )
        )
      );
    } else if (projection.ecProposalApplied) {
      items.push(
        card(
          "4 · Vérifier ou rollback",
          h(
            "div",
            { class: "stack" },
            notice(
              "ok",
              `EC appliquée. Vérifications indépendantes : ${projection.ecVerifiedCount}.`
            ),
            h(
              "div",
              { class: "row" },
              button("Rollback", () => void ctx.dispatch({ type: "stage7RollbackEc" }), {
                variant: "danger"
              })
            )
          )
        )
      );
    }
  }
  const manualActions = projection.actions.filter((action) => action.modeCode === 1);
  if (manualActions.length > 0) {
    items.push(
      card(
        "Actions manuelles (AM)",
        table(
          ["Action", "Constats", "Statut", "Recontrôle"],
          manualActions.map((action) => {
            const declared = action.manualDeclaredAtUtcS != null;
            const verified = action.manualVerifiedAtUtcS != null;
            return [
              String(action.actionId),
              action.findingRuleIds.join(", "),
              action.status,
              h(
                "div",
                { class: "row" },
                !declared && action.statusCode === 3
                  ? button(
                      "Déclarer faite à la main",
                      () =>
                        void ctx.dispatch({
                          type: "stage7DeclareManualAction",
                          actionId: action.actionId
                        }),
                      { small: true, variant: "primary" }
                    )
                  : null,
                declared && !verified
                  ? button(
                      "Recontrôler",
                      () =>
                        void ctx.dispatch({
                          type: "stage7RecontrolManualAction",
                          actionId: action.actionId
                        }),
                      { small: true }
                    )
                  : null
              )
            ];
          })
        )
      )
    );
  }
  items.push(
    notice(
      "info",
      "Aucun rejeu automatique après une incertitude. Toute EC non vérifiée reste un constat ouvert."
    )
  );
  return items;
}
