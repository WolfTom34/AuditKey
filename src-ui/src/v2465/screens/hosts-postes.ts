/** Écran `postes` : liste des postes inclus et inclusion locale. */

import { button, card, field, notice, table } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";
import { countBits } from "./hosts-shared";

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
