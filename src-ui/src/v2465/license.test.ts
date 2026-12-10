// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { gateAllowed, gateReason, LICENSE_LABELS, licenseTone, type ScreenGateDto } from "./license";

describe("miroir licence et gates", () => {
  it("mappe les libellés sans calculer d'état", () => {
    expect(LICENSE_LABELS.ACTIVE.fr).toBe("Licence active");
    expect(LICENSE_LABELS.ACTIVE.en).toBe("Licence active");
    expect(LICENSE_LABELS.GRACE.fr).toBe("Grâce de 15 jours");
    expect(LICENSE_LABELS.EXPIRED.en).toBe("Licence expired");
    expect(LICENSE_LABELS.TIME_UNAVAILABLE.fr).toBe("Temps non qualifié");
  });

  it("mappe les tons d'affichage", () => {
    expect(licenseTone("ACTIVE")).toBe("ok");
    expect(licenseTone("GRACE")).toBe("warn");
    expect(licenseTone("EXPIRED")).toBe("risk");
    expect(licenseTone("TIME_UNAVAILABLE")).toBe("risk");
    expect(licenseTone("ABSENT")).toBe("muted");
  });

  it("ne considère une gate ouverte que si Rust l'a autorisée", () => {
    const allowed: ScreenGateDto = {
      screen: "nouvelAudit",
      allowed: true,
      reasonCode: null,
      reasonText: null
    };
    const denied: ScreenGateDto = {
      screen: "nouvelAudit",
      allowed: false,
      reasonCode: "LICENSE_GRACE_CLOSE_ONLY",
      reasonText: "Grâce limitée à la clôture de l'audit en cours."
    };
    expect(gateAllowed(allowed)).toBe(true);
    expect(gateAllowed(denied)).toBe(false);
    expect(gateAllowed(undefined)).toBe(false);
    expect(gateReason(denied)).toContain("Grâce limitée");
  });
});
