// @vitest-environment jsdom
import { beforeEach, describe, expect, it } from "vitest";
import { formatError } from "./errors";
import { setLanguage } from "./i18n";

beforeEach(() => {
  window.localStorage.clear();
  setLanguage("fr");
});

describe("traduction des erreurs backend", () => {
  it("traduit les codes connus en français et en anglais", () => {
    expect(formatError("TARGET_LIST_NO_DECLARED_SCOPE")).toContain("plage réseau");
    setLanguage("en");
    expect(formatError("TARGET_LIST_NO_DECLARED_SCOPE")).toContain("network range");
  });

  it("ne laisse jamais fuir un format Debug Rust", () => {
    expect(formatError('Workflow("KEY_PASSPHRASE_REQUIRED")')).toContain("Clé A");
    expect(formatError('Workflow("KEY_PASSPHRASE_REQUIRED")')).not.toContain("Workflow(");
    expect(formatError("POLICY_UNRESOLVED:OPEN-72H")).toContain("OPEN-72H");
  });

  it("propose un fallback lisible pour un code inconnu", () => {
    const text = formatError("SOME_NEW_CODE");
    expect(text).toContain("SOME_NEW_CODE");
    expect(text).toContain("refusée");
  });
});
