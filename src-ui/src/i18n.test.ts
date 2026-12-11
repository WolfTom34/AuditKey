// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import {
  getLanguage,
  initLanguageSelector,
  messages,
  setLanguage,
  translate,
  translateDocument
} from "./i18n";

beforeEach(() => {
  globalThis.localStorage?.removeItem("aak.language");
  document.body.innerHTML = "";
  document.documentElement.lang = "fr";
});

afterEach(() => {
  setLanguage("fr");
  globalThis.localStorage?.removeItem("aak.language");
});

describe("i18n FR/EN", () => {
  it("translates exact messages and dynamic patterns", () => {
    expect(translate("Créer la mission")).toBe("Create mission");
    expect(translate("Couverture 17/23 · seuil atteint")).toBe(
      "Coverage 17/23 · threshold met"
    );
    expect(translate("Baseline poste close : couverture 18/25 (seuil 70 % atteint).")).toBe(
      "Host baseline closed: coverage 18/25 (70% threshold met)."
    );
    expect(translate("Fenêtre : 60 s")).toBe("Window: 60 s");
    expect(translate("Clôturée · 4/14 gates")).toBe("Closed · 4/14 gates");
    expect(translate("unknown phrase")).toBe("unknown phrase");
  });

  it("traduit les messages V24.6.5", () => {
    expect(translate("Séquence attendue : 3.")).toBe("Expected sequence: 3.");
    expect(translate("D02 enregistré (SELF).")).toBe("D02 recorded (SELF).");
    expect(translate("3 jours")).toBe("3 days");
    expect(translate("Champs absents de la projection : company.siret.")).toBe(
      "Fields missing from the projection: company.siret."
    );
    expect(translate("Réserves explicites : R1, R2.")).toBe(
      "Explicit reserves: R1, R2."
    );
    expect(translate("EC appliquée. Vérifications indépendantes : 2.")).toBe(
      "EC applied. Independent verifications: 2."
    );
    expect(translate("12 contrôles")).toBe("12 controls");
    expect(translate("3/10 couples")).toBe("3/10 pairs");
    expect(translate("Postes inclus")).toBe("Included hosts");
    expect(translate("Défavorable")).toBe("Unfavorable");
    expect(translate("Accès restreints")).toBe("Restricted access");
    expect(translate("Étage")).toBe("Floor");
    expect(translate("Ton")).toBe("Tone");
    expect(translate("Vérifiée")).toBe("Verified");
    expect(translate("Volume cible : /Volumes/A")).toBe("Target volume: /Volumes/A");
  });

  it("translates and restores DOM text and attributes", () => {
    document.body.innerHTML =
      '<p>Créer la mission</p><button id="b" title="Fermer">Valider</button>';
    translateDocument();
    setLanguage("en");
    expect(document.querySelector("p")?.textContent).toBe("Create mission");
    expect(document.getElementById("b")?.textContent).toBe("Submit");
    expect(document.getElementById("b")?.getAttribute("title")).toBe("Close");
    expect(document.documentElement.lang).toBe("en");
    setLanguage("fr");
    expect(document.querySelector("p")?.textContent).toBe("Créer la mission");
    expect(document.getElementById("b")?.getAttribute("title")).toBe("Fermer");
  });

  it("persists the language selector choice", () => {
    const selector = document.createElement("select");
    selector.innerHTML = '<option value="fr">FR</option><option value="en">EN</option>';
    initLanguageSelector(selector);
    expect(selector.value).toBe("fr");
    selector.value = "en";
    selector.dispatchEvent(new Event("change"));
    expect(getLanguage()).toBe("en");
  });
});

describe("i18n completeness", () => {
  it("defines a non-empty English value for every message", () => {
    for (const [fr, en] of Object.entries(messages)) {
      expect(fr.trim().length, `empty French key`).toBeGreaterThan(0);
      expect(en.trim().length, `empty English value for ${fr}`).toBeGreaterThan(0);
    }
  });

  it("keeps every cockpit text assignment translatable", () => {
    const here = dirname(fileURLToPath(import.meta.url));
    const source = ["cockpit-app.ts", "cockpit-data.ts", "dom.ts", "cockpit-render.ts"]
      .map((file) => readFileSync(resolve(here, file), "utf8"))
      .join("\n");
    const raw = source.match(/textContent = "/g) ?? [];
    expect(raw.length, "wrap raw textContent assignments with t()").toBe(0);
    const inner = source.match(/innerHTML = `[^`]*[éèêàç]/g) ?? [];
    expect(inner.length, "raw French innerHTML template").toBe(0);
    const quoted = source.match(/innerHTML = "[^"]*[éèêàç]/g) ?? [];
    expect(quoted.length, "raw French innerHTML string").toBe(0);
  });

  it("translates the newly extracted cockpit strings", () => {
    setLanguage("en");
    expect(translate("Importer")).toBe("Import");
    expect(translate("Nouvelle mission")).toBe("New mission");
    expect(translate("SESSION")).toBe("SESSION");
    expect(
      translate("Le code auditeur ne déverrouille jamais le verrou d’inactivité.")
    ).toBe("The auditor code never unlocks the inactivity lock.");
    setLanguage("fr");
  });

  it("defines a translation for every text-bearing t() call site", () => {
    const here = dirname(fileURLToPath(import.meta.url));
    const source = readFileSync(resolve(here, "cockpit-app.ts"), "utf8");
    const calls = [...source.matchAll(/\bt\("([^"]+)"\)/g)].map((match) => match[1]);
    const missing = calls.filter(
      (value) =>
        value.length > 2 &&
        !/^[—,·]+$/.test(value) &&
        !/^(button|input|select|textarea)$/.test(value) &&
        !messages[value]
    );
    expect(missing, `missing i18n keys: ${missing.join(" | ")}`).toEqual([]);
  });
});
