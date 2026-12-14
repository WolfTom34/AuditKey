/** Helpers partagés des écrans `postes`, `poste` et `remediation`. */

import type { ScreenContext } from "./context";

export const MODULES = [
  "Système et mises à jour",
  "Protections de la machine",
  "Chiffrement et démarrage",
  "Comptes et accès",
  "Exposition locale",
  "Médias et fuites",
  "Logiciels",
  "Sauvegarde"
] as const;

export const HOST_READY = new Set(["BASELINE_CLOSED", "MODULES_OPEN", "CLOSED"]);

export function countBits(mask: number): number {
  let value = mask;
  let count = 0;
  while (value > 0) {
    count += value & 1;
    value >>= 1;
  }
  return count;
}

export function selectedHost(ctx: ScreenContext) {
  return (
    ctx.projection.hostSessions.find((host) => host.slot === ctx.selectedHostSlot) ??
    ctx.projection.hostSessions.find((host) => host.state === "BASELINE_OPEN") ??
    ctx.projection.hostSessions[0]
  );
}

export function riskLabel(value: number | null): string {
  switch (value) {
    case 0:
      return "Réversible";
    case 1:
      return "Maintenance";
    case 2:
      return "Irréversible";
    default:
      return "—";
  }
}
