import { CockpitApp } from "./cockpit-app";
import { initLanguageSelector } from "./i18n";
import { MockBridge } from "./mock-bridge";
import { TauriBridge } from "./tauri-bridge";
import type { CockpitBridge } from "./bridge";
import { V2465App } from "./v2465/app";
import { shouldUseV2465 } from "./v2465/flag";

const isTauri = "__TAURI_INTERNALS__" in window;
const bridge: CockpitBridge = isTauri
  ? new TauriBridge()
  : import.meta.env.DEV
    ? new MockBridge()
    : (() => {
        throw new Error("Cockpit hors Tauri : build de production sans pont IPC.");
      })();

if (shouldUseV2465()) {
  const app = new V2465App(bridge);
  void app.start();
} else {
  const app = new CockpitApp(bridge);
  void app.start();
  const languageSelector = document.getElementById("languageSelect") as HTMLSelectElement | null;
  if (languageSelector) {
    initLanguageSelector(languageSelector, () => app.refreshLanguage());
  }
}
