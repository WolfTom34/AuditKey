export function isSafeEcToken(value: string): boolean {
  return (
    value.length > 0 &&
    value.length <= 128 &&
    value.trim() === value &&
    /^[A-Za-z0-9 ._-]+$/.test(value)
  );
}

export function isSafePackageRef(value: string): boolean {
  return (
    value.length > 0 &&
    value.length <= 128 &&
    value.trim() === value &&
    !value.includes("..") &&
    !value.startsWith("/") &&
    !value.startsWith(".") &&
    /^[A-Za-z0-9._/-]+$/.test(value)
  );
}

export function ecProposalForm(): string {
  return `
    <div class="field-row">
      <div class="field"><label for="ecRemediation">Remédiation EC</label>
        <select id="ecRemediation">
          <option value="1">REM01 — pare-feu local</option>
          <option value="2">REM02 — Defender temps réel</option>
          <option value="4">REM04 — compte invité</option>
          <option value="6">REM06 — règle entrante</option>
          <option value="7">REM07 — correctifs signés</option>
          <option value="11">REM11 — admin local nommé</option>
          <option value="12">REM12 — partage SMB nommé</option>
          <option value="14">REM14 — service exposé</option>
          <option value="16">REM16 — protocole de découverte</option>
          <option value="17">REM17 — UPnP hôte</option>
          <option value="19">REM19 — politique USB</option>
          <option value="22">REM22 — antivirus/EDR signé</option>
        </select></div>
    </div>
    <div class="field-row" data-ec-param="1">
      <div class="field"><label for="ecProfile">Profil (REM01)</label>
        <select id="ecProfile"><option value="PRIVATE">PRIVATE</option><option value="DOMAIN">DOMAIN</option><option value="PUBLIC">PUBLIC</option></select></div>
    </div>
    <div class="field-row" data-ec-param="4">
      <div class="field"><label for="ecSid">SID (REM04)</label><input id="ecSid" maxlength="128" placeholder="S-1-5-21-…" spellcheck="false"></div>
    </div>
    <div class="field-row" data-ec-param="6">
      <div class="field"><label for="ecRule">Nom de règle (REM06)</label><input id="ecRule" maxlength="128" placeholder="Nom exact de la règle entrante" spellcheck="false"></div>
    </div>
    <div class="field-row" data-ec-param="7,22">
      <div class="field"><label for="ecPackageRef">Référence paquet (REM07/REM22)</label><input id="ecPackageRef" maxlength="128" placeholder="Référence du catalogue" spellcheck="false"></div>
    </div>
    <div class="field-row" data-ec-param="11">
      <div class="field"><label for="ecAccount">Compte admin local (REM11)</label><input id="ecAccount" maxlength="128" placeholder="Nom exact du compte" spellcheck="false"></div>
    </div>
    <div class="field-row" data-ec-param="12">
      <div class="field"><label for="ecShare">Partage SMB (REM12)</label><input id="ecShare" maxlength="128" placeholder="Nom exact du partage" spellcheck="false"></div>
    </div>
    <div class="field-row" data-ec-param="14">
      <div class="field"><label for="ecService">Service (REM14)</label>
        <select id="ecService">
          <option value="1">SMBv1</option>
          <option value="2">Telnet</option>
          <option value="3">FTP</option>
          <option value="5">SNMP</option>
          <option value="6">RTSP</option>
          <option value="7">Imprimante</option>
        </select></div>
    </div>
    <div class="field-row" data-ec-param="16">
      <div class="field"><label for="ecProtocol">Protocole (REM16)</label>
        <select id="ecProtocol">
          <option value="1">LLMNR</option>
          <option value="2">NBT-NS</option>
          <option value="3">mDNS</option>
          <option value="4">Signature SMB obligatoire</option>
        </select></div>
    </div>
    <div class="field-row" data-ec-param="19">
      <div class="field"><label for="ecPolicy">Politique USB (REM19)</label>
        <select id="ecPolicy">
          <option value="1">BLOCK</option>
          <option value="2">READ_ONLY</option>
        </select></div>
    </div>
    <p class="hint">Le pré-état est relu avant la proposition. L’approbation reste à usage unique et l’exécution exige une vérification indépendante. La cible doit être exacte : un partage, un compte, un service ou un protocole à la fois. VNC et les extensions navigateur restent non livrés.</p>
    <div class="form-actions"><button id="ecProposeBtn" type="button">Proposer l’EC</button></div>
  `;
}

export function h26DeclarationForm(): string {
  return `
    <div class="field-row">
      <div class="field"><label for="h26BackupRef">Référence de sauvegarde</label><input id="h26BackupRef" maxlength="256" placeholder="Sauvegarde TEST / destination" spellcheck="false"></div>
      <div class="field"><label for="h26TestDate">Date du test</label><input id="h26TestDate" type="date"></div>
    </div>
    <div class="field"><label for="h26EvidenceRef">Référence de preuve (optionnel)</label><input id="h26EvidenceRef" maxlength="256" placeholder="Fichier, hash ou référence locale" spellcheck="false"></div>
    <div class="field"><label for="h26Result">Résultat déclaré</label><textarea id="h26Result" maxlength="256" rows="2"></textarea></div>
    <div class="field"><label for="h26Scope">Périmètre du test</label><textarea id="h26Scope" maxlength="256" rows="2"></textarea></div>
    <p class="hint">Déclaration attribuée à l’auditeur. Aucune restauration n’est lancée ; H26 reste DÉCLARATIF_SANS_VERDICT.</p>
    <div class="form-actions"><button id="h26SubmitBtn" type="button">Enregistrer la déclaration H26</button></div>
  `;
}

export function newMissionForm(testHarness: boolean): string {
  return `
    <div class="field-row">
      <div class="field"><label for="fAuditId">Audit ID (hex 16)</label><input id="fAuditId" value="${"11".repeat(16)}"></div>
      <div class="field"><label for="fEnvelope">Envelope ID</label><input id="fEnvelope" value="ENV-2026-001"></div>
    </div>
    <div class="field-row">
      <div class="field"><label for="fKeyAId">Clé A ID (hex 16)</label><input id="fKeyAId" value="${"a1".repeat(16)}"></div>
      <div class="field"><label for="fAssetId">Asset ID (hex 16)</label><input id="fAssetId" value="${"42".repeat(16)}"></div>
    </div>
    <div class="field-row">
      <div class="field"><label for="fKeyADir">Dossier Clé A</label><input id="fKeyADir" placeholder="/Volumes/AAK-A" spellcheck="false"></div>
      <div class="field"><label for="fKeyBDir">Dossier Clé B</label><input id="fKeyBDir" placeholder="/Volumes/AAK-B" spellcheck="false"></div>
    </div>
    <div class="field-row">
      <div class="field"><label for="fEnvironment">Environnement</label><select id="fEnvironment">${testHarness ? '<option value="TEST">TEST</option>' : ''}<option value="PRODUCTION">PRODUCTION</option></select></div>
      <div class="field"><label for="fTargetOs">OS cible</label><select id="fTargetOs"><option value="MACOS">macOS</option><option value="WINDOWS">Windows</option><option value="OTHER">Autre</option></select></div>
      <div class="field"><label for="fTargetBuild">Build de référence</label><input id="fTargetBuild" placeholder="macOS 27.2.1 (26B131)"></div>
    </div>
    <div class="field-row">
      <div class="field"><label for="fNetworkMode">Réseau</label><select id="fNetworkMode">${testHarness ? '<option value="SIMULATED">Simulé (TEST)</option>' : ''}<option value="REAL">Réel borné</option></select></div>
    </div>
    <div class="field"><label for="fFreeBytes">Espace libre simulé Clé A (octets)</label><input id="fFreeBytes" type="number" value="10485760"></div>
    ${testHarness ? '<label class="choice-line" for="fBackupBRealTest"><span>Backup B réelle limitée aux données TEST (OD-12)</span><input id="fBackupBRealTest" type="checkbox"></label>' : ''}
    <div id="missionList" class="mission-list"></div>
    <div class="form-actions"><button id="createMissionBtn" type="button">Créer la mission</button><button id="openMissionBtn" class="secondary" type="button">Ouvrir une mission existante</button></div>
  `;
}
