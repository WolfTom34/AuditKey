// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CockpitApp } from "./cockpit-app";
import { setLanguage } from "./i18n";
import type { CockpitBridge } from "./bridge";
import { MockBridge } from "./mock-bridge";
import {
  baseProjection,
  demoConfig,
  flush,
  inputValues,
  loadCockpitDocument,
  makeBridge,
  markup,
  resetCockpitDocument,
  setChecked,
  setValue,
  tapChoice,
  tapId,
  visibleText
} from "./test-support/fixtures";
import type { UiEventDto, UiProjectionDto } from "./types";

const PHASES = [
  { number: "01", title: "Préparer" },
  { number: "02", title: "Explorer" },
  { number: "03", title: "Auditer" },
  { number: "04", title: "Restituer" },
  { number: "05", title: "Suivre" }
];

const SECRETS = ["ENV-2026-001", "Dir#2026", "12345678", "EXPORT-SECRET-DEMO"];

function text(id: string): string {
  return document.getElementById(id)?.textContent?.trim() ?? "";
}

function classes(id: string): string[] {
  return Array.from(document.getElementById(id)?.classList ?? []);
}

function stepButtons(): HTMLButtonElement[] {
  return Array.from(document.querySelectorAll<HTMLButtonElement>("#steps .step"));
}

function modalSubmit(): HTMLButtonElement {
  return document.getElementById("secretSubmit") as HTMLButtonElement;
}

/** Fills the isolated modal with a code and validates it. */
async function submitSecretCode(code: string): Promise<void> {
  const field = document.getElementById("secretInput") as HTMLInputElement | null;
  expect(field, "SECRET_UI input must be open").not.toBeNull();
  field!.value = code;
  modalSubmit().click();
  await flush();
}

async function startCockpit(bridge: CockpitBridge): Promise<CockpitApp> {
  const app = new CockpitApp(bridge);
  await app.start();
  await flush();
  return app;
}

/** Opens a mission and walks from activation to the first declaration form. */
async function driveToDeclarations(): Promise<void> {
  await tapId("createMissionBtn");
  await tapChoice("Activer la mission");
  await tapChoice("Passer aux déclarations");
}

/** Walks the whole demo flow to a closed mission. */
async function driveToClosure(): Promise<void> {
  await driveToDeclarations();
  await tapChoice("Enregistrer le risque perçu");
  await tapChoice("Enregistrer la désignation");
  setValue("scopeCidrs", "192.168.1.0/24");
    await tapChoice("Confirmer le périmètre");
  await tapChoice("Saisir le code dirigeant");
  await submitSecretCode("Dir#2026");
  setChecked("infoConfirmed", true);
  await tapChoice("Confirmer l’information");
  await tapChoice("Générer le code auditeur");
  await tapChoice("Afficher le code auditeur");
  expect(text("secretValue")).toBe("12345678");
  modalSubmit().click();
  await flush();
  await tapChoice("Déclarer la remise");
  await tapChoice("Saisir le code auditeur");
  await submitSecretCode("12345678");
  await tapChoice("Préparer le réseau");
  await tapChoice("Approuver le plan réseau");
  await tapChoice("Lancer la phase réseau");
  await tapChoice("Auditer le poste suivant");
  await tapChoice("Préparer le rapport");
  await tapChoice("Soumettre le candidat");
  await tapChoice("Valider le candidat");
  await submitSecretCode("Dir#2026");
  await tapChoice("Préparer les livrables");
  await tapChoice("Publier les livrables");
  await tapChoice("Révéler le secret 60 s");
  expect(text("secretValue")).toBe("EXPORT-SECRET-DEMO");
  modalSubmit().click();
  await flush();
  await tapChoice("Fermer et détruire le secret");
  await tapChoice("Backup B simulée + clôture");
}

beforeEach(() => {
  loadCockpitDocument();
});

afterEach(() => {
  setLanguage("fr");
  resetCockpitDocument();
  vi.restoreAllMocks();
});

describe("CockpitApp — five-phase rail", () => {
  it("renders the five V3 phases before any mission", async () => {
    await startCockpit(makeBridge());

    const steps = stepButtons();
    expect(steps).toHaveLength(5);
    expect(steps.map((step) => step.querySelector(".num")?.textContent)).toEqual(
      PHASES.map((step) => step.number)
    );
    for (const step of PHASES) {
      expect(steps.some((node) => node.textContent?.includes(step.title))).toBe(true);
    }
  });

  it("disables rail navigation while no mission exists", async () => {
    await startCockpit(makeBridge());

    expect(stepButtons().every((step) => step.disabled)).toBe(true);
    expect(text("phaseNo")).toBe("— / 05");
    expect(text("originBadge")).toBe("HORS MISSION");
    expect(document.getElementById("createMissionBtn")).not.toBeNull();
  });

  it("offers the new-mission form with no secret field", async () => {
    await startCockpit(makeBridge());

    expect((document.getElementById("fEnvelope") as HTMLInputElement).value).toBe("ENV-2026-001");
    expect(document.querySelector<HTMLInputElement>("#choices input[type=password]")).toBeNull();
    expect(text("help")).toContain("Aucun secret n’est saisi ici");
  });
});

describe("CockpitApp — order recap", () => {
  it("shows the verified company recap before activation", async () => {
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () =>
          baseProjection({
            orderStatus: "VERIFIED",
            orderRecap: {
              orderId: "TEST-ORDER-0001",
              company: "Menuiserie Durand SAS",
              director: "Paul Durand",
              contractReference: "CTR-TEST-0001",
              documents: 1,
              product: "AAK-V1",
              licenseDays: 365
            }
          })
        )
      })
    );

    expect(text("choices")).toContain("Menuiserie Durand SAS");
    expect(text("choices")).toContain("CTR-TEST-0001");
    expect(text("choices")).toContain("licence 365 j");
  });

  it("shows an explicit unavailable state when the order file is absent", async () => {
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () => baseProjection({ orderStatus: "ABSENT" }))
      })
    );

    expect(text("choices")).toContain("Commande non disponible");
  });

  it("asks for the order password when the order is encrypted", async () => {
    const projection = baseProjection({ orderStatus: "ORDER_PASSPHRASE_REQUIRED" });
    const dispatch = vi.fn(async () => projection);
    const bridge = makeBridge({
      getProjection: vi.fn(async () => projection),
      dispatch,
      promptSecret: vi.fn(async () => ({
        slot: 3,
        generation: 1,
        kind: 7,
        roleTag: 1
      }))
    });
    await startCockpit(bridge);

    expect(text("choices")).toContain("Commande chiffrée");
    expect(text("choices")).toContain("Déverrouiller la commande");
    await tapChoice("Déverrouiller la commande");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage3UnlockOrder",
      orderPassphrase: { slot: 3, generation: 1, kind: 7, roleTag: 1 }
    });
  });

  it("shows the recap and activation after a successful unlock", async () => {
    const verified = baseProjection({
      orderStatus: "VERIFIED",
      orderRecap: {
        orderId: "TEST-ORDER-0001",
        company: "Menuiserie Durand SAS",
        director: "Paul Durand",
        contractReference: "CTR-TEST-0001",
        documents: 1,
        product: "AAK-V1",
        licenseDays: 365
      }
    });
    const bridge = makeBridge({
      getProjection: vi.fn(async () =>
        baseProjection({ orderStatus: "ORDER_PASSPHRASE_REQUIRED" })
      ),
      dispatch: vi.fn(async () => verified),
      promptSecret: vi.fn(async () => ({
        slot: 3,
        generation: 1,
        kind: 7,
        roleTag: 1
      }))
    });
    await startCockpit(bridge);

    await tapChoice("Déverrouiller la commande");
    await flush();

    expect(text("choices")).toContain("Menuiserie Durand SAS");
    expect(text("choices")).toContain("Activer la mission");
    expect(text("choices")).not.toContain("Déverrouiller la commande");
  });

  it("offers the unlock action in a later phase after a restart", async () => {
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () =>
          baseProjection({
            phase: "REPORT",
            orderStatus: "ORDER_PASSPHRASE_REQUIRED"
          })
        )
      })
    );

    expect(text("statusBanners")).toContain("Déverrouiller la commande");
  });

  it("does not offer activation when the AAK identity is missing", async () => {
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () =>
          baseProjection({ orderStatus: "ORDER_IDENTITY_MISSING" })
        )
      })
    );

    expect(text("choices")).toContain("Identité AAK absente");
    expect(text("choices")).not.toContain("Déverrouiller la commande");
    expect(text("choices")).not.toContain("Activer la mission");
  });

  it("shows a decryption failure and allows a retry", async () => {
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () =>
          baseProjection({ orderStatus: "ORDER_DECRYPT_FAILED" })
        )
      })
    );

    expect(text("choices")).toContain("Mot de passe incorrect ou commande altérée");
    expect(text("choices")).toContain("Déverrouiller la commande");
  });

  it("shows the plaintext refusal in production", async () => {
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () =>
          baseProjection({ orderStatus: "ORDER_PLAINTEXT_REFUSED" })
        )
      })
    );

    expect(text("choices")).toContain("Commande en clair refusée en PRODUCTION");
  });
});

describe("CockpitApp — mission creation and activation", () => {
  it("sends the typed configuration to the bridge with numeric free bytes", async () => {
    const bridge = new MockBridge();
    const createMission = vi.spyOn(bridge, "createMission");
    await startCockpit(bridge);

    setValue("fAuditId", demoConfig.auditId);
    setValue("fKeyAId", demoConfig.keyAId);
    setValue("fAssetId", demoConfig.assetId);
    setValue("fKeyADir", "/Volumes/AAK-A");
    setValue("fKeyBDir", "/Volumes/AAK-B");
    setValue("fEnvelope", "  ENV-2026-001  ");
    setValue("fEnvironment", "TEST");
    setValue("fTargetOs", "MACOS");
    setValue("fFreeBytes", "2048");
    await tapId("createMissionBtn");

    expect(createMission).toHaveBeenCalledTimes(1);
    expect(createMission.mock.calls[0]?.[0]).toEqual({
      auditId: demoConfig.auditId,
      keyAId: demoConfig.keyAId,
      assetId: demoConfig.assetId,
      keyADir: "/Volumes/AAK-A",
      keyBDir: "/Volumes/AAK-B",
      envelopeId: "  ENV-2026-001  ",
      environment: "TEST",
      targetOs: "MACOS",
      networkMode: "SIMULATED",
      freeBytes: 2048,
      backupBRealTest: false
    });
  });

  it("renders the mission form in English", async () => {
    setLanguage("en");
    await startCockpit(new MockBridge());
    expect(document.querySelector('label[for="fEnvironment"]')?.textContent).toBe("Environment");
    expect(document.querySelector('label[for="fTargetOs"]')?.textContent).toBe("Target OS");
    expect(document.querySelector('label[for="fNetworkMode"]')?.textContent).toBe("Network");
    expect(document.querySelector('label[for="fKeyADir"]')?.textContent).toBe("Key A folder");
    setLanguage("fr");
  });

  it("asks Alfred for the English block when the interface is in English", async () => {
    setLanguage("en");
    await startCockpit(new MockBridge());
    await tapId("createMissionBtn");
    await flush();
    await flush();
    expect(text("alfredMessage")).toContain("Local demonstration");
    expect(text("alfredNote")).toContain("Important limit");
    setLanguage("fr");
  });

  it("renders the V3 phases and status badges in English", async () => {
    setLanguage("en");
    await startCockpit(new MockBridge());

    await tapId("createMissionBtn");
    await flush();

    expect(stepButtons()[0]?.textContent).toContain("Prepare");
    expect(text("phaseText")).toContain("Order, company");
    expect(text("coverageBadge")).toBe("COVERAGE 0/0");
    setLanguage("fr");
  });

  it("opens on stage 01 with the simulated badge once the mission exists", async () => {
    await startCockpit(new MockBridge());

    await tapId("createMissionBtn");

    expect(text("phaseNo")).toBe("01 / 05");
    expect(text("originBadge")).toBe("Simulé (TEST)");
    expect(stepButtons()).toHaveLength(5);
    expect(stepButtons().filter((step) => step.className.includes("active"))).toHaveLength(1);
    expect(stepButtons()[0]?.className).toContain("active");
    expect(document.getElementById("notices")?.textContent).toContain(
      "Mission de démonstration créée."
    );
  });

  it("activates with the raw Envelope ID and moves to stage 02", async () => {
    const bridge = new MockBridge();
    const dispatch = vi.spyOn(bridge, "dispatch");
    await startCockpit(bridge);
    await tapId("createMissionBtn");

    setValue("activationEnvelope", "  ENV-2026-001  ");
    await tapChoice("Activer la mission");

    expect(dispatch).toHaveBeenCalledWith({
      type: "activate",
      envelopeId: "  ENV-2026-001  "
    });
    expect(text("phaseNo")).toBe("01 / 05");
    expect(text("sessionBadge")).toBe("BOOTSTRAP");
    expect(document.getElementById("activationEnvelope")).toBeNull();
    expect(stepButtons()[0]?.className).toContain("active");
    expect(stepButtons()[1]?.className).not.toContain("active");
  });

  it("keeps the rail explanatory: clicking a stage never navigates or mutates", async () => {
    await startCockpit(new MockBridge());
    await tapId("createMissionBtn");

    stepButtons()[4]?.click();
    await flush();

    expect(text("phaseNo")).toBe("01 / 05");
    expect(text("help")).toContain("Limite : démonstrateur V0 hors-ligne");
  });

  it("shows the host coverage ratio in the status bar", async () => {
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () =>
          baseProjection({
            hostCoverage: {
              numerator: 22,
              denominator: 25,
              scopeIntegrityValid: true,
              thresholdMet: true,
              provenUnfavorableCount: 2
            }
          })
        )
      })
    );

    expect(text("coverageBadge")).toBe("COUVERTURE 22/25");
    expect(classes("coverageBadge")).toContain("real");
  });

  it("changes the Alfred level without mutating mission state", async () => {
    const bridge = makeBridge();
    await startCockpit(bridge);
    await tapId("createMissionBtn");

    const select = document.getElementById("alfredMode") as HTMLSelectElement;
    select.value = "PAS_A_PAS";
    select.dispatchEvent(new Event("change"));
    await flush();

    expect(bridge.askAlfred).toHaveBeenLastCalledWith(expect.any(String), "PAS_A_PAS");
    expect(bridge.dispatch).not.toHaveBeenCalled();
  });

  it("renders a recoverable error when mission creation is refused", async () => {
    const bridge = makeBridge({
      createMission: vi.fn(async () => {
        throw new Error("keyADir: volume not mounted");
      })
    });
    await startCockpit(bridge);

    await tapId("createMissionBtn");

    expect(document.querySelector("#notices .notice.error")?.textContent).toContain(
      "volume not mounted"
    );
    expect(document.getElementById("createMissionBtn")).not.toBeNull();
    expect(stepButtons().every((step) => step.disabled)).toBe(true);
  });

  it("falls back to the new-mission form when the projection cannot be read", async () => {
    const bridge = makeBridge({
      getProjection: vi.fn(async () => {
        throw new Error("orchestrator state is poisoned");
      })
    });

    await startCockpit(bridge);

    expect(document.querySelector("#notices .notice.error")?.textContent).toContain("poisoned");
    expect(document.getElementById("createMissionBtn")).not.toBeNull();
  });
});

describe("CockpitApp — declarations order and secret isolation", () => {
  it("enforces the D01 → D07 order one decision at a time", async () => {
    await startCockpit(new MockBridge());
    await driveToDeclarations();

    const firstLabels = Array.from(
      document.querySelectorAll<HTMLButtonElement>("#choices button")
    ).map((button) => button.textContent);
    expect(firstLabels).toContain("Enregistrer le risque perçu");
    expect(firstLabels).not.toContain("Enregistrer la désignation");
    expect(text("question")).toContain("risque perçu");
    expect(text("question")).not.toContain("D01");

    await tapChoice("Enregistrer le risque perçu");

    expect(text("question")).toContain("audit opérationnel");
    expect(text("question")).not.toContain("périmètre");
    expect(document.querySelector("#choices .timeline .ok")?.textContent).toContain("Risque perçu");
  });

  it("hides internal declaration codes by default and reveals them in details mode", async () => {
    await startCockpit(new MockBridge());
    await driveToDeclarations();

    expect(visibleText()).not.toMatch(/\bD0[1-7]\b/);
    expect(text("question")).toContain("risque perçu");
    expect(document.getElementById("detailsBtn")?.getAttribute("aria-pressed")).toBe("false");

    await tapId("detailsBtn");
    expect(visibleText()).toContain("D01");
    expect(text("detailsBtn")).toBe("Masquer les détails");
    expect(document.getElementById("detailsBtn")?.getAttribute("aria-pressed")).toBe("true");

    await tapId("detailsBtn");
    expect(visibleText()).not.toMatch(/\bD0[1-7]\b/);
    expect(text("detailsBtn")).toBe("Détails");
    expect(document.getElementById("detailsBtn")?.getAttribute("aria-pressed")).toBe("false");
  });

  it("stages the director code through SECRET_UI and keeps it out of the DOM", async () => {
    await startCockpit(new MockBridge());
    await driveToDeclarations();
    await tapChoice("Enregistrer le risque perçu");
    await tapChoice("Enregistrer la désignation");
    setValue("scopeCidrs", "192.168.1.0/24");
    await tapChoice("Confirmer le périmètre");

    await tapChoice("Saisir le code dirigeant");
    expect(classes("secretModal")).not.toContain("hidden");
    await submitSecretCode("Dir#2026");

    expect(text("sessionBadge")).toBe("DIRECTOR");
    expect(classes("secretModal")).toContain("hidden");
    expect(text("secretBody")).toBe("");
    expect(markup()).not.toContain("Dir#2026");
    expect(visibleText()).not.toContain("Dir#2026");
    expect(inputValues().join("|")).not.toContain("Dir#2026");
  });

  it("never displays the auditor code outside SECRET_UI", async () => {
    await startCockpit(new MockBridge());
    await driveToDeclarations();
    await tapChoice("Enregistrer le risque perçu");
    await tapChoice("Enregistrer la désignation");
    setValue("scopeCidrs", "192.168.1.0/24");
    await tapChoice("Confirmer le périmètre");
    await tapChoice("Saisir le code dirigeant");
    await submitSecretCode("Dir#2026");
    setChecked("infoConfirmed", true);
    await tapChoice("Confirmer l’information");
    await tapChoice("Générer le code auditeur");

    expect(markup()).not.toContain("12345678");

    await tapChoice("Afficher le code auditeur");
    expect(text("secretValue")).toBe("12345678");
    modalSubmit().click();
    await flush();

    expect(markup()).not.toContain("12345678");
    expect(text("secretBody")).toBe("");
  });
});

describe("CockpitApp — notice escaping", () => {
  it("escapes bridge error text instead of injecting markup", async () => {
    const bridge = makeBridge({
      dispatch: vi.fn(async () => {
        throw new Error('<img src=x onerror="alert(1)"> injection');
      })
    });
    await startCockpit(bridge);
    await tapId("createMissionBtn");

    await tapChoice("Activer la mission");

    expect(document.querySelector("#notices img")).toBeNull();
    expect(document.querySelector("#notices .notice.error")?.textContent).toContain(
      '<img src=x onerror="alert(1)"> injection'
    );
  });
});

describe("CockpitApp — locked session", () => {
  it("offers only the director unlock and no business action", async () => {
    const locked = baseProjection({
      phase: "REPORT",
      routeStage: 8,
      actor: "AUDITOR",
      sessionLocked: true,
      stage5Completed: true,
      reportState: "VALIDATED",
      step8State: "DELIVERABLES"
    });
    await startCockpit(makeBridge({ getProjection: vi.fn(async () => locked) }));

    expect(text("sessionBadge")).toBe("SESSION VERROUILLÉE");
    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).toEqual(["Saisir le code dirigeant"]);
    expect(text("question")).toContain("code dirigeant");
    expect(text("help")).toContain("Le code auditeur ne déverrouille jamais");
  });
});

describe("CockpitApp — interrupted dispatch", () => {
  it("blocks every action until the durable intent is reconciled", async () => {
    let current = baseProjection({
      phase: "DECLARATIONS",
      routeStage: 5,
      actor: "DIRECTOR",
      stage5D04Done: true,
      directorSessionActive: true,
      recoveryRequired: true,
      recoveryIntentId: 42
    });
    const dispatch = vi.fn(async (event: UiEventDto) => {
      if (event.type === "reconcileDispatch") {
        current = { ...current, recoveryRequired: false, recoveryIntentId: null };
      }
      return current;
    });
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => current), dispatch })
    );

    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).toEqual(["Réconcilier l’interruption"]);
    expect(text("help")).toContain("aucun rejeu automatique");
    expect(text("trace")).toContain("42");

    await tapChoice("Réconcilier l’interruption");
    expect(dispatch).toHaveBeenCalledWith({ type: "reconcileDispatch" });
    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).not.toContain("Réconcilier l’interruption");
  });
});

describe("CockpitApp — mission reopen", () => {
  it("requires an explicit Director code when no secret was restored", async () => {
    const reopened = baseProjection({
      phase: "DECLARATIONS",
      routeStage: 5,
      actor: "NONE",
      stage5D01Done: true,
      stage5D02Done: true,
      stage5D03Done: true,
      stage5D04Done: true
    });
    const dispatch = vi.fn(async () => baseProjection({ ...reopened, actor: "DIRECTOR" }));
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => reopened), dispatch })
    );

    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).toEqual(["Reprendre la session dirigeant"]);

    await tapChoice("Reprendre la session dirigeant");
    await submitSecretCode("Dir#2026");

    expect(dispatch).toHaveBeenCalledWith({
      type: "resumeDirector",
      directorSecret: expect.anything()
    });
  });

  it("requires both roles before Stage 8 validation", async () => {
    let current = baseProjection({
      phase: "REPORT",
      routeStage: 8,
      actor: "NONE",
      stage5Completed: true,
      stage5D04Done: true,
      stage5D07Done: true,
      auditorResumeAvailable: true,
      reportState: "AWAITING_DIRECTOR_VALIDATION",
      step8State: "DIRECTOR_DECISION"
    });
    const dispatch = vi.fn(async (event: UiEventDto) => {
      if (event.type === "resumeDirector") {
        current = { ...current, actor: "DIRECTOR", directorSessionActive: true };
      }
      if (event.type === "resumeAuditor") {
        current = { ...current, actor: "AUDITOR", auditorSessionActive: true };
      }
      return current;
    });
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => current), dispatch })
    );

    const buttons = (): string[] =>
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent ?? ""
      );
    expect(buttons()).toEqual([
      "Reprendre la session dirigeant",
      "Reprendre la session auditeur"
    ]);

    await tapChoice("Reprendre la session dirigeant");
    await submitSecretCode("Dir#2026");
    expect(buttons()).toEqual(["Reprendre la session auditeur"]);

    await tapChoice("Reprendre la session auditeur");
    await submitSecretCode("12345678");
    expect(buttons()).toContain("Valider le candidat");
  });

  it("offers a renewal when the Auditor code was lost before handover", async () => {
    let current = baseProjection({
      phase: "DECLARATIONS",
      routeStage: 5,
      actor: "DIRECTOR",
      stage5D01Done: true,
      stage5D02Done: true,
      stage5D03Done: true,
      stage5D04Done: true,
      stage5D05Done: true,
      stage5D06Issued: true,
      stage5D06HandedOver: false,
      stage5D07Done: false,
      directorSessionActive: true,
      handoverPending: false,
      auditorRenewalRequired: true
    });
    const dispatch = vi.fn(async (event: UiEventDto) => {
      if (event.type === "stage5D06IssueAuditor") {
        current = {
          ...current,
          handoverPending: true,
          auditorRenewalRequired: false
        };
      }
      return current;
    });
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => current), dispatch })
    );

    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).toEqual(["Déclarer la remise", "Renouveler le code auditeur"]);

    await tapChoice("Renouveler le code auditeur");
    await submitSecretCode("Dir#2026");
    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).toEqual(["Déclarer la remise", "Afficher le code auditeur"]);
  });

  it("renews an expired Auditor code after a Director re-authentication", async () => {
    let current = baseProjection({
      phase: "NETWORK",
      routeStage: 6,
      actor: "NONE",
      stage5Completed: true,
      stage5D04Done: true,
      stage5D07Done: true,
      directorSessionActive: false,
      auditorSessionActive: false,
      auditorResumeAvailable: false,
      auditorCodeExpired: true,
      auditorRenewalRequired: true
    });
    const dispatch = vi.fn(async (event: UiEventDto) => {
      if (event.type === "resumeDirector") {
        current = { ...current, actor: "DIRECTOR", directorSessionActive: true };
      }
      if (event.type === "stage5D06IssueAuditor") {
        current = {
          ...current,
          stage5D06Issued: true,
          stage5D06HandedOver: false,
          stage5D07Done: false,
          handoverPending: true,
          auditorCodeExpired: false,
          auditorRenewalRequired: false
        };
      }
      return current;
    });
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => current), dispatch })
    );

    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).toEqual(["Reprendre la session dirigeant"]);

    await tapChoice("Reprendre la session dirigeant");
    await submitSecretCode("Dir#2026");
    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).toContain("Renouveler le code auditeur");

    await tapChoice("Renouveler le code auditeur");
    await submitSecretCode("Dir#2026");
    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).toEqual(["Afficher le code auditeur", "Déclarer la remise"]);
  });

  it("offers the Auditor resume only after D07 was confirmed", async () => {
    const reopened = baseProjection({
      phase: "NETWORK",
      routeStage: 6,
      actor: "NONE",
      stage5Completed: true,
      stage5D04Done: true,
      stage5D07Done: true,
      auditorResumeAvailable: true
    });
    const dispatch = vi.fn(async () => baseProjection({ ...reopened, actor: "AUDITOR" }));
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => reopened), dispatch })
    );

    expect(
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent
      )
    ).toEqual(["Reprendre la session auditeur"]);

    await tapChoice("Reprendre la session auditeur");
    await submitSecretCode("12345678");

    expect(dispatch).toHaveBeenCalledWith({
      type: "resumeAuditor",
      auditorSecret: expect.anything()
    });
  });
});

describe("CockpitApp — capability manifest", () => {
  it("opens the H01..H26 matrix from the bridge on demand", async () => {
    await startCockpit(new MockBridge());

    await tapId("capabilityBtn");

    expect(classes("capabilityDrawer")).not.toContain("hidden");
    const rows = document.querySelectorAll("#capabilityBody tbody tr");
    expect(rows).toHaveLength(26);
    expect(rows[0]?.textContent).toContain("H01");
    expect(rows[1]?.textContent).toContain("SPECIFIED_NOT_DELIVERED");
    expect(document.getElementById("capabilityBody")?.textContent).toContain(
      "Manifeste en mode TEST."
    );
  });
});

describe("CockpitApp — keyboard and ARIA", () => {
  it("marks the active phase and the selected map node", async () => {
    await startCockpit(new MockBridge());
    await tapId("createMissionBtn");

    expect(stepButtons()[0]?.getAttribute("aria-current")).toBe("step");
    expect(stepButtons()[1]?.getAttribute("aria-current")).toBeNull();

    const network = document.querySelector<HTMLButtonElement>('.story-node[data-node="network"]');
    const scope = document.querySelector<HTMLButtonElement>('.story-node[data-node="scope"]');
    network?.click();
    expect(network?.getAttribute("aria-pressed")).toBe("true");
    expect(scope?.getAttribute("aria-pressed")).toBe("false");
  });

  it("exposes the map toggle state and announces errors", async () => {
    const bridge = makeBridge({
      createMission: vi.fn(async () => {
        throw new Error("volume not mounted");
      })
    });
    await startCockpit(bridge);

    const toggle = document.getElementById("toggleMap") as HTMLButtonElement;
    expect(toggle.getAttribute("aria-pressed")).toBe("false");
    toggle.click();
    expect(toggle.getAttribute("aria-pressed")).toBe("true");

    await tapId("createMissionBtn");
    const error = document.querySelector("#notices .notice.error");
    expect(error?.getAttribute("role")).toBe("alert");
    expect(error?.getAttribute("aria-atomic")).toBe("true");
  });

  it("moves focus into the capability drawer and restores it on close", async () => {
    await startCockpit(new MockBridge());
    const trigger = document.getElementById("capabilityBtn") as HTMLButtonElement;
    trigger.focus();

    await tapId("capabilityBtn");
    expect(classes("capabilityDrawer")).not.toContain("hidden");
    expect(document.activeElement?.id).toBe("capabilityClose");

    (document.getElementById("capabilityClose") as HTMLButtonElement).click();
    expect(classes("capabilityDrawer")).toContain("hidden");
    expect(document.activeElement).toBe(trigger);
  });
});

describe("CockpitApp — status banners", () => {
  it("surfaces recovery, coverage, reserves, H26 and policy status", async () => {
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () =>
          baseProjection({
            recoveryRequired: true,
            hostOnlyPath: true,
            h26DeclarationPresent: true,
            hostIncluded: 1,
            closureReserves: [801],
            hostCoverage: {
              numerator: 10,
              denominator: 25,
              scopeIntegrityValid: true,
              thresholdMet: false,
              provenUnfavorableCount: 1
            }
          })
        )
      })
    );

    const labels = Array.from(
      document.querySelectorAll("#statusBanners .status-chip")
    ).map((node) => node.textContent?.trim());
    expect(labels).toContain("RÉCONCILIATION REQUISE");
    expect(labels).toContain("POSTE SEUL — RÉSERVE RÉSEAU");
    expect(labels).toContain("SEUIL 70 % NON ATTEINT");
    expect(labels).toContain("RÉSERVES 1");
    expect(labels).toContain("TEST DE RESTAURATION DÉCLARATIF — SANS VERDICT");
    expect(labels).toContain("PROFIL DE COMPLÉTUDE NON ARBITRÉ");
  });

  it("keeps the banner area empty for a nominal empty mission", async () => {
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => baseProjection()) })
    );

    expect(document.querySelectorAll("#statusBanners .status-chip")).toHaveLength(0);
  });
});

describe("CockpitApp — parc map", () => {
  it("renders rooms and devices with their states", async () => {
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () =>
          baseProjection({
            phase: "NETWORK",
            routeStage: 6,
            parc: {
              rooms: [{ id: 1, name: "Salon", order: 1 }],
              devices: [
                {
                  id: 1,
                  roomId: 1,
                  label: "TV",
                  assetId: null,
                  ipv4: "192.168.1.10",
                  mac: null,
                  serial: null,
                  source: "DECLARED",
                  state: "DECLARED",
                  exclusionReason: null
                },
                {
                  id: 2,
                  roomId: 1,
                  label: "AP",
                  assetId: null,
                  ipv4: "192.168.1.2",
                  mac: null,
                  serial: null,
                  source: "OBSERVED",
                  state: "TO_QUALIFY",
                  exclusionReason: null
                }
              ]
            }
          })
        )
      })
    );

    expect(text("choices")).toContain("Salon");
    expect(text("choices")).toContain("TV");
    expect(text("choices")).toContain("Déclaré");
    expect(text("choices")).toContain("À qualifier");
  });

  it("records a per-host decision with the host slot", async () => {
    const current = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      hostIncluded: 1,
      hostSessions: [
        {
          slot: 0,
          assetId: "11".repeat(16),
          displayName: "Poste A",
          state: "CLOSED",
          status: "UNDETERMINED",
          recordLen: 26,
              reviewMask: 0
        }
      ],
      findings: [
        {
          hostAssetId: "11".repeat(16),
          module: 2,
          ruleId: 105,
          controlCode: 5,
          priorityCode: 1,
          covered: true,
          unfavorable: true
        }
      ]
    });
    const bridge = makeBridge({
      getProjection: vi.fn(async () => current),
      dispatch: vi.fn(async () => current)
    });
    const dispatch = vi.spyOn(bridge, "dispatch");
    await startCockpit(bridge);

    expect(text("choices")).toContain("Bilan de Poste A");
    expect(text("choices")).toContain("Module 2");
    (document.querySelector('[data-host-decision="FIX_NOW"]') as HTMLButtonElement).click();
    await flush();

    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7RecordDecision",
      slot: 0,
      ruleId: 105,
      decision: "FIX_NOW",
      justification: undefined
    });

    (document.querySelector("[data-review-module]") as HTMLButtonElement).click();
    await flush();
    expect(dispatch).toHaveBeenCalledWith({ type: "stage7ReviewModule", slot: 0, module: 0 });

    (document.querySelector("[data-alfred-rule]") as HTMLButtonElement).click();
    expect(text("alfredMessage")).toContain("Alfred explique le constat");
  });

  it("dispatches room, device and confirmation actions", async () => {
    const current = baseProjection({
      phase: "NETWORK",
      routeStage: 6,
      parc: {
        rooms: [{ id: 1, name: "Salon", order: 1 }],
        devices: [
          {
            id: 1,
            roomId: 1,
            label: "TV",
            assetId: null,
            ipv4: null,
            mac: null,
            serial: null,
            source: "DECLARED",
            state: "DECLARED",
            exclusionReason: null
          }
        ]
      }
    });
    const bridge = makeBridge({
      getProjection: vi.fn(async () => current),
      dispatch: vi.fn(async () => current)
    });
    const dispatch = vi.spyOn(bridge, "dispatch");
    await startCockpit(bridge);

    setValue("parcRoomName", "Bureau");
    await tapId("parcAddRoomBtn");
    expect(dispatch).toHaveBeenCalledWith({ type: "stage6AddRoom", name: "Bureau" });

    setValue("parcDeviceRoom", "1");
    setValue("parcDeviceLabel", "AP");
    await tapId("parcAddDeviceBtn");
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage6AddDeclaredDevice",
      roomId: 1,
      label: "AP",
      deviceType: "UNKNOWN",
      ipv4: undefined,
      mac: undefined,
      serial: undefined
    });

    (document.querySelector('.parc-action[data-parc-action="confirm"]') as HTMLButtonElement).click();
    await flush();
    expect(dispatch).toHaveBeenCalledWith({ type: "stage6ConfirmParcDevice", deviceId: 1 });
  });

  it("replaces window.prompt with an accessible inline edit", async () => {
    const current = baseProjection({
      phase: "NETWORK",
      routeStage: 6,
      parc: {
        rooms: [{ id: 1, name: "Salon", order: 1 }],
        devices: [
          {
            id: 1,
            roomId: 1,
            label: "TV",
            assetId: null,
            ipv4: null,
            mac: null,
            serial: null,
            source: "DECLARED",
            state: "DECLARED",
            exclusionReason: null
          }
        ]
      }
    });
    const bridge = makeBridge({
      getProjection: vi.fn(async () => current),
      dispatch: vi.fn(async () => current)
    });
    const dispatch = vi.spyOn(bridge, "dispatch");
    await startCockpit(bridge);

    (document.querySelector('.parc-action[data-parc-action="rename"]') as HTMLButtonElement).click();
    const renameForm = document.querySelector(".parc-inline-edit") as HTMLFormElement;
    expect(renameForm).not.toBeNull();
    const renameInput = renameForm.querySelector("input") as HTMLInputElement;
    expect(renameInput.getAttribute("placeholder")).toBe("Nouveau nom");
    renameInput.value = "TV salon";
    renameForm.dispatchEvent(new Event("submit", { cancelable: true, bubbles: true }));
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage6RenameParcDevice",
      deviceId: 1,
      label: "TV salon"
    });

    (document.querySelector('.parc-action[data-parc-action="exclude"]') as HTMLButtonElement).click();
    const excludeForm = document.querySelector(".parc-inline-edit") as HTMLFormElement;
    const excludeInput = excludeForm.querySelector("input") as HTMLInputElement;
    excludeInput.value = "";
    excludeForm.dispatchEvent(new Event("submit", { cancelable: true, bubbles: true }));
    await flush();
    expect(dispatch).not.toHaveBeenCalledWith(
      expect.objectContaining({ type: "stage6ExcludeParcDevice" })
    );
    expect(text("notices")).toContain("Saisie vide.");
  });
});

describe("CockpitApp — multi-host", () => {
  it("renders host sessions and includes a new host", async () => {
    const bridge = makeBridge({
      getProjection: vi.fn(async () =>
        baseProjection({
          phase: "HOSTS",
          routeStage: 7,
          hostIncluded: 2,
          hostSessions: [
            {
              slot: 0,
              assetId: "11".repeat(16),
              displayName: "Poste A",
              state: "CLOSED",
              status: "UNDETERMINED",
              recordLen: 26,
              reviewMask: 0,
              identityVerified: true
            },
            {
              slot: 1,
              assetId: "22".repeat(16),
              displayName: "Poste B",
              state: "INCLUDED",
              status: "UNDETERMINED",
              recordLen: 0,
              reviewMask: 0,
              identityVerified: false
            }
          ]
        })
      )
    });
    const dispatch = vi.spyOn(bridge, "dispatch");
    await startCockpit(bridge);

    expect(text("choices")).toContain("Poste A");
    expect(text("choices")).toContain("Poste B");
    expect(text("choices")).toContain("Identité vérifiée");
    expect(text("choices")).toContain("Identité à confirmer");
    expect(text("choices")).toContain("À terminer — profil non arbitré");

    setValue("hostAssetId", "33".repeat(16));
    setValue("hostDisplayName", "Poste C");
    setValue("hostHostname", "poste-c");
    setValue("hostHardwareId", "hw-c");
    await tapId("includeHostBtn");

    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7IncludeHost",
      assetId: "33".repeat(16),
      displayName: "Poste C",
      hostname: "poste-c",
      hardwareId: "hw-c"
    });
  });
});

describe("CockpitApp — internal report reader", () => {
  it("opens the isolated reader window after publication", async () => {
    const openReportReader = vi.fn(async () => undefined);
    const projection = baseProjection({
      phase: "REPORT",
      reportState: "VALIDATED",
      step8State: "SECRET_REMITTANCE_PENDING",
      exportState: "PUBLISHED_VERIFIED"
    });
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () => projection),
        openReportReader
      })
    );

    await tapChoice("Consulter le rapport interne");
    await flush();

    expect(openReportReader).toHaveBeenCalledTimes(1);
    expect(text("trace")).toContain("fenêtre isolée");
  });
});

describe("CockpitApp — report presentation", () => {
  it("renders the nine report sections in preview", async () => {
    const sections = Array.from({ length: 9 }, (_, index) => ({
      id: `s${index}`,
      title: `Section ${index + 1}`,
      lines: [`Ligne ${index + 1}`]
    }));
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () =>
          baseProjection({
            phase: "REPORT",
            routeStage: 8,
            reportState: "NOT_PREPARED",
            reportSections: sections
          })
        )
      })
    );

    expect(document.querySelectorAll(".report-section")).toHaveLength(9);
    expect(text("choices")).toContain("Section 9");
    expect(text("choices")).toContain("Ligne 9");
  });
});

describe("CockpitApp — report and closure", () => {
  it("shows the persisted closure record and its gate progress", async () => {
    const current = baseProjection({
      phase: "CLOSED",
      routeStage: 8,
      step8State: "CLOSED",
      closureProfile: "DEMO",
      closureRecordPresent: true,
      closureGates: [
        { gate: "REPORT_VALIDATED", status: "PASSED", detailCode: 0 },
        { gate: "F1_MAC_OS_PASSED", status: "DEFERRED", detailCode: 801 }
      ],
      closureReserves: [801]
    });
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => current) })
    );

    expect(text("nodeClosure")).toContain("Clôturée");
    expect(text("nodeClosure")).toContain("1/2");
  });

  it("walks phases 01 → 04 and closes without leaking any identifier or code", async () => {
    await startCockpit(new MockBridge());

    await driveToClosure();

    expect(text("phaseNo")).toBe("04 / 05");
    expect(text("mapTitle")).toBe("Mission close — lecture seule");
    expect(text("mapText")).toContain("Aucune mutation");
    expect(text("terminalState")).toBe("Close");
    expect(text("question")).toContain("close");
    expect(text("help")).toContain("Le suivi interactif post-audit (étape 9) est hors V1.");
    expect(text("nodeClosure")).toContain("Simulé");
    expect(classes("secretModal")).toContain("hidden");
    expect(text("secretBody")).toBe("");
    expect(document.querySelectorAll("#choices button")).toHaveLength(0);

    expect(stepButtons()).toHaveLength(5);
    expect(stepButtons().filter((step) => step.className.includes("done"))).toHaveLength(3);
    expect(stepButtons()[3]?.className).toContain("active");
    expect(stepButtons()[3]?.textContent).toContain("Restituer");
  });

  it("leaves no mission identifier, code or export secret in the closed DOM", async () => {
    await startCockpit(new MockBridge());

    await driveToClosure();

    const dom = `${markup()}\n${visibleText()}\n${inputValues().join("\n")}`;
    for (const secret of SECRETS) {
      expect(dom).not.toContain(secret);
    }
  });

  it("degrades gracefully when the export secret was already consumed", async () => {
    await startCockpit(new MockBridge());
    await driveToDeclarations();
    await tapChoice("Enregistrer le risque perçu");
    await tapChoice("Enregistrer la désignation");
    setValue("scopeCidrs", "192.168.1.0/24");
    await tapChoice("Confirmer le périmètre");
    await tapChoice("Saisir le code dirigeant");
    await submitSecretCode("Dir#2026");
    setChecked("infoConfirmed", true);
    await tapChoice("Confirmer l’information");
    await tapChoice("Générer le code auditeur");
    await tapChoice("Déclarer la remise");
    await tapChoice("Saisir le code auditeur");
    await submitSecretCode("12345678");
    await tapChoice("Préparer le réseau");
    await tapChoice("Approuver le plan réseau");
    await tapChoice("Lancer la phase réseau");
    await tapChoice("Auditer le poste suivant");
    await tapChoice("Préparer le rapport");
    await tapChoice("Soumettre le candidat");
    await tapChoice("Valider le candidat");
    await submitSecretCode("Dir#2026");
    await tapChoice("Préparer les livrables");
    await tapChoice("Publier les livrables");
    await tapChoice("Révéler le secret 60 s");
    modalSubmit().click();
    await flush();

    await tapChoice("Afficher le secret");
    await flush();
    expect(text("secretBody")).toContain("Secret indisponible");
    expect(markup()).not.toContain("EXPORT-SECRET-DEMO");
    modalSubmit().click();
    await flush();
    await tapChoice("Afficher le secret");
    await flush();
    expect(text("secretBody")).toContain("Secret indisponible");
    modalSubmit().click();
    await flush();

    await tapChoice("Fermer et détruire le secret");
    await flush();
    expect(classes("secretModal")).toContain("hidden");
    expect(markup()).not.toContain("EXPORT-SECRET-DEMO");
  });

  it("requires and submits the attributed H26 declaration before the baseline", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true
    });
    const dispatch = vi.fn(async () => projection);
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () => projection),
        dispatch
      })
    );

    expect(document.getElementById("h26BackupRef")).not.toBeNull();
    setValue("h26BackupRef", "Backup TEST");
    setValue("h26TestDate", "2026-11-10");
    setValue("h26Result", "Succès déclaré");
    setValue("h26Scope", "Jeu de données TEST");
    await tapId("h26SubmitBtn");
    await flush();

    expect(dispatch).toHaveBeenCalledWith(
      expect.objectContaining({
        type: "stage7SubmitH26Declaration",
        backupRef: "Backup TEST",
        testDateUtcS: Math.floor(Date.UTC(2026, 10, 10) / 1000),
        result: "Succès déclaré",
        scope: "Jeu de données TEST"
      })
    );
  });

  it("offers the M01 update check before the baseline and shows its result", async () => {
    let current = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      h26DeclarationTestDateUtcS: 1_700_000_000,
      h26DeclarationDeclaredAtUtcS: 1_700_000_100,
      h26DeclarationDigest: "ab".repeat(32),
      updateCheckPerformed: false
    });
    const dispatch = vi.fn(async (event: UiEventDto) => {
      if (event.type === "stage7CheckUpdates") {
        current = {
          ...current,
          updateCheckPerformed: true,
          updateCheckStatus: "UPDATES_AVAILABLE",
          updateCheckCount: 2,
          updateCheckSource: "APPLE_SOFTWARE_UPDATE"
        };
      }
      return current;
    });
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => current), dispatch })
    );

    const labels = (): string[] =>
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent ?? ""
      );
    expect(labels()).toContain("Vérifier les mises à jour");
    await tapChoice("Vérifier les mises à jour");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({ type: "stage7CheckUpdates" });
    expect(text("trace")).toContain("UPDATES_AVAILABLE");
    expect(text("trace")).toContain("2");
    expect(labels()).not.toContain("Vérifier les mises à jour");
  });

  it("does not re-open the H26 form once the declaration is recorded", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      h26DeclarationTestDateUtcS: 1_700_000_000,
      h26DeclarationDeclaredAtUtcS: 1_700_000_100,
      h26DeclarationDigest: "ab".repeat(32)
    });
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => projection) })
    );

    expect(document.getElementById("h26BackupRef")).toBeNull();
    expect(text("help")).toContain("aucune restauration");
    expect(text("trace")).toContain("Déclaratif sans verdict");
  });

  it("renders the nine guided AM procedures without an execution path", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      hostIncluded: 1
    });
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => projection), dispatch: vi.fn(async () => projection) })
    );

    const cards = document.querySelectorAll("[data-am-id]");
    expect(cards.length).toBe(10);
    const ids = Array.from(cards).map((card) => card.getAttribute("data-am-id"));
    for (const id of ["REM08", "REM10", "REM13", "REM15", "REM18", "REM23", "REM24", "REM25", "REM26", "REM27"]) {
      expect(ids).toContain(id);
    }
    const guidance = document.querySelector(".am-guidance");
    expect(guidance).not.toBeNull();
    expect(guidance?.querySelector("button")).toBeNull();
  });

  it("reveals the BitLocker recovery key once without dispatching", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      hostIncluded: 1,
      recoveryKeyPending: true
    });
    const dispatch = vi.fn(async () => projection);
    const readRecoveryKey = vi.fn(async () =>
      new TextEncoder().encode("123456-789012-345678-901234-567890-123456-789012-345678")
    );
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => projection), dispatch, readRecoveryKey })
    );
    await tapId("recoveryKeyBtn");
    await flush();
    expect(readRecoveryKey).toHaveBeenCalledTimes(1);
    expect(text("recoveryKeyValue")).toContain("123456-789012");
    document.getElementById("choices")!.innerHTML = "";
    expect(text("recoveryKeyValue")).toContain("123456-789012");
    expect(dispatch).not.toHaveBeenCalled();
  });

  it("proposes REM01, REM04 and REM06 with the expected targets", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      hostIncluded: 1
    });
    const dispatch = vi.fn(async () => projection);
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => projection), dispatch })
    );

    expect(document.getElementById("ecRemediation")).not.toBeNull();
    setValue("ecRemediation", "4");
    setValue("ecSid", "S-1-5-21-1-2-3-501");
    await tapChoice("Proposer l’EC");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEc",
      remediation: 4,
      sid: "S-1-5-21-1-2-3-501"
    });

    setValue("ecRemediation", "6");
    setValue("ecRule", "Pare-feu invite");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEc",
      remediation: 6,
      ruleName: "Pare-feu invite"
    });

    setValue("ecRemediation", "1");
    setValue("ecProfile", "PUBLIC");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEc",
      remediation: 1,
      profile: "PUBLIC"
    });
  });

  it("proposes typed targets for REM11, REM12, REM14, REM16, REM17 and REM19", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      hostIncluded: 1
    });
    const dispatch = vi.fn(async () => projection);
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => projection), dispatch })
    );

    setValue("ecRemediation", "11");
    setValue("ecAccount", "Ops Admin");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 11,
      target: { kind: 12, accountName: "Ops Admin" }
    });

    setValue("ecRemediation", "12");
    setValue("ecShare", "Projets");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 12,
      target: { kind: 13, shareName: "Projets" }
    });

    setValue("ecRemediation", "14");
    setValue("ecService", "2");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 14,
      target: { kind: 14, service: 2 }
    });

    setValue("ecRemediation", "16");
    setValue("ecProtocol", "4");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 16,
      target: { kind: 15, protocol: 4 }
    });

    setValue("ecRemediation", "17");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 17,
      target: { kind: 16 }
    });

    setValue("ecRemediation", "19");
    setValue("ecPolicy", "2");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 19,
      target: { kind: 17, policy: 2 }
    });
  });

  it("proposes package targets for REM07 and REM22", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      hostIncluded: 1
    });
    const dispatch = vi.fn(async () => projection);
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => projection), dispatch })
    );

    setValue("ecRemediation", "7");
    setValue("ecPackageRef", "upd-1");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 7,
      target: { kind: 10, packageRef: "upd-1" }
    });

    setValue("ecRemediation", "22");
    setValue("ecPackageRef", "av-1");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 22,
      target: { kind: 20, packageRef: "av-1" }
    });

    setValue("ecRemediation", "7");
    setValue("ecPackageRef", "../evil");
    await tapId("ecProposeBtn");
    await flush();
    expect(text("notices")).toContain("Référence paquet invalide");
  });

  it("blocks built-in admin and system share targets before dispatch", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      hostIncluded: 1
    });
    const dispatch = vi.fn(async () => projection);
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => projection), dispatch })
    );

    setValue("ecRemediation", "11");
    setValue("ecAccount", "Administrator");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).not.toHaveBeenCalled();
    expect(text("notices")).toContain("Compte REM11 invalide");

    setValue("ecRemediation", "12");
    setValue("ecShare", "C$");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).not.toHaveBeenCalled();
    expect(text("notices")).toContain("Partage REM12 invalide");
  });

  it("proposes REM03, REM20 and REM21 typed targets and REM05 legacy", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      hostIncluded: 1
    });
    const dispatch = vi.fn(async () => projection);
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => projection), dispatch })
    );

    setValue("ecRemediation", "3");
    setValue("ecSessionAccount", "auditor");
    setValue("ecTimeout", "600");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 3,
      target: { kind: 5, account: "auditor", timeoutS: 600 }
    });

    setValue("ecRemediation", "5");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({ type: "stage7ProposeEc", remediation: 5 });

    setValue("ecRemediation", "9");
    setValue("ecVolume", "C:");
    setChecked("ecIrreversibleConsent", true);
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 9,
      target: { kind: 11, volumeRef: "C:" }
    });

    setValue("ecRemediation", "20");
    setValue("ecBrowser", "1");
    setValue("ecBrowserProfile", "Default");
    setValue("ecExtension", "a".repeat(32));
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 20,
      target: { kind: 18, browser: 1, browserProfile: "Default", extensionId: "a".repeat(32) }
    });

    setValue("ecRemediation", "20");
    setValue("ecBrowser", "3");
    setValue("ecBrowserProfile", "Default");
    setValue("ecExtension", "uBlock0@raymondhill.net");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 20,
      target: {
        kind: 18,
        browser: 3,
        browserProfile: "Default",
        extensionId: "uBlock0@raymondhill.net"
      }
    });

    setValue("ecRemediation", "21");
    setValue("ecBackupTarget", "backup-1");
    await tapId("ecProposeBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage7ProposeEcTarget",
      remediation: 21,
      target: { kind: 19, targetRef: "backup-1" }
    });
  });

  it("blocks REM04 without a valid SID and REM06 without a safe rule name", async () => {
    const projection = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      hostIncluded: 1
    });
    const dispatch = vi.fn(async () => projection);
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => projection), dispatch })
    );

    setValue("ecRemediation", "4");
    setValue("ecSid", "invite");
    await tapChoice("Proposer l’EC");
    await flush();
    expect(dispatch).not.toHaveBeenCalled();
    expect(text("notices")).toContain("SID REM04 invalide");

    setValue("ecRemediation", "6");
    setValue("ecRule", "règle'; Remove-Item C:\\");
    await tapChoice("Proposer l’EC");
    await flush();
    expect(dispatch).not.toHaveBeenCalled();
    expect(text("notices")).toContain("Nom de règle REM06 invalide");
  });

  it("offers approve/execute before execution and rollback only after it", async () => {
    let current = baseProjection({
      phase: "HOSTS",
      routeStage: 7,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      h26DeclarationPresent: true,
      hostIncluded: 1,
      ecProposalPresent: true,
      ecProposalApproved: false,
      ecProposalConsumed: false,
      ecProposalApplied: false
    });
    const dispatch = vi.fn(async (event: UiEventDto) => {
      if (event.type === "stage7ApproveEc") {
        current = { ...current, ecProposalApproved: true };
      }
      if (event.type === "stage7ExecuteEc") {
        current = {
          ...current,
          ecProposalConsumed: true,
          ecProposalApplied: true
        };
      }
      return current;
    });
    await startCockpit(
      makeBridge({ getProjection: vi.fn(async () => current), dispatch })
    );

    const labels = (): string[] =>
      Array.from(document.querySelectorAll<HTMLButtonElement>("#choices button")).map(
        (button) => button.textContent ?? ""
      );
    expect(labels()).toContain("Approuver l'EC");
    expect(labels()).not.toContain("Exécuter l'EC");
    expect(labels()).not.toContain("Retour arrière");

    await tapChoice("Approuver l'EC");
    await flush();
    expect(labels()).toContain("Exécuter l'EC");
    expect(labels()).not.toContain("Approuver l'EC");

    await tapChoice("Exécuter l'EC");
    await flush();
    expect(labels()).toContain("Retour arrière");
    expect(labels()).not.toContain("Approuver l'EC");
    expect(labels()).not.toContain("Exécuter l'EC");
  });

  it("records a proposed action from the report plan", async () => {
    const projection = baseProjection({
      phase: "REPORT",
      routeStage: 8,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      findings: [
        {
          ruleId: 105,
          controlCode: 5,
          priorityCode: 1,
          covered: true,
          unfavorable: true
        }
      ],
      actions: []
    });
    const dispatch = vi.fn(async () => projection);
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () => projection),
        dispatch
      })
    );

    expect(document.getElementById("actionFinding")).not.toBeNull();
    setValue("actionFinding", "105");
    setValue("actionKind", "CORRECTION_TECHNIQUE");
    setValue("actionMode", "AM");
    setValue("actionJustification", "Mesure manuelle");
    await tapId("actionAddBtn");
    await flush();

    expect(dispatch).toHaveBeenCalledWith(
      expect.objectContaining({
        type: "stage8RecordAction",
        findingRuleIds: [105],
        kind: "CORRECTION_TECHNIQUE",
        mode: "AM",
        justification: "Mesure manuelle"
      })
    );
  });

  it("confirms or refuses an existing action with a justification", async () => {
    const projection = baseProjection({
      phase: "REPORT",
      routeStage: 8,
      actor: "AUDITOR",
      stage5Completed: true,
      auditorSessionActive: true,
      findings: [
        {
          ruleId: 105,
          controlCode: 5,
          priorityCode: 1,
          covered: true,
          unfavorable: true
        }
      ],
      actions: [
        {
          actionId: 1,
          findingRuleIds: [105],
          kindCode: 1,
          kind: "CorrectionTechnique",
          modeCode: 1,
          mode: "Am",
          statusCode: 1,
          status: "Proposee",
          proposalJustification: null,
          decisionJustification: null,
          confirmedBy: null,
          confirmed: false,
          createdAtUtcS: 1_700_000_000,
          updatedAtUtcS: 1_700_000_000
        },
        {
          actionId: 2,
          findingRuleIds: [105],
          kindCode: 4,
          kind: "AcceptationDeRisque",
          modeCode: 1,
          mode: "Am",
          statusCode: 1,
          status: "Proposee",
          proposalJustification: null,
          decisionJustification: null,
          confirmedBy: null,
          confirmed: false,
          createdAtUtcS: 1_700_000_000,
          updatedAtUtcS: 1_700_000_000
        }
      ]
    });
    const dispatch = vi.fn(async () => projection);
    await startCockpit(
      makeBridge({
        getProjection: vi.fn(async () => projection),
        dispatch
      })
    );

    setValue("actionDecisionId", "1");
    await tapId("actionConfirmBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({ type: "stage8ConfirmAction", actionId: 1 });

    setValue("actionDecisionJustification", "Risque accepté par le dirigeant");
    await tapId("actionRefuseBtn");
    await flush();
    expect(dispatch).toHaveBeenCalledWith({
      type: "stage8RefuseAction",
      actionId: 1,
      justification: "Risque accepté par le dirigeant"
    });

    setValue("actionDirectorId", "2");
    await tapId("actionDirectorConfirmBtn");
    await submitSecretCode("Dir#2026");
    await flush();
    expect(dispatch).toHaveBeenCalledWith(
      expect.objectContaining({
        type: "stage8DirectorConfirmAction",
        actionId: 2
      })
    );
  });

  it("shows the 70 % verdict computed from the projection, not from the UI", async () => {
    const belowThreshold: UiProjectionDto = baseProjection({
      phase: "REPORT",
      routeStage: 8,
      actor: "DIRECTOR",
      sessionLocked: false,
      stage5Completed: true,
      stage5D04Done: true,
      directorSessionActive: true,
      auditorSessionActive: true,
      hostIncluded: 1,
      networkAssets: 1,
      hostCoverage: {
        numerator: 10,
        denominator: 20,
        scopeIntegrityValid: true,
        thresholdMet: false,
        provenUnfavorableCount: 3
      }
    });
    await startCockpit(makeBridge({ getProjection: vi.fn(async () => belowThreshold) }));

    expect(text("nodeReport")).toBe("10 / 20 · < 70 %");
    expect(document.getElementById("choices")?.textContent).toContain("< 70 %");
    expect(text("tuiLead")).toContain("seuil non atteint");
  });
});
