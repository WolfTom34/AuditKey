/**
 * Flag de bascule V24.6.5 / cockpit historique.
 *
 * Par défaut, le cockpit historique reste le chemin de production. Le flag est activé par
 * `?ui=v2465` ou par `localStorage["aak.ui"] = "v2465"`. `?ui=legacy` force le retour, et le
 * bouton « Revenir au cockpit classique » efface le flag.
 */

const STORAGE_KEY = "aak.ui";

export function shouldUseV2465(
  search: string = window.location.search,
  storage: Storage = window.localStorage
): boolean {
  const requested = new URLSearchParams(search).get("ui");
  if (requested === "v2465") return true;
  if (requested === "legacy") return false;
  return storage.getItem(STORAGE_KEY) === "v2465";
}

export function setV2465(enabled: boolean, storage: Storage = window.localStorage): void {
  if (enabled) storage.setItem(STORAGE_KEY, "v2465");
  else storage.removeItem(STORAGE_KEY);
}
