import type { CockpitBridge } from "./bridge";
import type {
  MissionConfigDto,
  ReaderAxesDto,
  SecretHandleDto,
  Stage4EventDto,
  MissionSummaryDto,
  UiEventDto,
  UiProjectionDto
} from "./types";
import { SecretUi } from "./secret-ui";
import { IncidentConsole } from "./incidents";
import { getLanguage, t, translateDocument } from "./i18n";
import { formatError } from "./errors";
import { applyDisplayMode } from "./display-mode";
import { DialogFocus } from "./dialog-focus";
import {
  PHASES,
  NODE_DETAILS,
  originLabel,
  phaseIndex,
  defaultNode,
  alfredContent,
  decisionText,
  capabilityTable,
  COMPLETENESS_POLICY_RESOLVED
} from "./cockpit-data";
import {
  el,
  escapeHtml,
  value,
  trimmedValue,
  sectionValue,
  modeValue,
  checked,
  setText
} from "./dom";
import {
  isSafeEcToken,
  isSafePackageRef,
  amGuidanceSection,
  ecProposalForm,
  h26DeclarationForm,
  newMissionForm
} from "./cockpit-render";



function parcStateLabel(state: string): string {
  switch (state) {
    case "DECLARED":
      return "Déclaré";
    case "OBSERVED":
      return "Observé";
    case "CONFIRMED":
      return "Confirmé";
    case "TO_IDENTIFY":
      return "À identifier";
    case "TO_QUALIFY":
      return "À qualifier";
    case "EXCLUDED":
      return "Exclu";
    default:
      return "État inconnu";
  }
}

function hostStateLabel(state: string): string {
  switch (state) {
    case "INCLUDED":
      return "À auditer";
    case "BASELINE_OPEN":
      return "Collecte en cours";
    case "BASELINE_CLOSED":
      return "Collecte clôturée";
    case "MODULES_OPEN":
      return "Bilan en cours";
    case "CLOSED":
      return "Terminé";
    default:
      return "État inconnu";
  }
}

function hostStatusLabel(status: string): string {
  switch (status) {
    case "UNDETERMINED":
      return "À terminer — profil non arbitré";
    case "A_TERMINER":
      return "À terminer";
    case "COMPLET":
      return "Complet";
    default:
      return "Statut inconnu";
  }
}

export function formatReaderAxes(axes: ReaderAxesDto): string {
  return `T1.1 · intégrité=${axes.integrity} · identité=${axes.identity} · confiance=${axes.trust} · temps=${axes.time} · fraîcheur=${axes.freshness} · divulgation=${axes.disclosure} · binding=${axes.recipientBinding} · build=${axes.osBuild} · profil=${axes.encryptionProfile}`;
}

export class CockpitApp {
  private readonly steps = el<HTMLElement>("steps");
  private readonly phaseNo = el<HTMLElement>("phaseNo");
  private readonly phaseText = el<HTMLElement>("phaseText");
  private readonly originBadge = el<HTMLElement>("originBadge");
  private readonly sessionBadge = el<HTMLElement>("sessionBadge");
  private readonly coverageBadge = el<HTMLElement>("coverageBadge");
  private readonly statusBanners = el<HTMLElement>("statusBanners");
  private readonly notices = el<HTMLElement>("notices");
  private readonly mapTitle = el<HTMLElement>("mapTitle");
  private readonly mapText = el<HTMLElement>("mapText");
  private readonly mapStatus = el<HTMLElement>("mapStatus");
  private readonly mapHint = el<HTMLElement>("mapHint");
  private readonly detailName = el<HTMLElement>("detailName");
  private readonly detailText = el<HTMLElement>("detailText");
  private readonly detailOrigin = el<HTMLElement>("detailOrigin");
  private readonly detailTrust = el<HTMLElement>("detailTrust");
  private readonly detailAction = el<HTMLElement>("detailAction");
  private readonly alfredMessage = el<HTMLElement>("alfredMessage");
  private readonly alfredNote = el<HTMLElement>("alfredNote");
  private readonly whatDecide = el<HTMLElement>("whatDecide");
  private readonly tuiTitle = el<HTMLElement>("tuiTitle");
  private readonly tuiLead = el<HTMLElement>("tuiLead");
  private readonly terminalLabel = el<HTMLElement>("terminalLabel");
  private readonly terminalState = el<HTMLElement>("terminalState");
  private readonly question = el<HTMLElement>("question");
  private readonly help = el<HTMLElement>("help");
  private readonly choices = el<HTMLElement>("choices");
  private readonly trace = el<HTMLElement>("trace");
  private readonly saveBtn = el<HTMLButtonElement>("saveBtn");
  private readonly backLink = el<HTMLAnchorElement>("backLink");
  private readonly capabilityFocus = new DialogFocus(el<HTMLDivElement>("capabilityDrawer"));
  private readonly secretUi: SecretUi;
  private readonly incidents: IncidentConsole;
  private projection: UiProjectionDto | null = null;
  private busy = false;
  private error: string | null = null;
  private projectionRequest = 0;
  private alfredToken = 0;
  private selectedNode = "scope";
  private lastPhase: string | null = null;
  private testHarness = false;
  private detailsMode = false;
  private alfredMode: "PAS_A_PAS" | "COMPRENDRE" | "DETAILS" = "COMPRENDRE";

  constructor(private readonly bridge: CockpitBridge) {
    this.secretUi = new SecretUi(bridge);
    this.incidents = new IncidentConsole(
      bridge,
      (projection) => this.apply(projection),
      (message) => this.showError(message)
    );

    this.saveBtn.addEventListener("click", () => void this.refresh());
    this.backLink.addEventListener("click", (event) => {
      event.preventDefault();
      this.showLimits();
    });
    el<HTMLButtonElement>("resumeBtn").addEventListener("click", () => void this.refresh());
    el<HTMLButtonElement>("explainBtn").addEventListener("click", () => void this.loadAlfred(true));
    el<HTMLButtonElement>("capabilityBtn").addEventListener("click", () => void this.showCapabilities());
    el<HTMLButtonElement>("incidentBtn").addEventListener("click", () => this.incidents.show());
    el<HTMLButtonElement>("capabilityClose").addEventListener("click", () => {
      this.capabilityFocus.close();
    });
    document.addEventListener("keydown", (event) => {
      if (!this.capabilityFocus.isOpen) {
        return;
      }
      this.capabilityFocus.trap(event);
      if (event.key === "Escape") {
        this.capabilityFocus.close();
      }
    });
    const toggleMap = el<HTMLButtonElement>("toggleMap");
    toggleMap.addEventListener("click", () => {
      const paused = el<HTMLDivElement>("stage").classList.toggle("map-paused");
      toggleMap.setAttribute("aria-pressed", String(paused));
    });
    el<HTMLButtonElement>("detailsBtn").addEventListener("click", () => {
      this.detailsMode = !this.detailsMode;
      this.refreshLanguage();
    });
    el<HTMLSelectElement>("alfredMode").addEventListener("change", () => {
      const value = el<HTMLSelectElement>("alfredMode").value;
      this.alfredMode = value === "PAS_A_PAS" || value === "DETAILS" ? value : "COMPRENDRE";
      void this.loadAlfred(true);
    });
    el<HTMLButtonElement>("sendContext").addEventListener("click", () => {
      const detail = NODE_DETAILS[this.selectedNode];
      this.help.textContent = `${detail.name} — ${detail.text} ${detail.origin}.`;
    });
    document.querySelectorAll<HTMLButtonElement>(".story-node").forEach((node) => {
      node.addEventListener("click", () => {
        const name = node.dataset.node ?? "scope";
        this.selectNode(name);
      });
    });
  }

  /** Re-renders the current state in the selected language. */
  refreshLanguage(): void {
    if (this.projection) {
      this.render();
    } else {
      this.renderNewMission();
    }
  }

  async start(): Promise<void> {
    try {
      this.testHarness = (await this.bridge.runtimeProfile()) === "test-harness";
    } catch {
      this.testHarness = false;
    }
    if (!this.testHarness || !this.bridge.injectIncident) {
      document.getElementById("incidentBtn")?.classList.add("hidden");
    }
    void this.bridge.onProjectionChanged((projection) => this.apply(projection));
    try {
      const projection = await this.bridge.getProjection();
      if (projection) {
        this.apply(projection);
      } else {
        this.renderNewMission();
      }
    } catch (error) {
      this.showError(formatError(error));
      this.renderNewMission();
    }
  }

  private apply(projection: UiProjectionDto): void {
    this.projectionRequest += 1;
    this.projection = projection;
    this.error = null;
    this.busy = false;
    this.render();
    void this.loadAlfred(false);
  }

  private render(): void {
    if (!this.projection) {
      this.renderNewMission();
      return;
    }
    const projection = this.projection;
    const index = phaseIndex(projection);
    this.phaseNo.textContent = `${PHASES[index]?.number ?? "05"} / 05`;
    const details = el<HTMLButtonElement>("detailsBtn");
    details.textContent = this.detailsMode ? t("Masquer les détails") : t("Détails");
    details.setAttribute("aria-pressed", String(this.detailsMode));
    el<HTMLSelectElement>("alfredMode").value = this.alfredMode;
    this.phaseText.textContent = PHASES[index]?.text ?? "Mission close.";
    const origin = originLabel(projection);
    this.originBadge.textContent = origin.label;
    this.originBadge.className = `badge ${origin.simulated ? "sim" : "real"}`;
    this.sessionBadge.textContent = projection.sessionLocked
      ? "SESSION VERROUILLÉE"
      : projection.actor;
    this.sessionBadge.className = `badge ${projection.sessionLocked ? "lock" : ""}`;
    this.coverageBadge.textContent = `${t("COUVERTURE")} ${projection.hostCoverage.numerator}/${projection.hostCoverage.denominator}`;
    this.coverageBadge.className = `badge ${projection.hostCoverage.thresholdMet ? "real" : "sim"}`;
    this.renderSteps(index);
    this.renderStatusBanners(projection);
    this.renderNotices();
    this.renderMap(projection);
    this.whatDecide.textContent = decisionText(projection);
    this.renderTui(projection);
    translateDocument();
    applyDisplayMode(document.body, this.detailsMode);
  }

  private renderNewMission(): void {
    this.projection = null;
    this.phaseNo.textContent = t("— / 05");
    this.phaseText.textContent = t("Créez une mission pour ouvrir le cockpit.");
    this.originBadge.textContent = t("HORS MISSION");
    this.originBadge.className = "badge";
    this.sessionBadge.textContent = t("SESSION");
    this.sessionBadge.className = "badge";
    this.coverageBadge.textContent = t("COUVERTURE —");
    this.coverageBadge.className = "badge";
    this.statusBanners.innerHTML = "";
    const details = el<HTMLButtonElement>("detailsBtn");
    details.textContent = this.detailsMode ? t("Masquer les détails") : t("Détails");
    details.setAttribute("aria-pressed", String(this.detailsMode));
    this.steps.innerHTML = PHASES.map(
      (step) =>
        `<button class="step ${PHASES.indexOf(step) === PHASES.length - 1 ? "future" : ""}" type="button" disabled><span class="num">${step.number}</span><span><h3>${step.title}</h3><p>${step.text}</p></span></button>`
    ).join("");
    this.renderNotices();
    this.mapStatus.textContent = t("En attente de mission");
    this.mapTitle.textContent = t("Nouvelle mission");
    this.mapText.textContent =
      "Renseignez les volumes Clé A / Clé B et l’Envelope ID pour ouvrir le parcours local.";
    this.tuiTitle.textContent = t("Nouvelle mission");
    this.tuiLead.textContent = t("Créez la mission, puis avancez une décision à la fois.");
    this.terminalLabel.innerHTML = `<span>${t("MISSION · Initialisation")}</span><span>${t("Hors mission")}</span>`;
    this.terminalState.textContent = t("Hors mission");
    this.question.textContent = t("Créez une mission locale pour ouvrir le parcours.");
    this.help.textContent =
      "Les chemins Clé A / Clé B doivent pointer vers des dossiers montés existants. Aucun secret n’est saisi ici.";
    this.choices.innerHTML = newMissionForm(this.testHarness);
    translateDocument();
    applyDisplayMode(document.body, this.detailsMode);
    void this.refreshMissionList();
    const keyADir = document.getElementById("fKeyADir");
    if (keyADir) {
      keyADir.onchange = () => void this.refreshMissionList();
    }
    el<HTMLButtonElement>("createMissionBtn").onclick = () => void this.createMission();
    el<HTMLButtonElement>("openMissionBtn").onclick = () => void this.openMission();
    this.trace.textContent = t("Aucune action technique engagée.");
    this.alfredMessage.textContent = t("Alfred présente le cadre avant l’activation.");
    this.alfredNote.textContent = t("Contenu statique local, sans réseau ni secret.");
    this.selectedNode = "scope";
    this.lastPhase = null;
  }

  private async refreshMissionList(): Promise<void> {
    const container = document.getElementById("missionList");
    if (!container) {
      return;
    }
    const keyADir = trimmedValue("fKeyADir");
    if (!keyADir) {
      container.innerHTML = "";
      return;
    }
    try {
      const missions = await this.bridge.listMissions(keyADir);
      if (missions.length === 0) {
        const empty = document.createElement("p");
        empty.className = "hint";
        empty.textContent = t("Aucune mission enregistrée sur Clé A.");
        container.replaceChildren(empty);
        return;
      }
      container.innerHTML = missions
        .map(
          (mission: MissionSummaryDto) => `
          <div class="mission-row" data-audit="${escapeHtml(mission.auditId)}" data-asset="${escapeHtml(mission.assetId)}">
            <span><strong>${escapeHtml(mission.displayName ?? mission.auditId.slice(0, 12))}</strong>
            <small>${escapeHtml(mission.state)} · ${escapeHtml(mission.retentionBasis)}</small></span>
            <button type="button" data-action="open">${t("Ouvrir")}</button>
            <button type="button" class="secondary" data-action="archive">${t("Archiver")}</button>
            <button type="button" class="secondary" data-action="purge">${t("Purger")}</button>
          </div>`
        )
        .join("");
      container.querySelectorAll<HTMLButtonElement>("button[data-action]").forEach((button) => {
        button.addEventListener("click", () => {
          const row = button.closest<HTMLElement>(".mission-row");
          if (!row) {
            return;
          }
          const auditId = row.dataset.audit ?? "";
          const action = button.dataset.action;
          if (action === "open") {
            this.openListedMission(auditId, row.dataset.asset ?? "");
          } else if (action === "archive") {
            void this.archiveListedMission(auditId);
          } else if (action === "purge") {
            void this.purgeListedMission(auditId);
          }
        });
      });
      translateDocument(container);
    } catch (error) {
      const failure = document.createElement("p");
      failure.className = "hint";
      failure.textContent = formatError(error);
      container.replaceChildren(failure);
    }
  }

  private openListedMission(auditId: string, assetId: string): void {
    const audit = document.getElementById("fAuditId") as HTMLInputElement | null;
    const asset = document.getElementById("fAssetId") as HTMLInputElement | null;
    if (audit) {
      audit.value = auditId;
    }
    if (asset) {
      asset.value = assetId;
    }
    void this.openMission();
  }

  private async archiveListedMission(auditId: string): Promise<void> {
    try {
      await this.bridge.archiveMission(trimmedValue("fKeyADir"), auditId);
      await this.refreshMissionList();
    } catch (error) {
      this.showError(formatError(error));
    }
  }

  private async purgeListedMission(auditId: string): Promise<void> {
    const secret = await this.promptCode("DIRECTOR_CODE", "Autoriser la purge de la mission");
    if (!secret) {
      return;
    }
    try {
      const result = await this.bridge.purgeMission(
        trimmedValue("fKeyADir"),
        auditId,
        secret,
        true
      );
      this.trace.textContent = `Purge : ${result.status} · ${result.planDigest.slice(0, 16)}…`;
      await this.refreshMissionList();
    } catch (error) {
      this.showError(formatError(error));
    }
  }

  private missionConfigFromForm(): MissionConfigDto {
    return {
      auditId: value("fAuditId"),
      keyAId: value("fKeyAId"),
      assetId: value("fAssetId"),
      keyADir: trimmedValue("fKeyADir"),
      keyBDir: trimmedValue("fKeyBDir"),
      envelopeId: value("fEnvelope"),
      environment: value("fEnvironment") as MissionConfigDto["environment"],
      targetOs: value("fTargetOs") as MissionConfigDto["targetOs"],
      targetBuild: trimmedValue("fTargetBuild") || undefined,
      networkMode: value("fNetworkMode") as MissionConfigDto["networkMode"],
      freeBytes: Number(value("fFreeBytes")),
      backupBRealTest: this.testHarness ? checked("fBackupBRealTest") : false
    };
  }

  private async createMission(): Promise<void> {
    const config: MissionConfigDto = this.missionConfigFromForm();
    if (!(await this.confirmProductionKeyPassphrase(config))) return;
    try {
      this.busy = true;
      const projection = await this.bridge.createMission(config);
      this.apply(projection);
    } catch (error) {
      this.busy = false;
      this.showError(formatError(error));
    }
  }

  private async openMission(): Promise<void> {
    const config: MissionConfigDto = this.missionConfigFromForm();
    if (!(await this.confirmProductionKeyPassphrase(config))) return;
    try {
      this.busy = true;
      const projection = await this.bridge.openMission(config);
      this.apply(projection);
    } catch (error) {
      this.busy = false;
      this.showError(formatError(error));
    }
  }

  private async confirmProductionKeyPassphrase(config: MissionConfigDto): Promise<boolean> {
    if (config.environment !== "PRODUCTION") return true;
    const handle = await this.promptCode("KEY_PASSPHRASE", "Phrase de passe — Clé A");
    return handle !== null;
  }

  private renderSteps(active: number): void {
    this.steps.innerHTML = "";
    PHASES.forEach((step, index) => {
      const button = document.createElement("button");
      button.type = "button";
      const future = index === PHASES.length - 1 ? "future" : "";
      button.className = `step ${index < active ? "done" : index === active ? "active" : ""} ${future}`;
      if (index === active) {
        button.setAttribute("aria-current", "step");
      }
      button.innerHTML = `<span class="num">${index < active ? "✓" : step.number}</span><span><h3>${step.title}</h3><p>${step.text}</p></span>`;
      button.addEventListener("click", () => this.showLimits());
      this.steps.appendChild(button);
    });
  }

  private renderStatusBanners(projection: UiProjectionDto): void {
    const chips: string[] = [];
    const add = (label: string, kind: "warn" | "lock" | "info"): void => {
      chips.push(`<span class="status-chip ${kind}">${escapeHtml(t(label))}</span>`);
    };
    if (projection.recoveryRequired) {
      add("RÉCONCILIATION REQUISE", "lock");
    }
    if (projection.hostOnlyPath) {
      add("POSTE SEUL — RÉSERVE RÉSEAU", "warn");
    }
    if (projection.hostCoverage.denominator > 0 && !projection.hostCoverage.thresholdMet) {
      add("SEUIL 70 % NON ATTEINT", "warn");
    }
    const reserves = projection.closureReserves?.length ?? 0;
    if (reserves > 0) {
      chips.push(
        `<span class="status-chip warn">${escapeHtml(t("RÉSERVES"))} ${reserves}</span>`
      );
    }
    if (projection.h26DeclarationPresent) {
      add("TEST DE RESTAURATION DÉCLARATIF — SANS VERDICT", "info");
    }
    if (projection.hostIncluded > 0 && !COMPLETENESS_POLICY_RESOLVED) {
      add("PROFIL DE COMPLÉTUDE NON ARBITRÉ", "warn");
    }
    this.statusBanners.innerHTML = chips.join("");
    const unlockRequired =
      projection.orderStatus === "ORDER_PASSPHRASE_REQUIRED" ||
      projection.orderStatus === "ORDER_DECRYPT_FAILED";
    if (
      unlockRequired &&
      projection.phase !== "ACTIVATION" &&
      projection.phase !== "CLOSED" &&
      !projection.recoveryRequired &&
      !projection.sessionLocked
    ) {
      const unlock = document.createElement("button");
      unlock.type = "button";
      unlock.className = "status-chip warn action";
      unlock.textContent = t("Déverrouiller la commande");
      unlock.disabled = this.busy;
      unlock.addEventListener("click", () => void this.unlockOrder());
      this.statusBanners.appendChild(unlock);
    }
  }

  private renderNotices(): void {
    const notices = [...(this.projection?.notices ?? [])];
    if (this.error) {
      notices.unshift(this.error);
    }
    this.notices.innerHTML = notices
      .slice(0, 6)
      .map((notice, index) => {
        const isError = index === 0 && this.error !== null;
        return `<div class="notice ${isError ? "error" : ""}"${isError ? ' role="alert" aria-atomic="true"' : ""}>${escapeHtml(notice)}</div>`;
      })
      .join("");
  }

  private renderMap(projection: UiProjectionDto): void {
    const coverage = projection.hostCoverage;
    setText("nodeScope", projection.stage5D03Done ? "D03 confirmé" : "D03 en attente");
    setText("nodeNetwork", `${projection.networkAssets} actif(s)`);
    setText("nodeHost", `${projection.hostIncluded} poste(s) inclus`);
    setText(
      "nodeReport",
      `${coverage.numerator} / ${coverage.denominator} · ${coverage.thresholdMet ? "≥ 70 %" : "< 70 %"}`
    );
    const closureGates = projection.closureGates ?? [];
    const closurePassed = closureGates.filter(
      (gate) => gate.status === "PASSED" || gate.status === "PASSED_WITH_RESERVE"
    ).length;
    setText(
      "nodeClosure",
      projection.closureRecordPresent
        ? `Clôturée · ${closurePassed}/${closureGates.length} gates`
        : `${projection.exportState} / ${projection.backupBState} · ${closurePassed}/${closureGates.length} gates`
    );
    this.mapStatus.textContent = `Phase ${PHASES[phaseIndex(projection)]?.number ?? "05"} · ${projection.actor}`;
    this.mapTitle.textContent =
      projection.phase === "CLOSED" ? "Mission close — lecture seule" : "Toile de mission";
    this.mapText.textContent =
      projection.phase === "CLOSED"
        ? "La mission est close. Aucune mutation n’est plus possible."
        : "La carte reflète uniquement les états retournés par le noyau.";
    this.mapHint.textContent =
      "La carte est explicative. Les preuves restent les artefacts persistés sur Clé A.";
    if (this.lastPhase !== projection.phase) {
      this.selectedNode = defaultNode(projection);
      this.lastPhase = projection.phase;
    }
    this.selectNode(this.selectedNode);
  }

  private selectNode(name: string): void {
    this.selectedNode = name;
    const detail = NODE_DETAILS[name] ?? NODE_DETAILS.scope;
    this.detailName.textContent = detail.name;
    this.detailText.textContent = detail.text;
    this.detailOrigin.textContent = detail.origin;
    this.detailTrust.textContent = detail.trust;
    this.detailAction.textContent = detail.action;
    document.querySelectorAll<HTMLButtonElement>(".story-node").forEach((node) => {
      const selected = node.dataset.node === name;
      node.classList.toggle("active", selected);
      node.setAttribute("aria-pressed", String(selected));
    });
  }

  private async loadAlfred(force: boolean): Promise<void> {
    if (!this.projection) {
      return;
    }
    const token = ++this.alfredToken;
    const contentId = alfredContent(this.projection);
    const mode = this.alfredMode;
    try {
      const block = await this.bridge.askAlfred(contentId, mode);
      if (token !== this.alfredToken) {
        return;
      }
      const english = getLanguage() === "en";
      const summary = english ? block.summaryEn : block.summaryFr;
      const limits = english ? block.limitsReminderEn : block.limitsReminderFr;
      this.alfredMessage.textContent = summary;
      this.alfredNote.textContent = limits;
      if (force) {
        this.help.textContent = `${summary} ${limits}`;
      }
    } catch (error) {
      if (token === this.alfredToken) {
        this.alfredMessage.textContent = t("Explication indisponible pour cette étape.");
        this.alfredNote.textContent = formatError(error);
      }
    }
  }

  private renderTui(projection: UiProjectionDto): void {
    this.choices.innerHTML = "";
    this.choices.setAttribute("aria-busy", String(this.busy));
    const add = (label: string, handler: () => void, className = ""): HTMLButtonElement => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = `choice ${className}`;
      button.textContent = label;
      button.disabled = this.busy;
      button.addEventListener("click", handler);
      this.choices.appendChild(button);
      return button;
    };
    const addAction = (label: string, handler: () => void, secondary = true): HTMLButtonElement => {
      const button = document.createElement("button");
      button.type = "button";
      button.className = secondary ? "secondary" : "";
      button.textContent = label;
      button.disabled = this.busy;
      button.addEventListener("click", handler);
      this.choices.appendChild(button);
      return button;
    };
    const setHeader = (title: string, lead: string, label: string, state: string): void => {
      this.tuiTitle.textContent = title;
      this.tuiLead.textContent = lead;
      this.terminalLabel.innerHTML = `<span>${escapeHtml(label)}</span><span>${escapeHtml(state)}</span>`;
      this.terminalState.textContent = state;
    };

    if (projection.recoveryRequired) {
      setHeader(
        "Réconciliation requise",
        "Une opération interrompue doit être réconciliée avant toute nouvelle action.",
        "RÉCUPÉRATION",
        "Bloquée"
      );
      this.question.textContent =
        "Vérifiez Clé A, puis réconciliez l’interruption. L’événement interrompu ne sera pas rejoué.";
      this.help.textContent =
        "Un résultat incertain n’est ni un succès ni une absence d’effet ; aucun rejeu automatique n’est autorisé.";
      if (projection.auditorResumeAvailable && projection.actor === "NONE") {
        add("Reprendre la session auditeur", () => void this.resumeAuditor());
      }
      add("Réconcilier l’interruption", () => void this.dispatch({ type: "reconcileDispatch" }), "selected");
      this.trace.textContent = `Intention durable : ${projection.recoveryIntentId ?? "inconnue"}.`;
      return;
    }

    if (projection.sessionLocked) {
      setHeader("Session verrouillée", "Déverrouillage par le code dirigeant uniquement.", "SESSION · Verrou", "Verrouillée");
      this.question.textContent = t("Saisissez le code dirigeant pour déverrouiller la session.");
      this.help.textContent = t("Le code auditeur ne déverrouille jamais le verrou d’inactivité.");
      add("Saisir le code dirigeant", () => void this.unlockSession(), "selected");
      this.trace.textContent = t("Aucune mutation possible tant que la session est verrouillée.");
      return;
    }

    const needsDirector =
      projection.phase !== "CLOSED" &&
      projection.stage5D04Done &&
      !projection.directorSessionActive &&
      (projection.phase === "DECLARATIONS" ||
        projection.phase === "REPORT" ||
        projection.auditorRenewalRequired);
    const needsAuditor =
      projection.phase !== "CLOSED" &&
      projection.auditorResumeAvailable &&
      !projection.auditorSessionActive &&
      (projection.phase === "DECLARATIONS" ||
        projection.phase === "NETWORK" ||
        projection.phase === "HOSTS" ||
        projection.phase === "REPORT");
    if (needsDirector || needsAuditor) {
      setHeader("Reprise de session", "Les secrets ne sont jamais restaurés par le snapshot.", "REPRISE", "Authentification requise");
      this.question.textContent = t("Réauthentifiez chaque rôle requis pour reprendre la mission.");
      this.help.textContent =
        "Le code dirigeant reprend la session dirigeant ; le code auditeur reprend la session auditeur dans sa fenêtre de 72 h.";
      if (needsDirector) {
        add("Reprendre la session dirigeant", () => void this.resumeDirector(), needsAuditor ? "" : "selected");
      }
      if (needsAuditor) {
        add("Reprendre la session auditeur", () => void this.resumeAuditor(), needsDirector ? "" : "selected");
      }
      this.trace.textContent = t("Aucun handle, code ou secret n’est restauré depuis Clé A.");
      return;
    }

    const needsRenewalFlow =
      projection.phase !== "CLOSED" &&
      projection.phase !== "DECLARATIONS" &&
      (projection.auditorRenewalRequired ||
        projection.handoverPending ||
        (projection.stage5D06Issued && !projection.stage5D07Done));
    if (needsRenewalFlow) {
      this.renderAuditorRenewal(setHeader, add, projection);
      return;
    }

    switch (projection.phase) {
      case "ACTIVATION":
        setHeader("Activation", "Clé A présente et Envelope ID normalisé.", "ACTIVATION · 03", "En attente");
        this.question.textContent = t("Confirmez l’Envelope ID contractuel pour activer la mission.");
        this.help.textContent =
          "La normalisation retire uniquement les espaces U+0020 extérieurs et ignore la casse ASCII.";
        this.choices.innerHTML = this.orderMarkup(projection) + `
          <div class="field"><label for="activationEnvelope">Envelope ID</label>
          <input id="activationEnvelope" placeholder="ENV-…" spellcheck="false" autocomplete="off"></div>`;
        if (
          projection.orderStatus === "ORDER_PASSPHRASE_REQUIRED" ||
          projection.orderStatus === "ORDER_DECRYPT_FAILED"
        ) {
          add("Déverrouiller la commande", () => void this.unlockOrder(), "selected");
        } else if (projection.orderStatus === "VERIFIED" || projection.orderStatus === "ABSENT") {
          add("Activer la mission", () => void this.activate(), "selected");
        }
        this.trace.textContent = t("Aucun scan ni collecte ne démarre à l’activation.");
        return;
      case "PRESENTATION":
        this.renderPresentation(setHeader, add, addAction, projection);
        return;
      case "DECLARATIONS":
        this.renderDeclarations(setHeader, add, addAction, projection);
        return;
      case "NETWORK":
        setHeader("Audit réseau", "Plan approuvé puis découverte et contrôles bornés.", "RÉSEAU · 06", "En attente");
        this.question.textContent = t("Approuvez le plan réseau, puis lancez la phase de démonstration.");
        this.help.textContent =
          "Deux plans distincts sont requis : découverte NET02–NET08 puis contrôles R01–R24.";
        this.choices.innerHTML = this.parcMarkup(projection) + this.parcFormsMarkup(projection);
        this.bindParcActions(projection);
        add("Rapprocher le parc", () => void this.dispatch({ type: "stage6SyncParc" }), "");
        add("Approuver le plan réseau", () => void this.approveNetwork(), projection.networkPlanApproved ? "" : "selected");
        add("Lancer la phase réseau", () => void this.runNetwork(), projection.networkPlanApproved ? "selected" : "");
        add("Importer la liste de cibles", () => this.showTargetImport(), "");
        const r20Targets = projection.targetObservations.filter((row) => row.status !== "EXCLUDED");
        for (const row of r20Targets.slice(0, 8)) {
          add(`R20 · ${row.ipv4}`, () => void this.approveR20(row.ipv4), "");
        }
        if (projection.networkPairsDone > 0) {
          add("Clôturer avec couverture partielle", () => void this.closeNetworkPartial(), "");
        }
        if (!projection.networkPlanApproved || projection.networkAssets === 0) {
          add("Poursuivre en poste seul (réserve)", () => void this.dispatch({
            type: "stage6DeclareHostOnly",
            reasonCode: 1
          }), "");
        }
        add("Observer les voisins", () => void this.observeTargets(), "");
        const unconfirmed = projection.targetObservations.filter((row) => row.status === "TO_IDENTIFY");
        for (const row of unconfirmed.slice(0, 16)) {
          add(`Confirmer ${row.ipv4}`, () => void this.confirmTargets([row.ipv4]), "");
        }
        const conflicts = projection.targetObservations.filter((row) => row.status === "CONFLICT");
        for (const row of conflicts.slice(0, 8)) {
          add(`Adopter la MAC observée de ${row.ipv4}`, () => void this.resolveConflict(row.ipv4, true), "");
          add(`Exclure ${row.ipv4}`, () => void this.resolveConflict(row.ipv4, false), "");
        }
        const excludable = projection.targetObservations.filter(
          (row) => row.status !== "EXCLUDED" && row.status !== "CONFLICT"
        );
        for (const row of excludable.slice(0, 8)) {
          add(`Exclure ${row.ipv4}`, () => void this.excludeTargets([row.ipv4]), "");
        }
        this.trace.textContent = projection.networkPlanApproved
          ? `Plan approuvé · ${projection.networkMode} · ${projection.networkTargets} cible(s) · ${projection.networkPairsDone}/${projection.networkPairsTotal} couple(s) · ${projection.networkPassState}`
          : "Aucun paquet émis avant approbation.";
        return;
      case "HOSTS":
        setHeader("Audit des postes", "Un poste à la fois, baseline puis bilan.", "POSTES · 07", "En attente");
        this.choices.innerHTML = this.hostListMarkup(projection) + this.hostReviewMarkup(projection) + `
          <div class="field"><label for="hostAssetId">Identifiant du poste</label>
          <input id="hostAssetId" maxlength="32" spellcheck="false" placeholder="32 caractères hexadécimaux"></div>
          <div class="field"><label for="hostDisplayName">Nom du poste</label>
          <input id="hostDisplayName" maxlength="120" spellcheck="false" placeholder="Poste comptabilité"></div>
          <div class="field"><label for="hostHostname">Hostname observé</label>
          <input id="hostHostname" maxlength="120" spellcheck="false"></div>
          <div class="field"><label for="hostHardwareId">Identifiant matériel</label>
          <input id="hostHardwareId" maxlength="128" spellcheck="false"></div>
          <button id="includeHostBtn" type="button">Inclure le poste</button>`;
        el<HTMLButtonElement>("includeHostBtn").addEventListener("click", () => void this.includeHost());
        this.bindHostReview(projection);
        if (projection.h26DeclarationPresent) {
          this.question.textContent = t("Déclaration H26 enregistrée. Lancez la collecte locale en lecture seule.");
          this.help.textContent =
            "H26 reste déclaratif : aucune restauration n’est lancée et aucun verdict de conformité n’est produit.";
          this.trace.textContent = `Déclaration H26 · ${projection.h26DeclarationDigest?.slice(0, 16) ?? "digest absent"}… · DÉCLARATIF_SANS_VERDICT`;
        } else {
          this.question.textContent = t("Déclarez le test de restauration H26, puis lancez la baseline.");
          this.help.textContent =
            "H26 est déclaratif : aucune restauration n’est lancée. En TEST, la déclaration est enregistrée mais non comptée dans la couverture.";
          this.choices.insertAdjacentHTML("beforeend", h26DeclarationForm());
          const submit = el<HTMLButtonElement>("h26SubmitBtn");
          submit.addEventListener("click", () => void this.submitH26Declaration());
          this.trace.textContent = t("Déclaration H26 attendue avant la clôture de baseline en PRODUCTION.");
        }
        if (projection.updateCheckPerformed) {
          this.trace.textContent += ` · Mises à jour : ${projection.updateCheckStatus} (${projection.updateCheckCount ?? 0}) · ${projection.updateCheckSource}`;
        } else {
          add("Vérifier les mises à jour", () => void this.checkUpdates(), "selected");
        }
        add("Auditer le poste suivant", () => void this.runBaseline(), projection.updateCheckPerformed ? "selected" : "");
        if (projection.hostIncluded > 0) {
          const qualification = projection.ecQualification;
          const digest = qualification.evidenceDigest
            ? qualification.evidenceDigest.slice(0, 12)
            : "aucune";
          this.choices.insertAdjacentHTML(
            "beforeend",
            `<p class="hint">Qualification EC : ${escapeHtml(qualification.os)} ${escapeHtml(qualification.build)} · ${qualification.actions.length} action(s) compilée(s) · preuve ${escapeHtml(digest)} · build hôte ${qualification.hostBuildMatches ? "concordant" : "non concordant"}${qualification.os === "macos" ? ` · helper ${qualification.helperAvailable ? "disponible" : "absent"}` : ""}.</p>`
          );
          if (projection.elevated === false) {
            this.choices.insertAdjacentHTML(
              "beforeend",
              `<p class="hint">Mode non élevé : les actions EC Windows nécessitent une relance de l’application en administrateur. Les actions macOS utilisent une autorisation ponctuelle.</p>`
            );
          }
          if (projection.ecProposalPresent) {
            const risk = projection.ecProposalRiskClass;
            const riskLabel =
              risk === 2 ? "irréversible" : risk === 1 ? "maintenance" : risk === 0 ? "réversible" : "classe non résolue";
            this.choices.insertAdjacentHTML(
              "beforeend",
              `<p class="hint">EC en attente · risque ${riskLabel} · cible ${projection.ecProposalTargetKind ?? "?"}</p>` +
                (projection.ecProposalTarget
                  ? `<pre class="hint">${escapeHtml(JSON.stringify(projection.ecProposalTarget, null, 2))}</pre>`
                  : "")
            );
            if (projection.ecProposalApplied) {
              add("Retour arrière", () => void this.dispatch({ type: "stage7RollbackEc" }), "");
            } else if (!projection.ecProposalApproved) {
              add("Approuver l'EC", () => void this.dispatch({ type: "stage7ApproveEc" }), "");
            } else if (!projection.ecProposalConsumed) {
              add("Exécuter l'EC", () => void this.dispatch({ type: "stage7ExecuteEc" }), "");
            } else {
              this.insertEcForm();
              this.trace.textContent += " · Exécution non appliquée : nouvelle proposition requise.";
            }
          } else {
            this.insertEcForm();
          }
          if (projection.ecVerifiedCount > 0) {
            this.trace.textContent += ` · EC vérifiée(s) : ${projection.ecVerifiedCount} · retour(s) arrière : ${projection.ecRolledBackCount}.`;
          }
          this.choices.insertAdjacentHTML("beforeend", amGuidanceSection());
          if (projection.recoveryKeyPending) {
            this.insertRecoveryKeyPanel();
          }
        }
        if (projection.supportStatus && projection.supportStatus !== "UNKNOWN") {
          this.trace.textContent += ` · Support OS : ${projection.supportStatus}`;
        }
        if (projection.lifecycleFinding) {
          this.trace.textContent += ` · ${projection.lifecycleFinding}`;
        }
        return;
      case "REPORT":
        this.renderReport(setHeader, add, addAction, projection);
        return;
      case "CLOSED":
        setHeader("Mission close", "Lecture seule V1. Aucune mutation possible.", "CLÔTURE · V1", "Close");
        this.question.textContent = t("La mission est close et conservée sur Clé A.");
        this.help.textContent =
          "Le suivi interactif post-audit (étape 9) est hors V1. Aucun rejeu automatique n’est possible.";
        this.trace.textContent = `Backup B : ${projection.backupBState}. Rapport : ${projection.reportState}.`;
        return;
      default:
        setHeader("Cockpit", "État inconnu.", "MISSION", "Indéterminé");
        this.question.textContent = t("État non reconnu.");
        this.help.textContent = t("Rechargez la projection.");
        this.trace.textContent = t("—");
    }
  }

  private renderPresentation(
    setHeader: (title: string, lead: string, label: string, state: string) => void,
    add: (label: string, handler: () => void, className?: string) => HTMLButtonElement,
    _addAction: (label: string, handler: () => void, secondary?: boolean) => HTMLButtonElement,
    projection: UiProjectionDto
  ): void {
    setHeader("Présentation", "Parcours pédagogique S01–S07, sans effet métier.", "PRÉSENTATION · 04", "En cours");
    this.question.textContent = t("Parcourez la présentation et confirmez votre mode d’accompagnement.");
    this.help.textContent = t("Un brouillon de mode ne remplace jamais le mode confirmé.");
    this.choices.innerHTML = `
      <div class="field-row">
        <div class="field"><label for="stage4Section">Section</label>
          <select id="stage4Section">${["S01", "S02", "S03", "S04", "S05", "S06", "S07"]
            .map((section) => `<option value="${section}" ${projection.stage4Section === section ? "selected" : ""}>${section}</option>`)
            .join("")}</select></div>
        <div class="field"><label for="stage4Mode">Mode</label>
          <select id="stage4Mode">
            <option value="PAS_A_PAS">Pas à pas</option>
            <option value="COMPRENDRE" ${projection.stage4ConfirmedMode === "COMPRENDRE" ? "selected" : ""}>Comprendre</option>
            <option value="DETAILS">Détails</option>
          </select></div>
      </div>`;
    add("Aller à la section", () => void this.stage4({ type: "jumpToSection", section: sectionValue() }));
    add("Lire en revue", () => void this.stage4({ type: "reviewFromSynthesis", section: sectionValue() }));
    add("Sélectionner le mode", () => void this.stage4({ type: "selectModeDraft", mode: modeValue() }));
    add("Confirmer le mode", () => void this.stage4({ type: "confirmMode" }), "selected");
    add("Passer aux déclarations", () => void this.stage4({ type: "requestStage5Handoff" }), "selected");
    this.trace.textContent = `Section ${projection.stage4Section} · mode confirmé ${projection.stage4ConfirmedMode}.`;
  }

  private renderDeclarations(
    setHeader: (title: string, lead: string, label: string, state: string) => void,
    add: (label: string, handler: () => void, className?: string) => HTMLButtonElement,
    _addAction: (label: string, handler: () => void, secondary?: boolean) => HTMLButtonElement,
    projection: UiProjectionDto
  ): void {
    setHeader("Déclarations", "Les déclarations s’enchaînent dans l’ordre strict.", "DÉCLARATIONS · 05", "En cours");
    const timeline = [
      ["D01", projection.stage5D01Done],
      ["D02", projection.stage5D02Done],
      ["D03", projection.stage5D03Done],
      ["D04", projection.stage5D04Done],
      ["D05", projection.stage5D05Done],
      ["D06a", projection.stage5D06Issued],
      ["D06b", projection.stage5D06HandedOver],
      ["D07", projection.stage5D07Done]
    ] as const;
    this.choices.innerHTML = `<div class="timeline">${timeline
      .map(([label, done]) => `<span class="${done ? "ok" : "pending"}">${label} ${done ? "✓" : "…"}</span>`)
      .join("")}</div>`;

    if (!projection.stage5D01Done) {
      this.question.textContent = t("Quel est le risque perçu avant toute restitution technique ?");
      this.help.textContent = t("Le risque perçu est déclaratif et ne remplace pas les constats techniques.");
      this.choices.innerHTML += `<div class="field"><label for="riskLevel">Risque perçu</label><select id="riskLevel">
        <option value="FAIBLE">Faible</option><option value="MODERE" selected>Modéré</option>
        <option value="ELEVE">Élevé</option><option value="TRES_ELEVE">Très élevé</option>
        <option value="NE_SAIT_PAS">Je ne sais pas l’évaluer</option></select></div>`;
      add("Enregistrer le risque perçu", () => void this.dispatch({ type: "stage5D01", risk: value("riskLevel") }), "selected");
      return;
    }
    if (!projection.stage5D02Done) {
      this.question.textContent = t("Qui réalise l’audit opérationnel ?");
      this.help.textContent = t("Même en cumul SELF, le rôle DIRECTOR ne remplace jamais le rôle AUDITOR.");
      this.choices.innerHTML += `<div class="field"><label for="designation">Désignation</label><select id="designation">
        <option value="OTHER" selected>Autre personne</option><option value="SELF">Le dirigeant lui-même</option></select></div>`;
      add("Enregistrer la désignation", () => void this.dispatch({ type: "stage5D02", designation: value("designation") }), "selected");
      return;
    }
    if (!projection.stage5D03Done) {
      this.question.textContent = t("Le périmètre est-il cohérent et le BYOD exclu par défaut ?");
      this.help.textContent = t("Toute contradiction ou BYOD non autorisé bloque la déclaration.");
      this.choices.innerHTML += `<label class="choice-line" for="scopeContradiction"><span>Contradiction de périmètre</span><input id="scopeContradiction" type="checkbox"></label>
        <label class="choice-line" for="scopeByod"><span>Inclure des appareils personnels (BYOD)</span><input id="scopeByod" type="checkbox"></label>
        <div class="field"><label for="scopeCidrs">Plages réseau autorisées (CIDR, une par ligne)</label><textarea id="scopeCidrs" rows="3" spellcheck="false" placeholder="192.168.1.0/24"></textarea></div>`;
      add("Confirmer le périmètre", () => {
        const authorizedCidrs = value("scopeCidrs")
          .split(/[\s,]+/)
          .map((entry) => entry.trim())
          .filter((entry) => entry.length > 0);
        if (authorizedCidrs.length === 0) {
          this.showError("Déclarez au moins une plage réseau privée (CIDR).");
          return;
        }
        if (authorizedCidrs.length > 16) {
          this.showError("Maximum 16 plages réseau autorisées.");
          return;
        }
        void this.dispatch({
          type: "stage5D03",
          hasContradiction: checked("scopeContradiction"),
          includeByod: checked("scopeByod"),
          authorizedCidrs
        });
      }, "selected");
      return;
    }
    if (!projection.stage5D04Done) {
      this.question.textContent = t("Créez le code dirigeant dans la fenêtre sécurisée.");
      this.help.textContent = t("Le code n’est jamais affiché dans l’état applicatif, les logs ou Alfred.");
      add("Saisir le code dirigeant", () => void this.createDirectorCode(), "selected");
      return;
    }
    if (!projection.stage5D05Done) {
      this.question.textContent = t("Confirmez-vous l’information signée du personnel avec le code dirigeant ?");
      this.help.textContent = t("Une réponse négative ou incertaine bloque la suite.");
      this.choices.innerHTML += `<label class="choice-line" for="infoConfirmed"><span>Information confirmée</span><input id="infoConfirmed" type="checkbox"></label>`;
      add("Confirmer l’information", () => void this.dispatch({ type: "stage5D05", confirmed: checked("infoConfirmed") }), "selected");
      return;
    }
    if (!projection.stage5D06Issued) {
      this.question.textContent = t("Générez le code auditeur 72 h.");
      this.help.textContent = t("La durée est fixe et rattachée à l’époque de délégation.");
      add("Générer le code auditeur", () => void this.dispatch({ type: "stage5D06IssueAuditor" }), "selected");
      return;
    }
    if (!projection.stage5D06HandedOver) {
      this.question.textContent = t("Déclarez la remise séparée du code auditeur.");
      this.help.textContent = t("Le code est lu une seule fois par le dirigeant, puis remis hors canal.");
      this.choices.innerHTML += `<div class="field"><label for="handoverMode">Remise</label><select id="handoverMode">
        <option value="DECLARED_DELIVERED" selected>Remis à un autre auditeur</option>
        <option value="SELF_ACCESS_PREPARED">Accès self préparé</option></select></div>`;
      add("Déclarer la remise", () => void this.dispatch({ type: "stage5D06Handover", handover: value("handoverMode") }), "selected");
      if (projection.handoverPending) {
        add("Afficher le code auditeur", () => void this.openSecretWindow("handover"));
      } else {
        add("Renouveler le code auditeur", () => void this.renewAuditorCode());
      }
      return;
    }
    if (!projection.stage5D07Done) {
      this.question.textContent = t("L’auditeur saisit le code reçu et confirme son entrée.");
      this.help.textContent = t("Le code auditeur ne déverrouille pas le verrou d’inactivité.");
      add("Saisir le code auditeur", () => void this.auditorEntry(), "selected");
      add("Renouveler le code auditeur", () => void this.renewAuditorCode());
      return;
    }
    if (projection.auditorRenewalRequired) {
      this.question.textContent = t("Le code auditeur a expiré. Renouvelez-le avant de poursuivre.");
      this.help.textContent = t("Un nouvel epoch invalide l’ancien code et exige une nouvelle remise et un nouveau D07.");
      add("Renouveler le code auditeur", () => void this.renewAuditorCode(), "selected");
      return;
    }
    this.question.textContent = t("Les déclarations sont complètes. Préparez la phase réseau.");
    this.help.textContent = t("Aucun scan n’a encore démarré (network_lock = NOT_PERFORMED).");
    add("Préparer le réseau", () => void this.dispatch({ type: "stage5RequestNetworkPreparation" }), "selected");
  }

  private renderAuditorRenewal(
    setHeader: (title: string, lead: string, label: string, state: string) => void,
    add: (label: string, handler: () => void, className?: string) => HTMLButtonElement,
    projection: UiProjectionDto
  ): void {
    setHeader(
      "Renouvellement auditeur",
      "L’ancien code est invalidé ; une nouvelle remise séparée est obligatoire.",
      "AUDITEUR · RENOUVELLEMENT",
      "En cours"
    );
    this.help.textContent =
      "Aucun réaffichage : un code perdu ou expiré impose un nouvel epoch, une nouvelle remise et un nouveau D07.";
    if (projection.handoverPending) {
      this.question.textContent = t("Affichez le nouveau code une seule fois, puis déclarez sa remise.");
      this.choices.innerHTML += `<div class="field"><label for="handoverMode">Remise</label><select id="handoverMode">
        <option value="DECLARED_DELIVERED" selected>Remis à un autre auditeur</option>
        <option value="SELF_ACCESS_PREPARED">Accès self préparé</option></select></div>`;
      add("Afficher le code auditeur", () => void this.openSecretWindow("handover"), "selected");
      add("Déclarer la remise", () => void this.dispatch({
        type: "stage5D06Handover",
        handover: value("handoverMode")
      }), "selected");
      return;
    }
    if (!projection.stage5D06HandedOver) {
      this.question.textContent = t("Déclarez la remise, ou renouvelez le code s’il est perdu.");
      this.choices.innerHTML += `<div class="field"><label for="handoverMode">Remise</label><select id="handoverMode">
        <option value="DECLARED_DELIVERED" selected>Remis à un autre auditeur</option>
        <option value="SELF_ACCESS_PREPARED">Accès self préparé</option></select></div>`;
      add("Déclarer la remise", () => void this.dispatch({
        type: "stage5D06Handover",
        handover: value("handoverMode")
      }), "selected");
      add("Renouveler le code auditeur", () => void this.renewAuditorCode());
      return;
    }
    if (!projection.stage5D07Done) {
      this.question.textContent = t("L’auditeur saisit le nouveau code reçu et confirme son entrée.");
      this.help.textContent = t("Le code auditeur ne déverrouille pas le verrou d’inactivité.");
      add("Saisir le code auditeur", () => void this.auditorEntry(), "selected");
      add("Renouveler le code auditeur", () => void this.renewAuditorCode());
      return;
    }
    this.question.textContent = t("Le code auditeur est expiré. Générez un nouvel epoch.");
    add("Renouveler le code auditeur", () => void this.renewAuditorCode(), "selected");
  }

  private renderActionPlan(projection: UiProjectionDto): void {
    const findings = projection.findings;
    const findingOptions = findings
      .map(
        (finding) =>
          `<option value="${finding.ruleId}">H${String(finding.controlCode).padStart(2, "0")} · règle ${escapeHtml(String(finding.ruleId))}${finding.unfavorable ? " · défavorable" : ""}</option>`
      )
      .join("");
    const actionOptions = projection.actions
      .map(
        (action) =>
          `<option value="${action.actionId}">#${action.actionId} · ${escapeHtml(action.kind)} · ${escapeHtml(action.status)}</option>`
      )
      .join("");
    const rows = projection.actions
      .map(
        (action) =>
          `<span class="pending">#${action.actionId} ${escapeHtml(action.kind)} · ${escapeHtml(action.mode)} · ${escapeHtml(action.status)}${action.confirmed ? " ✓" : ""}</span>`
      )
      .join("");
    const directorActions = projection.actions
      .filter((action) => action.kindCode === 4 && !action.confirmed)
      .map((action) => `<option value="${action.actionId}">#${action.actionId} · acceptation de risque</option>`)
      .join("");
    const decision = projection.actions.length
      ? `<div class="field-row">
          <div class="field"><label for="actionDecisionId">Action à décider</label><select id="actionDecisionId">${actionOptions}</select></div>
          <div class="field"><label for="actionDecisionJustification">Justification de refus/report</label><input id="actionDecisionJustification" maxlength="512"></div>
        </div>
        <div class="form-actions">
          <button id="actionConfirmBtn" type="button">Confirmer l'action</button>
          <button id="actionRefuseBtn" class="secondary" type="button">Refuser l'action</button>
          <button id="actionDeferBtn" class="secondary" type="button">Différer l'action</button>
        </div>
        ${directorActions ? `<div class="field"><label for="actionDirectorId">Décision dirigeant (acceptation de risque)</label><select id="actionDirectorId">${directorActions}</select></div>
        <div class="form-actions"><button id="actionDirectorConfirmBtn" type="button">Confirmer en tant que dirigeant</button></div>` : ""}`
      : "";
    this.choices.innerHTML += `<div class="action-plan">
      <div class="field-row">
        <div class="field"><label for="actionFinding">Constat source</label><select id="actionFinding">${findingOptions || '<option value="">Aucun constat disponible</option>'}</select></div>
        <div class="field"><label for="actionKind">Type d'action</label><select id="actionKind">
          <option value="CORRECTION_TECHNIQUE">Correction technique</option>
          <option value="MESURE_ORGANISATIONNELLE">Mesure organisationnelle</option>
          <option value="CONTROLE_COMPLEMENTAIRE">Contrôle complémentaire</option>
          <option value="ACCEPTATION_DE_RISQUE">Acceptation de risque</option>
          <option value="REPORT">Report</option>
          <option value="VERIFICATION_DE_SUIVI">Vérification de suivi</option>
        </select></div>
      </div>
      <div class="field-row">
        <div class="field"><label for="actionMode">Mode</label><select id="actionMode">
          <option value="AM">AM — manuel</option>
          <option value="EC">EC — adaptateur qualifié requis</option>
          <option value="HV1">HV1 — hors V1</option>
        </select></div>
        <div class="field"><label for="actionJustification">Justification (optionnelle)</label><input id="actionJustification" maxlength="512"></div>
      </div>
      <div class="form-actions"><button id="actionAddBtn" type="button">Ajouter l'action</button></div>
      ${rows ? `<div class="timeline">${rows}</div>` : ""}
      ${decision}
      <p class="hint">EC est refusée sans adaptateur qualifié ; AM reste manuelle ; l'acceptation de risque et le report exigent une justification et sont validés par le dirigeant.</p>
    </div>`;
    const addButton = el<HTMLButtonElement>("actionAddBtn");
    addButton.disabled = findings.length === 0;
    addButton.addEventListener("click", () => {
      const finding = Number(value("actionFinding"));
      if (!Number.isFinite(finding) || finding <= 0) {
        this.showError("Sélectionnez un constat source.");
        return;
      }
      const kind = value("actionKind");
      const justification = trimmedValue("actionJustification");
      if (
        (kind === "ACCEPTATION_DE_RISQUE" || kind === "REPORT") &&
        justification.length === 0
      ) {
        this.showError("Une justification est requise pour une acceptation de risque ou un report.");
        return;
      }
      void this.dispatch({
        type: "stage8RecordAction",
        findingRuleIds: [finding],
        kind,
        mode: value("actionMode"),
        justification: justification || undefined
      });
    });
    const decisionId = document.getElementById("actionDecisionId") as HTMLSelectElement | null;
    if (decisionId) {
      el<HTMLButtonElement>("actionConfirmBtn").addEventListener("click", () => {
        void this.dispatch({ type: "stage8ConfirmAction", actionId: Number(decisionId.value) });
      });
      el<HTMLButtonElement>("actionRefuseBtn").addEventListener("click", () => {
        void this.dispatch({
          type: "stage8RefuseAction",
          actionId: Number(decisionId.value),
          justification: trimmedValue("actionDecisionJustification")
        });
      });
      el<HTMLButtonElement>("actionDeferBtn").addEventListener("click", () => {
        void this.dispatch({
          type: "stage8DeferAction",
          actionId: Number(decisionId.value),
          justification: trimmedValue("actionDecisionJustification")
        });
      });
      const directorId = document.getElementById("actionDirectorId") as HTMLSelectElement | null;
      if (directorId) {
        el<HTMLButtonElement>("actionDirectorConfirmBtn").addEventListener("click", () => {
          void this.confirmAsDirector(Number(directorId.value));
        });
      }
    }
  }

  private renderReport(
    setHeader: (title: string, lead: string, label: string, state: string) => void,
    add: (label: string, handler: () => void, className?: string) => HTMLButtonElement,
    _addAction: (label: string, handler: () => void, secondary?: boolean) => HTMLButtonElement,
    projection: UiProjectionDto
  ): void {
    const coverage = projection.hostCoverage;
    setHeader(
      "Rapport & clôture",
      `Couverture ${coverage.numerator}/${coverage.denominator} · seuil ${coverage.thresholdMet ? "atteint" : "non atteint"}.`,
      "RAPPORT · 08",
      projection.reportState
    );
    this.help.textContent =
      "Le seuil 70 % porte sur les couples (poste inclus, contrôle applicable), sans compensation réseau.";
    const preview = projection.reportSections
      .map(
        (section) =>
          `<div class="report-section"><h4>${escapeHtml(section.title)}</h4><p>${section.lines
            .map((line) => escapeHtml(line))
            .join("<br>")}</p></div>`
      )
      .join("");
    this.choices.innerHTML = `<div class="report-preview">${preview}</div><div class="timeline">
      <span class="${coverage.thresholdMet ? "ok" : "pending"}">${coverage.thresholdMet ? "≥ 70 %" : "< 70 %"}</span>
      <span class="${projection.reportState === "VALIDATED" ? "ok" : "pending"}">Rapport ${projection.reportState}</span>
      <span class="${projection.exportState === "PUBLISHED_VERIFIED" ? "ok" : "pending"}">${projection.exportState}</span>
      <span class="${projection.backupBState === "VERIFIED" ? "ok" : "pending"}">Backup ${projection.backupBState}</span>
    </div>`;

    if (projection.exportState === "PUBLISHED_VERIFIED") {
      add("Consulter le rapport interne", () => void this.openInternalReport(), "");
    }
    if (projection.step8State === "SECRET_REMITTANCE_PENDING") {
      const sessionSeconds = projection.secretSessionRemainingMs === null
        ? null
        : Math.max(0, Math.ceil(projection.secretSessionRemainingMs / 1000));
      if (projection.secretDeadlineMonoMs === null) {
        this.question.textContent = t("Le secret d’export est masqué. Révélez-le pour 60 s maximum.");
        this.help.textContent = sessionSeconds === null
          ? "Le secret est masqué par défaut ; la session de remise reste bornée."
          : `Session de remise active : ${sessionSeconds} s restantes.`;
        add("Révéler le secret 60 s", () => void this.revealSecret(), "selected");
      } else {
        this.question.textContent = t("Fenêtre de secret ouverte pour 60 s. Masquage automatique à l’échéance.");
        this.help.textContent = sessionSeconds === null
          ? "Le masquage n’efface pas la session ; la fermeture explicite détruit le buffer."
          : `Session de remise active : ${sessionSeconds} s restantes.`;
        add("Afficher le secret", () => void this.openSecretWindow("export", projection.secretRemainingMs), "selected");
      }
      add("Fermer et détruire le secret", () => void this.dispatch({ type: "stage8CloseExportSecret" }));
      add("Vérifier le paquet T1.1", () => void this.verifyExportAxes());
      add("Remettre le paquet (TEST)", () => void this.deliverExportPackage());
      return;
    }
    if (projection.step8State === "BACKUP_PENDING") {
      this.question.textContent = t("Exécutez Backup B (réelle TEST si activée, sinon simulée), puis clôturez la mission.");
      this.help.textContent = t("Un échec ou un résultat UNKNOWN bloque la clôture ; aucun rejeu automatique.");
      add("Backup B v2 + clôture", () => void this.backupV2(), "selected");
      add("Backup B simulée + clôture", () => void this.dispatch({ type: "stage8BackupAndClose" }), "");
      return;
    }
    if (projection.step8State === "CLOSURE_PENDING") {
      this.question.textContent = t("Sauvegarde B vérifiée. Clôturez la mission en lecture seule.");
      this.help.textContent = t("Aucune nouvelle sauvegarde n’est rejouée ; la clôture reprend l’état vérifié.");
      if (!projection.directorSessionActive) {
        add("Reprendre la session dirigeant", () => void this.resumeDirector());
      }
      add("Clôturer la mission", () => void this.dispatch({ type: "stage8BackupAndClose" }), "selected");
      return;
    }

    switch (projection.reportState) {
      case "NOT_PREPARED":
      case "REVIEW_REQUIRED":
        this.renderActionPlan(projection);
        this.question.textContent = t("Préparez le rapport et vérifiez la couverture globale.");
        add("Préparer le rapport", () => void this.dispatch({ type: "stage8PrepareReport" }), "selected");
        return;
      case "DRAFT_READY":
        this.renderActionPlan(projection);
        this.question.textContent = t("Le brouillon est prêt. Gelez le candidat et soumettez-le au dirigeant.");
        this.help.textContent =
          "Le plan d'action reste modifiable jusqu'à la soumission ; toute modification change le digest et impose de préparer à nouveau le rapport.";
        add("Soumettre le candidat", () => void this.dispatch({ type: "stage8SubmitCandidate" }), "selected");
        return;
      case "AWAITING_DIRECTOR_VALIDATION":
        this.question.textContent = t("Le dirigeant valide le candidat présenté.");
        this.choices.innerHTML += `<div class="secret-value">${escapeHtml(projection.candidateDigest.slice(0, 24))}…</div>`;
        add("Valider le candidat", () => void this.validateCandidate(), "selected");
        return;
      case "VALIDATED":
        if (projection.exportState === "AWAITING_CONFIRMATION") {
          this.question.textContent = t("Le plan est préparé. Vérifiez l’aperçu exact puis confirmez la publication.");
          this.help.textContent = t("L’approbation est à usage unique et consommée avant toute écriture.");
          add("Publier les livrables", () => void this.dispatch({ type: "stage8PublishDeliverables" }), "selected");
        } else {
          this.question.textContent = t("Le rapport est validé. Préparez le plan exact des livrables.");
          add("Préparer les livrables", () => void this.dispatch({ type: "stage8PrepareDeliverables" }), "selected");
        }
        return;
      default:
        break;
    }
    this.question.textContent = `État Stage 8 : ${projection.step8State}.`;
    add("Actualiser", () => void this.refresh());
  }

  private async activate(): Promise<void> {
    const envelope = value("activationEnvelope");
    await this.dispatch({ type: "activate", envelopeId: envelope });
  }

  private async unlockOrder(): Promise<void> {
    const handle = await this.promptCode("ORDER_PASSPHRASE", "Mot de passe de commande");
    if (!handle) {
      return;
    }
    await this.dispatch({ type: "stage3UnlockOrder", orderPassphrase: handle });
  }

  private async openInternalReport(): Promise<void> {
    try {
      await this.bridge.openReportReader();
      this.trace.textContent = t("Rapport interne ouvert dans la fenêtre isolée.");
    } catch (error) {
      this.showError(formatError(error));
    }
  }

  private async stage4(event: Stage4EventDto): Promise<void> {
    await this.dispatch({ type: "stage4", event });
  }

  private async promptCode(
    purpose: "DIRECTOR_CODE" | "AUDITOR_CODE" | "ORDER_PASSPHRASE" | "KEY_PASSPHRASE",
    title: string
  ): Promise<SecretHandleDto | null> {
    if (this.bridge.promptSecret) {
      try {
        return await this.bridge.promptSecret(purpose, title);
      } catch (error) {
        this.showError(formatError(error));
        return null;
      }
    }
    return this.secretUi.promptCode(purpose, title);
  }

  private async createDirectorCode(): Promise<void> {
    const handle = await this.promptCode("DIRECTOR_CODE", "Créer le code dirigeant");
    if (handle) {
      await this.dispatch({ type: "stage5D04", directorSecret: handle });
    }
  }

  private async auditorEntry(): Promise<void> {
    const handle = await this.promptCode("AUDITOR_CODE", "Saisir le code auditeur");
    if (handle) {
      await this.dispatch({ type: "stage5D07AuditorEntry", auditorSecret: handle });
    }
  }

  private async renewAuditorCode(): Promise<void> {
    // D06 consumes the Director handle; renewal therefore requires a fresh Director code.
    const handle = await this.promptCode(
      "DIRECTOR_CODE",
      "Autoriser le renouvellement du code auditeur"
    );
    if (!handle) {
      return;
    }
    await this.dispatch({ type: "resumeDirector", directorSecret: handle });
    if (!this.projection?.directorSessionActive) {
      return;
    }
    await this.dispatch({ type: "stage5D06IssueAuditor" });
  }

  private async unlockSession(): Promise<void> {
    const handle = await this.promptCode("DIRECTOR_CODE", "Déverrouiller la session");
    if (handle) {
      await this.dispatch({ type: "unlockSession", directorSecret: handle });
    }
  }

  private async resumeDirector(): Promise<void> {
    const handle = await this.promptCode("DIRECTOR_CODE", "Reprendre la session dirigeant");
    if (handle) {
      await this.dispatch({ type: "resumeDirector", directorSecret: handle });
    }
  }

  private async resumeAuditor(): Promise<void> {
    const handle = await this.promptCode("AUDITOR_CODE", "Reprendre la session auditeur");
    if (handle) {
      await this.dispatch({ type: "resumeAuditor", auditorSecret: handle });
    }
  }

  private showTargetImport(): void {
    this.question.textContent = t("Sélectionnez le fichier TOML de cibles déclarées.");
    this.help.textContent =
      "128 actifs maximum, 256 Kio, adresses dans le périmètre D03. La copie est conservée sous Clé A/imports.";
    this.choices.innerHTML = "";
    const input = document.createElement("input");
    input.id = "fTargetFile";
    input.type = "file";
    input.accept = ".toml,.txt,text/plain";
    this.choices.appendChild(input);
    const confirm = document.createElement("button");
    confirm.type = "button";
    confirm.className = "selected";
    confirm.textContent = t("Importer");
    confirm.addEventListener("click", () => void this.importTargets(input));
    this.choices.appendChild(confirm);
  }

  private async excludeTargets(addresses: string[]): Promise<void> {
    try {
      this.busy = true;
      const projection = await this.bridge.dispatch({ type: "stage6ExcludeTargets", addresses });
      this.apply(projection);
    } catch (error) {
      this.busy = false;
      this.showError(formatError(error));
    }
  }

  private async resolveConflict(address: string, adoptObserved: boolean): Promise<void> {
    try {
      this.busy = true;
      const projection = await this.bridge.dispatch({
        type: "stage6ResolveMacConflict",
        address,
        adoptObserved
      });
      this.apply(projection);
    } catch (error) {
      this.busy = false;
      this.showError(formatError(error));
    }
  }

  private async closeNetworkPartial(): Promise<void> {
    try {
      this.busy = true;
      const projection = await this.bridge.dispatch({ type: "stage6CloseNetworkPartial" });
      this.apply(projection);
    } catch (error) {
      this.busy = false;
      this.showError(formatError(error));
    }
  }

  private async observeTargets(): Promise<void> {
    try {
      this.busy = true;
      const projection = await this.bridge.dispatch({ type: "stage6ObserveTargets" });
      this.apply(projection);
    } catch (error) {
      this.busy = false;
      this.showError(formatError(error));
    }
  }

  private async confirmTargets(addresses: string[]): Promise<void> {
    try {
      this.busy = true;
      const projection = await this.bridge.dispatch({ type: "stage6ConfirmTargets", addresses });
      this.apply(projection);
    } catch (error) {
      this.busy = false;
      this.showError(formatError(error));
    }
  }

  private async importTargets(input: HTMLInputElement): Promise<void> {
    const file = input.files?.[0];
    if (!file) {
      this.showError("Sélectionnez un fichier de cibles.");
      return;
    }
    try {
      this.busy = true;
      const bytes = new Uint8Array(await file.arrayBuffer());
      const projection = await this.bridge.dispatch({
        type: "stage6ImportTargets",
        content: Array.from(bytes)
      });
      this.apply(projection);
    } catch (error) {
      this.busy = false;
      this.showError(formatError(error));
    }
  }

  private async approveNetwork(): Promise<void> {
    await this.dispatch({ type: "stage6ApproveNetworkPlan" });
  }

  private async runNetwork(): Promise<void> {
    await this.dispatch({ type: "stage6RunNetwork" });
  }

  private async backupV2(): Promise<void> {
    const handle = await this.bridge.promptSecret?.(
      "BACKUP_PASSPHRASE",
      "Phrase de passe Backup B"
    );
    if (!handle) {
      return;
    }
    await this.dispatch({
      type: "stage8BackupAndCloseWithPassphrase",
      backupPassphrase: handle
    });
  }

  private async approveR20(address: string): Promise<void> {
    await this.dispatch({ type: "stage6ApproveR20Probe", address });
  }

  private async checkUpdates(): Promise<void> {
    await this.dispatch({ type: "stage7CheckUpdates" });
  }

  private async includeHost(): Promise<void> {
    const assetId = trimmedValue("hostAssetId").toLowerCase();
    const displayName = trimmedValue("hostDisplayName");
    const hostname = trimmedValue("hostHostname");
    const hardwareId = trimmedValue("hostHardwareId");
    if (!/^[0-9a-f]{32}$/.test(assetId)) {
      this.showError("L’identifiant du poste doit contenir 32 caractères hexadécimaux.");
      return;
    }
    if (displayName.length === 0 || hostname.length === 0 || hardwareId.length === 0) {
      this.showError("Le nom, le hostname et l’identifiant matériel sont requis.");
      return;
    }
    await this.dispatch({
      type: "stage7IncludeHost",
      assetId,
      displayName,
      hostname,
      hardwareId
    });
  }

  private hostReviewMarkup(projection: UiProjectionDto): string {
    const activeHost = projection.hostSessions.find((candidate) => candidate.state === "BASELINE_OPEN");
    const host = activeHost ?? projection.hostSessions[projection.hostSessions.length - 1];
    if (!host) {
      return "";
    }
    const findings = projection.findings.filter(
      (finding) => finding.hostAssetId === host.assetId
    );
    const modules = Array.from({ length: 8 }, (_, index) => index + 1)
      .map((module) => {
        const moduleFindings = findings.filter((finding) => finding.module === module);
        const rows = moduleFindings
          .map((finding) => {
            const action = projection.actions.find(
              (candidate) =>
                candidate.hostAssetId === host.assetId &&
                candidate.findingRuleIds.includes(finding.ruleId)
            );
            const status = action ? ` · ${action.status}` : "";
            return `<div class="host-finding">
              <span>H${String(finding.controlCode).padStart(2, "0")} · règle ${finding.ruleId} · P${finding.priorityCode}${finding.unfavorable ? " · défavorable" : ""}${status}</span>
              <input id="decisionJustification-${finding.ruleId}" maxlength="512" placeholder="Justification si report/refus">
              <span class="decision-actions">
                <button type="button" data-host-decision="FIX_NOW" data-slot="${host.slot}" data-rule="${finding.ruleId}">Corriger</button>
                <button type="button" data-host-decision="LATER" data-slot="${host.slot}" data-rule="${finding.ruleId}">Plus tard</button>
                <button type="button" data-host-decision="DO_NOT_FIX" data-slot="${host.slot}" data-rule="${finding.ruleId}">Ne pas corriger</button>
                ${finding.unfavorable ? `<button type="button" data-alfred-rule="${finding.ruleId}" data-control="${finding.controlCode}">Aide Alfred</button>` : ""}
              </span>
            </div>`;
          })
          .join("");
        const reviewed = (host.reviewMask & (1 << (module - 1))) !== 0;
        return `<div class="host-module"><strong>Module ${module}${reviewed ? " · revu" : ""}</strong>${rows || '<span class="pending">Aucun constat.</span>'}
          <button type="button" data-review-slot="${host.slot}" data-review-module="${module - 1}" ${reviewed ? "disabled" : ""}>Marquer revu</button></div>`;
      })
      .join("");
    return `<div class="host-review"><h4>Bilan de ${escapeHtml(host.displayName)}</h4>${modules}</div>`;
  }

  private bindHostReview(projection: UiProjectionDto): void {
    void projection;
    document.querySelectorAll<HTMLButtonElement>("[data-review-module]").forEach((button) => {
      button.addEventListener("click", () => {
        const slot = Number(button.dataset.reviewSlot);
        const module = Number(button.dataset.reviewModule);
        if (Number.isFinite(slot) && Number.isFinite(module)) {
          void this.dispatch({ type: "stage7ReviewModule", slot, module });
        }
      });
    });
    document.querySelectorAll<HTMLButtonElement>("[data-alfred-rule]").forEach((button) => {
      button.addEventListener("click", () => {
        const ruleId = Number(button.dataset.alfredRule);
        const control = Number(button.dataset.control);
        this.explainFinding(ruleId, control);
      });
    });
    document.querySelectorAll<HTMLButtonElement>("[data-host-decision]").forEach((button) => {
      button.addEventListener("click", () => {
        const slot = Number(button.dataset.slot);
        const ruleId = Number(button.dataset.rule);
        const decision = button.dataset.hostDecision as
          | "FIX_NOW"
          | "LATER"
          | "DO_NOT_FIX"
          | undefined;
        if (!Number.isFinite(slot) || !Number.isFinite(ruleId) || !decision) {
          return;
        }
        const justification =
          (document.getElementById(`decisionJustification-${ruleId}`) as HTMLInputElement | null)
            ?.value.trim() ?? "";
        if ((decision === "LATER" || decision === "DO_NOT_FIX") && !justification) {
          this.showError("Une justification est requise pour reporter ou ne pas corriger.");
          return;
        }
        void this.dispatch({
          type: "stage7RecordDecision",
          slot,
          ruleId,
          decision,
          justification: justification || undefined
        });
      });
    });
  }

  private orderMarkup(projection: UiProjectionDto): string {
    if (projection.orderStatus === "VERIFIED" && projection.orderRecap) {
      const recap = projection.orderRecap;
      return `<div class="order-recap"><strong>Votre commande</strong>
        <span>${escapeHtml(recap.company)} · ${escapeHtml(recap.director)}</span>
        <span>Contrat ${escapeHtml(recap.contractReference)} · ${recap.documents} document(s)</span>
        <span>${escapeHtml(recap.product)} · licence ${recap.licenseDays} j</span></div>`;
    }
    if (projection.orderStatus === "ABSENT") {
      return '<div class="order-recap warn"><strong>Votre commande</strong><span>Commande non disponible sur cette clé.</span></div>';
    }
    if (projection.orderStatus === "ORDER_PASSPHRASE_REQUIRED") {
      return '<div class="order-recap warn"><strong>Votre commande</strong><span>Commande chiffrée : déverrouillez-la avec votre mot de passe.</span></div>';
    }
    if (projection.orderStatus === "ORDER_DECRYPT_FAILED") {
      return '<div class="order-recap danger"><strong>Votre commande</strong><span>Mot de passe incorrect ou commande altérée.</span></div>';
    }
    if (projection.orderStatus === "ORDER_IDENTITY_MISSING") {
      return '<div class="order-recap danger"><strong>Votre commande</strong><span>Identité AAK absente sur la Clé A.</span></div>';
    }
    if (projection.orderStatus === "ORDER_PLAINTEXT_REFUSED") {
      return '<div class="order-recap danger"><strong>Votre commande</strong><span>Commande en clair refusée en PRODUCTION.</span></div>';
    }
    return `<div class="order-recap danger"><strong>Votre commande</strong><span>Signature ou liaison invalide : ${escapeHtml(projection.orderStatus)}.</span></div>`;
  }

  private explainFinding(ruleId: number, controlCode: number): void {
    const explanation = `Constat H${String(controlCode).padStart(2, "0")} · règle ${ruleId}. Alfred explique le constat localement : vérifiez la preuve, comparez avec le fonctionnement attendu, puis choisissez Corriger, Plus tard ou Ne pas corriger. Aucune correction automatique n’est lancée.`;
    this.alfredMessage.textContent = explanation;
    this.alfredNote.textContent =
      "Explication statique locale, sans réseau, sans secret et sans pouvoir de décision.";
    this.help.textContent = explanation;
  }

  private openParcEdit(deviceId: number, mode: "rename" | "exclude", label: string): void {
    document.querySelectorAll(".parc-inline-edit").forEach((node) => node.remove());
    const action = mode === "rename" ? "rename" : "exclude";
    const button = document.querySelector<HTMLButtonElement>(
      `.parc-action[data-parc-action="${action}"][data-device-id="${deviceId}"]`
    );
    if (!button) {
      return;
    }
    const form = document.createElement("form");
    form.className = "parc-inline-edit";
    form.setAttribute("role", "group");
    form.setAttribute("aria-label", t(mode === "rename" ? "Nouveau nom" : "Motif d’exclusion"));
    const input = document.createElement("input");
    input.id = `parcEdit-${mode}-${deviceId}`;
    input.maxLength = 120;
    input.value = mode === "rename" ? label : "";
    const fieldLabel = document.createElement("label");
    fieldLabel.htmlFor = input.id;
    fieldLabel.textContent = t(mode === "rename" ? "Nouveau nom" : "Motif d’exclusion");
    input.placeholder = fieldLabel.textContent;
    const submit = document.createElement("button");
    submit.type = "submit";
    submit.textContent = t("Valider");
    const cancel = document.createElement("button");
    cancel.type = "button";
    cancel.textContent = t("Annuler");
    cancel.addEventListener("click", () => form.remove());
    form.append(fieldLabel, input, submit, cancel);
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      const value = input.value.trim();
      if (!value) {
        this.showError("Saisie vide.");
        input.focus();
        return;
      }
      if (mode === "rename") {
        void this.dispatch({ type: "stage6RenameParcDevice", deviceId, label: value });
      } else {
        void this.dispatch({ type: "stage6ExcludeParcDevice", deviceId, reason: value });
      }
      form.remove();
    });
    const device = button.closest(".parc-device");
    (device ?? button).insertAdjacentElement("afterend", form);
    input.focus();
  }

  private parcMarkup(projection: UiProjectionDto): string {
    if (projection.parc.rooms.length === 0) {
      return '<div class="parc-map"><span class="pending">Aucune pièce déclarée.</span></div>';
    }
    return `<div class="parc-map">${projection.parc.rooms
      .map((room) => {
        const devices = projection.parc.devices.filter((device) => device.roomId === room.id);
        const rows = devices
          .map(
            (device) =>
              `<span class="parc-device ${device.state.toLowerCase()}" draggable="true" data-device-id="${device.id}" data-room-id="${room.id}">${escapeHtml(device.label)} · ${escapeHtml(parcStateLabel(device.state))}
                <button type="button" class="parc-action" data-parc-action="confirm" data-device-id="${device.id}">Confirmer</button>
                <button type="button" class="parc-action" data-parc-action="rename" data-device-id="${device.id}" data-label="${escapeHtml(device.label)}">Renommer</button>
                <button type="button" class="parc-action" data-parc-action="exclude" data-device-id="${device.id}">Exclure</button>
              </span>`
          )
          .join("");
        return `<div class="parc-room" data-room-id="${room.id}"><strong>${escapeHtml(room.name)}</strong>${rows || '<span class="pending">Aucun appareil.</span>'}</div>`;
      })
      .join("")}</div>`;
  }

  private parcFormsMarkup(projection: UiProjectionDto): string {
    const rooms = projection.parc.rooms
      .map((room) => `<option value="${room.id}">${escapeHtml(room.name)}</option>`)
      .join("");
    return `<div class="parc-forms">
      <div class="field-row">
        <div class="field"><label for="parcRoomName">Nouvelle pièce</label><input id="parcRoomName" maxlength="120"></div>
        <button id="parcAddRoomBtn" type="button">Ajouter la pièce</button>
      </div>
      <div class="field-row">
        <div class="field"><label for="parcDeviceRoom">Pièce</label><select id="parcDeviceRoom">${rooms}</select></div>
        <div class="field"><label for="parcDeviceType">Type d’appareil</label><select id="parcDeviceType">
          <option value="UNKNOWN">Je ne sais pas</option>
          <option value="WORKSTATION">Poste de travail</option>
          <option value="LAPTOP">Ordinateur portable</option>
          <option value="SERVER">Serveur</option>
          <option value="NAS">NAS / stockage</option>
          <option value="PRINTER">Imprimante</option>
          <option value="NETWORK_EQUIPMENT">Équipement réseau</option>
          <option value="MOBILE">Mobile</option>
          <option value="IOT">Objet connecté</option>
          <option value="OTHER">Autre</option>
        </select></div>
        <div class="field"><label for="parcDeviceLabel">Nom</label><input id="parcDeviceLabel" maxlength="120"></div>
      </div>
      <div class="field-row">
        <div class="field"><label for="parcDeviceIpv4">IPv4</label><input id="parcDeviceIpv4" placeholder="192.168.1.10"></div>
        <div class="field"><label for="parcDeviceMac">MAC</label><input id="parcDeviceMac" placeholder="aa:bb:cc:dd:ee:ff"></div>
        <div class="field"><label for="parcDeviceSerial">Série</label><input id="parcDeviceSerial" maxlength="120"></div>
      </div>
      <button id="parcAddDeviceBtn" type="button" ${rooms ? "" : "disabled"}>Déclarer l’appareil</button>
    </div>`;
  }

  private bindParcActions(projection: UiProjectionDto): void {
    const addRoom = document.getElementById("parcAddRoomBtn") as HTMLButtonElement | null;
    addRoom?.addEventListener("click", () => {
      const name = trimmedValue("parcRoomName");
      if (name) {
        void this.dispatch({ type: "stage6AddRoom", name });
      }
    });
    const addDevice = document.getElementById("parcAddDeviceBtn") as HTMLButtonElement | null;
    addDevice?.addEventListener("click", () => {
      const roomId = Number(value("parcDeviceRoom"));
      const label = trimmedValue("parcDeviceLabel");
      if (!Number.isFinite(roomId) || !label) {
        this.showError("Sélectionnez une pièce et saisissez un nom.");
        return;
      }
      void this.dispatch({
        type: "stage6AddDeclaredDevice",
        roomId,
        label,
        deviceType: value("parcDeviceType") || "UNKNOWN",
        ipv4: trimmedValue("parcDeviceIpv4") || undefined,
        mac: trimmedValue("parcDeviceMac") || undefined,
        serial: trimmedValue("parcDeviceSerial") || undefined
      });
    });
    document.querySelectorAll<HTMLButtonElement>(".parc-action").forEach((button) => {
      button.addEventListener("click", (event) => {
        event.stopPropagation();
        const deviceId = Number(button.dataset.deviceId);
        if (!Number.isFinite(deviceId)) {
          return;
        }
        if (button.dataset.parcAction === "confirm") {
          void this.dispatch({ type: "stage6ConfirmParcDevice", deviceId });
        } else if (button.dataset.parcAction === "rename") {
          this.openParcEdit(deviceId, "rename", button.dataset.label ?? "");
        } else if (button.dataset.parcAction === "exclude") {
          this.openParcEdit(deviceId, "exclude", "");
        }
      });
    });
    document.querySelectorAll<HTMLElement>(".parc-device").forEach((device) => {
      device.addEventListener("dragstart", (event) => {
        event.dataTransfer?.setData("text/plain", device.dataset.deviceId ?? "");
      });
    });
    document.querySelectorAll<HTMLElement>(".parc-room").forEach((room) => {
      room.addEventListener("dragover", (event) => event.preventDefault());
      room.addEventListener("drop", (event) => {
        event.preventDefault();
        const deviceId = Number(event.dataTransfer?.getData("text/plain"));
        const roomId = Number(room.dataset.roomId);
        if (Number.isFinite(deviceId) && Number.isFinite(roomId)) {
          void this.dispatch({ type: "stage6MoveParcDevice", deviceId, roomId });
        }
      });
    });
    void projection;
  }

  private hostListMarkup(projection: UiProjectionDto): string {
    if (projection.hostSessions.length === 0) {
      return '<div class="host-list"><span class="pending">Aucun poste inclus.</span></div>';
    }
    return `<div class="host-list">${projection.hostSessions
      .map((host) => {
        const state = hostStateLabel(host.state);
        const status = hostStatusLabel(host.status);
        const identity = host.identityVerified ? "Identité vérifiée" : "Identité à confirmer";
        return `<span class="pending">${escapeHtml(host.displayName)} · ${escapeHtml(state)} · ${escapeHtml(status)} · ${escapeHtml(identity)}</span>`;
      })
      .join("")}</div>`;
  }

  private async runBaseline(): Promise<void> {
    await this.dispatch({ type: "stage7RunBaseline" });
  }

  private insertEcForm(): void {
    this.choices.insertAdjacentHTML("beforeend", ecProposalForm());
    el<HTMLButtonElement>("ecProposeBtn").addEventListener("click", () => void this.proposeEc());
    this.wireEcForm();
  }

  private insertRecoveryKeyPanel(): void {
    this.choices.insertAdjacentHTML(
      "beforeend",
      `<section class="recovery-key">
        <p class="hint"><strong>Clé de récupération BitLocker en attente.</strong> Affichez-la maintenant et conservez-la hors de l’application. Elle ne sera plus accessible après 60 secondes et n’est jamais enregistrée dans le rapport, le snapshot ou la sauvegarde B.</p>
        <div class="form-actions"><button id="recoveryKeyBtn" type="button">Afficher la clé de récupération</button></div>
      </section>`
    );
    el<HTMLButtonElement>("recoveryKeyBtn").addEventListener("click", () => void this.revealRecoveryKey());
  }

  private async revealRecoveryKey(): Promise<void> {
    try {
      const bytes = await this.bridge.readRecoveryKey();
      const key = new TextDecoder().decode(bytes);
      const container = document.getElementById("secret-reveal");
      const button = document.getElementById("recoveryKeyBtn") as HTMLButtonElement | null;
      if (!container) {
        return;
      }
      container.replaceChildren();
      const value = document.createElement("pre");
      value.id = "recoveryKeyValue";
      value.textContent = key;
      container.appendChild(value);
      if (button) {
        button.disabled = true;
      }
      this.trace.textContent += " · Clé de récupération affichée : conservez-la hors de l’application.";
      window.setTimeout(() => {
        container.replaceChildren();
      }, 60_000);
    } catch (error) {
      this.showError(
        error instanceof Error ? error.message : "Clé de récupération indisponible."
      );
    }
  }

  private wireEcForm(): void {
    const select = document.getElementById("ecRemediation") as HTMLSelectElement | null;
    if (!select) {
      return;
    }
    const update = (): void => {
      document.querySelectorAll<HTMLElement>("[data-ec-param]").forEach((node) => {
        const values = (node.dataset.ecParam ?? "").split(",");
        node.hidden = !values.includes(select.value);
      });
    };
    select.addEventListener("change", update);
    update();
  }

  private async proposeEc(): Promise<void> {
    const remediation = Number(value("ecRemediation"));
    const profile = value("ecProfile");
    const sid = trimmedValue("ecSid");
    const ruleName = trimmedValue("ecRule");
    const account = trimmedValue("ecAccount");
    const share = trimmedValue("ecShare");
    const packageRef = trimmedValue("ecPackageRef");
    const sessionAccount = trimmedValue("ecSessionAccount");
    const timeoutS = Number(value("ecTimeout"));
    const browser = Number(value("ecBrowser"));
    const browserProfile = trimmedValue("ecBrowserProfile");
    const extensionId = trimmedValue("ecExtension");
    const backupTarget = trimmedValue("ecBackupTarget");
    const volumeRef = trimmedValue("ecVolume");
    const irreversibleConsent =
      (document.getElementById("ecIrreversibleConsent") as HTMLInputElement | null)?.checked ===
      true;
    const service = Number(value("ecService"));
    const protocol = Number(value("ecProtocol"));
    const policy = Number(value("ecPolicy"));
    if (remediation === 4) {
      if (!isSafeEcToken(sid) || !/^S-1-[0-9-]+-501$/.test(sid)) {
        this.showError("SID REM04 invalide : SID du compte invité (S-1-…-501) attendu, 128 caractères maximum.");
        return;
      }
      await this.dispatch({ type: "stage7ProposeEc", remediation, sid });
      return;
    }
    if (remediation === 6) {
      if (!isSafeEcToken(ruleName)) {
        this.showError(
          "Nom de règle REM06 invalide : 128 caractères maximum, lettres/chiffres/espace/-_. autorisés."
        );
        return;
      }
      await this.dispatch({ type: "stage7ProposeEc", remediation, ruleName });
      return;
    }
    if (remediation === 1) {
      await this.dispatch({ type: "stage7ProposeEc", remediation, profile });
      return;
    }
    if (remediation === 7 || remediation === 22) {
      if (!isSafePackageRef(packageRef)) {
        this.showError(
          "Référence paquet invalide : identifiant du catalogue, sans chemin absolu ni « .. », 128 caractères maximum."
        );
        return;
      }
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: remediation === 7 ? 10 : 20, packageRef }
      });
      return;
    }
    if (remediation === 3) {
      if (!isSafeEcToken(sessionAccount) || timeoutS < 60 || timeoutS > 3600) {
        this.showError(
          "REM03 invalide : compte de session exact et délai entre 60 et 3600 secondes requis."
        );
        return;
      }
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 5, account: sessionAccount, timeoutS }
      });
      return;
    }
    if (remediation === 5) {
      await this.dispatch({ type: "stage7ProposeEc", remediation });
      return;
    }
    if (remediation === 20) {
      const chromiumId = /^[a-p]{32}$/.test(extensionId);
      const firefoxId =
        /^[A-Za-z0-9._@{}:-]{1,128}$/.test(extensionId) && !extensionId.includes("..");
      if (!isSafeEcToken(browserProfile) || (browser === 3 ? !firefoxId : !chromiumId)) {
        this.showError(
          "REM20 invalide : profil navigateur exact et identifiant d’extension valide requis (32 lettres a–p pour Chrome/Edge, identifiant Firefox sinon)."
        );
        return;
      }
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 18, browser, browserProfile, extensionId }
      });
      return;
    }
    if (remediation === 21) {
      if (!isSafePackageRef(backupTarget)) {
        this.showError(
          "REM21 invalide : référence de cible du catalogue attendue, sans chemin absolu ni « .. »."
        );
        return;
      }
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 19, targetRef: backupTarget }
      });
      return;
    }
    if (remediation === 9) {
      if (!/^[A-Za-z0-9_.:-]{1,64}$/.test(volumeRef) || volumeRef.includes("..")) {
        this.showError("REM09 invalide : volume système exact attendu (ex. C:).");
        return;
      }
      if (!irreversibleConsent) {
        this.showError(
          "REM09 exige la confirmation explicite du caractère irréversible et de la conservation de la clé de récupération."
        );
        return;
      }
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 11, volumeRef }
      });
      return;
    }
    if (remediation === 11) {
      if (!isSafeEcToken(account) || ["administrator", "guest"].includes(account.toLowerCase())) {
        this.showError(
          "Compte REM11 invalide : nom exact d’un admin local, hors Administrator/Guest, 128 caractères maximum."
        );
        return;
      }
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 12, accountName: account }
      });
      return;
    }
    if (remediation === 12) {
      if (!isSafeEcToken(share) || share.endsWith("$")) {
        this.showError(
          "Partage REM12 invalide : nom exact d’un partage non système, sans $, 128 caractères maximum."
        );
        return;
      }
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 13, shareName: share }
      });
      return;
    }
    if (remediation === 14) {
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 14, service }
      });
      return;
    }
    if (remediation === 16) {
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 15, protocol }
      });
      return;
    }
    if (remediation === 17) {
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 16 }
      });
      return;
    }
    if (remediation === 19) {
      await this.dispatch({
        type: "stage7ProposeEcTarget",
        remediation,
        target: { kind: 17, policy }
      });
      return;
    }
    await this.dispatch({ type: "stage7ProposeEc", remediation });
  }

  private async submitH26Declaration(): Promise<void> {
    const backupRef = trimmedValue("h26BackupRef");
    const testDate = value("h26TestDate");
    const evidenceRef = trimmedValue("h26EvidenceRef");
    const result = trimmedValue("h26Result");
    const scope = trimmedValue("h26Scope");
    if (!backupRef || !testDate || !result || !scope) {
      this.showError("Déclaration H26 incomplète : référence, date, résultat et périmètre sont requis.");
      return;
    }
    const testDateUtcS = Math.floor(new Date(`${testDate}T00:00:00Z`).getTime() / 1000);
    if (!Number.isFinite(testDateUtcS) || testDateUtcS <= 0) {
      this.showError("Date de test H26 invalide.");
      return;
    }
    await this.dispatch({
      type: "stage7SubmitH26Declaration",
      backupRef,
      testDateUtcS,
      evidenceRef: evidenceRef || undefined,
      result,
      scope
    });
  }

  private async validateCandidate(): Promise<void> {
    const handle = await this.promptCode(
      "DIRECTOR_CODE",
      "Valider le rapport en tant que dirigeant"
    );
    if (!handle) {
      return;
    }
    await this.dispatch({
      type: "stage8ValidateDirector",
      presentedCandidateDigest: this.projection?.candidateDigest ?? "",
      directorSecret: handle
    });
  }

  private async confirmAsDirector(actionId: number): Promise<void> {
    const handle = await this.promptCode(
      "DIRECTOR_CODE",
      "Confirmer l'acceptation de risque en tant que dirigeant"
    );
    if (!handle) {
      return;
    }
    await this.dispatch({
      type: "stage8DirectorConfirmAction",
      actionId,
      directorSecret: handle
    });
  }

  private async revealSecret(): Promise<void> {
    await this.dispatch({ type: "stage8RevealExportSecret" });
    await this.openSecretWindow("export", this.projection?.secretRemainingMs ?? null);
  }

  private async openSecretWindow(
    kind: "handover" | "export",
    remainingMs: number | null = null
  ): Promise<void> {
    if (this.bridge.openSecretWindow) {
      try {
        await this.bridge.openSecretWindow(kind, remainingMs);
      } catch (error) {
        this.showError(formatError(error));
      }
      return;
    }
    if (kind === "handover") {
      await this.secretUi.showHandoverCode();
    } else {
      await this.secretUi.showExportSecret(remainingMs);
    }
  }

  private async dispatch(event: UiEventDto): Promise<void> {
    if (this.busy) {
      return;
    }
    this.busy = true;
    this.error = null;
    this.choices.setAttribute("aria-busy", "true");
    this.choices.querySelectorAll<HTMLButtonElement>("button").forEach((button) => {
      button.disabled = true;
    });
    const request = ++this.projectionRequest;
    try {
      const projection = await this.bridge.dispatch(event);
      if (request === this.projectionRequest) {
        this.apply(projection);
      }
    } catch (error) {
      await this.refreshAfterError(error);
    }
  }

  private async verifyExportAxes(): Promise<void> {
    try {
      const axes: ReaderAxesDto = await this.bridge.verifyExportAxes();
      this.trace.textContent = formatReaderAxes(axes);
    } catch (error) {
      this.showError(formatError(error));
    }
  }

  private async deliverExportPackage(): Promise<void> {
    try {
      const delivery = await this.bridge.deliverExportPackage();
      this.trace.textContent = `Remise TEST locale : ${delivery.status}, ${delivery.copiedFiles} fichier(s).`;
    } catch (error) {
      this.showError(formatError(error));
    }
  }

  /** Refreshes the server projection before rendering an error/recovery banner (1A-05). */
  private async refreshAfterError(error: unknown): Promise<void> {
    const request = ++this.projectionRequest;
    try {
      const projection = await this.bridge.getProjection();
      if (projection && request === this.projectionRequest) {
        this.projection = projection;
      }
    } catch {
      // Keep the last known projection; the original error remains the primary signal.
    }
    this.busy = false;
    this.error = formatError(error);
    this.render();
  }

  private async refresh(): Promise<void> {
    try {
      const projection = await this.bridge.getProjection();
      if (projection) {
        this.apply(projection);
      } else {
        this.renderNewMission();
      }
    } catch (error) {
      this.showError(formatError(error));
    }
  }

  private async showCapabilities(): Promise<void> {
    try {
      const manifest = await this.bridge.capabilityManifest();
      el<HTMLDivElement>("capabilityBody").innerHTML = capabilityTable(manifest);
      this.capabilityFocus.open(el<HTMLButtonElement>("capabilityClose"));
      translateDocument();
    } catch (error) {
      this.showError(formatError(error));
    }
  }

  private showLimits(): void {
    this.help.textContent =
      "Limite : démonstrateur V0 hors-ligne. Les doublures TEST sont identifiées. Aucun secret n’est affiché hors SECRET_UI. Aucun rejeu automatique après UNKNOWN.";
  }

  private showError(message: string): void {
    this.error = message;
    this.renderNotices();
  }
}



