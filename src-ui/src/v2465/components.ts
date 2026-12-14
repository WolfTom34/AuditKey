/**
 * Composants typés du design system V24.6.5.
 *
 * Aucun composant ne calcule de verdict, de priorité, de risque, de score ou d'autorisation :
 * il affiche uniquement les valeurs fournies par le moteur. Les secrets ne passent jamais par
 * ces composants ; ils restent dans `SECRET_UI`.
 */

import { h, svg, type Child, type Props } from "./dom";

export type IconName =
  | "key"
  | "shield"
  | "network"
  | "monitor"
  | "report"
  | "followup"
  | "check"
  | "alert"
  | "lock"
  | "chevron"
  | "info"
  | "arrow";

const ICON_PATHS: Readonly<Record<IconName, readonly string[]>> = {
  key: ["M21 2l-2 2", "M15.5 8.5a4.5 4.5 0 1 1-6.36 6.36L3 21", "M18 5l-3 3"],
  shield: ["M12 2l8 4v6c0 5-3.5 8.5-8 10-4.5-1.5-8-5-8-10V6z", "M9 12l2 2 4-4"],
  network: [
    "M12 3v6",
    "M5 21v-4a4 4 0 0 1 4-4h6a4 4 0 0 1 4 4v4",
    "M12 9a2 2 0 1 0 0 4 2 2 0 0 0 0-4z",
    "M5 21h14"
  ],
  monitor: ["M3 4h18v12H3z", "M8 20h8", "M12 16v4"],
  report: ["M6 2h9l5 5v15H6z", "M14 2v6h6", "M9 13h7", "M9 17h7"],
  followup: ["M4 5h16v16H4z", "M8 3v4", "M16 3v4", "M4 10h16", "M9 15l2 2 4-4"],
  check: ["M4 12l5 5L20 6"],
  alert: ["M12 3l10 18H2z", "M12 9v5", "M12 17h.01"],
  lock: ["M5 11h14v10H5z", "M8 11V7a4 4 0 0 1 8 0v4"],
  chevron: ["M6 9l6 6 6-6"],
  info: ["M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z", "M12 11v6", "M12 7h.01"],
  arrow: ["M5 12h14", "M13 6l6 6-6 6"]
};

export function icon(name: IconName, size = 20, color = "currentColor"): SVGElement {
  return svg(
    "svg",
    {
      width: size,
      height: size,
      viewBox: "0 0 24 24",
      fill: "none",
      stroke: color,
      "stroke-width": 2,
      "stroke-linecap": "round",
      "stroke-linejoin": "round",
      "aria-hidden": "true"
    },
    ICON_PATHS[name].map((path) => svg("path", { d: path }))
  );
}

export interface ButtonOptions {
  readonly variant?: "primary" | "ghost" | "danger";
  readonly small?: boolean;
  readonly disabled?: boolean;
  readonly type?: "button" | "submit";
  readonly key?: string;
  readonly attrs?: Props["attrs"];
  readonly ariaLabel?: string;
}

export function button(
  content: Child,
  onClick: () => void,
  options: ButtonOptions = {}
): HTMLButtonElement {
  const classes = ["btn", options.variant ?? "", options.small ? "sm" : ""].filter(Boolean).join(" ");
  return h(
    "button",
    {
      class: classes,
      key: options.key,
      disabled: options.disabled,
      attrs: {
        type: options.type ?? "button",
        "aria-label": options.ariaLabel,
        ...options.attrs
      },
      on: { click: () => onClick() }
    },
    content
  );
}

export type ChipTone = "risk" | "high" | "warn" | "ok" | "info" | "muted" | "accent";

const CHIP_CLASS: Readonly<Record<ChipTone, string>> = {
  risk: "c-risk",
  high: "c-high",
  warn: "c-warn",
  ok: "c-ok",
  info: "c-info",
  muted: "c-muted",
  accent: "c-acc"
};

export function chip(label: Child, tone: ChipTone = "muted", big = false): HTMLElement {
  return h("span", { class: `chip ${CHIP_CLASS[tone]}${big ? " big" : ""}`.trim() }, label);
}

export interface CardOptions {
  readonly actions?: Child;
  readonly key?: string;
  readonly attrs?: Props["attrs"];
}

export function card(title: Child, body: Child, options: CardOptions = {}): HTMLElement {
  return h(
    "section",
    { class: "card", key: options.key, attrs: options.attrs },
    h("h2", {}, title, options.actions ?? null),
    body
  );
}

export type NoticeTone = "ok" | "warn" | "bad" | "info";

const NOTICE_ICON: Readonly<Record<NoticeTone, IconName>> = {
  ok: "check",
  warn: "alert",
  bad: "alert",
  info: "info"
};

export function notice(tone: NoticeTone, text: Child): HTMLElement {
  return h(
    "div",
    { class: `notice ${tone}`, attrs: { role: tone === "bad" ? "alert" : "status" } },
    icon(NOTICE_ICON[tone], 18),
    h("div", {}, text)
  );
}

export function field(label: Child, input: HTMLElement, hint?: Child): HTMLElement {
  return h(
    "label",
    { class: "field" },
    h("span", {}, label),
    input,
    hint ? h("span", { class: "muted tiny" }, hint) : null
  );
}

export interface SegmentItem {
  readonly value: string;
  readonly label: Child;
  readonly selected?: boolean;
  readonly disabled?: boolean;
}

export function segmented(
  items: readonly SegmentItem[],
  onSelect: (value: string) => void,
  label?: string
): HTMLElement {
  return h(
    "div",
    { class: "seg", attrs: { role: "group", "aria-label": label } },
    items.map((item) =>
      h(
        "button",
        {
          attrs: {
            type: "button",
            "aria-pressed": item.selected ? "true" : "false",
            disabled: item.disabled
          },
          on: { click: () => onSelect(item.value) }
        },
        item.label
      )
    )
  );
}

export interface StageHeaderOptions {
  readonly eyebrow: Child;
  readonly title: Child;
  readonly lead?: Child;
  readonly actions?: Child;
  readonly step?: { readonly current: number; readonly total: number; readonly label?: string };
}

export function stageHeader(options: StageHeaderOptions): HTMLElement {
  const step = options.step;
  const dots = step
    ? h(
        "div",
        { class: "dots", attrs: { "aria-label": step.label ?? "Progression" } },
        Array.from({ length: step.total }, (_, index) =>
          h("i", { class: index < step.current ? "done" : index === step.current ? "on" : "" })
        ),
        h("span", {}, `${step.current + 1}/${step.total}`)
      )
    : null;
  return h(
    "header",
    { class: "stage-head" },
    h(
      "div",
      {},
      h("div", { class: "eyebrow" }, options.eyebrow),
      h("h1", { attrs: { id: "screenTitle", tabindex: "-1" } }, options.title),
      options.lead ? h("p", { class: "lead" }, options.lead) : null
    ),
    h("div", { class: "row" }, dots, options.actions ?? null)
  );
}

export function table(headers: readonly Child[], rows: readonly (readonly Child[])[]): HTMLElement {
  return h(
    "div",
    { class: "tablebox" },
    h(
      "table",
      { class: "tb" },
      headers.every((header): header is string => typeof header === "string")
        ? h("caption", { class: "visually-hidden" }, headers.join(" · "))
        : null,
      h("thead", {}, h("tr", {}, headers.map((header) => h("th", { attrs: { scope: "col" } }, header)))),
      h("tbody", {}, rows.map((row) => h("tr", {}, row.map((cell) => h("td", {}, cell)))))
    )
  );
}

export interface KvPair {
  readonly term: Child;
  readonly value: Child;
  readonly mono?: boolean;
}

export function kv(pairs: readonly KvPair[]): HTMLElement {
  const mono = pairs.some((pair) => pair.mono);
  return h(
    "dl",
    { class: `kv${mono ? " code" : ""}` },
    pairs.map((pair) => [h("dt", {}, pair.term), h("dd", {}, pair.value)])
  );
}

export function tiles(items: readonly { readonly value: Child; readonly label: Child }[]): HTMLElement {
  return h(
    "div",
    { class: "tiles" },
    items.map((item) => h("div", { class: "tile" }, h("strong", {}, item.value), h("span", {}, item.label)))
  );
}
