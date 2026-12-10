/** Écran `expired`. */

import { card, kv, notice } from "../components";
import { h } from "../dom";
import { LICENSE_LABELS } from "../license";
import type { ScreenContext } from "./context";

export function expiredContent(ctx: ScreenContext): readonly Node[] {
  return [
    notice("bad", "La licence ne permet plus de nouvel audit."),
    card(
      "Licence",
      kv([
        {
          term: "État",
          value: ctx.view.license
            ? LICENSE_LABELS[ctx.view.license][ctx.language]
            : "Inconnue"
        },
        { term: "Téléchargement", value: "Disponible avec le code dirigeant (vague 2)" }
      ])
    ),
    card(
      "Audit complet",
      h(
        "p",
        { class: "muted small-text" },
        "Le téléchargement de l'audit complet reste possible avec le code dirigeant. Il sera branché en vague 2."
      )
    )
  ];
}
