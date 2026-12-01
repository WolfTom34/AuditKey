/**
 * Progressive disclosure for the cockpit.
 *
 * Levels 1–2 (default) replace internal codes with reader-facing labels. The
 * "Détails" toggle re-renders without this transform, so every code remains
 * available while the underlying state, evidence and events are unchanged.
 */

import { getLanguage } from "./i18n";

type CodeLabels = Record<string, { fr: string; en: string }>;

const codes: CodeLabels = {
  D01: { fr: "Risque perçu", en: "Perceived risk" },
  D02: { fr: "Auditeur désigné", en: "Designated auditor" },
  D03: { fr: "Périmètre", en: "Scope" },
  D04: { fr: "Code dirigeant", en: "Director code" },
  D05: { fr: "Information du personnel", en: "Staff information" },
  D06a: { fr: "Code auditeur", en: "Auditor code" },
  D06b: { fr: "Remise du code", en: "Code handover" },
  D06: { fr: "Code auditeur", en: "Auditor code" },
  D07: { fr: "Entrée auditeur", en: "Auditor entry" },
  H: { fr: "Contrôle", en: "Control" },
  R: { fr: "Contrôle réseau", en: "Network control" },
  REM: { fr: "Correction", en: "Fix" },
  NET: { fr: "Étape réseau", en: "Network step" },
  M: { fr: "Module", en: "Module" },
  S: { fr: "Section", en: "Section" },
  "T1.1": { fr: "Paquet de preuves", en: "Evidence package" },
  SECRET_UI: { fr: "Fenêtre sécurisée", en: "Secure window" },
  PUBLISHED_VERIFIED: { fr: "Publication vérifiée", en: "Verified publication" },
  BASELINE_CLOSED: { fr: "Collecte initiale clôturée", en: "Initial collection closed" },
  BASELINE_ALREADY_STARTED: { fr: "Collecte déjà démarrée", en: "Collection already started" },
  UNKNOWN: { fr: "Incertitude", en: "Uncertainty" },
  SIMULATED: { fr: "Simulé", en: "Simulated" },
  NOT_PERFORMED: { fr: "Non exécuté", en: "Not performed" },
  DÉCLARATIF_SANS_VERDICT: { fr: "Déclaratif sans verdict", en: "Declarative, no verdict" }
};

/** Sentences whose grammar needs a dedicated rewrite rather than token replacement. */
const sentences: Array<{ fr: RegExp; en: RegExp; frTo: string; enTo: string }> = [
  {
    fr: /^D01 enregistré avant toute restitution technique\.$/,
    en: /^D01 recorded before any technical restitution\.$/,
    frTo: "Risque perçu enregistré avant toute restitution technique.",
    enTo: "Perceived risk recorded before any technical restitution."
  },
  {
    fr: /^D03 en attente$/,
    en: /^D03 pending$/,
    frTo: "Périmètre en attente",
    enTo: "Scope pending"
  },
  {
    fr: /^D03 confirmé$/,
    en: /^D03 confirmed$/,
    frTo: "Périmètre confirmé",
    enTo: "Scope confirmed"
  },
  {
    fr: /^Action · compléter D03$/,
    en: /^Action · complete D03$/,
    frTo: "Action · compléter le périmètre",
    enTo: "Action · complete the scope"
  },
  {
    fr: /^Le périmètre est déclaré en D03 avant toute observation locale\.$/,
    en: /^Scope is declared in D03 before any local observation\.$/,
    frTo: "Le périmètre est déclaré avant toute observation locale.",
    enTo: "The scope is declared before any local observation."
  },
  {
    fr: /^H01–H26 sont réels quand la source locale est disponible ; les contrôles bloqués restent explicites\.$/,
    en: /^H01–H26 are real when the local source is available; blocked controls remain explicit\.$/,
    frTo: "Les contrôles locaux sont réels quand la source locale est disponible ; les contrôles bloqués restent explicites.",
    enTo: "Local controls are real when the local source is available; blocked controls remain explicit."
  },
  {
    fr: /^Compléter D01 → D07 dans l’ordre, avec les codes dans SECRET_UI\.$/,
    en: /^Complete D01 → D07 in order, with codes in SECRET_UI\.$/,
    frTo: "Compléter les déclarations dans l’ordre, avec les codes dans la fenêtre sécurisée.",
    enTo: "Complete the declarations in order, with codes in the secure window."
  },
  {
    fr: /^Deux plans distincts sont requis : découverte NET02–NET08 puis contrôles R01–R24\.$/,
    en: /^Two distinct plans are required: NET02–NET08 discovery, then R01–R24 controls\.$/,
    frTo: "Deux plans distincts sont requis : la découverte, puis les contrôles réseau.",
    enTo: "Two distinct plans are required: discovery, then network controls."
  },
  {
    fr: /^Aucun scan n’a encore démarré \(network_lock = NOT_PERFORMED\)\.$/,
    en: /^No scan has started yet \(network_lock = NOT_PERFORMED\)\.$/,
    frTo: "Aucun scan n’a encore démarré (verrou réseau : non exécuté).",
    enTo: "No scan has started yet (network lock: not performed)."
  },
  {
    fr: /^Déclaration H26 attendue avant la clôture de baseline en PRODUCTION\.$/,
    en: /^H26 declaration required before baseline closure in PRODUCTION\.$/,
    frTo: "Test de restauration attendu avant la clôture de la collecte initiale en PRODUCTION.",
    enTo: "Restore test required before closing the initial collection in PRODUCTION."
  },
  {
    fr: /^Déclaration H26 enregistrée\. Lancez la collecte locale en lecture seule\.$/,
    en: /^H26 declaration recorded\. Start the read-only local collection\.$/,
    frTo: "Test de restauration enregistré. Lancez la collecte locale en lecture seule.",
    enTo: "Restore test recorded. Start the read-only local collection."
  },
  {
    fr: /^Un nouvel epoch invalide l’ancien code et exige une nouvelle remise et un nouveau D07\.$/,
    en: /^A new epoch invalidates the old code and requires a new handover and a new D07\.$/,
    frTo: "Un nouvel epoch invalide l’ancien code et exige une nouvelle remise et une nouvelle entrée auditeur.",
    enTo: "A new epoch invalidates the old code and requires a new handover and a new auditor entry."
  }
];

const tokenPatterns: Array<{ pattern: RegExp; code: string }> = [
  { pattern: /\bD06a\b/g, code: "D06a" },
  { pattern: /\bD06b\b/g, code: "D06b" },
  { pattern: /\bD0[1-7]\b/g, code: "D0" },
  { pattern: /\bH(?:0[1-9]|1[0-9]|2[0-6])\b/g, code: "H" },
  { pattern: /\bR(?:0[1-9]|1[0-9]|2[0-4])\b/g, code: "R" },
  { pattern: /\bREM0[1-6]\b/g, code: "REM" },
  { pattern: /\bNET0[0-8]\b/g, code: "NET" },
  { pattern: /\bM0[1-8]\b/g, code: "M" },
  { pattern: /\bS0[1-7]\b/g, code: "S" },
  { pattern: /\bT1\.1\b/g, code: "T1.1" },
  { pattern: /\bSECRET_UI\b/g, code: "SECRET_UI" },
  { pattern: /\bPUBLISHED_VERIFIED\b/g, code: "PUBLISHED_VERIFIED" },
  { pattern: /\bBASELINE_ALREADY_STARTED\b/g, code: "BASELINE_ALREADY_STARTED" },
  { pattern: /\bBASELINE_CLOSED\b/g, code: "BASELINE_CLOSED" },
  { pattern: /\bUNKNOWN\b/g, code: "UNKNOWN" },
  { pattern: /\bSIMULATED\b/g, code: "SIMULATED" },
  { pattern: /\bNOT_PERFORMED\b/g, code: "NOT_PERFORMED" },
  { pattern: /\bDÉCLARATIF_SANS_VERDICT\b/g, code: "DÉCLARATIF_SANS_VERDICT" }
];

function labelFor(match: string): { fr: string; en: string } {
  if (match.startsWith("D0")) {
    const specific = codes[match];
    if (specific) {
      return specific;
    }
    return codes[match.slice(0, 3)] ?? codes.D03!;
  }
  return codes[match] ?? { fr: match, en: match };
}

export function humanizeText(value: string, language: "fr" | "en" = getLanguage()): string {
  let output = value.trim();
  for (const sentence of sentences) {
    if (sentence.fr.test(output)) {
      return language === "fr" ? sentence.frTo : sentence.enTo;
    }
    if (sentence.en.test(output)) {
      return language === "fr" ? sentence.frTo : sentence.enTo;
    }
  }
  for (const { pattern, code } of tokenPatterns) {
    output = output.replace(pattern, (match: string) => {
      const label = labelFor(code === "D0" ? match : code);
      return language === "fr" ? label.fr : label.en;
    });
  }
  return output.replace(/\s{2,}/g, " ").trim();
}

export function applyDisplayMode(root: ParentNode, showDetails: boolean): void {
  if (showDetails) {
    return;
  }
  const language = getLanguage();
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const nodes: Text[] = [];
  while (walker.nextNode()) {
    nodes.push(walker.currentNode as Text);
  }
  for (const node of nodes) {
    const parent = node.parentElement;
    if (
      !parent ||
      ["SCRIPT", "STYLE", "CODE", "PRE"].includes(parent.tagName) ||
      parent.closest("[data-no-details]") !== null
    ) {
      continue;
    }
    const source = node.textContent ?? "";
    const humanized = humanizeText(source, language);
    if (humanized !== source.trim()) {
      const leading = source.match(/^\s*/)?.[0] ?? "";
      const trailing = source.match(/\s*$/)?.[0] ?? "";
      node.textContent = `${leading}${humanized}${trailing}`;
    }
  }
}
