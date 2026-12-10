// @vitest-environment node
import { describe, expect, it } from "vitest";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));

function sources(directory: string): string[] {
  return readdirSync(directory).flatMap((name) => {
    const path = join(directory, name);
    if (statSync(path).isDirectory()) return sources(path);
    return path.endsWith(".ts") && !path.endsWith(".test.ts") ? [path] : [];
  });
}

function contents(directory: string): string {
  return sources(directory)
    .map((file) => readFileSync(file, "utf8"))
    .join("\n");
}

describe("V24.6.5 — absence d'artefacts de démonstration", () => {
  it("ne contient aucun artefact de démo ou PDF navigateur", () => {
    const source = contents(here);
    for (const forbidden of [
      "demoHints",
      "sampleFile",
      "FileSaver",
      "report-pdf",
      "print-report",
      "window.print"
    ]) {
      expect(source).not.toContain(forbidden);
    }
  });

  it("les écrans n'appellent pas applyAction", () => {
    expect(contents(join(here, "screens"))).not.toContain("applyAction");
  });
});
