/**
 * Entrée V24.6.5 derrière flag.
 *
 * Cette application ne remplace pas le cockpit historique : elle lit la même projection.
 * Vague 1 : `commande`, `missions`, `expired`.
 * Vague 2 : `activation`, `entreprise`, `auditeur`, `login`, ouverture d'une mission.
 *
 * Aucun code ni secret n'est affiché dans la page : D04, D07 et le déverrouillage de commande
 * passent exclusivement par `SECRET_UI`.
 */

import type { CockpitBridge } from "../bridge";
import type {
  MissionConfigDto,
  MissionSummaryDto,
  SecretHandleDto,
  UiEventDto,
  UiProjectionDto
} from "../types";
import { button, card, chip, field, kv, notice, segmented, table, tiles } from "./components";
import { h } from "./dom";
import { setV2465 } from "./flag";
import { LICENSE_LABELS, licenseTone } from "./license";
import {
  shell,
  type JournalEntry,
  type ScreenGate,
  type ScreenId
} from "./shell";
import { toView } from "./adapter";
import "./theme.css";

type Level = "PAS_A_PAS" | "COMPRENDRE" | "DETAILS";
type Designation = "SELF" | "OTHER";
type Handover = "DECLARED_DELIVERED" | "SELF_ACCESS_PREPARED";

const IMPLEMENTED: readonly ScreenId[] = [
  "commande",
  "activation",
  "entreprise",
  "auditeur",
  "login",
  "missions",
  "expired"
];

interface OpenForm {
  auditId: string;
  assetId: string;
  keyAId: string;
  keyBDir: string;
  envelopeId: string;
  environment: "TEST" | "PRODUCTION";
  targetOs: "MACOS" | "WINDOWS" | "OTHER";
  networkMode: "SIMULATED" | "REAL";
}

export class V2465App {
  private projection: UiProjectionDto | null = null;
  private screen: ScreenId = "commande";
  private language: "fr" | "en" = "fr";
  private theme: "light" | "dark" = "light";
  private alfredLevel: Level = "COMPRENDRE";
  private missions: readonly MissionSummaryDto[] = [];
  private missionError: string | null = null;
  private keyADir = "";
  private envelope = "";
  private designation: Designation = "OTHER";
  private handover: Handover = "DECLARED_DELIVERED";
  private error: string | null = null;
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
    this.unsubscribe = await this.bridge.onProjectionChanged((projection) => {
      this.projection = projection;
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
      case "HOSTS":
      case "REPORT":
        return "login";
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
      hint: "Vague 2 · activation, entreprise, auditeur, login",
      children: this.withError(this.content()),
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
  }

  private renderWithoutMission(): void {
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
      children: this.withError(this.missionsContent()),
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
  }

  private withError(content: readonly Node[]): readonly Node[] {
    return this.error ? [notice("bad", this.error), ...content] : content;
  }

  private content(): readonly Node[] {
    switch (this.screen) {
      case "missions":
        return this.missionsContent();
      case "expired":
        return this.expiredContent();
      case "activation":
        return this.activationContent();
      case "entreprise":
        return this.companyContent();
      case "auditeur":
        return this.auditorContent();
      case "login":
        return this.loginContent();
      default:
        return this.orderContent();
    }
  }

  private orderContent(): readonly HTMLElement[] {
    const view = toView(this.projection!, "commande");
    const company = view.company;
    const rows = company
      ? [
          { term: "Raison sociale", value: company.name },
          { term: "Dirigeant", value: company.director },
          { term: "Référence", value: company.contractReference, mono: true },
          { term: "Produit", value: company.product },
          { term: "Licence", value: `${company.licenseDays} jours` }
        ]
      : [];
    return [
      company
        ? card("Votre commande", kv(rows))
        : notice("warn", "Aucune commande vérifiée n'est disponible pour cette mission."),
      card(
        "Couverture hôte",
        tiles([
          {
            value: `${view.coverage.numerator}/${view.coverage.denominator}`,
            label: "Couples couverts"
          },
          {
            value: view.coverage.thresholdMet ? "Atteint" : "Non atteint",
            label: "Seuil 70 %"
          },
          {
            value: String(view.findings.length),
            label: "Constats"
          }
        ])
      ),
      card(
        "Licence",
        view.license
          ? h(
              "div",
              { class: "row" },
              chip(LICENSE_LABELS[view.license][this.language], licenseTone(view.license), true)
            )
          : notice("info", "Aucune licence enregistrée : aucun nouvel audit n'est ouvert.")
      ),
      view.unavailable.length > 0
        ? card(
            "Données non disponibles",
            h(
              "p",
              { class: "muted small-text" },
              `Champs absents de la projection : ${view.unavailable.join(", ")}.`
            )
          )
        : null
    ].filter((value): value is HTMLElement => value !== null);
  }

  private activationContent(): readonly HTMLElement[] {
    const projection = this.projection!;
    const view = toView(projection, "activation");
    const company = view.company;
    const items: HTMLElement[] = [];
    if (company) {
      items.push(
        card(
          "Votre commande",
          kv([
            { term: "Raison sociale", value: company.name },
            { term: "Dirigeant", value: company.director },
            { term: "Référence", value: company.contractReference, mono: true },
            { term: "Produit", value: company.product },
            { term: "Licence", value: `${company.licenseDays} jours` }
          ])
        )
      );
    } else {
      items.push(notice("warn", "Aucune commande vérifiée n'est disponible pour cette mission."));
    }
    if (projection.orderStatus === "ORDER_PASSPHRASE_REQUIRED") {
      items.push(
        card(
          "Commande chiffrée",
          h(
            "div",
            { class: "stack" },
            notice(
              "info",
              "Le mot de passe de commande est saisi dans la fenêtre sécurisée ; il n'est jamais affiché ici."
            ),
            h(
              "div",
              { class: "row" },
              button("Déverrouiller la commande", () => void this.unlockOrder(), {
                variant: "primary"
              })
            )
          )
        )
      );
    }
    if (projection.phase === "ACTIVATION") {
      const canActivate =
        projection.orderStatus === "VERIFIED" || projection.orderStatus === "ABSENT";
      const input = h("input", {
        value: this.envelope,
        attrs: {
          type: "text",
          autocomplete: "off",
          "aria-label": "Envelope ID du contrat"
        },
        on: {
          input: (event) => {
            this.envelope = (event.target as HTMLInputElement).value;
          }
        }
      });
      items.push(
        card(
          "Activer la clé",
          h(
            "div",
            { class: "stack" },
            field("Envelope ID du contrat", input, "Relie la clé au contrat ; ce n'est pas un secret."),
            h(
              "div",
              { class: "row" },
              button("Activer la clé", () => void this.activate(), {
                variant: "primary",
                disabled: !canActivate
              })
            ),
            !canActivate
              ? notice("warn", `Commande non activable : ${projection.orderStatus}.`)
              : null
          )
        )
      );
      items.push(
        notice(
          "info",
          "L'activation démarre la licence de 365 jours et ouvre la présentation guidée."
        )
      );
    } else {
      items.push(notice("ok", "Activation confirmée sur la Clé A."));
    }
    return items;
  }

  private companyContent(): readonly Node[] {
    const projection = this.projection!;
    const view = toView(projection, "entreprise");
    const company = view.company;
    if (!company) return [notice("warn", "Aucun profil entreprise disponible.")];
    const sites = company.sites.map((site) => `${site.name} (${site.city})`).join(", ");
    const items: Node[] = [
      card(
        "Identité",
        kv([
          { term: "Raison sociale", value: company.name },
          { term: "SIRET", value: company.siret ?? "—", mono: true },
          { term: "Secteur", value: company.sector ?? "—" },
          { term: "Activité", value: company.activity ?? "—" }
        ])
      ),
      card(
        "Dirigeant",
        kv([
          {
            term: "Nom",
            value:
              `${company.directorFirstName ?? ""} ${company.directorLastName ?? ""}`.trim() ||
              company.director
          },
          { term: "Fonction", value: company.directorRole ?? "—" },
          { term: "E-mail", value: company.directorEmail ?? "—" },
          { term: "Téléphone", value: company.directorPhone ?? "—" }
        ])
      ),
      card(
        "Organisation",
        kv([
          {
            term: "Salariés",
            value: company.employees !== null ? String(company.employees) : "—"
          },
          { term: "Sites", value: sites || "—" },
          {
            term: "Postes estimés",
            value:
              company.estimatedWorkstations !== null
                ? String(company.estimatedWorkstations)
                : "—"
          },
          { term: "Informatique", value: company.management ?? "—" }
        ])
      ),
      card(
        "Ressenti face au risque",
        kv([
          { term: "Niveau", value: company.perceivedRisk ?? "—" },
          { term: "Précision", value: company.perceivedRiskNote ?? "—" }
        ])
      ),
      card(
        "Commande",
        kv([
          { term: "Référence", value: company.orderReference ?? company.contractReference, mono: true },
          { term: "Signature", value: company.contractSignedAt ?? "—" },
          { term: "CG", value: company.termsVersion ?? "—" },
          { term: "Produit", value: company.product },
          { term: "Licence", value: `${company.licenseDays} jours` }
        ])
      )
    ];
    if (projection.phase === "PRESENTATION") {
      items.push(
        notice(
          "info",
          "La présentation guidée S01–S07 reste dans le cockpit classique jusqu'à la vague 3. Terminez-la, puis revenez ici pour D02–D07."
        )
      );
    }
    if (projection.phase === "ACTIVATION") {
      items.push(notice("warn", "Activez d'abord la clé pour ouvrir la présentation."));
    }
    return items;
  }

  private auditorContent(): readonly Node[] {
    const projection = this.projection!;
    const items: Node[] = [];
    if (!projection.stage5D03Done) {
      items.push(
        notice(
          "warn",
          "D03 (périmètre) doit être complété dans le cockpit classique avant D04. La vague 3 branchera D03 ici."
        )
      );
    }
    if (!projection.stage5D02Done) {
      const choice = segmented(
        [
          { value: "OTHER", label: "Autre personne", selected: this.designation === "OTHER" },
          { value: "SELF", label: "Le dirigeant", selected: this.designation === "SELF" }
        ],
        (value) => {
          this.designation = value === "SELF" ? "SELF" : "OTHER";
          this.render();
        },
        "Désignation de l'auditeur"
      );
      items.push(
        card(
          "D02 · Désignation",
          h(
            "div",
            { class: "stack" },
            choice,
            notice(
              "info",
              "Même en cumul SELF, le rôle DIRECTOR ne remplace jamais le rôle AUDITOR."
            ),
            h(
              "div",
              { class: "row" },
              button(
                "Enregistrer la désignation",
                () => void this.dispatch({ type: "stage5D02", designation: this.designation }),
                { variant: "primary" }
              )
            )
          )
        )
      );
    } else {
      items.push(
        notice("ok", `D02 enregistré (${projection.auditorMode ?? "—"}).`)
      );
    }
    if (projection.stage5D02Done && projection.stage5D03Done && !projection.stage5D04Done) {
      items.push(
        card(
          "D04 · Code dirigeant",
          h(
            "div",
            { class: "stack" },
            notice("info", "Le code dirigeant est créé dans la fenêtre sécurisée."),
            h(
              "div",
              { class: "row" },
              button("Créer le code dirigeant", () => void this.createDirectorCode(), {
                variant: "primary"
              })
            )
          )
        )
      );
    }
    if (projection.stage5D04Done && !projection.stage5D05Done) {
      items.push(
        card(
          "D05 · Information du personnel",
          h(
            "div",
            { class: "stack" },
            notice(
              "info",
              "Confirmez que l'information signée du personnel a été remise avant de générer le code auditeur."
            ),
            h(
              "div",
              { class: "row" },
              button(
                "Confirmer l'information",
                () => void this.dispatch({ type: "stage5D05", confirmed: true }),
                { variant: "primary" }
              )
            )
          )
        )
      );
    }
    if (projection.stage5D05Done && !projection.stage5D06Issued) {
      items.push(
        card(
          "D06 · Code auditeur",
          h(
            "div",
            { class: "stack" },
            notice("info", "Le code 72 h est généré à partir du code dirigeant."),
            h(
              "div",
              { class: "row" },
              button("Générer le code auditeur", () => void this.dispatch({ type: "stage5D06IssueAuditor" }), {
                variant: "primary"
              })
            )
          )
        )
      );
    }
    if (projection.stage5D06Issued && !projection.stage5D06HandedOver) {
      const select = h(
        "select",
        {
          class: "inp",
          on: {
            change: (event) => {
              this.handover = (event.target as HTMLSelectElement).value as Handover;
            }
          }
        },
        h(
          "option",
          { value: "DECLARED_DELIVERED", selected: this.handover === "DECLARED_DELIVERED" },
          "Remis à un autre auditeur"
        ),
        h(
          "option",
          { value: "SELF_ACCESS_PREPARED", selected: this.handover === "SELF_ACCESS_PREPARED" },
          "Accès self préparé"
        )
      );
      items.push(
        card(
          "D06 · Remise séparée",
          h(
            "div",
            { class: "stack" },
            field("Mode de remise", select),
            h(
              "div",
              { class: "row" },
              button(
                "Déclarer la remise",
                () =>
                  void this.dispatch({
                    type: "stage5D06Handover",
                    handover: this.handover
                  }),
                { variant: "primary" }
              ),
              button("Afficher le code", () => void this.openHandover(), { variant: "ghost" })
            )
          )
        )
      );
    }
    if (projection.stage5D06HandedOver && !projection.stage5D07Done) {
      items.push(
        card(
          "D07 · Entrée auditeur",
          h(
            "div",
            { class: "stack" },
            notice("info", "Le code auditeur est saisi dans la fenêtre sécurisée."),
            h(
              "div",
              { class: "row" },
              button("Saisir le code auditeur", () => void this.auditorEntry(), {
                variant: "primary"
              })
            )
          )
        )
      );
    }
    if (projection.stage5D07Done) {
      items.push(notice("ok", "Session auditeur active. Le parcours réseau arrive en vague 3."));
    }
    if (projection.auditorRenewalRequired) {
      items.push(
        notice(
          "warn",
          "Code auditeur expiré ou perdu : un nouveau code exige une reprise de la session dirigeant."
        )
      );
    }
    return items;
  }

  private loginContent(): readonly Node[] {
    const projection = this.projection!;
    const items: Node[] = [];
    if (projection.stage5D07Done) {
      items.push(
        notice("ok", "Session auditeur active."),
        card(
          "Session",
          kv([
            { term: "Auditeur", value: projection.auditorSessionActive ? "Connecté" : "Non connecté" },
            {
              term: "Code",
              value: projection.auditorCodeExpired ? "Expiré" : "Valide ou non requis"
            },
            {
              term: "Reprise",
              value: projection.auditorResumeAvailable ? "Disponible" : "Non disponible"
            }
          ])
        )
      );
      if (projection.phase === "NETWORK" || projection.phase === "HOSTS" || projection.phase === "REPORT") {
        items.push(
          notice(
            "info",
            "Le parcours réseau et postes arrive en vague 3 ; le cockpit classique reste disponible."
          )
        );
      }
    } else {
      items.push(
        card(
          "Connexion de l'auditeur",
          h(
            "div",
            { class: "stack" },
            notice("info", "Le code auditeur est saisi dans la fenêtre sécurisée."),
            h(
              "div",
              { class: "row" },
              button("Saisir le code auditeur", () => void this.auditorEntry(), {
                variant: "primary"
              })
            )
          )
        )
      );
    }
    if (projection.auditorRenewalRequired) {
      items.push(
        card(
          "Renouvellement",
          h(
            "div",
            { class: "stack" },
            notice("warn", "Le code est expiré ou perdu. Le renouvellement exige le code dirigeant."),
            h(
              "div",
              { class: "row" },
              button("Renouveler le code", () => void this.renewAuditorCode(), {
                variant: "primary"
              })
            )
          )
        )
      );
    }
    return items;
  }

  private missionsContent(): readonly Node[] {
    const input = h("input", {
      value: this.keyADir,
      attrs: { type: "text", placeholder: "/Volumes/CLE-A", "aria-label": "Chemin de la Clé A" },
      on: {
        input: (event) => {
          this.keyADir = (event.target as HTMLInputElement).value;
        }
      }
    });
    const list =
      this.missions.length > 0
        ? table(
            ["Séquence", "Mission", "État", "Prochain audit", "Action"],
            this.missions.map((mission) => [
              String(mission.auditSequence ?? "—"),
              mission.displayName ?? mission.auditId.slice(0, 12),
              mission.state,
              mission.nextAuditDueUtcS
                ? new Date(mission.nextAuditDueUtcS * 1000).toLocaleDateString()
                : "—",
              button(
                "Choisir",
                () => {
                  this.openForm.auditId = mission.auditId;
                  this.openForm.assetId = mission.assetId;
                  this.render();
                },
                { small: true }
              )
            ])
          )
        : notice(
            "info",
            this.missionError ??
              "Aucune mission listée. Saisissez le chemin de la Clé A, puis « Lister »."
          );
    return [
      card(
        "Missions",
        h(
          "div",
          { class: "stack" },
          field("Chemin de la Clé A", input),
          h(
            "div",
            { class: "row" },
            button("Lister", () => void this.loadMissions(), { variant: "primary" })
          ),
          list
        )
      ),
      this.openMissionContent()
    ];
  }

  private openMissionContent(): HTMLElement {
    const text = (
      key: "keyAId" | "keyBDir" | "envelopeId",
      label: string,
      placeholder: string
    ): HTMLElement => {
      const input = h("input", {
        value: this.openForm[key],
        attrs: { type: "text", placeholder },
        on: {
          input: (event) => {
            this.openForm[key] = (event.target as HTMLInputElement).value;
          }
        }
      });
      return field(label, input);
    };
    const select = <T extends string>(
      value: T,
      options: readonly { readonly value: T; readonly label: string }[],
      onChange: (value: T) => void
    ): HTMLElement =>
      h(
        "select",
        {
          class: "inp",
          on: {
            change: (event) => onChange((event.target as HTMLSelectElement).value as T)
          }
        },
        options.map((option) =>
          h(
            "option",
            { value: option.value, selected: option.value === value },
            option.label
          )
        )
      );
    const selected = Boolean(this.openForm.auditId);
    return card(
      "Ouvrir une mission",
      h(
        "div",
        { class: "stack" },
        selected
          ? kv([
              { term: "Audit", value: this.openForm.auditId, mono: true },
              { term: "Asset", value: this.openForm.assetId, mono: true }
            ])
          : notice("info", "Choisissez une mission dans la liste, puis complétez les champs."),
        text("keyAId", "Key A ID (hex)", "32 caractères hexadécimaux"),
        text("keyBDir", "Clé B (chemin)", "/Volumes/CLE-B"),
        text("envelopeId", "Envelope ID", "Envelope ID du contrat"),
        field(
          "Environnement",
          select(
            this.openForm.environment,
            [
              { value: "TEST", label: "TEST" },
              { value: "PRODUCTION", label: "PRODUCTION" }
            ],
            (value) => {
              this.openForm.environment = value;
            }
          )
        ),
        field(
          "OS cible",
          select(
            this.openForm.targetOs,
            [
              { value: "MACOS", label: "macOS" },
              { value: "WINDOWS", label: "Windows" },
              { value: "OTHER", label: "Autre" }
            ],
            (value) => {
              this.openForm.targetOs = value;
            }
          )
        ),
        field(
          "Réseau",
          select(
            this.openForm.networkMode,
            [
              { value: "SIMULATED", label: "Simulé (TEST)" },
              { value: "REAL", label: "Réel (TEST)" }
            ],
            (value) => {
              this.openForm.networkMode = value;
            }
          )
        ),
        h(
          "div",
          { class: "row" },
          button("Ouvrir", () => void this.openSelectedMission(), {
            variant: "primary"
          })
        )
      )
    );
  }

  private expiredContent(): readonly Node[] {
    const view = toView(this.projection!, "expired");
    return [
      notice("bad", "La licence ne permet plus de nouvel audit."),
      card(
        "Licence",
        kv([
          { term: "État", value: view.license ? LICENSE_LABELS[view.license][this.language] : "Inconnue" },
          { term: "Téléchargement", value: "Disponible avec le code dirigeant (vague 2)" }
        ])
      ),
      card(
        "Audit complet",
        h(
          "p",
          { class: "muted small-text" },
          "Le téléchargement de l'audit complet reste possible avec le code dirigeant. Il sera branché en vague 2."
        )
      )
    ];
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
        button("Voir les missions", () => this.navigate("missions"), { variant: "primary" }),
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
    try {
      this.projection = await this.bridge.dispatch(event);
      this.screen = this.defaultScreen(this.projection);
      this.render();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }

  private async promptSecret(
    purpose: "DIRECTOR_CODE" | "AUDITOR_CODE" | "ORDER_PASSPHRASE",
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
      this.render();
    } catch (error) {
      this.error = String(error);
      this.render();
    }
  }
}
