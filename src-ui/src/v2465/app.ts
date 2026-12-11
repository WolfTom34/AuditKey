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
  MissionConfigDto,
  MissionSummaryDto,
  ReaderAxesDto,
  SecretHandleDto,
  UiEventDto,
  UiProjectionDto
} from "../types";
import { toView } from "./adapter";
import { button, notice } from "./components";
import { h } from "./dom";
import { setV2465 } from "./flag";
import { getLanguage, setLanguage, translateDocument } from "../i18n";
import { LICENSE_LABELS } from "./license";
import { auditorContent, loginContent } from "./screens/auditor";
import type {
  Designation,
  Handover,
  MissionsContext,
  OpenForm,
  ScreenContext
} from "./screens/context";
import { expiredContent } from "./screens/expired";
import { nouvelAuditContent, suiviContent } from "./screens/followup";
import { postesContent, posteContent, remediationContent } from "./screens/hosts";
import { missionsContent } from "./screens/missions";
import {
  cartContent,
  declarationContent,
  scanContent,
  securityContent
} from "./screens/network";
import { activationContent, companyContent, orderContent } from "./screens/order";
import { clotureContent, rapportContent } from "./screens/report";
import { shell, type JournalEntry, type ScreenGate, type ScreenId } from "./shell";
import "./theme.css";

type Level = "PAS_A_PAS" | "COMPRENDRE" | "DETAILS";

interface FocusSnapshot {
  readonly screen: ScreenId;
  readonly index: number;
  readonly start: number | null;
  readonly end: number | null;
}

const IMPLEMENTED: readonly ScreenId[] = [
  "commande",
  "activation",
  "entreprise",
  "auditeur",
  "login",
  "declaration",
  "scan",
  "carte",
  "securite",
  "postes",
  "poste",
  "remediation",
  "cloture",
  "rapport",
  "suivi",
  "nouvelAudit",
  "missions",
  "expired"
];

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
  private lastRenderedScreen: ScreenId | null = null;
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

  constructor(
    private readonly bridge: CockpitBridge,
    private readonly root: HTMLElement = document.body
  ) {}

  async start(): Promise<void> {
    document.body.classList.add("aak-v2465-host");
    try {
      this.projection = await this.bridge.getProjection();
    } catch {
      this.projection = null;
    }
    if (this.projection) this.screen = this.defaultScreen(this.projection);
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

  private defaultScreen(projection: UiProjectionDto): ScreenId {
    const state = projection.license?.status;
    if (state === "EXPIRED" || state === "TIME_UNAVAILABLE") return "expired";
    switch (projection.phase) {
      case "ACTIVATION":
        return "commande";
      case "PRESENTATION":
        return "entreprise";
      case "DECLARATIONS":
        return projection.stage5D07Done ? "login" : "auditeur";
      case "NETWORK":
        return projection.stage5D03Done ? "scan" : "declaration";
      case "HOSTS":
        return "postes";
      case "REPORT":
        return "cloture";
      case "CLOSED":
        return "rapport";
      default:
        return "commande";
    }
  }

  private navigate(screen: ScreenId): void {
    if (!IMPLEMENTED.includes(screen)) return;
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
    const focus = this.captureFocus();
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
      alfred: this.alfredText(view.license),
      alfredLevel: this.alfredLevel,
      journal,
      actions: this.actions(),
      hint: "V24.6.5 · 16 écrans et licence",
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
    this.restoreFocus(focus);
  }

  private renderWithoutMission(): void {
    const focus =
      this.lastRenderedScreen === "missions" ? this.captureFocus("missions") : null;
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
    this.restoreFocus(focus, "missions");
  }

  private captureFocus(screen: ScreenId = this.screen): FocusSnapshot | null {
    const active = document.activeElement;
    if (!(active instanceof HTMLElement) || active === document.body) return null;
    const focusables = this.focusableElements();
    const index = focusables.indexOf(active);
    if (index < 0) return null;
    if (active instanceof HTMLInputElement || active instanceof HTMLTextAreaElement) {
      return {
        screen,
        index,
        start: active.selectionStart,
        end: active.selectionEnd
      };
    }
    return { screen, index, start: null, end: null };
  }

  private restoreFocus(snapshot: FocusSnapshot | null, fallbackScreen?: ScreenId): void {
    const screen = fallbackScreen ?? this.screen;
    if (!snapshot || snapshot.screen !== screen) {
      this.focusTitle(screen, true);
      return;
    }
    const target = this.focusableElements()[snapshot.index];
    if (!target) {
      this.focusTitle(screen, true);
      return;
    }
    target.focus();
    if (
      snapshot.start !== null &&
      (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement)
    ) {
      try {
        target.setSelectionRange(snapshot.start, snapshot.end ?? snapshot.start);
      } catch {
        // Some input types reject selection ranges; focus is still preserved.
      }
    }
  }

  private focusableElements(): HTMLElement[] {
    return [
      ...this.ensureMount().querySelectorAll<HTMLElement>(
        'input,select,textarea,button,a[href],[tabindex]:not([tabindex="-1"])'
      )
    ];
  }

  private focusTitle(screen: ScreenId, force = false): void {
    if (!force && this.lastRenderedScreen === screen) return;
    this.lastRenderedScreen = screen;
    this.ensureMount().querySelector<HTMLElement>("#screenTitle")?.focus();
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
      this.error = String(error);
      this.render();
    }
  }

  private async openVolumeRecoveryWindow(): Promise<void> {
    if (!this.bridge.openSecretWindow) {
      this.error = "Fenêtre SECRET_UI indisponible.";
      this.render();
      return;
    }
    try {
      await this.bridge.openSecretWindow("recovery", 600_000);
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private withError(content: readonly Node[]): readonly Node[] {
    return this.error ? [notice("bad", this.error), ...content] : content;
  }

  private content(view: ReturnType<typeof toView>): readonly Node[] {
    const ctx = this.screenContext(view);
    switch (this.screen) {
      case "missions":
        return missionsContent(this.missionsContext());
      case "expired":
        return expiredContent(ctx);
      case "activation":
        return activationContent(ctx);
      case "entreprise":
        return companyContent(ctx);
      case "auditeur":
        return auditorContent(ctx);
      case "login":
        return loginContent(ctx);
      case "declaration":
        return declarationContent(ctx);
      case "scan":
        return scanContent(ctx);
      case "carte":
        return cartContent(ctx);
      case "securite":
        return securityContent(ctx);
      case "postes":
        return postesContent(ctx);
      case "poste":
        return posteContent(ctx);
      case "remediation":
        return remediationContent(ctx);
      case "cloture":
        return clotureContent(ctx);
      case "rapport":
        return rapportContent(ctx);
      case "suivi":
        return suiviContent(ctx);
      case "nouvelAudit":
        return nouvelAuditContent(ctx);
      default:
        return orderContent(ctx);
    }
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
      loadMissions: () => this.loadMissions(),
      openSelectedMission: () => this.openSelectedMission(),
      setNextAuditDue: (auditId, dueUtcS) => this.setNextAuditDue(auditId, dueUtcS),
      createNewAudit: (config) => this.createNewAudit(config),
      restoreVolumeRecovery: (keyAId, confirmReplace) =>
        this.restoreVolumeRecovery(keyAId, confirmReplace),
      rotateVolumePassphrase: (keyAId) => this.rotateVolumePassphrase(keyAId),
      archiveMission: (auditId) => this.archiveMission(auditId),
      purgeMission: (auditId) => this.purgeMission(auditId),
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
      activate: () => this.activate(),
      unlockOrder: () => this.unlockOrder(),
      createDirectorCode: () => this.createDirectorCode(),
      auditorEntry: () => this.auditorEntry(),
      renewAuditorCode: () => this.renewAuditorCode(),
      openHandover: () => this.openHandover(),
      importTargets: (file) => this.importTargets(file),
      validateCandidate: () => this.validateCandidate(),
      revealExportSecret: () => this.revealExportSecret(),
      openInternalReport: () => this.openInternalReport(),
      verifyExportAxes: () => this.verifyExportAxes(),
      deliverExportPackage: () => this.deliverExportPackage(),
      backupWithPassphrase: () => this.backupWithPassphrase()
    };
  }

  private actions(): Node {
    const back = button(
      "Revenir au cockpit classique",
      () => {
        setV2465(false);
        window.location.reload();
      },
      { variant: "ghost" }
    );
    const projection = this.projection;
    if (this.screen === "missions") {
      return h(
        "div",
        { class: "row" },
        projection
          ? button("Voir la commande", () => this.navigate("commande"), { variant: "primary" })
          : null,
        back
      );
    }
    if (this.screen === "expired") {
      return h(
        "div",
        { class: "row" },
        projection &&
        (projection.reportSections.length > 0 ||
          projection.exportState === "PUBLISHED_VERIFIED")
          ? button("Voir le rapport", () => this.navigate("rapport"), {
              variant: "primary"
            })
          : null,
        button("Voir les missions", () => this.navigate("missions")),
        back
      );
    }
    if (this.screen === "activation") {
      return h(
        "div",
        { class: "row" },
        projection && projection.phase !== "ACTIVATION"
          ? button("Continuer", () => this.navigate("entreprise"), { variant: "primary" })
          : null,
        button("Voir les missions", () => this.navigate("missions")),
        back
      );
    }
    if (this.screen === "entreprise") {
      return h(
        "div",
        { class: "row" },
        projection &&
        (projection.phase === "DECLARATIONS" ||
          projection.phase === "NETWORK" ||
          projection.phase === "HOSTS" ||
          projection.phase === "REPORT")
          ? button("Désigner l'auditeur", () => this.navigate("auditeur"), {
              variant: "primary"
            })
          : null,
        back
      );
    }
    if (this.screen === "auditeur") {
      return h(
        "div",
        { class: "row" },
        projection && !projection.stage5D07Done
          ? button("Aller à la connexion", () => this.navigate("login"))
          : null,
        back
      );
    }
    if (this.screen === "login") {
      return h("div", { class: "row" }, back);
    }
    if (this.screen === "commande") {
      return h(
        "div",
        { class: "row" },
        projection && projection.phase === "ACTIVATION"
          ? button("Passer à l'activation", () => this.navigate("activation"), {
              variant: "primary"
            })
          : null,
        button("Voir les missions", () => this.navigate("missions")),
        back
      );
    }
    if (this.screen === "declaration") {
      return h(
        "div",
        { class: "row" },
        projection?.stage5D03Done
          ? button("Passer au scan", () => this.navigate("scan"), { variant: "primary" })
          : null,
        button("Voir la carte", () => this.navigate("carte")),
        back
      );
    }
    if (this.screen === "scan") {
      return h(
        "div",
        { class: "row" },
        projection && projection.networkPairsDone > 0
          ? button("Voir la carte", () => this.navigate("carte"), { variant: "primary" })
          : null,
        projection && projection.networkPassState === "COMPLETED"
          ? button("Voir la sécurité", () => this.navigate("securite"))
          : null,
        back
      );
    }
    if (this.screen === "carte") {
      return h(
        "div",
        { class: "row" },
        button("Passer à la sécurité", () => this.navigate("securite"), {
          variant: "primary"
        }),
        back
      );
    }
    if (this.screen === "securite") {
      return h(
        "div",
        { class: "row" },
        button("Voir la carte", () => this.navigate("carte"), { variant: "primary" }),
        back
      );
    }
    if (this.screen === "postes") {
      return h(
        "div",
        { class: "row" },
        button("Voir la remédiation", () => this.navigate("remediation"), {
          variant: "primary"
        }),
        back
      );
    }
    if (this.screen === "poste") {
      return h(
        "div",
        { class: "row" },
        button("Retour aux postes", () => this.navigate("postes"), { variant: "primary" }),
        button("Voir la remédiation", () => this.navigate("remediation")),
        back
      );
    }
    if (this.screen === "remediation") {
      return h(
        "div",
        { class: "row" },
        button("Retour aux postes", () => this.navigate("postes"), { variant: "primary" }),
        back
      );
    }
    if (this.screen === "cloture") {
      return h(
        "div",
        { class: "row" },
        projection &&
        (projection.reportSections.length > 0 ||
          projection.reportState === "VALIDATED" ||
          projection.exportState === "PUBLISHED_VERIFIED")
          ? button("Voir le rapport", () => this.navigate("rapport"), { variant: "primary" })
          : null,
        back
      );
    }
    if (this.screen === "rapport") {
      return h(
        "div",
        { class: "row" },
        projection && !projection.closureRecordPresent
          ? button("Retour à la clôture", () => this.navigate("cloture"), {
              variant: "primary"
            })
          : null,
        projection?.closureRecordPresent
          ? button("Voir le suivi", () => this.navigate("suivi"), { variant: "primary" })
          : null,
        back
      );
    }
    if (this.screen === "suivi") {
      const closed = this.missions.some(
        (mission) => mission.closedAtUtcS !== null && mission.state !== "PURGED"
      );
      return h(
        "div",
        { class: "row" },
        projection?.license?.status === "ACTIVE" && closed
          ? button("Préparer un nouvel audit", () => this.navigate("nouvelAudit"), {
              variant: "primary"
            })
          : null,
        back
      );
    }
    if (this.screen === "nouvelAudit") {
      return h(
        "div",
        { class: "row" },
        button("Retour au suivi", () => this.navigate("suivi"), { variant: "primary" }),
        back
      );
    }
    return h(
      "div",
      { class: "row" },
      button("Voir les missions", () => this.navigate("missions"), { variant: "primary" }),
      back
    );
  }

  private alfredText(state: string | null): Node {
    switch (this.screen) {
      case "activation":
        return h(
          "p",
          {},
          "L'Envelope ID relie la clé au contrat. Il n'authentifie pas personnellement le dirigeant et ne sert jamais de clé de déchiffrement."
        );
      case "entreprise":
        return h(
          "p",
          {},
          "Les informations viennent de la commande V2 et sont en lecture seule. Elles ne modifient aucun verdict."
        );
      case "auditeur":
        return h(
          "p",
          {},
          "D02, D04, D05, D06 et D07 suivent l'ordre strict. Les codes passent par la fenêtre sécurisée, jamais par la page."
        );
      case "login":
        return h(
          "p",
          {},
          "Le code auditeur ouvre une session de 72 h. Il ne déverrouille pas le verrou d'inactivité de 10 minutes."
        );
      case "declaration":
        return h(
          "p",
          {},
          "D03 fige le périmètre. Le BYOD est exclu par défaut et une observation ne crée aucune inclusion automatique."
        );
      case "scan":
        return h(
          "p",
          {},
          "Aucun paquet actif avant l'approbation du plan de découverte. R20 reste une sonde active séparée."
        );
      case "carte":
        return h(
          "p",
          {},
          "La carte compare le déclaré et l'observé. Une observation ne crée aucune inclusion automatique."
        );
      case "securite":
        return h(
          "p",
          {},
          "Les constats réseau sont en lecture seule. Les corrections passent par les décisions et les EC qualifiées."
        );
      case "postes":
        return h(
          "p",
          {},
          "Chaque poste est audité localement, l'un après l'autre. La clé ne réalise aucun audit distant."
        );
      case "poste":
        return h(
          "p",
          {},
          "La baseline initiale n'est jamais écrasée. Les décisions sont tracées et les EC restent en quatre étapes."
        );
      case "remediation":
        return h(
          "p",
          {},
          "Une EC se propose, s'approuve, s'exécute puis se vérifie par relecture indépendante. Le rollback est disponible après application."
        );
      case "cloture":
        return h(
          "p",
          {},
          "La clôture exige la couverture, les gates et une validation dirigeant. La date du prochain audit sera enregistrée dans le registre v3."
        );
      case "rapport":
        return h(
          "p",
          {},
          "Le rapport contient neuf sections publiques. L'annexe interne reste dans U11, sans PDF clair ni impression navigateur."
        );
      case "suivi":
        return h(
          "p",
          {},
          "Le suivi affiche la licence, la séquence et la date du prochain audit. Un audit en retard est signalé sans prolonger la licence."
        );
      case "nouvelAudit":
        return h(
          "p",
          {},
          "Un nouvel audit exige l'audit précédent clôturé, une licence ACTIVE et la séquence suivante. Le rescan comparatif apparaîtra dans la carte après le scan."
        );
      case "expired":
        return h(
          "p",
          {},
          "La licence est expirée ou le temps n'est pas qualifié. Aucun nouvel audit ne peut démarrer ; l'audit existant reste consultable."
        );
      case "missions":
        return h(
          "p",
          {},
          "Le registre affiche un statut non autoritaire. La licence et le snapshot de mission font foi."
        );
      default:
        return h(
          "p",
          {},
          state
            ? "Vérifiez le récapitulatif de la commande et l'état de la licence. Aucun code ni secret n'est affiché ici."
            : "Aucune licence n'est encore enregistrée. L'activation de la clé démarrera la licence de 365 jours."
        );
    }
  }

  private async dispatch(event: UiEventDto): Promise<void> {
    this.error = null;
    const previousPhase = this.projection?.phase;
    try {
      this.projection = await this.bridge.dispatch(event);
      if (!previousPhase || this.projection.phase !== previousPhase) {
        this.screen = this.defaultScreen(this.projection);
      }
      this.render();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async promptSecret(
    purpose:
      | "DIRECTOR_CODE"
      | "AUDITOR_CODE"
      | "ORDER_PASSPHRASE"
      | "BACKUP_PASSPHRASE"
      | "VOLUME_RECOVERY_CODE"
      | "VOLUME_NEW_PASSPHRASE"
      | "VOLUME_OLD_PASSPHRASE",
    title: string
  ): Promise<SecretHandleDto | null> {
    if (!this.bridge.promptSecret) {
      this.error = "Fenêtre sécurisée indisponible : aucun code n'est saisi dans la page.";
      this.render();
      return null;
    }
    try {
      return await this.bridge.promptSecret(purpose, title);
    } catch (error) {
      this.error = String(error);
      this.render();
      return null;
    }
  }

  private async activate(): Promise<void> {
    if (!this.envelope.trim()) {
      this.error = "Envelope ID requis.";
      this.render();
      return;
    }
    await this.dispatch({ type: "activate", envelopeId: this.envelope.trim() });
  }

  private async unlockOrder(): Promise<void> {
    const handle = await this.promptSecret("ORDER_PASSPHRASE", "Mot de passe de commande");
    if (handle) {
      await this.dispatch({ type: "stage3UnlockOrder", orderPassphrase: handle });
    }
  }

  private async createDirectorCode(): Promise<void> {
    const handle = await this.promptSecret("DIRECTOR_CODE", "Créer le code dirigeant");
    if (handle) {
      await this.dispatch({ type: "stage5D04", directorSecret: handle });
    }
  }

  private async auditorEntry(): Promise<void> {
    const handle = await this.promptSecret("AUDITOR_CODE", "Saisir le code auditeur");
    if (handle) {
      await this.dispatch({ type: "stage5D07AuditorEntry", auditorSecret: handle });
    }
  }

  private async renewAuditorCode(): Promise<void> {
    const handle = await this.promptSecret(
      "DIRECTOR_CODE",
      "Autoriser le renouvellement du code auditeur"
    );
    if (!handle) return;
    await this.dispatch({ type: "resumeDirector", directorSecret: handle });
    if (this.projection?.directorSessionActive) {
      await this.dispatch({ type: "stage5D06IssueAuditor" });
    }
  }

  private async openHandover(): Promise<void> {
    if (!this.bridge.openSecretWindow) {
      this.error = "Fenêtre de remise indisponible : le code n'est jamais affiché dans la page.";
      this.render();
      return;
    }
    try {
      await this.bridge.openSecretWindow("handover");
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async importTargets(file: File): Promise<void> {
    try {
      const bytes = new Uint8Array(await file.arrayBuffer());
      await this.dispatch({ type: "stage6ImportTargets", content: Array.from(bytes) });
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async validateCandidate(): Promise<void> {
    const handle = await this.promptSecret(
      "DIRECTOR_CODE",
      "Valider le rapport en tant que dirigeant"
    );
    if (!handle) return;
    await this.dispatch({
      type: "stage8ValidateDirector",
      presentedCandidateDigest: this.projection?.candidateDigest ?? "",
      directorSecret: handle
    });
  }

  private async revealExportSecret(): Promise<void> {
    await this.dispatch({ type: "stage8RevealExportSecret" });
    if (this.bridge.openSecretWindow) {
      try {
        await this.bridge.openSecretWindow(
          "export",
          this.projection?.secretRemainingMs ?? null
        );
      } catch (error) {
        this.error = String(error);
        this.render();
      }
    }
  }

  private async openInternalReport(): Promise<void> {
    try {
      await this.bridge.openReportReader();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async verifyExportAxes(): Promise<void> {
    try {
      this.exportAxes = await this.bridge.verifyExportAxes();
      this.render();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async deliverExportPackage(): Promise<void> {
    try {
      this.exportDelivery = await this.bridge.deliverExportPackage();
      this.render();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async backupWithPassphrase(): Promise<void> {
    const handle = await this.promptSecret(
      "BACKUP_PASSPHRASE",
      "Phrase secrète de sauvegarde"
    );
    if (handle) {
      await this.dispatch({
        type: "stage8BackupAndCloseWithPassphrase",
        backupPassphrase: handle
      });
    }
  }

  private async setNextAuditDue(auditId: string, dueUtcS: number): Promise<void> {
    try {
      await this.bridge.setNextAuditDue(this.keyADir, auditId, dueUtcS);
      await this.loadMissions();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async createNewAudit(config: MissionConfigDto): Promise<void> {
    this.error = null;
    try {
      this.projection = await this.bridge.createMission(config);
      this.screen = this.defaultScreen(this.projection);
      void this.captureVolumeRecovery(this.projection);
      this.render();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async restoreVolumeRecovery(
    keyAId: string,
    confirmReplace: boolean
  ): Promise<void> {
    if (!this.keyADir.trim() || !keyAId.trim()) {
      this.error = "Complétez le chemin de la Clé A et le Key A ID.";
      this.render();
      return;
    }
    const volumeRoot = this.keyADir.trim();
    if (
      confirmReplace &&
      !window.confirm(`Remplacer l'enveloppe volume de ${volumeRoot} ?`)
    ) {
      return;
    }
    const recoveryCode = await this.promptSecret(
      "VOLUME_RECOVERY_CODE",
      "Code de récupération — Clé A"
    );
    if (!recoveryCode) return;
    const newPassphrase = await this.promptSecret(
      "VOLUME_NEW_PASSPHRASE",
      "Nouvelle phrase — Clé A"
    );
    if (!newPassphrase) return;
    try {
      await this.bridge.restoreVolumeRecovery({
        keyADir: volumeRoot,
        keyAId: keyAId.trim(),
        recoveryCode,
        newPassphrase,
        confirmReplace
      });
      this.error = null;
      this.render();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async rotateVolumePassphrase(keyAId: string): Promise<void> {
    if (!this.keyADir.trim() || !keyAId.trim()) {
      this.error = "Complétez le chemin de la Clé A et le Key A ID.";
      this.render();
      return;
    }
    const oldPassphrase = await this.promptSecret(
      "VOLUME_OLD_PASSPHRASE",
      "Phrase actuelle — Clé A"
    );
    if (!oldPassphrase) return;
    const newPassphrase = await this.promptSecret(
      "VOLUME_NEW_PASSPHRASE",
      "Nouvelle phrase — Clé A"
    );
    if (!newPassphrase) return;
    try {
      await this.bridge.rotateVolumePassphrase({
        keyADir: this.keyADir.trim(),
        keyAId: keyAId.trim(),
        oldPassphrase,
        newPassphrase
      });
      this.error = null;
      this.render();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async archiveMission(auditId: string): Promise<void> {
    if (!window.confirm("Archiver cette mission ? Elle quittera la liste de travail.")) {
      return;
    }
    try {
      await this.bridge.archiveMission(this.keyADir, auditId);
      await this.loadMissions();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async purgeMission(auditId: string): Promise<void> {
    if (!window.confirm("Purger définitivement cette mission ? Un tombstone conservera la séquence.")) {
      return;
    }
    const director = await this.promptSecret("DIRECTOR_CODE", "Code dirigeant — purge");
    if (!director) return;
    try {
      await this.bridge.purgeMission(this.keyADir, auditId, director, true);
      await this.loadMissions();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async loadMissions(): Promise<void> {
    this.missionError = null;
    try {
      this.missions = await this.bridge.listMissions(this.keyADir);
    } catch (error) {
      this.missions = [];
      this.missionError = `Lecture impossible : ${String(error)}`;
    }
    this.render();
  }

  private async openSelectedMission(): Promise<void> {
    if (
      !this.openForm.auditId ||
      !this.openForm.keyAId.trim() ||
      !this.openForm.keyBDir.trim() ||
      !this.openForm.envelopeId.trim() ||
      !this.keyADir.trim()
    ) {
      this.error =
        "Choisissez une mission et complétez le chemin de la Clé A, Key A ID, Clé B et Envelope ID.";
      this.render();
      return;
    }
    const config: MissionConfigDto = {
      auditId: this.openForm.auditId,
      keyAId: this.openForm.keyAId.trim(),
      assetId: this.openForm.assetId,
      keyADir: this.keyADir.trim(),
      keyBDir: this.openForm.keyBDir.trim(),
      envelopeId: this.openForm.envelopeId.trim(),
      environment: this.openForm.environment,
      targetOs: this.openForm.targetOs,
      networkMode: this.openForm.networkMode,
      freeBytes: 10_485_760,
      backupBRealTest: false
    };
    this.error = null;
    try {
      this.projection = await this.bridge.openMission(config);
      this.screen = this.defaultScreen(this.projection);
      void this.captureVolumeRecovery(this.projection);
      this.render();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }
}
