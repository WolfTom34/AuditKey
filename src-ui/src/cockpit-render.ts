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
          <option value="3">REM03 — verrouillage de session</option>
          <option value="4">REM04 — compte invité</option>
          <option value="5">REM05 — accès RDP / partage d’écran</option>
          <option value="6">REM06 — règle entrante</option>
          <option value="7">REM07 — correctifs signés</option>
          <option value="9">REM09 — chiffrement BitLocker</option>
          <option value="11">REM11 — admin local nommé</option>
          <option value="12">REM12 — partage SMB nommé</option>
          <option value="14">REM14 — service exposé</option>
          <option value="16">REM16 — protocole de découverte</option>
          <option value="17">REM17 — UPnP hôte</option>
          <option value="19">REM19 — politique USB</option>
          <option value="20">REM20 — extension navigateur</option>
          <option value="21">REM21 — sauvegarde Time Machine</option>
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
    <div class="field-row" data-ec-param="3">
      <div class="field"><label for="ecSessionAccount">Compte interactif (REM03)</label><input id="ecSessionAccount" maxlength="128" placeholder="Compte de session" spellcheck="false"></div>
      <div class="field"><label for="ecTimeout">Délai (secondes)</label><input id="ecTimeout" type="number" min="60" max="3600" value="600"></div>
    </div>
    <div class="field-row" data-ec-param="6">
      <div class="field"><label for="ecRule">Nom de règle (REM06)</label><input id="ecRule" maxlength="128" placeholder="Nom exact de la règle entrante" spellcheck="false"></div>
    </div>
    <div class="field-row" data-ec-param="7,22">
      <div class="field"><label for="ecPackageRef">Référence paquet (REM07/REM22)</label><input id="ecPackageRef" maxlength="128" placeholder="Référence du catalogue" spellcheck="false"></div>
    </div>
    <div class="field-row" data-ec-param="9">
      <div class="field"><label for="ecVolume">Volume système (REM09)</label><input id="ecVolume" maxlength="64" value="C:" spellcheck="false"></div>
      <div class="field"><label for="ecIrreversibleConsent"><input id="ecIrreversibleConsent" type="checkbox"> Je comprends que le chiffrement est irréversible et que la clé de récupération doit être conservée hors de l’application.</label></div>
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
    <div class="field-row" data-ec-param="20">
      <div class="field"><label for="ecBrowser">Navigateur (REM20)</label>
        <select id="ecBrowser"><option value="1">Chrome</option><option value="2">Edge</option><option value="3">Firefox</option></select></div>
      <div class="field"><label for="ecBrowserProfile">Profil navigateur</label><input id="ecBrowserProfile" maxlength="128" placeholder="Default" spellcheck="false"></div>
      <div class="field"><label for="ecExtension">ID extension</label><input id="ecExtension" maxlength="128" placeholder="32 lettres a–p (Chrome/Edge) ou ID Firefox" spellcheck="false"></div>
    </div>
    <div class="field-row" data-ec-param="21">
      <div class="field"><label for="ecBackupTarget">Référence cible (REM21)</label><input id="ecBackupTarget" maxlength="128" placeholder="sauvegarde-aak" spellcheck="false"></div>
    </div>
    <p class="hint">Le pré-état est relu avant la proposition. L’approbation reste à usage unique et l’exécution exige une vérification indépendante. La cible doit être exacte : un partage, un compte, un service ou un protocole à la fois. VNC et les extensions navigateur restent non livrés.</p>
    <div class="form-actions"><button id="ecProposeBtn" type="button">Proposer l’EC</button></div>
  `;
}

export function amGuidanceSection(): string {
  const cards = AM_GUIDANCE.map(
    (card) => `
      <article class="am-card" data-am-id="${card.id}">
        <h4>${card.id} — ${card.title}</h4>
        <p class="am-prereq"><strong>Prérequis :</strong> ${card.prerequisites}</p>
        <ol>${card.steps.map((step) => `<li>${step}</li>`).join("")}</ol>
        <p class="am-risk"><strong>Risques :</strong> ${card.risks}</p>
        <p class="am-check"><strong>Contrôle après action :</strong> ${card.postCheck}</p>
      </article>`
  ).join("");
  return `
    <section class="am-guidance" aria-label="Actions manuelles guidées">
      <details>
        <summary>Actions manuelles guidées (AM) — 10 procédures</summary>
        <p class="hint">Aucune de ces actions n’est exécutée par le produit. Elles restent manuelles : préparation, réalisation par l’opérateur, puis contrôle déclaré. Aucun secret ne doit être saisi ou conservé dans l’application.</p>
        <div class="am-cards">${cards}</div>
      </details>
    </section>
  `;
}

interface AmGuidanceCard {
  id: string;
  title: string;
  prerequisites: string;
  steps: string[];
  risks: string;
  postCheck: string;
}

const AM_GUIDANCE: AmGuidanceCard[] = [
  {
    id: "REM08",
    title: "Redémarrer un poste",
    prerequisites:
      "Baseline clôturée, travail enregistré, fenêtre de maintenance annoncée, accès physique ou console disponible.",
    steps: [
      "Prévenir l’utilisateur et vérifier qu’aucune sauvegarde ou collecte n’est en cours.",
      "Redémarrer par le menu du système, sans forcer l’arrêt sauf nécessité.",
      "Attendre la fin du démarrage et vérifier la disponibilité des services.",
      "Rouvrir la session d’audit et relancer le contrôle concerné."
    ],
    risks:
      "Perte de travail non enregistré, perte d’accès distant, service qui ne redémarre pas.",
    postCheck:
      "Poste joignable, services attendus actifs, verrouillage de session opérationnel, aucun avertissement de démarrage."
  },
  {
    id: "REM10",
    title: "Modifier Secure Boot ou TPM",
    prerequisites:
      "Modèle et firmware exacts identifiés, mot de passe firmware disponible, alimentation secteur, procédure constructeur de récupération.",
    steps: [
      "Noter la version firmware et l’état actuel de Secure Boot/TPM.",
      "Entrer dans le firmware et appliquer le réglage validé par le constructeur.",
      "Enregistrer, redémarrer et vérifier l’état dans le firmware puis dans l’OS.",
      "Consigner la modification et le chemin de récupération."
    ],
    risks:
      "Poste non démarrable, perte de clé BitLocker/FileVault, réinitialisation TPM.",
    postCheck:
      "Secure Boot activé, TPM présent et prêt, démarrage normal, clé de récupération disponible si chiffrement."
  },
  {
    id: "REM13",
    title: "Changer les identifiants par défaut",
    prerequisites:
      "Inventaire des équipements concernés, propriétaire identifié, gestionnaire de secrets hors application, fenêtre de maintenance.",
    steps: [
      "Identifier l’équipement et le compte par défaut.",
      "Créer un identifiant unique et le conserver dans le gestionnaire approuvé.",
      "Désactiver ou renommer le compte par défaut.",
      "Tester la connexion avec le nouvel identifiant et vérifier le refus de l’ancien."
    ],
    risks:
      "Perte d’accès à l’équipement, identifiant oublié, impact utilisateurs.",
    postCheck:
      "Nouvel identifiant fonctionnel, ancien identifiant refusé, aucun secret dans le rapport ni dans l’application."
  },
  {
    id: "REM15",
    title: "Renouveler certificats ou modifier TLS",
    prerequisites:
      "Inventaire des certificats, clés privées et chaînes, fenêtre de maintenance, sauvegarde de configuration.",
    steps: [
      "Exporter la configuration TLS actuelle et vérifier la chaîne.",
      "Installer le nouveau certificat et sa chaîne, puis lier le service.",
      "Tester la connexion TLS et la validité du certificat.",
      "Conserver l’ancien certificat jusqu’à validation, puis le retirer."
    ],
    risks:
      "Interruption de service, chaîne incomplète, clients qui refusent le certificat.",
    postCheck:
      "Certificat valide, chaîne complète, service disponible, aucun secret de clé privée exposé."
  },
  {
    id: "REM18",
    title: "Corriger DHCP/DNS ou la segmentation",
    prerequisites:
      "Schéma réseau, sauvegarde de la configuration DHCP/DNS, fenêtre de maintenance, plan de retour.",
    steps: [
      "Exporter la configuration actuelle et les baux.",
      "Appliquer la modification sur un équipement à la fois.",
      "Tester l’attribution d’adresse, la résolution DNS et l’isolation invités/IoT.",
      "Documenter les écarts et les exceptions."
    ],
    risks:
      "Coupure réseau, conflits d’adresses, perte de résolution, invités non isolés.",
    postCheck:
      "Clients obtiennent une adresse et résolvent les noms, segmentation vérifiée, retour arrière documenté."
  },
  {
    id: "REM24",
    title: "Mettre un équipement inconnu en quarantaine",
    prerequisites:
      "Équipement identifié, propriétaire ou responsable informé, accès console/switch, procédure de retour.",
    steps: [
      "Identifier le port ou la règle réseau de l’équipement.",
      "Appliquer la quarantaine réseau de façon réversible.",
      "Vérifier que l’équipement est isolé et que les équipements métier restent joignables.",
      "Consigner la décision et le retour arrière."
    ],
    risks:
      "Coupure d’un équipement légitime, perte d’accès à un service métier.",
    postCheck:
      "Équipement isolé, autres équipements disponibles, retour arrière testé."
  },
  {
    id: "REM25",
    title: "Exécuter une restauration réelle",
    prerequisites:
      "Sauvegarde vérifiée, support de restauration, fenêtre de maintenance, accord explicite du dirigeant.",
    steps: [
      "Tester d’abord la restauration sur un support ou une machine de secours.",
      "Restaurer les données ou le système selon la procédure validée.",
      "Vérifier l’intégrité des données et le démarrage des services.",
      "Consigner le résultat et les écarts."
    ],
    risks:
      "Écrasement de données, restauration incomplète, perte de service.",
    postCheck:
      "Données restaurées et vérifiées, services actifs, sauvegarde d’origine conservée."
  },
  {
    id: "REM26",
    title: "Supprimer en lot données, profils ou logiciels",
    prerequisites:
      "Périmètre exact validé, sauvegarde disponible, double contrôle, accord écrit.",
    steps: [
      "Lister précisément les éléments à supprimer et exclure les données nécessaires.",
      "Exporter ou sauvegarder les éléments requis.",
      "Exécuter la suppression par lot après double vérification.",
      "Vérifier l’absence des éléments ciblés et l’intégrité du reste."
    ],
    risks:
      "Perte irréversible de données, suppression d’un élément hors périmètre.",
    postCheck:
      "Éléments ciblés absents, autres données intactes, preuve de sauvegarde conservée."
  },
  {
    id: "REM27",
    title: "Appliquer un durcissement massif sur le parc",
    prerequisites:
      "Groupe pilote, référentiel de durcissement, plan de retour, fenêtre de déploiement.",
    steps: [
      "Définir le référentiel et les exceptions métier.",
      "Appliquer sur un groupe pilote et mesurer les incidents.",
      "Déployer par lots successifs avec surveillance.",
      "Documenter les exceptions et les retours arrière."
    ],
    risks:
      "Indisponibilité massive, blocage d’une application métier, perte de support.",
    postCheck:
      "Échantillon conforme, incidents maîtrisés, exceptions documentées, retour arrière disponible."
  },
  {
    id: "REM23",
    title: "Mettre à jour firmware/BIOS/UEFI",
    prerequisites:
      "Constructeur et modèle exacts, paquet signé du constructeur, alimentation secteur, batterie suffisante, chemin de récupération documenté.",
    steps: [
      "Noter la version firmware actuelle et l’état Secure Boot/TPM.",
      "Vérifier la signature et le modèle du paquet constructeur.",
      "Appliquer la mise à jour avec l’outil officiel du constructeur.",
      "Redémarrer et vérifier la version firmware et le démarrage."
    ],
    risks:
      "Poste non démarrable, perte de clé BitLocker/FileVault, coupure d’alimentation pendant l’écriture.",
    postCheck:
      "Version firmware attendue, démarrage normal, Secure Boot/TPM conformes, clé de récupération disponible."
  }
];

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
