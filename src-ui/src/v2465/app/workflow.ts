/** Actions de parcours (étapes 3 à 8) déclenchées par les écrans. */

import type { CockpitBridge } from "../../bridge";
import type {
  ExportDeliveryDto,
  ReaderAxesDto,
  SecretHandleDto,
  UiEventDto,
  UiProjectionDto
} from "../../types";
import type { SecretPurpose } from "../screens/context";

export interface WorkflowHost {
  readonly bridge: CockpitBridge;
  projection(): UiProjectionDto | null;
  envelope(): string;
  dispatch(event: UiEventDto): Promise<void>;
  promptSecret(purpose: SecretPurpose, title: string): Promise<SecretHandleDto | null>;
  setExportAxes(value: ReaderAxesDto): void;
  setExportDelivery(value: ExportDeliveryDto): void;
  render(): void;
  fail(error: unknown): void;
}

export class WorkflowActions {
  constructor(private readonly host: WorkflowHost) {}

  async activate(): Promise<void> {
    if (!this.host.envelope().trim()) {
      this.host.fail("Envelope ID requis.");
      return;
    }
    await this.host.dispatch({
      type: "activate",
      envelopeId: this.host.envelope().trim()
    });
  }

  async unlockOrder(): Promise<void> {
    const handle = await this.host.promptSecret(
      "ORDER_PASSPHRASE",
      "Mot de passe de commande"
    );
    if (handle) {
      await this.host.dispatch({ type: "stage3UnlockOrder", orderPassphrase: handle });
    }
  }

  async createDirectorCode(): Promise<void> {
    const handle = await this.host.promptSecret(
      "DIRECTOR_CODE",
      "Créer le code dirigeant"
    );
    if (handle) {
      await this.host.dispatch({ type: "stage5D04", directorSecret: handle });
    }
  }

  async auditorEntry(): Promise<void> {
    const handle = await this.host.promptSecret(
      "AUDITOR_CODE",
      "Saisir le code auditeur"
    );
    if (handle) {
      await this.host.dispatch({ type: "stage5D07AuditorEntry", auditorSecret: handle });
    }
  }

  async renewAuditorCode(): Promise<void> {
    const handle = await this.host.promptSecret(
      "DIRECTOR_CODE",
      "Autoriser le renouvellement du code auditeur"
    );
    if (!handle) return;
    await this.host.dispatch({ type: "resumeDirector", directorSecret: handle });
    if (this.host.projection()?.directorSessionActive) {
      await this.host.dispatch({ type: "stage5D06IssueAuditor" });
    }
  }

  async openHandover(): Promise<void> {
    if (!this.host.bridge.openSecretWindow) {
      this.host.fail(
        "Fenêtre de remise indisponible : le code n'est jamais affiché dans la page."
      );
      return;
    }
    try {
      await this.host.bridge.openSecretWindow("handover");
    } catch (error) {
      this.host.fail(error);
    }
  }

  async importTargets(file: File): Promise<void> {
    try {
      const bytes = new Uint8Array(await file.arrayBuffer());
      await this.host.dispatch({ type: "stage6ImportTargets", content: Array.from(bytes) });
    } catch (error) {
      this.host.fail(error);
    }
  }

  async validateCandidate(): Promise<void> {
    const handle = await this.host.promptSecret(
      "DIRECTOR_CODE",
      "Valider le rapport en tant que dirigeant"
    );
    if (!handle) return;
    await this.host.dispatch({
      type: "stage8ValidateDirector",
      presentedCandidateDigest: this.host.projection()?.candidateDigest ?? "",
      directorSecret: handle
    });
  }

  async revealExportSecret(): Promise<void> {
    await this.host.dispatch({ type: "stage8RevealExportSecret" });
    if (this.host.bridge.openSecretWindow) {
      try {
        await this.host.bridge.openSecretWindow(
          "export",
          this.host.projection()?.secretRemainingMs ?? null
        );
      } catch (error) {
        this.host.fail(error);
      }
    }
  }

  async openInternalReport(): Promise<void> {
    try {
      await this.host.bridge.openReportReader();
    } catch (error) {
      this.host.fail(error);
    }
  }

  async verifyExportAxes(): Promise<void> {
    try {
      this.host.setExportAxes(await this.host.bridge.verifyExportAxes());
      this.host.render();
    } catch (error) {
      this.host.fail(error);
    }
  }

  async deliverExportPackage(): Promise<void> {
    try {
      this.host.setExportDelivery(await this.host.bridge.deliverExportPackage());
      this.host.render();
    } catch (error) {
      this.host.fail(error);
    }
  }

  async backupWithPassphrase(): Promise<void> {
    const handle = await this.host.promptSecret(
      "BACKUP_PASSPHRASE",
      "Phrase secrète de sauvegarde"
    );
    if (handle) {
      await this.host.dispatch({
        type: "stage8BackupAndCloseWithPassphrase",
        backupPassphrase: handle
      });
    }
  }
}
