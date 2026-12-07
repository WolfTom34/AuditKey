import { invoke } from "@tauri-apps/api/core";
import { emitTo } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

const params = new URLSearchParams(window.location.search);
const mode = params.get("mode");
const kind = params.get("kind");
const requestedRemaining = Number(params.get("remaining"));
const remainingMs =
  Number.isFinite(requestedRemaining) && requestedRemaining > 0
    ? Math.min(requestedRemaining, 60_000)
    : 60_000;
const title = document.getElementById("title") as HTMLHeadingElement;
const value = document.getElementById("value") as HTMLDivElement;
const status = document.getElementById("status") as HTMLDivElement;
const close = document.getElementById("close") as HTMLButtonElement;

function closeWindow(): void {
  void getCurrentWindow().close();
}

async function readSecret(): Promise<void> {
  if (kind !== "handover" && kind !== "export") {
    status.textContent = "Type de secret inconnu.";
    return;
  }
  title.textContent =
    kind === "export" ? "Secret d’export — 60 s" : "Code auditeur — remise séparée";
  close.addEventListener("click", closeWindow);
  try {
    const buffer = await invoke<ArrayBuffer>(
      kind === "export" ? "read_export_secret" : "read_handover_code"
    );
    const bytes = new Uint8Array(buffer);
    value.textContent = new TextDecoder().decode(bytes);
    bytes.fill(0);
    window.setTimeout(() => {
      value.textContent = "";
      status.textContent = "Fenêtre expirée ; le secret a été masqué.";
    }, remainingMs);
  } catch (error) {
    value.textContent = "";
    status.textContent = `Lecture impossible : ${String(error)}`;
  }
}

async function inputSecret(): Promise<void> {
  const purpose = params.get("purpose");
  const request = params.get("request");
  if (
    (purpose !== "DIRECTOR_CODE" &&
      purpose !== "AUDITOR_CODE" &&
      purpose !== "ORDER_PASSPHRASE") ||
    !request ||
    !/^[A-Za-z0-9-]{1,64}$/.test(request)
  ) {
    status.textContent = "Demande de saisie invalide.";
    return;
  }
  title.textContent =
    purpose === "DIRECTOR_CODE"
      ? "Code dirigeant"
      : purpose === "AUDITOR_CODE"
        ? "Code auditeur"
        : "Mot de passe de commande";
  value.innerHTML =
    '<input id="secretInput" type="password" autocomplete="new-password" spellcheck="false" maxlength="64" aria-label="' +
    (purpose === "ORDER_PASSPHRASE" ? "Mot de passe" : "Code") +
    '" />';
  close.textContent = "Valider";
  const field = document.getElementById("secretInput") as HTMLInputElement;
  field.focus();

  const cancel = (): void => {
    void emitTo("main", `secret-handle-${request}`, null);
    closeWindow();
  };
  close.onclick = () => {
    void submit();
  };

  async function submit(): Promise<void> {
    const bytes = new TextEncoder().encode(field.value);
    if (bytes.length === 0) {
      status.textContent = "Saisie vide.";
      return;
    }
    const body = new Uint8Array(bytes.length + 1);
    body[0] =
      purpose === "DIRECTOR_CODE" ? 1 : purpose === "AUDITOR_CODE" ? 2 : 7;
    body.set(bytes, 1);
    bytes.fill(0);
    field.value = "";
    try {
      const handle = await invoke<{
        slot: number;
        generation: number;
        kind: number;
        roleTag: number;
      }>("submit_secret_ui", body);
      body.fill(0);
      await emitTo("main", `secret-handle-${request}`, handle);
      closeWindow();
    } catch (error) {
      body.fill(0);
      status.textContent = `Saisie refusée : ${String(error)}`;
    }
  }

  window.addEventListener("beforeunload", cancel, { once: true });
}

if (mode === "input") {
  void inputSecret();
} else {
  void readSecret();
}
