/** Écran `declaration` : D03 et déclaration du parc. */

import { button, card, field, kv, notice, table } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";

export function declarationContent(ctx: ScreenContext): readonly Node[] {
  const projection = ctx.projection;
  const items: Node[] = [];
  if (!projection.stage5D03Done) {
    const contradiction = h("input", {
      attrs: { type: "checkbox", "aria-label": "Contradiction de périmètre" }
    });
    const byod = h("input", {
      attrs: { type: "checkbox", "aria-label": "Inclure des appareils personnels" }
    });
    items.push(
      card(
        "D03 · Périmètre",
        h(
          "div",
          { class: "stack" },
          notice(
            "info",
            "Le périmètre est déclaré avant toute observation. Le BYOD est exclu par défaut."
          ),
          h(
            "label",
            { class: "checkline" },
            contradiction,
            "Contradiction de périmètre"
          ),
          h("label", { class: "checkline" }, byod, "Inclure des appareils personnels (BYOD)"),
          h(
            "div",
            { class: "row" },
            button(
              "Confirmer le périmètre",
              () =>
                void ctx.dispatch({
                  type: "stage5D03",
                  hasContradiction: contradiction.checked,
                  includeByod: byod.checked
                }),
              { variant: "primary" }
            )
          )
        )
      )
    );
  } else {
    items.push(notice("ok", "D03 confirmé : le périmètre est figé pour cette mission."));
  }

  const fileInput = h("input", {
    attrs: { type: "file", accept: ".toml,text/plain", "aria-label": "Liste de cibles TOML" },
    on: {
      change: (event) => {
        const file = (event.target as HTMLInputElement).files?.[0];
        if (file) void ctx.importTargets(file);
      }
    }
  });
  items.push(
    card(
      "Liste de cibles",
      h(
        "div",
        { class: "stack" },
        notice(
          "info",
          "128 actifs maximum, 256 Kio. La copie est conservée sous Clé A/imports avant lecture."
        ),
        field("Fichier TOML", fileInput),
        projection.targetListDigest
          ? kv([{ term: "Digest", value: projection.targetListDigest, mono: true }])
          : notice("warn", "Aucune liste de cibles importée.")
      )
    )
  );

  const roomName = h("input", {
    attrs: { type: "text", placeholder: "Nom de la pièce…", autocomplete: "off" }
  });
  const roomSelect = h(
    "select",
    { class: "inp", attrs: { "aria-label": "Pièce du poste" } },
    projection.parc.rooms.map((room) =>
      h("option", { value: String(room.id) }, room.name)
    )
  );
  const label = h("input", {
    attrs: { type: "text", placeholder: "Nom du poste…", autocomplete: "off" }
  });
  const ipv4 = h("input", {
    attrs: {
      type: "text",
      placeholder: "192.168.1.10",
      autocomplete: "off",
      spellcheck: "false"
    }
  });
  const mac = h("input", {
    attrs: {
      type: "text",
      placeholder: "AA:BB:CC:DD:EE:FF",
      autocomplete: "off",
      spellcheck: "false"
    }
  });
  const serial = h("input", {
    attrs: {
      type: "text",
      placeholder: "Numéro de série…",
      autocomplete: "off",
      spellcheck: "false"
    }
  });
  items.push(
    card(
      "Déclarer le parc",
      h(
        "div",
        { class: "stack" },
        h(
          "div",
          { class: "row" },
          field("Nouvelle pièce", roomName),
          button(
            "Ajouter la pièce",
            () => {
              if (roomName.value.trim()) {
                void ctx.dispatch({ type: "stage6AddRoom", name: roomName.value.trim() });
              }
            },
            { small: true }
          )
        ),
        h(
          "div",
          { class: "stack" },
          field("Pièce", roomSelect),
          field("Nom", label),
          field("IPv4 (facultatif)", ipv4),
          field("MAC (facultatif)", mac),
          field("Série (facultatif)", serial),
          h(
            "div",
            { class: "row" },
            button(
              "Ajouter le poste",
              () => {
                if (!label.value.trim()) return;
                void ctx.dispatch({
                  type: "stage6AddDeclaredDevice",
                  roomId: Number(roomSelect.value),
                  label: label.value.trim(),
                  ipv4: ipv4.value.trim() || undefined,
                  mac: mac.value.trim() || undefined,
                  serial: serial.value.trim() || undefined
                });
              },
              { variant: "primary", disabled: projection.parc.rooms.length === 0 }
            ),
            button("Synchroniser le parc", () => void ctx.dispatch({ type: "stage6SyncParc" }))
          )
        ),
        projection.parc.devices.length > 0
          ? table(
              ["Pièce", "Nom", "IPv4", "MAC", "État"],
              projection.parc.devices.map((device) => [
                projection.parc.rooms.find((room) => room.id === device.roomId)?.name ?? "—",
                device.label,
                device.ipv4 ?? "—",
                device.mac ?? "—",
                device.state
              ])
            )
          : notice("info", "Aucun poste déclaré pour l'instant.")
      )
    )
  );
  return items;
}
