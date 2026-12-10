// @vitest-environment jsdom
import { describe, expect, it } from "vitest";
import { normalizeEnvelopeId, orderV2Recap, type OrderV2 } from "./order-v2";

const order: OrderV2 = {
  schema: "AAK-ORDER-V2",
  preparedAt: "2026-12-10T10:00:00Z",
  order: {
    reference: "CMD-2026-001",
    envelopeIdExpected: " ABC123 ",
    contractSignedAt: "2026-12-09T15:00:00Z",
    termsVersion: "2026-12",
    termsAcceptedAt: "2026-12-09T15:00:00Z"
  },
  company: { legalName: "Exemple SAS", siret: "73282932000074", sector: "Industrie" },
  director: {
    firstName: "Camille",
    lastName: "Martin",
    role: "GERANT",
    roleOther: null,
    email: "camille@example.fr",
    phone: "+33612345678"
  },
  organisation: { employees: 24, sites: [{ name: "Siège", city: "Lyon" }] },
  it: { estimatedWorkstations: 18, management: "MIXTE" },
  activity: "Atelier de fabrication et de pose de menuiseries sur mesure.",
  perceivedRisk: { level: "MODERE", note: "Vigilance sur les accès distants" },
  offer: { product: "CLE-V1", licenseDays: 365 }
};

describe("miroir AAK-ORDER-V2", () => {
  it("normalise l'Envelope ID comme le noyau", () => {
    expect(normalizeEnvelopeId(" AbC123 ")).toBe("abc123");
    expect(normalizeEnvelopeId("abc 123")).toBe("abc 123");
    expect(normalizeEnvelopeId("abc123")).toBe("abc123");
  });

  it("produit un récapitulatif sans champ technique", () => {
    const recap = orderV2Recap(order);
    expect(recap.reference).toBe("CMD-2026-001");
    expect(recap.legalName).toBe("Exemple SAS");
    expect(recap.directorName).toBe("Camille Martin");
    expect(recap.sites).toHaveLength(1);
    expect(recap.perceivedRisk).toBe("MODERE");
    expect(recap.licenseDays).toBe(365);
    expect(Object.keys(recap)).not.toContain("schema");
    expect(Object.keys(recap)).not.toContain("preparedAt");
  });

  it("ne contient aucun champ de paiement ou de secret", () => {
    const text = JSON.stringify(order);
    expect(text).not.toContain("payment");
    expect(text).not.toContain("password");
    expect(text).not.toContain("secret");
  });
});
