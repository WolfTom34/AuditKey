import type { CockpitBridge } from "./bridge";
import { t, translateDocument } from "./i18n";
import type { SecretHandleDto } from "./types";
import { DialogFocus } from "./dialog-focus";
import { formatError } from "./errors";

const encoder = new TextEncoder();

function el<T extends HTMLElement>(id: string): T {
  const found = document.getElementById(id);
  if (!found) {
    throw new Error(`missing element #${id}`);
  }
  return found as T;
}

export class SecretUi {
  private readonly modal = el<HTMLDivElement>("secretModal");
  private readonly title = el<HTMLHeadingElement>("secretTitle");
  private readonly help = el<HTMLParagraphElement>("secretHelp");
  private readonly body = el<HTMLDivElement>("secretBody");
  private readonly submit = el<HTMLButtonElement>("secretSubmit");
  private readonly cancel = el<HTMLButtonElement>("secretCancel");
  private readonly focus = new DialogFocus(this.modal);
  private resolver: ((value: SecretHandleDto | null) => void) | null = null;
  private countdownTimer: number | null = null;
  private handoverTimer: number | null = null;

  constructor(private readonly bridge: CockpitBridge) {
    this.cancel.addEventListener("click", () => this.close(null));
    document.addEventListener("keydown", (event) => {
      if (!this.focus.isOpen) {
        return;
      }
      this.focus.trap(event);
      if (event.key === "Escape") {
        this.close(null);
      }
    });
  }

  async promptCode(
    purpose: "DIRECTOR_CODE" | "AUDITOR_CODE" | "ORDER_PASSPHRASE" | "KEY_PASSPHRASE",
    title: string
  ): Promise<SecretHandleDto | null> {
    if (this.resolver) {
      return null;
    }
    this.clearTimer();
    this.title.textContent = title;
    this.help.textContent =
      "Saisie isolée. La valeur n’est jamais conservée dans l’état applicatif, les logs ou Alfred.";
    const isOrderPassphrase = purpose === "ORDER_PASSPHRASE";
    const isKeyPassphrase = purpose === "KEY_PASSPHRASE";
    this.body.innerHTML = `
      <div class="field">
        <label for="secretInput">${isOrderPassphrase || isKeyPassphrase ? "Mot de passe" : "Code"}</label>
        <input id="secretInput" type="password" autocomplete="new-password" spellcheck="false" maxlength="64" aria-describedby="secretHelp" data-1p-ignore data-lpignore="true">
      </div>
      <div class="danger">${
        isKeyPassphrase
          ? "La phrase de passe Clé A n’est pas conservée après l’ouverture du volume."
          : isOrderPassphrase
            ? "Le mot de passe n’est pas conservé après le déchiffrement."
            : "Après 3 échecs consécutifs, le code est bloqué."
      }</div>
    `;
    this.submit.textContent = t("Valider");
    this.submit.disabled = false;
    this.open();
    translateDocument(this.modal);
    const input = el<HTMLInputElement>("secretInput");
    input.focus();

    return new Promise<SecretHandleDto | null>((resolve) => {
      this.resolver = resolve;
      this.submit.onclick = async () => {
        const value = input.value;
        input.value = "";
        const encoded = encoder.encode(value);
        if (encoded.length === 0 || encoded.length > 64) {
          this.help.textContent =
            purpose === "ORDER_PASSPHRASE"
              ? "La saisie doit contenir entre 1 et 64 octets."
              : "Le code doit contenir entre 1 et 64 octets.";
          return;
        }
        this.submit.disabled = true;
        try {
          const handle =
            purpose === "KEY_PASSPHRASE"
              ? this.bridge.submitKeyPassphrase
                ? await this.bridge.submitKeyPassphrase(encoded)
                : (() => {
                    throw new Error("Fenêtre sécurisée indisponible pour la phrase Clé A.");
                  })()
              : await this.bridge.submitSecret(purpose, encoded);
          this.close(handle);
        } catch (error) {
          this.help.textContent = `Refus : ${formatError(error)}`;
          this.submit.disabled = false;
        } finally {
          encoded.fill(0);
        }
      };
    });
  }

  async showHandoverCode(): Promise<void> {
    this.clearTimer();
    this.open();
    this.title.textContent = "Remise du code auditeur";
    this.help.textContent =
      "Lecture unique par le dirigeant. Le code doit être remis séparément à l’auditeur, puis saisi dans SECRET_UI.";
    this.submit.textContent = "J’ai remis le code";
    this.submit.disabled = false;
    try {
      const bytes = await this.bridge.readHandoverCode();
      const value = new TextDecoder().decode(bytes);
      bytes.fill(0);
      this.body.innerHTML =
        '<div class="secret-value" id="secretValue" data-no-i18n></div>' +
        '<div class="danger">Ce code ne sera plus affiché. Ne le collez pas dans Alfred.</div>';
      el<HTMLDivElement>("secretValue").textContent = value;
      translateDocument(this.modal);
      this.submit.onclick = () => {
        this.body.innerHTML = "";
        this.close(null);
      };
      this.handoverTimer = window.setTimeout(() => this.close(null), 60_000);
      this.submit.focus();
    } catch (error) {
      this.body.innerHTML = `<div class="danger">Lecture impossible : ${escapeHtml(formatError(error))}</div>`;
      this.submit.disabled = true;
    }
  }

  async showExportSecret(remainingMs: number | null): Promise<void> {
    this.clearTimer();
    this.open();
    this.title.textContent = "Secret d’export — 60 s";
    this.help.textContent =
      "Secret éphémère de remise externe. Il n’est jamais inclus dans Backup B ni dans l’état applicatif.";
    this.submit.textContent = "Fermer";
    this.submit.disabled = false;
    if (remainingMs === null || remainingMs <= 0) {
      this.body.innerHTML =
        '<div class="danger">Fenêtre expirée ou non révélée. Révélez d’abord le secret côté noyau.</div>';
      this.submit.disabled = false;
      this.submit.onclick = () => this.close(null);
      this.submit.focus();
      return;
    }
    try {
      const bytes = await this.bridge.readExportSecret();
      const value = new TextDecoder().decode(bytes);
      bytes.fill(0);
      this.body.innerHTML =
        '<div class="secret-value" id="secretValue" data-no-i18n></div>' +
        '<div class="countdown" id="secretCountdown" data-no-i18n></div>' +
        '<div class="danger">Masquage automatique à l’échéance ; la session reste active jusqu’à sa borne. Aucune récupération depuis Clé B.</div>';
      el<HTMLDivElement>("secretValue").textContent = value;
      translateDocument(this.modal);
      this.submit.focus();
      this.submit.onclick = () => this.close(null);
      const countdown = el<HTMLDivElement>("secretCountdown");
      let remaining = Math.max(1, Math.ceil(remainingMs / 1000));
      countdown.textContent = t(`Fenêtre : ${remaining} s`);
      this.countdownTimer = window.setInterval(() => {
        remaining -= 1;
        if (remaining <= 0) {
          this.close(null);
          return;
        }
        countdown.textContent = t(`Fenêtre : ${remaining} s`);
      }, 1000);
    } catch (error) {
      this.body.innerHTML = `<div class="danger">Secret indisponible : ${escapeHtml(formatError(error))}</div>`;
      this.submit.disabled = false;
      this.submit.onclick = () => this.close(null);
      this.submit.focus();
    }
  }

  private open(): void {
    this.focus.open();
  }

  private close(handle: SecretHandleDto | null): void {
    this.clearTimer();
    this.focus.close();
    this.body.innerHTML = "";
    this.submit.onclick = null;
    const resolver = this.resolver;
    this.resolver = null;
    if (resolver) {
      resolver(handle);
    }
  }

  private clearTimer(): void {
    if (this.countdownTimer !== null) {
      window.clearInterval(this.countdownTimer);
      this.countdownTimer = null;
    }
    if (this.handoverTimer !== null) {
      window.clearTimeout(this.handoverTimer);
      this.handoverTimer = null;
    }
  }
}

function escapeHtml(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}
