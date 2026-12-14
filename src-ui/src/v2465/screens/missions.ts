/** Écran `missions` et formulaire d'ouverture. */

import { button, card, field, kv, notice, table } from "../components";
import { h } from "../dom";
import type { MissionsContext, OpenForm } from "./context";

export function missionsContent(ctx: MissionsContext): readonly Node[] {
  const input = h("input", {
    value: ctx.keyADir,
    attrs: { type: "text", placeholder: "/Volumes/CLE-A", "aria-label": "Chemin de la Clé A", autocomplete: "off" },
    on: {
      input: (event) => {
        ctx.setKeyADir((event.target as HTMLInputElement).value);
      }
    }
  });
  const list =
    ctx.missions.length > 0
      ? table(
          ["Séquence", "Mission", "État", "Prochain audit", "Action"],
          ctx.missions.map((mission) => [
            String(mission.auditSequence ?? "—"),
            mission.displayName ?? mission.auditId.slice(0, 12),
            mission.state,
            mission.nextAuditDueUtcS
              ? new Date(mission.nextAuditDueUtcS * 1000).toLocaleDateString()
              : "—",
            h(
              "div",
              { class: "row" },
              button(
                "Choisir",
                () => {
                  ctx.selectMission(mission);
                  ctx.render();
                },
                { small: true }
              ),
              button(
                "Archiver",
                () => void ctx.archiveMission(mission.auditId),
                { small: true }
              ),
              mission.state === "PURGED"
                ? null
                : button(
                    "Purger",
                    () => void ctx.purgeMission(mission.auditId),
                    { small: true, variant: "ghost" }
                  )
            )
          ])
        )
      : notice(
          "info",
          ctx.missionError ??
            "Aucune mission listée. Saisissez le chemin de la Clé A, puis « Lister »."
        );
  return [
    card(
      "Missions",
      h(
        "div",
        { class: "stack" },
        field("Chemin de la Clé A", input),
        h("div", { class: "row" }, button("Lister", () => void ctx.loadMissions(), { variant: "primary" })),
        list
      )
    ),
    openMissionContent(ctx),
    restoreVolumeContent(ctx),
    rotateVolumeContent(ctx)
  ];
}

function restoreVolumeContent(ctx: MissionsContext): HTMLElement {
  const keyAId = h("input", {
    value: ctx.openForm.keyAId,
    attrs: { type: "text", placeholder: "32 caractères hexadécimaux…", autocomplete: "off", spellcheck: "false" }
  });
  const confirmReplace = h("input", { attrs: { type: "checkbox" } });
  return card(
    "Restaurer un volume",
    h(
      "div",
      { class: "stack" },
      notice(
        "warn",
        "La restauration exige le kit volume_recovery.aakr et le code de récupération généré à la première initialisation. Le code et la nouvelle phrase sont saisis dans SECRET_UI."
      ),
      notice("info", `Volume cible : ${ctx.keyADir || "—"}`),
      field("Key A ID (hex)", keyAId),
      h(
        "label",
        { class: "row" },
        confirmReplace,
        h("span", {}, "Remplacer une enveloppe volume existante")
      ),
      h(
        "div",
        { class: "row" },
        button(
          "Restaurer le volume",
          () =>
            void ctx.restoreVolumeRecovery(
              keyAId.value.trim(),
              confirmReplace.checked
            ),
          { variant: "ghost" }
        )
      )
    )
  );
}

function rotateVolumeContent(ctx: MissionsContext): HTMLElement {
  const keyAId = h("input", {
    value: ctx.openForm.keyAId,
    attrs: { type: "text", placeholder: "32 caractères hexadécimaux…", autocomplete: "off", spellcheck: "false" }
  });
  return card(
    "Changer la phrase du volume",
    h(
      "div",
      { class: "stack" },
      notice(
        "info",
        "La rotation conserve la même clé maître : la licence, K_time et la graine d'organisation restent valides. L'ancienne et la nouvelle phrase sont saisies dans SECRET_UI."
      ),
      field("Key A ID (hex)", keyAId),
      h(
        "div",
        { class: "row" },
        button(
          "Changer la phrase",
          () => void ctx.rotateVolumePassphrase(keyAId.value.trim()),
          { variant: "ghost" }
        )
      )
    )
  );
}

function openMissionContent(ctx: MissionsContext): HTMLElement {
  const text = (
    key: "keyAId" | "keyBDir" | "envelopeId",
    label: string,
    placeholder: string
  ): HTMLElement => {
    const input = h("input", {
      value: ctx.openForm[key],
      attrs: { type: "text", placeholder, autocomplete: "off" },
      on: {
        input: (event) => {
          ctx.setOpenForm(key, (event.target as HTMLInputElement).value);
        }
      }
    });
    return field(label, input);
  };
  const select = <T extends string>(
    value: T,
    options: readonly { readonly value: T; readonly label: string }[],
    onChange: (value: T) => void
  ): HTMLElement =>
    h(
      "select",
      {
        class: "inp",
        on: {
          change: (event) => onChange((event.target as HTMLSelectElement).value as T)
        }
      },
      options.map((option) =>
        h("option", { value: option.value, selected: option.value === value }, option.label)
      )
    );
  const selected = Boolean(ctx.openForm.auditId);
  return card(
    "Ouvrir une mission",
    h(
      "div",
      { class: "stack" },
      selected
        ? kv([
            { term: "Audit", value: ctx.openForm.auditId, mono: true },
            { term: "Asset", value: ctx.openForm.assetId, mono: true }
          ])
        : notice("info", "Choisissez une mission dans la liste, puis complétez les champs."),
      text("keyAId", "Key A ID (hex)", "32 caractères hexadécimaux"),
      text("keyBDir", "Clé B (chemin)", "/Volumes/CLE-B"),
      text("envelopeId", "Envelope ID", "Envelope ID du contrat"),
      field(
        "Environnement",
        select(
          ctx.openForm.environment,
          [
            { value: "TEST", label: "TEST" },
            { value: "PRODUCTION", label: "PRODUCTION" }
          ],
          (value) => ctx.setOpenForm("environment", value)
        )
      ),
      field(
        "OS cible",
        select(
          ctx.openForm.targetOs,
          [
            { value: "MACOS", label: "macOS" },
            { value: "WINDOWS", label: "Windows" },
            { value: "OTHER", label: "Autre" }
          ],
          (value) => ctx.setOpenForm("targetOs", value)
        )
      ),
      field(
        "Réseau",
        select(
          ctx.openForm.networkMode,
          [
            { value: "SIMULATED", label: "Simulé (TEST)" },
            { value: "REAL", label: "Réel (TEST)" }
          ],
          (value) => ctx.setOpenForm("networkMode", value)
        )
      ),
      h(
        "div",
        { class: "row" },
        button("Ouvrir", () => void ctx.openSelectedMission(), { variant: "primary" })
      )
    )
  );
}

export type { OpenForm };
