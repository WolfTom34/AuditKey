// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CockpitBridge } from "./bridge";
import { setLanguage } from "./i18n";
import { SecretUi } from "./secret-ui";
import {
  flush,
  loadCockpitDocument,
  makeBridge,
  markup,
  resetCockpitDocument
} from "./test-support/fixtures";

const DIRECTOR_CODE = "Dir#2026";
const HANDLE = { slot: 0, generation: 1, kind: 1, roleTag: 1 };

function modal(): HTMLDivElement {
  return document.getElementById("secretModal") as HTMLDivElement;
}

function help(): string {
  return document.getElementById("secretHelp")?.textContent ?? "";
}

function body(): string {
  return document.getElementById("secretBody")?.innerHTML ?? "";
}

function input(): HTMLInputElement | null {
  return document.getElementById("secretInput") as HTMLInputElement | null;
}

function submit(): HTMLButtonElement {
  return document.getElementById("secretSubmit") as HTMLButtonElement;
}

function isOpen(): boolean {
  return !modal().classList.contains("hidden");
}

let bridge: CockpitBridge;
let secretUi: SecretUi;
let lastSubmittedBytes: number[] = [];

/** Types a code into the prompt owned by the current `secretUi` and returns the resolved handle. */
async function submitCode(code: string): Promise<Awaited<ReturnType<SecretUi["promptCode"]>>> {
  const prompt = secretUi.promptCode("DIRECTOR_CODE", "Créer le code dirigeant");
  await flush();
  input()!.value = code;
  submit().click();
  await flush();
  return prompt;
}

beforeEach(() => {
  setLanguage("fr");
  loadCockpitDocument();
  lastSubmittedBytes = [];
  bridge = makeBridge({
    submitSecret: vi.fn(async (_purpose, bytes) => {
      lastSubmittedBytes = Array.from(bytes);
      return HANDLE;
    })
  });
  secretUi = new SecretUi(bridge);
});

afterEach(() => {
  vi.useRealTimers();
  resetCockpitDocument();
  vi.restoreAllMocks();
});

describe("SecretUi.promptCode — code entry", () => {
  it("starts closed before any prompt", () => {
    expect(isOpen()).toBe(false);
  });

  it("opens an isolated password field when a code is requested", async () => {
    void secretUi.promptCode("DIRECTOR_CODE", "Créer le code dirigeant");
    await flush();

    expect(isOpen()).toBe(true);
    expect(document.getElementById("secretTitle")?.textContent).toBe("Créer le code dirigeant");
    expect(input()?.type).toBe("password");
    expect(input()?.getAttribute("autocomplete")).toBe("new-password");
    expect(input()?.getAttribute("maxlength")).toBe("64");
    expect(input()?.value).toBe("");
    expect(body()).toContain("3 échecs");
  });

  it("submits the encoded code and resolves an opaque handle", async () => {
    const result = await submitCode(DIRECTOR_CODE);

    expect(result).toEqual(HANDLE);
    expect(bridge.submitSecret).toHaveBeenCalledTimes(1);
    const [purpose] = vi.mocked(bridge.submitSecret).mock.calls[0]!;
    expect(purpose).toBe("DIRECTOR_CODE");
    expect(lastSubmittedBytes).toEqual(Array.from(new TextEncoder().encode(DIRECTOR_CODE)));
  });

  it("clears the input, empties the secret body and hides the modal on success", async () => {
    await submitCode(DIRECTOR_CODE);

    expect(input()).toBeNull();
    expect(body()).toBe("");
    expect(isOpen()).toBe(false);
    expect(submit().onclick).toBeNull();
  });

  it("clears the input immediately, before the bridge answers", async () => {
    let settle: ((handle: typeof HANDLE) => void) | undefined;
    bridge = makeBridge({
      submitSecret: vi.fn(
        () =>
          new Promise<typeof HANDLE>((resolve) => {
            settle = resolve;
          })
      )
    });
    secretUi = new SecretUi(bridge);

    void secretUi.promptCode("DIRECTOR_CODE", "Créer le code dirigeant");
    await flush();
    input()!.value = DIRECTOR_CODE;
    submit().click();
    await flush();

    // While the IPC call is in flight the plaintext must already be gone from the DOM.
    expect(input()?.value).toBe("");
    expect(markup()).not.toContain(DIRECTOR_CODE);
    expect(submit().disabled).toBe(true);
    expect(isOpen()).toBe(true);

    settle!(HANDLE);
    await flush();

    expect(isOpen()).toBe(false);
  });

  it("never writes the typed code into the persistent shell", async () => {
    await submitCode(DIRECTOR_CODE);

    expect(document.body.innerHTML).not.toContain(DIRECTOR_CODE);
    expect(document.body.textContent).not.toContain(DIRECTOR_CODE);
  });

  it.each([
    { label: "empty", code: "" },
    { label: "65 bytes", code: "x".repeat(65) }
  ])("refuses a $label code without calling the bridge", async ({ code }) => {
    let resolved = false;
    const prompt = secretUi.promptCode("DIRECTOR_CODE", "Créer le code dirigeant").then((value) => {
      resolved = true;
      return value;
    });
    await flush();
    input()!.value = code;
    submit().click();
    await flush();

    expect(bridge.submitSecret).not.toHaveBeenCalled();
    expect(help()).toBe("Le code doit contenir entre 1 et 64 octets.");
    expect(isOpen()).toBe(true);
    expect(submit().disabled).toBe(false);
    expect(resolved).toBe(false);
    void prompt;
  });

  it.each([1, 64])("accepts a %i-byte code as the boundary value", async (length) => {
    const code = "a".repeat(length);

    const result = await submitCode(code);

    expect(result).toEqual(HANDLE);
    expect(bridge.submitSecret).toHaveBeenCalledTimes(1);
  });

  it("submits the order password with the password wording", async () => {
    const prompt = secretUi.promptCode("ORDER_PASSPHRASE", "Mot de passe de commande");
    await flush();
    input()!.value = "x".repeat(65);
    submit().click();
    await flush();
    expect(help()).toBe("La saisie doit contenir entre 1 et 64 octets.");
    expect(bridge.submitSecret).not.toHaveBeenCalled();

    input()!.value = "a".repeat(43);
    submit().click();
    await flush();

    expect(await prompt).toEqual(HANDLE);
    expect(bridge.submitSecret).toHaveBeenCalledTimes(1);
    expect(lastSubmittedBytes).toHaveLength(43);
  });
});

describe("SecretUi.promptCode — keyboard focus", () => {
  it("traps Tab, closes on Escape and restores the trigger", async () => {
    const trigger = document.createElement("button");
    trigger.id = "secretTrigger";
    document.body.appendChild(trigger);
    trigger.focus();

    const prompt = secretUi.promptCode("DIRECTOR_CODE", "Créer le code dirigeant");
    await flush();

    expect(document.activeElement?.id).toBe("secretInput");

    submit().focus();
    modal().dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true }));
    expect(document.activeElement?.id).toBe("secretInput");

    input()!.focus();
    modal().dispatchEvent(
      new KeyboardEvent("keydown", { key: "Tab", shiftKey: true, bubbles: true })
    );
    expect(document.activeElement?.id).toBe("secretSubmit");

    modal().dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await flush();

    await expect(prompt).resolves.toBeNull();
    expect(document.activeElement).toBe(trigger);
    expect(modal().hasAttribute("tabindex")).toBe(true);
  });
});

describe("SecretUi.promptCode — dismissal and failure", () => {
  it("resolves null and hides the modal when cancelled", async () => {
    const prompt = secretUi.promptCode("AUDITOR_CODE", "Saisir le code auditeur");
    await flush();

    (document.getElementById("secretCancel") as HTMLButtonElement).click();
    await flush();

    await expect(prompt).resolves.toBeNull();
    expect(bridge.submitSecret).not.toHaveBeenCalled();
    expect(isOpen()).toBe(false);
    expect(body()).toBe("");
  });

  it("resolves null on Escape without submitting", async () => {
    const prompt = secretUi.promptCode("AUDITOR_CODE", "Saisir le code auditeur");
    await flush();
    input()!.value = "12345678";

    modal().dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    await flush();

    await expect(prompt).resolves.toBeNull();
    expect(bridge.submitSecret).not.toHaveBeenCalled();
    expect(isOpen()).toBe(false);
  });

  it("surfaces a bridge refusal, stays open and allows a retry", async () => {
    const submitSecret = vi
      .fn()
      .mockRejectedValueOnce(new Error("OPERATIONS_HALTED_KEY_REMOVED"))
      .mockResolvedValueOnce(HANDLE);
    bridge = makeBridge({ submitSecret });
    secretUi = new SecretUi(bridge);

    const prompt = secretUi.promptCode("DIRECTOR_CODE", "Créer le code dirigeant");
    await flush();
    input()!.value = DIRECTOR_CODE;
    submit().click();
    await flush();

    expect(help()).toContain("Refus");
    expect(help()).toContain("OPERATIONS_HALTED_KEY_REMOVED");
    expect(isOpen()).toBe(true);
    expect(submit().disabled).toBe(false);

    input()!.value = DIRECTOR_CODE;
    submit().click();
    await flush();

    await expect(prompt).resolves.toEqual(HANDLE);
    expect(submitSecret).toHaveBeenCalledTimes(2);
  });

  it("re-encodes the retry from the freshly typed value only", async () => {
    const submitted: number[][] = [];
    const submitSecret = vi.fn(async (_purpose: string, bytes: Uint8Array) => {
      submitted.push(Array.from(bytes));
      if (submitted.length === 1) {
        throw new Error("bad code");
      }
      return HANDLE;
    });
    bridge = makeBridge({ submitSecret });
    secretUi = new SecretUi(bridge);

    void secretUi.promptCode("DIRECTOR_CODE", "Créer le code dirigeant");
    await flush();
    input()!.value = "first";
    submit().click();
    await flush();

    expect(input()?.value).toBe("");

    input()!.value = "second";
    submit().click();
    await flush();

    expect(new TextDecoder().decode(new Uint8Array(submitted[1]!))).toBe("second");
  });
});

describe("SecretUi.showHandoverCode — single display", () => {
  it("displays the auditor code once with a separation warning", async () => {
    await secretUi.showHandoverCode();
    await flush();

    expect(isOpen()).toBe(true);
    expect(document.getElementById("secretTitle")?.textContent).toBe("Remise du code auditeur");
    expect(document.getElementById("secretValue")?.textContent).toBe("12345678");
    expect(body()).toContain("plus affiché");
    expect(body()).toContain("Ne le collez pas dans Alfred");
    expect(bridge.readHandoverCode).toHaveBeenCalledTimes(1);
  });

  it("clears the displayed code when the director confirms the handover", async () => {
    await secretUi.showHandoverCode();
    await flush();

    submit().click();
    await flush();

    expect(document.getElementById("secretValue")).toBeNull();
    expect(body()).toBe("");
    expect(isOpen()).toBe(false);
    expect(document.body.innerHTML).not.toContain("12345678");
  });

  it("reports an unreadable handover code without pretending success", async () => {
    bridge = makeBridge({
      readHandoverCode: vi.fn(async () => {
        throw new Error("Unauthorized");
      })
    });
    secretUi = new SecretUi(bridge);

    await secretUi.showHandoverCode();
    await flush();

    expect(isOpen()).toBe(true);
    expect(body()).toContain("Lecture impossible");
    expect(body()).toContain("Unauthorized");
    expect(submit().disabled).toBe(true);
    expect(document.getElementById("secretValue")).toBeNull();
  });

  it("escapes a hostile handover payload instead of injecting markup", async () => {
    const hostile = '<img src=x onerror="alert(1)">';
    bridge = makeBridge({ readHandoverCode: vi.fn(async () => new TextEncoder().encode(hostile)) });
    secretUi = new SecretUi(bridge);

    await secretUi.showHandoverCode();
    await flush();

    expect(document.querySelector("#secretBody img")).toBeNull();
    expect(document.getElementById("secretValue")?.textContent).toBe(hostile);
  });
});

describe("SecretUi.showExportSecret — 60 s window", () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  it("shows the export secret with a countdown and closes itself at the deadline", async () => {
    void secretUi.showExportSecret(60_000);
    await flush();

    expect(isOpen()).toBe(true);
    expect(document.getElementById("secretValue")?.textContent).toBe("EXPORT-SECRET-DEMO");
    expect(document.getElementById("secretCountdown")?.textContent).toBe("Fenêtre : 60 s");
    expect(body()).toContain("Aucune récupération depuis Clé B");

    vi.advanceTimersByTime(1000);
    expect(document.getElementById("secretCountdown")?.textContent).toBe("Fenêtre : 59 s");

    vi.advanceTimersByTime(59_000);

    expect(isOpen()).toBe(false);
    expect(body()).toBe("");
    expect(document.body.innerHTML).not.toContain("EXPORT-SECRET-DEMO");
  });

  it("refuses an expired or unrevealed window without reading the secret", async () => {
    const readExportSecret = vi.fn(async () => new TextEncoder().encode("SHOULD-NOT-BE-READ"));
    bridge = makeBridge({ readExportSecret });
    secretUi = new SecretUi(bridge);

    await secretUi.showExportSecret(null);
    await flush();

    expect(isOpen()).toBe(true);
    expect(body()).toContain("Fenêtre expirée ou non révélée");
    expect(readExportSecret).not.toHaveBeenCalled();
  });

  it("stops the countdown as soon as the operator closes the window", async () => {
    void secretUi.showExportSecret(60_000);
    await flush();

    submit().click();
    await flush();
    vi.advanceTimersByTime(120_000);

    expect(isOpen()).toBe(false);
    expect(vi.getTimerCount()).toBe(0);
  });

  it("reports an unavailable secret and keeps a working close action", async () => {
    bridge = makeBridge({
      readExportSecret: vi.fn(async () => {
        throw new Error("no export secret available");
      })
    });
    secretUi = new SecretUi(bridge);

    await secretUi.showExportSecret(60_000);
    await flush();

    expect(isOpen()).toBe(true);
    expect(body()).toContain("Secret indisponible");
    expect(body()).toContain("no export secret available");
    expect(submit().disabled).toBe(false);
    expect(submit().onclick).not.toBeNull();
  });
});
