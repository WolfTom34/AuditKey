# Alliance Audit Key — Note de cadrage et d’orchestration du démonstrateur

Proposition v0.1 — 30 octobre 2026

## 1. Objet et statut

Construire un démonstrateur intégré d’Alliance Audit Key couvrant les étapes 3 à 8 : activation → présentation → déclarations et accès → audit réseau → audit local des postes → rapport, livrables et clôture.

Cette note est une proposition de cadrage du développement de faisabilité. Elle ne gèle pas les six pseudocodes, ne tranche pas les décisions encore ouvertes et ne constitue pas une qualification de production. Elle organise leur mise en œuvre sans les remplacer.

Résultat attendu : une même mission traverse l’application de bout en bout ; les données, autorisations, preuves, décisions et réserves restent cohérentes. La démonstration distingue clairement ce qui est réellement exécuté, simulé, indisponible ou non démontré.

## 2. Références et périmètre

Références de travail : les six pseudocodes des étapes 3 à 8, édition de travail 0.1 des 29–30 octobre 2026 ; Audit/reference-generale-v1-edition-travail.md ; Audit/parcours-utilisateur-v3.md ; catalogues de commandes et de remédiations ; moteur de règles ; Audit/AAK_Export_v2.md.

Les décisions ultérieures approuvées prévalent sur leur objet ; les contrats spécialisés s’appliquent à leurs composants. Toute contradiction doit être signalée avec les passages concernés, sans arbitrage silencieux. Les identifiants de citation historiques des pseudocodes ne remplacent pas un inventaire de fichiers versionné.

Commande et préparation amont : mission préparée selon un contrat d’entrée, sans développement implicite d’une plateforme commerciale. Suivi interactif post-audit : hors V1. Les étapes 3 à 8 restent toutes représentées dans le démonstrateur.

Choisir conjointement l’OS, la version, l’architecture et le matériel de référence de la première tranche réelle. Ce choix ne retire pas les autres environnements du périmètre produit : leurs capacités restent explicitement non démontrées tant qu’elles ne sont pas testées.

## 3. Règles d’exécution du projet

Ne pas construire six applications ou six implémentations indépendantes des services communs. Définir une seule identité de mission, un modèle global d’états et des contrats partagés pour droits, temps, persistance, incidents et reprise.

Ne pas inventer de durée, seuil, priorité, droit ou condition de complétude manquants. Séparer décision produit à arbitrer, choix technique à concevoir et garantie à démontrer. Tout écart possède un responsable et une condition de résolution.

Alfred explique ; le moteur déterministe qualifie ; l’acteur autorisé confirme ; les composants bornés exécutent. Aucun accès libre au shell, aux secrets ou aux opérations depuis le dialogue.

Un résultat incertain ne vaut ni succès ni absence d’effet. Aucun rejeu automatique dangereux. Aucun contournement d’autorisation pour rendre le scénario démontrable. Pas de copie persistante normale de secours sur l’hôte lors de la perte de A.

Ne pas promettre une absence absolue de traces du système hôte. Distinguer absence d’installation persistante, absence de copie de travail volontaire et traces que le produit ne maîtrise pas.

## 4. Orchestration des travaux et jalons

Lot A — Contrats communs : types, identifiants, états globaux, autorisations, résultats de commit, incidents et interfaces entre étapes. Sortie : table de transitions et contrats d’interface revus conjointement.

Lot B — Parcours intégré initial : relier les étapes 3 à 8 avec doublures TEST identifiées. Sortie : même mission de bout en bout, sans réinitialisation ni modification manuelle des fichiers pour débloquer le parcours. Ce lot prouve l’orchestration, pas la faisabilité matérielle.

Lot C — Services critiques réels : stockage protégé, reprise, accès, reconnaissance de A et temps selon les contrats retenus. Commencer les essais techniques de ce lot dès le début, en parallèle du parcours, pour révéler tôt les blocages structurels.

Lot D — Collectes et règles : remplacer progressivement les doublures par des opérations cataloguées, bornées et des règles explicites. Sortie : chaque conclusion réelle est reliée à la méthode, aux preuves persistées et à une règle versionnée.

Lot E — Traitements et finalisation : décisions, correction locale retenue et qualifiée pour le laboratoire, vérification séparée, export et sauvegarde B. Sortie : résultats partiels/inconnus correctement conservés, sans fausse clôture.

Lot F — Réception : rejouer le scénario complet et les incidents prioritaires, puis produire un bilan de faisabilité. Une réussite avec doublure ne remplace pas le test du composant réel.

## 5. Contrats à fixer avant multiplication des écrans

Contexte partagé : audit_id, identité de A, asset_id, version de périmètre, session, génération de délégation, versions des règles et environnement TEST/réel.

Transitions : préconditions, acteur autorisé, données transmises, état enregistré, route suivante, invalidations et traitement du résultat incertain. Prévoir reprise sans réactivation ni retour forcé au début.

Persistance : résultat confirmé, sans effet, inconnu ou conflit ; révision attendue ; reçu ; lecture de retour ; concurrence ; récupération. Les changements d’état et leurs références doivent être cohérents au commit.

Étape 8 : uniformiser COMMIT_REQUIRED. Si le résultat est COMMIT_UNKNOWN, le workflow s’arrête pour réconciliation avant toute poursuite ou annonce de succès. Ne pas traduire littéralement les appels dont le résultat n’est pas contrôlé sans expliciter cette convention.

Exécution : opération exacte, cibles, exclusions, bornes, privilèges, supervision, arrêt sûr, vérification et ressources encore bloquées si l’effet reste indéterminé. Harmoniser les noms de types différents entre étapes par une correspondance explicite.

## 6. Politique de simulation et données de démonstration

Chaque doublure respecte l’interface du futur composant réel. Le marquage TEST est visible dans l’application et dans le bilan. Données et preuves de test restent séparées des missions réelles et ne confèrent aucune autorisation de production.

Une hypothèse métier non arbitrée peut être utilisée uniquement comme hypothèse de test nommée ; elle ne devient pas une règle approuvée. Utiliser des équipements et données de laboratoire autorisés ; toute fixture artificielle est étiquetée comme telle.

Tenir un manifeste par fonction : spécifiée ; simulée ; implémentée non testée ; testée sur configuration identifiée ; indisponible ; bloquée. Associer version, environnement et preuve au statut annoncé.

La cible finale comprend une chaîne réelle collecte → preuve persistée → règle → constat → rapport → livrable vérifié. Une démonstration entièrement simulée est recevable comme jalon intermédiaire, pas comme achèvement de la faisabilité.

## 7. Scénario nominal de démonstration

1 — Activation : charger la mission préparée, rapprocher l’Envelope ID, enregistrer une activation unique et ouvrir uniquement les capacités initiales autorisées. L’Envelope ID ne remplace ni identité personnelle ni clé de déchiffrement.

2 — Présentation : navigation, choix confirmé d’accompagnement, transition vers les déclarations sans validation anticipée du périmètre ni lancement technique.

3 — Déclarations : organisation, auditeur, périmètre, création du code dirigeant, déclaration d’information, génération/remise du code auditeur et confirmation d’entrée. Les secrets restent hors conversation et journaux.

4 — Réseau : admission du contexte, plan explicite, observation autorisée, rapprochement et nommage, réserves, clôture et rapport intermédiaire. Aucune visibilité réseau ne crée une inclusion automatique.

5 — Postes : identifier la machine locale, collecter avec limites explicites, conserver l’état initial, enregistrer les décisions, montrer une vérification distincte. Une correction réelle n’est exécutée qu’en laboratoire autorisé et avec son adaptateur et ses gardes établis.

6 — Rapport : consolider les mêmes données, montrer couverture, constats, décisions, réserves et plan d’action. Le seuil global hôte de 70 % porte sur les couples poste–contrôle applicables ; ce n’est pas un score de sécurité ni un seuil par poste.

7 — Finalisation : validation du rapport par le dirigeant, aperçu, confirmation exacte, génération et publication vérifiées, remise séparée du secret le cas échéant, sauvegarde B et clôture conditionnelle. Validation, publication, réception et clôture restent distinctes.

Pour chaque séquence, annoncer avant la présentation : composants réels et composants simulés. Un export de démonstration ne doit pas être présenté comme un rapport réel de sécurité si ses preuves sont simulées.

## 8. Incidents indispensables

Retrait ou perte d’accès à A : arrêt/masquage selon contrat, aucun nouveau succès de sauvegarde supposé, reprise depuis le dernier état confirmé.

Commit interrompu ou résultat inconnu : réconciliation avant nouvelle mutation ; aucun effet dangereux rejoué automatiquement.

Session verrouillée ou délégation invalide : nouvelles opérations refusées. Refus d’élévation ou collecteur absent : limites visibles, aucune conformité par défaut.

Réseau refusé : aucun scan ; voie poste seul seulement si autorisée avec réserves. Correction refusée ou différée : constat et décision conservés dans le rapport.

Publication partielle ou sauvegarde B échouée : statut explicite, absence de clôture complète. Une copie peut exister malgré un échec de publication.

## 9. Réserves à traiter et responsabilités

Avant la fonction réelle concernée : définir bootstrap/déchiffrement et reprise pré-code ; départ des 72 heures et remise/réaffichage du code auditeur ; persistance/récupération ; choix matériel/temps ; admission réseau et bornes ; règles de suffisance et priorités ; profil Complet/À terminer ; sélection entre exécutions ; adaptateurs de correction.

Avant livraison : traiter aussi budgets de finalisation, conservation des dossiers jamais validés, traçabilité et qualification. Les lacunes G01–G08 restent suivies ; les reports Q-012 et Q-019 ne sont pas des garanties satisfaites.

Responsable produit : périmètre, arbitrages métier et acceptation des limites. Ingénieur : propositions techniques, implémentation, tests et preuves. Revue conjointe : contradictions, changements de contrat et réception des jalons.

Registre minimal : ID, source, question, catégorie, fonction impactée, responsable, décision attendue, statut et preuve de résolution. Un point ouvert ne bloque pas les travaux indépendants. Aucun délai ni budget ferme n’est déduit du seul volume des pseudocodes.

## 10. Réception et livrables attendus

Critères : étapes 3 à 8 intégrées ; même mission et mêmes références ; chaîne réelle jusque dans un livrable vérifié ; simulations visibles ; incidents sans faux succès ni rejeu dangereux ; preuves initiales/décisions/vérifications distinctes ; configuration et limites identifiées.

Livrables ingénieur : application démontrable et code versionné ; procédure de lancement ; configuration de référence et manifeste des capacités ; table des contrats/transitions ; registre des réserves et décisions ; résultats de tests avec preuves ; scénario reproductible de démonstration.

Le bilan final classe chaque objectif : démontré, partiellement démontré, simulé, non testé ou bloqué. Il conclut sur la poursuite du développement et les travaux nécessaires, sans transformer la réception du démonstrateur en qualification de production.

La présente note est transmise avec les six pseudocodes et les références spécialisées. Aucun document source n’est modifié et aucun nouvel arbitrage produit n’est considéré comme acquis par cette note.