/** Écrans `postes`, `poste` et `remediation`. */

import { button, card, chip, field, kv, notice, table, tiles } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";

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

const HOST_READY = new Set(["BASELINE_CLOSED", "MODULES_OPEN", "CLOSED"]);

function countBits(mask: number): number {
  let value = mask;
  let count = 0;
  while (value > 0) {
    count += value & 1;
    value >>= 1;
  }
  return count;
}

function selectedHost(ctx: ScreenContext) {
  return (
    ctx.projection.hostSessions.find((host) => host.slot === ctx.selectedHostSlot) ??
    ctx.projection.hostSessions.find((host) => host.state === "BASELINE_OPEN") ??
    ctx.projection.hostSessions[0]
  );
}

export function postesContent(ctx: ScreenContext): readonly Node[] {
  const projection = ctx.projection;
  const rows = projection.hostSessions.map((host) => [
    String(host.slot),
    host.displayName,
    host.state,
    host.status,
    String(host.recordLen),
    `${countBits(host.reviewMask)}/8`,
    host.identityVerified ? "Oui" : "Non",
    button(
      "Ouvrir",
      () => {
        ctx.selectHost(host.slot);
        ctx.navigate("poste");
      },
      { small: true }
    )
  ]);
  const assetId = h("input", {
    attrs: {
      type: "text",
      placeholder: "32 caractères hexadécimaux…",
      autocomplete: "off",
      spellcheck: "false"
    }
  });
  const displayName = h("input", {
    attrs: { type: "text", placeholder: "Nom du poste…", autocomplete: "off" }
  });
  const hostname = h("input", {
    attrs: {
      type: "text",
      placeholder: "pc-01",
      autocomplete: "off",
      spellcheck: "false"
    }
  });
  const hardwareId = h("input", {
    attrs: {
      type: "text",
      placeholder: "Identifiant matériel…",
      autocomplete: "off",
      spellcheck: "false"
    }
  });
  return [
    ...(projection.elevated
      ? []
      : [
          notice(
            "warn",
            "Collecte non élevée : les contrôles qui exigent les droits administrateur resteront UNAVAILABLE/PARTIAL. Relancez l'application avec les droits adaptés pour une couverture complète."
          )
        ]),
    card(
      "Postes inclus",
      projection.hostSessions.length > 0
        ? table(
            ["Slot", "Poste", "État", "Statut", "Contrôles", "Modules revus", "Identité", "Action"],
            rows
          )
        : notice("info", "Aucun poste inclus pour l'instant.")
    ),
    card(
      "Inclure un poste",
      h(
        "div",
        { class: "stack" },
        notice(
          "info",
          "Le poste est audité localement, sur la machine où la clé est branchée. Aucun audit distant."
        ),
        field("Identifiant du poste", assetId),
        field("Nom d'usage", displayName),
        field("Hostname observé", hostname),
        field("Identifiant matériel", hardwareId),
        h(
          "div",
          { class: "row" },
          button(
            "Inclure le poste",
            () => {
              const id = assetId.value.trim().toLowerCase();
              if (
                !/^[0-9a-f]{32}$/.test(id) ||
                !displayName.value.trim() ||
                !hostname.value.trim() ||
                !hardwareId.value.trim()
              ) {
                ctx.setError(
                  "Identifiant 32 hexadécimal, nom, hostname et identifiant matériel requis."
                );
                return;
              }
              void ctx.dispatch({
                type: "stage7IncludeHost",
                assetId: id,
                displayName: displayName.value.trim(),
                hostname: hostname.value.trim(),
                hardwareId: hardwareId.value.trim()
              });
            },
            { variant: "primary" }
          ),
          button("Vérifier les mises à jour", () =>
            void ctx.dispatch({ type: "stage7CheckUpdates" })
          )
        )
      )
    )
  ];
}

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

function riskLabel(value: number | null): string {
  switch (value) {
    case 0:
      return "Réversible";
    case 1:
      return "Maintenance";
    case 2:
      return "Irréversible";
    default:
      return "—";
  }
}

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
  items.push(
    notice(
      "info",
      "Aucun rejeu automatique après une incertitude. Toute EC non vérifiée reste un constat ouvert."
    )
  );
  return items;
}
