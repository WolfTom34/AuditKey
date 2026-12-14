// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { card, chip, kv, notice, table } from "./components";
import { h, patch } from "./dom";
import {
  BUSINESS_SCREENS,
  PHASES,
  SCREENS,
  SHELL_SCREENS,
  screenRegistryComplete,
  shell
} from "./shell";

beforeEach(() => {
  document.body.innerHTML = "";
});

describe("design system V24.6.5", () => {
  it("couvre exactement les 16 écrans métier dans 5 phases", () => {
    expect(PHASES).toHaveLength(5);
    expect(BUSINESS_SCREENS).toHaveLength(16);
    expect(new Set(BUSINESS_SCREENS).size).toBe(16);
    expect(Object.keys(SCREENS)).toHaveLength(18);
    expect(SHELL_SCREENS).toEqual(["missions", "expired"]);
    expect(screenRegistryComplete()).toBe(true);
  });

  it("conserve le focus et la saisie lors d'un patch", () => {
    const parent = h("div", {}, h("input", { value: "abc" }), h("span", {}, "un"));
    document.body.append(parent);
    const input = parent.querySelector("input");
    input?.focus();
    if (input) input.value = "abc";
    patch(parent, [...h("div", {}, h("input", { value: "abc" }), h("span", {}, "deux")).childNodes]);
    expect(document.activeElement).toBe(input);
    expect(input?.value).toBe("abc");
    expect(parent.querySelector("span")?.textContent).toBe("deux");
  });

  it("affiche le shell, la phase active et la licence", () => {
    const root = shell({
      screen: "entreprise",
      language: "fr",
      theme: "light",
      missionName: "Mission Durand",
      license: { state: "ACTIVE", label: "Licence 365 j", detail: "Échéance 10 déc. 2027" },
      gates: [{ screen: "rapport", allowed: false, reasonCode: "REPORT_NOT_READY", reasonText: "Rapport non validé" }],
      alfred: "Vérifiez les informations de votre entreprise.",
      journal: [{ time: "10:00", who: "DIRECTOR", text: "Entreprise affichée", tone: "ok" }],
      actions: h("button", { class: "btn primary", attrs: { type: "button" } }, "Continuer"),
      children: h("p", {}, "Contenu de l'écran")
    });
    document.body.append(root);

    expect(root.classList.contains("aak-v2465")).toBe(true);
    expect(root.querySelector("[data-screen]")?.getAttribute("data-screen")).toBe("entreprise");
    expect(root.querySelector("[data-phase]")?.getAttribute("data-phase")).toBe("prepare");
    expect(root.querySelectorAll(".stp")).toHaveLength(5);
    expect(root.querySelector(".stp.active")?.textContent).toContain("Préparer");
    expect(root.textContent).toContain("Mission Durand");
    expect(root.textContent).toContain("Licence 365 j");
    expect(root.textContent).toContain("Rapport non validé");
    expect(root.textContent).toContain("Vérifiez les informations");
    expect(root.textContent).toContain("Journal de session");
    expect(root.querySelector(".log")?.getAttribute("role")).toBe("log");
    expect(root.textContent).toContain("Contenu de l'écran");
    expect(root.querySelector('input[type="password"]')).toBeNull();
    expect(root.querySelector("[data-secret]")).toBeNull();
  });

  it("bascule en anglais et en thème sombre sans recalcul", () => {
    const root = shell({
      screen: "suivi",
      language: "en",
      theme: "dark",
      children: h("p", {}, "Body")
    });
    document.body.append(root);
    expect(root.getAttribute("data-language")).toBe("en");
    expect(root.getAttribute("data-theme")).toBe("dark");
    expect(root.textContent).toContain("Follow up");
    expect(root.textContent).toContain("Audit follow-up");
  });


  it("utilise une hiérarchie h1 > h2 pour les cartes", () => {
    const root = h("div", {}, card("Titre de section", h("p", {}, "Corps")));
    document.body.append(root);
    expect(root.querySelector("h2")?.textContent).toBe("Titre de section");
    expect(root.querySelector("h3")).toBeNull();
  });

  it("rend les phases actionnables quand la navigation du rail est autorisée", () => {
    const navigations: string[] = [];
    const root = shell({
      screen: "commande",
      language: "fr",
      theme: "light",
      allowRailNavigation: true,
      gates: [{ screen: "activation", allowed: false, reasonText: "Licence indisponible" }],
      onNavigate: (screen) => navigations.push(screen),
      children: h("p", {}, "x")
    });
    document.body.append(root);
    const phaseButtons = [...root.querySelectorAll(".stp")] as HTMLButtonElement[];
    expect(phaseButtons).toHaveLength(5);
    expect(phaseButtons[0]?.disabled).toBe(false);
    phaseButtons[1]?.click();
    expect(navigations).toEqual(["login"]);
  });

  it("désactive le rail par défaut et respecte les gates", () => {
    const root = shell({
      screen: "commande",
      language: "fr",
      theme: "light",
      gates: [{ screen: "activation", allowed: false, reasonText: "Licence indisponible" }],
      children: h("p", {}, "x")
    });
    document.body.append(root);
    const railButtons = [...root.querySelectorAll(".stp")] as HTMLButtonElement[];
    expect(railButtons.every((button) => button.disabled)).toBe(true);
    const sub = [...root.querySelectorAll(".sub")] as HTMLButtonElement[];
    expect(sub.every((button) => button.disabled)).toBe(true);
  });

  it("rend les primitives sans secret", () => {
    const root = h(
      "div",
      {},
      chip("P1", "risk"),
      notice("warn", "Couverture insuffisante"),
      kv([
        { term: "SIRET", value: "12345678900012", mono: true },
        { term: "Sites", value: "2" }
      ]),
      table(["Poste", "État"], [["P1", "Complet"]])
    );
    document.body.append(root);
    expect(root.querySelector(".chip.c-risk")?.textContent).toBe("P1");
    expect(root.querySelector(".notice.warn")?.getAttribute("role")).toBe("status");
    expect(root.querySelectorAll(".kv dt")).toHaveLength(2);
    expect(root.querySelectorAll("table.tb tbody tr")).toHaveLength(1);
    expect(root.querySelector("table.tb caption")?.textContent).toBe("Poste · État");
    expect(root.textContent).not.toContain("code");
  });
});
