const invoke = window.__TAURI__?.core?.invoke;
const getCurrentWindow = window.__TAURI__?.window?.getCurrentWindow;

const byId = (id) => document.getElementById(id);

let password = "";
let publicKey = "";

function showSection(id) {
  for (const section of ["welcome", "protect", "done"]) {
    byId(section).hidden = section !== id;
  }
}

function showError(message) {
  byId("error").textContent = message;
}

function setStatus(message) {
  byId("status").textContent = message;
}

async function copyText(text, button) {
  if (!text) {
    return;
  }
  try {
    await navigator.clipboard.writeText(text);
    const original = button.textContent;
    button.textContent = "Copié";
    window.setTimeout(() => {
      button.textContent = original;
    }, 1200);
  } catch {
    setStatus("Copie impossible : sélectionnez le texte et copiez-le manuellement.");
  }
}

async function generate() {
  if (!invoke) {
    showError("Interface locale indisponible.");
    return;
  }
  const orderId = byId("orderId").value.trim();
  if (!orderId) {
    showError("Saisissez l'identifiant de commande.");
    return;
  }

  showError("");
  byId("generateBtn").disabled = true;
  setStatus("Génération de la clé et du kit de récupération…");

  try {
    const result = await invoke("generate_bundle", { orderId });
    password = result.password;
    publicKey = result.publicKey;
    byId("password").textContent = password;
    byId("publicKey").textContent = publicKey;
    byId("path").textContent = result.recoveryPath;
    byId("saved").checked = false;
    byId("continueBtn").disabled = true;
    showSection("protect");
    setStatus("Kit généré. Sauvegardez-le avant de continuer.");
  } catch (error) {
    showError(String(error));
    setStatus("");
  } finally {
    byId("generateBtn").disabled = false;
  }
}

function wire() {
  byId("generateBtn").addEventListener("click", generate);
  byId("copyPassword").addEventListener("click", () =>
    copyText(password, byId("copyPassword"))
  );
  byId("copyPublicKey").addEventListener("click", () =>
    copyText(publicKey, byId("copyPublicKey"))
  );
  byId("openFolder").addEventListener("click", async () => {
    try {
      await invoke("open_last_folder");
    } catch (error) {
      setStatus(String(error));
    }
  });
  byId("saved").addEventListener("change", () => {
    byId("continueBtn").disabled = !byId("saved").checked;
  });
  byId("continueBtn").addEventListener("click", () => {
    showSection("done");
    setStatus("Conservez recovery.json hors de la Clé A.");
  });
  byId("closeBtn").addEventListener("click", () => {
    password = "";
    publicKey = "";
    if (getCurrentWindow) {
      getCurrentWindow().close();
    } else {
      window.close();
    }
  });
  byId("orderId").addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      generate();
    }
  });
}

document.addEventListener("DOMContentLoaded", wire);
