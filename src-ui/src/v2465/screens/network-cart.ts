/** Écran `carte` : parc, actions de qualification et rescan comparatif. */

import { button, card, chip, field, notice, table } from "../components";
import { h } from "../dom";
import type { ScreenContext } from "./context";

export function cartContent(ctx: ScreenContext): readonly Node[] {
  const projection = ctx.projection;
  const devices = projection.parc.devices;
  const rooms = projection.parc.rooms;
  const deviceSelect = h(
    "select",
    { class: "inp", attrs: { "aria-label": "Poste à modifier" } },
    devices.map((device) => h("option", { value: String(device.id) }, `${device.label} (${device.id})`))
  );
  const roomSelect = h(
    "select",
    { class: "inp", attrs: { "aria-label": "Pièce cible" } },
    rooms.map((room) => h("option", { value: String(room.id) }, room.name))
  );
  const newLabel = h("input", {
    attrs: { type: "text", placeholder: "Nouveau libellé…", autocomplete: "off" }
  });
  const reason = h("input", {
    attrs: { type: "text", placeholder: "Motif d'exclusion…", autocomplete: "off" }
  });
  const roomX = h("input", { attrs: { type: "number", placeholder: "X", autocomplete: "off" } });
  const roomY = h("input", { attrs: { type: "number", placeholder: "Y", autocomplete: "off" } });
  const roomFloor = h("input", {
    attrs: { type: "number", placeholder: "Étage", autocomplete: "off" }
  });
  const roomTone = h("input", {
    attrs: { type: "number", min: "1", max: "3", placeholder: "Ton 1–3", autocomplete: "off" }
  });
  const roomAlerts = h("input", {
    attrs: { type: "number", min: "0", placeholder: "Alertes", autocomplete: "off" }
  });
  const optionalNumber = (value: string): number | undefined => {
    const parsed = Number(value);
    return value.trim() !== "" && Number.isFinite(parsed) ? parsed : undefined;
  };
  const selectedId = (): number => Number(deviceSelect.value);
  const rescan = projection.rescan;
  const rescanCard = rescan.available
    ? card(
        "Rescan — comparaison avec l'audit précédent",
        h(
          "div",
          { class: "stack" },
          rescan.changes.length > 0
            ? table(
                ["Type", "Poste", "Détail"],
                rescan.changes.map((change) => [
                  chip(
                    change.kind,
                    change.kind === "nouveau"
                      ? "info"
                      : change.kind === "disparu"
                        ? "warn"
                        : "muted"
                  ),
                  change.name,
                  change.detail
                ])
              )
            : notice("info", "Aucun changement de parc."),
          rescan.exclusions.length > 0
            ? table(
                ["Poste", "Motif", "Correspondance", "Revue"],
                rescan.exclusions.map((exclusion) => [
                  exclusion.name,
                  exclusion.reason,
                  exclusion.matched ? "Oui" : "Non",
                  exclusion.review === "keep"
                    ? chip("Gardée", "ok")
                    : exclusion.review === "lift"
                      ? chip("Levée", "warn")
                      : h(
                          "div",
                          { class: "row" },
                          button(
                            "Garder",
                            () =>
                              void ctx.dispatch({
                                type: "stage6ReviewExclusion",
                                deviceId: exclusion.deviceId,
                                review: "keep"
                              }),
                            { small: true }
                          ),
                          button(
                            "Lever",
                            () =>
                              void ctx.dispatch({
                                type: "stage6ReviewExclusion",
                                deviceId: exclusion.deviceId,
                                review: "lift"
                              }),
                            { small: true, variant: "ghost" }
                          )
                        )
                ])
              )
            : null
        )
      )
    : null;
  const declaredCount = devices.filter((device) => device.source === "DECLARED").length;
  const observedCount = devices.filter((device) => device.source === "OBSERVED").length;
  const toQualifyCount = devices.filter(
    (device) => device.state === "TO_QUALIFY" || device.state === "TO_IDENTIFY"
  ).length;
  const comparisonCard = card(
    "Comparaison déclaré / découvert",
    h(
      "div",
      { class: "stack" },
      h(
        "div",
        { class: "row" },
        chip(`${declaredCount} déclaré(s)`, "muted"),
        chip(`${observedCount} observé(s)`, "info"),
        chip(`${toQualifyCount} à qualifier`, "warn")
      ),
      projection.targetObservations.length > 0
        ? table(
            ["Adresse", "MAC", "Statut"],
            projection.targetObservations.map((row) => [
              row.ipv4,
              row.mac ?? "—",
              row.status
            ])
          )
        : notice(
            "info",
            "Aucune observation R19 pour l'instant. Lancez la découverte puis synchronisez le parc."
          )
    )
  );
  return [
    card(
      "Votre parc",
      h(
        "div",
        { class: "stack" },
        rooms.length > 0
          ? table(
              ["Pièce", "Postes", "État", "Coordonnées", "Étage", "Ton", "Alertes"],
              rooms.map((room) => [
                room.name,
                String(devices.filter((device) => device.roomId === room.id).length),
                devices.some((device) => device.roomId === room.id && device.state === "TO_QUALIFY")
                  ? "À qualifier"
                  : "—",
                room.x != null && room.y != null
                  ? `${room.x},${room.y}`
                  : "UNAVAILABLE",
                room.floor != null ? String(room.floor) : "UNAVAILABLE",
                room.tone != null ? String(room.tone) : "UNAVAILABLE",
                room.alertCount != null ? String(room.alertCount) : "UNAVAILABLE"
              ])
            )
          : notice("info", "Aucune pièce déclarée."),
        devices.length > 0
          ? table(
              ["Poste", "Pièce", "Type", "IPv4", "MAC", "Source", "État", "Exclusion"],
              devices.map((device) => [
                device.label,
                rooms.find((room) => room.id === device.roomId)?.name ?? "—",
                device.deviceType ?? "UNKNOWN",
                device.ipv4 ?? "—",
                device.mac ?? "—",
                device.source,
                device.state,
                device.exclusionReason ?? "—"
              ])
            )
          : notice("info", "Aucun poste découvert ou déclaré.")
      )
    ),
    card(
      "Actions sur le parc",
      h(
        "div",
        { class: "stack" },
        field("Poste", deviceSelect),
        h(
          "div",
          { class: "row" },
          button(
            "Confirmer",
            () => void ctx.dispatch({ type: "stage6ConfirmParcDevice", deviceId: selectedId() }),
            { variant: "primary", disabled: devices.length === 0 }
          ),
          button("Synchroniser", () => void ctx.dispatch({ type: "stage6SyncParc" }))
        ),
        field("Nouveau libellé", newLabel),
        h(
          "div",
          { class: "row" },
          button(
            "Renommer",
            () => {
              if (newLabel.value.trim()) {
                void ctx.dispatch({
                  type: "stage6RenameParcDevice",
                  deviceId: selectedId(),
                  label: newLabel.value.trim()
                });
              }
            },
            { disabled: devices.length === 0 }
          )
        ),
        field("Pièce cible", roomSelect),
        h(
          "div",
          { class: "row" },
          button(
            "Déplacer",
            () =>
              void ctx.dispatch({
                type: "stage6MoveParcDevice",
                deviceId: selectedId(),
                roomId: Number(roomSelect.value)
              }),
            { disabled: devices.length === 0 || rooms.length === 0 }
          )
        ),
        notice(
          "info",
          "Disposition de la pièce : coordonnées, étage, ton et alertes sont déclarés par l'opérateur, jamais calculés par l'UI."
        ),
        h(
          "div",
          { class: "row" },
          field("X", roomX),
          field("Y", roomY),
          field("Étage", roomFloor),
          field("Ton (1–3)", roomTone),
          field("Alertes", roomAlerts)
        ),
        h(
          "div",
          { class: "row" },
          button(
            "Enregistrer la disposition",
            () =>
              void ctx.dispatch({
                type: "stage6SetRoomLayout",
                roomId: Number(roomSelect.value),
                x: optionalNumber(roomX.value),
                y: optionalNumber(roomY.value),
                floor: optionalNumber(roomFloor.value),
                tone: optionalNumber(roomTone.value),
                alertCount: optionalNumber(roomAlerts.value)
              }),
            { disabled: rooms.length === 0 }
          )
        ),
        field("Motif d'exclusion", reason),
        h(
          "div",
          { class: "row" },
          button(
            "Exclure",
            () => {
              if (reason.value.trim()) {
                void ctx.dispatch({
                  type: "stage6ExcludeParcDevice",
                  deviceId: selectedId(),
                  reason: reason.value.trim()
                });
              }
            },
            { variant: "danger", disabled: devices.length === 0 }
          )
        )
      )
    ),
    comparisonCard,
    rescanCard
  ].filter((value): value is HTMLElement => value !== null);
}
