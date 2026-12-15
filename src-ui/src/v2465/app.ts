/**
 * Entrée V24.6.5 derrière flag.
 *
 * Contrôleur : état, shell, navigation, actions et contexte d'écran. Les écrans sont des
 * modules séparés (`screens/`) qui ne calculent aucun verdict, priorité, risque ou droit.
 * Aucun code ni secret n'est affiché dans la page : les saisies passent par `SECRET_UI`.
 */

import type { CockpitBridge } from "../bridge";
import type {
  ExportDeliveryDto,
  MissionSummaryDto,
  ReaderAxesDto,
  SecretHandleDto,
  UiEventDto,
  UiProjectionDto
} from "../types";
import { toView } from "./adapter";
import { button, notice } from "./components";
import { h } from "./dom";
import { getLanguage, setLanguage, translateDocument } from "../i18n";
import { LICENSE_LABELS } from "./license";
import type {
  Designation,
  Handover,
  MissionsContext,
  OpenForm,
  ScreenContext,
  SecretPurpose
} from "./screens/context";
import { missionsContent } from "./screens/missions";
import { shell, type JournalEntry, type ScreenGate, type ScreenId } from "./shell";
import "./theme.css";
import { formatError } from "../errors";
import { screenActions } from "./app/actions";
import { alfredText } from "./app/alfred";
import { screenContent } from "./app/content";
import { FocusKeeper } from "./app/focus";
import { MissionsActions } from "./app/missions";
import { IMPLEMENTED_SCREENS, defaultScreen } from "./app/navigation";
import { WorkflowActions } from "./app/workflow";

type Level = "PAS_A_PAS" | "COMPRENDRE" | "DETAILS";

export class V2465App {
  private projection: UiProjectionDto | null = null;
  private screen: ScreenId = "commande";
  private language: "fr" | "en" = getLanguage();
  private theme: "light" | "dark" = "light";
  private alfredLevel: Level = "COMPRENDRE";
  private missions: readonly MissionSummaryDto[] = [];
  private missionError: string | null = null;
  private keyADir = "";
  private envelope = "";
  private designation: Designation = "OTHER";
  private handover: Handover = "DECLARED_DELIVERED";
  private selectedHostSlot: number | null = null;
  private exportAxes: ReaderAxesDto | null = null;
  private exportDelivery: ExportDeliveryDto | null = null;
  private error: string | null = null;
  private volumeRecoveryPending = false;
  private volumeRecoveryConfirmed = false;
  private unsubscribe: (() => void) | null = null;
  private mount: HTMLElement | null = null;
  private openForm: OpenForm = {
    auditId: "",
    assetId: "",
    keyAId: "",
    keyBDir: "",
    envelopeId: "",
    environment: "TEST",
    targetOs: "MACOS",
    networkMode: "SIMULATED"
  };
  private readonly focus: FocusKeeper;
  private readonly workflow: WorkflowActions;
  private readonly missionsActions: MissionsActions;

  constructor(
    private readonly bridge: CockpitBridge,
    private readonly root: HTMLElement = document.body
  ) {
    this.focus = new FocusKeeper(() => this.ensureMount());
    this.workflow = new WorkflowActions({
      bridge: this.bridge,
      projection: () => this.projection,
      envelope: () => this.envelope,
      dispatch: (event) => this.dispatch(event),
      promptSecret: (purpose, title) => this.promptSecret(purpose, title),
      setExportAxes: (value) => {
        this.exportAxes = value;
      },
      setExportDelivery: (value) => {
        this.exportDelivery = value;
      },
      render: () => this.render(),
      fail: (error) => this.fail(error)
    });
    this.missionsActions = new MissionsActions({
      bridge: this.bridge,
      keyADir: () => this.keyADir,
      openForm: () => this.openForm,
      setMissions: (value) => {
        this.missions = value;
      },
      setMissionError: (value) => {
        this.missionError = value;
      },
      setError: (value) => {
        this.error = value;
      },
      promptSecret: (purpose, title) => this.promptSecret(purpose, title),
      adoptProjection: (value) => this.adoptProjection(value),
      render: () => this.render(),
      fail: (error) => this.fail(error)
    });
  }

  async start(): Promise<void> {
    document.body.classList.add("aak-v2465-host");
    try {
      this.projection = await this.bridge.getProjection();
    } catch {
      this.projection = null;
    }
    if (this.projection) this.screen = defaultScreen(this.projection);
    if (this.projection) void this.captureVolumeRecovery(this.projection);
    this.unsubscribe = await this.bridge.onProjectionChanged((projection) => {
      this.projection = projection;
      void this.captureVolumeRecovery(projection);
      this.render();
    });
    this.render();
  }

  stop(): void {
    this.unsubscribe?.();
    this.unsubscribe = null;
  }

  private ensureMount(): HTMLElement {
    if (this.mount) return this.mount;
    if (this.root === document.body) {
      const container = document.createElement("div");
      container.id = "aak-v2465";
      this.root.replaceChildren(container);
      this.mount = container;
    } else {
      this.mount = this.root;
    }
    return this.mount;
  }

  private navigate(screen: ScreenId): void {
    if (!IMPLEMENTED_SCREENS.includes(screen)) return;
    if (screen === "auditeur" && this.projection?.auditorMode) {
      this.designation = this.projection.auditorMode === "SELF" ? "SELF" : "OTHER";
    }
    this.error = null;
    this.screen = screen;
    this.render();
  }

  private render(): void {
    if (!this.projection) {
      this.renderWithoutMission();
      return;
    }
    const focus = this.focus.capture(this.screen);
    const view = toView(this.projection, this.screen);
    const gates: ScreenGate[] = Object.entries(view.gates).map(([screen, reason]) => ({
      screen: screen as ScreenId,
      allowed: false,
      reasonText: reason
    }));
    const journal: JournalEntry[] = view.notices.map((text, index) => ({
      time: `#${index + 1}`,
      who: "AAK",
      text
    }));
    const license = view.license
      ? {
          state: view.license,
          label: LICENSE_LABELS[view.license][this.language],
          detail: view.license === "ACTIVE" ? "365 j + 15 j" : undefined
        }
      : undefined;
    const root = shell({
      screen: this.screen,
      language: this.language,
      theme: this.theme,
      missionName: view.company?.name,
      license,
      gates,
      alfred: alfredText(this.screen, view.license),
      alfredLevel: this.alfredLevel,
      journal,
      actions: this.actions(),
      hint: "V25 · 16 écrans et licence",
      children: this.withError([...this.volumeRecoveryBanner(), ...this.content(view)]),
      onLanguageChange: (language) => {
        this.language = language;
        this.render();
      },
      onThemeChange: (theme) => {
        this.theme = theme;
        this.render();
      },
      onAlfredLevel: (level) => {
        this.alfredLevel = level;
        this.render();
      }
    });
    this.ensureMount().replaceChildren(root);
    setLanguage(this.language);
    translateDocument(this.ensureMount());
    this.focus.restore(focus, this.screen);
  }

  private renderWithoutMission(): void {
    const focus = this.focus.wasRendered("missions")
      ? this.focus.capture("missions")
      : null;
    const root = shell({
      screen: "missions",
      language: this.language,
      theme: this.theme,
      license: undefined,
      gates: [],
      alfred: h(
        "p",
        {},
        "Aucune mission n'est ouverte. Choisissez une mission dans la liste ou créez-en une dans le cockpit classique."
      ),
      alfredLevel: this.alfredLevel,
      journal: [],
      actions: this.actions(),
      hint: "Aucune projection disponible",
      children: this.withError(missionsContent(this.missionsContext())),
      onLanguageChange: (language) => {
        this.language = language;
        this.render();
      },
      onThemeChange: (theme) => {
        this.theme = theme;
        this.render();
      },
      onAlfredLevel: (level) => {
        this.alfredLevel = level;
        this.render();
      }
    });
    this.ensureMount().replaceChildren(root);
    setLanguage(this.language);
    translateDocument(this.ensureMount());
    this.focus.restore(focus, "missions");
  }

  private async captureVolumeRecovery(projection: UiProjectionDto): Promise<void> {
    if (projection.volumeRecoveryHandle && !this.volumeRecoveryConfirmed) {
      this.volumeRecoveryPending = true;
      this.render();
    }
  }

  private volumeRecoveryBanner(): readonly Node[] {
    if (this.volumeRecoveryConfirmed || !this.volumeRecoveryPending) return [];
    return [
      notice(
        "warn",
        "Un code de récupération du volume vient d'être créé. Affichez-le dans la fenêtre SECRET_UI, conservez-le hors ligne et séparément du kit volume_recovery.aakr. Sans lui, une phrase volume perdue est irrécupérable."
      ),
      button(
        "Afficher le code dans SECRET_UI",
        () => {
          void this.openVolumeRecoveryWindow();
        },
        { variant: "primary" }
      ),
      button("Vérifier la confirmation", () => {
        void this.checkVolumeRecoveryStatus();
      })
    ];
  }

  private async checkVolumeRecoveryStatus(): Promise<void> {
    try {
      const confirmed = await this.bridge.volumeRecoveryStatus();
      if (confirmed) {
        this.volumeRecoveryConfirmed = true;
        this.volumeRecoveryPending = false;
      } else {
        this.error =
          "Le code n'est pas encore confirmé dans la fenêtre SECRET_UI.";
      }
      this.render();
    } catch (error) {
      this.fail(error);
    }
  }

  private async openVolumeRecoveryWindow(): Promise<void> {
    if (!this.bridge.openSecretWindow) {
      this.fail("Fenêtre SECRET_UI indisponible.");
      return;
    }
    try {
      await this.bridge.openSecretWindow("recovery", 600_000);
    } catch (error) {
      this.fail(error);
    }
  }

  private withError(content: readonly Node[]): readonly Node[] {
    return this.error ? [notice("bad", this.error), ...content] : content;
  }

  private content(view: ReturnType<typeof toView>): readonly Node[] {
    return screenContent(this.screen, this.screenContext(view), this.missionsContext());
  }

  private missionsContext(): MissionsContext {
    return {
      missions: this.missions,
      missionError: this.missionError,
      keyADir: this.keyADir,
      openForm: this.openForm,
      setKeyADir: (value) => {
        this.keyADir = value;
      },
      setOpenForm: <K extends keyof OpenForm>(key: K, value: OpenForm[K]) => {
        this.openForm[key] = value;
      },
      selectMission: (mission) => {
        this.openForm.auditId = mission.auditId;
        this.openForm.assetId = mission.assetId;
      },
      loadMissions: () => this.missionsActions.loadMissions(),
      openSelectedMission: () => this.missionsActions.openSelectedMission(),
      setNextAuditDue: (auditId, dueUtcS) =>
        this.missionsActions.setNextAuditDue(auditId, dueUtcS),
      createNewAudit: (config) => this.missionsActions.createNewAudit(config),
      restoreVolumeRecovery: (keyAId, confirmReplace) =>
        this.missionsActions.restoreVolumeRecovery(keyAId, confirmReplace),
      rotateVolumePassphrase: (keyAId) =>
        this.missionsActions.rotateVolumePassphrase(keyAId),
      archiveMission: (auditId) => this.missionsActions.archiveMission(auditId),
      purgeMission: (auditId) => this.missionsActions.purgeMission(auditId),
      render: () => this.render()
    };
  }

  private screenContext(view: ReturnType<typeof toView>): ScreenContext {
    return {
      ...this.missionsContext(),
      projection: this.projection!,
      view,
      language: this.language,
      envelope: this.envelope,
      designation: this.designation,
      handover: this.handover,
      selectedHostSlot: this.selectedHostSlot,
      exportAxes: this.exportAxes,
      exportDelivery: this.exportDelivery,
      setEnvelope: (value) => {
        this.envelope = value;
      },
      setDesignation: (value) => {
        this.designation = value;
      },
      setHandover: (value) => {
        this.handover = value;
      },
      selectHost: (slot) => {
        this.selectedHostSlot = slot;
      },
      setError: (message) => {
        this.error = message;
        this.render();
      },
      navigate: (screen) => this.navigate(screen),
      dispatch: (event) => this.dispatch(event),
      promptSecret: (purpose, title) => this.promptSecret(purpose, title),
      activate: () => this.workflow.activate(),
      unlockOrder: () => this.workflow.unlockOrder(),
      createDirectorCode: () => this.workflow.createDirectorCode(),
      auditorEntry: () => this.workflow.auditorEntry(),
      renewAuditorCode: () => this.workflow.renewAuditorCode(),
      openHandover: () => this.workflow.openHandover(),
      importTargets: (file) => this.workflow.importTargets(file),
      validateCandidate: () => this.workflow.validateCandidate(),
      revealExportSecret: () => this.workflow.revealExportSecret(),
      openInternalReport: () => this.workflow.openInternalReport(),
      verifyExportAxes: () => this.workflow.verifyExportAxes(),
      deliverExportPackage: () => this.workflow.deliverExportPackage(),
      backupWithPassphrase: () => this.workflow.backupWithPassphrase()
    };
  }

  private actions(): Node {
    const navigation = screenActions({
      screen: this.screen,
      projection: this.projection,
      missions: this.missions,
      onNavigate: (screen) => this.navigate(screen)
    });
    if (!this.projection) return navigation;
    const pause = button(
      this.projection.safePaused ? "Reprendre la mission" : "Pause sûre",
      () => {
        void this.dispatch({
          type: this.projection?.safePaused ? "resumeSafe" : "pauseSafe"
        });
      },
      { variant: "ghost" }
    );
    return h("div", { class: "row" }, pause, navigation);
  }

  private async dispatch(event: UiEventDto): Promise<void> {
    this.error = null;
    const previousPhase = this.projection?.phase;
    try {
      this.projection = await this.bridge.dispatch(event);
      if (!previousPhase || this.projection.phase !== previousPhase) {
        this.screen = defaultScreen(this.projection);
      }
      this.render();
    } catch (error) {
      this.fail(error);
    }
  }

  private async promptSecret(
    purpose: SecretPurpose,
    title: string
  ): Promise<SecretHandleDto | null> {
    if (!this.bridge.promptSecret) {
      this.fail("Fenêtre sécurisée indisponible : aucun code n'est saisi dans la page.");
      return null;
    }
    try {
      return await this.bridge.promptSecret(purpose, title);
    } catch (error) {
      this.fail(error);
      return null;
    }
  }

  private adoptProjection(projection: UiProjectionDto): void {
    this.projection = projection;
    this.screen = defaultScreen(projection);
    void this.captureVolumeRecovery(projection);
    this.render();
  }

  private fail(error: unknown): void {
    this.error = formatError(error);
    this.render();
  }
}
