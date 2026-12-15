import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { InternalReportDto } from "./types";
import { formatError } from "./errors";

const title = document.getElementById("title") as HTMLHeadingElement;
const body = document.getElementById("body") as HTMLPreElement;
const status = document.getElementById("status") as HTMLParagraphElement;
const close = document.getElementById("close") as HTMLButtonElement;

async function loadReport(): Promise<void> {
  try {
    const report = await invoke<InternalReportDto>("read_internal_report");
    title.textContent = `Rapport interne — ${report.reportDigest.slice(0, 12)}…`;
    body.textContent = report.markdown || report.json;
    status.textContent = `Entrées : ${report.entries.join(", ")}.`;
  } catch (error) {
    title.textContent = "Rapport interne indisponible";
    body.replaceChildren();
    status.textContent = formatError(error);
  }
}

close.addEventListener("click", () => {
  void getCurrentWindow().close();
});

void loadReport();
