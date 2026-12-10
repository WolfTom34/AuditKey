/** Écrans `auditeur` et `login`. */

import { button, card, field, kv, notice, segmented } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";

export function auditorContent(ctx: ScreenContext): readonly Node[] {
  const projection = ctx.projection;
  const items: Node[] = [];
  if (!projection.stage5D03Done) {
    items.push(
      notice(
        "warn",
        "D03 (périmètre) doit être complété dans l'écran Déclaration avant D04."
      )
    );
  }
  if (!projection.stage5D02Done) {
    const choice = segmented(
      [
        { value: "OTHER", label: "Autre personne", selected: ctx.designation === "OTHER" },
        { value: "SELF", label: "Le dirigeant", selected: ctx.designation === "SELF" }
      ],
      (value) => {
        ctx.setDesignation(value === "SELF" ? "SELF" : "OTHER");
        ctx.render();
      },
      "Désignation de l'auditeur"
    );
    items.push(
      card(
        "D02 · Désignation",
        h(
          "div",
          { class: "stack" },
          choice,
          notice(
            "info",
            "Même en cumul SELF, le rôle DIRECTOR ne remplace jamais le rôle AUDITOR."
          ),
          h(
            "div",
            { class: "row" },
            button(
              "Enregistrer la désignation",
              () =>
                void ctx.dispatch({
                  type: "stage5D02",
                  designation: ctx.designation
                }),
              { variant: "primary" }
            )
          )
        )
      )
    );
  } else {
    items.push(notice("ok", `D02 enregistré (${projection.auditorMode ?? "—"}).`));
  }
  if (projection.stage5D02Done && projection.stage5D03Done && !projection.stage5D04Done) {
    items.push(
      card(
        "D04 · Code dirigeant",
        h(
          "div",
          { class: "stack" },
          notice("info", "Le code dirigeant est créé dans la fenêtre sécurisée."),
          h(
            "div",
            { class: "row" },
            button("Créer le code dirigeant", () => void ctx.createDirectorCode(), {
              variant: "primary"
            })
          )
        )
      )
    );
  }
  if (projection.stage5D04Done && !projection.stage5D05Done) {
    items.push(
      card(
        "D05 · Information du personnel",
        h(
          "div",
          { class: "stack" },
          notice(
            "info",
            "Confirmez que l'information signée du personnel a été remise avant de générer le code auditeur."
          ),
          h(
            "div",
            { class: "row" },
            button(
              "Confirmer l'information",
              () => void ctx.dispatch({ type: "stage5D05", confirmed: true }),
              { variant: "primary" }
            )
          )
        )
      )
    );
  }
  if (projection.stage5D05Done && !projection.stage5D06Issued) {
    items.push(
      card(
        "D06 · Code auditeur",
        h(
          "div",
          { class: "stack" },
          notice("info", "Le code 72 h est généré à partir du code dirigeant."),
          h(
            "div",
            { class: "row" },
            button(
              "Générer le code auditeur",
              () => void ctx.dispatch({ type: "stage5D06IssueAuditor" }),
              { variant: "primary" }
            )
          )
        )
      )
    );
  }
  if (projection.stage5D06Issued && !projection.stage5D06HandedOver) {
    const select = h(
      "select",
      {
        class: "inp",
        on: {
          change: (event) => {
            ctx.setHandover((event.target as HTMLSelectElement).value as "DECLARED_DELIVERED" | "SELF_ACCESS_PREPARED");
          }
        }
      },
      h(
        "option",
        { value: "DECLARED_DELIVERED", selected: ctx.handover === "DECLARED_DELIVERED" },
        "Remis à un autre auditeur"
      ),
      h(
        "option",
        { value: "SELF_ACCESS_PREPARED", selected: ctx.handover === "SELF_ACCESS_PREPARED" },
        "Accès self préparé"
      )
    );
    items.push(
      card(
        "D06 · Remise séparée",
        h(
          "div",
          { class: "stack" },
          field("Mode de remise", select),
          h(
            "div",
            { class: "row" },
            button(
              "Déclarer la remise",
              () =>
                void ctx.dispatch({
                  type: "stage5D06Handover",
                  handover: ctx.handover
                }),
              { variant: "primary" }
            ),
            button("Afficher le code", () => void ctx.openHandover(), { variant: "ghost" })
          )
        )
      )
    );
  }
  if (projection.stage5D06HandedOver && !projection.stage5D07Done) {
    items.push(
      card(
        "D07 · Entrée auditeur",
        h(
          "div",
          { class: "stack" },
          notice("info", "Le code auditeur est saisi dans la fenêtre sécurisée."),
          h(
            "div",
            { class: "row" },
            button("Saisir le code auditeur", () => void ctx.auditorEntry(), {
              variant: "primary"
            })
          )
        )
      )
    );
  }
  if (projection.stage5D07Done) {
    items.push(notice("ok", "Session auditeur active. Le parcours réseau est disponible dans les écrans Déclaration, Scan, Carte et Sécurité."));
  }
  if (projection.auditorRenewalRequired) {
    items.push(
      notice(
        "warn",
        "Code auditeur expiré ou perdu : un nouveau code exige une reprise de la session dirigeant."
      )
    );
  }
  return items;
}

export function loginContent(ctx: ScreenContext): readonly Node[] {
  const projection = ctx.projection;
  const items: Node[] = [];
  if (projection.stage5D07Done) {
    items.push(
      notice("ok", "Session auditeur active."),
      card(
        "Session",
        kv([
          {
            term: "Auditeur",
            value: projection.auditorSessionActive ? "Connecté" : "Non connecté"
          },
          {
            term: "Code",
            value: projection.auditorCodeExpired ? "Expiré" : "Valide ou non requis"
          },
          {
            term: "Reprise",
            value: projection.auditorResumeAvailable ? "Disponible" : "Non disponible"
          }
        ])
      )
    );
    if (
      projection.phase === "NETWORK" ||
      projection.phase === "HOSTS" ||
      projection.phase === "REPORT"
    ) {
      items.push(
        notice(
          "info",
          "Le parcours réseau et postes est disponible dans les écrans Déclaration, Scan, Carte et Sécurité."
        )
      );
    }
  } else {
    items.push(
      card(
        "Connexion de l'auditeur",
        h(
          "div",
          { class: "stack" },
          notice("info", "Le code auditeur est saisi dans la fenêtre sécurisée."),
          h(
            "div",
            { class: "row" },
            button("Saisir le code auditeur", () => void ctx.auditorEntry(), {
              variant: "primary"
            })
          )
        )
      )
    );
  }
  if (projection.auditorRenewalRequired) {
    items.push(
      card(
        "Renouvellement",
        h(
          "div",
          { class: "stack" },
          notice("warn", "Le code est expiré ou perdu. Le renouvellement exige le code dirigeant."),
          h(
            "div",
            { class: "row" },
            button("Renouveler le code", () => void ctx.renewAuditorCode(), {
              variant: "primary"
            })
          )
        )
      )
    );
  }
  return items;
}
