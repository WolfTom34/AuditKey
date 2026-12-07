const invoke = window.__TAURI__?.core?.invoke;
const getCurrentWindow = window.__TAURI__?.window?.getCurrentWindow;

const byId = (id) => document.getElementById(id);

let password = "";
let publicKey = "";
let encryptedIdentityB64 = "";
let currentOrderId = "";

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

function setUploadStatus(message) {
  byId("uploadStatus").textContent = message;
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
    encryptedIdentityB64 = result.encryptedIdentityB64;
    currentOrderId = orderId;
    byId("password").textContent = password;
    byId("publicKey").textContent = publicKey;
    byId("path").textContent = result.recoveryPath;
    byId("saved").checked = false;
    byId("continueBtn").disabled = true;
    byId("uploadToken").value = "";
    setUploadStatus("");
    showSection("protect");
    setStatus("Kit généré. Sauvegardez-le avant de continuer.");
  } catch (error) {
    showError(String(error));
    setStatus("");
  } finally {
    byId("generateBtn").disabled = false;
  }
}

async function upload() {
  if (!invoke) {
    setUploadStatus("Interface locale indisponible.");
    return;
  }
  const token = byId("uploadToken").value.trim();
  if (!token) {
    setUploadStatus("Saisissez le code d'envoi fourni par le site.");
    return;
  }
  if (!currentOrderId || !encryptedIdentityB64) {
    setUploadStatus("Générez d'abord votre protection.");
    return;
  }

  byId("uploadBtn").disabled = true;
  setUploadStatus("Envoi en cours…");
  try {
    const result = await invoke("upload_bundle", {
      orderId: currentOrderId,
      publicKey,
      encryptedIdentityB64,
      token
    });
    setUploadStatus(result.message || "Clé publique envoyée au site.");
  } catch (error) {
    setUploadStatus(String(error));
  } finally {
    byId("uploadBtn").disabled = false;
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
  byId("uploadBtn").addEventListener("click", upload);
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
    encryptedIdentityB64 = "";
    currentOrderId = "";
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
