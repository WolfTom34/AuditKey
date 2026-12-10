import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { beforeEach, describe, expect, it, vi } from "vitest";

const here = path.dirname(fileURLToPath(import.meta.url));
const html = fs.readFileSync(path.join(here, "..", "ui", "index.html"), "utf8");
const body = html
  .match(/<body>([\s\S]*)<\/body>/i)[1]
  .replace(/<script[\s\S]*?<\/script>/gi, "");
const PASSWORD = "P@ss-helper-test";
const PUBLIC_KEY = "age1helperpublickey";
const ENCRYPTED_IDENTITY = "ZW5jcnlwdGVkLWlkZW50aXR5";

let invokeMock;
let closeMock;
let clipboardMock;

window.__tauriInvoke = async () => undefined;
window.__tauriClose = () => undefined;
window.__TAURI__ = {
  core: { invoke: (...args) => window.__tauriInvoke(...args) },
  window: { getCurrentWindow: () => ({ close: () => window.__tauriClose() }) }
};
await import("../ui/main.js");

function byId(id) {
  return document.getElementById(id);
}

async function flush() {
  await Promise.resolve();
  await new Promise((resolve) => setTimeout(resolve, 0));
}

async function load() {
  document.body.innerHTML = body;
  invokeMock = vi.fn(async (command) => {
    if (command === "generate_bundle") {
      return {
        password: PASSWORD,
        publicKey: PUBLIC_KEY,
        encryptedIdentityB64: ENCRYPTED_IDENTITY,
        recoveryPath: "/tmp/kit/recovery.json",
        identityPath: "/tmp/kit/order-identity.age",
        outputDir: "/tmp/kit"
      };
    }
    if (command === "upload_bundle") {
      return { message: "Clé publique envoyée au site." };
    }
    return undefined;
  });
  closeMock = vi.fn();
  clipboardMock = vi.fn(async () => undefined);
  Object.defineProperty(navigator, "clipboard", {
    value: { writeText: clipboardMock },
    configurable: true
  });
  window.__tauriInvoke = (...args) => invokeMock(...args);
  window.__tauriClose = () => closeMock();
  document.dispatchEvent(new Event("DOMContentLoaded"));
}

async function generate() {
  byId("orderId").value = "AAK-2026-0001";
  byId("generateBtn").click();
  await flush();
}

beforeEach(async () => {
  await load();
});

describe("AAK order helper UI", () => {
  it("refuses an empty order id without invoking the backend", async () => {
    byId("generateBtn").click();
    await flush();

    expect(byId("error").textContent).toContain("identifiant de commande");
    expect(invokeMock).not.toHaveBeenCalled();
  });

  it("shows the recovery kit and keeps continue disabled until saved", async () => {
    await generate();

    expect(invokeMock).toHaveBeenCalledWith("generate_bundle", {
      orderId: "AAK-2026-0001"
    });
    expect(byId("welcome").hidden).toBe(true);
    expect(byId("protect").hidden).toBe(false);
    expect(byId("password").textContent).toBe(PASSWORD);
    expect(byId("publicKey").textContent).toBe(PUBLIC_KEY);
    expect(byId("path").textContent).toBe("/tmp/kit/recovery.json");
    expect(byId("saved").checked).toBe(false);
    expect(byId("continueBtn").disabled).toBe(true);
    expect(byId("uploadToken").value).toBe("");

    byId("saved").checked = true;
    byId("saved").dispatchEvent(new Event("change"));
    expect(byId("continueBtn").disabled).toBe(false);

    byId("continueBtn").click();
    expect(byId("protect").hidden).toBe(true);
    expect(byId("done").hidden).toBe(false);
    expect(byId("status").textContent).toContain("hors de la Clé A");
  });

  it("uploads only the public key and encrypted identity with the token", async () => {
    await generate();
    byId("uploadToken").value = "one-time-token_1";
    byId("uploadBtn").click();
    await flush();

    expect(invokeMock).toHaveBeenCalledWith("upload_bundle", {
      orderId: "AAK-2026-0001",
      publicKey: PUBLIC_KEY,
      encryptedIdentityB64: ENCRYPTED_IDENTITY,
      token: "one-time-token_1"
    });
    expect(byId("uploadStatus").textContent).toContain("envoyée au site");
    expect(byId("uploadBtn").disabled).toBe(false);
  });

  it("reports upload failures without exposing local secrets", async () => {
    await generate();
    invokeMock.mockRejectedValueOnce(
      "Code d'envoi invalide, expiré ou déjà utilisé."
    );
    byId("uploadToken").value = "expired-token";
    byId("uploadBtn").click();
    await flush();

    const message = byId("uploadStatus").textContent;
    expect(message).toContain("Code d'envoi invalide");
    expect(message).not.toContain(PASSWORD);
    expect(message).not.toContain(ENCRYPTED_IDENTITY);
  });

  it("requires a token before sending", async () => {
    await generate();
    byId("uploadBtn").click();
    await flush();

    expect(byId("uploadStatus").textContent).toContain("code d'envoi");
    expect(invokeMock).not.toHaveBeenCalledWith(
      "upload_bundle",
      expect.anything()
    );
  });

  it("copies the password and the public key", async () => {
    await generate();
    byId("copyPassword").click();
    await flush();
    expect(clipboardMock).toHaveBeenCalledWith(PASSWORD);
    expect(byId("copyPassword").textContent).toBe("Copié");

    byId("copyPublicKey").click();
    await flush();
    expect(clipboardMock).toHaveBeenCalledWith(PUBLIC_KEY);
    expect(byId("copyPublicKey").textContent).toBe("Copié");
  });

  it("falls back to a manual-copy instruction when the clipboard is unavailable", async () => {
    await generate();
    clipboardMock.mockRejectedValueOnce(new Error("denied"));
    byId("copyPassword").click();
    await flush();

    expect(byId("status").textContent).toContain("Copie impossible");
  });

  it("opens the generated folder and closes the helper", async () => {
    await generate();
    byId("openFolder").click();
    await flush();
    expect(invokeMock).toHaveBeenCalledWith("open_last_folder");

    byId("closeBtn").click();
    expect(closeMock).toHaveBeenCalledTimes(1);
  });

  it("has no private-key, log or browser-storage path", () => {
    const source = fs.readFileSync(path.join(here, "..", "ui", "main.js"), "utf8");
    const markup = fs.readFileSync(path.join(here, "..", "ui", "index.html"), "utf8");
    for (const forbidden of [
      "AGE-SECRET-KEY",
      "privateKey",
      "console.",
      "localStorage",
      "sessionStorage"
    ]) {
      expect(source).not.toContain(forbidden);
      expect(markup).not.toContain(forbidden);
    }
  });
});
