# Alliance Audit Key — Note de cadrage et d'orchestration du démonstrateur

> **Note production (28 novembre 2026)** : G-08 est retiré et remplacé par
> `docs/ACCEPTANCE-PRODUCTION.md`. Les mentions G-08 de cette note sont **historiques** ;
> le plan de référence pour la production est `docs/PRODUCTION-PLAN.md`.

Version 1.6 — 19 novembre 2026
Statut: Cadrage consolidé V1 limitée + V1 complète en laboratoire. Ne constitue ni une réception technique ni une qualification de production.
Remplace: Note v1.5 du 17 novembre 2026, archivée dans `docs/aak/archive/AAK_Note_Cadrage_Orchestration_Demonstrateur_v1.5.md`. v1.6 applique OD-18 (macOS 27.2.1, 26B131) et les arbitrages du 19 novembre 2026.

## 1. Objet et périmètre

Construire un démonstrateur intégré couvrant les étapes 3 à 8 : activation → présentation → déclarations et accès → audit réseau → audit local des postes → rapport, livrables, sauvegarde B et clôture.

Deux niveaux sont distingués :

- **V1 limitée** : H01–H09 macOS réels, réseau/H10–H26/EC/export local simulés ou partiels ; Backup B `SIMULATED` ; secret d'export 60 s ; c'est le jalon de démonstration actuel.
- **V1 complète** : parcours V3, 50 contrôles R-01–R-24/H-01–H-26, G-01 versionné, rapport/export T1–T7, 6 EC visées sous Windows 11 26H2 (REM-03/REM-05 après fermeture de leurs backends), Backup B réelle limitée aux données `TEST`, point B `DEFERRED`, interface bilingue, Alfred déterministe + IA locale si le modèle final est qualifié.

Références de plateforme : macOS **27.2.1 (26B131)** Apple Silicon sur Mac15,6 et Windows 11 **26H2 x64 build 26300.9974** sur Dell Pro Tower QCT1250 (OD-15/OD-3). macOS 15/26 et Windows 25H2 restent au catalogue commercial, sans qualification.

Cette note ne gèle pas les pseudocodes et ne remplace pas le registre unique `docs/aak/AAK_Decisions_2026-11-05.md` v2.2 ni le plan `docs/aak/AAK_Plan_V1_Complete.md` v1.3.

## 2. Autorité documentaire

Ordre de priorité :

1. `docs/aak/AAK_Decisions_2026-11-05.md` v2.3.
2. `docs/aak/AAK_Plan_V1_Complete.md` v1.3.
3. `docs/aak/corpus/bloc-6-decisions-v1-v9-validees.md` (V1–V9).
4. `docs/aak/corpus/mise-a-jour-section-25-authentification-permissions.md` (A1–A7).
5. `docs/aak/corpus/reference-generale-v1-edition-travail.md` (spécification générale, non gelée, G01–G08).
6. `docs/aak/corpus/AAK_Modele_Donnees_Metier.md`, `AAK_Architecture_Fonctionnelle.md`.
7. `docs/aak/corpus/AAK_Catalogue_Commandes_v2.md`, `AAK_Catalogue_Remediations_v2.md`, `AAK_Export_v2.md`, `AAK_Moteur_de_Regles.md`, `AAK_Parcours_Utilisateur_v3.md`.
8. Les six pseudocodes et la présente note.

`V2 Audit/` et `OLD_DOCS/` sont exclus et ne servent pas de référence. Toute contradiction doit être signalée, sans arbitrage silencieux.

## 3. Décisions consolidées

### 3.1 Q1–Q11 (v2.1)

| Réf. | Décision |
|---|---|
| Q1 | **Révisée par OD-5** : Windows 11 **26H2 x64** ; la 23H2 est historique. |
| Q2 | V1 limitée : point B reporté, Backup B `SIMULATED`. V1 complète : Backup B réelle limitée aux données `TEST`, point B `DEFERRED`. |
| Q3 | V1 limitée : H01–H09 macOS réels, réseau/H10–H26 simulés. |
| Q4 | Doublures comptées en TEST, split réel/simulé obligatoire. |
| Q5 | G-01 rédigé par l'ingénierie ; seuls les nouveaux critères métier sont soumis au produit. |
| Q6 | Dernière exécution terminée = référence ; exécution interrompue ne remplace jamais. |
| Q7 | Suppression vérifiée des données/traces de l'expérimentation après examen/réception. |
| Q8 | Dossier non validé : 12 mois après dernière activité ; exception recette limitée aux dossiers produit non validés (OD-10). |
| Q9 | V1 limitée : 60 s. V1 complète : cycle Export v2 (60/600/4200 s, inactivité 600 s). |
| Q10 | Fournis : OUI, R-02, R-21, R-22, labo, build macOS 27.2.1 (26B131), build Windows 26H2 26300.9974. À fournir : compatibilité 26H2 du Dell Pro Tower QCT1250. Aucune table EOL/CVE. |
| Q11 | Corpus dans `docs/aak/corpus/` ; registre unique v2.3. |

### 3.2 OD-5 à OD-14 (V1 complète)

| Réf. | Décision |
|---|---|
| OD-5 | Windows 11 26H2 x64. |
| OD-6 | Parcours V3 conservé ; V4 écartée. |
| OD-7 | Toutes les EC REM-01–REM-06 visées ; REM-03/REM-05 après fermeture de leurs backends. |
| OD-8 | IA locale : cible branchée/qualifiée ; état dépôt au 9 nov. 2026 : Alfred statique, à livrer/qualifier. |
| OD-9 | Interface bilingue FR/EN. |
| OD-10 | Exception recette limitée aux dossiers produit non validés. |
| OD-11 | Lecteur-vérificateur T1.1 : cible de la V1 complète, à livrer en E4. |
| OD-12 | Backup B réelle limitée aux données `TEST`, point B différé. |
| OD-13 | Livrables en français ; interface bilingue. |
| OD-14 | Réserves H : H26 reçoit un schéma minimal de déclaration attribuée, sans verdict ; H11/H23/H20 macOS et H02/H03/H09 restent des réserves explicites. |

### 3.3 OD-1 tranchée et points ouverts restants (OD-2 à OD-4)

- **OD-1** : **décidée le 10 novembre 2026** — software d'abord, matériel spécifié : `SOFTWARE_KEYSTORE_ONLY`, matériel `SPECIFIED_NOT_DELIVERED`, attestation `NOT_CLAIMED`.
- **OD-2** : politique fixée le 17 novembre 2026 — snapshot signé, validité **60 jours**, allowlist, macOS `EOL_UNKNOWN`, no-match `UNKNOWN_INFORMATIVE`, clé dédiée ; tables réelles à fournir → `UNKNOWN` tant que le snapshot n’est pas chargé, jamais vert.
- **OD-16** : M01 inclut H04-A, contrôle read-only de disponibilité des mises à jour. L’hôte peut être connecté pour H04-A ; la clé reste hors ligne ; le cœur AAK reste network-denied ; H02/H23 restent optionnels sur snapshot local.
- **OD-3** : macOS 27.2.1 (26B131) figé (OD-18) ; Windows 26H2 26300.9974 figé ; compatibilité QCT1250 `NOT_VERIFIED`.
- **OD-4** : campagnes labo EC/réseau à qualifier.

## 4. Lots et workstreams

- **Lot A — Contrats communs** : réalisé ; à étendre au modèle métier complet et aux capacités.
- **Lot B — Parcours intégré 3 → 8** : réalisé en TEST ; V1 limitée à consolider.
- **Lot C — Services critiques** : C1–C6 réalisés ; corrections 1A soldées en P1.
- **Lot D — Collectes et règles** : D0 cadrage, D2 réseau, D3 H10–H26, D4 règles, D5 manifeste, D6 Windows.
- **Lot E — Finalisation** : E1 remédiations, E2 décisions/actions, E3 rapport, E4 export T1–T7, E5 secret, E6 Backup B, E7 clôture.
- **Lot F — Réception** : F1 rejeu, F2 incidents, F3 bilan.
- **Alfred** : AL-1 déterministe, AL-2 frontières, AL-3 IA locale supervisée, AL-4 qualification des artefacts.

## 5. Contrats à maintenir

- Un seul modèle d'état : `audit_id`, `operational_key_A_id`, `asset_id`, `scope_version`, `credential_epoch`, session.
- Ports : `KeyPort`, `StorePort`, `RecoveryPort`, `AuthPort`, `ClockPort`, `PolicyPort`, `RulesPort`, `ExecutorPort`, `SupervisorPort`, `CapabilityPort`, `ExportPort`.
- `CommitOutcome` : `CONFIRMED`, `ALREADY_CONFIRMED`, `NO_EFFECT`, `UNKNOWN`, `CONFLICT` ; `UNKNOWN` bloque et impose réconciliation.
- Modèle métier : Audit, Session, Acteur, Actif, Preuve, Constat, Priorité, Action, Rapport, Périmètre, Fait, Règle, Décision, Journal, Réserve, Couverture, Périphérique clé.
- Finalisation : rapport validé ≠ publication vérifiée ≠ remise ≠ sauvegarde B ≠ clôture.

## 6. Politique de simulation et provenance

- Chaque doublure respecte l'interface du port cible et porte `origin: SIMULATED`, `environment: TEST`, hypothèse nommée.
- En `PRODUCTION`, tout composant ou résultat `SIMULATED` est refusé.
- Une démonstration TEST est un jalon, pas une preuve de faisabilité réelle.
- La couverture TEST distingue réel et simulé ; les seuils de réception utilisent le réel.
- Alfred ne reçoit aucun secret et n'autorise aucune opération.

## 7. Scénario nominal

1. Activation : mission préparée, Envelope ID normalisé, activation unique, reprise pré-code limitée D01–D04.
2. Présentation : S01–S07, modes `PAS_A_PAS`/`COMPRENDRE`/`DETAILS`, handoff idempotent.
3. Déclarations : D01–D07, codes distincts, 3 échecs, 10 min, 72 h depuis D07, remise séparée.
4. Réseau : ScopeGuard, plans découverte/contrôles séparés, NET07 passif, R20 séparé, O09.
5. Postes : HST01, H01–H09 macOS, H10–H26, P1/P2/P3.
6. Rapport : couverture 70 %, réserves, split réel/simulé, validation dirigeant.
7. Finalisation : export T1–T7, signature TEST, chiffrement des remises externes, secret 60 s/600 s/4200 s, Backup B réelle TEST, clôture.

## 8. Incidents indispensables

- Retrait/perte de A : arrêt sûr, masquage, reprise depuis le dernier état confirmé.
- Commit interrompu/UNKNOWN : réconciliation avant toute mutation, aucun rejeu.
- Session verrouillée/délégation invalide : nouvelles opérations refusées.
- Refus d'élévation/collecteur absent : limites visibles, aucune conformité par défaut.
- Réseau refusé : aucun scan ; HOST_ONLY seulement si policy.
- Publication partielle/Backup B échoué : statut explicite, pas de clôture complète.

## 9. Réserves G-01 à G-08 et corrections 1A

| Réf. | Travail |
|---|---|
| G-01 | Registre détaillé 50 contrôles → règles/faits/preuves/priorités. |
| G-02 | Adaptateurs multi-OS, tests Windows 26H2/macOS 27.2. |
| G-03 | Persistance/récupération complète. |
| G-04 | Crypto interne/matériel, choix provisoires. |
| G-05 | Budget de finalisation. |
| G-06 | Rétention des dossiers non validés (Q8/OD-10). |
| G-07 | Matrice de traçabilité. |
| G-08 | Qualification. |

**Corrections 1A** : 1A-01 snapshot payload, 1A-02 Clé A trusted, 1A-03 Backup B simulée, 1A-04 secret d'export, 1A-05 UI recovery, 1A-06 `Partial`/priorités, 1A-07 activation avant gardes.

## 10. Réception

### 10.1 V1 limitée

- Étapes 3 à 8 sur une même mission.
- H01–H09 macOS réels, réseau/H10–H26 simulés et étiquetés.
- Rapport/export local vérifiés, split réel/simulé.
- Incidents sans faux succès ni rejeu.
- Backup B `SIMULATED` clairement identifié.
- G-01 à G-08 suivis.

### 10.2 V1 complète

- Parcours V3 sur macOS 27.2 et Windows 26H2, sans édition manuelle.
- Interface bilingue FR/EN ; livrables en français.
- 50 contrôles : G-01 ou N/A motivé ; constat = règle + version.
- Rapport : ruleset version/digest, seuil 70 % entier, réseau séparé.
- Export T1–T7 : manifeste, signature `TEST`, chiffrement des remises externes, publication relue, lecteur T1.1.
- Secret : cycle complet Export v2.
- Backup B réelle limitée aux données `TEST`, secrets exclus, point B `DEFERRED`.
- EC : REM-01–REM-06 qualifiées ou déclarées non qualifiées ; pré-état, approbation unique, relecture.
- F1/F2/F3 + manifeste de capacités + bilan.

La réception V1 limitée ou V1 complète ne vaut pas qualification de production.

## 11. Références

- `docs/aak/AAK_Decisions_2026-11-05.md` v2.3
- `docs/aak/AAK_Plan_V1_Complete.md` v1.3
- `docs/aak/corpus/README.md`
- `docs/aak/AAK_Questionnaire_Verification_Implementation_V1_Consolidee.md`
- `docs/aak/corpus/AAK_Catalogue_Commandes_v2.md`
- `docs/aak/corpus/AAK_Catalogue_Remediations_v2.md`
- `docs/aak/corpus/AAK_Export_v2.md`
- `docs/aak/corpus/AAK_Moteur_de_Regles.md`
- `docs/aak/corpus/AAK_Parcours_Utilisateur_v3.md`
- `docs/aak/AAK_Etape_3...` à `AAK_Etape_8...`
- `docs/CONTEXT.md`, `docs/DESIGN.md`, `docs/PLAN.md`
