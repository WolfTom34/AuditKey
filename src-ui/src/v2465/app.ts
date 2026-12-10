/**
 * Entrée V24.6.5 derrière flag.
 *
 * Cette application ne remplace pas le cockpit historique : elle lit la même projection et
 * n'affiche que les écrans de la vague 1 (`commande`, `missions`, `expired`). Les autres
 * écrans restent désactivés dans le rail avec leur motif.
 */

import type { CockpitBridge } from "../bridge";
import type { MissionSummaryDto, UiProjectionDto } from "../types";
import { button, card, chip, field, kv, notice, table, tiles } from "./components";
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

const IMPLEMENTED: readonly ScreenId[] = ["commande", "missions", "expired"];

export class V2465App {
  private projection: UiProjectionDto | null = null;
  private screen: ScreenId = "commande";
  private language: "fr" | "en" = "fr";
  private theme: "light" | "dark" = "light";
  private alfredLevel: Level = "COMPRENDRE";
  private missions: readonly MissionSummaryDto[] = [];
  private missionError: string | null = null;
  private keyADir = "";
  private unsubscribe: (() => void) | null = null;
  private mount: HTMLElement | null = null;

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

  stop(): void {
    this.unsubscribe?.();
    this.unsubscribe = null;
  }

  private defaultScreen(projection: UiProjectionDto): ScreenId {
    const state = projection.license?.status;
    if (state === "EXPIRED" || state === "TIME_UNAVAILABLE") return "expired";
    return "commande";
  }

  private navigate(screen: ScreenId): void {
    if (!IMPLEMENTED.includes(screen)) return;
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
      hint: "Vague 1 · commande, missions et licence",
      children: this.content(),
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
        "Aucune mission n'est ouverte. Créez ou ouvrez une mission dans le cockpit classique, puis revenez ici."
      ),
      alfredLevel: this.alfredLevel,
      journal: [],
      actions: this.actions(),
      hint: "Aucune projection disponible",
      children: this.missionsContent(),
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

  private content(): readonly Node[] {
    if (this.screen === "missions") return this.missionsContent();
    if (this.screen === "expired") return this.expiredContent();
    return this.orderContent();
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
            ["Séquence", "Mission", "État", "Prochain audit"],
            this.missions.map((mission) => [
              String(mission.auditSequence ?? "—"),
              mission.displayName ?? mission.auditId.slice(0, 12),
              mission.state,
              mission.nextAuditDueUtcS ? new Date(mission.nextAuditDueUtcS * 1000).toLocaleDateString() : "—"
            ])
          )
        : notice(
            "info",
            this.missionError ?? "Aucune mission listée. Saisissez le chemin de la Clé A, puis « Lister »."
          );
    return [
      card(
        "Missions",
        h(
          "div",
          { class: "stack" },
          field("Chemin de la Clé A", input),
          h("div", { class: "row" }, button("Lister", () => void this.loadMissions(), { variant: "primary" })),
          list
        )
      ),
      card(
        "Ouverture d'une mission",
        notice("info", "L'ouverture depuis cette liste arrive en vague 2 ; le cockpit classique reste disponible.")
      )
    ];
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
    if (this.screen === "missions") {
      return h(
        "div",
        { class: "row" },
        this.projection ? button("Voir la commande", () => this.navigate("commande"), { variant: "primary" }) : null,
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
    return h(
      "div",
      { class: "row" },
      button("Voir les missions", () => this.navigate("missions"), { variant: "primary" }),
      back
    );
  }

  private alfredText(state: string | null): Node {
    if (this.screen === "expired") {
      return h(
        "p",
        {},
        "La licence est expirée ou le temps n'est pas qualifié. Aucun nouvel audit ne peut démarrer ; l'audit existant reste consultable."
      );
    }
    if (this.screen === "missions") {
      return h(
        "p",
        {},
        "Le registre affiche un statut non autoritaire. La licence et le snapshot de mission font foi."
      );
    }
    return h(
      "p",
      {},
      state
        ? "Vérifiez le récapitulatif de la commande et l'état de la licence. Aucun code ni secret n'est affiché ici."
        : "Aucune licence n'est encore enregistrée. L'activation de la clé démarrera la licence de 365 jours."
    );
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
}
