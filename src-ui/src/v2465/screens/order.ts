/** Écrans `commande`, `activation` et `entreprise`. */

import { button, card, chip, field, kv, notice, tiles } from "../components";
import { h } from "../dom";
import { LICENSE_LABELS, licenseTone } from "../license";
import type { Section } from "../../types";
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
    const sections: ReadonlyArray<{ id: Section; title: string; detail: string }> = [
      { id: "S01", title: "Accueil et découverte du cockpit", detail: "Présentation de l'espace de mission et de ses limites." },
      { id: "S02", title: "Rôles", detail: "Dirigeant, auditeur, Alfred et produit : séparation des pouvoirs." },
      { id: "S03", title: "Parcours en 9 étapes", detail: "Vue d'ensemble ; l'étape 9 est hors V1." },
      { id: "S04", title: "Nature des informations collectées", detail: "Ce qui est lu, ce qui ne l'est jamais." },
      { id: "S05", title: "Couverture et limites", detail: "Couverture explicite, réserves et refus." },
      { id: "S06", title: "Mode d'accompagnement", detail: "Pas à pas, comprendre ou détails." },
      { id: "S07", title: "Synthèse et passage aux déclarations", detail: "Le mode confirmé est requis pour continuer." }
    ];
    const current = ctx.projection.stage4Section;
    const currentSection = sections.find((section) => section.id === current) ?? sections[0]!;
    const confirmed = ctx.projection.stage4ConfirmedMode;
    const modeSelect = h(
      "select",
      { class: "inp", attrs: { "aria-label": "Mode d'accompagnement" } },
      [
        ["PAS_A_PAS", "Pas à pas"],
        ["COMPRENDRE", "Comprendre"],
        ["DETAILS", "Détails"]
      ].map(([value, label]) =>
        h("option", { value, selected: confirmed === value }, label)
      )
    );
    items.push(
      card(
        "Présentation guidée S01–S07",
        h(
          "div",
          { class: "stack" },
          notice(
            "info",
            "Parcours pédagogique sans effet métier. Un brouillon de mode ne remplace jamais le mode confirmé."
          ),
          h(
            "div",
            { class: "row" },
            sections.map((section) =>
              button(
                `${section.id} · ${section.title}`,
                () =>
                  void ctx.dispatch({
                    type: "stage4",
                    event: { type: "jumpToSection", section: section.id }
                  }),
                { small: true, variant: section.id === current ? "primary" : "ghost" }
              )
            )
          ),
          h(
            "div",
            { class: "row" },
            chip(`Section ${current}`, "info"),
            chip(
              `Mode confirmé : ${confirmed === "NONE" ? "aucun" : confirmed}`,
              confirmed === "NONE" ? "warn" : "ok"
            )
          ),
          kv([
            { term: "Section courante", value: `${currentSection.id} · ${currentSection.title}` },
            { term: "Contenu", value: currentSection.detail }
          ]),
          field("Mode d'accompagnement", modeSelect),
          h(
            "div",
            { class: "row" },
            button("Lire en revue", () =>
              void ctx.dispatch({
                type: "stage4",
                event: { type: "reviewFromSynthesis", section: current }
              })
            ),
            button("Sélectionner le mode", () =>
              void ctx.dispatch({
                type: "stage4",
                event: {
                  type: "selectModeDraft",
                  mode: modeSelect.value as "PAS_A_PAS" | "COMPRENDRE" | "DETAILS"
                }
              })
            ),
            button(
              "Confirmer le mode",
              () =>
                void ctx.dispatch({
                  type: "stage4",
                  event: { type: "confirmMode" }
                }),
              { variant: "primary" }
            )
          ),
          h(
            "div",
            { class: "row" },
            button(
              "Passer aux déclarations",
              () =>
                void ctx.dispatch({
                  type: "stage4",
                  event: { type: "requestStage5Handoff" }
                }),
              {
                variant: "primary",
                disabled: current !== "S07" || confirmed === "NONE"
              }
            )
          )
        )
      )
    );
  }
  if (ctx.projection.phase === "ACTIVATION") {
    items.push(notice("warn", "Activez d'abord la clé pour ouvrir la présentation."));
  }
  return items;
}
