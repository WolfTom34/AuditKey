/** Écrans réseau de la vague 3 : `declaration`, `scan`, `carte`, `securite`. */

import { button, card, chip, field, kv, notice, table, tiles } from "../components";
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

export function scanContent(ctx: ScreenContext): readonly Node[] {
  const projection = ctx.projection;
  const items: Node[] = [];
  items.push(
    card(
      "Plan de découverte",
      h(
        "div",
        { class: "stack" },
        h(
          "div",
          { class: "row" },
          chip(
            projection.networkPlanApproved ? "Plan approuvé" : "Plan non approuvé",
            projection.networkPlanApproved ? "ok" : "warn"
          ),
          chip(`${projection.networkTargets} cibles`, "muted"),
          chip(`${projection.networkAssets} actifs`, "muted")
        ),
        !projection.networkPlanApproved
          ? notice(
              "warn",
              "Aucun paquet actif avant l'approbation explicite du plan de découverte."
            )
          : null,
        h(
          "div",
          { class: "row" },
          button(
            "Approuver le plan",
            () => void ctx.dispatch({ type: "stage6ApproveNetworkPlan" }),
            { variant: "primary", disabled: projection.networkPlanApproved }
          ),
          button("Observer les voisins", () => void ctx.dispatch({ type: "stage6ObserveTargets" }))
        )
      )
    )
  );

  const confirmations: { address: string; input: HTMLInputElement }[] = [];
  const observations =
    projection.targetObservations.length > 0
      ? table(
          ["IPv4", "MAC", "Statut", "Confirmer"],
          projection.targetObservations.map((row) => {
            const confirmable = row.status === "TO_IDENTIFY" || row.status === "TO_QUALIFY";
            const input = confirmable
              ? h("input", {
                  attrs: { type: "checkbox", "aria-label": `Confirmer ${row.ipv4}` }
                })
              : "—";
            if (confirmable) {
              confirmations.push({ address: row.ipv4, input: input as HTMLInputElement });
            }
            return [row.ipv4, row.mac ?? "—", row.status, input];
          })
        )
      : notice("info", "Aucune observation pour l'instant.");
  items.push(
    card(
      "Cibles observées",
      h(
        "div",
        { class: "stack" },
        observations,
        h(
          "div",
          { class: "row" },
          button(
            "Confirmer les cibles cochées",
            () => {
              const addresses = confirmations
                .filter((entry) => entry.input.checked)
                .map((entry) => entry.address);
              if (addresses.length > 0) {
                void ctx.dispatch({ type: "stage6ConfirmTargets", addresses });
              }
            },
            { variant: "primary" }
          )
        )
      )
    )
  );

  const total = Math.max(1, projection.networkPairsTotal);
  const done = Math.min(projection.networkPairsDone, total);
  items.push(
    card(
      "Scan réseau",
      h(
        "div",
        { class: "stack" },
        h(
          "div",
          { class: "row" },
          chip(projection.networkPassState, projection.networkPassState === "RUNNING" ? "info" : "muted"),
          chip(`${done}/${projection.networkPairsTotal} couples`, "muted")
        ),
        h("div", { class: "bar" }, h("span", { style: `width:${(done / total) * 100}%` })),
        h(
          "div",
          { class: "row" },
          button(
            projection.networkPassState === "PAUSED_AWAITING_DECISION"
              ? "Continuer le scan"
              : "Lancer le scan",
            () => void ctx.dispatch({ type: "stage6RunNetwork" }),
            { variant: "primary", disabled: !projection.networkPlanApproved }
          ),
          projection.networkPairsDone > 0
            ? button("Clôturer avec couverture partielle", () =>
                void ctx.dispatch({ type: "stage6CloseNetworkPartial" })
              )
            : null
        ),
        !projection.networkPlanApproved || projection.networkAssets === 0
          ? h(
              "div",
              { class: "row" },
              button(
                "Poursuivre en poste seul (réserve)",
                () => void ctx.dispatch({ type: "stage6DeclareHostOnly", reasonCode: 1 }),
                { variant: "ghost" }
              )
            )
          : null
      )
    )
  );
  return items;
}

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
              ["Poste", "Pièce", "IPv4", "MAC", "Source", "État", "Exclusion"],
              devices.map((device) => [
                device.label,
                rooms.find((room) => room.id === device.roomId)?.name ?? "—",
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
    rescanCard
  ].filter((value): value is HTMLElement => value !== null);
}

export function securityContent(ctx: ScreenContext): readonly HTMLElement[] {
  const projection = ctx.projection;
  const findings =
    projection.findings.length > 0
      ? table(
          ["Règle", "Module", "Contrôle", "Priorité", "Couvert", "Défavorable"],
          projection.findings.map((finding) => [
            String(finding.ruleId),
            finding.module !== undefined && finding.module !== null ? String(finding.module) : "—",
            String(finding.controlCode),
            String(finding.priorityCode),
            finding.covered ? "Oui" : "Non",
            finding.unfavorable ? "Oui" : "Non"
          ])
        )
      : notice("info", "Aucun constat réseau pour l'instant.");
  const address = h("input", {
    attrs: {
      type: "text",
      placeholder: "192.168.1.10",
      "aria-label": "Adresse pour R20",
      autocomplete: "off",
      spellcheck: "false"
    }
  });
  return [
    card(
      "Couverture",
      tiles([
        {
          value: `${projection.hostCoverage.numerator}/${projection.hostCoverage.denominator}`,
          label: "Couples hôte couverts"
        },
        {
          value: projection.hostCoverage.thresholdMet ? "Atteint" : "Non atteint",
          label: "Seuil 70 %"
        },
        {
          value: String(projection.hostCoverage.provenUnfavorableCount),
          label: "Défavorables prouvés"
        }
      ])
    ),
    card("Constats réseau", findings),
    card(
      "R20 · sonde active séparée",
      h(
        "div",
        { class: "stack" },
        notice(
          "warn",
          "R20 est une sonde active distincte du plan de découverte. Elle exige une approbation explicite par adresse."
        ),
        field("Adresse cible", address),
        h(
          "div",
          { class: "row" },
          button(
            "Sonder R20",
            () => {
              if (address.value.trim()) {
                void ctx.dispatch({
                  type: "stage6ApproveR20Probe",
                  address: address.value.trim()
                });
              }
            },
            { variant: "primary" }
          )
        )
      )
    ),
    projection.hostOnlyPath
      ? notice(
          "warn",
          "Voie poste seul : la couverture réseau est déclarée incomplète et ne compense jamais la couverture hôte."
        )
      : null
  ].filter((value): value is HTMLElement => value !== null);
}
