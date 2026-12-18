/**
 * Lightweight FR/EN runtime translation for the cockpit.
 *
 * The French source remains the single authored text. The dictionary translates visible text
 * nodes and user-facing attributes; unknown strings stay in French and are visible as such.
 */

export type Language = "fr" | "en";

const STORAGE_KEY = "aak.language";

export const messages: Record<string, string> = {
  "Alliance Audit Key": "Alliance Audit Key",
  "Cockpit local · étapes 3 → 8": "Local cockpit · stages 3 → 8",
  "Parcours d’audit": "Audit path",
  "Phases du parcours": "Audit phases",
  "Décisions disponibles": "Available decisions",
  "Préparer": "Prepare",
  "Explorer": "Explore",
  "Auditer": "Audit",
  "Restituer": "Report",
  "Suivre": "Follow up",
  "Commande, entreprise, auditeur et activation.": "Order, company, auditor and activation.",
  "Parc déclaré, scan et carte.": "Declared estate, scan and map.",
  "Bilan des postes, module par module.": "Host review, module by module.",
  "Rapport, PDF et décisions.": "Report, PDF and decisions.",
  "Suivi et nouvel audit (P2).": "Follow-up and new audit (P2).",
  "Les déclarations s’enchaînent dans l’ordre strict.": "Declarations follow a strict order.",
  "Quel est le risque perçu avant toute restitution technique ?": "What is the perceived risk before any technical restitution?",
  "Qui réalise l’audit opérationnel ?": "Who performs the operational audit?",
  "Le périmètre est-il cohérent et le BYOD exclu par défaut ?": "Is the scope consistent and BYOD excluded by default?",
  "Créez le code dirigeant dans la fenêtre sécurisée.": "Create the Director code in the secure window.",
  "Confirmez-vous l’information signée du personnel avec le code dirigeant ?": "Do you confirm the signed staff information with the Director code?",
  "Générez le code auditeur 72 h.": "Generate the 72-hour Auditor code.",
  "Déclarez la remise séparée du code auditeur.": "Declare the separate handover of the Auditor code.",
  "L’auditeur saisit le code reçu et confirme son entrée.": "The Auditor enters the received code and confirms entry.",
  "Enregistrer le risque perçu": "Record the perceived risk",
  "Enregistrer la désignation": "Record the designation",
  "Confirmer le périmètre": "Confirm the scope",
  "Confirmer l’information": "Confirm the information",
  "Détails": "Details",
  "Masquer les détails": "Hide details",
  "Niveau": "Level",
  "Niveau d’explication": "Explanation level",
  "Pas à pas": "Step by step",
  "Comprendre": "Understand",
  "COUVERTURE": "COVERAGE",
  "COUVERTURE —": "COVERAGE —",
  "RÉCONCILIATION REQUISE": "RECONCILIATION REQUIRED",
  "POSTE SEUL — RÉSERVE RÉSEAU": "HOST ONLY — NETWORK RESERVE",
  "SEUIL 70 % NON ATTEINT": "70% THRESHOLD NOT MET",
  "RÉSERVES": "RESERVES",
  "TEST DE RESTAURATION DÉCLARATIF — SANS VERDICT": "DECLARATIVE RESTORE TEST — NO VERDICT",
  "PROFIL DE COMPLÉTUDE NON ARBITRÉ": "COMPLETENESS PROFILE UNRESOLVED",
  "Créez une mission pour ouvrir le cockpit.": "Create a mission to open the cockpit.",
  "HORS MISSION": "NO MISSION",
  "Cartographie contextuelle": "Context map",
  "Toile de mission": "Mission canvas",
  "Le cockpit affiche uniquement l’état réellement retourné par le noyau.":
    "The cockpit only displays state actually returned by the core.",
  "En attente de mission": "Waiting for mission",
  "Sélectionnez un nœud pour lire son état. La carte ne crée aucune preuve.":
    "Select a node to read its state. The map creates no evidence.",
  "Toile active": "Canvas active",
  "Traitement local · Clé A / Clé B · aucun appel Internet":
    "Local processing · Key A / Key B · no Internet access",
  "Périmètre déclaré": "Declared scope",
  "Réseau observé": "Observed network",
  "Poste local": "Local host",
  "Couverture & rapport": "Coverage & report",
  "Livrables & clôture": "Deliverables & closure",
  "D03 en attente": "D03 pending",
  "0 actif": "0 active",
  "Baseline en attente": "Baseline pending",
  "Non publié": "Not published",
  "Déclaratif": "Declarative",
  "Observation locale": "Local observation",
  "Lecture seule": "Read-only",
  "Seuil 70 %": "70% threshold",
  "V1": "V1",
  "Le périmètre est déclaré en étape 5 avant toute observation.":
    "Scope is declared in stage 5 before any observation.",
  "Origine · déclarative": "Origin · declarative",
  "Confiance · à établir": "Trust · to establish",
  "Action · compléter D03": "Action · complete D03",
  "Envoyer le contexte à la TUI": "Send context to the TUI",
  "Explications locales approuvées. Aucun pouvoir d’action.":
    "Approved local explanations. No authority to act.",
  "Alfred": "Alfred",
  "Comprendre l’étape": "Understand this stage",
  "Alfred explique le cadre, les limites et les choix possibles.":
    "Alfred explains the frame, limits, and possible choices.",
  "Le contenu reste statique, hors-ligne, sans accès aux secrets.":
    "Content remains static, offline, with no secret access.",
  "Ce que vous décidez": "What you decide",
  "Chaque décision est un événement typé confirmé par l’acteur autorisé.":
    "Each decision is a typed event confirmed by the authorized actor.",
  "En attente": "Pending",
  "Préparer le rapport": "Prepare report",
  "Soumettre le candidat": "Submit candidate",
  "Valider le candidat": "Validate candidate",
  "Publier les livrables": "Publish deliverables",
  "Révéler le secret 60 s": "Reveal secret for 60 s",
  "Afficher le secret": "Show secret",
  "Fermer et détruire le secret": "Close and destroy secret",
  "Vérifier le paquet T1.1": "Verify T1.1 package",
  "Remettre le paquet (TEST)": "Deliver package (TEST)",
  "Backup B + clôture": "Backup B + closure",
  "Lancer la baseline": "Run baseline",
  "Approuver le plan réseau": "Approve network plan",
  "Lancer la phase réseau": "Run network phase",
  "Passer aux déclarations": "Go to declarations",
  "Confirmer le mode": "Confirm mode",
  "Aller à la section": "Go to section",
  "Lire en revue": "Review",
  "Sélectionner le mode": "Select mode",
  "Enregistrer D01": "Record D01",
  "Enregistrer D02": "Record D02",
  "Enregistrer D03": "Record D03",
  "Enregistrer D05": "Record D05",
  "Saisir le code dirigeant": "Enter Director code",
  "Générer le code auditeur": "Generate Auditor code",
  "Afficher le code auditeur": "Show Auditor code",
  "Déclarer la remise": "Declare handover",
  "Saisir le code auditeur": "Enter Auditor code",
  "Préparer le réseau": "Prepare network",
  "Enregistrer la déclaration H26": "Record H26 declaration",
  "Remédiation EC": "EC remediation",
  "REM01 — pare-feu local": "REM01 — local firewall",
  "REM02 — Defender temps réel": "REM02 — Defender real-time",
  "REM03 — verrouillage de session": "REM03 — session lock",
  "REM04 — compte invité": "REM04 — guest account",
  "REM05 — accès RDP / partage d’écran": "REM05 — RDP / screen sharing",
  "REM06 — règle entrante": "REM06 — inbound rule",
  "REM07 — correctifs signés": "REM07 — signed updates",
  "REM09 — chiffrement BitLocker": "REM09 — BitLocker encryption",
  "REM22 — antivirus/EDR signé": "REM22 — signed antivirus/EDR",
  "REM20 — extension navigateur": "REM20 — browser extension",
  "REM21 — sauvegarde Time Machine": "REM21 — Time Machine backup",
  "Référence paquet (REM07/REM22)": "Package reference (REM07/REM22)",
  "REM11 — admin local nommé": "REM11 — named local admin",
  "REM12 — partage SMB nommé": "REM12 — named SMB share",
  "REM14 — service exposé": "REM14 — exposed service",
  "REM16 — protocole de découverte": "REM16 — discovery protocol",
  "REM17 — UPnP hôte": "REM17 — host UPnP",
  "REM19 — politique USB": "REM19 — USB policy",
  "Profil (REM01)": "Profile (REM01)",
  "SID (REM04)": "SID (REM04)",
  "Nom de règle (REM06)": "Rule name (REM06)",
  "Compte admin local (REM11)": "Local admin account (REM11)",
  "Partage SMB (REM12)": "SMB share (REM12)",
  "Service (REM14)": "Service (REM14)",
  "Protocole (REM16)": "Protocol (REM16)",
  "Politique USB (REM19)": "USB policy (REM19)",
  "Compte interactif (REM03)": "Interactive account (REM03)",
  "Délai (secondes)": "Timeout (seconds)",
  "Navigateur (REM20)": "Browser (REM20)",
  "Profil navigateur": "Browser profile",
  "ID extension": "Extension ID",
  "Référence cible (REM21)": "Backup target reference (REM21)",
  "Volume système (REM09)": "System volume (REM09)",
  "Je comprends que le chiffrement est irréversible et que la clé de récupération doit être conservée hors de l’application.": "I understand that encryption is irreversible and that the recovery key must be kept outside the application.",
  "Imprimante": "Printer",
  "Signature SMB obligatoire": "Required SMB signing",
  "Proposer l’EC": "Propose EC",
  "Actions manuelles guidées (AM) — 10 procédures": "Guided manual actions (AM) — 10 procedures",
  "Approuver l'EC": "Approve EC",
  "Exécuter l'EC": "Execute EC",
  "Retour arrière": "Roll back",
  "Ajouter l'action": "Add action",
  "Confirmer l'action": "Confirm action",
  "Refuser l'action": "Refuse action",
  "Différer l'action": "Defer action",
  "Confirmer en tant que dirigeant": "Confirm as Director",
  "Créer la mission": "Create mission",
  "Ouvrir une mission existante": "Open existing mission",
  "Réconcilier l'interruption": "Reconcile interruption",
  "Reprendre la session dirigeant": "Resume Director session",
  "Reprendre la session auditeur": "Resume Auditor session",
  "Déverrouiller la session": "Unlock session",
  "Rafraîchir": "Refresh",
  "Dossier Clé A": "Key A folder",
  "Dossier Clé B": "Key B folder",
  "Environnement": "Environment",
  "OS cible": "Target OS",
  "Espace libre simulé Clé A (octets)": "Simulated free space on Key A (bytes)",
  "Backup B réelle limitée aux données TEST (OD-12)":
    "Real Backup B limited to TEST data (OD-12)",
  "Reprendre": "Resume",
  "Aide Alfred": "Alfred help",
  "Capacités": "Capabilities",
  "Voir les limites de l’étape": "View stage limits",
  "QUESTION ACTIVE": "ACTIVE QUESTION",
  "TUI / décisions": "TUI / decisions",
  "Incidents": "Incidents",
  "Fermer": "Close",
  "Valider": "Submit",
  "Sauvegarder": "Save",
  "Actualiser": "Refresh",
  "Manifeste de capacités": "Capability manifest",
  "État déclaré par OS. `AVAILABLE_VERIFIED` est une prétention de qualification, pas une conformité.":
    "Status declared per OS. `AVAILABLE_VERIFIED` is a qualification claim, not compliance.",
  "Console d’incidents": "Incident console",
  "Chaque incident est injecté par le superviseur de laboratoire.":
    "Each incident is injected by the laboratory supervisor.",
  "Disponible uniquement en mode": "Available only in",
  "TEST": "TEST",
  "MISSION · Initialisation": "MISSION · Initialization",
  "Nouvelle mission": "New mission",
  "Hors mission": "No mission",
  "Créez la mission, puis avancez une décision à la fois.":
    "Create the mission, then advance one decision at a time.",
  "Créez une mission locale pour ouvrir le parcours.":
    "Create a local mission to open the path.",
  "Les chemins Clé A / Clé B doivent pointer vers des dossiers montés existants. Aucun secret n’est saisi ici.":
    "Key A / Key B paths must point to existing mounted folders. No secret is entered here.",
  "Aucune action technique engagée.": "No technical action started.",
  "SECRET_UI": "SECRET_UI",
  "Saisie isolée. Les valeurs ne sont jamais conservées dans l’état applicatif, les logs ou Alfred.":
    "Isolated input. Values are never stored in application state, logs, or Alfred.",
  "Les valeurs ne sont jamais conservées dans l’état applicatif, les logs ou Alfred.":
    "Values are never stored in application state, logs, or Alfred.",
  "Saisie isolée. La valeur n’est jamais conservée dans l’état applicatif, les logs ou Alfred.":
    "Isolated input. The value is never stored in application state, logs, or Alfred.",
  "Après 3 échecs consécutifs, le code est bloqué.":
    "After 3 consecutive failures, the code is locked.",
  "Le code doit contenir entre 1 et 64 octets.":
    "The code must contain between 1 and 64 bytes.",
  "Remise du code auditeur": "Auditor code handover",
  "Lecture unique par le dirigeant. Le code doit être remis séparément à l’auditeur, puis saisi dans SECRET_UI.":
    "Single read by the Director. The code must be handed over separately to the Auditor, then entered in SECRET_UI.",
  "J’ai remis le code": "I handed over the code",
  "Ce code ne sera plus affiché. Ne le collez pas dans Alfred.":
    "This code will not be displayed again. Do not paste it into Alfred.",
  "Lecture impossible": "Read failed",
  "Secret d’export — 60 s": "Export secret — 60 s",
  "Secret éphémère de remise externe. Il n’est jamais inclus dans Backup B ni dans l’état applicatif.":
    "Ephemeral external-delivery secret. It is never included in Backup B or application state.",
  "Fenêtre expirée ou non révélée. Révélez d’abord le secret côté noyau.":
    "Window expired or not revealed. Reveal the secret in the core first.",
  "Masquage automatique à l’échéance ; la session reste active jusqu’à sa borne. Aucune récupération depuis Clé B.":
    "Automatic masking at the deadline; the session remains active until its bound. No recovery from Key B.",
  "Secret indisponible": "Secret unavailable",
  "Activation": "Activation",
  "Présentation": "Presentation",
  "Déclarations": "Declarations",
  "Réseau": "Network",
  "Postes": "Hosts",
  "Rapport & clôture": "Report & closure",
  "Clé A, Envelope ID et cadre local.": "Key A, Envelope ID, and local frame.",
  "S01–S07 et mode d’accompagnement.": "S01–S07 and accompaniment mode.",
  "D01–D07, rôles et périmètre.": "D01–D07, roles and scope.",
  "Plan approuvé, découverte et contrôles.": "Approved plan, discovery, and controls.",
  "Baseline M01–M08, H01–H26.": "Baseline M01–M08, H01–H26.",
  "70 %, livrables, secret, Backup B.": "70%, deliverables, secret, Backup B.",
  "Le seuil global est 10 × numérateur ≥ 7 × dénominateur sur les couples applicables.":
    "The global threshold is 10 × numerator ≥ 7 × denominator over applicable pairs.",
  "H01–H26 sont réels quand la source locale est disponible ; les contrôles bloqués restent explicites.":
    "H01–H26 are real when the local source is available; blocked controls remain explicit.",
  "Le réseau n’est observé qu’après approbation du plan et validation des 13 gardes.":
    "The network is observed only after plan approval and the 13 guards.",
  "Publication vérifiée, secret 60 s, Backup B vérifiée ou simulée explicitement, puis clôture V1 en lecture seule.":
    "Verified publication, 60-second secret, explicitly verified or simulated Backup B, then read-only V1 closure.",
  "Origine · locale simulée en TEST": "Origin · simulated locally in TEST",
  "Origine · réelle + simulée": "Origin · real + simulated",
  "Origine · preuves persistées": "Origin · persisted evidence",
  "Origine · Clé A / Clé B": "Origin · Key A / Key B",
  "Confiance · technique": "Trust · technical",
  "Confiance · mixte": "Trust · mixed",
  "Confiance · calculée": "Trust · computed",
  "Confiance · relecture": "Trust · readback",
  "Action · approuver puis lancer": "Action · approve then run",
  "Action · clôturer la baseline": "Action · close baseline",
  "Action · préparer puis valider": "Action · prepare then validate",
  "Action · finaliser": "Action · finalize",
  "PUBLISHED_VERIFIED": "PUBLISHED_VERIFIED",
  "SIMULATED": "SIMULATED",
  "Clôturée": "Closed",
  "VALIDATED": "VALIDATED",
  "VERIFIED": "VERIFIED",
  "KEY_REMOVED": "KEY_REMOVED",
  "COMMIT_UNKNOWN": "COMMIT_UNKNOWN",
  "INACTIVITY_10M": "INACTIVITY_10M",
  "NETWORK_REFUSED": "NETWORK_REFUSED",
  "ELEVATION_REFUSED": "ELEVATION_REFUSED",
  "BACKUP_B_FAILED": "BACKUP_B_FAILED",
  "Retrait de Clé A, arrêt sûr.": "Key A removal, safe stop.",
  "Prochaine écriture incertaine.": "Next write is uncertain.",
  "Verrou de session 10 min.": "10-minute session lock.",
  "Refus du contexte réseau.": "Network context refused.",
  "Refus d’élévation locale.": "Local elevation refused.",
  "Échec vérifié de Backup B.": "Verified Backup B failure.",
  "Interruption réconciliée ; l'événement interrompu n'a pas été rejoué.":
    "Interruption reconciled; the interrupted event was not replayed.",
  "D01 enregistré avant toute restitution technique.":
    "D01 recorded before any technical restitution.",
  "Session déverrouillée par le code dirigeant.":
    "Session unlocked by the Director code.",
  "Plan réseau approuvé par l'auditeur pour cette exécution.":
    "Network plan approved by the Auditor for this run.",
  "KEY_REMOVED : opérations arrêtées, secrets masqués.":
    "KEY_REMOVED: operations stopped, secrets masked.",
  "Secret masqué après 60 s ; la session de remise reste active.":
    "Secret masked after 60 s; the remittance session remains active.",
  "Code auditeur expiré (72 h) : session terminée.":
    "Auditor code expired (72 h): session ended.",
  "Verrou d'inactivité 10 min : session verrouillée.":
    "10-minute inactivity lock: session locked.",
  "KEY_REMOVED : arrêt sûr, aucun repli hôte.":
    "KEY_REMOVED: safe stop, no host fallback.",
  "COMMIT_UNKNOWN armé pour la prochaine écriture.":
    "COMMIT_UNKNOWN armed for the next write.",
  "INACTIVITY_10M : session verrouillée.": "INACTIVITY_10M: session locked.",
  "NETWORK_REFUSED : découverte bloquée.": "NETWORK_REFUSED: discovery blocked.",
  "ELEVATION_REFUSED : élévation refusée.": "ELEVATION_REFUSED: elevation refused.",
  "BACKUP_B_FAILED : sauvegarde B en échec.": "BACKUP_B_FAILED: Backup B failed.",
  "Activation confirmée sur Clé A.": "Activation confirmed on Key A.",
  "Code dirigeant créé et session dirigeant ouverte.":
    "Director code created and Director session opened.",
  "Session dirigeant reprise après ouverture de la mission.":
    "Director session resumed after mission open.",
  "Session auditeur reprise sur la version exacte du périmètre.":
    "Auditor session resumed on the exact scope version.",
  "Entrée auditeur confirmée sur la version exacte du périmètre.":
    "Auditor entry confirmed on the exact scope version.",
  "Phase réseau clôturée ; couverture réseau consignée séparément.":
    "Network phase closed; network coverage recorded separately.",
  "Action proposée ; confirmation explicite requise.":
    "Action proposed; explicit confirmation required.",
  "Action confirmée.": "Action confirmed.",
  "Action confirmée par le dirigeant.": "Action confirmed by the Director.",
  "Action refusée avec justification.": "Action refused with justification.",
  "Action différée avec justification.": "Action deferred with justification.",
  "Brouillon de rapport prêt.": "Report draft ready.",
  "Couverture < 70 % : vue de progression interne uniquement.":
    "Coverage < 70%: internal progress view only.",
  "Candidat gelé et soumis à la validation du dirigeant.":
    "Candidate frozen and submitted to the Director.",
  "Rapport validé par le dirigeant ; rétention POLICY démarrée.":
    "Report validated by the Director; POLICY retention started.",
  "Livrables publiés et vérifiés par relecture ; fenêtre de secret prête.":
    "Deliverables published and verified by readback; secret window ready.",
  "Secret d'export révélé pour 60 s maximum ; session active jusqu'à la borne de remise.":
    "Export secret revealed for at most 60 s; session active until the remittance bound.",
  "Secret d'export détruit.": "Export secret destroyed.",
  "Backup B SIMULÉE (V1 limitée) : clôture V1 avec réserve, aucune vérification réelle revendiquée.":
    "SIMULATED Backup B (limited V1): V1 closure with reserve, no real verification claimed.",
  "Backup B vérifiée et mission close en lecture seule V1.":
    "Backup B verified and mission closed read-only in V1.",
  "Mission de démonstration créée.": "Demonstration mission created.",
  "Explication indisponible pour cette étape.": "Explanation unavailable for this stage.",
  "—": "—",
  "— / 06": "— / 06",
  "Affichez le nouveau code une seule fois, puis déclarez sa remise.": "Show the new code only once, then declare its handover.",
  "Alfred présente le cadre avant l’activation.": "Alfred presents the frame before activation.",
  "Approuvez le plan réseau, puis lancez la phase de démonstration.": "Approve the network plan, then start the demonstration phase.",
  "Aucun handle, code ou secret n’est restauré depuis Clé A.": "No handle, code, or secret is restored from Key A.",
  "Aucun scan n’a encore démarré (network_lock = NOT_PERFORMED).": "No scan has started yet (network_lock = NOT_PERFORMED).",
  "Aucun scan ni collecte ne démarre à l’activation.": "No scan or collection starts at activation.",
  "Aucune mutation possible tant que la session est verrouillée.": "No mutation is possible while the session is locked.",
  "Chemin du fichier TOML de cibles déclarées.": "Path of the declared-targets TOML file.",
  "Confirmez l’Envelope ID contractuel pour activer la mission.": "Confirm the contractual Envelope ID to activate the mission.",
  "Contenu statique local, sans réseau ni secret.": "Static local content, no network, no secrets.",
  "D01 — Quel est le risque perçu avant toute restitution technique ?": "D01 — What is the perceived risk before any technical restitution?",
  "D02 — Qui réalise l’audit opérationnel ?": "D02 — Who performs the operational audit?",
  "D03 — Le périmètre est-il cohérent et le BYOD exclu par défaut ?": "D03 — Is the scope consistent and BYOD excluded by default?",
  "D04 — Créez le code dirigeant dans SECRET_UI.": "D04 — Create the Director code in SECRET_UI.",
  "D05 — Confirmez-vous la information signée du personnel avec le code dirigeant ?": "D05 — Do you confirm the signed staff information with the Director code?",
  "D06 — Déclarez la remise séparée du code auditeur.": "D06 — Declare the separate handover of the Auditor code.",
  "D06 — Générez le code auditeur 72 h.": "D06 — Generate the 72-hour Auditor code.",
  "D07 — L’auditeur saisit le code reçu et confirme son entrée.": "D07 — The Auditor enters the received code and confirms entry.",
  "Déclaration H26 attendue avant la clôture de baseline en PRODUCTION.": "H26 declaration required before baseline closure in PRODUCTION.",
  "Déclaration H26 enregistrée. Lancez la collecte locale en lecture seule.": "H26 declaration recorded. Start the read-only local collection.",
  "Déclarez la remise, ou renouvelez le code s’il est perdu.": "Declare the handover, or renew the code if it is lost.",
  "Déclarez le test de restauration H26, puis lancez la baseline.": "Declare the H26 restore test, then start the baseline.",
  "État non reconnu.": "Unrecognized state.",
  "Exécutez Backup B (réelle TEST si activée, sinon simulée), puis clôturez la mission.": "Run Backup B (real TEST if enabled, otherwise simulated), then close the mission.",
  "Fenêtre de secret ouverte pour 60 s. Masquage automatique à l’échéance.": "Secret window open for 60 s. Automatic masking at expiry.",
  "Importer": "Import",
  "La durée est fixe et rattachée à l’époque de délégation.": "The duration is fixed and bound to the delegation epoch.",
  "La mission est close et conservée sur Clé A.": "The mission is closed and retained on Key A.",
  "L’auditeur saisit le nouveau code reçu et confirme son entrée.": "The auditor enters the received new code and confirms entry.",
  "Le brouillon est prêt. Gelez le candidat et soumettez-le au dirigeant.": "The draft is ready. Freeze the candidate and submit it to the Director.",
  "Le code auditeur a expiré. Renouvelez-le avant de poursuivre.": "The auditor code has expired. Renew it before continuing.",
  "Le code auditeur est expiré. Générez un nouvel epoch.": "The auditor code is expired. Generate a new epoch.",
  "Le code auditeur ne déverrouille jamais le verrou d’inactivité.": "The auditor code never unlocks the inactivity lock.",
  "Le code auditeur ne déverrouille pas le verrou d’inactivité.": "The auditor code does not unlock the inactivity lock.",
  "Le code est lu une seule fois par le dirigeant, puis remis hors canal.": "The code is read once by the Director, then handed over out of band.",
  "Le code n’est jamais affiché dans l’état applicatif, les logs ou Alfred.": "The code is never displayed in application state, logs, or Alfred.",
  "Le dirigeant valide le candidat présenté.": "The Director validates the presented candidate.",
  "Le rapport est validé. Publiez les livrables vérifiés.": "The report is validated. Publish the verified deliverables.",
  "Le risque perçu est déclaratif et ne remplace pas les constats techniques.": "Perceived risk is declarative and does not replace technical findings.",
  "Le secret d’export est masqué. Révélez-le pour 60 s maximum.": "The export secret is masked. Reveal it for 60 s maximum.",
  "Les déclarations sont complètes. Préparez la phase réseau.": "Declarations are complete. Prepare the network phase.",
  "Même en cumul SELF, le rôle DIRECTOR ne remplace jamais le rôle AUDITOR.": "Even in SELF cumulation, the DIRECTOR role never replaces the AUDITOR role.",
  "Parcourez la présentation et confirmez votre mode d’accompagnement.": "Browse the presentation and confirm your accompaniment mode.",
  "Préparez le rapport et vérifiez la couverture globale.": "Prepare the report and check global coverage.",
  "Réauthentifiez chaque rôle requis pour reprendre la mission.": "Re-authenticate each required role to resume the mission.",
  "Rechargez la projection.": "Reload the projection.",
  "Saisissez le code dirigeant pour déverrouiller la session.": "Enter the Director code to unlock the session.",
  "SESSION": "SESSION",
  "Toute contradiction ou BYOD non autorisé bloque la déclaration.": "Any contradiction or unauthorized BYOD blocks the declaration.",
  "Un brouillon de mode ne remplace jamais le mode confirmé.": "A mode draft never replaces the confirmed mode.",
  "Un échec ou un résultat UNKNOWN bloque la clôture ; aucun rejeu automatique.": "A failure or UNKNOWN result blocks closure; no automatic replay.",
  "Un nouvel epoch invalide l’ancien code et exige une nouvelle remise et un nouveau D07.": "A new epoch invalidates the old code and requires a new handover and a new D07.",
  "Une réponse négative ou incertaine bloque la suite.": "A negative or uncertain answer blocks the next step.",
  "Clé A ID (hex 16)": "Key A ID (hex 16)",
  "Autre": "Other",
  "Simulé (TEST)": "Simulated (TEST)",
  "Réel borné (TEST uniquement)": "Bounded real (TEST only)",
  "Déverrouiller la commande": "Unlock order",
  "Mot de passe de commande": "Order password",
  "Commande chiffrée : déverrouillez-la avec votre mot de passe.": "Encrypted order: unlock it with your password.",
  "Mot de passe incorrect ou commande altérée.": "Incorrect password or altered order.",
  "Identité AAK absente sur la Clé A.": "AAK identity missing on Key A.",
  "Commande en clair refusée en PRODUCTION.": "Plaintext order refused in PRODUCTION.",
  "Le mot de passe n’est pas conservé après le déchiffrement.": "The password is not retained after decryption.",
  "Mot de passe": "Password",
  "Le plan est préparé. Vérifiez l’aperçu exact puis confirmez la publication.":
    "The plan is prepared. Verify the exact preview, then confirm publication.",
  "L’approbation est à usage unique et consommée avant toute écriture.":
    "Approval is single-use and consumed before any write.",
  "Le rapport est validé. Préparez le plan exact des livrables.":
    "The report is validated. Prepare the exact deliverable plan.",
  "Préparer les livrables": "Prepare deliverables",
  "Consulter le rapport interne": "Open internal report",
  "Rapport interne ouvert dans la fenêtre isolée.": "Internal report opened in the isolated window.",
  "Activer la mission": "Activate mission",
  "Audit des postes": "Host audit",
  "Audit réseau": "Network audit",
  "Auditer le poste suivant": "Audit next host",
  "Aucun paquet émis avant approbation.": "No packet emitted before approval.",
  "Aucune mission enregistrée sur Clé A.": "No mission recorded on Key A.",
  "Authentification requise": "Authentication required",
  "Autoriser la purge de la mission": "Authorize mission purge",
  "Autoriser le renouvellement du code auditeur": "Authorize auditor code renewal",
  "Backup B simulée + clôture": "Simulated Backup B + closure",
  "Backup B v2 + clôture": "Backup B v2 + closure",
  "Bilan en cours": "Host review in progress",
  "Bloquée": "Blocked",
  "CLÔTURE · V1": "CLOSURE · V1",
  "Clé A présente et Envelope ID normalisé.": "Key A present and Envelope ID normalized.",
  "Clôturer avec couverture partielle": "Close with partial coverage",
  "Clôturer la mission": "Close mission",
  "Collecte clôturée": "Collection closed",
  "Collecte en cours": "Collection in progress",
  "Compte REM11 invalide : nom exact d’un admin local, hors Administrator/Guest, 128 caractères maximum.": "Invalid REM11 account: exact local admin name, excluding Administrator/Guest, 128 characters maximum.",
  "Confirmer l'acceptation de risque en tant que dirigeant": "Confirm risk acceptance as Director",
  "Créer le code dirigeant": "Create Director code",
  "D03 confirmé": "D03 confirmed",
  "Date de test H26 invalide.": "Invalid H26 test date.",
  "Déclaration H26 incomplète : référence, date, résultat et périmètre sont requis.": "H26 declaration incomplete: reference, date, result and scope are required.",
  "Déverrouillage par le code dirigeant uniquement.": "Unlock by Director code only.",
  "En cours": "In progress",
  "Explication statique locale, sans réseau, sans secret et sans pouvoir de décision.": "Local static explanation, no network, no secret, no decision power.",
  "Fichier, hash ou référence locale": "File, hash or local reference",
  "H26 est déclaratif : aucune restauration n’est lancée. En TEST, la déclaration est enregistrée mais non comptée dans la couverture.": "H26 is declarative: no restore is launched. In TEST, the declaration is recorded but not counted in coverage.",
  "H26 reste déclaratif : aucune restauration n’est lancée et aucun verdict de conformité n’est produit.": "H26 remains declarative: no restore is launched and no compliance verdict is produced.",
  "Identité à confirmer": "Identity to confirm",
  "Identité vérifiée": "Identity verified",
  "Importer la liste de cibles": "Import target list",
  "Indéterminé": "Undetermined",
  "Justification si report/refus": "Justification for deferral/refusal",
  "La carte est explicative. Les preuves restent les artefacts persistés sur Clé A.": "The map is explanatory. Evidence remains the artifacts persisted on Key A.",
  "La carte reflète uniquement les états retournés par le noyau.": "The map reflects only states returned by the core.",
  "La mission est close. Aucune mutation n’est plus possible.": "The mission is closed. No further mutation is possible.",
  "La normalisation retire uniquement les espaces U+0020 extérieurs et ignore la casse ASCII.": "Normalization removes only outer U+0020 spaces and ignores ASCII case.",
  "Le nom, le hostname et l’identifiant matériel sont requis.": "Name, hostname and hardware identifier are required.",
  "Lecture seule V1. Aucune mutation possible.": "V1 read-only. No mutation possible.",
  "Les secrets ne sont jamais restaurés par le snapshot.": "Secrets are never restored from the snapshot.",
  "Limite : démonstrateur V0 hors-ligne. Les doublures TEST sont identifiées. Aucun secret n’est affiché hors SECRET_UI. Aucun rejeu automatique après UNKNOWN.": "Limit: offline V0 demonstrator. TEST doubles are identified. No secret is displayed outside SECRET_UI. No automatic replay after UNKNOWN.",
  "L’identifiant du poste doit contenir 32 caractères hexadécimaux.": "The host identifier must contain 32 hexadecimal characters.",
  "Mission close": "Mission closed",
  "Mission close en lecture seule V1.": "Mission closed in V1 read-only mode.",
  "Mission close — lecture seule": "Mission closed — read-only",
  "Mission close.": "Mission closed.",
  "Motif d’exclusion": "Exclusion reason",
  "Nom exact de la règle entrante": "Exact inbound rule name",
  "Nom exact du compte": "Exact account name",
  "Nom exact du partage": "Exact share name",
  "Non exécuté": "Not performed",
  "Nouveau nom": "New name",
  "Observer les voisins": "Observe neighbors",
  "Observé": "Observed",
  "POSTES · 07": "HOSTS · 07",
  "PRÉSENTATION · 04": "PRESENTATION · 04",
  "Parcourir les sections et confirmer le mode d’accompagnement.": "Browse the sections and confirm the accompaniment mode.",
  "Parcours pédagogique S01–S07, sans effet métier.": "Educational path S01–S07, no business effect.",
  "Partage REM12 invalide : nom exact d’un partage non système, sans $, 128 caractères maximum.": "Invalid REM12 share: exact non-system share name, without $, 128 characters maximum.",
  "Phrase de passe Backup B": "Backup B passphrase",
  "Plan approuvé puis découverte et contrôles bornés.": "Plan approved, then bounded discovery and controls.",
  "Poste comptabilité": "Accounting host",
  "Préparer, valider, publier, remettre le secret, sauvegarder B et clôturer.": "Prepare, validate, publish, hand over the secret, save B and close.",
  "Périmètre confirmé": "Scope confirmed",
  "Périmètre en attente": "Scope pending",
  "RAPPORT · 08": "REPORT · 08",
  "Rapprocher le parc": "Reconcile the estate",
  "Remise du code": "Code handover",
  "Renouveler le code auditeur": "Renew auditor code",
  "Renouvellement auditeur": "Auditor renewal",
  "Renseignez les volumes Clé A / Clé B et l’Envelope ID pour ouvrir le parcours local.": "Enter Key A / Key B volumes and the Envelope ID to open the local path.",
  "Reprise de session": "Session resume",
  "Risque perçu": "Perceived risk",
  "RÉCUPÉRATION": "RECOVERY",
  "RÉSEAU · 06": "NETWORK · 06",
  "Réconciliation requise": "Reconciliation required",
  "Réconcilier l’interruption": "Reconcile the interruption",
  "SESSION VERROUILLÉE": "SESSION LOCKED",
  "SESSION · Verrou": "SESSION · Lock",
  "Saisie vide.": "Empty input.",
  "Sauvegarde B vérifiée. Clôturez la mission en lecture seule.": "Backup B verified. Close the mission in read-only mode.",
  "Sauvegarde TEST / destination": "TEST backup / destination",
  "Session verrouillée": "Session locked",
  "Statut inconnu": "Unknown status",
  "Sélectionnez le fichier TOML de cibles déclarées.": "Select the declared targets TOML file.",
  "Sélectionnez un constat source.": "Select a source finding.",
  "Sélectionnez un fichier de cibles.": "Select a targets file.",
  "Sélectionnez une pièce et saisissez un nom.": "Select a room and enter a name.",
  "Terminé": "Completed",
  "Un poste à la fois, baseline puis bilan.": "One host at a time, baseline then review.",
  "Une justification est requise pour reporter ou ne pas corriger.": "A justification is required to defer or not fix.",
  "Une justification est requise pour une acceptation de risque ou un report.": "A justification is required for risk acceptance or deferral.",
  "Une opération interrompue doit être réconciliée avant toute nouvelle action.": "An interrupted operation must be reconciled before any new action.",
  "Valider le rapport en tant que dirigeant": "Validate the report as Director",
  "Verrouillée": "Locked",
  "Vérifier les mises à jour": "Check for updates",
  "Vérifiez Clé A, puis réconciliez l’interruption. L’événement interrompu ne sera pas rejoué.": "Check Key A, then reconcile the interruption. The interrupted event will not be replayed.",
  "classe non résolue": "unresolved class",
  "digest absent": "digest missing",
  "irréversible": "irreversible",
  "non atteint": "not met",
  "réversible": "reversible",
  "À auditer": "To audit",
  "À identifier": "To identify",
  "À qualifier": "To qualify",
  "À terminer": "To finish",
  "À terminer — profil non arbitré": "To finish — profile unresolved",
  "Étape réseau": "Network step",
  "État inconnu": "Unknown state",
  "État inconnu.": "Unknown state.",
  "Annuler": "Cancel",
  "Ouvrir": "Open",
  "Archiver": "Archive",
  "Purger": "Purge",
  "— / 05": "— / 05",
  "Aucune nouvelle sauvegarde n’est rejouée ; la clôture reprend l’état vérifié.": "No new backup is replayed; closure resumes the verified state.",
  // V24.6.5 screens
  "Votre commande": "Your order",
  "Couverture hôte": "Host coverage",
  "Couples couverts": "Covered pairs",
  "Atteint": "Met",
  "Non atteint": "Not met",
  "Constats": "Findings",
  "Aucune licence enregistrée : aucun nouvel audit n'est ouvert.": "No licence recorded: no new audit is opened.",
  "Données non disponibles": "Unavailable data",
  "Champs absents de la projection :": "Fields missing from the projection:",
  "Raison sociale": "Legal name",
  "Dirigeant": "Director",
  "Référence": "Reference",
  "Produit": "Product",
  "Activer la clé": "Activate the key",
  "Envelope ID du contrat": "Contract Envelope ID",
  "Relie la clé au contrat ; ce n'est pas un secret.": "Links the key to the contract; it is not a secret.",
  "Commande non activable :": "Order cannot be activated:",
  "L'activation démarre la licence de 365 jours et ouvre la présentation guidée.": "Activation starts the 365-day licence and opens the guided presentation.",
  "Activation confirmée sur la Clé A.": "Activation confirmed on Key A.",
  "Commande chiffrée": "Encrypted order",
  "Le mot de passe de commande est saisi dans la fenêtre sécurisée ; il n'est jamais affiché ici.": "The order password is entered in the secure window; it is never shown here.",
  "Identité": "Identity",
  "Secteur": "Sector",
  "Activité": "Activity",
  "Nom": "Name",
  "Fonction": "Role",
  "E-mail": "Email",
  "Téléphone": "Phone",
  "Organisation": "Organisation",
  "Salariés": "Employees",
  "Sites": "Sites",
  "Postes estimés": "Estimated workstations",
  "Informatique": "IT",
  "Ressenti face au risque": "Perceived risk",
  "Précision": "Detail",
  "Commande": "Order",
  "Signature": "Signature",
  "CG": "Terms",
  "La présentation guidée S01–S07 reste dans le cockpit classique jusqu'à la vague 3. Terminez-la, puis revenez ici pour D02–D07.": "The S01–S07 guided presentation remains in the historical cockpit until wave 3. Complete it, then return here for D02–D07.",
  "Activez d'abord la clé pour ouvrir la présentation.": "Activate the key first to open the presentation.",
  "Aucune commande vérifiée n'est disponible pour cette mission.": "No verified order is available for this mission.",
  "D02 · Désignation": "D02 · Designation",
  "Autre personne": "Another person",
  "Le dirigeant": "The Director",
  "D03 (périmètre) doit être complété dans l'écran Déclaration avant D04.": "D03 (scope) must be completed in the Declaration screen before D04.",
  "D04 · Code dirigeant": "D04 · Director code",
  "Le code dirigeant est créé dans la fenêtre sécurisée.": "The Director code is created in the secure window.",
  "D05 · Information du personnel": "D05 · Staff information",
  "Confirmer l'information": "Confirm the information",
  "D06 · Code auditeur": "D06 · Auditor code",
  "D06 · Remise séparée": "D06 · Separate handover",
  "Mode de remise": "Handover mode",
  "Remis à un autre auditeur": "Handed to another auditor",
  "Accès self préparé": "Self access prepared",
  "Afficher le code": "Show the code",
  "D07 · Entrée auditeur": "D07 · Auditor entry",
  "Session auditeur active.": "Auditor session active.",
  "Session": "Session",
  "Auditeur": "Auditor",
  "Connecté": "Connected",
  "Non connecté": "Not connected",
  "Expiré": "Expired",
  "Valide ou non requis": "Valid or not required",
  "Reprise": "Resume",
  "Disponible": "Available",
  "Non disponible": "Not available",
  "Renouvellement": "Renewal",
  "Renouveler le code": "Renew the code",
  "Connexion de l'auditeur": "Auditor sign-in",
  "Missions": "Missions",
  "Chemin de la Clé A": "Key A path",
  "Lister": "List",
  "Séquence": "Sequence",
  "Mission": "Mission",
  "État": "State",
  "Prochain audit": "Next audit",
  "Action": "Action",
  "Choisir": "Choose",
  "Ouvrir une mission": "Open a mission",
  "Audit": "Audit",
  "Asset": "Asset",
  "Key A ID (hex)": "Key A ID (hex)",
  "Clé B (chemin)": "Key B path",
  "Postes inclus": "Included hosts",
  "Inclure un poste": "Include a host",
  "Identifiant du poste": "Host identifier",
  "Nom d'usage": "Display name",
  "Hostname observé": "Observed hostname",
  "Identifiant matériel": "Hardware identifier",
  "Inclure le poste": "Include the host",
  "Baseline P1": "P1 baseline",
  "Poste actif": "Active host",
  "Modules revus": "Reviewed modules",
  "Marquer revu": "Mark reviewed",
  "Module revu": "Module reviewed",
  "Corriger": "Fix",
  "Plus tard": "Later",
  "Ne pas corriger": "Do not fix",
  "EC qualifiées": "Qualified ECs",
  "Vérifiées": "Verified",
  "Rollbacks": "Rollbacks",
  "Actions qualifiées": "Qualified actions",
  "1 · Proposer": "1 · Propose",
  "2 · Approuver": "2 · Approve",
  "3 · Exécuter et vérifier": "3 · Execute and verify",
  "4 · Vérifier ou rollback": "4 · Verify or rollback",
  "Proposer l'EC": "Propose the EC",
  "Exécuter et vérifier": "Execute and verify",
  "Rollback": "Rollback",
  "Rescan — comparaison avec l'audit précédent": "Rescan — comparison with the previous audit",
  "Aucun changement de parc.": "No estate changes.",
  "Garder": "Keep",
  "Lever": "Lift",
  "Gardée": "Kept",
  "Levée": "Lifted",
  "Checklist de clôture": "Closure checklist",
  "Backup B réelle TEST + clôture": "Real TEST Backup B + closure",
  "Rapport interne U11": "Internal U11 report",
  "Ouvrir le rapport interne (U11)": "Open the internal report (U11)",
  "Planifier": "Schedule",
  "Date": "Date",
  "Préparer un nouvel audit": "Prepare a new audit",
  "Audit précédent": "Previous audit",
  "Mission clôturée": "Closed mission",
  "Nouvel audit": "New audit",
  "Audit ID": "Audit ID",
  "Key A ID (existant)": "Key A ID (existing)",
  "Asset ID": "Asset ID",
  "Créer le nouvel audit": "Create the new audit",
  "Retour au suivi": "Back to follow-up",
  "Retour aux postes": "Back to hosts",
  "Voir la remédiation": "View remediation",
  "Passer à la sécurité": "Go to security",
  "Voir la carte": "View the map",
  "Voir la sécurité": "View security",
  "Passer au scan": "Go to the scan",
  "Voir le rapport": "View the report",
  "Voir le suivi": "View follow-up",
  "Revenir au cockpit classique": "Return to the historical cockpit",
  // V24.6.5 notices and remaining labels
  "Aucun profil entreprise disponible.": "No company profile available.",
  "Aucune licence enregistrée.": "No licence recorded.",
  "Aucune mission listée. Saisissez le chemin de la Clé A, puis « Lister ».": "No mission listed. Enter the Key A path, then “List”.",
  "Aucune pièce déclarée.": "No room declared.",
  "Aucun poste déclaré pour l'instant.": "No host declared yet.",
  "Aucun poste découvert ou déclaré.": "No host discovered or declared.",
  "Aucun poste inclus pour l'instant.": "No host included yet.",
  "Aucun poste inclus. Incluez un poste depuis l'écran Postes.": "No host included. Include a host from the Hosts screen.",
  "Aucun poste inclus. La remédiation exige un poste local.": "No host included. Remediation requires a local host.",
  "Aucun constat pour ce module.": "No finding for this module.",
  "Aucun constat réseau pour l'instant.": "No network finding yet.",
  "Aucune observation pour l'instant.": "No observation yet.",
  "Aucune liste de cibles importée.": "No target list imported.",
  "Aucune gate de clôture calculée pour l'instant.": "No closure gate computed yet.",
  "Aucune EC qualifiée n'est disponible sur ce build ou ce poste. La proposition est désactivée.": "No qualified EC is available on this build or host. Proposal is disabled.",
  "Aucun rejeu automatique après une incertitude. Toute EC non vérifiée reste un constat ouvert.": "No automatic replay after uncertainty. Any unverified EC remains an open finding.",
  "Aucune explication disponible.": "No explanation available.",
  "Aucune projection disponible": "No projection available",
  "Aucune mission n'est ouverte. Choisissez une mission dans la liste ou créez-en une dans le cockpit classique.": "No mission is open. Choose a mission from the list or create one in the historical cockpit.",
  "Aucune licence n'est encore enregistrée. L'activation de la clé démarrera la licence de 365 jours.": "No licence is recorded yet. Key activation will start the 365-day licence.",
  "Aucun PDF clair ni impression navigateur n'est produit en PRODUCTION.": "No clear PDF or browser printing is produced in PRODUCTION.",
  "Aucun audit clôturé : le nouvel audit ne peut pas encore être créé.": "No closed audit: the new audit cannot be created yet.",
  "Aucun paquet actif avant l'approbation du plan de découverte. R20 reste une sonde active séparée.": "No active packet before the discovery plan is approved. R20 remains a separate active probe.",
  "Aucun paquet actif avant l'approbation explicite du plan de découverte.": "No active packet before the discovery plan is explicitly approved.",
  "Un nouvel audit exige une licence ACTIVE.": "A new audit requires an ACTIVE licence.",
  "Un nouvel audit exige l'audit précédent clôturé, une licence ACTIVE et la séquence suivante. Le rescan comparatif reste à brancher.": "A new audit requires the previous audit closed, an ACTIVE licence and the next sequence. Comparative rescan remains to be wired.",
  "La licence ne permet plus de nouvel audit.": "The licence no longer allows a new audit.",
  "Le téléchargement de l'audit complet reste possible avec le code dirigeant. Il sera branché en vague 2.": "The full audit can still be downloaded with the Director code. It will be wired in wave 2.",
  "Mission clôturée en lecture seule.": "Mission closed read-only.",
  "Réconciliation requise avant toute nouvelle opération de clôture.": "Reconciliation required before any new closure operation.",
  "Remise séparée du secret": "Separate secret remittance",
  "Le secret est masqué. La révélation est bornée à 60 secondes.": "The secret is masked. Revelation is limited to 60 seconds.",
  "Le lecteur U11 sera disponible après publication vérifiée par relecture.": "The U11 reader will be available after verified readback publication.",
  "Le rapport n'est pas encore préparé. Préparez-le depuis l'écran Clôture.": "The report is not prepared yet. Prepare it from the Closure screen.",
  "Le plan est préparé. Vérifiez l'aperçu exact puis confirmez la publication.": "The plan is prepared. Check the exact preview, then confirm publication.",
  "Le brouillon est prêt. Toute modification change le digest et impose une nouvelle préparation.": "The draft is ready. Any change alters the digest and requires a new preparation.",
  "La sauvegarde B est vérifiée. La clôture reprend l'état vérifié.": "Backup B is verified. Closure resumes the verified state.",
  "La date du prochain audit sera enregistrée dans le registre v3 à la clôture (vague 6).": "The next audit date will be recorded in the v3 registry at closure (wave 6).",
  "La date du prochain audit doit tomber dans les trois mois.": "The next audit date must fall within three months.",
  "La date du prochain audit doit être future.": "The next audit date must be in the future.",
  "La date est enregistrée dans le registre v3 et doit tomber au plus tard à trois mois.": "The date is recorded in the v3 registry and must fall within three months at the latest.",
  "Sélectionnez une mission.": "Select a mission.",
  "Date du prochain audit requise.": "Next audit date required.",
  "Identifiants 32 hexadécimaux, Clé A, Clé B, Envelope ID et audit précédent requis.": "32-hex identifiers, Key A, Key B, Envelope ID and previous audit required.",
  "Identifiant 32 hexadécimal, nom, hostname et identifiant matériel requis.": "32-hex identifier, name, hostname and hardware identifier required.",
  "Phrase secrète de sauvegarde": "Backup passphrase",
  "Passer à l'activation": "Go to activation",
  "Voir la commande": "View the order",
  "Voir les missions": "View missions",
  "Retour à la clôture": "Back to closure",
  "Aller à la connexion": "Go to sign-in",
  "Désigner l'auditeur": "Designate the auditor",
  "Fenêtre sécurisée indisponible : aucun code n'est saisi dans la page.": "Secure window unavailable: no code is entered in the page.",
  "Fenêtre de remise indisponible : le code n'est jamais affiché dans la page.": "Handover window unavailable: the code is never shown in the page.",
  "La carte compare le déclaré et l'observé. Une observation ne crée aucune inclusion automatique.": "The map compares declared and observed. An observation never creates automatic inclusion.",
  "D03 fige le périmètre. Le BYOD est exclu par défaut et une observation ne crée aucune inclusion automatique.": "D03 freezes the scope. BYOD is excluded by default and an observation never creates automatic inclusion.",
  "D02, D04, D05, D06 et D07 suivent l'ordre strict. Les codes passent par la fenêtre sécurisée, jamais par la page.": "D02, D04, D05, D06 and D07 follow the strict order. Codes go through the secure window, never the page.",
  "Chaque poste est audité localement, l'un après l'autre. La clé ne réalise aucun audit distant.": "Each host is audited locally, one after another. The key performs no remote audit.",
  "La clôture exige la couverture, les gates et une validation dirigeant. La date du prochain audit sera enregistrée dans le registre v3.": "Closure requires coverage, gates and Director validation. The next audit date will be recorded in the v3 registry.",
  "Les constats réseau sont en lecture seule. Les corrections passent par les décisions et les EC qualifiées.": "Network findings are read-only. Corrections go through decisions and qualified ECs.",
  "Les informations viennent de la commande V2 et sont en lecture seule. Elles ne modifient aucun verdict.": "Information comes from the V2 order and is read-only. It never changes a verdict.",
  "Le suivi affiche la licence, la séquence et la date du prochain audit. Un audit en retard est signalé sans prolonger la licence.": "Follow-up shows the licence, sequence and next audit date. A late audit is flagged without extending the licence.",
  "Le registre affiche un statut non autoritaire. La licence et le snapshot de mission font foi.": "The registry shows a non-authoritative status. The licence and mission snapshot are authoritative.",
  "Une EC se propose, s'approuve, s'exécute puis se vérifie par relecture indépendante. Le rollback est disponible après application.": "An EC is proposed, approved, executed and verified by independent readback. Rollback is available after application.",
  "Vérifiez le récapitulatif de la commande et l'état de la licence. Aucun code ni secret n'est affiché ici.": "Check the order recap and licence state. No code or secret is shown here.",
  "La licence est expirée ou le temps n'est pas qualifié. Aucun nouvel audit ne peut démarrer ; l'audit existant reste consultable.": "The licence is expired or time is unqualified. No new audit can start; the existing audit remains readable.",
  "Le code auditeur ouvre une session de 72 h. Il ne déverrouille pas le verrou d'inactivité de 10 minutes.": "The Auditor code opens a 72-hour session. It does not unlock the 10-minute inactivity lock.",
  "Code auditeur expiré ou perdu : un nouveau code exige une reprise de la session dirigeant.": "Auditor code expired or lost: a new code requires resuming the Director session.",
  "Confirmez que l'information signée du personnel a été remise avant de générer le code auditeur.": "Confirm the signed staff information was handed over before generating the Auditor code.",
  "Désignation de l'auditeur": "Auditor designation",
  "Le code 72 h est généré à partir du code dirigeant.": "The 72-hour code is generated from the Director code.",
  "Le code auditeur est saisi dans la fenêtre sécurisée.": "The Auditor code is entered in the secure window.",
  "Le code est expiré ou perdu. Le renouvellement exige le code dirigeant.": "The code is expired or lost. Renewal requires the Director code.",
  "Le parcours réseau et postes est disponible dans les écrans Déclaration, Scan, Carte et Sécurité.": "The network and host path is available in the Declaration, Scan, Map and Security screens.",
  "Session auditeur active. Le parcours réseau est disponible en vague 3.": "Auditor session active. The network path is available in wave 3.",
  "La proposition est liée au digest de pré-état et ne s'exécute jamais en un clic.": "The proposal is bound to the pre-state digest and never executes in one click.",
  "La qualification du build ou le helper privilégié n'est pas disponible : l'exécution sera refusée.": "Build qualification or the privileged helper is unavailable: execution will be refused.",
  "La baseline initiale doit être close avant toute EC. Elle n'est jamais écrasée par les corrections.": "The initial baseline must be closed before any EC. It is never overwritten by corrections.",
  "Le poste est audité localement, sur la machine où la clé est branchée. Aucun audit distant.": "The host is audited locally, on the machine where the key is plugged in. No remote audit.",
  "L'approbation est à usage unique et liée à la proposition affichée.": "Approval is single-use and bound to the displayed proposal.",
  "L'exécution est suivie d'une relecture indépendante. Un code retour seul ne vaut pas succès.": "Execution is followed by independent readback. A return code alone is not success.",
  "P1 : la baseline du poste doit être close avant de proposer une EC. Terminez la baseline dans l'écran Poste.": "P1: the host baseline must be closed before proposing an EC. Complete the baseline in the Host screen.",
  "Le périmètre est déclaré avant toute observation. Le BYOD est exclu par défaut.": "Scope is declared before any observation. BYOD is excluded by default.",
  "128 actifs maximum, 256 Kio. La copie est conservée sous Clé A/imports avant lecture.": "128 assets maximum, 256 KiB. The copy is kept under Key A/imports before reading.",
  "D03 confirmé : le périmètre est figé pour cette mission.": "D03 confirmed: the scope is frozen for this mission.",
  "R20 est une sonde active distincte du plan de découverte. Elle exige une approbation explicite par adresse.": "R20 is a separate active probe from the discovery plan. It requires explicit approval per address.",
  "Voie poste seul : la couverture réseau est déclarée incomplète et ne compense jamais la couverture hôte.": "Host-only path: network coverage is declared incomplete and never compensates host coverage.",
  "Lancer le scan": "Run the scan",
  "Continuer le scan": "Continue the scan",
  "Confirmer les cibles cochées": "Confirm selected targets",
  "Poursuivre en poste seul (réserve)": "Continue host-only (reserve)",
  "Plan de découverte": "Discovery plan",
  "Plan approuvé": "Plan approved",
  "Plan non approuvé": "Plan not approved",
  "Cibles observées": "Observed targets",
  "Votre parc": "Your estate",
  "Actions sur le parc": "Estate actions",
  "Nouvelle pièce": "New room",
  "Nom de la pièce": "Room name",
  "Ajouter la pièce": "Add room",
  "Nom du poste": "Host name",
  "Numéro de série": "Serial number",
  "Ajouter le poste": "Add host",
  "Synchroniser le parc": "Sync estate",
  "Poste à modifier": "Host to edit",
  "Pièce cible": "Target room",
  "Nouveau libellé": "New label",
  "Motif d'exclusion": "Exclusion reason",
  "Confirmer": "Confirm",
  "Synchroniser": "Sync",
  "Renommer": "Rename",
  "Déplacer": "Move",
  "Exclure": "Exclude",
  "Déclarer le parc": "Declare the estate",
  "Contradiction de périmètre": "Scope contradiction",
  "Inclure des appareils personnels": "Include personal devices",
  "Fichier TOML": "TOML file",
  "Liste de cibles": "Target list",
  "Constats réseau": "Network findings",
  "R20 · sonde active séparée": "R20 · separate active probe",
  "Sonder R20": "Probe R20",
  "Adresse cible": "Target address",
  "Défavorables prouvés": "Proven unfavorable",
  "Couples hôte couverts": "Covered host pairs",
  "Intégrité du périmètre": "Scope integrity",
  "Valide": "Valid",
  "Invalide": "Invalid",
  "Profil": "Profile",
  "Clôturée le": "Closed on",
  "Conservation": "Retention",
  "Réserves": "Reserves",
  "Aucune": "None",
  "Gate": "Gate",
  "Statut": "Status",
  "Détail": "Detail",
  "Paquet T1.1 — axes de lecture": "T1.1 package — reader axes",
  "Intégrité": "Integrity",
  "Confiance": "Trust",
  "Temps": "Time",
  "Fraîcheur": "Freshness",
  "Divulgation": "Disclosure",
  "Destinataire": "Recipient",
  "Chiffrement": "Encryption",
  "Backup B et clôture": "Backup B and closure",
  "Livrables": "Deliverables",
  "Validation dirigeant": "Director validation",
  "Rapport": "Report",
  "Couverture et état": "Coverage and state",
  "Clôture": "Closure",
  "Étape": "Step",
  "En retard": "Late",
  "Clôturé": "Closed",
  "Mission à planifier": "Mission to schedule",
  "Date du prochain audit": "Next audit date",
  "Séquence attendue": "Expected sequence",
  "Retard": "Late",
  // V24.6.5 remaining placeholders and labels
  "32 caractères hexadécimaux": "32 hexadecimal characters",
  "32 hexadécimaux": "32 hexadecimal characters",
  "Accès restreints": "Restricted access",
  "Alfred explique le cadre et les limites. Il ne décide jamais et n'accède ni au shell, ni au réseau, ni aux secrets.": "Alfred explains the framework and limits. It never decides and has no access to the shell, network or secrets.",
  "Appliquée": "Applied",
  "Approuvée": "Approved",
  "Exécutée": "Executed",
  "Chiffrement et démarrage": "Encryption and boot",
  "Comptes et accès": "Accounts and access",
  "Médias et fuites": "Media and leaks",
  "Système et mises à jour": "System and updates",
  "Choisissez une mission dans la liste, puis complétez les champs.": "Choose a mission from the list, then complete the fields.",
  "Choisissez une mission et complétez le chemin de la Clé A, Key A ID, Clé B et Envelope ID.": "Choose a mission and complete the Key A path, Key A ID, Key B and Envelope ID.",
  "Clé B": "Key B",
  "Code de remédiation": "Remediation code",
  "Confirmée": "Confirmed",
  "Contrôle": "Control",
  "Contrôles": "Controls",
  "D03 · Périmètre": "D03 · Scope",
  "Défavorable": "Unfavorable",
  "Grâce de 15 jours": "15-day grace",
  "Irrégversible": "Irreversible",
  "L'Envelope ID relie la clé au contrat. Il n'authentifie pas personnellement le dirigeant et ne sert jamais de clé de déchiffrement.": "The Envelope ID links the key to the contract. It does not personally authenticate the Director and is never used as a decryption key.",
  "La baseline initiale n'est jamais écrasée. Les décisions sont tracées et les EC restent en quatre étapes.": "The initial baseline is never overwritten. Decisions are traced and ECs remain in four steps.",
  "Le registre attribue la séquence suivante et conserve le lien vers l'audit précédent.": "The registry assigns the next sequence and keeps the link to the previous audit.",
  "Le rescan comparatif et les exclusions keep/lift apparaîtront dans la carte du nouvel audit après le scan.": "Comparative rescan and keep/lift exclusions will appear in the new audit map after the scan.",
  "Le rescan comparatif et les exclusions keep/lift sont affichés dans la carte du nouvel audit après le scan.": "Comparative rescan and keep/lift exclusions are shown in the new audit map after the scan.",
  "Le seuil 70 % porte sur les couples (poste inclus, contrôle applicable), sans compensation réseau.": "The 70% threshold applies to (included host, applicable control) pairs, with no network compensation.",
  "Licence expirée": "Licence expired",
  "Nom de règle (si requis)": "Rule name (if required)",
  "Pièce": "Room",
  "Pièce du poste": "Host room",
  "Priorité": "Priority",
  "Remédiation": "Remediation",
  "Preuve": "Proof",
  "Aucun historique EC pour cette session.": "No EC history for this session.",
  "Règle": "Rule",
  "Réel (TEST)": "Real (TEST)",
  "Réversible": "Reversible",
  "Série (facultatif)": "Serial (optional)",
  "Temps non qualifié": "Time unavailable",
  "Téléchargement": "Download",
  "La présentation guidée S01–S07 reste dans le cockpit classique ; elle n'est pas encore portée dans la nouvelle UI. Terminez-la, puis revenez ici pour D02–D07.": "The S01–S07 guided presentation remains in the historical cockpit; it is not yet ported to the new UI. Complete it, then return here for D02–D07.",
  "Le parcours réseau est disponible dans les écrans Déclaration, Scan, Carte et Sécurité.": "The network path is available in the Declaration, Scan, Map and Security screens.",
  "Disponible avec le code dirigeant via U11": "Available with the Director code via U11",
  "Le rapport clôturé reste accessible via U11 avec le code dirigeant. Aucun PDF clair n'est produit.": "The closed report remains accessible via U11 with the Director code. No clear PDF is produced.",
  "Un nouvel audit exige l'audit précédent clôturé, une licence ACTIVE et la séquence suivante. Le rescan comparatif apparaîtra dans la carte après le scan.": "A new audit requires the previous audit closed, an ACTIVE licence and the next sequence. Comparative rescan will appear in the map after the scan.",
  "V25 · 16 écrans et licence": "V25 · 16 screens and licence",
  "Présentation guidée S01–S07": "Guided presentation S01–S07",
  "Parcours pédagogique sans effet métier. Un brouillon de mode ne remplace jamais le mode confirmé.":
    "Educational path with no business effect. A draft mode never replaces the confirmed mode.",
  "Mode d'accompagnement": "Accompaniment mode",
  "Mode confirmé : aucun": "Confirmed mode: none",
  "Pause sûre": "Safe pause",
  "Reprendre la mission": "Resume mission",
  "Plages réseau autorisées (CIDR)": "Authorized network ranges (CIDR)",
  "Une plage par ligne, maximum 16. Exemples : 192.168.1.0/24, 10.0.0.0/8.":
    "One range per line, maximum 16. Examples: 192.168.1.0/24, 10.0.0.0/8.",
  "Déclarez au moins une plage réseau privée (CIDR).":
    "Declare at least one private network range (CIDR).",
  "Maximum 16 plages réseau autorisées.": "Maximum 16 authorized network ranges.",
  "Le périmètre est déclaré avant toute observation. Le BYOD est exclu par défaut. Les plages autorisées doivent être privées (RFC1918 ou lien local).":
    "The scope is declared before any observation. BYOD is excluded by default. Authorized ranges must be private (RFC1918 or link-local).",
  "Type d'appareil": "Device type",
  "Type d’appareil": "Device type",
  "Je ne sais pas": "I don't know",
  "Poste de travail": "Workstation",
  "Ordinateur portable": "Laptop",
  "Serveur": "Server",
  "NAS / stockage": "NAS / storage",
  "Équipement réseau": "Network equipment",
  "Mobile": "Mobile",
  "Objet connecté": "IoT device",
  "Comparaison déclaré / découvert": "Declared / discovered comparison",
  "Demander l’accord R20": "Request R20 approval",
  "R20 exige le mode réseau réel ; la sonde est désactivée en mode simulé.":
    "R20 requires real network mode; the probe is disabled in simulated mode.",
  "Aucun accord R20 en attente.": "No pending R20 approval.",
  "Adresse cible requise pour demander l’accord R20.":
    "Target address required to request R20 approval.",
  "Aucune observation R19 pour l'instant. Lancez la découverte puis synchronisez le parc.":
    "No R19 observation yet. Run discovery then synchronize the estate.",
  "Actions manuelles (AM)": "Manual actions (AM)",
  "Déclarer faite à la main": "Declare done manually",
  "Recontrôler": "Recontrol",
  "La date du prochain audit se planifie dans l'écran Suivi.": "The next audit date is scheduled in the Follow-up screen.",
  "Restaurer un volume": "Restore a volume",
  "Changer la phrase du volume": "Change the volume passphrase",
  "Restaurer le volume": "Restore volume",
  "Changer la phrase": "Change passphrase",
  "Code de récupération": "Recovery code",
  "Nouvelle phrase": "New passphrase",
  "La restauration exige le kit volume_recovery.aakr et le code de récupération généré à la première initialisation. Le code et la nouvelle phrase sont saisis dans SECRET_UI.":
    "Restoration requires the volume_recovery.aakr kit and the recovery code generated at first initialization. The code and new passphrase are entered in SECRET_UI.",
  "La rotation conserve la même clé maître : la licence, K_time et la graine d'organisation restent valides. L'ancienne et la nouvelle phrase sont saisies dans SECRET_UI.":
    "Rotation preserves the same master key: the licence, K_time and organisation seed remain valid. The old and new passphrases are entered in SECRET_UI.",
  "Remplacer une enveloppe volume existante": "Replace an existing volume envelope",
  "La date du prochain audit": "Next audit date",
  "Historique détaillé des actions de remédiation : UNAVAILABLE (non exposé par le backend ; les compteurs vérifiés/rollbacks restent affichés).":
    "Detailed remediation history: UNAVAILABLE (not exposed by the backend; verified/rollback counters remain displayed).",
  "Coordonnées, étage, ton et nombre d'alertes par pièce : UNAVAILABLE (non exposés par le backend).":
    "Room coordinates, floor, tone and alert count: UNAVAILABLE (not exposed by the backend).",
  "Disposition de la pièce : coordonnées, étage, ton et alertes sont déclarés par l'opérateur, jamais calculés par l'UI.":
    "Room layout: coordinates, floor, tone and alerts are declared by the operator, never computed by the UI.",
  "Enregistrer la disposition": "Save layout",
  "Ton (1–3)": "Tone (1–3)",
  "Alertes": "Alerts",
  "Coordonnées": "Coordinates",
  "Étage": "Floor",
  "Ton": "Tone",
  "Vérifiée": "Verified",
  "Vérifier la confirmation": "Check confirmation",
  "Le code n'est pas encore confirmé dans la fenêtre SECRET_UI.":
    "The code has not been confirmed in the SECRET_UI window.",
  "Collecte non élevée : les contrôles qui exigent les droits administrateur resteront UNAVAILABLE/PARTIAL. Relancez l'application avec les droits adaptés pour une couverture complète.":
    "Non-elevated collection: controls requiring administrator rights remain UNAVAILABLE/PARTIAL. Relaunch the application with the appropriate rights for full coverage.",
};

const normalized = new Map<string, string>();
for (const [fr, en] of Object.entries(messages)) {
  normalized.set(normalize(fr), en);
}

function normalize(value: string): string {
  return value.replaceAll("’", "'").replaceAll("—", "-").trim();
}

const patterns: Array<{ regex: RegExp; replace: (match: RegExpMatchArray) => string }> = [
  {
    regex: /^Volume cible : (.+)$/,
    replace: (match) => `Target volume: ${match[1]}`
  },
  {
    regex: /^Couverture (\d+)\/(\d+) · seuil (atteint|non atteint)$/,
    replace: (match) =>
      `Coverage ${match[1]}/${match[2]} · threshold ${match[3] === "atteint" ? "met" : "not met"}`
  },
  {
    regex: /^(\d+) \/ (\d+) · (≥ 70 %|< 70 %)$/,
    replace: (match) => `${match[1]} / ${match[2]} · ${match[3] === "≥ 70 %" ? "≥ 70%" : "< 70%"}`
  },
  {
    regex: /^Baseline poste close : couverture (\d+)\/(\d+) \(seuil 70 % atteint\)\.$/,
    replace: (match) => `Host baseline closed: coverage ${match[1]}/${match[2]} (70% threshold met).`
  },
  {
    regex: /^Baseline poste close : couverture (\d+)\/(\d+) sous le seuil 70 % — rapport en vue de progression uniquement\.$/,
    replace: (match) =>
      `Host baseline closed: coverage ${match[1]}/${match[2]} below the 70% threshold — progress view only.`
  },
  {
    regex: /^Session de remise active : (\d+) s restantes\.$/,
    replace: (match) => `Remittance session active: ${match[1]} s remaining.`
  },
  {
    regex: /^Fenêtre : (\d+) s$/,
    replace: (match) => `Window: ${match[1]} s`
  },
  {
    regex: /^T1\.1 · intégrité=(.+) · identité=(.+) · confiance=(.+) · temps=(.+) · fraîcheur=(.+) · divulgation=(.+)$/,
    replace: (match) =>
      `T1.1 · integrity=${match[1]} · identity=${match[2]} · trust=${match[3]} · time=${match[4]} · freshness=${match[5]} · disclosure=${match[6]}`
  },
  {
    regex: /^Remise TEST locale : (.+), (\d+) fichier\(s\)\.$/,
    replace: (match) => `Local TEST delivery: ${match[1]}, ${match[2]} file(s).`
  },
  {
    regex: /^Déclaration H26 · (.+) · DÉCLARATIF_SANS_VERDICT$/,
    replace: (match) => `H26 declaration · ${match[1]} · DECLARATIVE_NO_VERDICT`
  },
  {
    regex: /^Clôturée · (\d+)\/(\d+) gates$/,
    replace: (match) => `Closed · ${match[1]}/${match[2]} gates`
  },
  {
    regex: /^([A-Z_]+) \/ ([A-Z_]+) · (\d+)\/(\d+) gates$/,
    replace: (match) => `${match[1]} / ${match[2]} · ${match[3]}/${match[4]} gates`
  },
  {
    regex: /^Session de secret terminée \((.+)\) ; buffer détruit\.$/,
    replace: (match) => `Secret session ended (${match[1]}); buffer destroyed.`
  },
  {
    regex: /^Séquence attendue : (\d+)\.$/,
    replace: (match) => `Expected sequence: ${match[1]}.`
  },
  {
    regex: /^D02 enregistré \((.+)\)\.$/,
    replace: (match) => `D02 recorded (${match[1]}).`
  },
  {
    regex: /^(\d+) jours$/,
    replace: (match) => `${match[1]} days`
  },
  {
    regex: /^Action : (.+)$/,
    replace: (match) => `Action: ${match[1]}`
  },
  {
    regex: /^Champs absents de la projection : (.+)\.$/,
    replace: (match) => `Fields missing from the projection: ${match[1]}.`
  },
  {
    regex: /^Réserves explicites : (.+)\.$/,
    replace: (match) => `Explicit reserves: ${match[1]}.`
  },
  {
    regex: /^EC appliquée\. Vérifications indépendantes : (\d+)\.$/,
    replace: (match) => `EC applied. Independent verifications: ${match[1]}.`
  },
  {
    regex: /^Remise TEST : (.+) \((\d+) fichier\(s\)\)\.$/,
    replace: (match) => `Local TEST delivery: ${match[1]} (${match[2]} file(s)).`
  },
  {
    regex: /^État Stage 8 : (.+)\.$/,
    replace: (match) => `Stage 8 state: ${match[1]}.`
  },
  {
    regex: /^(\d+) contrôles$/,
    replace: (match) => `${match[1]} controls`
  },
  {
    regex: /^(\d+)\/(\d+) couples$/,
    replace: (match) => `${match[1]}/${match[2]} pairs`
  }
];

export function translate(value: string): string {
  const exact = normalized.get(normalize(value));
  if (exact) {
    return exact;
  }
  for (const pattern of patterns) {
    const match = value.match(pattern.regex);
    if (match) {
      return pattern.replace(match);
    }
  }
  return value;
}

let currentLanguage: Language = (() => {
  try {
    return localStorage.getItem(STORAGE_KEY) === "en" ? "en" : "fr";
  } catch {
    return "fr";
  }
})();

/** Language-aware translation for UI call sites. */
export function t(value: string): string {
  return getLanguage() === "en" ? translate(value) : value;
}

export function getLanguage(): Language {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    if (stored === "en" || stored === "fr") {
      currentLanguage = stored;
    }
  } catch {
    // Keep the in-memory choice when storage is unavailable.
  }
  return currentLanguage;
}

const originalText = new WeakMap<Text, string>();
const originalAttributes = new WeakMap<Element, Map<string, string>>();

function translateTextNode(node: Text, language: Language): void {
  const current = node.textContent ?? "";
  const trimmed = current.trim();
  if (!trimmed) {
    return;
  }
  if (!originalText.has(node)) {
    originalText.set(node, current);
  }
  const source = originalText.get(node) ?? current;
  if (language === "fr") {
    if (current !== source) {
      node.textContent = source;
    }
    return;
  }
  const translated = translate(source.trim());
  if (translated === source.trim()) {
    return;
  }
  const leading = source.match(/^\s*/)?.[0] ?? "";
  const trailing = source.match(/\s*$/)?.[0] ?? "";
  node.textContent = `${leading}${translated}${trailing}`;
}

function translateAttributes(element: Element, language: Language): void {
  for (const attribute of ["title", "placeholder", "aria-label"]) {
    const current = element.getAttribute(attribute);
    if (!current) {
      continue;
    }
    let saved = originalAttributes.get(element);
    if (!saved) {
      saved = new Map();
      originalAttributes.set(element, saved);
    }
    if (!saved.has(attribute)) {
      saved.set(attribute, current);
    }
    const source = saved.get(attribute) ?? current;
    element.setAttribute(attribute, language === "fr" ? source : translate(source));
  }
}

export function translateDocument(root: ParentNode = document): void {
  const language = getLanguage();
  document.documentElement.lang = language;
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const textNodes: Text[] = [];
  while (walker.nextNode()) {
    textNodes.push(walker.currentNode as Text);
  }
  for (const node of textNodes) {
    const parent = node.parentElement;
    if (
      parent &&
      (["SCRIPT", "STYLE", "CODE", "PRE"].includes(parent.tagName) ||
        parent.closest("[data-no-i18n]") !== null)
    ) {
      continue;
    }
    translateTextNode(node, language);
  }
  const elements = root instanceof Element ? [root, ...root.querySelectorAll("*")] : [...(root as Document).querySelectorAll("*")];
  for (const element of elements) {
    if (element.closest("[data-no-i18n]") === null) {
      translateAttributes(element, language);
    }
  }
}

export function setLanguage(language: Language): void {
  currentLanguage = language;
  try {
    localStorage.setItem(STORAGE_KEY, language);
  } catch {
    // Storage may be unavailable; the in-memory language still applies.
  }
  translateDocument();
}

export function initLanguageSelector(
  selector: HTMLSelectElement,
  onChange?: (language: Language) => void
): void {
  selector.value = getLanguage();
  selector.addEventListener("change", () => {
    const language: Language = selector.value === "en" ? "en" : "fr";
    setLanguage(language);
    onChange?.(language);
  });
  translateDocument();
}
