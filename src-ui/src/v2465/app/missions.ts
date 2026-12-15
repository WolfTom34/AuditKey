/** Cycle de vie des missions : liste, ouverture, création, archivage, purge, volume. */

import type { CockpitBridge } from "../../bridge";
import type {
  MissionConfigDto,
  MissionSummaryDto,
  SecretHandleDto,
  UiProjectionDto
} from "../../types";
import type { OpenForm, SecretPurpose } from "../screens/context";
import { formatError } from "../../errors";

export interface MissionsHost {
  readonly bridge: CockpitBridge;
  keyADir(): string;
  openForm(): OpenForm;
  setMissions(value: readonly MissionSummaryDto[]): void;
  setMissionError(value: string | null): void;
  setError(value: string | null): void;
  promptSecret(purpose: SecretPurpose, title: string): Promise<SecretHandleDto | null>;
  adoptProjection(value: UiProjectionDto): void;
  render(): void;
  fail(error: unknown): void;
}

export class MissionsActions {
  constructor(private readonly host: MissionsHost) {}

  async loadMissions(): Promise<void> {
    this.host.setMissionError(null);
    try {
      this.host.setMissions(await this.host.bridge.listMissions(this.host.keyADir()));
    } catch (error) {
      this.host.setMissions([]);
      this.host.setMissionError(`Lecture impossible : ${formatError(error)}`);
    }
    this.host.render();
  }

  async openSelectedMission(): Promise<void> {
    const form = this.host.openForm();
    if (
      !form.auditId ||
      !form.keyAId.trim() ||
      !form.keyBDir.trim() ||
      !form.envelopeId.trim() ||
      !this.host.keyADir().trim()
    ) {
      this.host.fail(
        "Choisissez une mission et complétez le chemin de la Clé A, Key A ID, Clé B et Envelope ID."
      );
      return;
    }
    const config: MissionConfigDto = {
      auditId: form.auditId,
      keyAId: form.keyAId.trim(),
      assetId: form.assetId,
      keyADir: this.host.keyADir().trim(),
      keyBDir: form.keyBDir.trim(),
      envelopeId: form.envelopeId.trim(),
      environment: form.environment,
      targetOs: form.targetOs,
      networkMode: form.networkMode,
      freeBytes: 10_485_760,
      backupBRealTest: false
    };
    if (!(await this.promptProductionPassphrase(config.environment))) return;
    this.host.setError(null);
    try {
      this.host.adoptProjection(await this.host.bridge.openMission(config));
    } catch (error) {
      this.host.fail(error);
    }
  }

  async setNextAuditDue(auditId: string, dueUtcS: number): Promise<void> {
    try {
      await this.host.bridge.setNextAuditDue(this.host.keyADir(), auditId, dueUtcS);
      await this.loadMissions();
    } catch (error) {
      this.host.fail(error);
    }
  }

  async createNewAudit(config: MissionConfigDto): Promise<void> {
    if (!(await this.promptProductionPassphrase(config.environment))) return;
    this.host.setError(null);
    try {
      this.host.adoptProjection(await this.host.bridge.createMission(config));
    } catch (error) {
      this.host.fail(error);
    }
  }

  private async promptProductionPassphrase(
    environment: MissionConfigDto["environment"]
  ): Promise<boolean> {
    if (environment !== "PRODUCTION") return true;
    const handle = await this.host.promptSecret(
      "KEY_PASSPHRASE",
      "Phrase de passe — Clé A"
    );
    return handle !== null;
  }

  async restoreVolumeRecovery(keyAId: string, confirmReplace: boolean): Promise<void> {
    if (!this.host.keyADir().trim() || !keyAId.trim()) {
      this.host.fail("Complétez le chemin de la Clé A et le Key A ID.");
      return;
    }
    const volumeRoot = this.host.keyADir().trim();
    if (
      confirmReplace &&
      !window.confirm(`Remplacer l'enveloppe volume de ${volumeRoot} ?`)
    ) {
      return;
    }
    const recoveryCode = await this.host.promptSecret(
      "VOLUME_RECOVERY_CODE",
      "Code de récupération — Clé A"
    );
    if (!recoveryCode) return;
    const newPassphrase = await this.host.promptSecret(
      "VOLUME_NEW_PASSPHRASE",
      "Nouvelle phrase — Clé A"
    );
    if (!newPassphrase) return;
    try {
      await this.host.bridge.restoreVolumeRecovery({
        keyADir: volumeRoot,
        keyAId: keyAId.trim(),
        recoveryCode,
        newPassphrase,
        confirmReplace
      });
      this.host.setError(null);
      this.host.render();
    } catch (error) {
      this.host.fail(error);
    }
  }

  async rotateVolumePassphrase(keyAId: string): Promise<void> {
    if (!this.host.keyADir().trim() || !keyAId.trim()) {
      this.host.fail("Complétez le chemin de la Clé A et le Key A ID.");
      return;
    }
    const oldPassphrase = await this.host.promptSecret(
      "VOLUME_OLD_PASSPHRASE",
      "Phrase actuelle — Clé A"
    );
    if (!oldPassphrase) return;
    const newPassphrase = await this.host.promptSecret(
      "VOLUME_NEW_PASSPHRASE",
      "Nouvelle phrase — Clé A"
    );
    if (!newPassphrase) return;
    try {
      await this.host.bridge.rotateVolumePassphrase({
        keyADir: this.host.keyADir().trim(),
        keyAId: keyAId.trim(),
        oldPassphrase,
        newPassphrase
      });
      this.host.setError(null);
      this.host.render();
    } catch (error) {
      this.host.fail(error);
    }
  }

  async archiveMission(auditId: string): Promise<void> {
    if (!window.confirm("Archiver cette mission ? Elle quittera la liste de travail.")) {
      return;
    }
    try {
      await this.host.bridge.archiveMission(this.host.keyADir(), auditId);
      await this.loadMissions();
    } catch (error) {
      this.host.fail(error);
    }
  }

  async purgeMission(auditId: string): Promise<void> {
    if (
      !window.confirm(
        "Purger définitivement cette mission ? Un tombstone conservera la séquence."
      )
    ) {
      return;
    }
    const director = await this.host.promptSecret(
      "DIRECTOR_CODE",
      "Code dirigeant — purge"
    );
    if (!director) return;
    try {
      await this.host.bridge.purgeMission(
        this.host.keyADir(),
        auditId,
        director,
        true
      );
      await this.loadMissions();
    } catch (error) {
      this.host.fail(error);
    }
  }
}
