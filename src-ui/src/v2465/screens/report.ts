/** Écrans `cloture` et `rapport` (Stage 8, U11). */

import { button, card, chip, kv, notice, table, tiles } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";

function dateLabel(seconds: number | null | undefined): string {
  return seconds ? new Date(seconds * 1000).toLocaleString() : "—";
}

function gateTone(status: string): "ok" | "warn" | "risk" | "muted" {
  switch (status) {
    case "PASSED":
      return "ok";
    case "PASSED_WITH_RESERVE":
      return "warn";
    case "NOT_APPLICABLE":
      return "muted";
    default:
      return "risk";
  }
}

function stateChips(ctx: ScreenContext): HTMLElement {
  const p = ctx.projection;
  return h(
    "div",
    { class: "row" },
    chip(`Rapport ${p.reportState}`, p.reportState === "VALIDATED" ? "ok" : "muted"),
    chip(`Export ${p.exportState}`, p.exportState === "PUBLISHED_VERIFIED" ? "ok" : "muted"),
    chip(`Backup ${p.backupBState}`, p.backupBState === "VERIFIED" ? "ok" : "muted"),
    chip(`Étape ${p.step8State}`, "info")
  );
}

function axesContent(ctx: ScreenContext): readonly Node[] {
  if (!ctx.exportAxes) return [];
  const axes = ctx.exportAxes;
  return [
    card(
      "Paquet T1.1 — axes de lecture",
      kv([
        { term: "Intégrité", value: axes.integrity },
        { term: "Identité", value: axes.identity },
        { term: "Confiance", value: axes.trust },
        { term: "Temps", value: axes.time },
        { term: "Fraîcheur", value: axes.freshness },
        { term: "Divulgation", value: axes.disclosure },
        { term: "Destinataire", value: axes.recipientBinding },
        { term: "Build OS", value: axes.osBuild },
        { term: "Chiffrement", value: axes.encryptionProfile }
      ])
    )
  ];
}

export function clotureContent(ctx: ScreenContext): readonly Node[] {
  const p = ctx.projection;
  const coverage = p.hostCoverage;
  const gates = p.closureGates ?? [];
  const reserves = p.closureReserves ?? [];
  const items: Node[] = [
    card(
      "Couverture et état",
      h(
        "div",
        { class: "stack" },
        tiles([
          {
            value: `${coverage.numerator}/${coverage.denominator}`,
            label: "Couples hôte couverts"
          },
          { value: coverage.thresholdMet ? "Atteint" : "Non atteint", label: "Seuil 70 %" },
          {
            value: coverage.scopeIntegrityValid ? "Valide" : "Invalide",
            label: "Intégrité du périmètre"
          }
        ]),
        stateChips(ctx)
      )
    )
  ];
  if (p.closureRecordPresent) {
    items.push(
      notice("ok", "Mission clôturée en lecture seule."),
      card(
        "Clôture",
        kv([
          { term: "Profil", value: p.closureProfile ?? "—" },
          { term: "Clôturée le", value: dateLabel(p.closureClosedAtUtcS) },
          { term: "Conservation", value: dateLabel(p.closureRetentionExpiresUtcS) },
          { term: "Réserves", value: reserves.length > 0 ? reserves.map((code) => `R${code}`).join(", ") : "Aucune" }
        ])
      )
    );
    return [...items, ...axesContent(ctx)];
  }
  items.push(
    card(
      "Checklist de clôture",
      gates.length > 0
        ? table(
            ["Gate", "Statut", "Détail"],
            gates.map((gate) => [
              gate.gate,
              chip(gate.status, gateTone(gate.status)),
              String(gate.detailCode)
            ])
          )
        : notice("info", "Aucune gate de clôture calculée pour l'instant.")
    )
  );
  if (reserves.length > 0) {
    items.push(
      notice(
        "warn",
        `Réserves explicites : ${reserves.map((code) => `R${code}`).join(", ")}.`
      )
    );
  }
  if (p.recoveryRequired) {
    items.push(
      notice("bad", "Réconciliation requise avant toute nouvelle opération de clôture.")
    );
  }

  if (p.step8State === "SECRET_REMITTANCE_PENDING") {
    const seconds =
      p.secretSessionRemainingMs === null
        ? null
        : Math.max(0, Math.ceil(p.secretSessionRemainingMs / 1000));
    items.push(
      card(
        "Remise séparée du secret",
        h(
          "div",
          { class: "stack" },
          notice(
            "warn",
            seconds === null
              ? "Le secret est masqué. La révélation est bornée à 60 secondes."
              : `Session de remise active : ${seconds} s restantes.`
          ),
          h(
            "div",
            { class: "row" },
            button("Révéler le secret 60 s", () => void ctx.revealExportSecret(), {
              variant: "primary"
            }),
            button("Fermer et détruire le secret", () =>
              void ctx.dispatch({ type: "stage8CloseExportSecret" })
            ),
            button("Vérifier le paquet T1.1", () => void ctx.verifyExportAxes()),
            button("Remettre le paquet (TEST)", () => void ctx.deliverExportPackage())
          )
        )
      )
    );
  } else if (p.step8State === "BACKUP_PENDING") {
    items.push(
      card(
        "Backup B et clôture",
        h(
          "div",
          { class: "stack" },
          notice(
            "info",
            "Un échec ou un résultat UNKNOWN bloque la clôture ; aucun rejeu automatique."
          ),
          h(
            "div",
            { class: "row" },
            button("Backup B réelle TEST + clôture", () => void ctx.backupWithPassphrase(), {
              variant: "primary"
            }),
            button("Backup B simulée + clôture", () =>
              void ctx.dispatch({ type: "stage8BackupAndClose" })
            )
          )
        )
      )
    );
  } else if (p.step8State === "CLOSURE_PENDING") {
    items.push(
      card(
        "Clôture",
        h(
          "div",
          { class: "stack" },
          notice("info", "La sauvegarde B est vérifiée. La clôture reprend l'état vérifié."),
          h(
            "div",
            { class: "row" },
            button("Clôturer la mission", () =>
              void ctx.dispatch({ type: "stage8BackupAndClose" }), { variant: "primary" })
          )
        )
      )
    );
  } else {
    switch (p.reportState) {
      case "NOT_PREPARED":
      case "REVIEW_REQUIRED":
        items.push(
          card(
            "Rapport",
            h(
              "div",
              { class: "stack" },
              notice(
                "info",
                "Le seuil 70 % porte sur les couples (poste inclus, contrôle applicable), sans compensation réseau."
              ),
              h(
                "div",
                { class: "row" },
                button("Préparer le rapport", () =>
                  void ctx.dispatch({ type: "stage8PrepareReport" }), { variant: "primary" })
              )
            )
          )
        );
        break;
      case "DRAFT_READY":
        items.push(
          card(
            "Rapport",
            h(
              "div",
              { class: "stack" },
              notice(
                "info",
                "Le brouillon est prêt. Toute modification change le digest et impose une nouvelle préparation."
              ),
              h(
                "div",
                { class: "row" },
                button("Soumettre le candidat", () =>
                  void ctx.dispatch({ type: "stage8SubmitCandidate" }), { variant: "primary" })
              )
            )
          )
        );
        break;
      case "AWAITING_DIRECTOR_VALIDATION":
        items.push(
          card(
            "Validation dirigeant",
            h(
              "div",
              { class: "stack" },
              notice("info", "Le dirigeant valide le candidat présenté."),
              h("pre", { class: "cmds" }, `${p.candidateDigest.slice(0, 32)}…`),
              h(
                "div",
                { class: "row" },
                button("Valider le candidat", () => void ctx.validateCandidate(), {
                  variant: "primary"
                })
              )
            )
          )
        );
        break;
      case "VALIDATED":
        items.push(
          card(
            "Livrables",
            h(
              "div",
              { class: "stack" },
              notice(
                "info",
                p.exportState === "AWAITING_CONFIRMATION"
                  ? "Le plan est préparé. Vérifiez l'aperçu exact puis confirmez la publication."
                  : "Le rapport est validé. Préparez le plan exact des livrables."
              ),
              h(
                "div",
                { class: "row" },
                p.exportState === "AWAITING_CONFIRMATION"
                  ? button("Publier les livrables", () =>
                      void ctx.dispatch({ type: "stage8PublishDeliverables" }), {
                      variant: "primary"
                    })
                  : button("Préparer les livrables", () =>
                      void ctx.dispatch({ type: "stage8PrepareDeliverables" }), {
                      variant: "primary"
                    })
              )
            )
          )
        );
        break;
      default:
        items.push(notice("info", `État Stage 8 : ${p.step8State}.`));
        break;
    }
  }
  items.push(
    notice(
      "info",
      "La date du prochain audit sera enregistrée dans le registre v3 à la clôture (vague 6)."
    )
  );
  if (ctx.exportDelivery) {
    items.push(
      notice(
        "info",
        `Remise TEST : ${ctx.exportDelivery.status} (${ctx.exportDelivery.copiedFiles} fichier(s)).`
      )
    );
  }
  return [...items, ...axesContent(ctx)];
}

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
