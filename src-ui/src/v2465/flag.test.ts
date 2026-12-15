// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { setV2465, shouldUseV2465 } from "./flag";

beforeEach(() => {
  window.localStorage.clear();
});

describe("flag V24.6.5", () => {
  it("active la cible par query string", () => {
    expect(shouldUseV2465("?ui=v2465")).toBe(true);
    expect(shouldUseV2465("?ui=legacy")).toBe(false);
  });

  it("active la cible par stockage local", () => {
    setV2465(true);
    expect(shouldUseV2465("")).toBe(true);
    setV2465(false);
    expect(shouldUseV2465("")).toBe(false);
  });

  it("garde le cockpit historique par défaut", () => {
    expect(shouldUseV2465("")).toBe(true);
  });

  it("force le cockpit historique avec ?ui=legacy ou legacy stocké", () => {
    expect(shouldUseV2465("?ui=legacy")).toBe(false);
    setV2465(false);
    expect(shouldUseV2465("")).toBe(false);
  });

  it("donne la priorité à ?ui=legacy sur le stockage", () => {
    setV2465(true);
    expect(shouldUseV2465("?ui=legacy")).toBe(false);
  });
});
