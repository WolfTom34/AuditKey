/** Helpers partagés des écrans `cloture` et `rapport`. */

import { card, chip, kv } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";

export function dateLabel(seconds: number | null | undefined): string {
  return seconds ? new Date(seconds * 1000).toLocaleString() : "—";
}

export function gateTone(status: string): "ok" | "warn" | "risk" | "muted" {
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

export function stateChips(ctx: ScreenContext): HTMLElement {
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

export function axesContent(ctx: ScreenContext): readonly Node[] {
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
