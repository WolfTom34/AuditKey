import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";

const params = new URLSearchParams(window.location.search);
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

close.addEventListener("click", () => {
  void getCurrentWindow().close();
});

async function main(): Promise<void> {
  if (kind !== "handover" && kind !== "export") {
    status.textContent = "Type de secret inconnu.";
    return;
  }
  title.textContent =
    kind === "export" ? "Secret d’export — 60 s" : "Code auditeur — remise séparée";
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

void main();
