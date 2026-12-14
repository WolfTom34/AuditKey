/**
 * Shell V24.6.5 : rail guidé, topbar, scène, Alfred et journal.
 *
 * Le shell ne décide rien : il affiche l'écran courant, les gates fournis par Rust et l'état de
 * licence. Le rail est visuel ; la navigation reste guidée par l'action principale de l'écran.
 * Aucun secret, aucun code et aucune donnée de commande ne transite par ce module.
 */

import { chip, icon, segmented, type ChipTone } from "./components";
import { h, type Child } from "./dom";
import type { LicenseState } from "./license";

export type { LicenseState } from "./license";

/** Vrai si la chaîne est un écran connu du registre. */
export function isScreenId(value: string): value is ScreenId {
  return Object.prototype.hasOwnProperty.call(SCREENS, value);
}

export type ScreenId =
  | "commande"
  | "activation"
  | "entreprise"
  | "auditeur"
  | "login"
  | "declaration"
  | "scan"
  | "carte"
  | "securite"
  | "postes"
  | "poste"
  | "remediation"
  | "cloture"
  | "rapport"
  | "suivi"
  | "nouvelAudit"
  | "missions"
  | "expired";

export type PhaseId = "prepare" | "explore" | "audit" | "report" | "follow";

export interface PhaseMeta {
  readonly id: PhaseId;
  readonly number: string;
  readonly name: { readonly fr: string; readonly en: string };
  readonly subtitle: { readonly fr: string; readonly en: string };
  readonly screens: readonly ScreenId[];
}

export const PHASES: readonly PhaseMeta[] = [
  {
    id: "prepare",
    number: "01",
    name: { fr: "Préparer", en: "Prepare" },
    subtitle: { fr: "Dirigeant · activation de la clé", en: "Director · key activation" },
    screens: ["commande", "activation", "entreprise", "auditeur"]
  },
  {
    id: "explore",
    number: "02",
    name: { fr: "Explorer", en: "Explore" },
    subtitle: { fr: "Auditeur · parc et réseau", en: "Auditor · estate and network" },
    screens: ["login", "declaration", "scan", "carte", "securite"]
  },
  {
    id: "audit",
    number: "03",
    name: { fr: "Auditer", en: "Audit" },
    subtitle: { fr: "Postes, puis remédiation réseau", en: "Hosts, then network remediation" },
    screens: ["postes", "poste", "remediation"]
  },
  {
    id: "report",
    number: "04",
    name: { fr: "Restituer", en: "Report" },
    subtitle: { fr: "Clôture et rapport", en: "Closure and report" },
    screens: ["cloture", "rapport"]
  },
  {
    id: "follow",
    number: "05",
    name: { fr: "Suivre", en: "Follow up" },
    subtitle: { fr: "Audits de l'année", en: "Audits over the year" },
    screens: ["suivi", "nouvelAudit"]
  }
];

/** Les 16 écrans métier, dans l'ordre du parcours. */
export const BUSINESS_SCREENS: readonly ScreenId[] = [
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
  "nouvelAudit"
];

/** Écrans shell hors parcours métier. */
export const SHELL_SCREENS: readonly ScreenId[] = ["missions", "expired"];

export interface ScreenMeta {
  readonly id: ScreenId;
  readonly phase: PhaseId;
  readonly title: { readonly fr: string; readonly en: string };
  readonly intro: { readonly fr: string; readonly en: string };
}

export const SCREENS: Readonly<Record<ScreenId, ScreenMeta>> = {
  commande: {
    id: "commande",
    phase: "prepare",
    title: { fr: "Votre commande", en: "Your order" },
    intro: {
      fr: "La commande signée et les informations de l'entreprise ont été importées dans l'espace protégé de la clé.",
      en: "The signed order and company information were imported into the key's protected space."
    }
  },
  activation: {
    id: "activation",
    phase: "prepare",
    title: { fr: "Activer la clé", en: "Activate the key" },
    intro: {
      fr: "Confirmez l'information du personnel, puis l'Envelope ID du contrat. L'activation démarre la licence de 365 jours.",
      en: "Confirm staff information, then the contract Envelope ID. Activation starts the 365-day licence."
    }
  },
  entreprise: {
    id: "entreprise",
    phase: "prepare",
    title: { fr: "Votre entreprise", en: "Your company" },
    intro: {
      fr: "Ces informations proviennent de votre commande. Elles sont définitives et affichées en lecture seule.",
      en: "This information comes from your order. It is final and shown read-only."
    }
  },
  auditeur: {
    id: "auditeur",
    phase: "prepare",
    title: { fr: "Désigner l'auditeur", en: "Designate the auditor" },
    intro: {
      fr: "Choisissez qui mènera l'audit. Les codes sont créés dans la fenêtre sécurisée, jamais dans la page.",
      en: "Choose who will run the audit. Codes are created in the secure window, never in the page."
    }
  },
  login: {
    id: "login",
    phase: "explore",
    title: { fr: "Connexion de l'auditeur", en: "Auditor sign-in" },
    intro: {
      fr: "L'auditeur saisit son code dans la fenêtre sécurisée. Le code n'apparaît ni dans la page ni dans les journaux.",
      en: "The auditor enters the code in the secure window. The code never appears in the page or logs."
    }
  },
  declaration: {
    id: "declaration",
    phase: "explore",
    title: { fr: "Déclarer le parc", en: "Declare the estate" },
    intro: {
      fr: "Indiquez ce que vous savez du parc. Le scan comparera ces déclarations à ce qui est réellement présent.",
      en: "Describe what you know about the estate. The scan will compare it with what is actually present."
    }
  },
  scan: {
    id: "scan",
    phase: "explore",
    title: { fr: "Scan réseau", en: "Network scan" },
    intro: {
      fr: "Le scan est passif puis borné. Aucune modification n'est faite et aucune correction n'est demandée ici.",
      en: "The scan is passive then bounded. Nothing is modified and no remediation is requested here."
    }
  },
  carte: {
    id: "carte",
    phase: "explore",
    title: { fr: "Votre parc", en: "Your estate" },
    intro: {
      fr: "Le parc découvert est comparé à vos déclarations. Une observation ne crée aucune inclusion automatique.",
      en: "The discovered estate is compared with your declarations. An observation never creates automatic inclusion."
    }
  },
  securite: {
    id: "securite",
    phase: "explore",
    title: { fr: "Scan de sécurité", en: "Security scan" },
    intro: {
      fr: "Les contrôles réseau sont en lecture seule. Le plan de contrôles est distinct du plan de découverte.",
      en: "Network checks are read-only. The control plan is separate from the discovery plan."
    }
  },
  postes: {
    id: "postes",
    phase: "audit",
    title: { fr: "Audit des postes", en: "Host audit" },
    intro: {
      fr: "Chaque poste est audité localement, l'un après l'autre. La clé ne réalise aucun audit distant.",
      en: "Each host is audited locally, one after another. The key performs no remote audit."
    }
  },
  poste: {
    id: "poste",
    phase: "audit",
    title: { fr: "Bilan du poste", en: "Host review" },
    intro: {
      fr: "Les huit modules et les décisions du poste actif. La baseline initiale n'est jamais écrasée.",
      en: "The eight modules and decisions for the active host. The initial baseline is never overwritten."
    }
  },
  remediation: {
    id: "remediation",
    phase: "audit",
    title: { fr: "Remédiation", en: "Remediation" },
    intro: {
      fr: "Seules les actions EC qualifiées sont exécutables, en quatre étapes : proposer, approuver, exécuter, vérifier.",
      en: "Only qualified EC actions can run, in four steps: propose, approve, execute, verify."
    }
  },
  cloture: {
    id: "cloture",
    phase: "report",
    title: { fr: "Clôturer l'audit", en: "Close the audit" },
    intro: {
      fr: "La clôture fixe la date du prochain audit, au plus tard à trois mois, et prépare les livrables.",
      en: "Closure sets the next audit date, at most three months out, and prepares deliverables."
    }
  },
  rapport: {
    id: "rapport",
    phase: "report",
    title: { fr: "Rapport", en: "Report" },
    intro: {
      fr: "Le rapport contient neuf sections publiques et une annexe interne. Aucun PDF clair n'est produit.",
      en: "The report contains nine public sections and an internal annex. No clear PDF is produced."
    }
  },
  suivi: {
    id: "suivi",
    phase: "follow",
    title: { fr: "Suivi des audits", en: "Audit follow-up" },
    intro: {
      fr: "Licence, audits réalisés et prochaine échéance. Un audit en retard est signalé sans prolonger la licence.",
      en: "Licence, completed audits and next due date. A late audit is flagged without extending the licence."
    }
  },
  nouvelAudit: {
    id: "nouvelAudit",
    phase: "follow",
    title: { fr: "Nouvel audit", en: "New audit" },
    intro: {
      fr: "Un nouvel audit exige l'audit précédent clôturé, une licence active et la séquence suivante.",
      en: "A new audit requires the previous audit closed, an active licence and the next sequence."
    }
  },
  missions: {
    id: "missions",
    phase: "prepare",
    title: { fr: "Vos missions", en: "Your missions" },
    intro: {
      fr: "Choisissez une mission. Le registre affiche un statut non autoritaire ; la licence fait foi.",
      en: "Choose a mission. The registry shows a non-authoritative status; the licence is authoritative."
    }
  },
  expired: {
    id: "expired",
    phase: "follow",
    title: { fr: "Licence indisponible", en: "Licence unavailable" },
    intro: {
      fr: "La licence ne permet plus de nouvel audit. Le téléchargement de l'audit complet reste possible avec le code dirigeant.",
      en: "The licence no longer allows a new audit. The full audit can still be downloaded with the Director code."
    }
  }
};

/** Vérifie que les 16 écrans métier sont couverts exactement une fois par les phases. */
export function screenRegistryComplete(): boolean {
  const fromPhases = PHASES.flatMap((phase) => phase.screens);
  if (fromPhases.length !== BUSINESS_SCREENS.length) return false;
  if (new Set(fromPhases).size !== fromPhases.length) return false;
  return BUSINESS_SCREENS.every((screen) => fromPhases.includes(screen));
}

export interface ShellLicense {
  readonly state: LicenseState;
  readonly label: string;
  readonly detail?: string;
}

export interface ScreenGate {
  readonly screen: ScreenId;
  readonly allowed: boolean;
  readonly reasonCode?: string;
  readonly reasonText?: string;
}

export interface JournalEntry {
  readonly time: string;
  readonly who: string;
  readonly text: Child;
  readonly tone?: "ok" | "warn" | "bad";
}

export interface ShellOptions {
  readonly screen: ScreenId;
  readonly language: "fr" | "en";
  readonly theme: "light" | "dark";
  readonly missionName?: string;
  readonly license?: ShellLicense;
  readonly gates?: readonly ScreenGate[];
  readonly alfred?: Child;
  readonly alfredLevel?: "PAS_A_PAS" | "COMPRENDRE" | "DETAILS";
  readonly journal?: readonly JournalEntry[];
  readonly actions?: Child;
  readonly hint?: Child;
  readonly children: Child;
  readonly onLanguageChange?: (language: "fr" | "en") => void;
  readonly onThemeChange?: (theme: "light" | "dark") => void;
  readonly onAlfredLevel?: (level: "PAS_A_PAS" | "COMPRENDRE" | "DETAILS") => void;
  readonly allowRailNavigation?: boolean;
  readonly onNavigate?: (screen: ScreenId) => void;
}

const LICENSE_TONE: Readonly<Record<LicenseState, ChipTone>> = {
  ACTIVE: "ok",
  GRACE: "warn",
  EXPIRED: "risk",
  TIME_UNAVAILABLE: "risk",
  ABSENT: "muted"
};

const ALFRED_LEVELS: readonly { value: "PAS_A_PAS" | "COMPRENDRE" | "DETAILS"; fr: string; en: string }[] = [
  { value: "PAS_A_PAS", fr: "Pas à pas", en: "Step by step" },
  { value: "COMPRENDRE", fr: "Comprendre", en: "Understand" },
  { value: "DETAILS", fr: "Détails", en: "Details" }
];

function phaseIndex(phase: PhaseId): number {
  return PHASES.findIndex((item) => item.id === phase);
}

function gateFor(gates: readonly ScreenGate[] | undefined, screen: ScreenId): ScreenGate | undefined {
  return gates?.find((gate) => gate.screen === screen);
}

export function shell(options: ShellOptions): HTMLElement {
  const { language, screen } = options;
  const meta = SCREENS[screen];
  const currentPhaseIndex = Math.max(0, phaseIndex(meta.phase));
  const currentPhase = PHASES[currentPhaseIndex];
  const gate = gateFor(options.gates, screen);
  const railEnabled = options.allowRailNavigation === true;
  const text = (fr: string, en: string): string => (language === "fr" ? fr : en);

  const logo = h(
    "div",
    { class: "logo" },
    h("div", { class: "mk", attrs: { "aria-hidden": "true" } }, icon("key", 22, "#fff")),
    h(
      "div",
      {},
      h("div", { class: "logo-name" }, text("Audit Key", "Audit Key")),
      h("div", { class: "muted tiny" }, options.missionName ?? text("Clé V1 · audit interne", "Key V1 · internal audit"))
    )
  );

  const progress = h(
    "div",
    { class: "gprog" },
    h(
      "div",
      { class: "top" },
      h("span", {}, `${currentPhase.number} · ${currentPhase.name[language]}`),
      h("span", {}, text(`Phase ${currentPhaseIndex + 1} / ${PHASES.length}`, `Phase ${currentPhaseIndex + 1} / ${PHASES.length}`))
    ),
    h(
      "div",
      { class: "segs", attrs: { "aria-hidden": "true" } },
      PHASES.map((_phase, index) =>
        h("i", {}, index <= currentPhaseIndex ? h("b", { style: index < currentPhaseIndex ? "width:100%" : "width:60%" }) : null)
      )
    )
  );

  const licenseChip = options.license
    ? chip(options.license.label, LICENSE_TONE[options.license.state], true)
    : chip(text("Licence inconnue", "Licence unknown"), "muted");

  const languageSwitch = segmented(
    [
      { value: "fr", label: "FR", selected: language === "fr" },
      { value: "en", label: "EN", selected: language === "en" }
    ],
    (value) => options.onLanguageChange?.(value as "fr" | "en"),
    text("Langue", "Language")
  );

  const dark = options.theme === "dark";
  const themeSwitch = h(
    "button",
    {
      class: "theme",
      attrs: {
        type: "button",
        role: "switch",
        "aria-checked": dark ? "true" : "false",
        "aria-label": text("Mode sombre", "Dark mode")
      },
      on: { click: () => options.onThemeChange?.(dark ? "light" : "dark") }
    },
    text(dark ? "Sombre" : "Clair", dark ? "Dark" : "Light"),
    h("span", { class: dark ? "sw on" : "sw", attrs: { "aria-hidden": "true" } })
  );

  const rail = h(
    "nav",
    { class: "side glass", attrs: { "aria-label": text("Phases du parcours", "Audit phases") } },
    h(
      "div",
      { class: "steps" },
      PHASES.map((phase, index) => {
        const active = phase.id === currentPhase.id;
        const done = index < currentPhaseIndex;
        const phaseTarget = phase.screens.find(
          (item) => gateFor(options.gates, item)?.allowed !== false
        );
        const phaseDisabled = !railEnabled || !phaseTarget;
        return h(
          "div",
          {},
          h(
            "button",
            {
              class: `stp${active ? " active" : ""}${done ? " done" : ""}`,
              disabled: phaseDisabled,
              attrs: {
                type: "button",
                "aria-current": active ? "step" : undefined,
                title: railEnabled
                  ? phaseTarget
                    ? undefined
                    : text("Aucun écran disponible", "No available screen")
                  : text("Navigation guidée", "Guided navigation")
              },
              on: {
                click: () => {
                  if (phaseTarget) {
                    options.onNavigate?.(phaseTarget);
                  }
                }
              }
            },
            h("span", { class: "n" }, phase.number),
            h("span", {}, h("b", {}, phase.name[language]), h("small", {}, phase.subtitle[language]))
          ),
          active
            ? h(
                "div",
                { class: "subs" },
                phase.screens.map((item) => {
                  const itemGate = gateFor(options.gates, item);
                  const disabled = !railEnabled || itemGate?.allowed === false;
                  return h(
                    "button",
                    {
                      class: `sub${item === screen ? " on" : ""}`,
                      disabled,
                      attrs: {
                        type: "button",
                        "aria-current": item === screen ? "step" : undefined,
                        title: itemGate?.allowed === false ? itemGate.reasonText ?? itemGate.reasonCode : undefined
                      },
                      on: { click: () => options.onNavigate?.(item) }
                    },
                    SCREENS[item].title[language],
                    itemGate?.allowed === false
                      ? h("small", {}, itemGate.reasonText ?? itemGate.reasonCode ?? text("Indisponible", "Unavailable"))
                      : null
                  );
                })
              )
            : null
        );
      })
    ),
    h(
      "div",
      { class: "box" },
      h("div", { class: "lbl" }, text("Licence", "Licence")),
      h("div", { class: "lic" }, h("span", { class: "dot ok" }), licenseChip),
      options.license?.detail ? h("div", { class: "muted tiny" }, options.license.detail) : null
    ),
    (options.gates ?? []).some((item) => !item.allowed)
      ? h(
          "div",
          { class: "box" },
          h("div", { class: "lbl" }, text("Accès restreints", "Restricted")),
          (options.gates ?? [])
            .filter((item) => !item.allowed)
            .map((item) =>
              h(
                "div",
                { class: "muted tiny" },
                `${SCREENS[item.screen].title[language]} — ${item.reasonText ?? item.reasonCode ?? text("Indisponible", "Unavailable")}`
              )
            )
        )
      : null
  );

  const alfredLevel = options.alfredLevel ?? "COMPRENDRE";
  const alfredPanel = h(
    "aside",
    { class: "alfred glass", attrs: { "aria-label": "Alfred" } },
    h(
      "div",
      { class: "row" },
      h("div", { class: "ic" }, icon("info", 22)),
      h(
        "div",
        {},
        h("div", { class: "t" }, "Alfred"),
        h("div", { class: "muted tiny" }, text("Explications locales, sans pouvoir d'action", "Local explanations, no authority to act"))
      )
    ),
    segmented(
      ALFRED_LEVELS.map((level) => ({
        value: level.value,
        label: level[language],
        selected: level.value === alfredLevel
      })),
      (value) => options.onAlfredLevel?.(value as "PAS_A_PAS" | "COMPRENDRE" | "DETAILS"),
      text("Niveau d'explication", "Explanation level")
    ),
    h("div", { class: "box" }, options.alfred ?? h("p", { class: "muted" }, text("Aucune explication disponible.", "No explanation available."))),
    h(
      "div",
      { class: "muted tiny" },
      text(
        "Alfred explique le cadre et les limites. Il ne décide jamais et n'accède ni au shell, ni au réseau, ni aux secrets.",
        "Alfred explains the framework and limits. It never decides and has no access to the shell, network or secrets."
      )
    )
  );

  const journal = h(
    "details",
    { class: "journal glass" },
    h(
      "summary",
      {},
      icon("report", 18),
      text("Journal de session", "Session log"),
      h("span", { class: "chip c-muted" }, String(options.journal?.length ?? 0))
    ),
    h(
      "div",
      {
        class: "log",
        attrs: { role: "log", "aria-live": "polite", "aria-relevant": "additions" }
      },
      (options.journal ?? []).map((entry) =>
        h(
          "div",
          {},
          h("time", {}, entry.time),
          h("span", { class: "who" }, entry.who),
          h("span", { class: entry.tone ?? "" }, entry.text)
        )
      )
    )
  );

  const stage = h(
    "section",
    { class: "stage glass", attrs: { "data-screen": screen, "data-phase": meta.phase } },
    h(
      "header",
      { class: "stage-head" },
      h(
        "div",
        {},
        h("div", { class: "eyebrow" }, `${currentPhase.number} · ${currentPhase.name[language]}`),
        h("h1", { attrs: { id: "screenTitle", tabindex: "-1" } }, meta.title[language]),
        h("p", { class: "lead" }, meta.intro[language])
      ),
      h("div", { class: "row" }, options.license ? licenseChip : null)
    ),
    h("div", { class: "stage-body" }, options.children),
    h(
      "footer",
      { class: "stage-foot" },
      options.hint ? h("div", { class: "hint" }, options.hint) : h("div", { class: "hint" }),
      options.actions ?? null
    )
  );

  return h(
    "div",
    {
      class: "aak-v2465",
      attrs: {
        "data-theme": options.theme,
        "data-language": language,
        lang: language
      }
    },
    h(
      "div",
      { class: "layout" },
      h(
        "a",
        { class: "skip-link", attrs: { href: "#screenTitle" } },
        text("Aller au contenu", "Skip to content")
      ),
      h(
        "header",
        { class: "topbar glass" },
        logo,
        progress,
        h("div", { class: "row" }, licenseChip, languageSwitch, themeSwitch)
      ),
      rail,
      h(
        "main",
        { class: "center" },
        stage,
        h(
          "div",
          { class: "row spread" },
          h("span", { class: "muted tiny" }, text("Traitement local · Clé A / Clé B · aucun appel Internet", "Local processing · Key A / Key B · no Internet call")),
          gate?.allowed === false ? chip(gate.reasonText ?? gate.reasonCode ?? text("Indisponible", "Unavailable"), "warn") : null
        ),
        journal
      ),
      alfredPanel
    )
  );
}
