import type { CapabilityManifestDto, UiProjectionDto } from "./types";
import { escapeHtml } from "./dom";

/**
 * Product decision D11: the host completeness profile (`O05`) remains unresolved.
 * `Complet` cannot be asserted until this flag is changed by an explicit policy.
 */
export const COMPLETENESS_POLICY_RESOLVED = false;

export const PHASES = [
  { phase: "PREPARE", number: "01", title: "Préparer", text: "Commande, entreprise, auditeur et activation." },
  { phase: "EXPLORE", number: "02", title: "Explorer", text: "Parc déclaré, scan et carte." },
  { phase: "AUDIT", number: "03", title: "Auditer", text: "Bilan des postes, module par module." },
  { phase: "RESTITUTE", number: "04", title: "Restituer", text: "Rapport, PDF et décisions." },
  { phase: "FOLLOW", number: "05", title: "Suivre", text: "Suivi et nouvel audit (P2)." }
] as const;

export const NODE_DETAILS: Record<string, { name: string; text: string; origin: string; trust: string; action: string }> = {
  scope: {
    name: "Périmètre déclaré",
    text: "Le périmètre est déclaré en D03 avant toute observation locale.",
    origin: "Origine · déclarative",
    trust: "Confiance · à établir",
    action: "Action · compléter D03"
  },
  network: {
    name: "Réseau observé",
    text: "Le réseau n’est observé qu’après approbation du plan et validation des 13 gardes.",
    origin: "Origine · locale simulée en TEST",
    trust: "Confiance · technique",
    action: "Action · approuver puis lancer"
  },
  host: {
    name: "Poste local",
    text: "H01–H26 sont réels quand la source locale est disponible ; les contrôles bloqués restent explicites.",
    origin: "Origine · réelle + simulée",
    trust: "Confiance · mixte",
    action: "Action · clôturer la baseline"
  },
  report: {
    name: "Couverture & rapport",
    text: "Le seuil global est 10 × numérateur ≥ 7 × dénominateur sur les couples applicables.",
    origin: "Origine · preuves persistées",
    trust: "Confiance · calculée",
    action: "Action · préparer puis valider"
  },
  closure: {
    name: "Livrables & clôture",
    text: "Publication vérifiée, secret 60 s, Backup B vérifiée ou simulée explicitement, puis clôture V1 en lecture seule.",
    origin: "Origine · Clé A / Clé B",
    trust: "Confiance · relecture",
    action: "Action · finaliser"
  }
};

export function originLabel(projection: UiProjectionDto): { label: string; simulated: boolean } {
  if (projection.realEvidence && projection.simulatedEvidence) {
    return { label: "REAL + SIMULATED (TEST)", simulated: true };
  }
  if (projection.simulatedEvidence) {
    return { label: "SIMULATED (TEST)", simulated: true };
  }
  if (projection.realEvidence) {
    return { label: "REAL", simulated: false };
  }
  return projection.simulated
    ? { label: "SIMULATED (TEST)", simulated: true }
    : { label: "REAL", simulated: false };
}

export function phaseIndex(projection: UiProjectionDto): number {
  switch (projection.phase) {
    case "ACTIVATION":
    case "PRESENTATION":
    case "DECLARATIONS":
      return 0;
    case "NETWORK":
      return 1;
    case "HOSTS":
      return 2;
    case "REPORT":
    case "CLOSED":
      return 3;
    default:
      return 0;
  }
}

export function defaultNode(projection: UiProjectionDto): string {
  switch (projection.phase) {
    case "NETWORK":
      return "network";
    case "HOSTS":
      return "host";
    case "REPORT":
      return "report";
    case "CLOSED":
      return "closure";
    default:
      return "scope";
  }
}

export function alfredContent(projection: UiProjectionDto): string {
  switch (projection.phase) {
    case "ACTIVATION":
      return "E3-ACT";
    case "PRESENTATION":
      return projection.stage4Section;
    case "DECLARATIONS": {
      const order = [
        projection.stage5D01Done ? "D01" : "",
        projection.stage5D02Done ? "D02" : "",
        projection.stage5D03Done ? "D03" : "",
        projection.stage5D04Done ? "D04" : "",
        projection.stage5D05Done ? "D05" : "",
        projection.stage5D06Issued ? "D06" : "",
        projection.stage5D07Done ? "D07" : ""
      ].filter(Boolean);
      return order[order.length - 1] ?? "D01";
    }
    case "NETWORK":
      return "N01";
    case "HOSTS":
      return "HST01";
    case "REPORT":
      return "E8-RPT";
    case "CLOSED":
      return "E8-CLS";
    default:
      return "E3-ACT";
  }
}

export function decisionText(projection: UiProjectionDto): string {
  if (projection.sessionLocked) {
    return "Déverrouillage par le code dirigeant uniquement.";
  }
  switch (projection.phase) {
    case "ACTIVATION":
      return "Confirmer l’Envelope ID pour activer la mission.";
    case "PRESENTATION":
      return "Parcourir les sections et confirmer le mode d’accompagnement.";
    case "DECLARATIONS":
      return "Compléter D01 → D07 dans l’ordre, avec les codes dans SECRET_UI.";
    case "NETWORK":
      return "Approuver le plan réseau puis lancer les opérations bornées.";
    case "HOSTS":
      return "Lancer la baseline locale en lecture seule.";
    case "REPORT":
      return "Préparer, valider, publier, remettre le secret, sauvegarder B et clôturer.";
    case "CLOSED":
      return "Mission close en lecture seule V1.";
    default:
      return "—";
  }
}

export function capabilityTable(manifest: CapabilityManifestDto): string {
  const rows = manifest.entries
    .map((entry) => {
      const mac = capClass(entry.macos);
      const win = capClass(entry.windows);
      const macos = escapeHtml(entry.macos);
      const windows = escapeHtml(entry.windows);
      const macosReason =
        entry.macosReason !== null ? ` (${escapeHtml(String(entry.macosReason))})` : "";
      const windowsReason =
        entry.windowsReason !== null ? ` (${escapeHtml(String(entry.windowsReason))})` : "";
      return `<tr><td>${escapeHtml(entry.control)}</td><td class="${mac}">${macos}${macosReason}</td><td class="${win}">${windows}${windowsReason}</td></tr>`;
    })
    .join("");
  return `<p>${manifest.simulated ? "Manifeste en mode TEST." : "Manifeste en mode PRODUCTION."}</p>
    <table class="cap-table"><thead><tr><th>Contrôle</th><th>macOS</th><th>Windows</th></tr></thead><tbody>${rows}</tbody></table>`;
}

export function capClass(value: string): string {
  if (value === "AVAILABLE_VERIFIED") {
    return "cap-ok";
  }
  if (
    value === "SPECIFIED_NOT_DELIVERED" ||
    value === "UNAVAILABLE" ||
    value === "SIMULATED_TEST_ONLY" ||
    value === "DECLARED"
  ) {
    return "cap-warn";
  }
  return "cap-off";
}
