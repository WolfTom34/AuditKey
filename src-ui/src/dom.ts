import type { Section } from "./types";

export function el<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (!found) {
    throw new Error(`missing element #${id}`);
  }
  return found as T;
}

export function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

export function value(id: string): string {
  return el<HTMLInputElement | HTMLSelectElement>(id).value;
}

export function trimmedValue(id: string): string {
  return value(id).trim();
}

export function sectionValue(): Section {
  return value("stage4Section") as Section;
}

export function modeValue(): "PAS_A_PAS" | "COMPRENDRE" | "DETAILS" {
  const mode = value("stage4Mode");
  return mode === "PAS_A_PAS" || mode === "DETAILS" ? mode : "COMPRENDRE";
}

export function checked(id: string): boolean {
  return el<HTMLInputElement>(id).checked;
}

export function setText(id: string, text: string): void {
  const node = document.getElementById(id);
  if (node) {
    node.textContent = text;
  }
}
