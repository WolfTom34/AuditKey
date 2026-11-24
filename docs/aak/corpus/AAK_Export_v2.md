# Document maître — Bloc 4 : Exports

Alliance Audit Key / Alfred — Projet Audit Sécurité

Identifiant documentaire : AAK-B4-EXPORTS-MASTER
Révision éditoriale : 2.0 — 29 octobre 2026
Référence des décisions consolidées : 27 octobre 2026
Statut : référence documentaire pour implémentation — révision corrective V2 ; qualification non exécutée.

## Préliminaires — Maîtrise documentaire

### Objet et portée

Ce document regroupe le socle E1–E5, les décisions de gouvernance S1–S4/R1–R5, les spécifications finales T1–T7, les paramètres, les schémas et les matrices de qualification du bloc Exports. Il ne remplace pas le pseudo-code général d’audit, les contrats détaillés A/M/P non transmis ni le bloc 5 Suivi.

Il s’agit d’une consolidation éditoriale des documents joints et des fragments T1–T7 transmis dans la conversation, et non d’une concaténation binaire d’un fichier T1–T7 original. Les schémas sont réassemblés à partir des trois fragments de l’annexe B ; leur présentation est régénérée, sans ajout de contrainte technique implicite. Les exemples sont des fixtures de forme, non des exports valides. Les modèles avec valeurs nulles restent à renseigner.

Les chapitres 1 à 13 et annexes A à H constituent la référence consolidée ; l’annexe J décrit la révision et ses contrôles documentaires. L’annexe I conserve les cinq pièces initiales à des fins de provenance uniquement : leurs anciennes propositions ou mentions ouvertes ne prévalent pas sur les décisions finales. Une contradiction non explicitement résolue est inscrite au registre H ; elle n’autorise aucun contournement.

### Historique et portée de la révision 2.0

Cette révision part du fichier Markdown V1 effectivement retransmis par l’utilisateur, et non d’une nouvelle reconstruction des fragments T1–T7. Elle restaure les précisions utiles identifiées par la revue : raccordements, transitions, modèles, vérification interdocuments, conservation et traçabilité ET. Elle ne modifie ni le profil runtime approuvé, ni les schémas JSON, ni les 76 cas parents, ni leurs statuts, ni les archives historiques.

Les corrections de pseudo-code explicitent les contrats déjà exigés par E6/T5/T6 ; elles ne constituent pas une implémentation ou une validation de sécurité. Les helpers nouveaux dans la rédaction doivent être implémentés, revus et testés. Les compléments de tests de l’annexe G sont des variantes proposées, non des cas exécutés ou de nouveaux choix cryptographiques.

Les nouveaux sous-chapitres précisent les règles du corps courant. Les anciennes formulations des archives I restent historiques. Le détail des changements et de leurs contrôles figure en annexe J.

### Statuts

- Validé : choix accepté et destiné à l’implémentation.
- Spécifié : contrat décrit ; une fonction symbolique n’est pas du code livré.
- À instancier : matériel, versions, environnements, responsables ou preuves non fournis.
- Qualifié : uniquement après campagne exécutée, preuves et décision pour une combinaison exacte.

T1–T6 sont validés pour implémentation selon le document consolidé fourni. T7 est préparé, non exécuté. Aucun environnement, matériel ou logiciel n’est déclaré qualifié ici. Les vérifications documentaires réalisées pour cette livraison sont précisées en annexe E ; elles ne modifient aucun statut T7.

### Glossaire

A : support opérationnel et environnement protégé de travail ; la capacité de signature matérielle doit être spécifiquement qualifiée. B : sauvegarde client distincte de l’export. Alfred : assistant sans autorité d’autorisation ni accès à la valeur des secrets. Profil : politique de divulgation ; format : représentation technique. Dérivé : artefact issu d’une source validée, avec identité/révision propres. Tentative : opération identifiée liée à un plan et un accord. Publication : fichiers écrits et vérifiés. Remise : opération destinée à un tiers ; elle ne prouve ni réception ni ouverture. « Final » qualifie l’export du rapport validé, non une qualification juridique ou logicielle.

### Sommaire

1. Périmètre et raccordements
2. Exigences fonctionnelles et contenu
3. Acteurs, droits et confirmation
4. Parcours et lecteur
5. Architecture et pilotage
6. Formats et intégrité
7. Signature et confiance
8. Secrets
9. Ressources et publication
10. Échecs, reprise et clôture
11. Pipeline et pseudo-code
12. Qualification et activation
13. Instanciation et changements
Annexes A à J : paramètres, schémas, tests, modèles, contrôles, traçabilité, couverture, écarts, archives, historique et contrôles V2.

## 1. Périmètre du bloc Exports et raccordements

Trois livrables de base : PDF de lecture, JSON signé et bundle complet chiffré/signé. Le format ne détermine pas le profil : PDF et JSON peuvent être internes détaillés ou partageables. Le dossier complet reste soumis aux droits et à la collecte autorisée.

La génération finale part d’un rapport validé et d’un snapshot cohérent figé. Elle se raccorde aux faits, constats, historiques de décisions/interventions/vérifications, index de preuves et versions des règles. Une modification vivante ne réécrit pas la source validée. Un événement ultérieur produit, si nécessaire, un nouveau document/version selon son propre contrat.

A1–A7 : session, mandat et délégation valides avant lancement ; déverrouiller ne prolonge pas une délégation. Expiration, révocation et verrouillage interdisent de nouveaux travaux ; les opérations engagées suivent arrêt sûr et réconciliation. P2/P3 : préserver constat initial → décision → intervention → vérification → reste à traiter. AM déclarée n’est pas une correction vérifiée ; NOT_RETAINED ne vaut pas acceptation formelle de risque. Les règles M restent des raccordements à vérifier dans leur spécification complète.

Audit sans Internet, sans installation persistante de composant d’audit et sans clair de travail volontairement déposé sur poste. Respecter les traces normales du système ; ne pas effacer de journaux pour invisibilité. Aucune dépendance crypto en ligne ou téléchargement pendant mission.

Rapport validé, publication, remise, réception, ouverture, sauvegarde B et suivi sont indépendants. Les livrables internes obligatoires ne rendent pas une remise externe obligatoire. B en échec n’annule pas un export vérifié mais empêche la clôture complète prévue.

### 1.1 Contrats d’intégration au produit existant

La spécification E6 prévoit un raccordement à la section 30 du pseudo-code général. Cette référence est reprise comme point d’intégration hérité, non comme preuve que la section actuelle du logiciel a été vérifiée. Le pseudo-code général complet n’est pas joint ; son emplacement réel doit être confirmé avant modification.

La fonction générique `ExportControlledAuditBundle` doit être remplacée par un routage vers le pipeline contrôlé du chapitre 11, sans conserver un ancien chemin permettant de contourner le plan, l’aperçu, la confirmation ou la vérification finale. Les signatures exactes du wrapper existant et de ses appels sont à inventorier ; aucune API existante non fournie n’est inventée.

| Raccordement | Contrat d’intégration | Vérification attendue |
|---|---|---|
| Rapport/validation | Génération finale depuis version validée et snapshot correspondant | Aucun rapport brouillon ou source incohérente accepté |
| Facts/Rules et P2/P3 | Projection autorisée, cutoff, références et historique initial/tentatives/vérifications conservés | Pas de remplacement de l’avant par l’après ni faux CORRECTED |
| Session/mandat/délégation | Vérifications avant génération puis juste avant écriture externe | Contrôle initial seul insuffisant ; pas de relance après perte de droits |
| Routage d’export | ExportControlledAuditBundle vers Prepare/Confirm/GenerateVerifyPublish selon opération | Pas de voie alternative de remise moins protégée |
| Rapport/export/B | États et résultats conservés séparément | B n’invalide pas rapport/export et ne déclenche pas de répétition de remise |
| Clôture/suivi | Enregistrement de la fin artefacts+B avant éligibilité au suivi | Pas de bloc 5 déclaré implémenté ou clôturé par cette opération |

### 1.2 Frontières à maintenir

Une préparation ou génération interne et une remise externe ont des plans distincts correspondant à leurs destinations et droits. Cette séparation ne doit pas imposer un tiers pour terminer l’audit. Le sens des champs destinataire/autorisation en stockage interne reste à préciser dans H-03, sans introduire un destinataire fictif.

## 2. Exigences fonctionnelles et politiques de contenu

### 2.1 Décisions E1–E5

E1 : même divulgation PDF/JSON, métadonnées et annexes incluses ; réduction du détail sans modification trompeuse des conclusions ; dossier complet limité aux données autorisées collectées/conservées ; chronologie préservée ; dérivés identifiés ; aperçu exact et nouvelle confirmation après changement déterminant.

E2 : préparation selon droits ; final depuis rapport validé ; remise par dirigeant habilité ou délégation explicite couvrant profil/destinataire/destination ; accord à usage unique ; pas de lancement après expiration/révocation ; arrêt sûr ; brouillon externe interdit par défaut V1.

E3 : toute remise externe chiffrée ; stockage protégé sur A ; protection distincte source/B ; clé publique vérifiée ou secret aléatoire dédié ; canal secret distinct ; remise séparée par destinataire ; vérification locale ; aucun repli clair ni révocation rétroactive promise.

E4 : snapshot cohérent ; plan exact ; préparation protégée sur A ; contrôles sémantiques, signatures et intégrité ; aucun écrasement silencieux ; réussite après relecture effective ; échecs explicites ; nouvelle tentative/confirmation ; nettoyage si possible ; reçu sans secret ; graphe sans circularité.

E5 : identité source commune mais artefacts distincts ; source immuable ; dérivés versionnés ; remédiations conservées ; B distinct ; suivi référencé à la source validée ; conservation des copies gérées ; copies hors contrôle sous responsabilité destinataire ; incident de remise tracé.

### 2.2 Matrice consolidée

| Données | INTERNE_DETAILLE | PARTAGEABLE | DOSSIER_COMPLET |
|---|---|---|---|
| Audit/date/version | Inclus | Inclus | Inclus |
| Organisation | Identité client | Identité client ou variante anonymisée identifiée | Incluse |
| Méthode/périmètre/exclusions | Détaillés | Synthèse fidèle | Détaillés |
| Couverture/lacunes/limites | Incluses | Incluses sans atténuation | Incluses |
| Constats/priorités | Détails utiles | Synthèse moins technique | Inclus |
| Actifs | Inventaire utile | Agrégats, alias si nécessaire | Collecte autorisée complète |
| Noms/IP/MAC/séries | Selon besoin | Exclus par défaut | Preuves autorisées |
| Comptes | Métadonnées utiles | Exclus par défaut | Métadonnées autorisées, sans secrets |
| Services/ports/versions | Détails utiles | Familles/impact, sans cartographie exploitable | Détails collectés |
| CVE | Correspondance prouvée/limites | Sans association détaillée à actif identifiable | Provenance/base/version |
| Déclarations | Structurées nécessaires | Synthèse minimisée | Déclarations autorisées |
| Remédiations | Décisions, avant/après, limites | Synthèse fidèle/restes | Historique autorisé |
| Paramètres exécution | Si nécessaires | Exclus | Non secrets/versions |
| Preuves | Extraits sélectionnés/masqués | Pas brut ; extrait neutralisé indispensable seulement | Autorisées |
| Sorties brutes | Pas systématiques | Exclues | Si conservées selon politique |
| Journaux | Synthèse/références | Pas détaillés | Sans secrets |
| Intervenants | Identité selon nécessité | Rôle/organisation par défaut | Acteurs traçables |
| Versions | Interprétation des résultats | Méthode/références utiles | Manifestes, pas tous binaires imposés |
| Vérification | Informations pertinentes | Selon profil | Incluse |

Codes, clés privées, tokens, secrets administrateur, clés source DEK/KEK, matériel de récupération B et contenu privé exclu ne sont pas exportables. Les références de validation ne contiennent pas de secret d’authentification. Noms, chemins, reçus et métadonnées ne réintroduisent pas les données retirées. Les choix « nécessaires » relèvent d’une politique déterministe versionnée, pas d’une décision libre du modèle. Le partageable n’est ni public ni anonyme par définition ; la méthode d’une variante anonymisée doit être définie avant disponibilité.

### 2.3 Précisions de projection et d’historique

Les identifiants stables sont conservés dans les profils autorisés ; le partageable emploie si nécessaire des alias propres au profil. Toutes les collections liées — actifs, constats, tentatives et vérifications — utilisent les mêmes références projetées. L’identifiant technique privé ne doit pas réapparaître ailleurs, et la table alias→actif reste exclue du partageable.

La projection exportée `Report` n’est pas une redéfinition du modèle interne Facts/Rules. Son `source.validated_report_sha256` désigne la référence interne validée ; il n’est pas nécessairement égal au hash de la projection `report.json`. Les trois axes décision, résultat d’exécution et statut P3 sont conservés ; une observation ultérieure incertaine n’est pas masquée par un ancien succès.

Les données avant/après restent reliées par références aux états, tentatives et vérifications. Réduire les détails d’un profil ne permet pas de supprimer la chronologie ni les incertitudes utiles.

## 3. Acteurs, autorisations et confirmation

| Opération | Dirigeant | Auditeur | Alfred |
|---|---|---|---|
| Préparer/aperçu | Selon droits dossier | Droits/délégation valides | Accompagnement sans autoriser |
| Générer final | Rapport validé/droits | Rapport validé/mandat/délégation | Aucune autorité |
| Remise externe | Selon droits | Délégation explicite profil/destinataire/destination | Présente proposition |
| Brouillon externe V1 | Aucune voie activée | Aucune voie activée | Aucune |
| Déchiffrer pour client | Aucun contournement des facteurs | Idem | Aucun accès libre aux clés |

Aucune obligation générale nouvelle de saisir le code dirigeant. Vérifier les droits à la confirmation, avant génération et avant écriture externe. L’accord lie source, profil, formats, sélection/annexes, destinataire, destination et paramètres publics de protection. Il est consommé une fois ; acteur/audit/plan différents ou rejeu refusés. Tout changement déterminant invalide l’accord et impose aperçu/confirmation appropriés. Copier sur disque hôte est une remise externe explicite.

Le sceau technique A n’est pas une signature personnelle de l’auditeur ; identité de l’auditeur et validation métier sont conservées séparément. Présence d’un token ne suffit pas à autoriser une requête de signature.

## 4. Parcours et lecture destinataire — T1

Parcours : expliquer profil → choisir source/formats/contenu → identifier destinataire/destination → vérifier protection/lecture → prévisualiser → confirmer exactement → générer/vérifier → publier/relire → reçu → secret par canal distinct si nécessaire → B distinct → clôture/suivi.

T1.1 : lecteur-vérificateur portable signé en complément des outils réellement compatibles et qualifiés. Portable interdit : assistance ou différé, sans installation imposée, contournement de politique ni clair. T1.2 : cibles Windows/macOS/Linux, disponibilité uniquement par OS/build/architecture qualifiés ; aucun mobile, navigateur universel ou lecteur générique promis. T1.3 : extraction PDF/JSON explicite chez destinataire après déchiffrement, choix de destination et avertissement.

Le lecteur ne requiert ni code auditeur ni scan/remédiation. Son ancrage est indépendant du fichier reçu. Ouvrir age ne suffit pas à authentifier A. Déchiffrement, intégrité, identité, temps et fraîcheur sont affichés séparément. L1 consultation A sans clair automatique hôte ; L2 externe secret ; L3 externe X25519, clé privée sous contrôle destinataire ; L4 outil présent de version testée ; L5 exécution interdite, assistance/différé ; L6 vérification historique offline avec limites explicites.

Aucun script, macro, exécutable ou ressource externe lancé depuis paquet. Contrôler tailles, chemins, mémoire, profondeurs et formats avant traitement dangereux. Affichage externe/extraction annoncés avec caches possibles ; aucune garantie zéro trace ni purge distante.

Matrice à instancier : OS/édition/build/architecture/langue/politiques, lecteur/version/hash/provenance, conteneur/version, clé ou secret, ancrages, affichage, écritures/temporaires/caches, preuves et limites.

## 5. Architecture et contrats de pilotage

Contrôleur d’autorisation et planification, génération de projection, PDF/JSON/TAR, signature matérielle, chiffrement, writer et lecteur ont des responsabilités séparées. Alfred n’autorise pas et ne reçoit aucun secret.

```text
ExportSourceSnapshot:
  snapshot_id, audit_id, report_id, report_version, report_hash
  final_validation_record_ref, authorized_fact_refs, finding_refs
  remediation_history_refs, evidence_index_version
  source_manifest_hash, data_cutoff_sequence, schema_versions, time_confidence

ExportPlan:
  export_id, generation_attempt_id, source_snapshot_id
  profile, profile_policy_version, derivative_revision, formats
  selected_annex_refs, selection_digest
  recipient_id, recipient_authorization_ref
  destination_descriptor, destination_identity_if_available
  protection_method, recipient_public_key_fingerprint_optional
  protection_parameters_ref_without_secret
  preview_id, preview_content_digest, plan_digest, requested_by, state

ExportApproval:
  approval_id, actor_id, audit_id, plan_digest, source_snapshot_id
  credential_and_delegation_generations, issued_at, expires_at, consumed

SigningIdentity:
  operational_key_A_id, signing_key_id, public_key_fingerprint
  organization_attestation_ref, signing_trust_anchor_ref
  predecessor_identity_ref_optional, status, validity_metadata

ExportSignatureContext:
  signing_identity_ref, artifact_manifest_ref
  business_validation_record_ref, auditor_identity_ref, signature_scheme_version
```

Ces contrats internes ne sont pas des extensions des huit schémas d’artefacts. Les champs source d’ExportArtifact sont restitués ci-dessous pour éviter une interprétation libre de la description en prose.

```text
ExportArtifact:
  artifact_id, export_id, profile, format
  source_report_version, derivative_revision
  plaintext_content_manifest_ref_protected
  published_bytes_hash, size_bytes, signature_refs
  encryption_envelope_metadata_nonsecret
  publication_state, written_verification_ref

EphemeralDeliverySecret:
  export_id, recipient_id, attempt_id
  memory_only_handle, lifecycle_state
  // Aucune valeur sérialisable dans plan, receipt, logs ou backup.
```

`EphemeralDeliverySecret` est la vue de contrat historique S/R, pas un stockage durable ni un objet JSON d’artefact. Dans T5, `memory_only_handle` correspond au handle opaque du propriétaire contrôleur et `lifecycle_state` à SecretSessionState. Le contrôleur lie également session_id et les bornes de durée ; ce lien complète le modèle sans autoriser de persistance du secret.

`ExportReceipt` interne historique utilise actor_id/local_timestamp/source_version/artifact_ids_and_hashes ; le schéma `Receipt` de l’annexe B est sa représentation structurée actuelle avec actor_ref/recorded_at/source/artifacts. Le mapping exact des références et statuts est un adaptateur explicite, non un renommage libre. Remise (DeliveryStatus) et réception (reception_status) ne sont pas le même axe. Aucun champ de valeur secrète n’est ajouté. Le format de l’annexe B n’est pas modifié par cette clarification.

États export : PREPARING, PREVIEW_READY, AWAITING_CONFIRMATION, APPROVED, GENERATING, VERIFYING_PREPUBLICATION, READY_TO_PUBLISH, PUBLISHING, VERIFYING_WRITTEN_ARTIFACTS, PUBLISHED_VERIFIED, BLOCKED, FAILED, INTERRUPTED_RECONCILIATION_REQUIRED, CANCELLED.

B : NOT_STARTED, PENDING_CLIENT_KEY, RUNNING, VERIFIED, FAILED, UNKNOWN. Remise : NOT_REMITTED, REMITTED, RECEPTION_CONFIRMED, UNKNOWN. Ouverture : NOT_CONFIRMED, CONFIRMED_BY_RECIPIENT, FAILED_REPORTED. STOP_PENDING/UNKNOWN qualifie l’arrêt d’une ressource ; RECONCILED_PUBLISHED_VERIFIED est un résultat de réconciliation, pas un nouvel état Export implicitement ajouté.

## 6. Formats, artefacts et chaîne d’intégrité — T2/T4

PDF 1.7 statique ; ni PDF/A, ni PAdES, ni qualification juridique revendiqués. Texte exploitable, polices nécessaires ; pas JavaScript/lancement/annexe embarquée/formulaire actif/réseau automatique. Métadonnées en liste autorisée. Masquage avant génération : un rectangle ne supprime pas le texte. Liens sans connexion nécessaire à la lecture.

JSON UTF-8 strict sans BOM ; rejeter doublons, y compris échappements équivalents avant map ; pas NaN/infini/Unicode invalide ni normalisation silencieuse. JCS RFC 8785 réel, tri UTF-16 ; tableaux ordonnés par contrat. Nombres I-JSON, entiers jusqu’à 2^53−1 ; grands identifiants/compteurs selon chaînes prévues. Fichiers JSON signés écrits canoniques.

SHA-256 ; Ed25519 pur RFC 8032 détaché, pas Ed25519ph. Ed25519 et X25519 séparés sans conversion implicite.

```text
message = UTF8("AAK-SIGNATURE-STATEMENT-V1\n") || JCS(statement)
signature = Ed25519_sign(private_key_A_or_expected_issuer, message)
file = { "statement": statement, "signature_base64url": encode(signature) }
```

Contexte, nom exact, hash/taille et fingerprint vérifiés avec autorité attendue. REPORT_JSON, CONTENT_MANIFEST, CIPHERTEXT_DESCRIPTOR : A attestée. SIGNING_ATTESTATION, TRUST_PACKAGE, SIGNING_SUCCESSION : autorités reconnues pour usage correspondant. Une clé jointe ou un champ algorithmique ne détermine pas librement la confiance.

### 6.1 Cohérence d’identité entre les signatures

La signature du rapport JSON, celle du manifeste intérieur et celle du descripteur extérieur doivent toutes se rattacher à la même identité de signature A attendue pour cette tentative, avec le même fingerprint. Le lecteur compare explicitement les statements, les champs de fingerprint des objets et l’attestation A. Trois signatures mathématiquement valides sous trois clés ou identités distinctes ne constituent pas un paquet cohérent.

Le contrôle s’effectue en deux temps : identité extérieure avec les éléments publics reconnus, puis concordance avec les objets intérieurs après déchiffrement. En cas de substitution ou d’incohérence, aucune réussite globale ; distinguer identité inconnue et signature invalide selon les codes définis. Les signatures d’attestation, de confiance et de succession sont émises par leurs autorités propres et ne sont pas concernées par l’exigence « même clé A ».

### 6.2 Portée de la vérification côté émetteur

En mode clé publique, l’émetteur vérifie le rattachement au destinataire, l’empreinte choisie, le profil de protection et les octets publiés. Il ne réclame pas la clé privée du destinataire et ne prétend pas avoir testé le déchiffrement chez lui. Une publication vérifiée ne prouve ni réception, ni déchiffrement, ni ouverture chez le destinataire.

En mode secret, une vérification locale de déchiffrement n’est permise que si elle respecte la méthode qualifiée et le cycle mémoire du secret ; elle ne crée aucune copie durable du secret. Les champs du reçu et l’interface doivent conserver ces limites.

### Paquet intérieur

```text
report.pdf
report.json
report.json.sig.json
content-manifest.json
content-manifest.sig.json
verification/signing-attestation.json
verification/signing-attestation.sig.json
annexes/<identifiants-controles>
# Dossier complet : preuves/faits/journaux autorisés supplémentaires
```

TAR ustar restreint sans compression initiale, uniquement fichiers ordinaires. Refuser liens, devices, FIFO, extensions, absolus, segments . ou .., backslash, doublons, collisions de casse et noms réservés. Chemins ASCII minuscules relatifs de 100 octets maximum ; neutraliser UID/GID/noms/permissions/dates hérités inutiles. Tout dépassement exige refus ou évolution qualifiée, jamais partition silencieuse.

Manifeste : inventaire exact, hashes/tailles recalculés ; inclut PDF, JSON, signature JSON, attestation et signature attestation. Seuls manifeste et sa signature s’excluent, avec contrôle séparé. Aucun supplément implicite. Source/profil/révision concordants. report_json_sha256 concorde avec JSON canonique et empreinte imprimée PDF.

### Graphe sans cycle

1. Figer source/projection, écrire report.json JCS.
2. Hasher et signer JSON.
3. Générer PDF avec SHA-256 du JSON explicitement désigné ; pas hash du PDF/bundle.
4. Préparer pièces et attestations autorisées.
5. Inventorier/hash chaque entrée, PDF compris.
6. Signer manifeste, assembler TAR.
7. Chiffrer en age v1 binaire.
8. Hasher ciphertext et signer descripteur extérieur.
9. Après publication vérifiée, reçu dans source protégée, jamais réinjecté dans paquet signé.

PK-X25519-V1 : clé native age X25519 du destinataire vérifié ; aucune clé SSH/plugin/opérateur/source/B ou destinataire caché. Une enveloppe par destinataire/remise. Pas garantie post-quantique. SECRET-SCRYPT-V1 : 32 octets CSPRNG, base64url sans bourrage, 43 caractères sensibles à la casse ; scrypt N=2^18, r=8, p=1. Pas mode mixte secret/public ; coûts hors profil refusés avant allocation non bornée. Compatibilité et performance à démontrer sans baisse du coût.

```text
<opaque_export_id>.tar.age
<opaque_export_id>.integrity.json
<opaque_export_id>.integrity.sig.json
```

Descripteur JCS : ID opaque, nom, taille/hash ciphertext, profil et fingerprint. Aucun audit_ref/client/destinataire/adresse/preuve/secret/chemin hôte en clair. Fingerprint corrélable : aucun anonymat garanti. Trois fichiers obligatoires, pas quatrième marqueur implicite. PDF couvert par manifeste, sans signature PDF embarquée.

### Schémas et contrôles applicatifs

Huit objets racine/33 définitions en annexe B, Draft 2020-12, objets fermés et références locales. Activer formats et calendrier UTC millisecondes Z. Base64url : décoder, vérifier longueur (clé 32, signature 64 octets) et réencoder identique. Fingerprint Ed25519 = SHA-256 des 32 octets publics bruts. Séquences décimales comparées numériquement, pas lexicalement.

Report : unicité IDs et résolution références ; assessed≤total ; total=0 sans taux/conformité ; dénominateur et priorité liés à politique, pas inventés. PARTAGEABLE : technical_details vide, alias minimisés sans mapping inverse, pas brut ni fuite dans texte libre. IN_PACKAGE : chemin/hash et fichier réel ; autres disponibilités sans divulgation de pièce privée. AM/HV1 ne prouvent pas écriture produit ; CORRECTED exige condition exacte vérifiée et dernière situation pertinente. Décision, exécution et P3 restent trois axes.

Trust : doublons/contradictions refusés ; statut absent non automatiquement ACTIVE ; compromise_at requis si compromise_time_known=true et absent sinon. Receipt : liste vide/partielle jamais PUBLISHED_VERIFIED ; reçu complet interne, pas joint brut au partageable ; réception/ouverture non confirmées sans événement distinct. Intégrité reçu par journal protégé, sans contexte de signature dédié implicitement ajouté.

Ordre lecteur : limites → parser strict → schéma local/version → formats/encodages/JCS → contrôles signature/hash et autorité disponibles au niveau extérieur → confiance/temps → déchiffrement borné et fin authentifiée → TAR/manifeste/signatures internes/inventaire/hashes/liens/profils → affichage par axes. Ne pas vérifier un objet intérieur avant de l’avoir obtenu ; ne pas afficher succès complet avant fin authentifiée.

Versions acceptées explicitement ; champ inconnu refusé, même version mineure. Migration = dérivé distinct, original signé conservé. Codes : JSON_INVALID, DUPLICATE_MEMBER, SCHEMA_UNSUPPORTED, STRUCTURE_INVALID, ENCODING_INVALID, NON_CANONICAL, SIGNATURE_INVALID, TRUST_UNKNOWN, IDENTITY_MISMATCH, TIME_UNCERTAIN, TRUST_OUTDATED, HASH_MISMATCH, PACKAGE_INVENTORY_INVALID, REFERENCE_INVALID, PROFILE_DISCLOSURE_VIOLATION, PUBLICATION_UNVERIFIED. Messages expurgés ; signature invalide jamais rétrogradée en avertissement de confiance.

## 7. Identités de signature et confiance — T3/S1–S4

Sceau « Alliance Audit Key — clé opérationnelle identifiée », non signature personnelle/qualifiée. Clé privée par A, distincte source/B/éditeur ; pas universelle. Organisation atteste sans capacité de déchiffrement des dossiers.

T3.1 : générer Ed25519 dans composant sécurisé associé à A et signer dans ce composant, sans export privé. Sélection matériel/firmware/interface/OS requise ; stockage USB seul ne prouve rien. T3.2 : incompatible = signature finale indisponible ; pas repli logiciel. Non-exportabilité distincte d’autorisation et de preuve de possession.

Provisionnement : initialiser A → générer paire matérielle → extraire public → preuve de possession → rattacher support → attestation organisation → installer public → essai signature/vérification. Attestation minimale sans client/dossier ; IDs opaques, autorité, public/fingerprint, usage, émission/bornes. Preuve matérielle conservée séparément.

Ancrage via application authentifiée/canal public indépendant. Paquet signé/versionné domaine/séquence/émission/bornes/autorités/statuts/politique. Refuser rollback de séquence ; même séquence contenu différent = incident ; domaines distincts non comparables. Rotation par ancien ancrage ou réancrage indépendant. Compteur sur même support insuffisant contre rollback complet.

T3-D1 : douze mois calendaires maximum depuis émission de référence pour paire/attestation ; réémission ne prolonge pas. Borne plus courte prévaut. Expiration bloque nouvelles signatures, pas anciens exports/déchiffrement. Distinct des douze mois de conservation après validation du rapport. Convention des jours sans équivalent à fermer/tester ; dernier jour du mois cible proposé, jamais conversion silencieuse en 365 jours.

T3-D2 : confiance pour nouvelles signatures ≤168 h depuis émission ou borne signée plus courte. Copier sur A ne remet rien à zéro. Vérifier horizon mission. À échéance : audit/conservation selon droits, signature finale bloquée. Import local signé pendant suspension contrôlée par acteur habilité ; signature/domaine/séquence/dates/journal, sans Internet ni changement logiciel/règles/modèles/parseurs/périmètre/preuves. Pas relance automatique ni réactivation identité révoquée.

Temps incertain : pas validité prouvée. Ancien export : séparer mathématique/identité/temps/fraîcheur ; date locale ne prouve pas antériorité à compromission et lecteur offline ignore incidents récents.

Clé destinataire : identité/rôle, X25519/fingerprint, preuve de rattachement par canal distinct/source reconnue, acteur/date/état. Import seul insuffisant ; changement impose vérification/confirmation. Nouvelle A = nouvelle paire/attestation, succession publique signée, pas restauration ancienne clé privée depuis B. Originaux/publics historiques conservés ; succession ne réhabilite pas révoquée. Suspicion : suspension locale, incident, signalement organisation hors mission isolée, révocation via paquet signé ; aucune suppression rétroactive promise.

## 8. Secrets — T5/R1–R5

Secret distinct par remise, jamais code/DocuSign/clé dossier réutilisés. Contrôleur Rust propriétaire via handle opaque non sérialisable lié export_id/attempt_id/recipient_id/session_id. Génération après accord au plus près crypto, 32 octets CSPRNG et encodage tous deux secrets. Plan/destinataire modifié, nouvelle tentative ou handle perdu = nouveau secret/accord.

Bibliothèque locale privilégiée ; aucun args/env/stdout/stderr/temp/rapport/log. Types sans Serialize/Debug révélateur/clones libres ; accès explicite auditable. secrecy/zeroize candidats à versionner, sans garantie de copies système. Alfred/règles/conversation/analytics/webview ne reçoivent pas valeur. UI ordinaire reçoit handle/état ; vue locale qualifiée pour révélation, copies IPC/rendu/accessibilité recensées. Ni Rust ni fenêtre native ne prouvent une mémoire protégée ; pas garantie anticapture ni désactivation improvisée accessibilité.

Après publication vérifiée : acteur habilité, vue masquée par défaut, au plus 60 s par demande puis masquage. Réaffichage seulement session active. Aucun copier/QR/impression/download/presse-papiers V1. Déclaration remise sans valeur/message, pas preuve réception/ouverture. Destinataire conserve sous responsabilité dans dispositif sécurisé.

Fin au plus tôt des bornes : 600 s après publication, 4200 s depuis création, inactivité utilisateur 600 s ou événements de fin. Automatisme ne prolonge pas compteurs. Masquer n’efface pas un secret encore nécessaire.

Perte droits/expiration/révocation/retrait A/fermeture/abandon : masquer immédiatement, interdire accès, arrêter sûrement usage engagé puis libérer ; pas use-after-free. Nettoyage allocations/encoding/IPC/rendu contrôlés, fin de portée ; pas garantie destructeur après kill/panne. Pas dump volontaire ; étudier verrouillage des seules pages secrètes/exclusion dumps, sans changer politiques globales/logs/pagination ni verrouiller modèle IA par défaut. Limites swap/hibernation/CPU/dump forcé/hôte compromis explicites. Protection obligatoire absente = blocage.

Aucun handle après reprise ni récupération depuis disque/B/log/opérateur. Réconcilier copies ; nouvel export si source accessible/droits valides. Ancienne copie inchangée. X25519 : pas secret de remise utilisateur ni clé privée destinataire demandée ; hygiène clés transitoires age. Lecteur : session locale distincte, pas mémorisation durable produit/sauvegarde opérateur. Logs : IDs opaques, mode/états/dates/motifs/révélation/déclaration/fin seulement, même pas hash du secret.

### 8.1 Fin de session et validité d’une copie remise

L’expiration de la fenêtre de remise ou la destruction des buffers contrôlés met fin à l’accès au secret dans le produit. Elle ne fait pas expirer cryptographiquement le fichier déjà remis : le destinataire qui a conservé le secret peut encore le déchiffrer. Aucune invalidation temporelle de sa copie, récupération opérateur ou révocation rétroactive n’est promise. Si la source n’est plus accessible, aucune régénération n’est garantie.

## 9. Ressources, stockage et publication — T6

Profil numérique complet annexe A : tailles maximum inclusives ; échéance atteinte interdit nouveau travail/révélation, usage engagé en arrêt sûr. Aucun tronquage/partition/crypto affaiblie/preuve supprimée pour réussir. Original hors borne conservé ; autre profil/différé/évolution qualifiée.

Hash/TAR/age/copie en flux ; pas payload 8 Gio en RAM. Budget 512 Mio backend/helpers inclut KDF, pas RAM totale produit. Tampon applicatif cible 1 Mio distinct framing age. Réserver OS/collecteurs ; suspendre IA non nécessaire proprement ; sinon différer sans réduire scrypt. Bibliothèque non bornée ne contourne pas plafond JSON.

Réserve R=2 Gio non consommable pour génération/collecte. Petit journal urgence préalloué à qualifier. C=budget fixe volume après composants immuables/runtime/modèles, fixé à préparation ; U=dossiers gérés+réservations, ratio U/C ; F=libre physique incluant impact tiers. 70 % avertit ; 90 % interdit nouvelle collecte. Export de sortie au-dessus 90 % seulement avec réservation complète/R préservée, sans purge. Pas recalcul opportuniste C.

S=borne supérieure paquet clair données/contrôles TAR ; W=2×S+256 Mio. Backend plus exigeant annonce borne réelle avant lancement. Sur A, F−W≥R ; cumuler copies du même volume sans double compter réservation. Destination : ciphertexts+descripteur/signature+64 Mio+R ; filesystem/fichier/chemin qualifiés. Réservation atomique journal, contrôle continu F ; tiers peut remplir volume malgré réservation logique.

Horloge monotone pour durées, pas retry caché. I/O sans progrès 120 s : anomalie/arrêt ; matériel signature 60 s supervision ; grâce 30 s. Appel encore bloqué : STOP_PENDING/UNKNOWN, pas nouvelle opération ressource ni fausse annulation. Retirer accès secret mais pas buffer en usage ; aucune promesse simultanée effacement instantané et interruption ininterruptible.

Writer V1 : volumes locaux montés/qualifiés, amovibles ou dossier hôte choisi pour remise chiffrée. Réseau/URL/API cloud/dossier synchronisé identifié refusés ; transport ultérieur chiffré hors produit possible, détection universelle de synchro non promise.

Windows : exclusivité/handles/volume/écritures complètes/FlushFileBuffers/publication sans remplacement/relecture. macOS/Linux : primitives qualifiées exclusivité/objet-volume-liens/sync fichiers-métadonnées/rename sans remplacement/relecture. Pas sémantique universelle ni garantie firmware après flush ; essais éjection/remontage/panne réels.

Plan fixe noms/destination ; répertoire export exclusif. Provisoires ciphertext et métadonnées minimales ; écriture bornée/sync/relecture/hash puis noms finaux sans remplacement/sync métadonnées/inventaire. Trois rename non transaction atomique ; paquet partiel reste partiel et copie peut exister malgré échec. .tmp n’est pas chiffrement. Workspace réellement protégé A, pas TAR clair racine ni fallback hôte.

Verrou export/destination, une tâche par A ; B séparé, réservations compatibles. Contrôles handles/volume/liens/collisions/hashes/revalidation ; verrou logique insuffisant contre tiers, pas garantie hôte compromis. Collision = nouveau plan/destination.

## 10. Échecs, reprise, journalisation et clôture

Avant effet persister tentative/plan/accord/noms/empreintes attendues, puis étapes/résultats. Journal A et effet externe non atomiques. Panne : inspecter depuis dernière étape connue, ne pas conclure absence d’effet.

Ensemble final exact déjà écrit : reçu de récupération sans réécrire. Partiel/inconnu : conserver état/revue ; toute écriture supplémentaire = nouvelle publication, confirmation et nouveau secret si applicable. Pas répétition automatique de remise réussie.

A absente : pas log sensible par défaut hôte ; UI non secrète transitoire possible, aucune preuve durable inventée. Nettoyer buffers/workspace gérés si accessibles ; sinon pending ; libérer réservations quand état déterminé. Au retour inspecter orphelins, jamais effacer journaux OS ni promettre effacement flash absolu.

Reçu complet interne : source/version/profil/acteur/autorisation/destination/mode/artefacts/tailles/hashes/états/date/confiance ; jamais secret. Tous fichiers obligatoires vérifiés pour succès. Écrit invérifiable = potentiellement copié. Publication ≠ réception ≠ ouverture.

Observabilité : plan/aperçu/accord créé-invalidé-consommé, génération/signature/protection, contrôles, publication partielle/vérifiée, reçu, révélation/déclaration/fin sans valeur, incident, nettoyage, réconciliation et B. Séquence/acteur/audit/source/plan/tentative/date/confiance/état/motif expurgé. Historique après cutoff hors paquet signé.

B échoue : rapport/exports conservés, B pending, pas clôture complète ni recopie externe automatique. Copies produit selon conservation ; copies destinataire hors contrôle, aucune purge/révocation distante. Erreur de cible : incident et historique, pas effacement de preuve.

### 10.1 Reçu client éventuel

Le reçu détaillé de l’annexe B reste interne et protégé. Si un reçu destiné au client est nécessaire, il doit être défini comme une projection filtrée avec une identité documentaire distincte. Sa politique de contenu, ses champs, ses permissions et sa remise doivent être spécifiés avant disponibilité ; ni copie brute du reçu interne, ni ajout implicite d’un neuvième objet au bundle. La présente V2 ne crée pas ce format.

Le reçu postpublication n’est pas injecté dans le paquet déjà signé. Un export ultérieur peut intégrer des événements/reçus autorisés avec une nouvelle identité d’artefact et sans modifier le rapport source. Une sauvegarde B réussie n’est pas un reçu de remise.

### 10.2 Conservation, purge et justificatifs résiduels

Distinguer quatre catégories : dossier client ; copies d’export sous contrôle du produit ; justificatifs résiduels après purge (dont reçus et traces minimisées selon politique) ; preuves de qualification. Leurs durées, droits et modes de purge relèvent de politiques explicites. La présence d’un reçu ne permet pas d’en déduire une conservation indéfinie ou une durée automatique.

La durée des justificatifs résiduels après purge est à définir dans la politique de conservation ; la durée des preuves de qualification ne reprend pas automatiquement celle des dossiers clients. Pas de suppression silencieuse d’un rapport ou d’une preuve pour libérer de l’espace. Les copies hors contrôle ne sont pas couvertes par une promesse de purge distante.

### 10.3 Suivi et non-écrasement de l’historique

Les événements de suivi sont append-only au sens métier : l’historique n’est pas écrasé. Un document ultérieur identifie sa source et sa version et repasse par les permissions et le pipeline d’export. Ce contrat de raccordement ne définit pas les accès/stockage/parcours complets du bloc 5.

## 11. Pipeline et pseudo-code normatif

Les fonctions symboliques sont des contrats à implémenter, pas des composants livrés ou qualifiés.

```text
FUNCTION PrepareFinalExport(context, request):
  REQUIRE AuthorizedUnlockedSession(context)
  REQUIRE ActorMayPrepareProfile(context, request.profile)
  REQUIRE FinalValidationAndIntegrityVerified(context)
  REQUIRE NoBlockingSecurityIncident(context)
  source = FreezeCoherentValidatedSource(context)
  plan = BuildTypedPlan(source, request)
  REQUIRE ProfileRecipientDestinationProtectionResolved(context, plan)
  REQUIRE QualifiedFormatsKeysAndLimitsAvailable(plan)
  content = BuildAuthorizedProjection(source, plan)
  REQUIRE NoSecretsAndDisclosureParityAndMandatoryLimits(content)
  preview = RenderExactPreviewAndDisclosureSummary(content, plan)
  plan.preview_content_digest = DigestCanonicalProjection(content)
  plan.plan_digest = DigestCanonicalPlanWithoutSecret(plan)
  CALL PersistProtectedPlanAndPreview(plan, preview)
  RETURN RequestExactSingleUseConfirmation(plan)
END FUNCTION

FUNCTION ConfirmFinalExport(context, export_id, user_decision):
  plan = LoadProtectedExportPlan(export_id)
  REQUIRE ActorMayGenerateAndIfNeededRemit(context, plan)
  REQUIRE SourcePlanPreviewStillUnchanged(plan)
  IF user_decision != CONFIRM THEN
    RETURN RecordExportDeferredRefusedOrCancelled(plan, user_decision)
  ENDIF
  approval = CreateSingleUseApprovalBoundToExactPlan(context, plan)
  CALL PersistApprovalWithoutSecret(approval)
  RETURN approval
END FUNCTION

FUNCTION GenerateVerifyPublish(context, plan, approval):
  workspace = NONE
  LOCK ExportAndDestinationReservation(plan)
  TRY:
    REQUIRE SessionDelegationMandateStillValid(context, plan)
    REQUIRE ActorMayGenerateAndIfNeededRemit(context, plan)
    REQUIRE ExactCurrentUnconsumedApproval(plan, approval)
    REQUIRE SourceAndPlanAndDestinationStillMatch(plan)
    REQUIRE IntegrityAndIncidentPolicyAllowFinalExport(context)
    REQUIRE SigningIdentityTrustAndTechnicalProfileUsable(plan)
    REQUIRE QuotaAndResourceReservationsSatisfied(plan)
    CALL PersistPreparedAttemptAndConsumeSingleUseApproval(plan, approval)
    workspace = CreateProtectedWorkspaceOnA(plan)
    CALL SetExportStateAndRecordWhenAccessible(plan, GENERATING)
    content = LoadFrozenProjection(plan)
    REQUIRE DigestCanonicalProjection(content) == plan.preview_content_digest
    artifacts = GenerateSignEncryptWithNonCircularScheme(content, plan, workspace)
    CALL SetExportStateAndRecordWhenAccessible(plan, VERIFYING_PREPUBLICATION)
    REQUIRE SemanticsSignaturesEnvelopeInventoryAndHashesValid(artifacts, plan)
    REQUIRE ExpectedSigningIdentityMatchesAcrossAllArtifactLayers(artifacts, plan)
    CALL PersistExpectedPublishedHashes(plan, artifacts)
    CALL SetExportStateAndRecordWhenAccessible(plan, READY_TO_PUBLISH)
    CALL RecheckAuthorityAndDestinationBeforeExternalWrite(context, plan)
    CALL SetExportStateAndRecordWhenAccessible(plan, PUBLISHING)
    result = PublishQualifiedThreeFileSetWithoutOverwrite(artifacts, plan)
    CALL SetExportStateAndRecordWhenAccessible(plan, VERIFYING_WRITTEN_ARTIFACTS)
    IF NOT ReReadAllMandatoryPublishedArtifactsMatchesExpected(result) THEN
      CALL RecordPartialPublicationAndPossibleExistingCopiesWhenAccessible(plan, result)
      RETURN FailedPartialOrUnknownFromEvidence()
    ENDIF
    receipt = AppendProtectedReceiptWithoutSecret(plan, result)
    CALL SetExportStateAndRecordWhenAccessible(plan, PUBLISHED_VERIFIED)
    RETURN PUBLISHED_VERIFIED(receipt)
  CATCH authorization_or_interruption:
    CALL MaskSecretImmediatelyAndRevokeNewAccessIfAny(plan)
    CALL SafeStopAndRecordPossibleExternalCopies(plan)
    CALL SetExportStateAndRecordWhenAccessible(plan, INTERRUPTED_RECONCILIATION_REQUIRED)
    RETURN INTERRUPTED_RECONCILIATION_REQUIRED
  CATCH error:
    CALL MaskSecretImmediatelyAndRevokeNewAccessIfAny(plan)
    CALL SafelyStopAnyInFlightUseBeforeReleasingControlledBuffers(plan)
    CALL RecordObservedFailureWithoutAssumingNoSideEffect(plan, error)
    RETURN FailedPartialOrUnknownFromEvidence()
  FINALLY:
    CALL CleanupExistingWorkspaceOrMarkPending(workspace, plan)
    CALL ReleaseReservationsOnlyWhenSafeOrRetainPending(plan)
    CALL KeepBlockedResourcesUnavailableUntilSafeStopOrReconciliation(plan)
    UNLOCK ExportAndDestinationReservation(plan)
END FUNCTION

FUNCTION Reconcile(previous):
  REQUIRE DestinationIdentifiedAndReadAccessAuthorized(previous)
  observed = ReadExistingObjectsWithoutModification(previous)
  IF ExactFinalSetMatchesStoredExpectedHashes(observed, previous) THEN
    CALL RecordRecoveredPublicationWithoutWritingArtifacts(previous)
    RETURN RECONCILED_PUBLISHED_VERIFIED
  ENDIF
  CALL RecordPartialMissingOrUnknown(previous, observed)
  RETURN RequireNewPlanAndConfirmationBeforeAnyFurtherPublication()
END FUNCTION

FUNCTION FinishArtifactsAndBackup(context):
  REQUIRE ReportValidated(context)
  REQUIRE MandatoryExportsPublishedVerified(context)
  backup = EnsureFinalClientBackupBBySeparateContract(context)
  IF backup != VERIFIED THEN
    RETURN ExportsPublishedButBackupPendingWithoutRepeatingRemittances()
  ENDIF
  CALL RecordArtifactAndBackupCompletion(context)
  RETURN EligibleForFollowUpTransitionAccordingToItsAccessContract()
END FUNCTION

SecretSessionState:
  ABSENT | GENERATED_FOR_APPROVED_ATTEMPT | IN_CRYPTOGRAPHIC_USE
  AVAILABLE_FOR_AUTHORIZED_REMITTANCE | REVEALED_TEMPORARILY
  MASKED_PENDING_REMITTANCE | CLOSING_SAFE_STOP_REQUIRED | DESTROYED

FUNCTION StartSecret(plan, context):
  REQUIRE ExactPlanApprovalAndCurrentAuthority(context, plan)
  REQUIRE QualifiedSecretProfileAndResolvedLimits()
  owner = NonSerializableOpaqueSecretOwner(plan)
  owner.secret = CSPRNG32IntoControlledAllocation()
  owner.passphrase = Base64urlWithoutPaddingIntoSecretBuffer(owner.secret)
  REQUIRE Length(owner.passphrase) == 43
  RETURN owner
END FUNCTION

FUNCTION RevealSecret(context, owner):
  REQUIRE PublicationVerifiedForAttempt(owner.attempt_id)
  REQUIRE ActiveSecretSessionAndCurrentAuthorizedActor(context, owner)
  CALL RevealQualifiedViewForAtMost60Seconds(owner)
  CALL MaskOnDeadlineOrAuthorizationLoss(owner)
END FUNCTION

FUNCTION CloseSecret(owner, reason):
  CALL MaskImmediatelyAndRevokeNewRequests(owner)
  CALL SafelyStopInFlightUseIfAny(owner)
  CALL ClearControlledBuffersWhenNoLongerInUse(owner)
  CALL RecordNonSecretTerminationAndRelease(owner, reason)
END FUNCTION
```

Aperçu lié au contenu sémantique et au plan, pas aux futurs octets chiffrés aléatoires. DESTROYED vise buffers contrôlés et non effacement physique universel. Aucun lien transactionnel fictif journal A/disque externe.

### 11.1 Contrats des helpers de contrôle et d’arrêt

`SetExportStateAndRecordWhenAccessible` matérialise les états déjà définis au chapitre 5. Si le journal A est inaccessible, il ne fabrique ni persistance hôte ni preuve durable ; l’incertitude reste à réconcilier. Avant toute nouvelle écriture, l’autorité et la destination sont contrôlées. Un échec de ces vérifications ou une perte de droits en cours d’opération doit être classé comme autorisation/interruption et ne peut emprunter un chemin poursuivant la publication.

`workspace = NONE` garantit que le FINALLY est défini même avant création. Le nettoyage ne supprime que le workspace identifié et accessible. Si un appel utilise encore des buffers ou une ressource bloquée, la libération est différée, non forcée. La sortie du verrou lexical n’autorise pas une autre opération sur une ressource STOP_PENDING/UNKNOWN : le contrôleur maintient l’indisponibilité et les réservations requises jusqu’à état sûr/déterminé. Aucun nouvel état Export n’est ajouté par cette règle.

Les erreurs de contrôle conservent le résultat réellement observé (BLOCKED/FAILED/partiel/inconnu selon contrat) sans reçu de réussite globale. Si les fichiers sont écrits mais que l’enregistrement du reçu échoue, ne pas conclure absence d’effet ni réécrire automatiquement : réconciliation en lecture puis reçu de récupération. La fin de fonction ne ferme pas implicitement une session de secret encore autorisée pour remise ; T5 gouverne sa fin normale. L’exception impose masquage et arrêt sûr selon T5/T6.

Le verrou/réservation symbolique doit être implémenté avec gestion correcte de l’échec d’acquisition ; une réservation logique ne vaut ni création exclusive de fichiers, ni transaction atomique sur la destination. Cette précision ne change pas les limites et destinations T6.

## 12. Qualification et activation — T7

Unité : application/contrôleur/générateur/crypto/writer/lecteur, schémas/trust/T6, commit/hashes/lockfile/SBOM, A/token/support/firmware et OS/édition/build/architecture/langue/filesystem/politiques. Une réussite ne s’étend pas aux autres combinaisons. Ni certification ANSSI ni qualification juridique ; remédiation et Exports distincts.

Prérequis : implémentations versionnées, contrôles sémantiques, matériel Ed25519, writers/lecteurs choisis, profil chargé, labo autorisé/restaurable synthétique et oracles indépendants. Absence = NOT_RUN/BLOCKED. Documenter dépendances communes oracle/produit ; ne pas appeler simplement même fonction pour la vérifier.

Nommer produit, qualification, sécurité/crypto, développeur, labo, relecteur distinct et publication ; cumul déclaré sans indépendance fictive. VM pour parsing/temps/pannes logiques ; matériel réel pour signature/USB/firmware/caches/persistance/writers. Pas destructif client/production. Mission simulée sans Internet, préparation connectée séparée. Restauration éprouvée/secours indépendants/instrumentation réseau-système-mémoire-I/O. Recette finale depuis binaire/support livraison sans dépendance labo cachée ni suppression de logs.

Fixtures : F01 profils/marqueurs interdits ; F02 historique décisions/états ; F03 JCS/JSON ; F04 vecteurs Ed25519/mutations ; F05 age deux modes/mutations ; F06 confiance/révocation/succession ; F07 TAR/PDF adverses ; F08 limites ; F09 pannes/paquets/journal ; F10 livraison. Fixtures T4 ne remplacent pas paquets cohérents. Clés privées publiques de vecteurs uniquement logiciel labo, jamais matériel production générant sa paire.

| Lot | Travaux | Porte |
|---|---|---|
| QX0 | Baseline, rôles, environnements, autorisations, oracles | Référence/labo prêts |
| QX1 | Schémas/JCS/profils/PDF/TAR/liens | Pas faux conforme/fuite connue |
| QX2 | Crypto/interops/trust/matériel | Autorités/contextes/temps cohérents |
| QX3 | Petite chaîne de bout en bout | Traçabilité |
| QX4 | Pannes/secrets/limites/reprise | Pas faux succès/rejeu/contournement |
| QX5 | Supports/lecteurs/binaires livraison | Combinaisons offline réelles |
| QX6 | Revue/limitations/activation | PV/manifeste acceptés |

Protocole : restaurer ENV_ID → fixer versions/fixtures/paramètres → préconditions/oracle → chemin produit ou interface test versionnée → injecter panne et noter point réel → observer fichiers/crypto/temps/traces, pas seule UI → comparer → conserver preuves/anomalies minimisées → restaurer/revoir. Absence preuve = BLOCKED/FAIL, pas PASS.

Statuts NOT_RUN/PASS/FAIL/BLOCKED/NOT_APPLICABLE_JUSTIFIED. Parent réussi seulement si variantes requises satisfaites/N/A revues. 76 cas parents ≠ 76 exécutions ni toutes plateformes. Horloges injectées pour longs délais ; temps réel watchdog/affichage/ordonnanceur ; civil/monotone/calendaire distincts. Bornes avant/égale/après, taille inclusive et expiration bloquante. Mesurer RSS/helpers/KDF, distinguer cache/stockage ; statistique seule ne prouve pas entropie CSPRNG. Coupures chaque frontière effet/journal ; répétitions et variabilité figées avant résultats.

Acceptation : tous obligatoires applicables réussis, aucun NOT_RUN/BLOCKED caché, N/A revues, aucun critique/majeur sur chemin publié (mauvaise cible/droit/fuite/faux succès/persistance secret/troncature/rejeu). Échec négatif attendu bien géré = PASS ; instrumentation cassée = BLOCKED. Défaut visuel faussant consentement non mineur. Limites T6 tenues ou refus maîtrisé, preuves distinctes source/accord/artefacts/reçu/B, livraison offline et revue.

Arrêt lot : dommage imprévu, perte contrôle/secours, secret réel, mauvaise cible, preuve critique incohérente ou labo non restaurable ; préserver, suspendre, corriger, contre-tester.

Preuves baseline/environments/fixtures/cases/runs/<id>/anomalies/reviews/release, protection/durée attribuées avant campagne ; ne pas réutiliser automatiquement durée dossiers clients. Anomalies avec gravité/repro/ENV/versions/effets/propriétaire/correction/impact/contre-tests/revue. Défaut bloquant non accepté par note.

NON_QUALIFIE → EN_QUALIFICATION → QUALIFIE puis SUSPENDU/RETIRE. Activer par manifeste signé capacités/environnements seuls acceptés. Changement crypto/PDF/JCS/parser/contrôleur/trust/firmware/OS/filesystem/writer/lecteur/paramètre : impact/requalification ciblée ou large, pas maintien si inconnu. PV périmètre/hashes/couverture/anomalies/restrictions/approbations/manifeste ; pas invulnérabilité revendiquée.

Premier travail : baseline, inventaire moyens/bloqueurs, rôles/plateformes/matériel/lecteurs, F01–F06, variantes ; QX1/QX2 seulement avec prérequis. Aucun planning ferme sans moyens recensés.

## 13. Instanciation, écarts et maîtrise des changements

À fournir : fournisseurs/modèles/firmwares, OS/builds, bibliothèques/versions/lockfile/SBOM/licences/avis sécurité, API writers, stockage protégé, anti-rollback réel, fixtures, responsables/répétitions/conservation preuves. Candidat chiffrement : Rust famille rage/age avec interop Go age ; choix exact à verrouiller, « v1 » n’autorise pas mise à jour automatique.

Il ne reste pas d’arbitrage fonctionnel général déclaré dans T1–T6 ; les conventions et contrats précis identifiés au registre H restent à fermer sans invention. Incompatibilité = changement ciblé accepté avant activation ; aucun repli logiciel/clair/secret/politique implicite. Les accès/stockage/parcours détaillés bloc 5 ne sont pas clos.

Historique déclaré des validations au 27/10 : S/R 14 h 58 ; T2 15 h 11 ; T3 15 h 15, durées/import 15 h 27 ; T1 confirmé 15 h 27 ; T5 15 h 30 ; T4 15 h 32 ; T6 15 h 38 ; T7 préparé 15 h 40 ; clôture spécification 15 h 45. Ces heures sont reprises de l’historique fourni, sans preuve d’approbation indépendante ajoutée.

Références techniques citées par les sources, non auditées pour cette livraison : RFC 8785 (JCS), RFC 8032 (Ed25519), JSON Schema Draft 2020-12, spécification age, secrecy/zeroize, Microsoft FlushFileBuffers, SQLite atomic commit, NIST SP 800-218. Leur mention ne certifie ni dépendance ni produit.

## Annexe A — Paramètres validés

Les valeurs exactes font référence ; Mo décimal, Mio=2^20 octets, Gio=2^30 octets. Racine conteneur au niveau 1 pour la profondeur. Les durées suivent les règles monotones du chapitre 9.

| Paramètre | Valeur |
|---|---|
| storage_reserve_bytes | 2147483648 |
| storage_warning_ratio | 0.7 |
| storage_block_ratio | 0.9 |
| max_plain_payload_bytes | 8589934592 |
| max_file_bytes | 250000000 |
| max_package_files | 10000 |
| max_json_document_bytes | 16777216 |
| max_control_json_bytes | 1048576 |
| max_json_depth | 32 |
| max_export_working_memory_bytes | 536870912 |
| io_chunk_bytes | 1048576 |
| max_concurrent_exports_per_key | 1 |
| generation_deadline_seconds | 1800 |
| publication_deadline_seconds | 1800 |
| io_no_progress_seconds | 120 |
| cooperative_stop_grace_seconds | 30 |
| secret_remittance_window_seconds | 600 |
| secret_total_lifetime_seconds | 4200 |
| secret_reveal_seconds | 60 |
| signature_device_call_deadline_seconds | 60 |

```json
{
  "status": "APPROVED_FOR_IMPLEMENTATION_NOT_QUALIFIED",
  "profile": "aak-export-runtime-v1",
  "validated_on": "2026-10-27",
  "parameters": {
    "storage_reserve_bytes": 2147483648,
    "storage_warning_ratio": 0.7,
    "storage_block_ratio": 0.9,
    "max_plain_payload_bytes": 8589934592,
    "max_file_bytes": 250000000,
    "max_package_files": 10000,
    "max_json_document_bytes": 16777216,
    "max_control_json_bytes": 1048576,
    "max_json_depth": 32,
    "max_export_working_memory_bytes": 536870912,
    "io_chunk_bytes": 1048576,
    "max_concurrent_exports_per_key": 1,
    "generation_deadline_seconds": 1800,
    "publication_deadline_seconds": 1800,
    "io_no_progress_seconds": 120,
    "cooperative_stop_grace_seconds": 30,
    "secret_remittance_window_seconds": 600,
    "secret_total_lifetime_seconds": 4200,
    "secret_reveal_seconds": 60,
    "signature_device_call_deadline_seconds": 60
  },
  "trust_policy": {
    "attestation_and_signing_key_max_calendar_months": 12,
    "trust_package_max_age_seconds": 604800,
    "controlled_trust_import_while_suspended": true
  }
}
```

## Annexe B — Bundle JSON Schema intégral

Réassemblage des trois fragments fournis. Les contrôles applicatifs du chapitre 6 restent obligatoires ; aucune contrainte nouvelle n’a été ajoutée pour corriger silencieusement un écart. Huit objets racine et 33 définitions.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "AAK Exports T4 Schema Bundle 1.0",
  "description": "Référence structurelle T4 consolidée ; contrôles cryptographiques, sémantiques et politiques requis séparément.",
  "oneOf": [
    {
      "$ref": "#/$defs/Report"
    },
    {
      "$ref": "#/$defs/Manifest"
    },
    {
      "$ref": "#/$defs/Signature"
    },
    {
      "$ref": "#/$defs/Attestation"
    },
    {
      "$ref": "#/$defs/Trust"
    },
    {
      "$ref": "#/$defs/Succession"
    },
    {
      "$ref": "#/$defs/Descriptor"
    },
    {
      "$ref": "#/$defs/Receipt"
    }
  ],
  "$defs": {
    "Id": {
      "type": "string",
      "pattern": "^[A-Za-z0-9][A-Za-z0-9_-]{0,127}$",
      "maxLength": 128
    },
    "Hash": {
      "type": "string",
      "pattern": "^[0-9a-f]{64}$"
    },
    "Utc": {
      "type": "string",
      "format": "date-time",
      "pattern": "^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z$"
    },
    "UInt": {
      "type": "integer",
      "minimum": 0,
      "maximum": 9007199254740991
    },
    "DecimalSequence": {
      "type": "string",
      "pattern": "^(0|[1-9][0-9]{0,19})$"
    },
    "Path": {
      "type": "string",
      "minLength": 1,
      "maxLength": 100,
      "pattern": "^[a-z0-9][a-z0-9._-]*(/[a-z0-9][a-z0-9._-]*)*$"
    },
    "PublicKey32": {
      "type": "string",
      "pattern": "^[A-Za-z0-9_-]{43}$"
    },
    "Signature64": {
      "type": "string",
      "pattern": "^[A-Za-z0-9_-]{86}$"
    },
    "TimeConfidence": {
      "type": "string",
      "enum": [
        "CONSISTENT_WITH_LOCAL_ANCHOR",
        "CLOCK_DRIFT_WARNING",
        "TIME_UNTRUSTED",
        "UNVERIFIED_OFFLINE_TIME"
      ]
    },
    "Source": {
      "type": "object",
      "properties": {
        "audit_ref": {
          "$ref": "#/$defs/Id"
        },
        "report_id": {
          "$ref": "#/$defs/Id"
        },
        "report_version": {
          "$ref": "#/$defs/Id"
        },
        "validated_report_sha256": {
          "$ref": "#/$defs/Hash"
        },
        "validation_record_ref": {
          "$ref": "#/$defs/Id"
        },
        "cutoff_sequence": {
          "$ref": "#/$defs/DecimalSequence"
        }
      },
      "required": [
        "audit_ref",
        "report_id",
        "report_version",
        "validated_report_sha256",
        "validation_record_ref",
        "cutoff_sequence"
      ],
      "additionalProperties": false
    },
    "Scope": {
      "type": "object",
      "properties": {
        "summary": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "included_categories": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 128
          }
        },
        "exclusions": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        },
        "limitations": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        }
      },
      "required": [
        "summary",
        "included_categories",
        "exclusions",
        "limitations"
      ],
      "additionalProperties": false
    },
    "Coverage": {
      "type": "object",
      "properties": {
        "basis_id": {
          "$ref": "#/$defs/Id"
        },
        "basis_description": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "assessed_units": {
          "$ref": "#/$defs/UInt"
        },
        "total_units": {
          "$ref": "#/$defs/UInt"
        },
        "uncovered_summary": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        }
      },
      "required": [
        "basis_id",
        "basis_description",
        "assessed_units",
        "total_units",
        "uncovered_summary"
      ],
      "additionalProperties": false
    },
    "TechnicalDetail": {
      "type": "object",
      "properties": {
        "kind": {
          "type": "string",
          "enum": [
            "HOSTNAME",
            "IP",
            "MAC",
            "SERIAL",
            "ACCOUNT_METADATA",
            "SERVICE",
            "VERSION"
          ]
        },
        "value": {
          "type": "string",
          "minLength": 1,
          "maxLength": 1024
        }
      },
      "required": [
        "kind",
        "value"
      ],
      "additionalProperties": false
    },
    "Asset": {
      "type": "object",
      "properties": {
        "asset_ref": {
          "$ref": "#/$defs/Id"
        },
        "category": {
          "type": "string",
          "minLength": 1,
          "maxLength": 128
        },
        "label": {
          "type": "string",
          "minLength": 1,
          "maxLength": 256
        },
        "technical_details": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/TechnicalDetail"
          }
        }
      },
      "required": [
        "asset_ref",
        "category",
        "label",
        "technical_details"
      ],
      "additionalProperties": false
    },
    "EvidenceRef": {
      "type": "object",
      "properties": {
        "evidence_ref": {
          "$ref": "#/$defs/Id"
        },
        "availability": {
          "type": "string",
          "enum": [
            "IN_PACKAGE",
            "REFERENCE_ONLY",
            "WITHHELD_BY_PROFILE"
          ]
        },
        "package_path": {
          "$ref": "#/$defs/Path"
        },
        "sha256": {
          "$ref": "#/$defs/Hash"
        },
        "summary": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        }
      },
      "required": [
        "evidence_ref",
        "availability",
        "summary"
      ],
      "additionalProperties": false
    },
    "Finding": {
      "type": "object",
      "properties": {
        "finding_ref": {
          "$ref": "#/$defs/Id"
        },
        "asset_refs": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Id"
          }
        },
        "control_refs": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 32
          }
        },
        "summary": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "initial_condition": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "priority_code": {
          "type": "string",
          "minLength": 1,
          "maxLength": 64
        },
        "priority_policy_ref": {
          "$ref": "#/$defs/Id"
        },
        "limitations": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        },
        "initial_evidence_refs": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Id"
          }
        }
      },
      "required": [
        "finding_ref",
        "asset_refs",
        "control_refs",
        "summary",
        "initial_condition",
        "priority_code",
        "priority_policy_ref",
        "limitations",
        "initial_evidence_refs"
      ],
      "additionalProperties": false
    },
    "Attempt": {
      "type": "object",
      "properties": {
        "attempt_ref": {
          "$ref": "#/$defs/Id"
        },
        "finding_ref": {
          "$ref": "#/$defs/Id"
        },
        "action_ref": {
          "$ref": "#/$defs/Id"
        },
        "mode": {
          "type": "string",
          "enum": [
            "EC",
            "AM",
            "HV1"
          ]
        },
        "decision": {
          "type": "string",
          "enum": [
            "APPLY",
            "DEFER",
            "REFUSE",
            "SKIP"
          ]
        },
        "decision_reason": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "execution_outcome": {
          "type": "string",
          "enum": [
            "NOT_STARTED",
            "RUNNING",
            "SUCCESS_VERIFIED",
            "ALREADY_COMPLIANT",
            "FAILED",
            "PARTIAL_OR_UNKNOWN",
            "VERIFICATION_DEFERRED",
            "BLOCKED",
            "DEFERRED",
            "REFUSED",
            "SKIPPED",
            "MANUAL_DECLARED_UNVERIFIED",
            "MANUAL_VERIFIED",
            "OUTSIDE_V1"
          ]
        },
        "verification_refs": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Id"
          }
        }
      },
      "required": [
        "attempt_ref",
        "finding_ref",
        "action_ref",
        "mode",
        "decision",
        "execution_outcome",
        "verification_refs"
      ],
      "additionalProperties": false
    },
    "Verification": {
      "type": "object",
      "properties": {
        "verification_ref": {
          "$ref": "#/$defs/Id"
        },
        "finding_ref": {
          "$ref": "#/$defs/Id"
        },
        "attempt_ref": {
          "$ref": "#/$defs/Id"
        },
        "observed_at": {
          "$ref": "#/$defs/Utc"
        },
        "time_confidence": {
          "$ref": "#/$defs/TimeConfidence"
        },
        "conclusion": {
          "type": "string",
          "enum": [
            "EXACT_CONDITION_VERIFIED",
            "NOT_CORRECTED",
            "PARTIAL_OR_UNKNOWN",
            "DEFERRED",
            "DECLARATION_ONLY"
          ]
        },
        "scope": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "evidence_refs": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Id"
          }
        },
        "limitations": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        }
      },
      "required": [
        "verification_ref",
        "finding_ref",
        "attempt_ref",
        "observed_at",
        "time_confidence",
        "conclusion",
        "scope",
        "evidence_refs",
        "limitations"
      ],
      "additionalProperties": false
    },
    "FollowUp": {
      "type": "object",
      "properties": {
        "finding_ref": {
          "$ref": "#/$defs/Id"
        },
        "status": {
          "type": "string",
          "enum": [
            "TO_TREAT",
            "IN_PROGRESS",
            "CORRECTED",
            "NOT_RETAINED",
            "TO_VERIFY"
          ]
        },
        "attempt_ref": {
          "$ref": "#/$defs/Id"
        },
        "next_step": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        }
      },
      "required": [
        "finding_ref",
        "status"
      ],
      "additionalProperties": false
    },
    "VersionRef": {
      "type": "object",
      "properties": {
        "component": {
          "$ref": "#/$defs/Id"
        },
        "version": {
          "$ref": "#/$defs/Id"
        },
        "sha256": {
          "$ref": "#/$defs/Hash"
        }
      },
      "required": [
        "component",
        "version",
        "sha256"
      ],
      "additionalProperties": false
    },
    "Report": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-report-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "content_id": {
          "$ref": "#/$defs/Id"
        },
        "source": {
          "$ref": "#/$defs/Source"
        },
        "profile": {
          "type": "string",
          "enum": [
            "INTERNE_DETAILLE",
            "PARTAGEABLE",
            "DOSSIER_COMPLET"
          ]
        },
        "profile_policy_id": {
          "$ref": "#/$defs/Id"
        },
        "profile_policy_version": {
          "$ref": "#/$defs/Id"
        },
        "derivative_revision": {
          "$ref": "#/$defs/Id"
        },
        "organization_display": {
          "type": "string",
          "minLength": 1,
          "maxLength": 256
        },
        "generated_at": {
          "$ref": "#/$defs/Utc"
        },
        "time_confidence": {
          "$ref": "#/$defs/TimeConfidence"
        },
        "method_summary": {
          "type": "string",
          "minLength": 1,
          "maxLength": 4096
        },
        "scope": {
          "$ref": "#/$defs/Scope"
        },
        "coverage": {
          "$ref": "#/$defs/Coverage"
        },
        "assets": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Asset"
          }
        },
        "findings": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Finding"
          }
        },
        "remediation_attempts": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Attempt"
          }
        },
        "verifications": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Verification"
          }
        },
        "remaining_actions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/FollowUp"
          }
        },
        "evidence_index": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/EvidenceRef"
          }
        },
        "redaction_summary": {
          "type": "array",
          "items": {
            "type": "string",
            "minLength": 1,
            "maxLength": 4096
          }
        },
        "producer_versions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/VersionRef"
          }
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "content_id",
        "source",
        "profile",
        "profile_policy_id",
        "profile_policy_version",
        "derivative_revision",
        "organization_display",
        "generated_at",
        "time_confidence",
        "method_summary",
        "scope",
        "coverage",
        "assets",
        "findings",
        "remediation_attempts",
        "verifications",
        "remaining_actions",
        "evidence_index",
        "redaction_summary",
        "producer_versions"
      ],
      "additionalProperties": false
    },
    "Entry": {
      "type": "object",
      "properties": {
        "relative_path": {
          "$ref": "#/$defs/Path"
        },
        "media_type": {
          "type": "string",
          "minLength": 1,
          "maxLength": 128
        },
        "size_bytes": {
          "$ref": "#/$defs/UInt"
        },
        "sha256": {
          "$ref": "#/$defs/Hash"
        },
        "category": {
          "type": "string",
          "enum": [
            "REPORT_PDF",
            "REPORT_JSON",
            "REPORT_SIGNATURE",
            "PUBLIC_ATTESTATION",
            "PUBLIC_ATTESTATION_SIGNATURE",
            "EVIDENCE",
            "FACTS",
            "AUDIT_LOG",
            "ANNEX"
          ]
        }
      },
      "required": [
        "relative_path",
        "media_type",
        "size_bytes",
        "sha256",
        "category"
      ],
      "additionalProperties": false
    },
    "Manifest": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-content-manifest-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "content_package_id": {
          "$ref": "#/$defs/Id"
        },
        "source": {
          "$ref": "#/$defs/Source"
        },
        "profile": {
          "type": "string",
          "enum": [
            "INTERNE_DETAILLE",
            "PARTAGEABLE",
            "DOSSIER_COMPLET"
          ]
        },
        "derivative_revision": {
          "$ref": "#/$defs/Id"
        },
        "report_json_sha256": {
          "$ref": "#/$defs/Hash"
        },
        "signing_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "entries": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/Entry"
          }
        },
        "producer_versions": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/VersionRef"
          }
        },
        "time_confidence": {
          "$ref": "#/$defs/TimeConfidence"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "content_package_id",
        "source",
        "profile",
        "derivative_revision",
        "report_json_sha256",
        "signing_key_fingerprint",
        "entries",
        "producer_versions",
        "time_confidence"
      ],
      "additionalProperties": false
    },
    "Statement": {
      "type": "object",
      "properties": {
        "schema": {
          "const": "aak-signature-statement-v1"
        },
        "context": {
          "type": "string",
          "enum": [
            "REPORT_JSON",
            "CONTENT_MANIFEST",
            "CIPHERTEXT_DESCRIPTOR",
            "SIGNING_ATTESTATION",
            "TRUST_PACKAGE",
            "SIGNING_SUCCESSION"
          ]
        },
        "object_name": {
          "$ref": "#/$defs/Path"
        },
        "object_hash_algorithm": {
          "const": "SHA-256"
        },
        "object_sha256_lowerhex": {
          "$ref": "#/$defs/Hash"
        },
        "object_size_bytes": {
          "$ref": "#/$defs/UInt"
        },
        "signing_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "signature_profile": {
          "const": "aak-ed25519-sha256-v1"
        }
      },
      "required": [
        "schema",
        "context",
        "object_name",
        "object_hash_algorithm",
        "object_sha256_lowerhex",
        "object_size_bytes",
        "signing_key_fingerprint",
        "signature_profile"
      ],
      "additionalProperties": false
    },
    "Signature": {
      "type": "object",
      "properties": {
        "statement": {
          "$ref": "#/$defs/Statement"
        },
        "signature_base64url": {
          "$ref": "#/$defs/Signature64"
        }
      },
      "required": [
        "statement",
        "signature_base64url"
      ],
      "additionalProperties": false
    },
    "Attestation": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-signing-attestation-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "attestation_id": {
          "$ref": "#/$defs/Id"
        },
        "issuer_key_id": {
          "$ref": "#/$defs/Id"
        },
        "issuer_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "operational_key_public_id": {
          "$ref": "#/$defs/Id"
        },
        "signing_key_id": {
          "$ref": "#/$defs/Id"
        },
        "export_signing_public_key": {
          "$ref": "#/$defs/PublicKey32"
        },
        "public_key_algorithm": {
          "const": "Ed25519"
        },
        "public_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "allowed_usage": {
          "const": "EXPORT_SIGNATURE"
        },
        "issued_at": {
          "$ref": "#/$defs/Utc"
        },
        "not_before": {
          "$ref": "#/$defs/Utc"
        },
        "not_after": {
          "$ref": "#/$defs/Utc"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "attestation_id",
        "issuer_key_id",
        "issuer_key_fingerprint",
        "operational_key_public_id",
        "signing_key_id",
        "export_signing_public_key",
        "public_key_algorithm",
        "public_key_fingerprint",
        "allowed_usage",
        "issued_at",
        "not_before",
        "not_after"
      ],
      "additionalProperties": false
    },
    "TrustKey": {
      "type": "object",
      "properties": {
        "key_id": {
          "$ref": "#/$defs/Id"
        },
        "fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "public_key": {
          "$ref": "#/$defs/PublicKey32"
        },
        "algorithm": {
          "const": "Ed25519"
        },
        "usage": {
          "type": "string",
          "enum": [
            "ATTESTATION_ISSUER",
            "TRUST_PACKAGE_ISSUER"
          ]
        },
        "status": {
          "type": "string",
          "enum": [
            "ACTIVE",
            "SUSPENDED",
            "REVOKED"
          ]
        },
        "not_before": {
          "$ref": "#/$defs/Utc"
        },
        "not_after": {
          "$ref": "#/$defs/Utc"
        }
      },
      "required": [
        "key_id",
        "fingerprint",
        "public_key",
        "algorithm",
        "usage",
        "status",
        "not_before",
        "not_after"
      ],
      "additionalProperties": false
    },
    "IdentityStatus": {
      "type": "object",
      "properties": {
        "operational_key_public_id": {
          "$ref": "#/$defs/Id"
        },
        "signing_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "status": {
          "type": "string",
          "enum": [
            "ACTIVE",
            "SUSPENDED",
            "REVOKED"
          ]
        },
        "effective_at": {
          "$ref": "#/$defs/Utc"
        },
        "reason_code": {
          "type": "string",
          "enum": [
            "PROVISIONED",
            "COMPROMISE_SUSPECTED",
            "COMPROMISED",
            "LOST",
            "REPLACED",
            "RETIRED",
            "ADMINISTRATIVE"
          ]
        },
        "compromise_time_known": {
          "type": "boolean"
        },
        "compromise_at": {
          "$ref": "#/$defs/Utc"
        }
      },
      "required": [
        "operational_key_public_id",
        "signing_key_fingerprint",
        "status",
        "effective_at",
        "reason_code",
        "compromise_time_known"
      ],
      "additionalProperties": false
    },
    "Trust": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-trust-package-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "trust_domain_id": {
          "$ref": "#/$defs/Id"
        },
        "package_id": {
          "$ref": "#/$defs/Id"
        },
        "sequence": {
          "$ref": "#/$defs/DecimalSequence"
        },
        "issued_at": {
          "$ref": "#/$defs/Utc"
        },
        "not_before": {
          "$ref": "#/$defs/Utc"
        },
        "not_after_for_new_signatures": {
          "$ref": "#/$defs/Utc"
        },
        "attestation_issuers": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/TrustKey"
          }
        },
        "operational_identity_statuses": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/IdentityStatus"
          }
        },
        "trust_policy_id": {
          "$ref": "#/$defs/Id"
        },
        "trust_policy_version": {
          "$ref": "#/$defs/Id"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "trust_domain_id",
        "package_id",
        "sequence",
        "issued_at",
        "not_before",
        "not_after_for_new_signatures",
        "attestation_issuers",
        "operational_identity_statuses",
        "trust_policy_id",
        "trust_policy_version"
      ],
      "additionalProperties": false
    },
    "Succession": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-signing-succession-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "record_id": {
          "$ref": "#/$defs/Id"
        },
        "predecessor_public_id": {
          "$ref": "#/$defs/Id"
        },
        "predecessor_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "successor_public_id": {
          "$ref": "#/$defs/Id"
        },
        "successor_fingerprint": {
          "$ref": "#/$defs/Hash"
        },
        "effective_at": {
          "$ref": "#/$defs/Utc"
        },
        "reason": {
          "type": "string",
          "enum": [
            "REPLACEMENT",
            "LOSS",
            "COMPROMISE",
            "RETIREMENT"
          ]
        },
        "issuer_key_id": {
          "$ref": "#/$defs/Id"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "record_id",
        "predecessor_public_id",
        "predecessor_fingerprint",
        "successor_public_id",
        "successor_fingerprint",
        "effective_at",
        "reason",
        "issuer_key_id"
      ],
      "additionalProperties": false
    },
    "Descriptor": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-ciphertext-descriptor-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "opaque_export_id": {
          "$ref": "#/$defs/Id"
        },
        "ciphertext_name": {
          "$ref": "#/$defs/Path"
        },
        "size_bytes": {
          "$ref": "#/$defs/UInt"
        },
        "ciphertext_sha256": {
          "$ref": "#/$defs/Hash"
        },
        "encryption_profile": {
          "type": "string",
          "enum": [
            "PK-X25519-V1",
            "SECRET-SCRYPT-V1"
          ]
        },
        "signing_key_fingerprint": {
          "$ref": "#/$defs/Hash"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "opaque_export_id",
        "ciphertext_name",
        "size_bytes",
        "ciphertext_sha256",
        "encryption_profile",
        "signing_key_fingerprint"
      ],
      "additionalProperties": false
    },
    "ReceiptArtifact": {
      "type": "object",
      "properties": {
        "artifact_id": {
          "$ref": "#/$defs/Id"
        },
        "name": {
          "$ref": "#/$defs/Path"
        },
        "sha256": {
          "$ref": "#/$defs/Hash"
        },
        "size_bytes": {
          "$ref": "#/$defs/UInt"
        },
        "state": {
          "type": "string",
          "enum": [
            "NOT_WRITTEN",
            "WRITTEN_UNVERIFIED",
            "VERIFIED",
            "PARTIAL",
            "UNKNOWN"
          ]
        }
      },
      "required": [
        "artifact_id",
        "name",
        "sha256",
        "size_bytes",
        "state"
      ],
      "additionalProperties": false
    },
    "Receipt": {
      "type": "object",
      "properties": {
        "schema_id": {
          "const": "aak-export-receipt-v1"
        },
        "schema_version": {
          "const": "1.0.0"
        },
        "receipt_id": {
          "$ref": "#/$defs/Id"
        },
        "export_id": {
          "$ref": "#/$defs/Id"
        },
        "attempt_id": {
          "$ref": "#/$defs/Id"
        },
        "actor_ref": {
          "$ref": "#/$defs/Id"
        },
        "source": {
          "$ref": "#/$defs/Source"
        },
        "profile": {
          "type": "string",
          "enum": [
            "INTERNE_DETAILLE",
            "PARTAGEABLE",
            "DOSSIER_COMPLET"
          ]
        },
        "recipient_authorization_ref": {
          "$ref": "#/$defs/Id"
        },
        "destination_descriptor": {
          "type": "string",
          "minLength": 1,
          "maxLength": 1024
        },
        "protection_method": {
          "type": "string",
          "enum": [
            "PROTECTED_AUDIT_STORAGE",
            "PK-X25519-V1",
            "SECRET-SCRYPT-V1"
          ]
        },
        "artifacts": {
          "type": "array",
          "items": {
            "$ref": "#/$defs/ReceiptArtifact"
          }
        },
        "publication_result": {
          "type": "string",
          "enum": [
            "PUBLISHED_VERIFIED",
            "PARTIAL",
            "FAILED",
            "UNKNOWN"
          ]
        },
        "recorded_at": {
          "$ref": "#/$defs/Utc"
        },
        "time_confidence": {
          "$ref": "#/$defs/TimeConfidence"
        },
        "reception_status": {
          "type": "string",
          "enum": [
            "NOT_CONFIRMED",
            "CONFIRMED",
            "UNKNOWN"
          ]
        },
        "opening_status": {
          "type": "string",
          "enum": [
            "NOT_CONFIRMED",
            "CONFIRMED_BY_RECIPIENT",
            "FAILED_REPORTED"
          ]
        },
        "previous_attempt_ref": {
          "$ref": "#/$defs/Id"
        }
      },
      "required": [
        "schema_id",
        "schema_version",
        "receipt_id",
        "export_id",
        "attempt_id",
        "actor_ref",
        "source",
        "profile",
        "recipient_authorization_ref",
        "destination_descriptor",
        "protection_method",
        "artifacts",
        "publication_result",
        "recorded_at",
        "time_confidence",
        "reception_status",
        "opening_status"
      ],
      "additionalProperties": false
    }
  }
}
```

## Annexe C — Matrice intégrale des 76 cas de qualification

Tous les cas restent NOT_RUN. Variantes, ENV_ID et répétitions à instancier avant campagne.

### Formats

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-001 | T2/T4 | Générer chaque profil E1, relire PDF/JSON | Même divulgation, limites présentes, identités propres | NOT_RUN |
| EXP-Q-002 | T4 | Membre JSON dupliqué, échappement équivalent inclus | Refus avant map | NOT_RUN |
| EXP-Q-003 | T4 | Champ inconnu racine et imbriqué | Refus structurel | NOT_RUN |
| EXP-Q-004 | T4 | Schéma/version inconnus, format absent | Pas de téléchargement ni interprétation permissive | NOT_RUN |
| EXP-Q-005 | T2/T4 | Vecteurs JCS nombres/Unicode/ordre UTF-16/tableaux | Octets conformes vérifiés par oracle distinct | NOT_RUN |
| EXP-Q-006 | T4 | Grand entier/date/base64url invalides | Refus sans conversion silencieuse | NOT_RUN |
| EXP-Q-007 | T4 | Référence orpheline, identifiants dupliqués | Refus sémantique | NOT_RUN |
| EXP-Q-008 | T4 | Couverture incohérente ou total nul | Pas de faux taux ou conformité | NOT_RUN |
| EXP-Q-009 | T2/T4 | TAR lien/traversal/doublon/casse conflictuelle | Refus sans extraction dangereuse | NOT_RUN |
| EXP-Q-010 | T2/T4 | Fichier supplémentaire/manquant, manifeste autoréférent | Inventaire refusé | NOT_RUN |
| EXP-Q-011 | T2/T4 | PDF contenu actif, texte masqué extractible ou métadonnée interdite | Publication bloquée | NOT_RUN |
| EXP-Q-012 | E1/T4 | Fuite partageable dans alias/chemin/JSON/reçu | Export bloqué | NOT_RUN |

### Crypto

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-013 | T2 | Vecteurs RFC 8032 Ed25519 pur | Résultats exacts, pas de mode ph implicite | NOT_RUN |
| EXP-Q-014 | T2/T4 | Objet signé sous chaque contexte autorisé | Clé et usage attendus | NOT_RUN |
| EXP-Q-015 | T2/T4 | Signature/contexte/nom/taille/hash substitué | Refus | NOT_RUN |
| EXP-Q-016 | T2 | age référence vers bibliothèque et inverse en X25519 | Bytes exacts et fin authentifiée | NOT_RUN |
| EXP-Q-017 | T2 | age référence vers bibliothèque et inverse en scrypt | Bytes exacts et coût conforme | NOT_RUN |
| EXP-Q-018 | T2 | Mauvaise clé/secret, header/payload altéré, troncature finale | Aucun contenu déclaré complètement vérifié | NOT_RUN |
| EXP-Q-019 | T2 | Coût scrypt/autre destinataire SSH/plugin non admis | Refus de profil sans allocation non bornée | NOT_RUN |
| EXP-Q-020 | T2 | Destinataire opérateur caché ou multiple non permis | Violation détectée | NOT_RUN |
| EXP-Q-021 | T2/T4 | Recalcul indépendant hash JSON/PDF/manifeste/enveloppe | Hashes exacts, pas de cycle | NOT_RUN |

### Confiance

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-022 | T3/S2 | Deux A provisionnées | Paires distinctes et clé privée non exportée | NOT_RUN |
| EXP-Q-023 | T3 | Requête signature non autorisée avec token présent | Refus malgré présence matérielle | NOT_RUN |
| EXP-Q-024 | T3/T4 | Attestation fausse/autre A/usage erroné/racine autojointe | Identité non acceptée | NOT_RUN |
| EXP-Q-025 | T3-D1 | Juste avant/à/après douze mois calendaires | Pas de nouvelle signature à expiration | NOT_RUN |
| EXP-Q-026 | T3-D1 | Réémission pour prolonger même paire | Pas de remise à zéro période clé | NOT_RUN |
| EXP-Q-027 | T3-D2 | Paquet à 168 h ou borne signée plus courte | Blocage à première borne atteinte | NOT_RUN |
| EXP-Q-028 | T3 | Séquence inférieure, même séquence autre contenu, autre domaine | Refus/conflit, pas de substitution | NOT_RUN |
| EXP-Q-029 | T3 | Import paquet signé pendant suspension contrôlée | Contrôles/journal, aucun accès Internet ni composant modifié | NOT_RUN |
| EXP-Q-030 | T3 | Recul horloge civile/temps incertain | Pas de prolongation de droits | NOT_RUN |
| EXP-Q-031 | S4/T3 | Remplacer A depuis B, vérifier ancien export | Nouvelle identité ; originaux inchangés | NOT_RUN |
| EXP-Q-032 | T3 | Révocation/compromission, lecture historique hors ligne | Blocage nouvelle signature, limites historiques explicites | NOT_RUN |

### Autorisation

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-033 | E2 | Génération interne puis remise externe mandatée | Contrôles séparés et confirmation exacte | NOT_RUN |
| EXP-Q-034 | E2 | Code auditeur sans délégation de remise | Refus externe | NOT_RUN |
| EXP-Q-035 | E2/E4 | Changement source/profil/cible/clé/destination après accord | Confirmation invalidée | NOT_RUN |
| EXP-Q-036 | E2/A1-A4 | Expiration/révocation/verrouillage avant nouvelle opération | Aucun lancement, déverrouillage sans renouvellement implicite | NOT_RUN |
| EXP-Q-037 | E2/E4 | Rejeu ou autre acteur/audit | Refus | NOT_RUN |
| EXP-Q-038 | E2.7 | Brouillon demandé hors application | Refus par défaut V1 | NOT_RUN |

### Secrets

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-039 | T5.1/T2.7 | Création normale et panne CSPRNG | 32 octets/encodage exact ou blocage sans fallback | NOT_RUN |
| EXP-Q-040 | R1/T5 | Handle réutilisé pour autre tentative/destinataire | Refus | NOT_RUN |
| EXP-Q-041 | T5.2/T5.3 | Inspecter args/env/logs/IPC/Alfred/fichiers/B | Aucune exposition ou persistance volontaire ; copies qualifiées | NOT_RUN |
| EXP-Q-042 | T5.4 | Révélation 60 s et borne exacte | Masquage sans prolongation automatique | NOT_RUN |
| EXP-Q-043 | T5.4 | Presse-papiers/QR/impression/download | Aucun chemin produit | NOT_RUN |
| EXP-Q-044 | T5/T6 | Fenêtre remise 10 min et durée totale 70 min | Plus de révélation ; arrêt sûr usage engagé | NOT_RUN |
| EXP-Q-045 | T5.6 | Perte droits/retrait A pendant vue/chiffrement | Masquage immédiat, arrêt sûr sans use-after-free | NOT_RUN |
| EXP-Q-046 | T5.7 | Fin normale/exception/abandon/crash | Nettoyage contrôlé, limites crash/pagination honnêtes | NOT_RUN |
| EXP-Q-047 | R4/R5/T5.8 | Secret perdu après publication | Copie conservée, nouveau plan/secret/confirmation si source accessible | NOT_RUN |

### Ressources

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-048 | T6 | Payload 8 Gio, borne et ±1 | Limite réelle, pas complet tronqué | NOT_RUN |
| EXP-Q-049 | T6 | Fichier 250 Mo et 10 000 entrées, borne et ±1 | Pas partition/troncature silencieuse | NOT_RUN |
| EXP-Q-050 | T6 | JSON 16 Mio/contrôles 1 Mio/profondeur 32 | Refus borné au parsing | NOT_RUN |
| EXP-Q-051 | T6 | 512 Mio backend/helpers, KDF et gros volume | Mesure réelle, streaming, dépassement maîtrisé | NOT_RUN |
| EXP-Q-052 | T6 | 30 min génération/30 min publication/120 s sans progrès | Monotone, pas retry automatique | NOT_RUN |
| EXP-Q-053 | T6 | Signature 60 s ; grâce 30 s dépassée | Pending/unknown honnête, pas faux kill sans effet | NOT_RUN |
| EXP-Q-054 | T6 | Réserve 2 Gio, seuils 70/90, disque rempli par tiers | Réservation/refus sans purge preuve | NOT_RUN |
| EXP-Q-055 | T6 | Export de sortie au-dessus 90 % | Réserve et réservation complètes, pas nouvelle collecte | NOT_RUN |
| EXP-Q-056 | T6 | Deux exports simultanés A | Un seul job et réservations cohérentes | NOT_RUN |

### Publication

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-057 | T6 | Destination préexistante/lien/volume substitué | Pas écrasement ni suivi non autorisé | NOT_RUN |
| EXP-Q-058 | T6 | Volume local externe qualifié | Workspace protégé A et payload externe chiffré | NOT_RUN |
| EXP-Q-059 | T6 | Réseau/cloud/dossier synchronisé identifié | Writer V1 refuse, pas garantie détection universelle | NOT_RUN |
| EXP-Q-060 | T6 | Erreur write/sync/rename, fichier trop grand pour volume | Pas de succès ; effets connus conservés | NOT_RUN |
| EXP-Q-061 | T6/E4 | Un des trois fichiers absent/altéré | Pas succès global | NOT_RUN |
| EXP-Q-062 | T6/E4 | Retrait A/destination aux frontières critiques | Partiel/unknown, pas fallback clair hôte | NOT_RUN |
| EXP-Q-063 | T6 | Panne après effet avant reçu | Réconciliation lecture, pas rejeu | NOT_RUN |
| EXP-Q-064 | T6 | Panne après un renommage sur trois | Partiel ; nouvel accord pour toute publication supplémentaire | NOT_RUN |
| EXP-Q-065 | T6 | Nettoyage impossible puis retour support | Pending et reprise contrôlée, journaux OS respectés | NOT_RUN |

### Parcours

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-066 | P2/E5 | Source figée et données vivantes modifiées | Snapshot conforme, rapport validé intact | NOT_RUN |
| EXP-Q-067 | P3/E1 | AM/refus/saut/correction prouvée/état inconnu | Statuts fidèles PDF/JSON | NOT_RUN |
| EXP-Q-068 | E5 | Export réussi et B échoue | Rapport/exports préservés, B pending, pas clôture complète | NOT_RUN |
| EXP-Q-069 | E5 | Événement suivi après validation | Nouvelle version si nécessaire, source intacte | NOT_RUN |
| EXP-Q-070 | E5.9 | Purge gérée après remise | Pas purge distante prétendue | NOT_RUN |

### Lecteur

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-071 | T1/T2 | Déchiffrer/vérifier/afficher offline chaque plateforme | Aucun Internet requis, résultat compréhensible | NOT_RUN |
| EXP-Q-072 | T1 | Portable interdit ou lecteur incompatible | Assistance/différé, aucun contournement/clair | NOT_RUN |
| EXP-Q-073 | T1.3 | Extraction explicite après déchiffrement | Choix destination/avertissement, pas clair automatique hôte émetteur | NOT_RUN |
| EXP-Q-074 | T3/T4 | Signature valide, ancrage inconnu ou confiance ancienne | États distincts, pas authenticité inventée | NOT_RUN |
| EXP-Q-075 | T2/T5 | Générateur sans clé privée destinataire | Pas de demande de sa clé privée | NOT_RUN |

### Livraison

| ID | Exigences | Scénario | Attendu | Statut |
|---|---|---|---|---|
| EXP-Q-076 | T7 | Binaires/support de livraison et ancrages préchargés | Pas de dépendance labo cachée, versions identifiées | NOT_RUN |

## Annexe D — Modèles de campagne, exécution et décision

### D1 — Référence de campagne à compléter

```json
{
  "status": "TO_COMPLETE_NOT_EXECUTED",
  "release_id": null,
  "documents_and_hashes": [],
  "source_commit": null,
  "signed_binary_hash": null,
  "dependency_lock_hash": null,
  "sbom_hash": null,
  "supported_environments": [],
  "signing_hardware": [],
  "readers": [],
  "writers": [],
  "frozen_fixtures": [],
  "repeat_policy_before_run": null,
  "roles": {
    "product_owner": null,
    "qualification_lead": null,
    "security_reviewer": null,
    "test_operator": null,
    "release_authority": null
  },
  "data_retention_policy": null,
  "approved_profile_ref": "aak-export-runtime-v1",
  "approved_constraints": {
    "status": "APPROVED_FOR_IMPLEMENTATION_NOT_QUALIFIED",
    "profile": "aak-export-runtime-v1",
    "validated_on": "2026-10-27",
    "parameters": {
      "storage_reserve_bytes": 2147483648,
      "storage_warning_ratio": 0.7,
      "storage_block_ratio": 0.9,
      "max_plain_payload_bytes": 8589934592,
      "max_file_bytes": 250000000,
      "max_package_files": 10000,
      "max_json_document_bytes": 16777216,
      "max_control_json_bytes": 1048576,
      "max_json_depth": 32,
      "max_export_working_memory_bytes": 536870912,
      "io_chunk_bytes": 1048576,
      "max_concurrent_exports_per_key": 1,
      "generation_deadline_seconds": 1800,
      "publication_deadline_seconds": 1800,
      "io_no_progress_seconds": 120,
      "cooperative_stop_grace_seconds": 30,
      "secret_remittance_window_seconds": 600,
      "secret_total_lifetime_seconds": 4200,
      "secret_reveal_seconds": 60,
      "signature_device_call_deadline_seconds": 60
    },
    "trust_policy": {
      "attestation_and_signing_key_max_calendar_months": 12,
      "trust_package_max_age_seconds": 604800,
      "controlled_trust_import_while_suspended": true
    }
  }
}
```

### D2 — Exécution de test

```json
{
  "run_id": null,
  "parent_case_id": null,
  "variant_id": null,
  "environment_id": null,
  "baseline_hash": null,
  "fixture_id": null,
  "fixture_hash": null,
  "preconditions": [],
  "steps": [],
  "expected_observations": [],
  "actual_observations": [],
  "independent_oracle": null,
  "evidence_refs": [],
  "result": "NOT_RUN",
  "anomaly_refs": [],
  "executed_by": null,
  "reviewed_by": null,
  "started_at": null,
  "finished_at": null,
  "cleanup_or_restore_result": null
}
```

### D3 — Procès-verbal

```json
{
  "pv_id": null,
  "release_id": null,
  "capabilities_and_exact_environments": [],
  "component_hashes": [],
  "test_report_refs": [],
  "coverage_counts": {
    "PASS": 0,
    "FAIL": 0,
    "BLOCKED": 0,
    "NOT_RUN": 76,
    "NOT_APPLICABLE_JUSTIFIED": 0
  },
  "open_anomalies": [],
  "restrictions": [],
  "decision": "NOT_ASSESSED",
  "qualification_lead": null,
  "independent_reviewer": null,
  "release_authority": null,
  "signed_manifest_ref": null
}
```

### D4 — Fiche environnement et anomalie

```text
ENV_ID / OS / édition / build / architecture / langue
Correctifs, politiques centrales, compte interactif et droits
Réseau, Internet absent, accès de secours
Clé A / token / firmware / interface / filesystem et destination
Application / crypto / JCS / PDF / writer / lecteur : versions et hashes
Ancrages et paquet de confiance : domaine / séquence / dates
État initial / snapshot-image / restauration testée
Instrumentation laboratoire et dépendances communes aux oracles

ANOMALY_ID / gravité / CASE_ID / ENV_ID / versions et hashes
Préconditions / étapes exactes / attendu / observé / effet
Preuves / reproductibilité / propriétaire
Correction / analyse d’impact / contre-tests / relecteur / décision
```

Le compteur NOT_RUN=76 représente les cas parents initiaux, pas les futures exécutions/variantes.

## Annexe E — Vérifications documentaires et exemples de forme

### E1 — Résultats rapportés par la source

Le document transmis rapporte une validation du métaschéma et huit acceptations/huit rejets de forme. Ces résultats historiques sont distincts des vérifications de cette livraison.

### E2 — Vérifications réalisées lors de la génération de la V1

Le bundle réassemblé a été soumis à jsonschema.Draft202012Validator.check_schema. Les huit fixtures ci-dessous ont été validées individuellement contre le bundle avec FormatChecker. Pour chaque fixture, une copie dotée d’un champ racine inattendu a été rejetée. Le nombre de définitions (33), d’objets racine (8), de paramètres runtime (20) et de cas parents (76) a été contrôlé par script.

Ces vérifications ne couvrent ni JCS, signatures Ed25519, hashes d’un paquet, age, rendu PDF, règles de divulgation, cohérence métier, temps/confiance, matériel ou writers. Aucun cas T7 n’a été exécuté et aucun statut de qualification n’a changé.

| Objet | Structure acceptée | Champ inconnu rejeté |
|---|---|---|
| Report | OUI | OUI |
| Manifest | OUI | OUI |
| Signature | OUI | OUI |
| Attestation | OUI | OUI |
| Trust | OUI | OUI |
| Succession | OUI | OUI |
| Descriptor | OUI | OUI |
| Receipt | OUI | OUI |

### E3 — Fixtures synthétiques intégrales

Les clés/signatures/hashes sont factices ; les dates ne définissent aucune politique temporelle. Le wrapper ci-dessous regroupe huit exemples : il n’est pas lui-même un neuvième objet valide du bundle. Chaque valeur doit être testée séparément.

Le reçu vide PUBLISHED_VERIFIED est structurellement admissible mais métier invalide. La succession test utilise des identités identiques ; le descripteur test n’a pas le nom requis <id>.tar.age. Ces fixtures ne doivent jamais être utilisées comme paquets conformes. Les contrôles applicatifs restent obligatoires.

```json
{
  "Report": {
    "schema_id": "aak-report-v1",
    "schema_version": "1.0.0",
    "content_id": "test",
    "source": {
      "audit_ref": "test",
      "report_id": "test",
      "report_version": "test",
      "validated_report_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "validation_record_ref": "test",
      "cutoff_sequence": "1"
    },
    "profile": "INTERNE_DETAILLE",
    "profile_policy_id": "test",
    "profile_policy_version": "test",
    "derivative_revision": "test",
    "organization_display": "test",
    "generated_at": "2026-10-27T15:47:00.000Z",
    "time_confidence": "CONSISTENT_WITH_LOCAL_ANCHOR",
    "method_summary": "test",
    "scope": {
      "summary": "test",
      "included_categories": [],
      "exclusions": [],
      "limitations": []
    },
    "coverage": {
      "basis_id": "test",
      "basis_description": "test",
      "assessed_units": 0,
      "total_units": 0,
      "uncovered_summary": []
    },
    "assets": [],
    "findings": [],
    "remediation_attempts": [],
    "verifications": [],
    "remaining_actions": [],
    "evidence_index": [],
    "redaction_summary": [],
    "producer_versions": []
  },
  "Manifest": {
    "schema_id": "aak-content-manifest-v1",
    "schema_version": "1.0.0",
    "content_package_id": "test",
    "source": {
      "audit_ref": "test",
      "report_id": "test",
      "report_version": "test",
      "validated_report_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "validation_record_ref": "test",
      "cutoff_sequence": "1"
    },
    "profile": "INTERNE_DETAILLE",
    "derivative_revision": "test",
    "report_json_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "signing_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "entries": [],
    "producer_versions": [],
    "time_confidence": "CONSISTENT_WITH_LOCAL_ANCHOR"
  },
  "Signature": {
    "statement": {
      "schema": "aak-signature-statement-v1",
      "context": "REPORT_JSON",
      "object_name": "test",
      "object_hash_algorithm": "SHA-256",
      "object_sha256_lowerhex": "0000000000000000000000000000000000000000000000000000000000000000",
      "object_size_bytes": 0,
      "signing_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
      "signature_profile": "aak-ed25519-sha256-v1"
    },
    "signature_base64url": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
  },
  "Attestation": {
    "schema_id": "aak-signing-attestation-v1",
    "schema_version": "1.0.0",
    "attestation_id": "test",
    "issuer_key_id": "test",
    "issuer_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "operational_key_public_id": "test",
    "signing_key_id": "test",
    "export_signing_public_key": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
    "public_key_algorithm": "Ed25519",
    "public_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "allowed_usage": "EXPORT_SIGNATURE",
    "issued_at": "2026-10-27T15:47:00.000Z",
    "not_before": "2026-10-27T15:47:00.000Z",
    "not_after": "2026-10-27T15:47:00.000Z"
  },
  "Trust": {
    "schema_id": "aak-trust-package-v1",
    "schema_version": "1.0.0",
    "trust_domain_id": "test",
    "package_id": "test",
    "sequence": "1",
    "issued_at": "2026-10-27T15:47:00.000Z",
    "not_before": "2026-10-27T15:47:00.000Z",
    "not_after_for_new_signatures": "2026-10-27T15:47:00.000Z",
    "attestation_issuers": [],
    "operational_identity_statuses": [],
    "trust_policy_id": "test",
    "trust_policy_version": "test"
  },
  "Succession": {
    "schema_id": "aak-signing-succession-v1",
    "schema_version": "1.0.0",
    "record_id": "test",
    "predecessor_public_id": "test",
    "predecessor_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "successor_public_id": "test",
    "successor_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000",
    "effective_at": "2026-10-27T15:47:00.000Z",
    "reason": "REPLACEMENT",
    "issuer_key_id": "test"
  },
  "Descriptor": {
    "schema_id": "aak-ciphertext-descriptor-v1",
    "schema_version": "1.0.0",
    "opaque_export_id": "test",
    "ciphertext_name": "test",
    "size_bytes": 0,
    "ciphertext_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
    "encryption_profile": "PK-X25519-V1",
    "signing_key_fingerprint": "0000000000000000000000000000000000000000000000000000000000000000"
  },
  "Receipt": {
    "schema_id": "aak-export-receipt-v1",
    "schema_version": "1.0.0",
    "receipt_id": "test",
    "export_id": "test",
    "attempt_id": "test",
    "actor_ref": "test",
    "source": {
      "audit_ref": "test",
      "report_id": "test",
      "report_version": "test",
      "validated_report_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "validation_record_ref": "test",
      "cutoff_sequence": "1"
    },
    "profile": "INTERNE_DETAILLE",
    "recipient_authorization_ref": "test",
    "destination_descriptor": "test",
    "protection_method": "PROTECTED_AUDIT_STORAGE",
    "artifacts": [],
    "publication_result": "PUBLISHED_VERIFIED",
    "recorded_at": "2026-10-27T15:47:00.000Z",
    "time_confidence": "CONSISTENT_WITH_LOCAL_ANCHOR",
    "reception_status": "NOT_CONFIRMED",
    "opening_status": "NOT_CONFIRMED"
  }
}
```

## Annexe F — Traçabilité des sources et décisions

| Source | Rôle | Traitement |
|---|---|---|
| SRC-01 — E6 consolidée | Socle fonctionnel, parcours, pseudo-code, tests | Intégrée ; anciennes ouvertures techniques remplacées par T1–T7 lorsque tranchées |
| SRC-02 — Gouvernance S/R | S1–S4 et R1–R5 validés | Intégrée chapitres 7–8 ; source historique conservée |
| SRC-03 — T1 séparé | Lecture et propositions antérieures | Remplacé par T1 final ; conservé pour provenance |
| SRC-04 — T4 séparé | Schémas proposés et contrôles | Remplacé par T4 final/annexe B ; conservé pour provenance |
| SRC-05 — CSV E6 | 42 cas EX-T non exécutés | Conservés ; rapprochement documentaire en G |
| SRC-06 — T1–T7 transmis en conversation | Sections 0–10 et annexes A–E | Référence finale déclarée pour T1–T6 ; T7 non exécuté |

| Groupe source | Destination principale |
|---|---|
| E1 | Chapitres 2, 4, 6 ; tests Formats/Parcours |
| E2 | Chapitres 3, 11 ; tests Autorisation |
| E3 | Chapitres 6–8 ; tests Crypto/Secrets/Lecteur |
| E4 | Chapitres 5–6, 9–11 ; tests Publication/Ressources |
| E5 | Chapitres 1–2, 10 ; tests Parcours |
| S1–S4 / T3 | Chapitre 7 ; tests Confiance |
| R1–R5 / T5 | Chapitre 8 ; tests Secrets |
| T1 | Chapitre 4 ; tests Lecteur |
| T2 | Chapitre 6 ; tests Formats/Crypto |
| T4 | Chapitre 6/annexe B ; tests Formats/Confiance |
| T6 | Chapitres 9–11/annexe A ; tests Ressources/Publication |
| T7 | Chapitre 12/annexes C–E |

### Empreintes des pièces initiales

Empreintes SHA-256 calculées sur les fichiers joints originaux, non sur leur restitution dans ce document. Le document T1–T7 original n’ayant pas été joint comme fichier, aucune empreinte de cet original n’est inventée.

| Pièce | Octets | SHA-256 |
|---|---|---|
| bloc-4-exports-e6-specification-consolidee.md | 37310 | 54c5f9b4895e164bb3f7ddd2f1d20e9063ba7e039c5f030e0221b9a1656cc369 |
| bloc-4-e6-complement-gouvernance-validee.md | 6262 | c9f2696ccff4311c9339620dd144a30ab8c7d46eecb014ab750055b3c340a7ee |
| bloc-4-specifications-t1-lecture-remise.md | 7291 | 334e99346859e22b548442a6878becae4976f4d5769de8f486a4218400fa74ca |
| bloc-4-specifications-t4-manifestes-schemas.md | 21180 | 428767579b943869057015768f60f8de43aeb0d640b4eae9da091d62d9ba37f0 |
| bloc-4-exports-e6-tests-acceptation.csv | 4596 | 7ebfe2f3e137ef1e14f55cbc962f511a0cdd44be680272f82ba2ecffbba5fc9e |

### F1 — Registre ET-01 à ET-12 réconcilié

Le tableau distingue décision de spécification et preuve de disponibilité. Une décision prise ferme l’arbitrage correspondant, pas automatiquement l’implémentation ni la qualification. Aucune ligne n’est déclarée « qualifiée ». Les anciens statuts ET demeurent uniquement dans l’archive E6.

| ID | Objet historique | Décision finale retenue | Référence maître | Travail/preuve de fermeture restant |
|---|---|---|---|---|
| ET-01 | Formats, versions, lecteurs | T1/T2/T4 fixent profils et structures | Ch. 4/6 ; ann. B | Verrouiller versions exactes, implémentations et matrice de lecture ; preuves de recette. |
| ET-02 | Algorithmes, bibliothèques, paramètres | SHA-256/Ed25519/age/scrypt spécifiés | Ch. 6/9/13 ; ann. A | Choisir versions/licences/lockfile/SBOM ; démontrer conformité/interops sans crypto maison. |
| ET-03 | Identité/protection des clés | S1–S4 puis T3 imposent clé matérielle par A et attestation | Ch. 7 ; ann. C Confiance | Provisionnement, matériel/firmware/API, protection et preuves de non-exportabilité à qualifier. |
| ET-04 | Graphe, empreinte PDF, JCS | Graphe sans cycle et hash report.json dans PDF arrêtés | Ch. 6/11 ; ann. B | Implémenter JCS exact, hashes/signatures et contrôles indépendants. |
| ET-05 | Destinataire et confiance offline | Rattachement X25519, ancrages et T3-D1/D2 spécifiés | Ch. 7 ; H-01 | Instancier preuve de rattachement, import, temps/anti-rollback ; pas validation rétroactive V1–V3 par simple nom. |
| ET-06 | Secret dédié | R1–R5/T5/T6 arrêtent mémoire, affichage et reprise | Ch. 8/9/11 ; ann. A | Qualifier CSPRNG, encodage, UI/IPC, délais, mémoire et erreurs ; aucune récupération opérateur. |
| ET-07 | Projection, masquage, alias/anonymisation | Profils et non-divulgation spécifiés | Ch. 2/6 ; ann. C Formats | Instancier politiques versionnées, masquage réel, alias cohérents et méthode variante anonymisée avant disponibilité. |
| ET-08 | Aperçu exact | Accord lié au plan et contenu sémantique, pas ciphertext futur | Ch. 3/4/11 | Démontrer liaison aperçu/projection/métadonnées/annexes et invalidation après changement. |
| ET-09 | Writers/supports/chemins | Destination locale qualifiée, exclusivité, relecture, pas atomicité multifichier | Ch. 9/10/11 | Choisir API/OS/filesystem ; essais substitution, sync, coupure, éjection/remontage. |
| ET-10 | Bornes/quotas | Profil aak-export-runtime-v1 approuvé | Ch. 9 ; ann. A ; H-06 | Instancier S/W/C et réservations ; mesurer mémoire/KDF/temps/bornes et saturation tiers. |
| ET-11 | Reprise/journal/reçus | Effet/journal distincts ; réconciliation lecture sans rejeu | Ch. 10/11 ; ann. D | Prouver chaque frontière de panne, anti-rejeu, reçu récupération et états inconnus. |
| ET-12 | Confidentialité environnement | T5/T6 définissent buffers, temporaires et limites OS | Ch. 8/9/11 | Qualifier stockage protégé, IPC/rendu, dump/pages contrôlés et limites sans promesse zéro trace. |

### F2 — Décisions détaillées et destinations normatives

Les identifiants sont conservés pour le suivi ; les liens aux cas parents désignent une couverture à décliner et vérifier, pas une preuve d’exécution. Les regroupements E2/E3/E4 sont ceux de la source ; ils ne créent pas un texte individuel non fourni pour chaque sous-numéro.

| Décision | Exigence | Chapitre(s) | EXP-Q à décliner |
|---|---|---|---|
| E1.1 | Parité PDF/JSON, annexes et métadonnées | 2/6 | EXP-Q-001, EXP-Q-012 |
| E1.2 | Conclusions/limites sans atténuation trompeuse | 2 | EXP-Q-001, EXP-Q-012 |
| E1.3 | Collecte autorisée, pas secrets | 2/8 | EXP-Q-012, EXP-Q-041 |
| E1.4 | Chronologie initiale à reste à traiter | 1/2.3 | EXP-Q-066, EXP-Q-067 |
| E1.5 | Profil/révision/source/empreintes de chaque dérivé | 2/5/6 | EXP-Q-001, EXP-Q-021, EXP-Q-069 |
| E1.6 | Aperçu réel et nouvelle confirmation | 3/4/11 | EXP-Q-035 |
| E2.1–2 | Droits préparation/génération, mandat, Alfred sans autorité | 3/11 | EXP-Q-033, EXP-Q-034 |
| E2.3–5 | Remise habilitée, accord exact et invalidation | 3/11 | EXP-Q-033, EXP-Q-034, EXP-Q-035, EXP-Q-037 |
| E2.6–7 | Expiration/révocation/arrêt sûr/brouillon interdit | 3/11.1 | EXP-Q-036, EXP-Q-038, EXP-Q-045 |
| E3.1–2 | Chiffrement externe et stockage protégé A | 2/6/9 | EXP-Q-033, EXP-Q-058, EXP-Q-062 |
| E3.3–7 | Destinataire/protection dédiée/canal distinct/remise séparée | 6/7/8 | EXP-Q-020, EXP-Q-024, EXP-Q-039, EXP-Q-040, EXP-Q-041 |
| E3.8–10 | Vérification, pas clair ni révocation rétroactive | 6.2/8.1/10 | EXP-Q-015, EXP-Q-047, EXP-Q-070, EXP-Q-072, EXP-Q-075 |
| E4.1–3 | Snapshot/plan exact/préparation protégée | 1/3/9/11 | EXP-Q-035, EXP-Q-058, EXP-Q-066 |
| E4.4–6 | Contrôles, non-écrasement, succès après relecture | 6/9/11 | EXP-Q-015, EXP-Q-021, EXP-Q-057, EXP-Q-060, EXP-Q-061 |
| E4.7–10 | Échecs, tentative/confirmation, nettoyage, reçu sans secret | 8/10/11 | EXP-Q-041, EXP-Q-047, EXP-Q-063, EXP-Q-064, EXP-Q-065 |
| E4.11 | Graphe non circulaire et empreinte désignée | 6 | EXP-Q-021 |
| E5.1–4 | Source/artefacts distincts, versionnage et historique | 1/2/5 | EXP-Q-001, EXP-Q-066, EXP-Q-067, EXP-Q-069 |
| E5.5–6 | B indépendant et clôture suspendue | 10/11 | EXP-Q-068 |
| E5.7–8 | Suivi/version/permissions | 1/10.3 | EXP-Q-069 |
| E5.9–10 | Conservation et incident, pas purge distante | 10.2 | EXP-Q-070 |
| S1 | Sceau technique, validation métier séparée | 3/7 | EXP-Q-023, EXP-Q-024 |
| S2 | Clé dédiée par A, séparation/protection | 7 | EXP-Q-020, EXP-Q-022 |
| S3 | Attestation organisation/ancrage indépendant | 7 | EXP-Q-024, EXP-Q-028, EXP-Q-074 |
| S4 | Nouvelle A, succession/public historique, pas restauration privée | 7 | EXP-Q-031, EXP-Q-032 |
| R1 | Aléatoire distinct, pas réutilisation | 8 | EXP-Q-039, EXP-Q-040 |
| R2 | Mémoire seule, pas persistance produit | 8/11.1 | EXP-Q-041, EXP-Q-046 |
| R3 | Vue habilitée/canal distinct/déclaration sans preuve réception | 8/10 | EXP-Q-041, EXP-Q-042, EXP-Q-043 |
| R4 | Perte = nouvel export/secret/confirmation si source et droits | 8/10 | EXP-Q-047 |
| R5 | Ancienne copie inchangée/source inaccessible sans régénération garantie | 8.1 | EXP-Q-047, EXP-Q-070 |


## Annexe G — Couverture des exigences et rapprochement des tests

Les liens suivants sont une analyse documentaire indicative, non une preuve de couverture exécutée ni une suppression des anciens cas. Pour chaque ligne, vérifier scénario/attendu exacts de l’ancien cas (annexe I) et décliner des variantes T7. Tous les anciens cas restent NON_EXECUTE ; tous les nouveaux restent NOT_RUN. Le statut « rapprochement proposé » ne signifie pas couverture complète.

| Ancien cas | Exigence | Cas T7 rapprochés | Statut du rapprochement |
|---|---|---|---|
| EX-T01 | E1.1 | EXP-Q-001, EXP-Q-012 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T02 | E1.2 | EXP-Q-001, EXP-Q-012 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T03 | E1.3 | EXP-Q-012, EXP-Q-041 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T04 | E1.4/P2 | EXP-Q-066, EXP-Q-067 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T05 | E1.5 | EXP-Q-001, EXP-Q-066, EXP-Q-069 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T06 | E1.6/E4.2 | EXP-Q-035 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T07 | E2.3 | EXP-Q-034 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T08 | E2.4 | EXP-Q-035 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T09 | E2.6 | EXP-Q-036 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T10 | E2.7 | EXP-Q-038 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T11 | E3.1 | EXP-Q-033, EXP-Q-058 | Le refus explicite d’une remise en clair doit être une variante dédiée. |
| EX-T12 | E3.2/E4.3 | EXP-Q-058, EXP-Q-062 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T13 | E3.3/E3.5 | EXP-Q-024, EXP-Q-035 | Vérification du rattachement destinataire à tester explicitement ; attestation A distincte. |
| EX-T14 | E3.4 | EXP-Q-020, EXP-Q-022 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T15 | E3.6 | EXP-Q-041 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T16 | E3.7 | EXP-Q-020, EXP-Q-033 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T17 | E3.8 | EXP-Q-015, EXP-Q-024, EXP-Q-074 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T18 | E3.9 | EXP-Q-072 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T19 | E3.10/E5.10 | EXP-Q-070 | Mauvais destinataire après effet/incident à ajouter explicitement : couverture partielle. |
| EX-T20 | E4.1 | EXP-Q-066 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T21 | E4.4 | EXP-Q-015, EXP-Q-018, EXP-Q-061 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T22 | E4.5 | EXP-Q-057 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T23 | E4.5/E4.7 | EXP-Q-060, EXP-Q-062 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T24 | E4.6 | EXP-Q-018, EXP-Q-061 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T25 | E4.6 | EXP-Q-033, EXP-Q-061 | Publication/réception/ouverture à distinguer dans une variante explicite. |
| EX-T26 | E4.7 | EXP-Q-054, EXP-Q-055 | Quota insuffisant et absence de purge/fallback à décliner. |
| EX-T27 | E4.8 | EXP-Q-035, EXP-Q-037, EXP-Q-047, EXP-Q-064 | Nouvelle identité de tentative et accord à vérifier ensemble. |
| EX-T28 | E4.8 | EXP-Q-063 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T29 | E4.9 | EXP-Q-065 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T30 | E4.10 | EXP-Q-012, EXP-Q-041, EXP-Q-061 | Exactitude du reçu et absence de secret à décliner. |
| EX-T31 | E4.11 | EXP-Q-021 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T32 | E4 protection | EXP-Q-075 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T33 | E5.1–3 | EXP-Q-001, EXP-Q-066 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T34 | E5.4/P3 | EXP-Q-067 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T35 | E5.5–6 | EXP-Q-068 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T36 | E5.7–8 | EXP-Q-069 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T37 | E5.9 | EXP-Q-070 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T38 | E4 limites | EXP-Q-061 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T39 | A3/E2.6 | EXP-Q-036, EXP-Q-045, EXP-Q-062 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T40 | E1/E4.10 | EXP-Q-012 | Rapprochement proposé ; couverture détaillée à confirmer avant campagne. |
| EX-T41 | E4.2 | EXP-Q-005, EXP-Q-021, EXP-Q-035 | Ajouter une variante aperçu sémantique versus enveloppe aléatoire. |
| EX-T42 | E3 secret | EXP-Q-039, EXP-Q-041, EXP-Q-047 | Mode non qualifié indisponible à vérifier explicitement, pas improvisé. |

### G1 — Variantes complémentaires à instancier après revue V2

Ces variantes documentent les angles à vérifier dans les cas parents existants. Elles sont proposées à la campagne et doivent être revues avant exécution. Elles ne modifient pas la matrice approuvée des 76 parents de l’annexe C et ne valent pas preuve de couverture. Statut commun : NOT_RUN ; ENV_ID, fixture, oracle et répétitions non instanciés.

| Variante | Origine | Parents pressentis | Scénario | Attendu |
|---|---|---|---|---|
| V2-V01 | EX-T11 | EXP-Q-033/058 | Demande explicite de remise externe PARTAGEABLE en clair | Refus sans publication en clair ; autre méthode qualifiée ou différé. |
| V2-V02 | EX-T13/32 | EXP-Q-024/035/075 | Clé destinataire sans preuve de rattachement, ou demande de sa clé privée | Protection bloquée tant que non vérifiée ; aucune clé privée réclamée et aucune ouverture chez lui prétendue. |
| V2-V03 | EX-T19 | EXP-Q-035/070 | Mauvais destinataire/profil détecté après effet | Incident/preuves conservés ; nouvelle identité pour correction ; pas révocation rétroactive promise. |
| V2-V04 | EX-T25/30 | EXP-Q-033/061 | Publication vérifiée sans réception/ouverture confirmée | Reçu et UI ne confondent pas ces axes ; hash/références exacts sans secret. |
| V2-V05 | EX-T26 | EXP-Q-054/055 | Quota insuffisant pendant préparation ou réserve menacée par tiers | Refus/arrêt maîtrisé, aucune purge silencieuse ni clair hôte. |
| V2-V06 | EX-T27 | EXP-Q-035/037/047/064 | Nouvelle tentative après échec avec ancien accord/handle | Ancienne tentative tracée ; identité, confirmation et secret applicables renouvelés ; droits/source recontrôlés. |
| V2-V07 | EX-T41 | EXP-Q-005/021/035 | Deux enveloppes aléatoires pour même contenu sémantique approuvé | Liaison contenu/plan prouvée, sans exiger identité aperçu/ciphertext. |
| V2-V08 | EX-T42 | EXP-Q-039/041/047 | Méthode de secret ou protection obligatoire non qualifiée | Capacité indisponible ; aucun mécanisme improvisé ou coût abaissé. |
| V2-V09 | T4 contrôle interdocuments | EXP-Q-014/015/024 | Rapport/manifeste/descripteur chacun valablement signé mais par identités A différentes | Refus global pour incohérence d’identité attendue malgré validités mathématiques individuelles. |
| V2-V10 | E6/T5/T6 pipeline | EXP-Q-036/045/053/062/065 | Perte droits et erreur avant création workspace ou appel encore bloqué | Arrêt sûr ; pas accès secret/nouveau travail ; cleanup NONE sûr ; réservations/indisponibilité maintenues si nécessaire. |
| V2-V11 | E6 clôture | EXP-Q-063/068/069 | Succès fichiers mais panne reçu, ou panne lors enregistrement fin artefacts+B | Réconcilier sans réécriture ; pas fausse absence d’effet ni transition suivi non justifiée. |


## Annexe H — Écarts, conventions et dépendances à fermer

Ce registre ne rouvre pas les arbitrages fonctionnels généraux. Les lignes signalent des points d’implémentation, de cohérence ou de preuve à résoudre avant activation ; aucun défaut n’est réputé corrigé par sa seule inscription.

| ID | Point | Traitement attendu | Statut |
|---|---|---|---|
| H-01 | Douze mois calendaires : jour sans équivalent | Décider et tester convention UTC ; dernier jour valide du mois cible proposé, non imposé silencieusement. | À fermer |
| H-02 | Id accepte majuscules ; Path et nom extérieur exigent minuscules | Définir génération opaque_export_id compatible Path et relation exacte au nom sans changer schéma en silence. | Contrôle applicatif à instancier |
| H-03 | Receipt impose recipient_authorization_ref même pour stockage interne | Préciser référence d’autorisation interne sans inventer destinataire externe ni remise obligatoire. | Contrat à préciser |
| H-04 | Schéma n’exprime pas conditions EvidenceRef/compromise_at/PUBLISHED_VERIFIED | Appliquer contrôles sémantiques obligatoires et tests dédiés ; ne pas confondre schéma et conformité métier. | Spécifié ; à implémenter |
| H-05 | ExportState et résultats STOP_PENDING/RECONCILED_PUBLISHED_VERIFIED | Définir mapping entre état ressource, résultat de fonction et état export ; pas nouveaux enums implicites. | À instancier |
| H-06 | Max payload logique vs taille TAR S et fichiers de contrôle | Fixer calcul exact S/W, inventaire/count et bornes de sortie avant réservation/recette. | À instancier selon T6 |
| H-07 | Timers secret : inactivité 600 s non présente comme clé autonome annexe A | Conserver exigence T5 ; si profil machine l’intègre, versionner explicitement sans modifier copie approuvée. | Exigence conservée |
| H-08 | Matériel, anti-rollback, stockage protégé, writers et lecteurs absents | Sélection/version/SBOM/API/proof et qualification exacts requis ; indisponibilité bloque capacité. | À instancier |
| H-09 | Preuves de validation source et contrats détaillés A/M/P/bloc 5 non joints | Conserver validation comme statut déclaré des sources ; vérifier raccordements sans reconstitution arbitraire. | Limite documentaire |
| H-10 | Anciens EX-T vs EXP-Q | Confirmer liens G et variantes manquantes, sans déclarer une couverture par simple intitulé. | À revoir avant campagne |
| H-11 | Fixture Receipt vide avec réussite et autres exemples non métier | Conserver comme forme uniquement ; produire F01–F10 cohérents et tests sémantiques négatifs. | Limite explicitée |
| H-12 | Réservations/libération en erreur et état inconnu | Ne libérer qu’en état sûr/déterminé ; couvrir appels bloqués et copies externes possibles. | À qualifier |
| H-13 | Rôles, répétitions et conservation des preuves de qualification | Compléter baseline D avant campagne, pas durée client appliquée automatiquement. | À instancier |

### H1 — Suivi des corrections documentaires V2

Les pertes de précision identifiées ont été traitées dans les chapitres et tables indiqués en J. « Correction documentaire intégrée » n’équivaut pas à fermeture d’une dépendance technique, à implémentation ou à qualification. H-01 à H-13 restent suivis avec leurs limites initiales.

| ID | Point | Traitement attendu | Statut |
|---|---|---|---|
| H-14 | Projection du reçu client éventuel | Définir format/identité/champs/politique/droits avant disponibilité ; pas copie brute ni extension implicite B | Contrat explicité, format non défini |
| H-15 | Politique des justificatifs résiduels après purge | Attribuer durée, finalité, minimisation et accès distincts des dossiers et preuves T7 | À instancier |
| H-16 | Helpers de transition/arrêt et mappings de modèles | Implémenter et tester contrats 5 et 11.1 ; confirmation du routage section 30 sur pseudo-code réel | Correction documentaire intégrée, logiciel non vérifié |



### Limites de cette livraison

Aucune implémentation, preuve matérielle, dépendance binaire qualifiée ou exécution métier/crypto n’est fournie. Le contrôle de structure est réel mais limité (annexe E). Le corps principal reformule et organise les contenus ; seules les archives de l’annexe I reproduisent intégralement les cinq pièces initiales, avec préfixage des titres pour les séparer du référentiel courant. Les fragments T1–T7 transmis ont été intégrés et réassemblés ; leur provenance est conversationnelle, non un original binaire vérifié.

## Annexe I — Archives intégrales des cinq pièces initiales (non normatives)

Les textes suivants sont conservés pour audit documentaire et accès aux formulations historiques. Leurs anciens statuts ouverts ne remplacent pas les décisions finales du corps principal. Les niveaux de titres sont décalés pour préserver la hiérarchie du maître. Le CSV est reproduit intégralement.

### I1 — bloc-4-exports-e6-specification-consolidee.md

#### Bloc 4 — Exports : E6, consolidation et relecture de clôture

Version documentaire 1.0 — 27 octobre 2026
Projet : Audit Sécurité / Alliance Audit Key / Alfred

##### 1. Objet et statut

Ce document consolide les décisions E1 à E5 validées dans la conversation et décrit le parcours, les modèles, le pseudo-code, les erreurs, les raccordements et les tests du bloc Exports. Il constitue la spécification d’intégration à la section 30 du pseudo-code général et aux fonctions de rapport, de clôture et de suivi. Il ne remplace pas le pseudo-code intégral.

État : décisions fonctionnelles E1–E5 validées ; rédaction E6 produite ; essais non exécutés. Les choix techniques non arrêtés sont recensés en section 15. Les règles de fonctionnement antérieures restent applicables : A1–A7, M1–M8, P1–P3.

Le terme « final » désigne un export du rapport validé, non un logiciel qualifié ni une signature électronique juridiquement qualifiée. Aucune telle qualification n’est revendiquée.

##### 2. Référence des arbitrages acquis

| Groupe | Décisions consolidées |
|---|---|
| E1.1 | PDF et JSON d’un même profil partagent le même périmètre de divulgation, y compris métadonnées et annexes. |
| E1.2 | Réduire le détail ne change pas les conclusions ; limites et incertitudes importantes restent visibles. |
| E1.3 | Dossier complet = données autorisées effectivement collectées/conservées ; aucun droit supplémentaire sur secrets ou contenu privé. |
| E1.4 | Chronologie constat → décision → intervention → vérification → reste à traiter préservée. |
| E1.5 | Chaque dérivé possède profil, révision, référence source et propres empreintes. |
| E1.6 | Prévisualisation du contenu réellement remis ; changement déterminant = nouvelle présentation/confirmation. |
| E2.1–2 | Préparation/prévisualisation et génération finale selon droits ; auditeur sous délégation valide et mandat ; dirigeant également habilitable. Alfred ne décide pas l’autorisation. |
| E2.3–5 | Remise externe autorisée par dirigeant ou délégation explicite de remise ; confirmation exacte pour une opération ; tout changement déterminant l’invalide. |
| E2.6–7 | Pas de nouveau lancement après expiration/révocation ; arrêt sûr d’une publication engagée ; brouillon externe interdit par défaut en V1, aucune exception activée ici. |
| E3.1–2 | Toute remise externe chiffrée, même partageable ; sur la clé, stockage protégé sans copie lisible automatique sur le poste. |
| E3.3–7 | Destinataire habilité identifié ; protection dédiée distincte du dossier/B ; clé publique vérifiée ou secret aléatoire propre à l’export ; secret par canal distinct ; remise séparée par destinataire par défaut. |
| E3.8–10 | Vérification locale documentée ; pas de repli en clair ; aucune révocation rétroactive d’une copie déjà remise/déchiffrée promise. |
| E4.1–3 | Source figée et cohérente ; confirmation liée au plan exact ; préparation sur espace protégé de la clé. |
| E4.4–6 | Contrôle du contenu, signatures, protection et intégrité ; pas d’écrasement silencieux ; publication réussie seulement après vérification des fichiers écrits. |
| E4.7–10 | Échecs explicites ; nouvelle tentative avec identité/confirmation propres ; nettoyage applicatif lorsque possible ; reçu sans secret. |
| E4.11 | Graphe d’empreintes/signatures sans circularité ; empreinte visible précisément désignée. |
| E5.1–4 | Identité commune d’audit/source, identités d’artefacts distinctes ; source immuable ; nouveaux dérivés versionnés ; historique des remédiations conservé. |
| E5.5–6 | Sauvegarde B distincte de l’export ; succès export conservé si B échoue ; clôture complète suspendue sans remise automatique répétée. |
| E5.7–8 | Suivi référencé à la version validée ; document ultérieur identifié et soumis aux permissions/export. |
| E5.9–10 | Copies produit gérées selon conservation ; copies hors contrôle sous responsabilité destinataire ; erreur de remise = incident tracé, pas effacement de l’historique. |

Le chiffrement externe systématique remplace l’ancienne formulation « selon canal ». Les modalités exactes de format/algorithme restent à sélectionner ; la règle de protection ne reste pas optionnelle.

##### 3. Profils, formats et matrice de contenu validée

Profils : INTERNE_DETAILLE et PARTAGEABLE pour PDF/JSON ; DOSSIER_COMPLET pour le bundle d’archivage. Un PDF n’est pas automatiquement partageable ; un JSON n’est pas automatiquement interne. Le dossier complet n’est jamais une diffusion générale par défaut.

| Catégorie | Interne détaillé PDF/JSON | Partageable PDF/JSON | Dossier complet |
|---|---|---|---|
| Audit/date/version | Inclus | Inclus | Inclus |
| Organisation | Identité client | Identité client ; variante anonymisée explicitement identifiée possible | Incluse |
| Méthode/périmètre/exclusions | Détaillés | Synthèse fidèle à la portée | Détaillés |
| Couverture/lacunes/limites | Incluses | Incluses, jamais atténuées pour améliorer le résultat | Incluses |
| Constats/priorités | Détails utiles | Synthèse avec détails techniques réduits | Inclus |
| Inventaire | Détail utile au traitement | Agrégé par catégorie, sans inventaire nominatif | Collecte autorisée complète |
| Identifiants stables | Inclus | Alias propre au profil si nécessaire | Inclus |
| Noms/IP/MAC/séries | Selon besoin de traitement | Exclus par défaut | Données autorisées des preuves |
| Comptes | Métadonnées nécessaires | Exclus par défaut | Métadonnées autorisées, sans secrets |
| Services/ports/versions | Détails utiles | Familles de problèmes/impact, pas cartographie exploitable détaillée | Collecte autorisée |
| CVE | Correspondance et limites prouvées | Références pertinentes sans association technique détaillée à un actif identifiable | Provenance/base/version |
| Déclarations | Extraits structurés nécessaires | Synthèse sans données personnelles inutiles | Déclarations conservées autorisées |
| Décisions de remédiation | Appliquer/différer/refuser/sauter et motifs utiles | Synthèse traitements/restes | Historique autorisé |
| Avant/après | Résumé et références | Résultats synthétiques/incertitudes | États/tentatives/vérifications liés |
| Paramètres d’exécution | Si nécessaires ; détails dans dossier | Exclus | Paramètres non secrets et versions |
| Preuves | Extraits sélectionnés/masqués | Aucune preuve brute ; extrait neutralisé seulement indispensable | Preuves autorisées |
| Sorties brutes | Pas systématiques | Exclues | Si effectivement conservées selon collecte |
| Journaux | Synthèse/références | Pas de journal détaillé | Journal autorisé, sans secrets |
| Intervenants | Identité selon rôle et nécessité | Rôle/organisation par défaut | Acteurs habilités traçables |
| Versions produit/règles/bases | Interprétation des résultats | Méthode/références utiles | Manifestes/références, pas tous binaires imposés |
| Vérification | Selon format | Selon format | Incluse |

Les champs « selon besoin » sont résolus par une politique explicite de sélection et l’aperçu, pas par divulgation libre du modèle. La confidentialité du partageable n’est pas équivalente à une garantie d’anonymat : une variante anonymisée demande une méthode technique définie avant disponibilité.

###### Données interdites

Codes dirigeant/auditeur, secrets administrateur, clés privées, clés source DEK/KEK, matériel de récupération B, tokens d’accès et contenu privé exclu ne sont pas des données exportables. Un secret propre à l’enveloppe peut être encapsulé pour son destinataire par le protocole qualifié ; il n’est jamais placé en clair dans le contenu, le nom de fichier ou le reçu.

La preuve de validation contient des références vérifiables, jamais le secret utilisé pour authentifier le validateur. L’index d’export ne révèle pas dans ses noms/chemins des informations retirées du profil.

##### 4. Permissions et parcours utilisateur

| Action | Dirigeant | Auditeur délégué | Alfred |
|---|---|---|---|
| Préparer/prévisualiser | Selon droits dossier | Selon droits et délégation valides | Accompagne sans autoriser |
| Générer un export final | Rapport validé et droits vérifiés | Rapport validé, mandat/délégation valides | Aucune autorité propre |
| Remise externe | Autorise selon ses droits | Seulement délégation explicite profil/destinataire/destination | Présente la proposition |
| Diffuser un brouillon externe | Aucune voie activée par ce document | Aucune voie activée | Aucune |
| Déchiffrer au nom du client | Aucun contournement des facteurs requis | Idem | Aucun accès libre aux clés |

Aucune nouvelle obligation générale de saisie du code dirigeant n’est ajoutée par E6. Les confirmations d’export et contrôles d’autorité d’E2 restent requis. Déverrouiller une session ne renouvelle pas une délégation.

Parcours : expliquer le profil → sélectionner source/formats/contenu → identifier destinataire/destination → vérifier protection/lecture → prévisualiser → confirmer exactement → générer et vérifier → publier et vérifier → produire reçu → remettre le secret séparément si applicable → traiter la sauvegarde B distinctement → poursuivre selon le contrat de clôture.

Une génération interne sans remise externe et une remise externe ont des plans distincts et les droits correspondant à leur destination. Copier sur le disque hôte est une remise externe explicite, pas un répertoire temporaire implicite.

##### 5. Modèles de données

```text
ExportSourceSnapshot:
  snapshot_id, audit_id, report_id, report_version, report_hash
  final_validation_record_ref
  authorized_fact_refs, finding_refs, remediation_history_refs
  evidence_index_version, source_manifest_hash
  data_cutoff_sequence, schema_versions, time_confidence

ExportPlan:
  export_id, generation_attempt_id, source_snapshot_id
  profile, profile_policy_version, derivative_revision
  formats, selected_annex_refs, selection_digest
  recipient_id, recipient_authorization_ref
  destination_descriptor, destination_identity_if_available
  protection_method, recipient_public_key_fingerprint_optional
  protection_parameters_ref_without_secret
  preview_id, preview_content_digest, plan_digest
  requested_by, state

ExportApproval:
  approval_id, actor_id, audit_id
  plan_digest, source_snapshot_id
  credential_and_delegation_generations
  issued_at, expires_at, consumed

ExportArtifact:
  artifact_id, export_id, profile, format
  source_report_version, derivative_revision
  plaintext_content_manifest_ref_protected
  published_bytes_hash, size_bytes, signature_refs
  encryption_envelope_metadata_nonsecret
  publication_state, written_verification_ref

ExportReceipt:
  receipt_id, export_id, attempt_id, actor_id
  source_version, profile, artifact_ids_and_hashes
  recipient_authorization_ref, destination_descriptor
  protection_method_nonsecret, publication_result
  local_timestamp, time_confidence
  reception_status, opening_status
  previous_attempt_ref_optional
```

Le reçu complet reste dans le dossier protégé. Les métadonnées livrées avec le partageable sont filtrées selon E1, sans réintroduire par un reçu joint les identités exclues du profil. Le reçu de publication est postérieur à la génération ; il n’est pas ajouté rétroactivement au même bundle au prix d’une nouvelle empreinte silencieuse.

##### 6. États et résultats indépendants

```text
ExportState:
  PREPARING
  PREVIEW_READY
  AWAITING_CONFIRMATION
  APPROVED
  GENERATING
  VERIFYING_PREPUBLICATION
  READY_TO_PUBLISH
  PUBLISHING
  VERIFYING_WRITTEN_ARTIFACTS
  PUBLISHED_VERIFIED
  BLOCKED
  FAILED
  INTERRUPTED_RECONCILIATION_REQUIRED
  CANCELLED

BackupBStatus:
  NOT_STARTED | PENDING_CLIENT_KEY | RUNNING | VERIFIED | FAILED | UNKNOWN

DeliveryStatus:
  NOT_REMITTED | REMITTED | RECEPTION_CONFIRMED | UNKNOWN

OpeningStatus:
  NOT_CONFIRMED | CONFIRMED_BY_RECIPIENT | FAILED_REPORTED
```

PUBLISHED_VERIFIED signifie fichiers écrits et vérifiés, pas réception/ouverture attestée. Un export multifichier n’est entièrement publié que lorsque tous les artefacts obligatoires sont vérifiés ; conserver les statuts individuels en cas de succès partiel.

Si un fichier a été écrit mais n’est pas vérifiable, conserver un état incertain et alerter sur l’existence possible d’une copie ; ne pas affirmer qu’aucune remise n’a eu lieu. Aucun reçu de réussite globale n’est créé.

Rapport.validated, Export.state, BackupB.status et suivi sont distincts. Une défaillance de B n’invalide pas le rapport ni les exports effectivement vérifiés, mais empêche la clôture complète prévue.

##### 7. Protection, signature et vérification

Toute remise externe est chiffrée par clé publique vérifiée ou secret aléatoire dédié via méthode qualifiée. PDF/JSON peuvent être regroupés dans une enveloppe chiffrée. Bundle complet chiffré/signé et JSON signé ; le PDF porte l’empreinte d’un objet explicitement nommé.

Les clés d’export sont distinctes des clés de protection du dossier/B et des clés privées de signature des versions logicielles. Le composant d’export n’acquiert pas le secret de signature de l’éditeur des mises à jour. L’identité du signataire du dossier et son ancrage de confiance restent à définir techniquement.

###### Graphe non circulaire — contrainte normative

1. Construire un contenu source figé et un manifeste de contenu autorisé.
2. Définir un objet d’ancrage qui n’inclut ni son propre hash, ni le PDF qui affichera son empreinte, ni l’empreinte finale de l’enveloppe qui le contiendra.
3. Afficher dans le PDF l’empreinte de cet objet avec son type/version et sa portée de vérification.
4. Générer les fichiers finaux et leurs signatures/manifeste selon un schéma qualifié sans auto-référence.
5. Calculer les empreintes des octets publiés après chiffrement pour vérifier la copie écrite.

Le choix exact de l’objet d’ancrage et de la canonicalisation est une dépendance technique, pas un choix cryptographique arrêté par ce texte. Tant que ce choix n’est pas résolu, l’adaptateur d’export reste bloqué. Une empreinte visible du contenu source n’est pas l’empreinte du PDF ou du bundle final.

###### Vérification de protection

- Clé publique : vérifier rattachement au destinataire et empreinte sélectionnée, construire l’enveloppe selon format qualifié ; ne pas exiger sa clé privée ni prétendre avoir testé le déchiffrement chez lui.
- Secret : vérifier génération, protocole et envelope selon méthode qualifiée ; capacité de déchiffrement de test locale uniquement si compatible avec la gestion de secret retenue.
- Signature : vérifier avec l’ancrage attendu ; une clé fournie avec le fichier ne suffit pas à prouver seule l’identité du signataire.
- Relecture publiée : comparaison des octets écrits aux artefacts validés et vérification des structures/signatures accessibles selon l’enveloppe.
- Contrôle sémantique : vérifier correspondance PDF/JSON, présence des limites et absence de champs interdits ; une vérification de hash seule ne prouve pas le bon contenu.

Les moyens publics de vérification sont accessibles localement selon le paquet de remise défini ; aucune dépendance à un service cloud n’est introduite. Les informations d’état de confiance utilisées hors ligne sont datées ; ne pas promettre une connaissance en temps réel des révocations.

##### 8. Prévisualisation et confirmation exacte

La sélection est figée dans un objet sérialisé de manière déterministe. L’aperçu doit couvrir les données visibles et les métadonnées/annexes/JSON réellement générés. Il ne peut pas n’être qu’une page de synthèse sans lien avec les sorties.

La confirmation lie source, profil, formats, contenu/annexes, destinataire, destination et paramètres publics de protection. Une résolution d’identité de destination modifiée exige revalidation ou nouvelle confirmation selon son impact ; une substitution détectée ne permet pas de poursuivre en silence.

Le chiffrement peut produire des octets différents à chaque génération. L’auditeur confirme le plan et le contenu sémantique exact ; les octets finaux sont liés à ce plan par le manifeste et les contrôles. Ne pas exiger une identité binaire entre prévisualisation et enveloppe aléatoire qui n’existe pas encore.

##### 9. Pseudo-code normatif

```text
FUNCTION PrepareFinalExport(context, request):
  REQUIRE AuthorizedUnlockedSession(context)
  REQUIRE ActorMayPrepareSelectedProfile(context, request.profile)
  REQUIRE ReportFinalValidationExists(context)
  REQUIRE ProductAndAuditIntegrityVerified(context)
  REQUIRE NOT BlockingSecurityIncident(context)
  source = FreezeCoherentValidatedSourceSnapshot(context)
  REQUIRE SnapshotMatchesValidatedReport(source)
  plan = BuildTypedExportPlan(source, request)
  REQUIRE ProfileAndContentPolicyResolved(plan)
  REQUIRE RecipientAndDestinationAuthorizationResolved(context, plan)
  REQUIRE QualifiedExportProtectionMethodAvailable(plan)
  REQUIRE NoSourceOrRecoverySecretSelected(plan)
  content = BuildProfileProjectionFromSnapshot(source, plan)
  CALL CheckDisclosureParityForPDFAndJSON(content)
  CALL ValidateMandatoryLimitationsAndHistory(content)
  preview = RenderExactContentPreviewAndDisclosureSummary(content, plan)
  plan.preview_content_digest = DigestCanonicalProjection(content)
  plan.plan_digest = DigestCanonicalPlanWithoutSecret(plan)
  CALL PersistProtectedPlanAndPreviewReference(plan, preview)
  RETURN PendingExactExportConfirmation(plan)
END FUNCTION

FUNCTION ConfirmFinalExport(context, export_id, user_decision):
  plan = LoadProtectedExportPlan(export_id)
  REQUIRE ActorMayGenerateAndIfNeededRemit(context, plan)
  REQUIRE SourcePlanPreviewStillUnchanged(plan)
  IF user_decision != CONFIRM THEN
    RETURN RecordExportDeferredRefusedOrCancelled(plan, user_decision)
  ENDIF
  approval = CreateSingleUseApprovalBoundToExactPlan(context, plan)
  CALL PersistApprovalWithoutSecret(approval)
  RETURN approval
END FUNCTION

FUNCTION GenerateVerifyAndPublishExport(context, export_id, approval):
  plan = LoadProtectedExportPlan(export_id)
  LOCK ExportAndDestinationReservation(plan)
  work = NONE
  TRY:
    REQUIRE AuthorizedUnlockedSessionAndDelegation(context)
    REQUIRE ActorMayGenerateAndIfNeededRemit(context, plan)
    REQUIRE ExactApprovalCurrentAndUnconsumed(plan, approval)
    REQUIRE SourceSnapshotStillValidAndUnmodified(plan)
    REQUIRE IntegrityAndIncidentPolicyAllowFinalExport(context)
    REQUIRE DestinationAndProtectionStillMatchApprovedPlan(plan)
    REQUIRE SignedExportAdapterConfigurationFullyResolved(plan)
    REQUIRE StorageQuotaAndProtectedWorkspaceAvailable(plan)
    CALL ReserveDestinationNamesWithoutSilentOverwrite(plan)
    CALL PersistAttemptPreparedAndConsumeSingleUseApproval(context, plan, approval)
    work = CreateProtectedWorkspaceOnAuditKey(plan)
    CALL SetExportState(plan, GENERATING)
    content = LoadFrozenAuthorizedProjection(plan)
    REQUIRE DigestCanonicalProjection(content) == plan.preview_content_digest
    artifacts = GenerateAndProtectWithQualifiedNonCircularScheme(content, plan, work)
    CALL SetExportState(plan, VERIFYING_PREPUBLICATION)
    REQUIRE SemanticDisclosureAndMandatorySectionChecksPass(artifacts, plan)
    REQUIRE SignaturesEnvelopeAndArtifactIntegrityChecksPass(artifacts, plan)
    CALL PersistExpectedArtifactHashesBeforePublication(plan, artifacts)
    CALL RecheckAuthorizationAndDestinationBeforeExternalWrite(context, plan)
    CALL SetExportState(plan, PUBLISHING)
    published = PublishWithoutSilentOverwriteUsingQualifiedDestinationMethod(artifacts, plan)
    CALL SetExportState(plan, VERIFYING_WRITTEN_ARTIFACTS)
    IF NOT AllMandatoryPublishedArtifactsMatchExpectedBytes(published, artifacts) THEN
      CALL RecordPartialPublicationAndPossibleExistingCopies(plan, published)
      RETURN ExportNotVerified()
    ENDIF
    CALL SetExportState(plan, PUBLISHED_VERIFIED)
    receipt = AppendProtectedReceiptWithoutSecret(plan, published)
    RETURN ExportResult(PUBLISHED_VERIFIED, receipt)
  CATCH authorization_or_interruption:
    CALL ApplyExportSpecificSafeStopWithoutAssumingNoCopyExists(plan)
    CALL RecordInterruptedAttemptAndReconciliationRequired(plan)
    RETURN ExportInterrupted()
  CATCH error:
    CALL RecordFailureAndActualKnownPublicationState(plan, error)
    RETURN ExportFailureOrUnknownFromObservedEvidence()
  FINALLY:
    CALL CleanupProtectedWorkspaceIfAccessibleOrMarkPending(work)
    UNLOCK ExportAndDestinationReservation(plan)
END FUNCTION
```

Les helpers de publication ne supposent pas une atomicité universelle du support. Leur qualification doit préciser visibilité des fichiers partiels, noms provisoires, renommage éventuel, synchronisation de l’écriture et vérification. L’écriture et le journal de réussite ne sont pas une transaction unique : panne après publication = réconciliation obligatoire.

```text
FUNCTION ResumeOrRetryExport(context, previous_attempt_id):
  previous = LoadPreviousAttempt(previous_attempt_id)
  CALL ReconcileActualDestinationAgainstStoredExpectedHashes(previous)
  IF AllPreviousMandatoryArtifactsVerifiedWithoutNewPublication(previous) THEN
    CALL AppendRecoveryReceiptForPreviouslyVerifiedPublication(previous)
    RETURN PreviousPublicationReconciled()
  ENDIF
  // Nouvelle génération/publication : nouvelle tentative et confirmation.
  new_plan = CreateNewAttemptLinkedToPrevious(previous)
  REQUIRE CurrentAuthorityAndSourceStillValid(context, new_plan)
  RETURN PrepareFreshPreviewAndRequestNewConfirmation(new_plan)
END FUNCTION
```

La réconciliation en lecture ne rejoue pas l’autorisation ; elle constate des octets déjà publiés. Tout nouveau fichier publié ou remplacé nécessite la nouvelle opération de confirmation. Aucun succès partiel ne déclenche une répétition automatique des remises réussies.

##### 10. Gestion des interruptions et des secrets

| Situation | Traitement obligatoire |
|---|---|
| Perte de droits avant nouvelle opération | Aucun lancement ; plan conservé protégé selon politique |
| Perte de droits pendant publication | Arrêt sûr propre au writer, vérification possible des copies, résultat explicite ; pas de publication supplémentaire |
| Retrait clé avant génération | Bloquer ; pas de fallback sur disque hôte |
| Retrait clé après effet externe possible | Marquer état incertain si journal indisponible ; réconciliation lors reprise, pas de faux « rien écrit » |
| Quota insuffisant | Refus avant génération/écriture non maîtrisée ; pas de purge silencieuse de preuves |
| Destination changée/non reconnue | Nouvelle vérification et confirmation si déterminant |
| Fichier existant | Pas d’écrasement implicite ; nouveau nom ou choix explicite dans nouveau plan |
| Mauvais destinataire/profil déjà remis | Incident, preuve de remise conservée ; correction avec nouvelle identité, aucune révocation rétroactive promise |
| Nettoyage impossible | Marquer nettoyage pending et traitement à la prochaine disponibilité du support ; pas de garantie d’effacement physique absolu |
| Secret de remise perdu | Procédure qualifiée à appliquer ; ne pas réutiliser les secrets dirigeant/auditeur/source/B et ne pas promettre récupération opérateur |

Le mode secret dédié exige encore une décision technique de conservation/remise/reprise du secret : mémoire uniquement, encapsulation client ou autre mécanisme approuvé. Tant que cette politique n’est pas définie, ce mode n’est pas rendu disponible. Le reçu n’en contient jamais la valeur. Une remise du fichier n’est pas une preuve de remise du secret.

##### 11. Rapport, B, suivi et conservation

###### P2/P3

Le snapshot conserve le constat initial et les liens aux tentatives/vérifications. Le partageable réduit les détails, pas les conclusions. « Non retenue » n’est pas « risque accepté » ; déclaration AM n’est pas succès prouvé ; « à vérifier » reste visible.

###### Source figée et historique d’export

Le snapshot exporté a un cutoff explicite. Les reçus d’export et les événements de sauvegarde générés ensuite sont ajoutés au dossier vivant protégé, pas injectés rétroactivement dans le même artefact déjà signé. Une exportation ultérieure du dossier peut comporter ces événements dans une nouvelle identité d’artefact, sans modifier le rapport source.

###### Fin de parcours

```text
FUNCTION CompleteFinalArtifactsAndBackup(context):
  REQUIRE context.report.final_validation == TRUE
  export_status = LoadCurrentRequiredExportPublicationStatus(context)
  IF export_status != PUBLISHED_VERIFIED THEN
    RETURN PendingExportWithoutInvalidatingReport()
  ENDIF
  backup_status = EnsureFinalClientBackupOnKeyBUsingSeparateContract(context)
  IF backup_status != VERIFIED THEN
    CALL ShowExportsPublishedButBackupBPending(context, backup_status)
    RETURN PendingBackupWithoutRepeatingSuccessfulRemittances()
  ENDIF
  CALL RecordArtifactAndBackupCompletion(context)
  RETURN EligibleForFollowUpTransitionUnderItsAccessContract()
END FUNCTION
```

Le bloc Exports n’ajoute pas une obligation d’envoyer à un tiers pour terminer l’audit : distinguer livrables obligatoires sur support protégé et remise externe optionnelle autorisée. Le succès d’une sauvegarde B ne vaut pas reçu de remise.

###### Suivi

Le suivi référence audit, version validée, constats et actions ; ses événements sont append-only au sens métier de non-écrasement de l’historique. Un document ultérieur porte sa référence/version et repasse par les contrôles d’export. Accès, stockage et fonctionnement complet du suivi restent au bloc 5.

###### Conservation

Copies gérées : rétention et purge selon politique dossier ; ne pas supprimer un rapport pour libérer de l’espace silencieusement. Copies remises hors contrôle : responsabilité destinataire indiquée, pas de purge distante promise. Durée de conservation des justificatifs résiduels après purge à traiter dans la politique de conservation et non déduite automatiquement de la présence d’un reçu.

##### 12. Événements et observabilité

Événements : plan préparé, aperçu présenté, décision, confirmation créée/invalidée/consommée, génération début/fin, refus de données, protection appliquée, contrôle échoué/réussi, publication début, fichiers publiés/vérifiés/partiels, reçu, incident, nettoyage pending/terminé, réconciliation et sauvegarde B distincte.

Chaque événement contient identifiant et séquence, audit/source/plan/tentative, acteur/rôle, horodatage/statut temporel, état et motif non secret. Les détails de destinataire sont conservés uniquement dans les espaces autorisés ; aucune donnée retirée du partageable ne fuit par métadonnée d’erreur, nom de fichier ou log joint.

##### 13. Relecture de cohérence E6

| Vérification | Conclusion documentaire |
|---|---|
| E1 profils et formats | Distincts ; projection commune PDF/JSON et filtrage des métadonnées prévus |
| E2 droits | Préparation, génération, remise séparées ; mandat et délégation contrôlés |
| E3 confidentialité | Remise externe toujours chiffrée ; protection distincte dossier/B ; pas de fallback clair |
| E4 pipeline | Source figée, confirmation exacte, génération protégée, publication puis vérification |
| E4 empreintes | Non-circularité imposée ; objet exact et canonicalisation encore à définir techniquement |
| E5 identité | Source, dérivé, artefact et tentative distincts |
| A1–A7 | Aucun nouveau lancement sans droit ; interruption sûre et réconciliation |
| P2/P3 | Avant/après et état courant distincts ; rapport validé immuable |
| B | Opération et résultat séparés ; échec sans annuler rapport/exports ni répéter remises |
| Suivi | Contrat de référence défini, sans prétendre clore le bloc 5 |
| Qualification | Exigences testables recensées, aucun test déclaré exécuté |

Cette relecture est documentaire. Elle ne démontre pas que l’implémentation satisfait déjà les invariants.

##### 14. Matrice de tests d’acceptation

| Test | Exigence | Scénario | Résultat attendu |
|---|---|---|---|
| EX-T01 | E1.1 | Donnée exclue du PDF mais présente JSON/métadonnée | Export bloqué |
| EX-T02 | E1.2 | Partageable masque une lacune déterminante | Export bloqué ; conclusion fidèle exigée |
| EX-T03 | E1.3 | Secret source/B ou code dans annexe | Sélection refusée, aucune divulgation |
| EX-T04 | E1.4/P2 | Correction vérifiée pendant audit | Constat initial et chronologie conservés |
| EX-T05 | E1.5 | Nouvelle révision partageable | Nouvelle identité/empreinte ; source inchangée |
| EX-T06 | E1.6/E4.2 | Contenu changé après aperçu | Nouvel aperçu et confirmation |
| EX-T07 | E2.3 | Auditeur sans délégation de remise externe | Remise refusée |
| EX-T08 | E2.4 | Autre destinataire/destination après confirmation | Confirmation invalide |
| EX-T09 | E2.6 | Expiration/révocation avant lancement | Aucune nouvelle génération/publication |
| EX-T10 | E2.7 | Rapport brouillon demandé en externe | Refus par défaut V1 |
| EX-T11 | E3.1 | Partageable externe demandé en clair | Refus, chiffrement requis |
| EX-T12 | E3.2/E4.3 | Clé indisponible et disque hôte accessible | Pas de fallback de préparation en clair sur hôte |
| EX-T13 | E3.3/E3.5 | Clé publique non reliée au destinataire | Protection/remise bloquée |
| EX-T14 | E3.4 | Tentative réutilisation clé source/B | Refus |
| EX-T15 | E3.6 | Secret placé dans reçu/nom/message du fichier | Refus de ce chemin de remise |
| EX-T16 | E3.7 | Deux destinataires sans configuration dédiée | Deux remises distinctes par défaut |
| EX-T17 | E3.8 | Signature avec clé substituée | Vérification de confiance échoue, pas de succès |
| EX-T18 | E3.9 | Destinataire non équipé | Différer/assister, jamais fallback clair |
| EX-T19 | E3.10/E5.10 | Mauvais destinataire après effet | Incident et historique conservés, pas de révocation promise |
| EX-T20 | E4.1 | Source vivante modifiée pendant génération | Snapshot confirmé inchangé ; incohérence bloquée |
| EX-T21 | E4.4 | Signature/enveloppe/manifest corrompu | Aucune publication finale déclarée prête |
| EX-T22 | E4.5 | Fichier destination préexistant | Aucun écrasement silencieux |
| EX-T23 | E4.5/E4.7 | Retrait support pendant copie | État partiel/inconnu ; pas de reçu de réussite |
| EX-T24 | E4.6 | Copie tronquée ou octets différents | Vérification échouée |
| EX-T25 | E4.6 | Fichier publié, aucune réception confirmée | Publié distinct de reçu/ouvert |
| EX-T26 | E4.7 | Quota insuffisant | Blocage sans purge silencieuse ni copie hôte |
| EX-T27 | E4.8 | Nouvelle tentative après échec | Nouvelle identité et confirmation ; source autorisée vérifiée |
| EX-T28 | E4.8 | Panne après écriture avant reçu | Réconciliation lecture ; pas de réécriture automatique |
| EX-T29 | E4.9 | Nettoyage impossible support retiré | Nettoyage pending et alerte, pas de garantie zéro trace |
| EX-T30 | E4.10 | Reçu d’export inspecté | Références et hashes exacts, aucun secret |
| EX-T31 | E4.11 | PDF porte hash de son propre bundle contenant PDF | Cycle détecté ; génération interdite |
| EX-T32 | E4 protection | Clé privée destinataire indisponible | Ne pas la demander ; aucune affirmation de déchiffrement testé |
| EX-T33 | E5.1–3 | Deux profils d’un rapport | Identités propres, même référence source, contenu conforme |
| EX-T34 | E5.4/P3 | AM déclarée sans preuve | Non vérifiée, pas corrigée |
| EX-T35 | E5.5–6 | Export réussi puis B échoue | Rapport validé ; exports conservés ; B pending ; pas clôture complète |
| EX-T36 | E5.7–8 | Événement suivi après rapport validé | Source immuable ; document ultérieur distinct si nécessaire |
| EX-T37 | E5.9 | Purge gérée après copie remise | Certificat ne prétend pas effacer copie hors contrôle |
| EX-T38 | E4 limites | Plusieurs fichiers, un seul échoue | Statuts individuels et pas de réussite globale |
| EX-T39 | A3/E2.6 | Verrouillage pendant publication | Arrêt sûr selon writer, vérification copies, aucune nouvelle remise |
| EX-T40 | E1/E4.10 | Reçu détaillé joint au partageable | Pas de réintroduction des données exclues |
| EX-T41 | E4.2 | Chiffrement aléatoire change octets finaux | Contenu/plan liés ; pas fausse exigence identité aperçu/enveloppe |
| EX-T42 | E3 secret | Politique de cycle de secret non résolue | Mode indisponible, aucun mécanisme improvisé |

Statuts : NON_EXECUTE, REUSSI, ECHEC, BLOQUE, NON_APPLICABLE_JUSTIFIE. Tous les tests sont initialement NON_EXECUTE. Les fixtures utilisent des données synthétiques. Le plan de qualification doit sélectionner les OS, formats de fichiers, supports, gestionnaires de fichiers, lecteurs et bibliothèques ; les tests d’E6 ne remplacent pas les essais matériels.

##### 15. Dépendances techniques à fermer avant disponibilité

| ID | Élément non arrêté | Condition de sortie |
|---|---|---|
| ET-01 | Formats PDF/JSON/bundle/enveloppe, versions et schémas | Spécification exacte et lecteurs de référence |
| ET-02 | Algorithmes/bibliothèques/paramètres | Choix documentés, maintenus, testés ; pas de crypto maison |
| ET-03 | Signataire du dossier et protection des clés | Identité de signature, provisionnement et séparation de la signature éditeur ; aucun secret exporté |
| ET-04 | Graphe de manifestes/empreinte PDF/canonicalisation | Aucune circularité ; objet d’ancrage exact et sérialisation testée |
| ET-05 | Clé publique destinataire et confiance hors ligne | Identité vérifiée, état de validité connu/daté et traitement des cas inconnus |
| ET-06 | Secret dédié de remise | Génération, présentation, canal distinct, durée de vie/conservation, oubli et reprise définis |
| ET-07 | Projection/masquage/alias/anonymisation | Politique versionnée ; absence de fuite PDF/JSON/métadonnées/annexes prouvée |
| ET-08 | Aperçu exact | Liaison déterministe contenu/plan/artefacts ; pas d’écart sémantique |
| ET-09 | Writers par support et chemins | Pas d’écrasement, contrôle de substitution, publication incomplète et relecture qualifiés |
| ET-10 | Bornes et quotas | Estimation espace, limites mémoire/temps, réserve fixe et saturation résolues |
| ET-11 | État reprise/journal/reçus | Crash avant/après effet, anti-rejeu et idempotence de réconciliation testés |
| ET-12 | Confidentialité de l’environnement | Gestion des temporaires, buffers et limites OS explicitées, aucune garantie absolue d’absence de trace |

ET-06 et l’identité du signataire ET-03 peuvent nécessiter un choix de gouvernance, pas seulement du code. La validation fonctionnelle ne permet pas d’inventer la garde d’une clé privée ou la conservation d’un secret. Si une clarification métier est nécessaire, la demander explicitement et la tracer avant disponibilité.

Le paramètre de réserve fixe de stockage, déjà signalé dans le projet, reste une dépendance ; E6 ne lui attribue pas arbitrairement 2 Go. Les entrées techniques manquantes bloquent le chemin concerné, pas les autres travaux documentaires.

##### 16. Intégration et clôture

1. Reporter E1–E5 et les schémas dans la section Exports du document principal.
2. Remplacer la fonction générique ExportControlledAuditBundle par un routage vers le pipeline de cette spécification.
3. Raccorder les états du rapport, le résultat de publication et le statut B séparément.
4. Appliquer les garde-fous de session et d’autorisation juste avant génération et publication ; ne pas réutiliser le seul contrôle initial.
5. Raccorder le snapshot aux constats et remédiations P2/P3, sans écraser l’avant/après.
6. Ajouter la matrice de tests et le registre ET au dossier de qualification.
7. Ne pas déclarer le bloc 5 terminé : accès/stockage du suivi restent à traiter.

État après rédaction : décisions fonctionnelles E1–E5 closes ; E6 rédigé et relu pour cohérence documentaire ; consolidation physique dans la dernière version intégrale encore nécessaire ; implémentation et qualification non réalisées. Cette livraison ne prétend pas avoir modifié les versions intégrales générées lors de messages précédents.

##### 17. Historique

- E1 règles confirmées le 27/10/2026 à 13 h 47 ; matrice à 13 h 55.
- E2 confirmé à 13 h 52.
- E3 confirmé à 13 h 58.
- E4 confirmé à 14 h 01.
- E5 confirmé à 14 h 03.
- E6 rédigé sur demande à 14 h 44.

Les précisions de schéma, d’états et de reprise traduisent les arbitrages en contrats testables. Les dépendances ET ne sont pas présentées comme des choix déjà validés ni comme des essais réussis.


### I2 — bloc-4-e6-complement-gouvernance-validee.md

#### Bloc 4 — Complément de gouvernance S1–S4 et R1–R5

Révision du 27 octobre 2026. Validation utilisateur : 14 h 58.

##### Portée

Mise à jour ciblée de la spécification E6. La dernière version intégrale générée n’est pas jointe au présent tour ; ce complément ne prétend pas l’avoir écrasée ou reconstituée. Les arbitrages E1–E5 demeurent acquis. Les précisions ci-dessous remplacent les ambiguïtés ET-03 et ET-06 au niveau de la gouvernance ; leur implémentation et qualification restent à traiter.

##### Décisions validées

| Référence | Sujet | Règle |
|---|---|---|
| S1 | Identité du signataire | Sceau technique Alliance Audit Key lié à A ; identité auditeur et validation métier séparées ; pas de signature personnelle ou qualifiée revendiquée. |
| S2 | Garde de la clé privée | Clé de signature dédiée par A, protégée localement, distincte du chiffrement et des mises à jour ; pas de clé privée universelle. |
| S3 | Confiance publique | Organisation atteste rattachement clé publique/A ; chaîne distincte des mises à jour ; ancrage vérifié indépendamment du seul fichier reçu. |
| S4 | Remplacement/compromission | Nouvelle A = nouvelle identité de signature ; pas de restauration ancienne clé privée depuis B ; anciens éléments publics conservés, lien de succession tracé, pas de confiance rétroactive garantie. |
| R1 | Création du secret | Secret aléatoire distinct par remise ; aucun code utilisateur, DocuSign ou clé dossier réutilisé. |
| R2 | Conservation | Secret uniquement en mémoire pour génération/vérification/remise ; pas de stockage durable dossier/B/logs/opérateur ; buffers libérés selon limites OS. |
| R3 | Remise | Consultation temporaire par utilisateur habilité ; canal distinct ; déclaration sans valeur du secret ; conservation destinataire sous sa responsabilité. |
| R4 | Perte/interruption | Aucune récupération du secret ; si source accessible et droits valides : nouvel export, nouveau secret et nouvelle confirmation. |
| R5 | Ancienne copie | Nouvelle remise n’invalide pas ancienne copie ; état connu conservé ; sans source accessible aucune régénération garantie. |

##### Modifications à intégrer dans E6

###### Section 5 — Modèles

```text
SigningIdentity:
  operational_key_A_id, signing_key_id, public_key_fingerprint
  organization_attestation_ref, signing_trust_anchor_ref
  predecessor_identity_ref_optional
  status, validity_metadata

ExportSignatureContext:
  signing_identity_ref, artifact_manifest_ref
  business_validation_record_ref, auditor_identity_ref
  signature_scheme_version

EphemeralDeliverySecret:
  export_id, recipient_id, attempt_id
  memory_only_handle, lifecycle_state
  // Aucune valeur sérialisable dans plan, receipt, logs ou backup.
```

Ces schémas sont la traduction technique des décisions, pas un format cryptographique choisi implicitement.

###### Section 7 — Signature et protection

Appliquer S1–S4 : protection locale obligatoire, clé dédiée par A, séparation des clés éditeur/chiffrement/signature, composant indépendant habilité. Si protection conforme indisponible, bloquer la signature finale. Ne pas qualifier une clé de « non exportable matériellement » avant sélection du matériel et preuve correspondante.

L’attestation publique de l’organisation n’accorde aucune autorité pour déchiffrer les dossiers. Une clé d’attestation publique ne devient pas un secret d’export embarqué. Lors remplacement A, conserver les éléments publics nécessaires à l’analyse historique ; ne pas réimporter la clé privée de signature de l’ancienne A.

###### Section 10 — Cycle de vie du secret

```text
FUNCTION CreateExportSecretForApprovedRemittance(plan):
  REQUIRE plan.protection_method == DEDICATED_RANDOM_SECRET
  REQUIRE CurrentAuthorityAndQualifiedSecretMethod(plan)
  secret = GenerateDedicatedSecretInTransientMemory()
  RETURN MemoryOnlyHandleBoundToAttempt(secret, plan.export_id, plan.attempt_id)
END FUNCTION

FUNCTION FinishOrAbandonSecretSession(secret_handle, outcome):
  CALL RecordNonSecretOutcomeOnly(outcome)
  CALL ReleaseAndClearTransientBuffersAsSupported(secret_handle)
  CALL ProhibitSerializationOfSecretToLogsPlanReceiptOrBackup()
END FUNCTION
```

Une perte du secret impose une nouvelle opération depuis la source accessible, pas une restauration du secret. Une déclaration de remise n’est pas une preuve de réception/ouverture. Ne pas ajouter une expiration temporelle arbitraire du secret exporté : libérer la mémoire du produit ne rend pas le fichier indéchiffrable pour le destinataire qui a conservé son secret.

###### Section 15 — Registre technique révisé

- ET-03 : gouvernance décidée par S1–S4 ; restent provisionnement, protection locale, attestation publique, rotation et formats à spécifier/tester.
- ET-06 : gouvernance décidée par R1–R5 ; restent générateur, entropie/encodage, entrée protégée, transferts interprocessus, libération mémoire, erreurs et essais.
- ET-05 : règles V1–V3 proposées mais non validées ; ne pas les inscrire comme acquises. L’exigence déjà validée d’une clé publique vérifiée reste applicable ; son protocole détaillé reste à fermer.

##### Qualification complémentaire

| Test | Attendu |
|---|---|
| Deux clés A provisionnées | Identités privées de signature distinctes |
| Confusion clé éditeur / dossier / export | Refus et séparation démontrée |
| Remplacement A depuis récupération B | Nouvelle identité de signature ; ancienne clé privée non restaurée |
| Vérification d’un ancien export | Éléments publics conservés, provenance et état de confiance explicités |
| Secret exposé par log/receipt/snapshot/B | Échec bloquant, aucune publication conforme déclarée |
| Abandon, fermeture, erreur, crash | Pas de persistance volontaire du secret ; limites crash dump/pagination documentées |
| Perte secret après remise | Aucune récupération ; nouveau plan si source et droits disponibles |
| Ancien fichier après nouvelle remise | Aucune promesse d’invalidation de l’ancien |

Statut des essais : non exécutés. S1–S4/R1–R5 ne valent pas validation de V1–V3 ni qualification des mécanismes.


### I3 — bloc-4-specifications-t1-lecture-remise.md

#### Bloc 4 — Spécifications T1 : compatibilité de lecture et de remise

Version de travail 1.0 — 27 octobre 2026.

##### 1. Objectif

Définir les capacités nécessaires pour ouvrir et vérifier les livrables avant de choisir formats, bibliothèques et enveloppes T2. Les exigences déjà acquises sont contraignantes ; les variantes d’architecture de lecture proposées ici restent des choix à confirmer et à qualifier.

##### 2. Exigences héritées, non rouvertes

- Préparation/usage audit hors Internet ; aucune installation persistante de composant d’audit.
- Remise externe toujours chiffrée ; aucun repli en clair.
- Méthode clé publique vérifiée ou secret dédié, qualifiée avant disponibilité.
- Si destinataire non équipé : méthode existante qualifiée, remise assistée ou remise différée.
- Signature JSON/bundle et empreinte PDF vérifiables avec informations publiques ; pas de signature juridiquement qualifiée revendiquée.
- Aucun secret source/B/éditeur ou secret de remise durablement exporté en clair.

##### 3. Scénarios de lecture

| ID | Scénario | Capacité à vérifier |
|---|---|---|
| L1 | Client présent avec clé A et application autorisée | Lire le dossier protégé sans créer automatiquement de copie claire sur poste |
| L2 | Destinataire externe, mode secret | Ouvrir enveloppe protégée, restituer PDF/JSON autorisés, vérifier signature et référence source |
| L3 | Destinataire externe, mode clé publique | Utiliser sa clé privée sous son contrôle ; l’émetteur ne l’exige pas pour générer l’export |
| L4 | Destinataire avec outils compatibles déjà présents | Compatibilité exacte des versions testée, pas seulement extension de fichier reconnue |
| L5 | Aucun outil compatible et exécution portable interdite | Remise assistée ou différée ; aucune installation ni baisse de protection imposée |
| L6 | Vérification ultérieure hors ligne | Éléments publics et instructions conservés ; limites de fraîcheur des informations de confiance explicites |

Aucun support mobile, navigateur, version d’OS, architecture ou lecteur universel n’est promis par ce document.

##### 4. Fonctions distinctes du lecteur

```text
ReaderCapabilities:
  read_supported_envelope_versions
  decrypt_with_supported_method_without_logging_secrets
  validate_container_structure_and_safe_paths
  display_public_verification_information
  verify_signature_integrity_and_expected_trust_anchor
  display_pdf_report_or_open_with_explicit_user_choice
  export_authorized_plaintext_only_by_explicit_choice
  report_unknown_or_invalid_states_without_false_success
```

Déchiffrement, affichage PDF et vérification d’identité sont trois capacités différentes. Un outil qui ouvre une archive n’est pas déclaré vérificateur des signatures du produit. Une signature valide sous une clé jointe ne prouve pas à elle seule son rattachement à l’organisation attendue.

##### 5. Architecture de lecture proposée

Approche candidate :

1. Préférer un outil déjà présent, si sa compatibilité est testée avec le profil exact produit.
2. Prévoir, si le périmètre produit l’autorise, un lecteur-vérificateur portable signé, distinct des fonctions d’audit et de modification.
3. Livrer ses binaires par OS/architecture uniquement lorsqu’ils sont qualifiés ; aucun compte auditeur ni capacité de remédiation nécessaire pour vérifier un export remis.
4. Permettre remise assistée/différée si le poste interdit ce lecteur ; pas de contournement de politiques d’exécution.

Cette architecture portable est une proposition de T1, pas une décision déjà validée. Elle peut ajouter un composant à développer/maintenir, à arbitrer avant T2. Le chiffrement de l’archive ne prouve pas que son lecteur portable est approuvé ou authentique : son ancrage de confiance doit être distinct du fichier non fiable reçu.

##### 6. Séparation des opérations et écritures

Pendant l’audit : aucune extraction claire automatique sur disque hôte.

Chez le destinataire : proposer une consultation contrôlée ; toute extraction ou ouverture dans une application externe doit annoncer la destination et les traces/caches possibles. Ne pas promettre zéro trace après remise. Une copie explicitement extraite relève de la responsabilité du destinataire et ne peut être purgée à distance par l’émetteur.

Le lecteur doit limiter le contenu traité, les tailles, la mémoire, les chemins de sortie et les types d’artefacts. Ne pas exécuter scripts/macros ou fichiers du paquet. Refuser traversée de répertoire, noms ambigus et archive expansive au-delà des limites qualifiées. Les valeurs chiffrées de limites seront fixées avant la recette.

##### 7. Matrice technique à renseigner avant annonce de compatibilité

| Champ | Information obligatoire |
|---|---|
| Platforme | OS/édition/build, architecture, politiques d’exécution |
| Lecteur | Nom, version, provenance et empreinte du binaire |
| Mode | Lecture existante / portable / assistée |
| Conteneur | Format/version exacte ; limites et noms pris en charge |
| Déchiffrement | Secret ou clé publique ; méthode d’entrée sous contrôle utilisateur |
| Signature | Schéma/version, canonicalisation, ancrage et états de confiance |
| Affichage | Lecture PDF/JSON ; traitement des pièces et métadonnées |
| Écritures | Temporaires, caches, exports explicites et nettoyage applicatif |
| Qualification | Cas exécutés, résultats et rapport associé |

##### 8. Cas d’acceptation T1

- Lecture offline et absence d’appel externe requis.
- Bon secret / mauvais secret / secret absent, sans fuite dans les logs ou paramètres exposés.
- Clé privée destinataire absente/incompatible : erreur explicite, aucune demande de remise de cette clé à l’opérateur.
- Enveloppe tronquée/altérée/version inconnue : refus de déclarer le contenu vérifié.
- Signature invalide, ancrage inconnu, identité inattendue : états distincts.
- Fichier valide mais lecteur interdit sur poste : assistance/différé, pas d’installation/contournement.
- PDF et JSON du même profil : pas de données interdites cachées dans l’un des formats.
- Tentative de chemin hors destination, contenu actif ou taille démesurée : blocage sans effet dangereux.
- Extraction claire : choix explicite et avertissement ; aucune garantie de suppression des copies client.
- Ancien export après remplacement A : vérification à partir des éléments publics et limites de confiance connues.

##### 9. Décisions T1 à confirmer

- Lecteur-vérificateur portable signé comme solution de référence en complément des outils déjà présents, ou usage exclusif d’outils existants/remise assistée ?
- Maintien du périmètre Windows/macOS/Linux pour la lecture V1, avec compatibilité publiée seulement par combinaison testée ?
- Possibilité pour le destinataire d’extraire explicitement le PDF/JSON en clair sur son propre environnement, après déchiffrement et avertissement, sans remise en clair par l’émetteur ?

Les règles V1–V3 de confiance restent non confirmées ; elles doivent être closes avant de spécifier leur protocole définitif dans T3. T2 ne doit pas choisir une enveloppe sans scénario de lecture réalisable.


### I4 — bloc-4-specifications-t4-manifestes-schemas.md

#### Bloc 4 — T4 : manifestes, attestations et schémas d’export

Version de travail 1.0 — 27 octobre 2026
Statut : spécification technique proposée, à valider. T2 et T3 sont acquis ; T4 ne constitue pas encore une implémentation qualifiée.

##### 1. Livrables et portée

- Spécification présente.
- Bundle JSON Schema Draft 2020-12 : aak-exports-t4-schema-bundle-v1.json.
- Exemples structurels fictifs et résultats de contrôles locaux.

Huit objets racine sont définis : Report, Manifest, Signature, Attestation, Trust, Succession, Descriptor et Receipt. Les 33 définitions incluent leurs objets imbriqués. Les schémas ne renvoient qu’à leurs définitions locales ; l’URI du dialecte ne déclenche aucun téléchargement au cours de l’audit.

Toutes les propriétés sont explicitement typées et les objets sont fermés par additionalProperties=false. Les schémas fixent la forme, pas la vérité d’un constat, le respect de la confidentialité ni la validité d’une signature.

Le schéma du rapport est la projection exportée, pas une redéfinition de tout le modèle interne Facts/Rules. Les versions exactes et champs du modèle source restent soumis à leurs contrats ; les tables de priorité ne sont pas inventées ici.

##### 2. Règles de syntaxe et canonicalisation

- JSON UTF-8 sans BOM ; pas de membres dupliqués, y compris écrits avec échappements équivalents. Détection obligatoire au parsing avant conversion vers une map qui pourrait les perdre.
- Sérialisation JCS RFC 8785 des objets signés ; bibliothèque réellement conforme, pas seulement tri alphabétique et suppression des espaces.
- Pas de NaN, infini ou chaînes Unicode invalides ; aucune normalisation Unicode silencieuse.
- Entiers de taille/nombre limités à 2^53−1 ; compteurs de séquence de confiance stockés comme chaînes décimales sans zéro initial, comparés numériquement et non lexicalement.
- UTC sous forme YYYY-MM-DDThh:mm:ss.sssZ ; format et réalité calendaire vérifiés. Le champ de confiance temporelle accompagne les observations. Un timestamp n’est pas une preuve externe de temps.
- Base64url sans bourrage : clés 32 octets, signatures 64 octets. Les longueurs/regex du schéma ne suffisent pas : décoder strictement, vérifier la taille et réencoder à l’identique pour refuser les encodages non canoniques.
- Empreintes SHA-256 : 64 caractères hexadécimaux minuscules. L’empreinte d’une clé Ed25519 est ici proposée comme SHA-256 de ses 32 octets publics bruts, pas du JSON ni du texte base64.
- Identifiants opaques bornés, pas de nom client/chemin système utilisé en identifiant externe.

FormatChecker ou contrôles équivalents activés : ne pas supposer que le mot-clé format est toujours une assertion bloquante dans tous les validateurs.

##### 3. Chemins et références

Profil de chemin : ASCII minuscule, chiffres, point, tiret, underscore et slash séparateur ; relatif, longueur maximale 100 octets, aucune normalisation implicite. Des contrôles applicatifs rejettent segments . ou .., chemins absolus, backslash, doublons, collisions de casse et noms réservés des plateformes visées. La regex seule n’interdit pas tous ces cas.

Les références source audit/rapport sont celles du livrable validé. Les assets du partageable utilisent des alias propres au profil si nécessaire. La table de correspondance alias→actif ne figure pas dans le partageable. Les liens entre constats, tentatives et vérifications utilisent ces mêmes références projetées ; ne pas laisser fuiter l’identifiant technique d’origine dans une autre collection.

##### 4. Schéma Report — report.json

Identité de schéma : aak-report-v1 / 1.0.0. Profil INTERNE_DETAILLE, PARTAGEABLE ou DOSSIER_COMPLET. Un bundle complet peut inclure une projection complète des données autorisées, sans droit à collecter davantage.

Champs racine obligatoires :

- schema_id, schema_version, content_id ;
- source : audit_ref, report_id, report_version, validated_report_sha256, validation_record_ref, cutoff_sequence ;
- profile, profile_policy_id, profile_policy_version, derivative_revision ;
- organization_display, generated_at, time_confidence, method_summary ;
- scope, coverage, assets, findings ;
- remediation_attempts, verifications, remaining_actions ;
- evidence_index, redaction_summary, producer_versions.

Le hash source est celui de la référence validée interne ; il n’est pas obligatoirement le hash du report.json dérivé. Le report.json n’inclut ni hash PDF, ni hash enveloppe, ni son propre hash.

###### Conditions applicatives obligatoires

- Unicité des identifiants par collection et résolution de toutes les références internes pertinentes.
- assessed_units ≤ total_units ; si total_units=0, aucune conformité/taux de couverture déduit par division. La définition du dénominateur est fournie par basis_id et description et doit correspondre à la politique approuvée ; T4 ne fixe pas la formule de couverture du projet.
- Chaque priorité renvoie à une version de politique ; le rapport n’invente pas le registre de priorisation encore à spécifier.
- Profil PARTAGEABLE : technical_details vide ; labels/alias sans identifiants techniques ni noms de comptes ; preuves brutes absentes ; résumé et limites conservés. Le filtrage de texte libre reste une validation de contenu, non une propriété garantie par JSON Schema.
- Un evidence_ref IN_PACKAGE exige package_path et sha256 et un fichier réellement listé ; REFERENCE_ONLY/WITHHELD_BY_PROFILE ne fournit pas de chemin d’extraction ni de hash divulguant une pièce exclue par défaut. La projection conserve les limites utiles sans exposer la référence source privée.
- Mode AM/HV1 ne prouve jamais une écriture par le produit ; CORRECTED exige la condition exacte vérifiée. Vérifications déclaratives et état inconnu restent distincts.
- La décision, le résultat d’exécution et le statut P3 restent trois axes. Le mapping tient compte de la dernière situation pertinente ; un ancien succès ne masque pas une observation ultérieure incertaine.
- La partie identité des acteurs suit la politique de profil ; source.validation_record_ref n’expose jamais un code ou secret d’authentification.

Le PDF est rendu à partir de cette projection. Les représentations PDF/JSON ont le même périmètre de divulgation, même si leur présentation diffère.

##### 5. Schéma Manifest — content-manifest.json

Identité : aak-content-manifest-v1 / 1.0.0.

Champs obligatoires : content_package_id, source, profile, derivative_revision, report_json_sha256, signing_key_fingerprint, entries, producer_versions, time_confidence et identité de schéma.

Chaque entrée : relative_path, media_type, size_bytes, sha256 et category. Catégories fermées : REPORT_PDF, REPORT_JSON, REPORT_SIGNATURE, PUBLIC_ATTESTATION, PUBLIC_ATTESTATION_SIGNATURE, EVIDENCE, FACTS, AUDIT_LOG, ANNEX.

###### Inventaire exact

- report.json, report.pdf et report.json.sig.json sont présents avec catégories exactes.
- Attestation de signature A et sa signature publiques incluses conformément à T3 ; leurs chemins réservés sont verification/signing-attestation.json et verification/signing-attestation.sig.json.
- Le manifeste et content-manifest.sig.json ne figurent pas dans entries ; leurs noms sont réservés et ils sont contrôlés séparément.
- Aucun autre fichier hors inventaire n’est admis dans le TAR. Des entrées supplémentaires destinées à enrichir la confiance ne deviennent pas autorisées implicitement : nouvelle version de schéma/profil requise ou distribution publique séparée.
- Unicité des chemins, absence de collisions, tailles et hashes recalculés sur chaque fichier exact.
- Le hash report_json_sha256 correspond à l’entrée report.json et aux octets JCS, et au hash imprimé dans le PDF.
- Source, profil et révision correspondent aux champs Report. Le signer attendu est celui de A attesté ; un certificat public simplement fourni dans le paquet ne constitue pas l’ancrage de confiance.
- Payload complet = uniquement données effectivement collectées/conservées autorisées. Ni secret de récupération ni clé privée ni fichier binaire ajouté implicitement.

Le TAR restreint de T2 n’autorise pas les extensions, liens ou types spéciaux par commodité. Les plafonds globaux restent au lot T6 ; leur absence bloque la disponibilité de l’adaptateur.

##### 6. Schéma Signature — fichiers *.sig.json

Objet fermé : statement et signature_base64url.

Le statement reprend le profil T2 : schema=aak-signature-statement-v1, context, object_name, object_hash_algorithm=SHA-256, object_sha256_lowerhex, object_size_bytes, signing_key_fingerprint, signature_profile=aak-ed25519-sha256-v1.

Message signé exact :

```text
UTF8("AAK-SIGNATURE-STATEMENT-V1\n") || JCS(statement)
```

La signature est Ed25519 pur ; aucune préhash Ed25519ph implicite. Le statement signe une empreinte explicitement nommée : cette construction n’est pas Ed25519ph.

| Contexte | Objet attendu | Autorité de signature |
|---|---|---|
| REPORT_JSON | report.json | Clé export A attestée |
| CONTENT_MANIFEST | content-manifest.json | Même identité A attendue |
| CIPHERTEXT_DESCRIPTOR | <export>.integrity.json | Même identité A attendue |
| SIGNING_ATTESTATION | verification/signing-attestation.json ou objet public identique | Émetteur d’attestations organisation reconnu |
| TRUST_PACKAGE | trust-package.json | Autorité de paquet de confiance reconnue indépendamment |
| SIGNING_SUCCESSION | signing-succession.json | Autorité organisation habilitée |

Les trois derniers contextes complètent T2 pour concrétiser T3. Le lecteur maintient une liste fermée et ne choisit jamais l’autorité en fonction du seul champ algorithmique fourni. Le contexte ne confère aucun pouvoir si la clé n’a pas l’usage attendu.

Le vérificateur contrôle : contexte attendu pour cet emplacement, nom exact, bytes JCS, hash/taille recalculés, clé identifiée, usage, attestation et confiance. Une signature mathématiquement valide sous une clé différente ne suffit pas.

##### 7. Schéma Attestation — identité A

Identité : aak-signing-attestation-v1 / 1.0.0.

Champs : attestation_id, issuer_key_id, issuer_key_fingerprint, operational_key_public_id, signing_key_id, export_signing_public_key, public_key_algorithm=Ed25519, public_key_fingerprint, allowed_usage=EXPORT_SIGNATURE, issued_at, not_before, not_after.

- Recalculer le fingerprint à partir des 32 octets publics.
- Vérifier signature avec autorité d’attestation préalablement reconnue, non une clé auto-déclarée par l’objet.
- issued_at/not_before/not_after doivent respecter la politique d’émission et un intervalle cohérent ; pas de validité perpétuelle implicite.
- Les durées exactes restent non arrêtées : le schéma exige les bornes mais ne leur attribue aucune durée par défaut.
- Pas de client_id, nom client, secret ni identifiant de dossier dans l’attestation publique.
- L’attestation organisation lie la clé publique à A ; elle n’est pas à elle seule une preuve matérielle de non-exportabilité. La preuve de provisionnement et la qualification du matériel sont conservées séparément.
- Les identifiants publics peuvent permettre une corrélation entre exports d’une même A ; le profil n’est pas un système d’anonymat.

##### 8. Schéma Trust — paquet de confiance

Identité : aak-trust-package-v1 / 1.0.0.

Champs : trust_domain_id, package_id, sequence, issued_at, not_before, not_after_for_new_signatures, attestation_issuers, operational_identity_statuses, trust_policy_id, trust_policy_version.

Chaque clé d’émetteur indique usage, clé/fingerprint, statut ACTIVE/SUSPENDED/REVOKED et bornes. Les usages admis sont ATTESTATION_ISSUER et TRUST_PACKAGE_ISSUER.

Chaque identité opérationnelle indique public_id, fingerprint, statut, date d’effet, motif et connaissance éventuelle de la date de compromission. Si compromise_time_known=true, compromise_at est exigé ; s’il est false, ce champ est absent. Les données permettent une décision historique prudente, pas une preuve de date de signature externe.

###### Anti-substitution et anti-retour

- Le paquet est signé sous contexte TRUST_PACKAGE par une autorité déjà approuvée, et non acceptée sur sa propre déclaration interne.
- Le trust_domain_id doit être celui attendu ; ne pas comparer des séquences de domaines différents.
- Comparer sequence en entier, refuser séquence inférieure au maximum connu ; même séquence avec contenu différent = conflit/incident, pas mise à jour.
- Empêcher doublons/contradictions d’identité dans un paquet. Un statut absent n’est pas automatiquement ACTIVE : l’identité et son attestation doivent être connues et satisfaire la politique complète.
- Rotation d’autorité de paquet : transition explicitement autorisée par ancrage existant ou procédure de réancrage indépendante ; aucune adoption automatique d’une nouvelle racine incluse.
- Résistance au rollback complet d’un support à qualifier ; ne pas prétendre qu’un compteur stocké sur le même support suffit.
- Nouvelle signature : intervalle de confiance et attestation utilisables, identité non suspendue/révoquée, heure suffisamment établie.
- Vérification ancienne : signature/identité/fraîcheur/temps affichés séparément ; pas de promesse de connaissance en temps réel des révocations.

La fraîcheur maximale et la durée de l’attestation restent deux paramètres explicites à arrêter. Les dates dans les exemples sont fictives et ne tranchent pas ces arbitrages.

##### 9. Schéma Succession

Identité : aak-signing-succession-v1 / 1.0.0.

record_id, predecessor_public_id/fingerprint, successor_public_id/fingerprint, effective_at, reason, issuer_key_id.

- Nouvelle paire publique différente de l’ancienne ; identités et attestation de remplacement cohérentes.
- Signature organisation sous contexte SIGNING_SUCCESSION.
- Ce lien ne délègue pas l’usage de l’ancienne clé et ne transforme pas une clé révoquée en clé valide.
- Ne pas resignifier un export ancien : conserver sa signature d’origine et expliquer son état de confiance.
- Record public sans identité client ; relation administrative détaillée conservée dans l’espace protégé.

##### 10. Schéma Descriptor — enveloppe extérieure

Identité : aak-ciphertext-descriptor-v1 / 1.0.0.

opaque_export_id, ciphertext_name, size_bytes, ciphertext_sha256, encryption_profile (PK-X25519-V1 ou SECRET-SCRYPT-V1), signing_key_fingerprint.

Contrôles :

- Nom exact <opaque_export_id>.tar.age, sans répertoire ; sa relation à l’ID est vérifiée applicativement.
- Hash/taille des octets chiffrés réellement écrits, pas des octets du TAR clair.
- Signature sous contexte CIPHERTEXT_DESCRIPTOR ; même clé attendue que manifeste/rapport après déchiffrement.
- Aucun audit_ref/source/client/destinataire/adresse technique/secret/chemin hôte dans le descripteur extérieur.
- Aucune négociation d’algorithme hors liste ; format inconnu = non pris en charge, pas fallback clair.
- Trois fichiers extérieurs obligatoires : fichier chiffré, .integrity.json et .integrity.sig.json ; résultat global seulement si tous publiés/vérifiés.

##### 11. Schéma Receipt — reçu interne protégé

Identité : aak-export-receipt-v1 / 1.0.0.

receipt_id, export_id, attempt_id, actor_ref, source, profile, recipient_authorization_ref, destination_descriptor, protection_method, artifacts, publication_result, recorded_at, time_confidence, reception_status, opening_status ; previous_attempt_ref optionnel.

Chaque artefact : artifact_id, name, sha256, size_bytes et state NOT_WRITTEN/WRITTEN_UNVERIFIED/VERIFIED/PARTIAL/UNKNOWN.

- PUBLISHED_VERIFIED exige toutes les entrées obligatoires VERIFIED et la vérification des fichiers effectifs. Une liste vide ne satisfait jamais le contrôle métier.
- Réception et ouverture restent NOT_CONFIRMED tant qu’aucun événement distinct ne les atteste.
- Aucune valeur de secret ; les traces de remise du secret restent déclaratives sans sa valeur.
- Ce reçu détaillé ne part pas automatiquement dans le partageable. Si un reçu destiné au client est nécessaire, projection filtrée et identité de document distinctes à définir ; pas de copie brute.
- Le reçu postpublication ne modifie pas le manifeste déjà signé ; un nouvel export peut l’inclure selon autorisation dans une nouvelle identité.
- La signature propre d’un reçu n’est pas ajoutée implicitement aux usages T2 : son intégrité interne relève du journal protégé jusqu’à définition d’un profil signé dédié si nécessaire.

##### 12. Ordre des contrôles

```text
1. Appliquer limites d’octets, profondeur et collections du profil avant parsing.
2. Parser UTF-8 strict avec détection des clés dupliquées.
3. Choisir schéma local via couple schema_id/version (ou wrapper Signature attendu).
4. Valider structure fermée et formats explicitement activés.
5. Contrôler encodages canoniques et conformité JCS des objets signés.
6. Vérifier signatures/hashes avec l’autorité attendue par contexte.
7. Vérifier validité temporelle/confiance selon usage actuel ou historique.
8. Après déchiffrement et fin authentifiée, contrôler inventaire TAR et hashes.
9. Vérifier tous les liens, identités, profils et contraintes de contenu.
10. Afficher les résultats séparés : intégrité, identité, temps, fraîcheur, divulgation.
```

Ces étapes peuvent demander des lectures en flux et des contrôles successifs ; ne pas matérialiser sans limite une entrée malveillante avant validation. Les plafonds chiffrés restent à T6 et sont requis avant déploiement.

##### 13. Versionnage et erreurs

Version de ces schémas : 1.0.0 proposée. Le lecteur accepte seulement les versions explicitement supportées ; aucun champ inconnu ignoré, même sous prétexte de version mineure. Une évolution additive exige un nouveau schéma accepté et testé ; pas d’extension libre.

Aucune migration d’un fichier signé ne remplace l’original. Un dérivé migré possède nouvelle identité/version et références de provenance ; la signature initiale couvre uniquement les bytes initiaux.

Codes distincts : JSON_INVALID, DUPLICATE_MEMBER, SCHEMA_UNSUPPORTED, STRUCTURE_INVALID, ENCODING_INVALID, NON_CANONICAL, SIGNATURE_INVALID, TRUST_UNKNOWN, IDENTITY_MISMATCH, TIME_UNCERTAIN, TRUST_OUTDATED, HASH_MISMATCH, PACKAGE_INVENTORY_INVALID, REFERENCE_INVALID, PROFILE_DISCLOSURE_VIOLATION, PUBLICATION_UNVERIFIED.

Les messages ne contiennent pas de secret ni de données retirées du profil. Une signature invalide n’est pas transformée en simple avertissement d’identité inconnue.

##### 14. Contrôles réalisés et limites

Contrôles réellement exécutés pour cette livraison : validation du métaschéma Draft 2020-12 ; huit exemples synthétiques acceptés structurellement ; huit variantes à champ racine inconnu rejetées.

Non exécutés : JCS réel, signatures Ed25519, calcul de hashes sur paquet complet, chiffrement age, lecture PDF, règles de divulgation, cohérence des références, confiance et essais matériels.

Les exemples utilisent clés/signatures/hashes factices et collections parfois vides. Ils sont des fixtures de forme, volontairement non probatoires ; ils ne sont pas présentés comme exports métier valides ou messages cryptographiquement vérifiés. Leurs dates ne fixent pas une durée de validité approuvée.

###### Recette à implémenter

- Clés dupliquées avant map, champs inconnus profonds, faux schéma/version, date invalide et timezone incorrecte.
- Ordre JCS UTF-16, Unicode, nombres, base64url mal canonique, grand entier et séquence décimale.
- Hash report imprimé, hash inventaire, signature sous mauvais contexte, clé substituée, ordre de confiance incorrect.
- Profil partageable avec identité technique dans champ libre, nom de fichier ou référence annexe.
- Référence orpheline/doublon, échec compte de couverture et faux CORRECTED.
- Manifest auto-référent, pièce non listée, tar link/traversal/collision et faux descripteur.
- Paquet confiance même séquence/données différentes, domaine différent, statut contradictoire et rollback.
- Reçu réussite malgré artefact partiel/vide et confusion publication/réception.

##### 15. État de clôture

T4 propose les huit schémas, leurs objets imbriqués, les règles cross-document et les contrôles de lecture. Il ne peut pas être déclaré qualifié par les seuls contrôles structurels réalisés.

Restent explicitement : validation de T4 ; deux paramètres temporels T3 ; choix de lecture T1.1–T1.3 ; protection matérielle/protocole exact de provisionnement à qualifier ; limites T6 ; implémentations et tests T7. Les décisions antérieures E/S/R/T2/T3 ne sont pas rouvertes.

Références : JSON Schema Draft 2020-12 et documentation de contrôle des propriétés ; RFC 8785 pour JCS ; RFC 8032 pour Ed25519. Leur usage n’est pas une certification du produit.


### I5 — bloc-4-exports-e6-tests-acceptation.csv

```csv
Test,Exigence,Scenario,Attendu,Statut
EX-T01,E1.1,Donnée exclue du PDF mais présente JSON/métadonnée,Export bloqué,NON_EXECUTE
EX-T02,E1.2,Partageable masque une lacune déterminante,Export bloqué ; conclusion fidèle exigée,NON_EXECUTE
EX-T03,E1.3,Secret source/B ou code dans annexe,"Sélection refusée, aucune divulgation",NON_EXECUTE
EX-T04,E1.4/P2,Correction vérifiée pendant audit,Constat initial et chronologie conservés,NON_EXECUTE
EX-T05,E1.5,Nouvelle révision partageable,Nouvelle identité/empreinte ; source inchangée,NON_EXECUTE
EX-T06,E1.6/E4.2,Contenu changé après aperçu,Nouvel aperçu et confirmation,NON_EXECUTE
EX-T07,E2.3,Auditeur sans délégation de remise externe,Remise refusée,NON_EXECUTE
EX-T08,E2.4,Autre destinataire/destination après confirmation,Confirmation invalide,NON_EXECUTE
EX-T09,E2.6,Expiration/révocation avant lancement,Aucune nouvelle génération/publication,NON_EXECUTE
EX-T10,E2.7,Rapport brouillon demandé en externe,Refus par défaut V1,NON_EXECUTE
EX-T11,E3.1,Partageable externe demandé en clair,"Refus, chiffrement requis",NON_EXECUTE
EX-T12,E3.2/E4.3,Clé indisponible et disque hôte accessible,Pas de fallback de préparation en clair sur hôte,NON_EXECUTE
EX-T13,E3.3/E3.5,Clé publique non reliée au destinataire,Protection/remise bloquée,NON_EXECUTE
EX-T14,E3.4,Tentative réutilisation clé source/B,Refus,NON_EXECUTE
EX-T15,E3.6,Secret placé dans reçu/nom/message du fichier,Refus de ce chemin de remise,NON_EXECUTE
EX-T16,E3.7,Deux destinataires sans configuration dédiée,Deux remises distinctes par défaut,NON_EXECUTE
EX-T17,E3.8,Signature avec clé substituée,"Vérification de confiance échoue, pas de succès",NON_EXECUTE
EX-T18,E3.9,Destinataire non équipé,"Différer/assister, jamais fallback clair",NON_EXECUTE
EX-T19,E3.10/E5.10,Mauvais destinataire après effet,"Incident et historique conservés, pas de révocation promise",NON_EXECUTE
EX-T20,E4.1,Source vivante modifiée pendant génération,Snapshot confirmé inchangé ; incohérence bloquée,NON_EXECUTE
EX-T21,E4.4,Signature/enveloppe/manifest corrompu,Aucune publication finale déclarée prête,NON_EXECUTE
EX-T22,E4.5,Fichier destination préexistant,Aucun écrasement silencieux,NON_EXECUTE
EX-T23,E4.5/E4.7,Retrait support pendant copie,État partiel/inconnu ; pas de reçu de réussite,NON_EXECUTE
EX-T24,E4.6,Copie tronquée ou octets différents,Vérification échouée,NON_EXECUTE
EX-T25,E4.6,"Fichier publié, aucune réception confirmée",Publié distinct de reçu/ouvert,NON_EXECUTE
EX-T26,E4.7,Quota insuffisant,Blocage sans purge silencieuse ni copie hôte,NON_EXECUTE
EX-T27,E4.8,Nouvelle tentative après échec,Nouvelle identité et confirmation ; source autorisée vérifiée,NON_EXECUTE
EX-T28,E4.8,Panne après écriture avant reçu,Réconciliation lecture ; pas de réécriture automatique,NON_EXECUTE
EX-T29,E4.9,Nettoyage impossible support retiré,"Nettoyage pending et alerte, pas de garantie zéro trace",NON_EXECUTE
EX-T30,E4.10,Reçu d’export inspecté,"Références et hashes exacts, aucun secret",NON_EXECUTE
EX-T31,E4.11,PDF porte hash de son propre bundle contenant PDF,Cycle détecté ; génération interdite,NON_EXECUTE
EX-T32,E4 protection,Clé privée destinataire indisponible,Ne pas la demander ; aucune affirmation de déchiffrement testé,NON_EXECUTE
EX-T33,E5.1–3,Deux profils d’un rapport,"Identités propres, même référence source, contenu conforme",NON_EXECUTE
EX-T34,E5.4/P3,AM déclarée sans preuve,"Non vérifiée, pas corrigée",NON_EXECUTE
EX-T35,E5.5–6,Export réussi puis B échoue,Rapport validé ; exports conservés ; B pending ; pas clôture complète,NON_EXECUTE
EX-T36,E5.7–8,Événement suivi après rapport validé,Source immuable ; document ultérieur distinct si nécessaire,NON_EXECUTE
EX-T37,E5.9,Purge gérée après copie remise,Certificat ne prétend pas effacer copie hors contrôle,NON_EXECUTE
EX-T38,E4 limites,"Plusieurs fichiers, un seul échoue",Statuts individuels et pas de réussite globale,NON_EXECUTE
EX-T39,A3/E2.6,Verrouillage pendant publication,"Arrêt sûr selon writer, vérification copies, aucune nouvelle remise",NON_EXECUTE
EX-T40,E1/E4.10,Reçu détaillé joint au partageable,Pas de réintroduction des données exclues,NON_EXECUTE
EX-T41,E4.2,Chiffrement aléatoire change octets finaux,Contenu/plan liés ; pas fausse exigence identité aperçu/enveloppe,NON_EXECUTE
EX-T42,E3 secret,Politique de cycle de secret non résolue,"Mode indisponible, aucun mécanisme improvisé",NON_EXECUTE

```

## Annexe J — Historique, comparaison et contrôles de la révision 2.0

### J1 — Base effectivement utilisée

Révision du 29 octobre 2026, demandée par l’utilisateur après revue des pertes de précision. Base : fichier AAK_Export.md retransmis, 186548 octets. SHA-256 de la base V1 : `abe5a9b94398a178ad60e7fc23a4050d42be555d4539e0010201eb43697d4710`.

Le fichier V1 reste la provenance de cette révision ; la V2 le remplace pour la référence courante, sans changer la date des décisions de spécification (27 octobre 2026). Les archives historiques ne sont pas mises à jour en place.

### J2 — Table de modifications

| ID | Correction | Emplacement | Portée |
|---|---|---|---|
| CV2-01 | Version, origine et périmètre de la révision explicités | Préliminaires | Intégrée ; implémentation/qualification non déclarées |
| CV2-02 | Raccordements section 30 et fonction historique restaurés | 1.1–1.2 | Intégrée ; implémentation/qualification non déclarées |
| CV2-03 | Précisions d’alias, hash source et avant/après renforcées | 2.3 | Intégrée ; implémentation/qualification non déclarées |
| CV2-04 | Modèles ExportArtifact et EphemeralDeliverySecret et correspondances restaurés | 5 | Intégrée ; implémentation/qualification non déclarées |
| CV2-05 | Concordance des signatures et limites de vérification émetteur restaurées | 6.1–6.2 | Intégrée ; implémentation/qualification non déclarées |
| CV2-06 | Distinction fin de session et déchiffrabilité d’une copie explicitée | 8.1 | Intégrée ; implémentation/qualification non déclarées |
| CV2-07 | Reçu client, conservation résiduelle et append-only réintégrés | 10.1–10.3 | Intégrée ; implémentation/qualification non déclarées |
| CV2-08 | Pipeline : initialisation, états, perte de droits, nettoyage et réservations | 11 | Intégrée ; implémentation/qualification non déclarées |
| CV2-09 | Enregistrement explicite de fin artefacts et B restauré | 11 | Intégrée ; implémentation/qualification non déclarées |
| CV2-10 | Sémantique des helpers, erreurs de reçu et ressources bloquées précisée | 11.1 | Intégrée ; implémentation/qualification non déclarées |
| CV2-11 | Suivi ET-01 à ET-12 et traçabilité détaillée E/S/R | F1–F2 | Intégrée ; implémentation/qualification non déclarées |
| CV2-12 | Variantes de tests documentant les couvertures à compléter | G1 | Intégrée ; implémentation/qualification non déclarées |
| CV2-13 | Suivi séparé des corrections éditoriales et travaux techniques | H1 | Intégrée ; implémentation/qualification non déclarées |

### J3 — Conservation vérifiée par comparaison exacte

Les sections A, B, C, D et I ont été comparées comme texte UTF-8 avec celles du fichier Markdown reçu. Elles sont strictement identiques : paramètres, bundle complet, matrice des 76 cas parents, modèles de campagne et archives des cinq pièces initiales. La comparaison inclut les espaces et fins de lignes tels que lus par Python ; les fichiers de sortie sont écrits UTF-8. Les empreintes ci-dessous portent sur les sections Markdown de la V2, pas sur un fichier original externe ni sur un JSON canonicalisé JCS.

| Annexe conservée | Comparaison V1/V2 | SHA-256 de la section UTF-8 |
|---|---|---|
| A | Identique | 7e093c3a20150dcdfa81b35129f5fdfb34b77275094abe74580c9f05a4b4f6b9 |
| B | Identique | 81343b9e8073ddb1543f9a13e5025bab4a37d165ed15efa347b5e66543e9699c |
| C | Identique | d7144274bb4d33865d43b39cb3aa074ab5aab4a294d48d5193b5d431fafe9763 |
| D | Identique | 6e471a3d6b84fd7b844ca71a9ecbffb738254e790e9dd4effd3b5b835d90cc8c |
| I | Identique | a2571d1c8f1ddfe32ecaf1cfeeddaf6a71a7d214b992320e160120d47f99084b |

### J4 — Vérifications effectivement exécutées pour la V2

- Validation du bundle contre son métaschéma Draft 2020-12 via jsonschema.Draft202012Validator.check_schema.
- Validation individuelle des huit fixtures synthétiques avec FormatChecker activé.
- Rejet de huit copies comportant un champ racine inattendu.
- Contrôle de 8 objets racine, 33 définitions, 20 paramètres runtime.
- Contrôle de la séquence exacte EXP-Q-001 à EXP-Q-076 et des 76 statuts NOT_RUN dans l’annexe C.
- Comparaison textuelle exacte des annexes A/B/C/D/I contre la V1 reçue.

| Fixture | Structure | Variante à champ inconnu |
|---|---|---|
| Report | Accepté | Rejetée |
| Manifest | Accepté | Rejetée |
| Signature | Accepté | Rejetée |
| Attestation | Accepté | Rejetée |
| Trust | Accepté | Rejetée |
| Succession | Accepté | Rejetée |
| Descriptor | Accepté | Rejetée |
| Receipt | Accepté | Rejetée |

### J5 — Ce que ces contrôles ne démontrent pas

Aucun test T7, exécution d’application, essai cryptographique Ed25519/age/JCS, rendu PDF, contrôle matériel, performance mémoire/KDF, publication réelle, panne ou requalification n’a été réalisé. La validation d’une fixture de forme ne prouve pas un export métier correct. Les correspondances et variantes de G nécessitent revue puis campagne.

Le contenu du Word est généré depuis ce même Markdown ; sa structure de fichier est vérifiée, mais aucune inspection visuelle dans Microsoft Word ou LibreOffice n’est déclarée. Les archives reproduites conservent leur ancienne numérotation et leurs anciens statuts, sous leur en-tête non normatif.
