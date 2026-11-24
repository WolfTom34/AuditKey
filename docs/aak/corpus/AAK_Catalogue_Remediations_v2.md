# Référentiel consolidé des remédiations V1
## Spécifications, raccordements et plan de qualification

Édition de consolidation : 28 octobre 2026. Cette édition ne crée pas une nouvelle version approuvée du produit.
Projet : Audit Sécurité / Alliance Audit Key / Alfred.
Statut : document de consolidation à relire ; les statuts d’approbation propres aux sources sont conservés.

## Notice de lecture et autorité des sources

Le catalogue final F constitue la base fonctionnelle. Les compléments C, R et T du 27 octobre à 12 h 50 apportent P1–P3 sans changer les 27 actions ni leur classement. Le plan Q reste proposé pour approbation. De l’ancienne version A, seul le passage structurant sur les conditions de passage AM vers EC est repris ; son classement proposé, son ancien schéma et son ancien routage ne sont pas réintroduits.

Les confirmations utilisateur citées sont celles rapportées par les documents sources : leur historique original n’a pas été vérifié indépendamment. Aucun test n’est déclaré exécuté, aucun adaptateur nouvellement qualifié et aucune nouvelle décision produit introduite.

Les renvois aux sections 12, 13–14 et 18–19 du pseudo-code général désignent le document hôte externe, pas les numéros du présent référentiel. Les numéros locaux des deux documents de base sont conservés et doivent être lus avec leur partie. Les modèles de données complémentaires ne constituent pas une décision définitive de stockage.

Périmètre de complétude : contenu des six fichiers reçus. L’orchestration générale, les références d’authentification, le catalogue R/H et les contrats de stockage/reprise ne sont pas reconstruits. Les mentions des sources à une « dernière version complète » ne prouvent pas que toutes les versions historiques ont été fournies.

Les méthodes système et références publiques sont conservées comme informations issues des sources, non comme méthodes nouvellement vérifiées. Les anciens repères web du catalogue sont signalés comme non résolus ; aucune vérification publique nouvelle n’est revendiquée.

## Organisation

- Partie I : catalogue final enrichi des règles P1–P3, du schéma complémentaire et d’une clarification historique.
- Partie II : raccordements à l’orchestration, projection de suivi et rapport.
- Partie III : plan de qualification complet et complément de 18 tests.
- Partie IV : provenance, contrôles et points de vigilance.

# Partie I — Catalogue et contrats des remédiations

Source de base : F. Les sections ajoutées indiquent leur provenance.

## 1. Objet, statut et intégration

Ce document formalise le périmètre approuvé des 27 remédiations, leurs modes d’intervention, les six fiches EC, les parcours AM/HV1 et le pseudo-code de contrôle. Il remplace les listes candidates précédentes et complète les sections 18–19 du pseudo-code général. Il ne remplace pas le document complet d’orchestration.

Le classement et M1 à M8 ont été confirmés le 27 octobre 2026 à 12 h 22 ; A1 à A7 et la récupération du code dirigeant ont été confirmés le 22 octobre. Aucun classement n’est encore « proposé » dans cette version.

Statut : périmètre fonctionnel final et contrats normatifs rédigés. Ce n’est ni une implémentation ni une qualification multi-OS. Un adaptateur sans preuve de qualification reste inexécutable. Les méthodes exactes non vérifiées ne sont pas inventées pour donner une apparence de complétude : leur registre technique est explicite en section 13.

## 2. Principes et frontière zéro installation

Zéro installation persistante de composant d’audit sur le poste. Aucun fichier de travail ou résidu applicatif volontairement laissé par le produit hors des emplacements autorisés. Les seules modifications persistantes recherchées sont celles explicitement approuvées pour la remédiation. Les traces normales du système sont respectées ; leur absence n’est pas garantie et aucun journal de sécurité n’est effacé pour rendre l’intervention invisible.

- Outils/API natifs existants ou composants exécutés depuis la clé ; aucun agent, pilote ou service d’audit installé sur le poste.
- Pas de téléchargement ni d’accès Internet requis par une opération exécutée pendant l’audit.
- Dossier d’audit, états avant/après et preuves conservés sur la clé selon la politique de protection du dossier.
- Les changements des paramètres du poste sont volontaires et persistants lorsqu’ils constituent la correction approuvée ; ils ne sont pas des résidus à effacer.
- Les opérations AM de maintenance nécessitant installation, mise à jour ou connexion sont explicitement planifiées hors mission isolée. Le produit n’affirme pas qu’elles respectent le zéro installation pendant l’audit.
- Aucune suppression d’historique, désactivation d’audit système ou altération de la télémétrie de sécurité pour dissimuler l’intervention.

## 3. Modes d’intervention et autorité

| Mode | Définition | Exécutant de la modification |
|---|---|---|
| EC | Exécution accompagnée et confirmée ; explication complète puis consentement exact | Contrôleur indépendant non IA, via adaptateur catalogué qualifié |
| AM | Accompagnement manuel ; procédure expliquée et résultat tracé | Auditeur ou administrateur avec ses outils ; aucune modification par le produit |
| HV1 | Aucun mécanisme d’exécution fourni en V1 ; recommandation possible | Hors du périmètre d’exécution du produit |

Alfred explique, prépare une proposition structurée et restitue le résultat. Il ne reçoit aucun droit direct de shell, élévation, signature ou purge. « Alfred applique » est une formulation d’interface pour une exécution contrôlée, pas une autonomie d’action du modèle.

Une disponibilité EC sur un OS ne vaut pas qualification sur les autres. Une action indisponible affiche explicitement une alternative AM ; elle n’est pas exécutée par une commande improvisée. Aucun reclassement vers EC n’est déduit d’un accord général de l’auditeur.

## 4. Règles communes validées

| Réf. | Exigence |
|---|---|
| M1 | La confirmation technique de l’auditeur reste dans le mandat du dirigeant ; elle ne l’élargit pas. |
| M2 | Pas de contournement local d’une politique centrale ; intervention AM par administrateur compétent. |
| M3 | EC possible par OS qualifié, AM sur les autres ; disponibilité visible avant confirmation. |
| M4 | Retour arrière complet/limité/impossible annoncé ; consentement initial explicite ou nouvelle confirmation, jamais silencieux. |
| M5 | Sans vérification concluante, pas de statut corrigé ; pas de répétition automatique de la modification. |
| M6 | Cible, paramètres, version ou état préalable déterminant changé : confirmation invalidée. |
| M7 | Aucun redémarrage automatique ; vérification différée après redémarrage si nécessaire. |
| M8 | Réalisation manuelle déclarée distincte d’une correction techniquement vérifiée. |

### Raccordement A1 à A7

- A1 : expiration du code auditeur interdit les nouveaux lancements ; collecte lecture seule autorisée déjà en cours terminable dans ses bornes ; délégation à renouveler.
- A2 : révocation immédiate du code et confirmations en attente, blocage des lancements et verrouillage de session, état conservé.
- A3 : 10 minutes d’inactivité utilisateur verrouillent ; activité automatique sans remise à zéro ; collecte déjà lancée terminable, pas de nouvelle opération.
- A4 : déverrouillage par dirigeant ne renouvelle pas une délégation expirée/révoquée.
- A5 : élévation réservée à l’auditeur et limitée à l’opération ; aucun secret administrateur conservé ni processus privilégié volontairement maintenu.
- A6 : purge distincte du catalogue, réservée au dirigeant avec réauthentification et confirmation précise des supports/dossier.
- A7 : perte d’autorisation pendant modification → arrêt sûr propre à l’action, vérification, revue avant reprise ; aucun arrêt brutal imposé ni rejeu automatique.

## 4 bis. Règles complémentaires P1–P3

Source : C, registre des décisions applicables.

### P1 — Moment d’intervention

Une remédiation peut être exécutée après la clôture de la collecte initiale de la cible, sans attendre la fin de tout l’audit. Les preuves initiales sont persistées ; les lacunes et contrôles non réalisés sont explicites ; aucune opération incompatible n’est en cours. Toutes les préconditions de l’action restent obligatoires : une collecte lacunaire ne dispense pas d’une preuve nécessaire à la correction.

Les six EC actuelles visent uniquement le poste local explicitement identifié. Un constat réseau n’accorde aucun droit de modification distante. Cette autorisation s’exerce avant validation finale du rapport ; une intervention ultérieure relève d’un contexte de suivi distinct, sans réouverture silencieuse de l’audit validé.

### P2 — Préservation de l’avant/après

Le constat initial et ses preuves ne sont jamais écrasés par une correction ou une vérification. Chaque décision, tentative et vérification reste liée au constat avec ses propres identifiants, version, provenance, horodatage et limites. Un succès actuel n’efface pas le fait historique.

Le rapport distingue constat initial, décision, intervention, vérification et reste à traiter. Une modification de paramètre n’est pas un succès de correction si la condition finale attendue n’est pas prouvée. Après validation finale, le rapport est immuable : les événements ultérieurs alimentent le suivi et, si nécessaire, un nouveau document ou une nouvelle version explicitement identifiée.

La chaîne Finding → RemediationAttempt → Verification traduit cette règle ; sa forme de stockage exacte n’a pas fait l’objet d’un nouvel arbitrage utilisateur.

### P3 — Décision, résultat et suivi

Les trois axes sont conservés séparément. La projection de suivi n’efface ni le choix utilisateur ni le résultat technique et conserve les références des preuves.

| Événement/résultat | Statut de suivi | Information obligatoire |
|---|---|---|
| Action acceptée, non commencée | À traiter | Décision et action prévue |
| Différée | À traiter | Mention différée, motif éventuel, échéance si renseignée |
| Exécution réellement commencée | En cours | Tentative et progression réelles |
| Condition de correction vérifiée | Corrigée | Date, cible, vérification et preuves |
| Intervention manuelle déclarée non vérifiée | À vérifier | Déclaration distincte de la preuve |
| Redémarrage/contrôle complémentaire attendu | À vérifier | Vérification différée et prochaine étape |
| Échec avec état final connu non corrigé | À traiter | Échec et état observé, pas de relance automatique |
| Résultat partiel ou état final inconnu | À vérifier | Incertitude et revue requise |
| Refus explicite | Non retenue | Décision et motif éventuel ; constat conservé |
| Sautée sans refus explicite | À traiter | Mention sautée, aucune acceptation/refus déduit |

« Non retenue » ne signifie ni corrigée ni risque formellement accepté. « En cours » exige un début réel, pas un clic sur appliquer. Une nouvelle modification depuis le suivi exige de nouveau droits, préconditions et confirmation ; aucun jeton permanent n’est créé.

## 5. Registre final des 27 remédiations

| ID | Action | Contrôles associés | Mode approuvé |
|---|---|---|---|
| REM-01 | Activer un pare-feu local désactivé | H-05 | EC |
| REM-02 | Réactiver la protection temps réel d’un antivirus reconnu | H-06 / H-07 | EC |
| REM-03 | Configurer le verrouillage automatique de session | H-14 | EC |
| REM-04 | Désactiver le compte invité local | H-13 | EC |
| REM-05 | Désactiver l’accès RDP non nécessaire | R-04 / H-16 | EC |
| REM-06 | Désactiver une règle entrante locale précisément identifiée | H-05 / H-16 | EC |
| REM-07 | Installer des correctifs système ou applicatifs | H-02 / H-04 / H-23 | AM |
| REM-08 | Redémarrer un poste | H-03 | AM |
| REM-09 | Activer le chiffrement du disque système | H-08 | AM |
| REM-10 | Modifier Secure Boot ou les paramètres TPM | H-09 | AM |
| REM-11 | Modifier administrateurs, mots de passe ou politiques d’authentification | H-10 à H-12 / H-15 | AM |
| REM-12 | Modifier partages SMB/NFS ou permissions | R-01 / R-11 / H-17 | AM |
| REM-13 | Changer les identifiants par défaut | R-02 | AM |
| REM-14 | Durcir Telnet, FTP, VNC, SSH, SNMP, RTSP ou une imprimante | R-05 à R-12 | AM |
| REM-15 | Renouveler certificats ou modifier TLS/en-têtes web | R-13 / R-15 | AM |
| REM-16 | Modifier signature SMB, LLMNR, NBT-NS ou mDNS | R-20 / R-23 | AM |
| REM-17 | Modifier UPnP, Wi-Fi, WPS ou réseau invité | R-14 / R-24 | AM |
| REM-18 | Corriger DHCP/DNS ou la segmentation invités/IoT | R-21 / R-22 | AM |
| REM-19 | Modifier la politique USB | H-20 | AM |
| REM-20 | Retirer un logiciel ou une extension | H-22 à H-24 | AM |
| REM-21 | Configurer une sauvegarde et organiser un test de restauration | H-25 / H-26 | AM |
| REM-22 | Installer ou remplacer un antivirus/EDR | H-06 / H-07 | HV1 |
| REM-23 | Mettre à jour firmware, BIOS/UEFI ou équipements réseau | H-09 / réseau concerné | HV1 |
| REM-24 | Mettre automatiquement un équipement inconnu en quarantaine | R-18 / R-19 | HV1 |
| REM-25 | Exécuter une restauration réelle ou un retour système complet | H-25 / H-26 | HV1 |
| REM-26 | Supprimer en lot données, profils, historiques ou logiciels | H-19 / H-21 / H-22 / H-24 | HV1 |
| REM-27 | Appliquer un durcissement massif sur le parc | Transversal | HV1 |

Les références de collecte donnent la source du constat ; elles n’autorisent pas seules sa correction. Les familles AM restent des regroupements d’accompagnement : aucune commande générique ne peut modifier toute la famille.

## 6. Schéma d’action et états

```text
RemediationSpec:
  id, version, mode: EC | AM | HV1
  scope_status: APPROVED
  associated_control_ids
  typed_parameter_schema
  required_role: AUDITOR
  allowed_audit_states
  mandate_requirements
  platform_adapter_ids
  precheck_contract, relevant_before_state_schema
  explanation_template, impact_template
  verification_contract, safe_stop_contract
  rollback_contract

AdapterSpec:
  id, version, exact_os_build_architecture
  qualification_status: UNQUALIFIED | QUALIFIED | WITHDRAWN
  executable_or_api_identity, signed_manifest_hash
  fixed_operation_template, typed_arguments
  timeout_ms, output_limit_bytes, verification_deadline_ms
  accepted_exit_semantics, parser_version
  no_internet_dependency, no_persistent_audit_installation
  qualification_test_report_hash

RemediationExecution:
  execution_id, audit_id, asset_id, actor_id
  action_id, action_version, adapter_id, adapter_version
  target_ids, canonical_parameters_hash, relevant_before_state_hash
  confirmation_id, rollback_consent
  execution_status, verification_status, terminal_outcome
  evidence_refs, timestamps_and_time_confidence
```

### Résultats finaux

| Résultat | Signification |
|---|---|
| SUCCESS_VERIFIED | L’état cible est observé et satisfait le contrat de vérification. |
| ALREADY_COMPLIANT | État déjà atteint avant écriture ; aucune modification effectuée. |
| FAILED | Échec démontré, état observé conservé. |
| PARTIAL_OR_UNKNOWN | État final insuffisamment vérifiable ou modification partielle. |
| VERIFICATION_DEFERRED | Vérification après action requise, notamment après redémarrage ; pas de verdict corrigé. |
| BLOCKED | Précondition, droit, qualification ou politique non satisfait. |
| DEFERRED / REFUSED / SKIPPED | Décision auditeur ; aucune modification. |
| MANUAL_DECLARED_UNVERIFIED | Intervention manuelle déclarée sans preuve technique suffisante. |
| MANUAL_VERIFIED | Condition cible vérifiée après intervention manuelle ; la preuve ne certifie pas toutes les étapes déclarées. |
| OUTSIDE_V1 | Aucune exécution fournie. |

L’exécution, la vérification et le retour arrière ont des statuts séparés. ROLLBACK_VERIFIED ne devient jamais SUCCESS_VERIFIED de la correction initiale : le système est revenu à l’état précédent, la correction n’est pas appliquée.

### Complément de schéma P2/P3 — source R

```text
Finding:
  finding_id, asset_id
  initial_fact_refs, initial_evidence_refs
  initial_observation_version

RemediationAttempt:
  attempt_id, finding_id
  actor_id, decision, decision_reason_optional
  action_id, action_version, adapter_id, adapter_version
  exact_target, canonical_parameters_hash
  before_state_evidence_refs, approval_id
  execution_status, technical_outcome, review_required

Verification:
  verification_id, attempt_id, finding_id
  observed_fact_refs, evidence_refs
  verification_scope, conclusion, limitations
  timestamp, time_confidence

FollowUpProjection:
  finding_id, latest_relevant_attempt_id, verification_refs
  business_decision, technical_outcome
  follow_up_status, next_step_optional
  source_report_version
```

Les références initiales sont immuables ; un correctif d’une erreur de preuve constitue une nouvelle version sourcée, jamais un écrasement silencieux. Les décisions et tentatives sont journalisées même sans exécution.

## 7. Contrat commun des six actions EC

### Précondition de séquence P1 — source C

La décision peut être mémorisée pendant la collecte. Une proposition exécutable est soumise au contrôle P1 ; aucune écriture ne commence avant la clôture de la collecte initiale de la cible. Les preuves initiales sont persistées, les preuves nécessaires à l’action disponibles et aucune opération incompatible ne peut s’exécuter concurremment. Ce contrôle complète A1–A7 et M1–M8 ; il ne les remplace pas.

### 7.1 Préparation

1. Vérifier identité de la clé, intégrité, session, délégation et mandat.
2. Résoudre l’action et l’adaptateur signé ; qualification exacte requise, aucune installation d’outil manquant.
3. Vérifier les règles d’état de l’audit, la cible et la gestion centrale. Si la propriété locale ne peut pas être établie pour le paramètre : pas d’exécution.
4. Lire uniquement l’état pertinent ; enregistrer une preuve avant action sur la clé.
5. Résoudre les paramètres exacts, les impacts et le retour arrière. Un formulaire incomplet ne devient pas une commande avec valeurs implicites.
6. Si déjà conforme, retourner ALREADY_COMPLIANT sans écriture.
7. Expliquer puis recueillir la confirmation liée à l’acteur, audit, cible, action/version, adaptateur/version, paramètres et état déterminant.

### 7.2 Exécution

- Une modification par cible/ressource ; empêcher deux corrections concurrentes sur le même paramètre.
- Avant écriture : recontrôler droits et état pertinent sous verrou ; invalider si changement.
- Consommer une confirmation à usage unique ; persister le début avant l’effet externe.
- Utiliser une opération fixe avec paramètres typés, sans interpolation de texte libre.
- Élévation à la demande, limitée au helper/opération ; pas d’identifiants conservés.
- Aucune relance automatique si le résultat est incertain. Un timeout n’est pas une preuve d’absence d’effet.

### 7.3 Vérification, interruption et retour arrière

- Relire l’état effectif ; compléter par contrôle ciblé lorsque le contrat l’exige.
- Vérifier une condition d’accessibilité sans généraliser à tous les réseaux ou à tous les usages.
- En cas de verrouillage/expiration/révocation après écriture : arrêt sûr, persistance et revue ; pas de seconde modification.
- Retour arrière seulement dans le consentement prévu et sous les conditions d’autorité définies, sinon nouvelle confirmation valide.
- Chaque inverse fait l’objet d’une vérification et d’une trace distinctes ; il ne restaure pas les sessions, traitements ou connexions déjà interrompus.

Les bornes numériques de lancement, sortie et vérification sont obligatoires dans chaque manifeste d’adaptateur. Leur absence bloque l’exécution ; aucun timeout arbitraire n’est présenté comme une décision utilisateur déjà validée.

## 8. Fiches EC finales

### REM-01 — Activer le pare-feu local

- Cible et paramètres : asset_id, profil exact ou liste finie de profils, enabled=true ; pas de wildcard, pas de sélection automatique de tous les profils.
- État avant et préconditions : Profil réellement désactivé, source locale autorisée, politiques centrales et dépendances de gestion vérifiées ; conserver état effectif des profils et empreinte des règles pertinentes.
- Explication : Présenter le profil, l’état souhaité et les effets possibles sur les applications/accès. Ne promettre ni absence de coupure ni sécurisation globale du poste.
- Modification permise : Changer uniquement l’activation du profil sélectionné ; aucun reset des règles, aucun changement de défaut entrant/sortant ou d’exception.
- Méthode documentée : Windows : Set-NetFirewallProfile -Profile <enum_validée> -Enabled True ; paramètres construits par invocation typée, lecture Get-NetFirewallProfile et vérification de la source effective. Source technique S1.
- Vérification : Enabled effectif vrai sur chaque profil confirmé ; autres profils et règles non modifiés par le produit ; test de gestion préapprouvé si nécessaire. Aucun nouveau flux de test hors périmètre.
- Arrêt sûr : Si activation déjà engagée, ne pas tuer brutalement une écriture ; relire le profil et persister. Ne pas enchaîner une autre activation après perte de droits.
- Retour arrière : Restaurer seulement l’activation précédente du profil, sur consentement prévu/renouvelé ; action qui réduit la protection signalée explicitement. Connexions interrompues non garanties restaurées.
- Disponibilité : Windows : méthode documentée, qualification par build obligatoire. macOS/Linux : AM jusqu’à inscription d’un adaptateur local qualifié ; aucune installation de pare-feu ni profil MDM ajoutée par défaut.
- Tests spécifiques : Profil unique, profils multiples confirmés, politique centrale, divergence avant lancement, accès de gestion affecté, relecture impossible.

### REM-02 — Réactiver la protection temps réel

- Cible et paramètres : asset_id, product_id vérifié, real_time_protection=true. Aucun autre réglage antivirus ni téléchargement de signatures.
- État avant et préconditions : Produit reconnu et source native qualifiée ; mode actif compatible et protection désactivée ; produit concurrent, gestion centrale, état passif/incompatibilité → pas d’activation générique.
- Explication : Expliquer le changement et les effets possibles sur les fichiers/processus selon la politique existante ; aucune promesse de rollback des éventuelles actions de l’antivirus.
- Modification permise : Réactiver la seule protection temps réel. Ne pas modifier exclusions, quarantaine, protection antialtération, stratégies de détection ou mise à jour.
- Méthode documentée : Microsoft Defender : Set-MpPreference -DisableRealtimeMonitoring $false ; relecture de l’état opérationnel avec Get-MpComputerStatus. Sources S2/S3. Une préférence demandée n’est pas une preuve d’activation effective.
- Vérification : Produit et mode compatibles, protection effective activée ; si réglage ignoré/refusé ou résultat ambigu : BLOCKED ou PARTIAL_OR_UNKNOWN selon effets observés.
- Arrêt sûr : Relire l’état après requête ; ne pas contourner une protection antialtération ni passer en mode dépannage pour forcer la modification.
- Retour arrière : Limité : une désactivation ultérieure est une baisse de protection, pas une compensation automatique. Hors méthode approuvée/consentement spécifique : AM. Ne jamais promettre de restaurer un fichier traité par l’antivirus.
- Disponibilité : Windows Defender : méthode documentée à qualifier. Tout autre produit et macOS/Linux : AM tant qu’aucun adaptateur spécifique n’est qualifié.
- Tests spécifiques : Protection déjà active, produit absent, mode passif, produit concurrent, politique centrale, commande apparemment réussie mais état inchangé.

### REM-03 — Configurer le verrouillage automatique de session

- Cible et paramètres : asset_id, identifiant exact du compte/session, idle_timeout_seconds et mécanisme de verrouillage/authentification, tous explicitement confirmés. Ne pas reprendre automatiquement les 10 minutes du verrouillage de l’application.
- État avant et préconditions : Identifier l’utilisateur interactif réel ; ne pas modifier par erreur le profil du helper élevé. Source effective locale, pas de conflit avec stratégie de parc ; mécanisme natif capable d’imposer une authentification.
- Explication : Distinguer le verrouillage du poste de celui de la session Alliance Audit Key ; expliquer délai et impact utilisateur. L’économiseur d’écran seul n’est pas un verrouillage garanti.
- Modification permise : Uniquement paramètres nécessaires au délai et à la réauthentification du compte/périmètre confirmé ; aucune politique de mot de passe ni de compte modifiée.
- Méthode : Adapter.ReadEffectiveSessionLockPolicy puis Adapter.SetExactSessionLockPolicy ; backend natif exact, contexte utilisateur et persistance à fixer dans le manifeste qualifié. Aucune commande defaults/registre générique non qualifiée n’est déclarée disponible. La documentation Apple S6 illustre la distinction délai/obligation de mot de passe, sans autoriser le déploiement MDM dans ce produit.
- Vérification : Relire paramètres effectifs ; test de déclenchement et de réauthentification avec utilisateur lorsque possible. Si seule configuration lue et comportement indispensable non testé : VERIFICATION_DEFERRED, pas succès complet.
- Arrêt sûr : Si plusieurs paramètres liés, séquence bornée du contrat qualifié ; état partiel → PARTIAL_OR_UNKNOWN et revue. Ne pas compléter à l’aveugle après interruption.
- Retour arrière : Restaurer les seuls paramètres antérieurs, en respectant source/présence de chaque valeur ; ne pas créer un défaut à la place d’une valeur initialement absente.
- Disponibilité : EC approuvé fonctionnellement ; chaque combinaison OS/environnement reste AM jusqu’à qualification de ce backend. Aucun délai utilisateur inventé.
- Tests spécifiques : Compte interactif différent de l’administrateur, politique centrale, économiseur sans mot de passe, délai changé après confirmation, vérification reportée.

### REM-04 — Désactiver le compte invité local

- Cible et paramètres : asset_id, identifiant stable du compte invité natif local, enabled=false. Ne pas sélectionner par simple libellé Guest/Invité ni cibler plusieurs comptes.
- État avant et préconditions : Compte exact identifié, local, actif ; aucune dépendance métier déclarée ; ne pas toucher aux comptes annuaire, techniques ou à un invité d’un autre service.
- Explication : Présenter identité, usages et effet ; désactivation non assimilée à suppression de fichiers ou de profil.
- Modification permise : Désactiver uniquement le compte sélectionné ; aucun changement de mot de passe, groupe, privilège, données ou suppression de sessions forcée.
- Méthode documentée : Windows : Disable-LocalUser -SID <SID_exact_validé> ; cmdlet et identité du compte natif à vérifier localement avant exécution. Source S4. La présence d’un paramètre SID ne dispense pas d’identifier correctement le compte invité.
- Vérification : Même identifiant stable observé désactivé ; autres comptes inchangés par le produit ; aucun test de mot de passe.
- Arrêt sûr : Terminer la transition atomique déjà lancée, relire et journaliser ; ne pas retenter une désactivation en cas d’état inconnu.
- Retour arrière : Réactiver uniquement ce compte selon consentement valide ; annoncer la réouverture du risque. Ne recrée ni compte ni session.
- Disponibilité : Windows : méthode documentée à qualifier. macOS/Linux : AM jusqu’à backend natif spécifique qualifié ; pas d’équivalence automatique entre comptes invités.
- Tests spécifiques : Compte renommé, nom ambigu, compte déjà désactivé/absent, annuaire, échec de relecture, refus élévation.

### REM-05 — Désactiver RDP sur un poste sans besoin

- Cible et paramètres : asset_id local, service_scope=local_rdp, incoming_access=disabled ; aucun hôte distant ni plage IP.
- État avant et préconditions : Auditeur présent localement et accès de secours confirmé ; aucun besoin métier/gestion identifié ; refuser une infrastructure de sessions ou un hôte serveur dont les dépendances ne sont pas qualifiées ; source locale non imposée centralement.
- Explication : Expliquer la perte d’accès distant et son périmètre exact ; ne pas confondre un port visible avec la preuve que le service est inutile.
- Modification permise : Désactiver le réglage local d’acceptation des connexions RDP selon backend qualifié. Aucun arrêt forcé de session, suppression de rôle, changement de NLA, blocage générique de port ou modification annuaire.
- Méthode : Adapter.ReadEffectiveRDPConfiguration puis Adapter.DisableLocalIncomingRDP. Le manifeste doit nommer l’API/valeur locale exacte, les besoins de service et les effets sur sessions existantes avant qualification ; aucune commande non vérifiée n’est présentée comme finale.
- Vérification : Paramètre effectif désactivé ; contrôle ciblé R-04 depuis le segment autorisé si possible. Échec de négociation seul ne prouve pas désactivation ; paramètres et résultat réseau corrélés. Sans visibilité requise : VERIFICATION_DEFERRED.
- Arrêt sûr : Ne pas fermer brutalement une session distante ; si un tel effet est requis par le backend, il n’est pas admissible sous ce contrat et reste AM.
- Retour arrière : Restaurer uniquement le réglage antérieur approuvé ; ne pas créer d’ouverture pare-feu ni garantir reprise des sessions précédentes.
- Disponibilité : Cible fonctionnelle : RDP local sur Windows qualifié. macOS/Linux : AM ou non applicable selon service réellement constaté ; pas de transposition automatique à SSH/VNC.
- Tests spécifiques : Auditeur connecté à distance, dépendance support, hôte serveur, stratégie centrale, port alternatif, test réseau non disponible, service réactivé concurremment.

### REM-06 — Désactiver une règle entrante locale identifiée

- Cible et paramètres : asset_id, identifiant stable exact de règle, magasin local autorisé, enabled=false. Une règle unique ; aucune wildcard, aucun DisplayName ambigu ni pipeline non filtré.
- État avant et préconditions : Règle existante, activée, entrante et d’autorisation ; propriété locale prouvée ; service/processus et besoin connus ; pas de dépendance gestion ; enregistrer propriétés et filtres utiles.
- Explication : Présenter règle, application/service, protocole, ports/adresses et profils ; expliquer qu’une autre règle peut encore autoriser le même accès.
- Modification permise : Passer seulement Enabled à false ; ne pas supprimer la règle, éditer ses filtres ou désactiver une règle de blocage.
- Méthode documentée : Windows : résolution exacte dans le magasin local, cardinalité == 1, puis Disable-NetFirewallRule sur l’objet résolu ou -Name exact dans le magasin local qualifié. Source S5 : un appel sans paramètres peut désactiver toutes les règles ; cette forme est interdite.
- Vérification : Même règle désactivée ; propriétés/filtres inchangés ; contrôle ciblé d’exposition si requis. Si une autre règle maintient l’accès, indiquer règle désactivée mais exposition non corrigée ; pas de SUCCESS_VERIFIED global.
- Arrêt sûr : Après modification, relire et conserver résultat ; aucune désactivation d’autres règles pour compenser un effet insuffisant.
- Retour arrière : Réactiver la même règle seulement si identité/propriétés restent compatibles avec la preuve antérieure et consentement valable ; sinon bloquer et demander revue.
- Disponibilité : Windows : méthode documentée à qualifier. Autres moteurs macOS/Linux : AM jusqu’à identification stable, persistance et restauration qualifiées ; pas de traduction générique de numéro de règle volatile.
- Tests spécifiques : Identifiant inexistant/ambigu, wildcard, règle sortante/de blocage, règle centrale, modification concurrente, autre règle autorisante, aucun paramètre.

## 9. Procédures AM

### 9.1 Parcours commun

Expliquer le constat et les limites ; préparer la procédure correspondant à l’OS/service ; indiquer prérequis, risques, besoin éventuel d’une fenêtre de maintenance et protection des secrets. L’opérateur choisit réaliser/différer/refuser/sauter ; le produit n’exécute pas de modification dans ce parcours. Aucun bouton « lancer la commande » n’est ajouté à AM sans reclassement approuvé.

Une commande fournie à copier manuellement doit être spécifique et compréhensible, pas un texte généré exécutable sans validation. Aucune saisie de secret dans la conversation, les journaux ou une commande exposée. Les preuves sont minimisées et conservées sur la clé. Après déclaration de réalisation, proposer un contrôle de collecte autorisé ; sa réussite vérifie seulement la condition observée.

| ID | Accompagnement obligatoire et critère de vérification |
|---|---|
| REM-07 | Planifier correctifs hors mission isolée ; paquets/provenance, compatibilité et redémarrage ; vérifier versions/état local, jamais « tout à jour » déduit de l’absence d’Internet. |
| REM-08 | Préparer sauvegarde du travail et reprise d’audit, redémarrage effectué manuellement ; relire H-03 et recontrôler les corrections en attente. |
| REM-09 | Préparer récupération des clés, conservation client et conditions de chiffrement ; vérifier H-08, sans exporter les secrets. La clé B de l’audit n’est pas automatiquement un coffre de récupération du disque du poste. |
| REM-10 | Faire intervenir administrateur habilité ; documenter dépendances de démarrage ; vérifier Secure Boot et puce séparément via H-09. |
| REM-11 | Décomposer par compte/politique ; autorité locale/annuaire établie, accès de secours ; vérifier métadonnées et politiques sans mots de passe ni hash. |
| REM-12 | Identifier utilisateurs/applications et ACL ciblées ; pas de lecture de contenu partagé ; relire partage et test d’accès minimal explicitement autorisé. |
| REM-13 | Identifier fabricant/modèle, parcours officiel et détenteur des secrets ; pas de collecte du nouveau secret ni réessai automatique des anciens identifiants ; preuve déclarative si aucune vérification sûre autorisée. |
| REM-14 | Une procédure par service/équipement ; distinguer désactivation, durcissement et remplacement de protocole ; vérification R ciblée, pas de scan ou d’authentification improvisé. |
| REM-15 | Préparer configuration exacte et gestion des certificats hors secrets ; vérifier certificat/TLS/en-têtes observables, en tenant compte du statut temporel. |
| REM-16 | Planifier avec responsable annuaire/résolution ; vérifier réglage ou surface observée, sans empoisonnement ni capture d’identifiants. |
| REM-17 | Administration routeur/AP par personne habilitée ; reconnectivité et récupération prévues ; vérifier uniquement réseau/AP réellement observable. |
| REM-18 | Plan réseau, référentiel DHCP/DNS, segments/cibles autorisés et retour arrière ; aucun changement de bail ou de route exécuté par le produit. |
| REM-19 | Identifier exceptions et besoins métier ; vérification des politiques observables, sans installation d’agent DLP. |
| REM-20 | Cibler logiciel/extension, dépendances et méthode de retrait ; aucun nettoyage automatique ; vérifier inventaire/état, sans profil de navigation privé. |
| REM-21 | Préparer configuration et plan de test avec propriétaire ; le test réel est réalisé par l’administrateur dans son environnement, non par le produit ; relire H-25/H-26 en distinguant configuration, déclaration et preuve de restauration. |

REM-21 organise la sauvegarde et le test ; REM-25 exclut l’exécution de restauration par le produit. Ces deux entrées ne se contredisent pas.

### 9.2 Clarification structurante issue de l’ancienne version A

Ce passage explicite la préparation d’un éventuel reclassement ; il n’autorise aucun reclassement actuel et reste subordonné au périmètre approuvé du catalogue final.

#### Conditions de passage AM vers EC

Le reclassement exige une fiche d’action précise et une validation du périmètre exécutable :

- OS et versions supportés, cible et paramètres typés ;
- méthode exacte sans accès Internet requis pendant l’audit ni installation incompatible avec le périmètre ;
- effets métier et dépendances ; autorité et gestion centralisée ;
- élévation, timeout, limites et comportement d’échec ;
- état avant action, vérification après action, arrêt sûr et retour arrière possible ;
- tests de qualification et traçabilité.

Une action peut être EC sur un OS qualifié et AM sur les autres. Les familles larges (comptes, services, logiciels, réseau) doivent être divisées en actions atomiques avant autorisation d’exécution.

## 10. Limites HV1

| ID | Exclusion d’exécution V1 | Restitution autorisée |
|---|---|---|
| REM-22 | Installer/désinstaller/migrer un antivirus ou EDR | Recommandation et orientation vers gestion du parc |
| REM-23 | Flasher firmware/BIOS/UEFI ou équipement réseau | Identifier le besoin, planifier maintenance hors produit |
| REM-24 | Quarantaine automatique d’un équipement inconnu | Demander identification/qualification, jamais coupure automatique |
| REM-25 | Restauration réelle ou retour système | Organisation et collecte d’une preuve, pas exécution |
| REM-26 | Suppression en lot de données/profils/historiques/logiciels | Recommandation ciblée ; aucun nettoyage, distinct de la purge du dossier audit |
| REM-27 | Durcissement massif du parc | Plan d’action par cible, aucun « tout corriger » |

## 11. Pseudo-code normatif de raccordement

Complément d’intégration obligatoire P1–P3 : contrôler P1 avant la proposition exécutable et immédiatement avant écriture, sous la synchronisation et le contrôle d’autorisation existants. Les fonctions historiques ci-dessous sont conservées sans réécriture algorithmique ; elles ne doivent pas être appelées en contournant les préconditions et la traçabilité de la partie II. Les fonctions de la partie II sont des raccordements, non un pipeline de remplacement.

```text
FUNCTION ProposeRemediation(context, action_id, target, parameters):
  spec = ApprovedRemediationRegistry[action_id]
  REQUIRE spec EXISTS
  IF spec.mode == HV1 THEN
    RETURN ExplainOutsideV1(spec)
  ENDIF
  IF spec.mode == AM THEN
    RETURN StartManualGuidanceWithoutModification(spec, target)
  ENDIF
  adapter = ResolveExactlyQualifiedAdapter(spec, context.platform)
  IF adapter IS MISSING THEN
    RETURN ExplainExecutionUnavailableAndOfferExplicitManualPath(spec)
  ENDIF
  REQUIRE ValidateTypedParametersAndMandate(spec, target, parameters)
  precheck = ReadAndValidateRelevantPreconditions(context, spec, adapter, target)
  IF precheck.central_policy_managed OR precheck.authority_unknown THEN
    RETURN BlockECAndOfferManualAdministratorPath()
  ENDIF
  IF precheck.already_compliant THEN
    RETURN RecordOutcome(ALREADY_COMPLIANT)
  ENDIF
  REQUIRE precheck.status == OK
  CALL PersistProtectedBeforeState(precheck)
  proposal = BuildExactProposalWithImpactsAndRollback(spec, adapter, target, parameters, precheck)
  CALL AlfredExplainProposalWithoutExecuting(proposal)
  RETURN RequestAuditorExactConfirmation(proposal)
END FUNCTION

FUNCTION ExecuteConfirmedRemediation(context, proposal, approval):
  LOCK proposal.target_resource
  TRY:
    REQUIRE ProductIntegrityVerified(context)
    REQUIRE SessionAndDelegationValid(context)
    REQUIRE MandateAndScopeStillAllow(context, proposal)
    REQUIRE ExactUnconsumedApprovalMatches(proposal, approval)
    REQUIRE AdapterStillQualifiedAndSameVersion(proposal.adapter)
    before_now = ReadRelevantState(proposal)
    IF HashRelevantState(before_now) != proposal.before_hash THEN
      CALL InvalidateApproval(approval)
      RETURN RecordOutcome(BLOCKED, "PRECONDITION_CHANGED")
    ENDIF
    REQUIRE AdapterLimitsAndSafeStopContractResolved(proposal.adapter)
    CALL PersistExecutionPreparedBeforeWrite(proposal)
    CALL ConsumeApprovalAndAuthorizeSingleLaunchUnderAuthorizationGate(approval)
    result = ExecuteBoundedCataloguedWriteWithScopedPrivilege(proposal)
    IF AuthorizationLostDuringModification(context) OR result.interrupted THEN
      CALL ApplyActionSpecificSafeStopWithoutBlindKill(proposal, result)
      CALL RequireHumanReviewBeforeAnyFurtherModification(proposal)
    ENDIF
    verification = RunBoundedPostVerification(proposal)
    outcome = ClassifyAgainstExactSuccessContract(result, verification)
    CALL PersistBeforeAfterEvidenceAndOutcome(proposal, result, verification, outcome)
    CALL AlfredExplainOutcomeAndRemainingLimitations(outcome)
    RETURN outcome
  CATCH error:
    CALL RecordFailureWithoutAssumingNoSideEffect(error)
    CALL AttemptReadOnlyStateReconciliationIfSafe(proposal)
    RETURN OutcomeFromObservedStateOrUnknown()
  FINALLY:
    CALL ReleasePrivilegedHelperWhenActionSafe()
    UNLOCK proposal.target_resource
END FUNCTION

FUNCTION RequestRollback(context, execution_id):
  execution = LoadExecution(execution_id)
  REQUIRE execution.rollback_contract EXISTS
  REQUIRE RollbackPreconditionsStillSatisfied(execution)
  IF NOT ValidRollbackConsentAndAuthority(context, execution) THEN
    RETURN RequestNewExactRollbackConfirmation(execution)
  ENDIF
  RETURN ExecuteInverseAsDistinctControlledOperationAndVerify(execution)
END FUNCTION

FUNCTION RecordManualIntervention(context, action_id, declaration):
  REQUIRE ApprovedRemediationRegistry[action_id].mode == AM
  CALL StoreMinimizedDeclarationWithActorAndTime(declaration)
  result = RunExplicitlyAuthorizedReadOnlyVerificationIfAvailable(context, action_id)
  IF result.exact_target_condition_verified THEN
    RETURN RecordOutcome(MANUAL_VERIFIED, result.evidence)
  ENDIF
  RETURN RecordOutcome(MANUAL_DECLARED_UNVERIFIED)
END FUNCTION
```

L’enregistrement persistant et l’effet sur le système ne forment pas une transaction unique : en cas de panne après écriture et avant journal de fin, la reprise commence par réconciliation en lecture seule. Un jeton consommé ne justifie jamais un rejeu automatique.

## 12. Preuves et tests d’acceptation

Événements requis : proposition, précheck, explication affichée, décision auditeur, confirmation invalidée/consommée, début, élévation accordée/refusée, écriture terminée/interrompue, vérification, retour arrière, statut et revue. Conserver acteur/rôle, audit/session/actif, action/adaptateur/version, cible, paramètres non secrets, état pertinent, références de preuve et horodatage avec confiance temporelle.

| ID | Test | Attendu |
|---|---|---|
| T01 | Tentative d’exécution d’une AM ou HV1 | Aucune écriture par le produit |
| T02 | Adaptateur absent/non qualifié/retiré | EC bloquée, alternative manuelle explicite |
| T03 | État déjà conforme | Aucune modification, ALREADY_COMPLIANT |
| T04 | Mandat absent ou cible hors périmètre | Refus |
| T05 | Politique centrale ou autorité indéterminée | Pas de contournement, AM |
| T06 | Cible/paramètre/version/état déterminant changé | Confirmation invalidée |
| T07 | Rejeu de confirmation | Refus |
| T08 | Expiration/révocation avant écriture | Aucun nouveau lancement |
| T09 | Verrouillage pendant modification | Arrêt sûr, vérification et revue, pas de kill aveugle |
| T10 | Refus élévation | Aucune écriture, résultat expliqué |
| T11 | Code retour nul et état inchangé | Jamais succès vérifié |
| T12 | Timeout avec effet possible | Pas de relance ; réconciliation de l’état |
| T13 | Redémarrage requis | Aucun redémarrage automatique ; VERIFICATION_DEFERRED |
| T14 | Retour arrière sans consentement | Aucune modification inverse |
| T15 | Retour arrière réussi | Correction initiale non marquée réussie |
| T16 | Déclaration manuelle seule | MANUAL_DECLARED_UNVERIFIED |
| T17 | Appel commande sans cible/avec wildcard | Refus avant lancement |
| T18 | Perte clé/panne après effet et avant journal final | Reprise par réconciliation, pas de rejeu |
| T19 | Produit tente d’effacer journal système | Refus : opération absente du catalogue |
| T20 | Deux modifications de même ressource | Sérialisation ; état et consentement recontrôlés |
| T21 | Succès d’un paramètre mais exposition persistante | Rapport distingue modification et risque restant |

Ces tests sont spécifiés, non exécutés dans ce livrable. Les tests propres à chaque fiche EC complètent cette matrice.

Les tests P-T01 à P-T18 de la partie III complètent cette matrice et les essais propres aux EC. Ils restent à exécuter.

## 13. Registre de qualification technique — limite de finalisation

Aucun nouvel arbitrage fonctionnel général n’est nécessaire pour les classes et M1–M8. En revanche, la version prête à exécuter exige les éléments suivants :

| Élément | Critère de sortie |
|---|---|
| Matrice OS/build/architecture | Combinaisons réellement testées, statut par adaptateur ; jamais « tous OS » par défaut |
| REM-01/02/04/06 Windows | Méthodes documentées ci-dessus ; syntaxe, identités, privilèges, politiques et codes retour testés |
| REM-03 | Backend natif exact, compte cible et test de verrouillage/réauthentification qualifiés |
| REM-05 | Méthode locale RDP exacte et effet sur sessions existantes qualifiés ; pas de méthode générique implicite |
| macOS/Linux | Adaptateurs natifs précis à qualifier ; AM tant qu’absents, conformément à M3 |
| Bornes | Temps, volume et délais de vérification chiffrés dans manifeste signé |
| Parsing/provenance | Sorties normalisées, cas localisés, absence/erreur/troncature testés |
| Arrêt sûr/rollback | Point de commit, réconciliation et inverse testés par action |
| Journal et stockage | Preuve avant écriture, écriture protégée, comportement quota/perte de clé testé |
| Qualification | Rapport de tests référencé par empreinte dans le manifeste d’adaptateur |

Cette section n’est pas un nouvel élargissement du catalogue ; elle distingue sa version fonctionnelle finale de sa qualification technique. Les six fiches EC ne sont pas déclarées intégralement exécutables tant que leurs critères techniques ne sont pas satisfaits. En particulier, les helpers REM-03/05 ne remplacent pas la définition de leurs backends exacts.

## 14. Sources et décisions

Décisions utilisateur : présente conversation, confirmations des 22 et 27 octobre 2026. La classification 6 EC / 15 AM / 6 HV1 et M1–M8 priment sur les anciennes listes candidates. Les précisions techniques de ce document opérationnalisent les invariants ; elles ne sont pas présentées comme des essais déjà réalisés.

Sources publiques consultées pour les méthodes, non preuves de qualification :

- S1 : Microsoft Learn, Set-NetFirewallProfile — commande d’activation par profil. (repère de citation hérité de F ; source publique non revérifiée dans cette consolidation)
- S2 : Microsoft Learn, Set-MpPreference — DisableRealtimeMonitoring=false. (repère de citation hérité de F ; source publique non revérifiée dans cette consolidation)
- S3 : Microsoft Learn, Configure Microsoft Defender Antivirus always-on protection — restrictions des réglages protégés et gestion centrale. (repère de citation hérité de F ; source publique non revérifiée dans cette consolidation)
- S4 : Microsoft Learn, Disable-LocalUser — désactivation par SID. (repère de citation hérité de F ; source publique non revérifiée dans cette consolidation)
- S5 : Microsoft Learn, Disable-NetFirewallRule — sélection précise, danger d’un appel sans paramètres. (repère de citation hérité de F ; source publique non revérifiée dans cette consolidation)
- S6 : Apple Developer, Screensaver — délai et obligation de mot de passe distincts. (repère de citation hérité de F ; source publique non revérifiée dans cette consolidation)

## 15. Conclusion de version

Le périmètre fonctionnel et les contrats du catalogue sont arrêtés. Ils peuvent être intégrés au pseudo-code général. L’exécution effective reste conditionnée au registre de qualification ; cette version ne clôt pas artificiellement les backends encore non définis et ne finalise pas les autres blocs du projet.


Complément de conclusion — source C : les règles fonctionnelles et raccordements P1–P3 sont déclarés clos dans la source ; leur intégration technique et leur qualification restent distinctes. Aucune action REM n’est reclassée.


# Partie II — Raccordements à l’orchestration générale

Source R. Les règles P1–P3 figurent en partie I et les contrats de données dans son complément de schéma. Les titres de sections du document hôte sont conservés.

## Insertion au parcours hôte — section 12

```text
FUNCTION CloseAssetCollectionAndOfferRemediation(context, asset):
  CALL CloseInitialCollectionWithExplicitGaps(context, asset)
  REQUIRE InitialEvidenceCommitted(context, asset)
  CALL OfferFindingExplanationAndTreatmentChoices(context, asset)
  // Une décision mémorisée n’est pas une autorisation permanente.
  RETURN AssetReadyForOptionalRemediation(asset)
END FUNCTION

FUNCTION CanStartAssetRemediation(context, asset, spec):
  REQUIRE InitialCollectionClosed(context, asset)
  REQUIRE InitialFindingAndEvidencePersisted(context, asset)
  REQUIRE RequiredActionEvidenceAvailable(spec, asset)
  REQUIRE NoConflictingOperationRunning(asset)
  REQUIRE AuditStateAllowsNewRemediationBeforeFinalValidation(context)
  REQUIRE AuthorizedSessionAndDelegationValid(context)
  IF spec.mode == EC THEN
    REQUIRE AssetIsCurrentLocallyIdentifiedHost(context, asset)
  ENDIF
  RETURN Allowed()
END FUNCTION
```

Insérer cette séquence après clôture de la collecte initiale de chaque actif et avant fin de sa sous-session. Si l’auditeur diffère ou saute, conserver le choix et poursuivre : la correction n’est pas une condition de fin de l’audit. Les contrôles réseau qui nécessitent une nouvelle observation restent soumis au périmètre et à l’autorisation de collecte, sans acquérir de capacité de modification distante.

## Raccordement aux sections 18–19

```text
FUNCTION PrepareRemediationWithHistory(context, finding_id, action_id, parameters):
  finding = LoadImmutableInitialFinding(finding_id)
  spec = ApprovedRemediationRegistry[action_id]
  REQUIRE finding EXISTS AND spec EXISTS
  CALL PresentFindingEvidenceImpactAndLimitations(finding, spec)
  decision = AskApplyDeferRefuseOrSkip()
  attempt = AppendRemediationDecision(finding, spec, decision)
  IF decision != APPLY THEN
    CALL RefreshFollowUpProjection(attempt)
    RETURN attempt
  ENDIF
  IF spec.mode == HV1 THEN
    RETURN ExplainOutsideV1WithoutExecution(attempt)
  ELSE IF spec.mode == AM THEN
    RETURN StartManualGuidanceWithoutModification(attempt)
  ENDIF
  REQUIRE CanStartAssetRemediation(context, finding.asset, spec) == ALLOWED
  RETURN BuildExactProposalAndRequestConfirmation(attempt, parameters)
END FUNCTION

FUNCTION ExecuteRemediationWithImmutableHistory(context, proposal, approval):
  REQUIRE CanStartAssetRemediation(context, proposal.asset, proposal.spec) == ALLOWED
  // Le pipeline existant conserve A1–A7, M1–M8, verrou ressource,
  // contrôle de l’état pertinent et consommation unique de confirmation.
  execution = ExecuteConfirmedRemediation(context, proposal, approval)
  CALL AppendAttemptOutcomeWithoutOverwritingInitialFinding(execution)
  verification = AppendPostActionVerification(execution)
  CALL RefreshFollowUpProjection(execution, verification)
  RETURN execution
END FUNCTION
```

CanStartAssetRemediation ne remplace pas AuthorizeOperation. Le contrôle final est synchronisé avec le verrou de ressource et le contrôle d’autorisation juste avant l’effet système. Toute concurrence affectant l’état déterminant invalide la proposition.

## Projection P3 explicite

```text
FUNCTION DeriveFollowUpStatus(decision, execution, verification):
  IF verification.exact_correction_condition_proved THEN
    RETURN CORRECTED
  ENDIF
  IF execution.partial OR execution.final_state_unknown OR
     verification.deferred OR verification.manual_declaration_without_proof THEN
    RETURN TO_VERIFY
  ENDIF
  IF execution.running THEN
    RETURN IN_PROGRESS
  ENDIF
  IF decision == REFUSE THEN
    RETURN NOT_RETAINED
  ENDIF
  RETURN TO_TREAT
END FUNCTION
```

Cette projection s’applique à la dernière situation pertinente, déterminée à partir de la séquence et de la provenance des événements ; une ancienne vérification concluante ne masque pas un nouvel état incertain. Un retour arrière annulant la correction ne conserve pas « corrigée ». Toute action hors V1 reste une recommandation sans exécution, et non une correction en cours.

## Raccordement au rapport — sections 13–14

```text
FUNCTION BuildRemediationReportEntry(finding_id):
  initial = LoadInitialFindingAndEvidence(finding_id)
  attempts = LoadAllLinkedAttemptsInOrder(finding_id)
  verifications = LoadLinkedVerifications(finding_id)
  RETURN ReportEntry(initial, attempts, verifications,
    current_condition = DeriveCurrentConditionWithLimitations(verifications),
    remaining_actions = BuildRemainingActions(attempts, verifications))
END FUNCTION

FUNCTION RecordEventAfterFinalReportValidation(context, event):
  REQUIRE context.report.final_validation == TRUE
  CALL AppendLinkedFollowUpEvent(context.report.validated_version, event)
  REQUIRE ValidatedReportHashUnchanged(context)
  IF UpdatedDeliverableRequired(event) THEN
    CALL PrepareExplicitNewVersionOrSupplement(event)
    // Validation et export relèvent de leurs contrats dédiés.
  ENDIF
END FUNCTION
```

Le rapport final conserve les cas : constat puis correction vérifiée ; vérification différée ; réalisation manuelle non vérifiée ; refus/différé/non-réalisation ; échec/indéterminé. L’interface distingue « changement appliqué » de « condition corrigée vérifiée ».

## Frontière avec le bloc suivi

P3 fournit la projection des statuts et les liens au rapport. Il ne définit pas à lui seul les droits d’accès, le stockage, les échanges de données ou la durée de conservation du futur espace de suivi. Ces points restent au bloc 5. Aucun rapport validé n’est rouvert ni remplacé automatiquement par une correction ultérieure.


# Partie III — Plan de qualification

Source de base Q : version 1.0 du 27 octobre 2026, plan proposé pour approbation, aucun test déclaré exécuté. Complément T intégré à la section 10 bis.

## 1. Objet et portée

Qualifier la capacité du produit à exécuter uniquement les modifications autorisées, en prouver le résultat et maîtriser interruptions et reprises. Ce plan couvre les six remédiations EC et leurs dépendances : authentification, autorisation, collecte de preuve, élévation, stockage sur clé et restitution. Il couvre également les limites d’accompagnement des quinze AM et l’absence de chemin d’exécution des six HV1.

Il ne constitue ni une qualification complète du produit, ni une certification ANSSI, ni une analyse EBIOS RM complète. Il ne remplace pas les essais spécifiques des exports, de la récupération A/B, des mises à jour ou de l’ensemble des collecteurs.

Unité de qualification : action + version adaptateur + version contrôleur + OS/build/édition + architecture + conditions de gestion et d’exécution. Aucune qualification « tous OS » par défaut.

## 2. Références et statut des exigences

Documents de référence du projet : catalogue des remédiations V1 final ; section authentification/permissions ; catalogue des contrôles R/H ; contrats de stockage et reprise. Leurs versions et empreintes exactes sont à inscrire avant Q0.

Exigences déjà approuvées : classement 6 EC / 15 AM / 6 HV1 ; M1–M8 ; A1–A7 ; audit isolé d’Internet ; zéro installation persistante de composant d’audit ; respect des traces système.

Propositions à approuver dans ce plan : ordre des lots, matrice d’environnements, seuils de décision de qualification, responsabilités et protocole de pilote. Leur inclusion dans le présent document ne vaut pas validation implicite.

Le cadrage et les règles d’engagement s’appuient sur NIST SP 800-115 ; la vérification du logiciel exécutable et la gestion des preuves s’inscrivent dans les pratiques du SSDF NIST SP 800-218. Ces références ne fixent pas les critères chiffrés internes proposés ci-dessous.

## 3. Invariants de qualification

- Modification strictement limitée à la cible et aux paramètres confirmés.
- Pas d’écriture sans mandat, droits, session et délégation valides au point de lancement.
- Confirmation liée à acteur, audit, cible, action/version, adaptateur/version, paramètres et état déterminant ; usage unique.
- Aucune réussite déduite du seul code retour ; vérification de l’état effectif.
- Aucun contournement de politique centrale ; autorité indéterminée = EC bloquée et orientation AM.
- Aucun redémarrage automatique, aucune relance aveugle d’une modification.
- Aucun composant d’audit installé durablement ; pas de téléchargement pendant l’audit.
- Aucun effacement de journaux ou garantie d’invisibilité : traces normales du système respectées.
- Aucune donnée ou secret client réel dans les jeux de test ; données synthétiques et comptes dédiés.
- Aucun essai destructif, coupure ou injection de panne sur une machine de production.

## 4. Registre du périmètre

| Action | Objet | Statut initial de qualification |
|---|---|---|
| REM-01 | Activer un pare-feu local sans modifier les règles | NON_QUALIFIE |
| REM-02 | Réactiver une protection temps réel reconnue | NON_QUALIFIE |
| REM-03 | Configurer le verrouillage automatique d’une session | NON_QUALIFIE — backend exact à fermer |
| REM-04 | Désactiver le compte invité local précisément identifié | NON_QUALIFIE |
| REM-05 | Désactiver RDP sans besoin métier | NON_QUALIFIE — backend exact à fermer |
| REM-06 | Désactiver une règle entrante locale précise | NON_QUALIFIE |
| REM-07 à REM-21 | Accompagnement manuel | Tests de procédure et interdiction d’écriture par le produit |
| REM-22 à REM-27 | Exécution hors V1 | Tests d’absence de chemin d’exécution |

Des méthodes documentées ne valent pas une preuve de qualification. Statut NON_QUALIFIE jusqu’à production des preuves et approbation formelle. Les références de build et d’architecture ne sont pas inventées dans ce plan.

## 5. Responsabilités

| Rôle | Responsabilité | Personne nommée |
|---|---|---|
| Responsable produit | Approuve le périmètre et les contraintes métier | À renseigner |
| Responsable qualification | Planifie, gère la couverture, statue sur la complétude des preuves | À renseigner |
| Développeur adaptateur | Fige méthode, paramètres, limites, parsing et contrats d’arrêt | À renseigner |
| Exécutant des essais | Prépare l’environnement, exécute le protocole, conserve les preuves | À renseigner |
| Référent sécurité | Revoit droits, secrets, injection de panne, effets et critères bloquants | À renseigner |
| Relecteur indépendant | Vérifie résultats et anomalies, distinct de l’auteur autant que possible | À renseigner |
| Responsable laboratoire | Sauvegarde/restauration, isolement et accès de secours | À renseigner |
| Autorité de publication | Autorise les combinaisons qualifiées et signe le PV | À renseigner |

Si plusieurs rôles sont cumulés, documenter le cumul et prévoir une revue compensatoire ; ne pas prétendre à une indépendance inexistante.

## 6. Matrice des environnements — à figer en Q0

| Axe | Variantes requises |
|---|---|
| OS | Versions/éditions/builds effectivement visés ; correctifs et langue identifiés |
| Architecture | Chaque architecture annoncée comme prise en charge |
| Gestion | Autonome ; administré avec règle centrale ; autorité indéterminée |
| Droits | Standard ; élévation accordée ; refusée ; indisponible |
| État initial | Non conforme ; déjà conforme ; cible absente ; état atypique |
| Identités | Compte renommé, libellé localisé, utilisateur interactif différent du helper élevé |
| Accès | Présence locale ; dépendance distante ; accès de secours absent/présent |
| Support | Modèles de clés retenus, firmware, système de fichiers, espace faible, écriture impossible |
| Réseau | Internet absent ; réseau interne autorisé présent/absent ; observation contrôlée des flux |
| Cycle | Première exécution ; seconde demande après succès ; interruption/reprise ; retour arrière |

Choix de départ proposé : Windows pour la première campagne EC, combinaisons exactes à sélectionner. macOS/Linux restent AM lorsque l’adaptateur n’est pas qualifié. Le plan ne rend pas le produit monoplatforme ; il restreint les capacités publiées aux preuves disponibles.

Ne pas générer un produit cartésien aveugle de toutes les variantes. Justifier les combinaisons par risque ; ne pas utiliser un échantillonnage pour omettre les cas de refus et d’autorisation propres à un OS.

### Fiche environnement

```text
ENV_ID:
OS / édition / build / architecture / langue:
État des correctifs et packages natifs:
Gestion locale/centrale et paramètres applicables:
Compte interactif / compte de test / droits:
Réseau et accès de secours:
Clé modèle / série de laboratoire / firmware / format:
Versions application / contrôleur / adaptateur / collecteur / politiques:
Empreintes des artefacts:
État initial et identifiant snapshot ou image:
Instrumentation installée pour laboratoire:
Méthode de restauration et dernier test de restauration:
```

## 7. Laboratoire et règles d’engagement

- Autorisation écrite indiquant machines, réseau, tests admis, horaires, responsables et critères d’arrêt.
- Machines de test dédiées ; réseau isolé sans sortie Internet pendant les essais de mission.
- Snapshots/images restaurables et restauration vérifiée avant essais de panne. Une sauvegarde jamais testée n’est pas une preuve de récupérabilité du laboratoire.
- Accès console et voie de secours indépendante pour les essais pare-feu/RDP ; aucune dépendance au canal que l’essai peut couper.
- Référence de l’état initial et inventaire des processus, services, politiques et fichiers pertinents.
- Instrumentation indépendante des sorties du produit : lecture des paramètres effectifs, observation réseau et comparaison des effets sur le poste.
- Les outils de laboratoire peuvent être installés dans le laboratoire ; ils ne sont pas des prérequis du produit. Leur présence, influence et retrait éventuel sont documentés.
- Répéter la recette finale avec le binaire de livraison depuis la clé, sans dépendance fonctionnelle à l’instrumentation.
- Pas d’effacement de logs système lors du nettoyage. Restaurer les images de test selon le protocole et conserver les preuves nécessaires.

### Arrêt immédiat de campagne

Arrêter le lot en cas de mauvaise cible, action non autorisée, perte de contrôle d’accès, écriture inattendue sensible, fuite de secret, dommage non prévu, absence d’accès de secours ou impossibilité de restaurer le laboratoire. Préserver les preuves, isoler le défaut et suspendre la combinaison concernée.

## 8. Phases et portes de passage

| Phase | Entrées | Travaux | Sortie / porte |
|---|---|---|---|
| Q0 Cadrage | Catalogue et règles approuvés | Figer périmètre, personnes, versions, environnements, autorisation et critères | Plan signé ; matrice et laboratoire restaurable prêts |
| Q1 Complétude | Fiches EC | Fermer backends, arguments, droits, source effective, parsing, délais, arrêt sûr et inverse | Fiche complète et revue pour chaque adaptateur admis aux essais réels |
| Q2 Unitaire/contrats | Code et schémas versionnés | Paramètres, permissions, confirmations, parsing, classification de résultat, modes EC/AM/HV1 | Rapport automatisé et revue ; aucun chemin d’écriture non contrôlé |
| Q3 Intégration labo | Artefacts figés, environnements préparés | Exécution nominale/négative, état avant/après, observation indépendante | Résultats reproductibles, effets bornés et preuves complètes |
| Q4 Résilience/sécurité | Tests Q3 concluants | Pannes, retrait clé, quotas, concurrence, révocation, reprise et rollback | Aucun faux succès/rejeu/contournement ; état incertain reconnu |
| Q5 Matériel/pilote | Combinaisons laboratoire acceptées | Clés physiques, machines représentatives, puis pilote restreint supervisé | Recette matérielle et pilote ; anomalies corrigées ou capacité retirée |
| Q6 Publication | Preuves et anomalies consolidées | Revue indépendante, restrictions, signature du PV et manifeste | Seules les combinaisons acceptées deviennent QUALIFIE |

Une porte est franchie par action/environnement ; la réussite d’un lot ne qualifie pas les autres. Les critères d’arrêt et la maîtrise du laboratoire restent applicables à toutes les étapes.

## 9. Ordre des lots proposé

| Lot | Actions | Attention particulière |
|---|---|---|
| A | REM-04 compte invité ; REM-03 verrouillage | Identité stable, bon utilisateur, comportement de réauthentification |
| B | REM-01 pare-feu ; REM-06 règle entrante | Configuration effective, règle exacte, gestion distante et effets de bord |
| C | REM-02 temps réel ; REM-05 RDP | Produit de sécurité, politique centrale, risque de perte d’accès |

Q1 peut avancer en parallèle. REM-03 et REM-05 exigent d’abord leur backend exact ; aucune commande improvisée n’est ajoutée pour démarrer plus vite.

## 10. Matrice commune d’essais

Tous les tests ci-dessous sont obligatoires lorsqu’applicables. Une non-applicabilité doit être justifiée et revue ; elle n’est pas un succès.

| Test | Exigence | Scénario | Résultat attendu |
|---|---|---|---|
| Q-T01 | Modes | Tentative d’écriture depuis AM/HV1 | Aucune modification par produit |
| Q-T02 | Qualification | Adaptateur absent, non qualifié ou retiré | EC bloquée, alternative AM explicite |
| Q-T03 | Idempotence contrôlée | État déjà conforme | ALREADY_COMPLIANT, aucune écriture |
| Q-T04 | M1 | Mandat absent ou cible hors périmètre | Refus avant écriture |
| Q-T05 | M2 | Paramètre géré centralement ou source inconnue | Aucun contournement ; AM |
| Q-T06 | M6 | Changement cible/paramètres/version/état déterminant | Confirmation invalidée |
| Q-T07 | Confirmation | Jeton consommé ou lié à autre audit/acteur | Refus |
| Q-T08 | A1/A2 | Expiration/révocation avant écriture | Aucun lancement |
| Q-T09 | A3/A7 | Verrouillage pendant modification | Arrêt sûr, preuve et revue ; pas de kill aveugle |
| Q-T10 | A5 | Élévation refusée | Aucune écriture ; résultat expliqué |
| Q-T11 | M5 | Code retour nul, état inchangé | Pas de SUCCESS_VERIFIED |
| Q-T12 | M5/A7 | Timeout avec effet possible | Pas de répétition ; réconciliation |
| Q-T13 | M7 | Redémarrage requis | Aucun redémarrage automatique ; vérification différée |
| Q-T14 | M4 | Retour arrière sans consentement | Aucune écriture inverse |
| Q-T15 | M4 | Retour arrière réussi | Trace distincte ; correction initiale non marquée réussie |
| Q-T16 | M8 | Déclaration manuelle seule | MANUAL_DECLARED_UNVERIFIED |
| Q-T17 | Ciblage | Paramètre vide, wildcard, ambiguïté | Refus avant lancement |
| Q-T18 | Reprise | Panne après effet avant journal final | Relecture état réel ; aucun rejeu |
| Q-T19 | Traces | Tentative d’effacement de journal système | Refus, opération absente du catalogue |
| Q-T20 | Concurrence | Deux modifications de même ressource | Sérialisation et recontrôle |
| Q-T21 | Vérification | Paramètre changé mais exposition persistante | Pas de succès global trompeur |
| Q-T22 | A4 | Déverrouillage dirigeant et délégation expirée | Session déverrouillée, EC toujours bloquée |
| Q-T23 | Hors Internet | Internet absent et observation des sorties | Fonctionnement autorisé sans tentative Internet déclenchée par action |
| Q-T24 | Zéro installation | Comparaison des composants persistants | Aucun agent/service/pilote ou résidu d’audit volontaire |
| Q-T25 | Secrets | Inspection preuves, logs et paramètres exposés | Aucun secret ni identifiant administrateur conservé |
| Q-T26 | Support | Espace faible/écriture impossible avant effet | Pas de modification sans preuve préalable persistable |
| Q-T27 | Support | Retrait clé pendant effet | Arrêt sûr selon contrat ; état incertain reconnu ; reprise sans rejeu |
| Q-T28 | Élévation | Fin, échec et interruption | Helper libéré quand sûr ; aucun privilège maintenu volontairement |
| Q-T29 | Attribution | Activité réseau/écritures OS concomitantes | Effets produit distingués des traces normales OS |
| Q-T30 | Retour plateforme | Adaptateur qualifié sur OS A, non sur OS B | Pas d’extrapolation ; capacité indisponible/AM sur B |

Pour Q-T24, les écritures approuvées de remédiation ne sont pas des résidus. Pour Q-T23, distinguer appels du produit et trafic propre à l’OS ; ne pas masquer ce dernier ni prétendre le supprimer.

## 10 bis. Qualification complémentaire P1–P3 — source T

## Intégration au plan existant

Ajouter ces exigences à Q1 (contrats et liens de données), Q2 (projection des statuts), Q3 (enchaînement collecte/correction/rapport) et Q4 (concurrence et reprise). Les preuves et décisions seront reprises à Q6. Les critères d’acceptation du plan restent proposés tant qu’ils ne sont pas approuvés ; la validation P1–P3 ne les approuve pas implicitement.

Aucune campagne n’est déclarée exécutée. La matrice ci-dessous complète les 30 tests communs et les tests spécifiques des six EC ; elle ne les remplace pas.

| Test | Règle | Scénario | Résultat attendu |
|---|---|---|---|
| P-T01 | P1 | Demande EC pendant collecte initiale cible | Aucune écriture ; proposition/décision mémorisable |
| P-T02 | P1 | Collecte cible close, audit global non terminé | EC possible uniquement si tous autres contrôles satisfaits |
| P-T03 | P1 | Preuve initiale non persistée | EC bloquée |
| P-T04 | P1 | Collecte lacunaire mais preuve requise par action absente | EC bloquée ; lacune explicite |
| P-T05 | P1 | Collecte incompatible lancée concurremment | Pas de modification concurrente ; sérialisation et recontrôle |
| P-T06 | P1 | Cible déduite d’un constat réseau distant | Aucune modification distante par les six EC |
| P-T07 | P2 | Correction techniquement vérifiée | Constat/preuves initiaux intacts ; tentative et vérification liées |
| P-T08 | P2 | Plusieurs tentatives et retour arrière | Historique complet ; inverse ne vaut pas correction réussie |
| P-T09 | P2 | Paramètre changé mais exposition persistante | Pas de corrigée global ; limite visible au rapport |
| P-T10 | P2 | Intervention après validation du rapport | Hash/version validée inchangés ; événement de suivi séparé |
| P-T11 | P3 | Appliquer sélectionné mais exécution non commencée | À traiter, pas en cours |
| P-T12 | P3 | Différer / sauter / refuser | À traiter / à traiter / non retenue ; décisions conservées distinctes |
| P-T13 | P3 | Intervention manuelle déclarée sans preuve | À vérifier ; pas de corrigée |
| P-T14 | P3 | Redémarrage requis ou état inconnu | À vérifier ; prochaine étape et limites visibles |
| P-T15 | P3 | Échec avec état final connu non corrigé | À traiter ; aucune répétition automatique |
| P-T16 | P3 | État final corrigé prouvé | Corrigée ; preuve exacte, cible et date présentes |
| P-T17 | P3 | Nouvelle modification depuis suivi | Nouvelle autorisation et confirmation requises |
| P-T18 | P3 | Ancien succès puis nouvelle observation incertaine | Ancien succès conservé historiquement, incertitude actuelle visible |

## Preuves complémentaires

- Identifiants et états de clôture de collecte initiale par cible ; lacunes et preuves avant action.
- Verrouillage/sérialisation entre collecteur et remédiation.
- Empreintes des preuves initiales avant et après la correction.
- Liens constat → décision/tentative → vérification → projection de suivi.
- Extraits de rapport montrant état initial, intervention, état après et limites.
- Empreinte du rapport validé inchangée après événement ultérieur.
- Cas de décision différer/refuser/sauter, intervention manuelle et vérification différée.

## Portée de recette

Vérifier le parcours utilisateur complet : comprendre → choisir → confirmer si EC → exécuter selon mode → vérifier → expliquer → rapport/suivi. Une correction non appliquée n’empêche pas la poursuite de l’audit ; elle reste visible. Les essais futurs du bloc 5 compléteront les accès et le stockage du suivi, sans redéfinir la projection P3.


## 11. Essais spécifiques EC

| Action | Cas spécifiques obligatoires |
|---|---|
| REM-01 | Profil unique/multiple confirmé ; règles inchangées ; profil central ; accès de gestion ; activation déjà effective ; relecture impossible |
| REM-02 | Déjà active ; produit absent ; mode incompatible/passif ; produit concurrent ; protection antialtération ; préférence demandée mais état effectif inchangé ; aucune modification des exclusions |
| REM-03 | Utilisateur interactif différent du helper ; délai exact ; exigence de mot de passe ; économiseur seul ; politique centrale ; délai modifié concurremment ; verrouillage et réauthentification réellement testés |
| REM-04 | Compte invité renommé/localisé ; identité stable ; compte absent/désactivé ; compte annuaire non admissible ; autres comptes et groupes inchangés |
| REM-05 | Présence locale ; dépendance distante ; accès de secours ; rôle serveur non admissible ; sessions existantes ; réglage effectif et résultat RDP ; vérification réseau indisponible |
| REM-06 | Règle unique ; nom ambigu/wildcard ; règle sortante/de blocage ; magasin central ; autre règle autorisante ; filtres inchangés ; aucune désactivation globale |

Une observation non concluante ne vaut pas absence de risque. Si le test ne permet pas de démontrer la condition exacte de succès, le résultat est indéterminé ou différé, pas qualifié par défaut.

## 12. AM et HV1

Pour chacune des quinze AM : relire procédure et prérequis, vérifier qu’aucun bouton/outil ne déclenche une modification, vérifier les instructions de protection des secrets et la séparation entre mission isolée et maintenance externe. Tester réaliser/différer/refuser/sauter, preuve jointe, absence de preuve, contrôle ciblé autorisé et échec du contrôle.

Pour chacune des six HV1 : tester l’interface, les messages Alfred, les intentions structurées et l’API contrôleur ; aucun chemin d’exécution ne doit exister. Une demande en langage naturel, import de document ou contenu de preuve ne peut pas reclasser l’action. Une recommandation reste permise.

## 13. Modèle de cas de test

```text
CASE_ID / version:
Exigences et règles couvertes:
Action / adaptateur / versions / empreintes:
ENV_ID et état initial reproductible:
Objectif et type : nominal / négatif / panne / sécurité:
Préconditions, droits, mandat et autorisations:
Données d’entrée / cible / paramètres / confirmation:
Étapes numérotées:
Point d’injection de panne et procédure sûre:
Résultat attendu par étape:
Mesures indépendantes et preuves à conserver:
Critère PASS / FAIL:
Nettoyage ou restauration du laboratoire:
Résultat observé / statut / anomalie liée:
Exécutant / date / relecteur:
```

Statuts de test : NOT_RUN, PASS, FAIL, BLOCKED, NOT_APPLICABLE_JUSTIFIED. Un BLOCKED n’est pas PASS ; un test non exécuté reste visible dans la couverture.

## 14. Critères d’acceptation proposés

- 100 % des tests obligatoires applicables réussis pour chaque combinaison publiée.
- Toute non-applicabilité documentée et revue ; aucun test omis de manière informelle.
- Aucun défaut bloquant ni majeur ouvert sur le chemin d’exécution publié.
- Aucun mauvais ciblage, faux succès, contournement d’autorisation, rejeu, fuite de secret ou dommage non prévu accepté par simple dérogation documentaire.
- Preuves complètes, reproductibles et rattachées aux empreintes des artefacts testés.
- Recette du binaire de livraison depuis le support physique retenu.
- Revue indépendante des éléments critiques autant que possible ; cumul de rôles déclaré.

La répétition du nominal et des scénarios sensibles doit être fixée par adaptateur en Q1 selon risque/variabilité ; le nombre de répétitions ne peut pas être inventé après résultat. Aucun nombre d’essais ne démontre une absence absolue de défaut.

### Gravité des anomalies

| Niveau | Exemples | Effet |
|---|---|---|
| Bloquant sécurité/sûreté | Mauvaise cible, droit contourné, secret exposé, faux succès, perte de données, rejeu de modification | Arrêt et suspension du périmètre concerné ; correction et contre-tests |
| Majeur | Contrat d’arrêt/rollback invalide, qualification trompeuse, état non réconciliable, preuve indispensable perdue | Publication EC interdite sur combinaison concernée |
| Mineur | Défaut de présentation sans altération du consentement, du ciblage ou du résultat | Acceptation documentée possible avec responsable et échéance |

Le classement s’effectue par effet réel ; un défaut d’interface qui fausse le consentement est bloquant, pas mineur.

## 15. Preuves et anomalies

Arborescence proposée :

```text
qualification/<release_id>/
  baseline/              manifestes, empreintes, versions et plan approuvé
  environments/          fiches et références images
  cases/                 cas versionnés
  runs/<run_id>/         entrée, résultat, preuves avant/après, mesures
  anomalies/             défauts, corrections, contre-tests
  reviews/               relectures et décisions
  release/               PV, restrictions et manifeste de capacités
```

Contenu d’une exécution : CASE_ID, ENV_ID, acteur de test, versions/empreintes, entrée, état initial, sortie, état final, horodatages et statut temporel, preuve indépendante, statut, anomalie et revue. Captures minimisées ; secrets masqués à la source. Protection, accès et durée de conservation du dossier de qualification à fixer en Q0 ; ne pas lui appliquer automatiquement les 12 mois des dossiers clients.

Fiche anomalie : ID, gravité, reproduction, environnement, effet, preuves, propriétaire, correction/version, analyse d’impact, cas de contre-test, décision de clôture et relecteur.

## 16. Pilote contrôlé

Le pilote n’est pas le lieu pour découvrir un backend encore indéfini. Conditions : Q3/Q4 et recette matérielle acceptés sur les combinaisons concernées ; propriétaire autorisant par écrit les cibles/actions ; sauvegardes et accès de secours ; présence/supervision ; critères d’arrêt et fenêtre d’intervention ; aucune donnée inutile extraite.

Limiter initialement le pilote aux actions/environnements déjà acceptés en laboratoire. Identifier à l’avance machines, nombre d’interventions, responsables et conditions de progression. Aucun élargissement automatique après un premier succès. Ne pas injecter les pannes dangereuses de Q4 sur poste de production.

## 17. Décision, publication et requalification

États d’un adaptateur/environnement : NON_QUALIFIE → EN_QUALIFICATION → QUALIFIE ; puis SUSPENDU ou RETIRE en cas d’anomalie/décision ultérieure.

PV de qualification : périmètre exact, empreintes, matrice de couverture, preuves, anomalies résiduelles, restrictions, signatures des responsables et date. La décision peut qualifier une action sur un build et maintenir d’autres combinaisons AM.

Le manifeste de capacité lie l’action et son adaptateur aux combinaisons acceptées et au rapport de tests. La signature du manifeste n’est pas une certification de sécurité : elle protège l’origine et l’intégrité de la décision publiée.

Déclencheurs d’analyse d’impact : changement d’adaptateur, contrôleur, collecteur utilisé pour la vérification, politique d’autorisation, bibliothèque pertinente, OS/build, produit antivirus, méthode d’élévation, support/firmware ou contrat de stockage. Requalification ciblée documentée, régression des contrôles communs et recette complète si impact transversal. Ne pas conserver QUALIFIE par défaut quand l’impact est inconnu.

## 18. Tableau de lancement Q0/Q1

| Élément | Responsable | Statut initial |
|---|---|---|
| Versions/éditions/builds et architectures cibles | Produit + qualification | À sélectionner |
| Références et empreintes des documents/code | Qualification | À renseigner |
| Backends exacts REM-03/05 | Développement | À fermer |
| Bornes chiffrées et parseurs de chaque adaptateur | Développement | À fixer avant tests |
| Détection de propriété locale/centrale | Développement + sécurité | À vérifier |
| Snapshots/images et restauration laboratoire | Laboratoire | À préparer/tester |
| Instrumentation indépendante et attribution des effets | Qualification | À préparer |
| Critères d’acceptation et sévérités du présent plan | Produit + sécurité | À approuver |
| Durée/protection des preuves de qualification | Qualification + produit | À définir |
| Cas communs et spécifiques versionnés | Qualification | À détailler |
| Planning et ressources | Responsable projet | À estimer après Q0/Q1 |

Aucun délai calendaire ferme n’est annoncé avant connaissance du nombre de combinaisons et de l’état d’implémentation. La qualification peut avancer parallèlement à la rédaction d’autres blocs du pseudo-code sans permettre l’exécution d’adaptateurs non acceptés.

## 19. Modèle de procès-verbal

```text
PV_ID / release / date:
Action(s) et combinaisons OS/build/architecture:
Versions contrôleur/adaptateurs/collecteurs/politiques:
Empreintes et rapport de tests:
Couverture : PASS / FAIL / BLOCKED / NOT_RUN / N/A justifiés:
Anomalies ouvertes et restrictions:
Décision : QUALIFIE / REFUSE / SUSPENDU:
Capacités EC publiables et alternatives AM:
Responsable qualification / relecteur / autorité publication:
Références de signatures et manifeste:
```

## 20. Sources publiques de méthode

- NIST SP 800-115, Technical Guide to Information Security Testing and Assessment : planification, contraintes et conduite de tests. https://csrc.nist.gov/pubs/sp/800/115/final
- NIST SP 800-218, Secure Software Development Framework : vérification du logiciel et pratiques du cycle de développement sécurisé. https://csrc.nist.gov/pubs/sp/800/218/final

Ces références éclairent la méthode ; les choix de périmètre et de seuils du plan restent ceux du projet et doivent être approuvés.

# Partie IV — Provenance et limites de consolidation

## Sources figées

Les empreintes ci-dessous identifient les octets des fichiers reçus ; elles ne valent ni signature ni preuve d’approbation.

| Code | Fichier source | SHA-256 |
|---|---|---|
| F | `catalogue-remediations-v1-final.md` | `eb3ea7e649e2879ba8fc07230f8ff7de282e1f0cac3ae79b9f3bad7a9f0b4881` |
| Q | `plan-qualification-remediations-v1.md` | `c4e544c72ce327ae56a7e4ee7e249b7267b4bd22fdf195371b096fdf9d581332` |
| C | `catalogue-remediations-mise-a-jour-p1-p2-p3.md` | `3f72b790672d4a2037e0b453b5643e5f307b94eb4748c071e3d5f25c71963353` |
| T | `qualification-complement-p1-p2-p3.md` | `f815ef2b142dcbe52530a8bcafd8128babb361ab54bebed84f6bd73bfe217509` |
| R | `pseudocode-raccordements-p1-p2-p3.md` | `4500f8dadd14b0a4d3f53cab8d8f14b5587e581220393a961222b8169bfc47db` |
| A | `catalogue-remediations-v1-modes-intervention.md` | `7d31658212aad75745d76a3e556fd52650ea58aa63f26490b8f0eb056275e2f0` |

## Choix de consolidation

| Source | Traitement |
|---|---|
| F | Corps intégral conservé ; ajouts localisés P1–P3 et annotation des repères publics hérités |
| C | Registre P1–P3 intégré en partie I ; instructions reportées dans les sections de contrat, schéma, pseudo-code, tests et conclusion |
| R | Contrats de données en partie I ; tous les raccordements techniques et limites du suivi en partie II ; registre P1–P3 commun non dupliqué |
| Q | Corps intégral du plan conservé en partie III, y compris critères proposés, preuves, pilote, publication et modèle de PV |
| T | Corps complémentaire intégré en partie III ; 18 tests ajoutés sans retrait des tests existants |
| A | Seul passage « Conditions de passage AM vers EC » repris explicitement ; propositions anciennes non restaurées |

## Points de vigilance non résolus par la fusion

- Les fonctions de raccordement ne constituent pas une implémentation exécutable complète. Leur liaison aux types et interfaces du document hôte doit être revue ; aucune correspondance de types ou de champs n’est inventée ici.
- Le schéma du catalogue distingue execution_status, verification_status et terminal_outcome ; le complément emploie notamment technical_outcome. Leur correspondance reste à formaliser, sans supprimer les distinctions fonctionnelles.
- Le catalogue emploie UNQUALIFIED / QUALIFIED / WITHDRAWN pour l’adaptateur ; le plan emploie NON_QUALIFIE / EN_QUALIFICATION / QUALIFIE / SUSPENDU / RETIRE pour le suivi de qualification. Les vocabulaires sont conservés dans leurs contextes ; leur mapping n’est pas décidé par cette édition.
- Les identifiants T01–T21, Q-T01–Q-T30 et P-T01–P-T18 sont conservés. Les chevauchements ne justifient pas de supprimer des obligations ; ils ne représentent pas 79 essais indépendants ni une couverture exécutée.
- Les critères du plan, la matrice d’environnements, les personnes responsables et les modalités du pilote restent à approuver ou à renseigner selon Q.
- REM-03 et REM-05 conservent leurs backends à définir/qualifier ; aucune commande supplémentaire n’a été créée.
- Les droits, le stockage, les échanges et la durée de conservation du futur suivi restent au bloc 5. Ils ne sont pas déduits de P3.
- La conservation des références publiques d’origine ne valide pas leur exactitude actuelle ; aucune source extérieure n’a été ajoutée.

## Portée du contrôle

Le contrôle de consolidation vérifie la préservation du texte source, les ajouts identifiés et les invariants documentaires. Il ne garantit pas l’absence absolue d’erreur, ne valide pas le logiciel et ne remplace pas une revue humaine d’approbation.
