/**
 * Flag de bascule V25 (ex-V24.6.5) / cockpit historique.
 *
 * La nouvelle interface est le chemin par défaut. `?ui=legacy` ou
 * `localStorage["aak.ui"] = "legacy"` force le cockpit historique. `?ui=v2465` et
 * `?ui=v25` restent acceptés pour compatibilité.
 */

const STORAGE_KEY = "aak.ui";

export function shouldUseV2465(
  search: string = window.location.search,
  storage: Storage = window.localStorage
): boolean {
  const requested = new URLSearchParams(search).get("ui");
  if (requested === "v2465" || requested === "v25") return true;
  if (requested === "legacy") return false;
  return storage.getItem(STORAGE_KEY) !== "legacy";
}

export function setV2465(enabled: boolean, storage: Storage = window.localStorage): void {
  if (enabled) storage.setItem(STORAGE_KEY, "v2465");
  else storage.setItem(STORAGE_KEY, "legacy");
}
