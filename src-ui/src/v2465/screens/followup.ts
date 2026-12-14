/** Écrans `suivi` et `nouvelAudit`. */

import type { MissionConfigDto, MissionSummaryDto } from "../../types";
import { button, card, chip, field, notice, table } from "../components";
import { h } from "../dom";
import { LICENSE_LABELS, licenseTone } from "../license";
import type { ScreenContext } from "./context";

function dateLabel(seconds: number | null | undefined): string {
  return seconds ? new Date(seconds * 1000).toLocaleDateString() : "—";
}

function missionLabel(mission: MissionSummaryDto): string {
  return `${mission.auditSequence ?? "—"} · ${mission.displayName ?? mission.auditId.slice(0, 12)}`;
}

function randomHex32(): string {
  const bytes = new Uint8Array(16);
  crypto.getRandomValues(bytes);
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

export function suiviContent(ctx: ScreenContext): readonly Node[] {
  const now = Math.floor(Date.now() / 1000);
  const pathInput = h("input", {
    value: ctx.keyADir,
    attrs: { type: "text", placeholder: "/Volumes/CLE-A", "aria-label": "Chemin de la Clé A", autocomplete: "off" },
    on: {
      input: (event) => ctx.setKeyADir((event.target as HTMLInputElement).value)
    }
  });
  const list =
    ctx.missions.length > 0
      ? table(
          ["Séquence", "Mission", "État", "Clôturé", "Prochain audit", "Retard"],
          ctx.missions.map((mission) => {
            const late =
              mission.nextAuditDueUtcS !== null &&
              mission.nextAuditDueUtcS !== undefined &&
              mission.nextAuditDueUtcS < now;
            return [
              String(mission.auditSequence ?? "—"),
              mission.displayName ?? mission.auditId.slice(0, 12),
              mission.state,
              dateLabel(mission.closedAtUtcS),
              dateLabel(mission.nextAuditDueUtcS),
              late ? chip("En retard", "warn") : "—"
            ];
          })
        )
      : notice("info", "Aucune mission listée. Saisissez le chemin de la Clé A, puis « Lister ».");
  const missionSelect = h(
    "select",
    { class: "inp", attrs: { "aria-label": "Mission à planifier" } },
    ctx.missions
      .filter((mission) => mission.state !== "PURGED")
      .map((mission) => h("option", { value: mission.auditId }, missionLabel(mission)))
  );
  const dateInput = h("input", {
    attrs: { type: "date", "aria-label": "Date du prochain audit", autocomplete: "off" }
  });
  const plan = button(
    "Planifier",
    () => {
      if (!dateInput.value) {
        ctx.setError("Date du prochain audit requise.");
        return;
      }
      const due = Math.floor(new Date(`${dateInput.value}T00:00:00Z`).getTime() / 1000);
      if (!Number.isFinite(due) || due <= now) {
        ctx.setError("La date du prochain audit doit être future.");
        return;
      }
      const max = new Date(now * 1000);
      max.setUTCMonth(max.getUTCMonth() + 3);
      if (due > Math.floor(max.getTime() / 1000)) {
        ctx.setError("La date du prochain audit doit tomber dans les trois mois.");
        return;
      }
      if (!missionSelect.value) {
        ctx.setError("Sélectionnez une mission.");
        return;
      }
      void ctx.setNextAuditDue(missionSelect.value, due);
    },
    { variant: "primary" }
  );
  return [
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
            ),
            ctx.view.license === "ACTIVE"
              ? null
              : notice("warn", "Un nouvel audit exige une licence ACTIVE.")
          )
        : notice("info", "Aucune licence enregistrée.")
    ),
    card(
      "Missions",
      h(
        "div",
        { class: "stack" },
        field("Chemin de la Clé A", pathInput),
        h(
          "div",
          { class: "row" },
          button("Lister", () => void ctx.loadMissions(), { variant: "primary" })
        ),
        list
      )
    ),
    card(
      "Prochain audit",
      h(
        "div",
        { class: "stack" },
        field("Mission", missionSelect),
        field("Date", dateInput),
        h("div", { class: "row" }, plan),
        notice(
          "info",
          "La date est enregistrée dans le registre v3 et doit tomber au plus tard à trois mois."
        )
      )
    ),
    notice(
      "info",
      "Le rescan comparatif et les exclusions keep/lift sont affichés dans la carte du nouvel audit après le scan."
    )
  ];
}

export function nouvelAuditContent(ctx: ScreenContext): readonly HTMLElement[] {
  const closed = ctx.missions.filter(
    (mission) => mission.closedAtUtcS !== null && mission.state !== "PURGED"
  );
  const licenseActive = ctx.view.license === "ACTIVE";
  const nextSequence = Math.max(0, ...ctx.missions.map((mission) => mission.auditSequence ?? 0)) + 1;
  const previous = h(
    "select",
    { class: "inp", attrs: { "aria-label": "Audit précédent" } },
    closed.map((mission) => h("option", { value: mission.auditId }, missionLabel(mission)))
  );
  const auditId = h("input", {
    value: randomHex32(),
    attrs: { type: "text", "aria-label": "Nouvel audit ID", autocomplete: "off", spellcheck: "false" }
  });
  const keyAId = h("input", {
    attrs: { type: "text", placeholder: "32 hexadécimaux", "aria-label": "Key A ID", autocomplete: "off", spellcheck: "false" }
  });
  const assetId = h("input", {
    value: closed[0]?.assetId ?? "",
    attrs: { type: "text", "aria-label": "Asset ID", autocomplete: "off", spellcheck: "false" }
  });
  const keyBDir = h("input", {
    attrs: { type: "text", placeholder: "/Volumes/CLE-B", "aria-label": "Clé B", autocomplete: "off" }
  });
  const envelopeId = h("input", {
    attrs: { type: "text", placeholder: "Envelope ID du nouveau contrat", "aria-label": "Envelope ID", autocomplete: "off", spellcheck: "false" }
  });
  const environment = h(
    "select",
    { class: "inp", attrs: { "aria-label": "Environnement" } },
    h("option", { value: "TEST" }, "TEST"),
    h("option", { value: "PRODUCTION" }, "PRODUCTION")
  );
  const targetOs = h(
    "select",
    { class: "inp", attrs: { "aria-label": "OS cible" } },
    h("option", { value: "MACOS" }, "macOS"),
    h("option", { value: "WINDOWS" }, "Windows"),
    h("option", { value: "OTHER" }, "Autre")
  );
  const networkMode = h(
    "select",
    { class: "inp", attrs: { "aria-label": "Réseau" } },
    h("option", { value: "SIMULATED" }, "Simulé (TEST)"),
    h("option", { value: "REAL" }, "Réel (TEST)")
  );
  const create = button(
    "Créer le nouvel audit",
    () => {
      const hex = /^[0-9a-f]{32}$/;
      if (
        !hex.test(auditId.value.trim().toLowerCase()) ||
        !hex.test(keyAId.value.trim().toLowerCase()) ||
        !hex.test(assetId.value.trim().toLowerCase()) ||
        !keyBDir.value.trim() ||
        !envelopeId.value.trim() ||
        !ctx.keyADir.trim() ||
        !previous.value
      ) {
        ctx.setError(
          "Identifiants 32 hexadécimaux, Clé A, Clé B, Envelope ID et audit précédent requis."
        );
        return;
      }
      const config: MissionConfigDto = {
        auditId: auditId.value.trim().toLowerCase(),
        keyAId: keyAId.value.trim().toLowerCase(),
        assetId: assetId.value.trim().toLowerCase(),
        keyADir: ctx.keyADir.trim(),
        keyBDir: keyBDir.value.trim(),
        envelopeId: envelopeId.value.trim(),
        environment: environment.value as "TEST" | "PRODUCTION",
        targetOs: targetOs.value as "MACOS" | "WINDOWS" | "OTHER",
        networkMode: networkMode.value as "SIMULATED" | "REAL",
        freeBytes: 10_485_760,
        backupBRealTest: false,
        previousAuditId: previous.value
      };
      void ctx.createNewAudit(config);
    },
    { variant: "primary", disabled: !licenseActive || closed.length === 0 }
  );
  return [
    !licenseActive
      ? notice("warn", "Un nouvel audit exige une licence ACTIVE.")
      : null,
    closed.length === 0
      ? notice("warn", "Aucun audit clôturé : le nouvel audit ne peut pas encore être créé.")
      : notice("info", `Séquence attendue : ${nextSequence}.`),
    card(
      "Audit précédent",
      h(
        "div",
        { class: "stack" },
        field("Mission clôturée", previous),
        notice(
          "info",
          "Le registre attribue la séquence suivante et conserve le lien vers l'audit précédent."
        )
      )
    ),
    card(
      "Nouvel audit",
      h(
        "div",
        { class: "stack" },
        field("Audit ID", auditId),
        field("Key A ID (existant)", keyAId),
        field("Asset ID", assetId),
        field("Clé B", keyBDir),
        field("Envelope ID", envelopeId),
        field("Environnement", environment),
        field("OS cible", targetOs),
        field("Réseau", networkMode),
        h("div", { class: "row" }, create)
      )
    ),
    notice(
      "info",
      "Le rescan comparatif et les exclusions keep/lift apparaîtront dans la carte du nouvel audit après le scan."
    )
  ].filter((value): value is HTMLElement => value !== null);
}
