# AAK — Questionnaire de vérification pour le démarrage de la V1 consolidée

> **Note de référence (16 novembre 2026).** La référence courante de qualification est **macOS 27.2.1 (26B131)** sur Mac15,6 et **Windows 11 26H2 Pro x64 build 26300.9974** sur Dell Pro Tower QCT1250 (OD-15/OD-3). Les mentions macOS 15.x et Windows 11 25H2 de ce questionnaire sont **historiques** ; elles restent au catalogue commercial, sans qualification. Les CVE sont **hors produit** (OD-17) : H23/R-17 sont des non-goals permanents, exclus de la couverture.

Version: 1.0
Date: 5 novembre 2026
Statut: Questionnaire à compléter par l’ingénieur — aucune réponse ni validation technique présumée
Réponses consolidées: `docs/aak/AAK_Decisions_2026-11-05.md` v2.0, section 8 (9 novembre 2026)
Périmètre: V1 de démonstration fiable en laboratoire autorisé, étapes 3 à 8
Référence de décisions: AAK_Decisions_2026-11-05.md, révision 1.1 et validations de la conversation du 5 novembre 2026

## 1. Objet

Déterminer si les informations nécessaires à l’implémentation de la V1 consolidée sont déjà réunies dans les documents, le code ou les essais existants. Le questionnaire ne présume pas que les quatre points A à D sont manquants. Il vise à retrouver les réponses existantes avant de proposer tout complément.

Ce document n’ajoute aucune exigence fonctionnelle et ne rouvre aucune décision validée. Il ne demande pas la qualification de production, la certification matérielle ou la préparation d’une version commercialisable. La validation du démarrage est distincte de la réception technique du démonstrateur.

Les points A à D ci-dessous sont des thèmes de vérification ; ils ne désignent pas les anciennes propositions CV1-D et CV1-F, écartées et non réintroduites ici.

## 2. Instructions de réponse

Pour chaque question, renseigner la fiche suivante, ou reprendre ces champs dans un tableau de réponses portant le même identifiant.

| Champ | Réponse à fournir |
|---|---|
| ID de question | Identifiant conservé tel quel. |
| Couverture | Couvert / Partiellement couvert / Manquant / Reporté / Non applicable. |
| Référence existante | Nom et révision du document, section ; fichier de code, fonction ou composant ; identifiant de test si disponible. |
| État constaté | Décidé / Spécifié / Implémenté / Testé, plusieurs valeurs possibles. Une fonction présente n’est pas automatiquement testée. |
| Réponse et justification | Réponse concrète, périmètre effectivement couvert, limites et éventuelles différences entre OS. |
| Complément nécessaire | Aucun, ou description précise de l’information réellement absente. Distinguer une information manquante d’un développement ou d’un test restant à effectuer. |
| Impact | Aucun blocage / Bloque une fonction identifiée / Bloque le démarrage global / À traiter avant réception / Reporté hors périmètre. |
| Suite | Action, responsable et critère de résolution, uniquement si nécessaires. |

Une référence précise peut répondre à plusieurs questions. Il n’est pas demandé de réécrire une spécification déjà disponible. Une absence de preuve jointe n’est pas une preuve d’absence d’implémentation : indiquer où l’information peut être vérifiée.

Si une question ne concerne pas le périmètre retenu, répondre « Non applicable » avec justification. Si elle relève de la production ou du point B reporté, ne pas la transformer en nouvel arbitrage pour la consolidation.

## 3. Identification de la base examinée

| ID | Question |
|---|---|
| R-01 | Quelle révision d’AAK_Decisions et quels documents spécialisés ont été utilisés pour répondre ? Les décisions du 5 novembre et leurs corrections sont-elles accessibles à l’ingénieur ? |
| R-02 | Quelle révision du code, archive identifiée ou autre référence stable est examinée ? Quelles modifications en cours ne sont pas incluses dans les réponses ? |
| R-03 | Quel est le périmètre exact des fonctions prévues dans cette consolidation ? Fournir la liste ou le manifeste existant, avec fonctions réelles, simulées, indisponibles et reportées. |
| R-04 | Les différences entre la V0 déjà réalisée et la V1 consolidée sont-elles identifiées ? Quels travaux sont terminés, en cours ou non commencés ? |
| R-05 | Les règles de priorité entre décisions récentes, spécifications spécialisées et documents historiques sont-elles assez claires pour éviter un arbitrage implicite par le développeur ? Signaler uniquement les contradictions concrètes restantes. |

## 4. Point A — Règles de conclusion et de priorité

### But

Vérifier si les règles nécessaires aux fonctions réellement retenues existent déjà. Ne pas exiger la rédaction du registre complet de la future version commercialisable. La section de règles opérationnelles proposée dans la conversation n’est pas présumée intégrée ou approuvée dans tous ses détails.

| ID | Question |
|---|---|
| A-01 | Pour chaque contrôle réellement interprété dans la consolidation, où sont définies les conditions de conclusion ? Fournir la correspondance contrôle → règle → référence documentaire ou code. |
| A-02 | Les faits requis, préconditions et preuves admissibles sont-ils déterminés pour ces règles ? Où sont distingués une sortie de collecteur réussie et des faits réellement suffisants pour conclure ? |
| A-03 | Les sorties possibles sont-elles définies sans ambiguïté : observation informative, conclusion établie, incertitude, non-applicabilité justifiée ou absence d’évaluation ? |
| A-04 | Les comportements pour donnée absente, refus de privilège, erreur, résultat partiel ou contradiction sont-ils déjà définis et implémentés, sans conformité par défaut ? |
| A-05 | Lorsqu’une priorité P1 à P4 est affichée, quelle table ou règle versionnée justifie cette attribution ? S’il n’existe pas de table pour une situation, le comportement est-il explicite plutôt qu’inventé ? |
| A-06 | L’incertitude est-elle distinguée de la gravité ? Une preuve insuffisante évite-t-elle un classement automatiquement favorable ou faible ? |
| A-07 | Le lien entre faits, preuves, version de règle, constat, priorité et action est-il conservé jusqu’au rapport ? Les résultats de test ou simulés restent-ils identifiables ? |
| A-08 | Le calcul de couverture applique-t-il les décisions existantes, en distinguant preuve suffisante, inconnu et non-applicabilité ? Les critères effectivement utilisés sont-ils traçables, sans nouveau seuil introduit ? |
| A-09 | Le snapshot EOL/CVE nécessaire est-il disponible, daté et versionné ? Sinon, les fonctions dépendantes restent-elles explicitement inconnues ou indisponibles conformément aux décisions existantes ? |
| A-10 | Les restrictions déjà décidées, notamment H11 non livré et absence de lecture des hachages système, sont-elles respectées malgré les anciennes mentions du catalogue ? |
| A-11 | Des cas de test et résultats attendus existent-ils pour les règles retenues ? Distinguer tests déjà exécutés et tests restant à écrire ou à exécuter. |
| A-12 | Quelle information métier manque réellement, le cas échéant, pour implémenter une règle du périmètre ? Donner le contrôle, l’exemple précis et la conséquence, sans demander une revalidation générale du moteur. |

### Synthèse du point A

- Conditions déjà suffisantes pour les fonctions retenues : à renseigner.
- Compléments de documentation uniquement : à renseigner.
- Véritables critères métier absents : à renseigner, ou « aucun ».
- Conclusion : couvert / partiellement couvert / manquant, avec fonctions concernées.

## 5. Point B — Protection et récupération A/B : report confirmé

### Statut

Le point B a été reporté hors du chantier actuel de consolidation à la demande du responsable produit. Ce questionnaire ne demande ni de choisir un chiffrement interne, ni de concevoir un nouveau secret, ni de résoudre la récupération matérielle de production.

La proposition de code dirigeant unique remplaçant l’Envelope ID et le secret de chiffrement n’a pas été intégrée comme décision validée. Elle ne doit pas modifier silencieusement le parcours existant.

| ID | Question |
|---|---|
| B-01 | Le report du point B est-il correctement identifié dans les documents de travail et le plan ? |
| B-02 | Quels mécanismes de protection, sauvegarde ou récupération existent déjà dans la V0 ? Indiquer leur état et leurs limites, sans demander de les compléter ici. |
| B-03 | Le parcours existant, notamment l’Envelope ID et les codes distincts, est-il conservé sans appliquer la proposition non validée de code dirigeant unique ? |
| B-04 | Quelles fonctions de la consolidation dépendent effectivement du point B ? Pour chacune, préciser le comportement actuel : fonction disponible avec limites déclarées, simulation identifiée, indisponibilité ou blocage. |
| B-05 | Le report est-il compatible avec le scénario de laboratoire prévu, sans promesse de protection ou de récupération non démontrée ? Si non, exposer la dépendance précise et son effet sur le scénario, sans concevoir ici la solution de production. |

### Synthèse du point B

Statut attendu : reporté. L’ingénieur décrit les dépendances et limites ; il ne prononce pas une clôture technique du point B. Un impact réel doit être remonté, et non masqué pour permettre le scénario.

## 6. Point C — Méthodes techniques des fonctions réellement exécutées

### But

Vérifier les adaptateurs existants avant toute nouvelle rédaction. Commencer par H-01 à H-09 de la première tranche réelle, puis inclure les autres fonctions uniquement si elles figurent dans le périmètre confirmé en R-03.

| ID | Question |
|---|---|
| C-01 | Pour chaque fonction réelle retenue, la commande ou API exacte est-elle déjà choisie et/ou implémentée ? Fournir le fichier, la fonction, les paramètres et la plateforme concernés. |
| C-02 | Les données d’entrée et les champs autorisés en sortie sont-ils définis ? La méthode reste-t-elle limitée aux informations nécessaires au contrôle ? |
| C-03 | Les privilèges nécessaires et les comportements en cas de refus sont-ils déterminés, sans contournement ni échec interprété comme absence de risque ? |
| C-04 | Les formats, encodages, valeurs particulières et erreurs sont-ils parsés explicitement ? Les variations pertinentes pour les environnements retenus sont-elles traitées ou déclarées non couvertes ? |
| C-05 | Les budgets décidés sont-ils appliqués : 5 s / 64 Kio par contrôle et 30 s / 1 Mio par module ? Comment plusieurs sous-appels d’un même contrôle partagent-ils son budget ? |
| C-06 | Le dépassement de délai ou de volume conserve-t-il un état explicite, sans sortie tronquée présentée comme complète ? L’arrêt et la collecte des sous-processus sont-ils définis ? |
| C-07 | Les collectes restent-elles hors Internet et sans installation persistante ? H-04 évite-t-il toute recherche distante de mises à jour ? |
| C-08 | Les résultats bruts et normalisés sont-ils rattachés à la bonne mission, au bon actif, à l’exécution et à une référence de preuve réelle ? Où peut-on vérifier ce raccordement ? |
| C-09 | La méthode disponible sur un OS est-elle distinguée d’une méthode absente sur l’autre, sans promesse multi-OS déduite d’un seul test ? |
| C-10 | Les contrôles exécutés sur Windows 11 Pro 25H2 et macOS 15 Apple Silicon disposent-ils de cas de test identifiés ? Quelles méthodes restent seulement candidates ? |
| C-11 | Pour les opérations réseau ou corrections effectivement incluses dans R-03, les méthodes, cibles, limites et autorisations sont-elles déterminées ? Sinon, la capacité concernée reste-t-elle explicitement non opérationnelle ? Ne pas inclure de fonctions supplémentaires pour répondre. |
| C-12 | Quelles informations techniques manquent réellement pour commencer un composant, par opposition au travail normal de développement et de test ? |

### Matrice courte H-01 à H-09 à compléter

| Contrôle | Windows : méthode/référence | macOS : méthode/référence | État et limites | Information réellement manquante |
|---|---|---|---|---|
| H-01 — Version système | À renseigner | À renseigner | À renseigner | À renseigner ou aucune |
| H-02 — Fin de support | À renseigner | À renseigner | À renseigner | À renseigner ou aucune |
| H-03 — Redémarrage requis | À renseigner | À renseigner | À renseigner | À renseigner ou aucune |
| H-04 — Mises à jour locales | À renseigner | À renseigner | À renseigner | À renseigner ou aucune |
| H-05 — Pare-feu | À renseigner | À renseigner | À renseigner | À renseigner ou aucune |
| H-06 — Antivirus/EDR | À renseigner | À renseigner | À renseigner | À renseigner ou aucune |
| H-07 — Temps réel/signatures | À renseigner | À renseigner | À renseigner | À renseigner ou aucune |
| H-08 — Chiffrement système | À renseigner | À renseigner | À renseigner | À renseigner ou aucune |
| H-09 — Démarrage/puce | À renseigner | À renseigner | À renseigner | À renseigner ou aucune |

Les limites et indisponibilités déjà décidées constituent des réponses recevables ; le tableau n’impose pas de nouvelle capacité.

## 7. Point D — Raccordements de finalisation

### But

Vérifier que les interfaces entre résultats, rapport, livrables et clôture sont suffisamment déterminées. Les décisions existantes restent applicables. Les dépendances de sauvegarde/protection relevant du point B sont signalées comme telles et ne sont pas réintroduites comme travaux à résoudre ici.

| ID | Question |
|---|---|
| D-01 | Existe-t-il une définition du snapshot consolidé servant au rapport, avec références des preuves, règles, exécutions et versions de périmètre ? |
| D-02 | Les conditions d’entrée en préparation du rapport et de validation finale sont-elles raccordées aux décisions existantes ? Les réserves et les résultats indisponibles restent-ils visibles ? |
| D-03 | La validation dirigeant est-elle liée à une version précise, figée et retrouvable ? Un changement ultérieur ne réécrit-il pas silencieusement cette version ? |
| D-04 | Le contrat entre rapport validé, plan de livrables, aperçu et confirmation est-il déterminé ? Les changements déterminants invalident-ils l’accord concerné conformément aux contrats existants ? |
| D-05 | Les formats et profils effectivement prévus dans la consolidation sont-ils identifiés, ainsi que leur état réel, simulé ou indisponible ? Le contrat d’export existant est-il correctement référencé sans déduire un profil du seul format ? |
| D-06 | Les droits, destination et protections de la remise sont-ils recontrôlés aux étapes prévues ? Les limites TEST, notamment de signature, sont-elles explicites sans capacité de production supposée ? |
| D-07 | Les résultats de génération, vérification, écriture, relecture et publication sont-ils séparés ? Un fichier partiel ou un effet incertain peut-il être réconcilié sans répétition automatique de l’opération ? |
| D-08 | Les budgets de finalisation et contrôles d’espace nécessaires aux livrables retenus sont-ils suffisamment définis pour coder le pipeline ? Si un calcul reste à implémenter, manque-t-il un critère ou seulement son développement ? |
| D-09 | Les interfaces prévues pour B et la clôture distinguent-elles rapport validé, publication vérifiée, sauvegarde vérifiée et clôture ? Indiquer les dépendances reportées en B sans demander leur réalisation ici. |
| D-10 | Si B n’est pas réellement vérifiée dans le scénario actuel, l’application évite-t-elle d’annoncer une clôture complète selon le contrat existant ? Toute démonstration de ce chemin est-elle identifiée comme telle ? |
| D-11 | La conservation de douze mois calendaires à partir de la validation est-elle représentée sans conversion implicite en 365 jours ? La source de temps TEST et les blocages PRODUCTION restent-ils visibles ? |
| D-12 | Les transitions de reprise et les résultats d’écriture sont-ils déterminés entre les composants, ou subsiste-t-il une interface concrètement absente ? Fournir la transition et les données manquantes si nécessaire. |

## 8. Vérification des décisions CV1 retenues

Ces questions vérifient la prise en compte des décisions ; elles ne demandent pas leur revalidation.

### CV1-A — Objectif et statut

| ID | Question |
|---|---|
| V-A1 | Le plan et le manifeste identifient-ils la cible comme V1 de démonstration fiable en laboratoire, non comme produit commercialisable ? |
| V-A2 | Les fonctions réelles, simulées, indisponibles et non qualifiées sont-elles distinguées dans le scénario et les sorties pertinentes ? |
| V-A3 | Le gel documentaire, l’autorisation de commencer et la réception technique sont-ils distingués ? Les reports de production sont-ils exclus des blocages globaux sauf dépendance démontrée du scénario retenu ? |

### CV1-B — Référence Windows

| ID | Question |
|---|---|
| V-B1 | Windows 11 Pro 25H2 x64 est-il bien la référence principale dans les documents, configurations et essais prévus ? |
| V-B2 | Q0 identifie-t-elle la build Windows et la version macOS 15 Apple Silicon exactes ? Si elles restent à renseigner, préciser l’effet sur le développement et sur les essais. |
| V-B3 | Les résultats éventuels sous Windows 23H2 restent-ils identifiés comme historiques, sans transfert automatique de qualification vers 25H2 ? |

### CV1-E — Exécution de référence

| ID | Question |
|---|---|
| V-E1 | La dernière exécution terminée est-elle retenue pour la synthèse du poste, et une exécution interrompue ou incomplète évite-t-elle de remplacer automatiquement la référence ? |
| V-E2 | L’exécution retenue est-elle identifiable dans les données et le rapport ? L’ordre des exécutions est-il déterminable malgré les limites du temps de laboratoire ? |
| V-E3 | L’historique, les constats initiaux, interventions et vérifications restent-ils conservés et consultables, sans double comptage des résultats ? |
| V-E4 | Le terme « terminée » est-il raccordé aux états déjà définis du poste et de l’exécution ? En cas d’ambiguïté restante, fournir un exemple précis, sans inventer une nouvelle politique de sélection. |

### CV1-G — Fin d’expérimentation

| ID | Question |
|---|---|
| V-G1 | La suppression de l’ensemble des données et traces produites pour l’expérimentation est-elle intégrée au plan de fin de campagne, sans exception de conservation des preuves de recette ajoutée ? |
| V-G2 | Les emplacements concernés sont-ils recensés : supports et dossiers de laboratoire, sorties, fichiers temporaires, copies et autres résidus produits pour l’expérimentation ? Les limites de maîtrise sont-elles identifiées ? |
| V-G3 | Le moyen de réaliser et de vérifier la suppression est-il défini, sans promesse d’effacement absolu non démontrée ? Toute impossibilité identifiée est-elle remontée plutôt que considérée implicitement résolue ? |
| V-G4 | L’examen des résultats et la décision de réception éventuelle sont-ils organisés avant la suppression des éléments nécessaires à cet examen ? Cette séquence n’autorise aucune conservation supplémentaire après la fin de l’expérimentation. |
| V-G5 | Le périmètre de l’expérimentation est-il distingué des configurations finales volontairement appliquées par remédiation ? Toute ambiguïté sur les traces système ou données externes est-elle explicitée avant suppression, sans effacement silencieux de journaux ? |

### CV1-H — Document unique et plan

| ID | Question |
|---|---|
| V-H1 | AAK_Decisions est-il utilisé comme registre unique des choix de consolidation ? Les copies historiques restent-elles distinguées de la référence courante ? |
| V-H2 | Le plan reprend-il les décisions applicables, les travaux à réaliser et les reports, sans ajouter de nouvelle décision fonctionnelle ? |
| V-H3 | Les mises à jour de CONTEXT.md, DESIGN.md et PLAN.md sont-elles faites ou précisément planifiées ? Les divergences restantes sont-elles identifiées ? |
| V-H4 | La transmission du dossier à l’ingénieur est-elle distinguée d’une réception technique ou d’une qualification déjà prononcée ? |

### Accès auditeur — Référence existante, sans nouveau CV1-C

| ID | Question |
|---|---|
| V-AC1 | Les règles de code auditeur suivent-elles AAK_Decisions : génération CSPRNG de 12 caractères Base32 Crockford, Argon2id selon paramètres décidés, trois échecs persistants, 72 h à partir de la première authentification D07 réussie ? |
| V-AC2 | La remise locale, l’absence de réaffichage, le renouvellement par le dirigeant et l’invalidation de l’ancien epoch sont-ils pris en compte sans nouvelle modalité non validée ? |
| V-AC3 | L’ancre D07 est-elle persistée et conservée sans prolongement à la connexion, au déverrouillage ou à la remise ? Les limites de temps TEST/PRODUCTION restent-elles appliquées ? |

## 9. Vérification des statuts « Tranche 1A »

Le document de décisions déclare plusieurs éléments réalisés. Il s’agit de localiser leur preuve et leur périmètre, non de les requalifier automatiquement comme manquants.

| ID | Élément déclaré | Vérification demandée |
|---|---|---|
| T-01 | C1 — snapshot de mission | Où sont le DTO, la sérialisation, les références préservées, la réouverture et les tests correspondants ? |
| T-02 | C5 — open_mission | Où sont la reprise sans re-provisionnement, l’activation unique et leurs vérifications ? |
| T-03 | C2 — temps TEST / gate PRODUCTION | Où sont le marquage de provenance et les refus des fonctions nécessitant un temps qualifié ? |
| T-04 | C3 — journal double slot | Où sont l’algorithme de récupération, les liens vers snapshots/preuves et les tests de coupure ou corruption déjà réalisés ? Ne pas déduire une qualification physique de la seule présence de tests logiques. |
| T-05 | C4 — accès Argon2id et D07 | Où sont la génération, les paramètres, les compteurs persistants, l’ancre D07 et les tests de renouvellement ? |
| T-06 | D1 — preuves persistées | Où sont l’écriture/relecture, les révisions réelles et le lien entre preuve brute, résultat normalisé et constat ? |

Pour chaque ligne : indiquer ce qui est démontré, ce qui reste à tester et si une information nécessaire au développement manque réellement.

## 10. Registre des seuls écarts réels

Ne renseigner que les écarts établis après examen de l’existant. Un composant à coder ou un test à exécuter n’est pas automatiquement une décision manquante.

| Écart | Question liée | Référence examinée | Information précise absente ou contradiction | Fonction impactée | Nature | Responsable / suite |
|---|---|---|---|---|---|---|
| À renseigner si nécessaire | ID | Document/code | Description concrète | Fonction | Décision produit / spécification technique / développement / test / report | À renseigner |

Pour chaque écart, préciser séparément s’il empêche le démarrage global, une fonction seulement, ou la réception ultérieure. Les sujets de production et le point B reporté ne deviennent pas des obligations nouvelles par leur inscription dans ce tableau.

## 11. Conclusion à remplir par l’ingénieur

### 11.1 Avis sur le démarrage

Cocher une seule réponse :

- [ ] Démarrage possible : les informations nécessaires au périmètre retenu sont suffisantes ; les travaux restants relèvent du développement et des essais.
- [ ] Démarrage possible avec réserves ciblées : les travaux indépendants peuvent commencer ; les fonctions concernées et leurs conditions sont listées.
- [ ] Démarrage global bloqué : une information ou contradiction indispensable empêche réellement le lancement de l’ensemble ; justification et dépendances fournies.

### 11.2 Synthèse par ensemble

| Ensemble | Avis | Références et réserves |
|---|---|---|
| Point A — règles | À renseigner | À renseigner |
| Point B — protection/récupération | Reporté ; dépendances à décrire | À renseigner |
| Point C — méthodes | À renseigner | À renseigner |
| Point D — finalisation | À renseigner | À renseigner |
| Décisions CV1 retenues | À renseigner | À renseigner |
| Tranche 1A existante | À renseigner | À renseigner |

### 11.3 Réponse explicite attendue

« Pour la V1 de démonstration fiable définie par les références ci-dessus, les informations nécessaires à l’implémentation sont [réunies / réunies sauf les éléments suivants / insuffisantes pour les raisons suivantes]. Les conclusions portent sur [révision et périmètre]. Elles ne constituent ni la réception d’un logiciel achevé ni une qualification de production. »

- Fonctions pouvant être implémentées immédiatement : à renseigner.
- Seules questions nécessitant une réponse du responsable produit : à renseigner, ou « aucune ».
- Compléments techniques pouvant être pris en charge par l’ingénieur : à renseigner.
- Tests nécessaires ultérieurement à la réception : à renseigner.
- Dépendances et reports acceptés dans le périmètre : à renseigner.
- Nom / rôle de l’ingénieur : à renseigner.
- Date et référence de sa réponse : à renseigner.

## 12. Références de préparation

- AAK_Decisions_2026-11-05.md : document unique de décisions, révision 1.1 corrigée dans la conversation.
- AAK_Moteur_de_Regles.md et bloc-6-decisions-v1-v9-validees.md : structure du moteur, politiques de règles, priorités et couverture.
- AAK_Catalogue_Commandes_v2.md : sources, méthodes, limites et statuts des contrôles.
- AAK_Export_v2.md : contrats de finalisation et distinction entre rapport, publication, remise et sauvegarde.
- Six pseudocodes des étapes 3 à 8 et note de cadrage du démonstrateur : références à identifier dans les réponses selon les versions effectivement utilisées.
- Conversation du 5 novembre 2026 : validations CV1 retenues, report du point B et demande de vérification de l’existant avant tout complément.

Ce questionnaire ne modifie aucun document source, n’atteste aucun test et ne prononce aucun accord de démarrage à la place de l’ingénieur et du responsable produit.
