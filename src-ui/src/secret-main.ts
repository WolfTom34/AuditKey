import { invoke } from "@tauri-apps/api/core";
import { emitTo } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { formatError } from "./errors";

const params = new URLSearchParams(window.location.search);
const mode = params.get("mode");
const kind = params.get("kind");
const requestedRemaining = Number(params.get("remaining"));
const maxRemainingMs = kind === "recovery" ? 600_000 : 60_000;
const remainingMs =
  Number.isFinite(requestedRemaining) && requestedRemaining > 0
    ? Math.min(requestedRemaining, maxRemainingMs)
    : maxRemainingMs;
const title = document.getElementById("title") as HTMLHeadingElement;
const value = document.getElementById("value") as HTMLDivElement;
const status = document.getElementById("status") as HTMLDivElement;
const close = document.getElementById("close") as HTMLButtonElement;

const PURPOSES = {
  DIRECTOR_CODE: { code: 1, title: "Code dirigeant", label: "Code" },
  AUDITOR_CODE: { code: 2, title: "Code auditeur", label: "Code" },
  KEY_PASSPHRASE: {
    code: 4,
    title: "Phrase de passe — Clé A",
    label: "Phrase de passe"
  },
  BACKUP_PASSPHRASE: {
    code: 5,
    title: "Phrase de passe — Backup B",
    label: "Phrase de passe"
  },
  ORDER_PASSPHRASE: {
    code: 7,
    title: "Mot de passe de commande",
    label: "Mot de passe"
  },
  VOLUME_RECOVERY_CODE: {
    code: 8,
    title: "Code de récupération — Clé A",
    label: "Code de récupération"
  },
  VOLUME_NEW_PASSPHRASE: {
    code: 9,
    title: "Nouvelle phrase — Clé A",
    label: "Nouvelle phrase"
  },
  VOLUME_OLD_PASSPHRASE: {
    code: 10,
    title: "Phrase actuelle — Clé A",
    label: "Phrase actuelle"
  }
} as const;
type InputPurpose = keyof typeof PURPOSES;

function isInputPurpose(value: string | null): value is InputPurpose {
  return value !== null && value in PURPOSES;
}

function closeWindow(): void {
  void getCurrentWindow().close();
}

async function readSecret(): Promise<void> {
  if (kind !== "handover" && kind !== "export" && kind !== "recovery") {
    status.textContent = "Type de secret inconnu.";
    return;
  }
  title.textContent =
    kind === "export"
      ? "Secret d’export — 60 s"
      : kind === "recovery"
        ? "Code de récupération — Clé A"
        : "Code auditeur — remise séparée";
  close.onclick = closeWindow;
  try {
    const buffer = await invoke<ArrayBuffer>(
      kind === "export"
        ? "read_export_secret"
        : kind === "recovery"
          ? "read_volume_recovery_code"
          : "read_handover_code"
    );
    const bytes = new Uint8Array(buffer);
    value.textContent = new TextDecoder().decode(bytes);
    bytes.fill(0);
    if (kind === "recovery") {
      close.textContent = "J’ai sauvegardé le code";
      close.onclick = async () => {
        try {
          await invoke("confirm_volume_recovery_saved");
        } finally {
          closeWindow();
        }
      };
    }
    window.setTimeout(() => {
      value.textContent = "";
      status.textContent = "Fenêtre expirée ; le secret a été masqué.";
    }, remainingMs);
  } catch (error) {
    value.textContent = "";
    status.textContent = `Lecture impossible : ${formatError(error)}`;
  }
}

async function inputSecret(): Promise<void> {
  const purpose = params.get("purpose");
  const request = params.get("request");
  if (!isInputPurpose(purpose) || !request || !/^[A-Za-z0-9-]{1,64}$/.test(request)) {
    status.textContent = "Demande de saisie invalide.";
    return;
  }
  const config = PURPOSES[purpose];
  title.textContent = config.title;
  value.innerHTML =
    '<input id="secretInput" type="password" autocomplete="new-password" spellcheck="false" maxlength="64" aria-label="' +
    config.label +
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
    body[0] = config.code;
    body.set(bytes, 1);
    bytes.fill(0);
    field.value = "";
    try {
      const handle = await invoke<{
        slot: number;
        generation: number;
        kind: number;
        roleTag: number;
      }>(
        purpose === "VOLUME_RECOVERY_CODE" ||
        purpose === "VOLUME_NEW_PASSPHRASE" ||
        purpose === "VOLUME_OLD_PASSPHRASE"
          ? "submit_pre_mission_secret"
          : purpose === "KEY_PASSPHRASE"
            ? "submit_key_passphrase"
            : "submit_secret_ui",
        body
      );
      body.fill(0);
      await emitTo("main", `secret-handle-${request}`, handle);
      closeWindow();
    } catch (error) {
      body.fill(0);
      status.textContent = `Saisie refusée : ${formatError(error)}`;
    }
  }

  window.addEventListener("beforeunload", cancel, { once: true });
}

if (mode === "input") {
  void inputSecret();
} else {
  void readSecret();
}
