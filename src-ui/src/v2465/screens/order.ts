/** Écrans `commande`, `activation` et `entreprise`. */

import { button, card, chip, field, kv, notice, tiles } from "../components";
import { h } from "../dom";
import { LICENSE_LABELS, licenseTone } from "../license";
import type { ScreenContext } from "./context";

export function orderContent(ctx: ScreenContext): readonly HTMLElement[] {
  const company = ctx.view.company;
  const rows = company
    ? [
        { term: "Raison sociale", value: company.name },
        { term: "Dirigeant", value: company.director },
        { term: "Référence", value: company.contractReference, mono: true },
        { term: "Produit", value: company.product },
        { term: "Licence", value: `${company.licenseDays} jours` }
      ]
    : [];
  return [
    company
      ? card("Votre commande", kv(rows))
      : notice("warn", "Aucune commande vérifiée n'est disponible pour cette mission."),
    card(
      "Couverture hôte",
      tiles([
        {
          value: `${ctx.view.coverage.numerator}/${ctx.view.coverage.denominator}`,
          label: "Couples couverts"
        },
        {
          value: ctx.view.coverage.thresholdMet ? "Atteint" : "Non atteint",
          label: "Seuil 70 %"
        },
        { value: String(ctx.view.findings.length), label: "Constats" }
      ])
    ),
    card(
      "Licence",
      ctx.view.license
        ? h(
            "div",
            { class: "row" },
            chip(
              LICENSE_LABELS[ctx.view.license][ctx.language],
              licenseTone(ctx.view.license),
              true
            )
          )
        : notice("info", "Aucune licence enregistrée : aucun nouvel audit n'est ouvert.")
    ),
    ctx.view.unavailable.length > 0
      ? card(
          "Données non disponibles",
          h(
            "p",
            { class: "muted small-text" },
            `Champs absents de la projection : ${ctx.view.unavailable.join(", ")}.`
          )
        )
      : null
  ].filter((value): value is HTMLElement => value !== null);
}

export function activationContent(ctx: ScreenContext): readonly HTMLElement[] {
  const projection = ctx.projection;
  const company = ctx.view.company;
  const items: HTMLElement[] = [];
  if (company) {
    items.push(
      card(
        "Votre commande",
        kv([
          { term: "Raison sociale", value: company.name },
          { term: "Dirigeant", value: company.director },
          { term: "Référence", value: company.contractReference, mono: true },
          { term: "Produit", value: company.product },
          { term: "Licence", value: `${company.licenseDays} jours` }
        ])
      )
    );
  } else {
    items.push(notice("warn", "Aucune commande vérifiée n'est disponible pour cette mission."));
  }
  if (projection.orderStatus === "ORDER_PASSPHRASE_REQUIRED") {
    items.push(
      card(
        "Commande chiffrée",
        h(
          "div",
          { class: "stack" },
          notice(
            "info",
            "Le mot de passe de commande est saisi dans la fenêtre sécurisée ; il n'est jamais affiché ici."
          ),
          h(
            "div",
            { class: "row" },
            button("Déverrouiller la commande", () => void ctx.unlockOrder(), {
              variant: "primary"
            })
          )
        )
      )
    );
  }
  if (projection.phase === "ACTIVATION") {
    const canActivate =
      projection.orderStatus === "VERIFIED" ||
      (projection.simulated && projection.orderStatus === "ABSENT");
    const input = h("input", {
      value: ctx.envelope,
      attrs: {
        type: "text",
        autocomplete: "off",
        spellcheck: "false",
        "aria-label": "Envelope ID du contrat"
      },
      on: {
        input: (event) => {
          ctx.setEnvelope((event.target as HTMLInputElement).value);
        }
      }
    });
    items.push(
      card(
        "Activer la clé",
        h(
          "div",
          { class: "stack" },
          field("Envelope ID du contrat", input, "Relie la clé au contrat ; ce n'est pas un secret."),
          h(
            "div",
            { class: "row" },
            button("Activer la clé", () => void ctx.activate(), {
              variant: "primary",
              disabled: !canActivate
            })
          ),
          !canActivate
            ? notice("warn", `Commande non activable : ${projection.orderStatus}.`)
            : null
        )
      )
    );
    items.push(
      notice(
        "info",
        "L'activation démarre la licence de 365 jours et ouvre la présentation guidée."
      )
    );
  } else {
    items.push(notice("ok", "Activation confirmée sur la Clé A."));
  }
  return items;
}

export function companyContent(ctx: ScreenContext): readonly Node[] {
  const company = ctx.view.company;
  if (!company) return [notice("warn", "Aucun profil entreprise disponible.")];
  const sites = company.sites.map((site) => `${site.name} (${site.city})`).join(", ");
  const items: Node[] = [
    card(
      "Identité",
      kv([
        { term: "Raison sociale", value: company.name },
        { term: "SIRET", value: company.siret ?? "—", mono: true },
        { term: "Secteur", value: company.sector ?? "—" },
        { term: "Activité", value: company.activity ?? "—" }
      ])
    ),
    card(
      "Dirigeant",
      kv([
        {
          term: "Nom",
          value:
            `${company.directorFirstName ?? ""} ${company.directorLastName ?? ""}`.trim() ||
            company.director
        },
        { term: "Fonction", value: company.directorRole ?? "—" },
        { term: "E-mail", value: company.directorEmail ?? "—" },
        { term: "Téléphone", value: company.directorPhone ?? "—" }
      ])
    ),
    card(
      "Organisation",
      kv([
        {
          term: "Salariés",
          value: company.employees !== null ? String(company.employees) : "—"
        },
        { term: "Sites", value: sites || "—" },
        {
          term: "Postes estimés",
          value:
            company.estimatedWorkstations !== null
              ? String(company.estimatedWorkstations)
              : "—"
        },
        { term: "Informatique", value: company.management ?? "—" }
      ])
    ),
    card(
      "Ressenti face au risque",
      kv([
        { term: "Niveau", value: company.perceivedRisk ?? "—" },
        { term: "Précision", value: company.perceivedRiskNote ?? "—" }
      ])
    ),
    card(
      "Commande",
      kv([
        {
          term: "Référence",
          value: company.orderReference ?? company.contractReference,
          mono: true
        },
        { term: "Signature", value: company.contractSignedAt ?? "—" },
        { term: "CG", value: company.termsVersion ?? "—" },
        { term: "Produit", value: company.product },
        { term: "Licence", value: `${company.licenseDays} jours` }
      ])
    )
  ];
  if (ctx.projection.phase === "PRESENTATION") {
    items.push(
      notice(
        "info",
        "La présentation guidée S01–S07 reste dans le cockpit classique ; elle n'est pas encore portée dans la nouvelle UI. Terminez-la, puis revenez ici pour D02–D07."
      )
    );
  }
  if (ctx.projection.phase === "ACTIVATION") {
    items.push(notice("warn", "Activez d'abord la clé pour ouvrir la présentation."));
  }
  return items;
}
