# Bloc 6 — Décisions V1 à V9 validées

Version documentaire 1.0 — 27 octobre 2026, 18 h 30 CET.

## Preuve et portée de validation

Message utilisateur du 27 octobre 2026 à 18 h 30 CET : « V1 à V9 validés » ; portée : propositions V1 à V9 du message précédent.

Les neuf politiques sont validées. Le présent document restitue leur contenu et ne crée pas d’arbitrage supplémentaire. Il complète les sources du projet sans réécrire les originaux. Il ne constitue ni une signature électronique de l’utilisateur ni un certificat de conformité.

Statut : VALIDATED_FUNCTIONAL_POLICY. Intégration au pseudo-code général à réaliser ; gel exhaustif non prononcé ; qualification non exécutée.

## Décisions applicables

### V1 — Registre explicite des contrôles

Statut : validé.

Chaque contrôle R-01 à R-24 et H-01 à H-26 est associé à une ou plusieurs règles identifiées et versionnées. Chaque règle décrit faits requis, preuves admissibles, conditions, résultats et recommandations. Une sortie peut être uniquement informative. Règle ou politique nécessaire absente : non évalué et réserve, sans complétion libre par Alfred. Le registre exhaustif doit être rédigé puis relu avant gel définitif ; cet accord n’approuve pas anticipativement son contenu.

### V2 — Priorisation par table de décision

Statut : validé.

Quatre niveaux : P1 Urgent, P2 Élevé, P3 Modéré, P4 Faible. Une table versionnée propre aux situations constatées détermine le niveau selon gravité technique, exposition démontrée, criticité de l’actif et compensations prouvées. Pas de note globale sur 100, de moyenne masquant un constat important, ni de délai universel de correction par niveau. Correspondances concrètes à relire dans le registre.

### V3 — Incertitude distincte de la gravité

Statut : validé.

Priorité distincte de l’état du constat : confirmé, à confirmer ou informatif. Preuve insuffisante ne signifie pas gravité faible. Une vérification peut être prioritaire sans vulnérabilité présentée comme démontrée. Une modification humaine conserve résultat calculé, auteur, motif et nouveau classement.

### V4 — Couverture par couple poste–contrôle applicable

Statut : validé.

Couverture hôte = couples effectivement évalués / couples attendus et applicables × 100. Une preuve suffisante pour la conclusion compte quel que soit le verdict favorable/défavorable. Manquant/refusé/échoué/inconnu : dénominateur seulement. Partiel : évalué seulement si les faits nécessaires à la conclusion précise suffisent. Non applicable justifié : hors dénominateur. Collecteur absent/non qualifié pour contrôle attendu : non couvert, pas non applicable. Déclaratif explicite tel H-26 : compte si déclaration/preuve attendue complète et tracée, provenance déclarative affichée séparément. Référentiel versionné avec périmètre ; amendement autorisé entraîne recalcul traçable.

### V5 — Seuil hôte global et réseau distinct

Statut : validé.

Seuil de 70 % sur couverture hôte globale de mission. Couverture par poste/domaine affichée sans second seuil de 70 % par poste. Réseau présenté séparément, sans compensation des postes. Réseau bloqué compatible avec rapport final assorti de réserve. Pas de condition additionnelle six modules sur huit tentés. Dénominateur hôte nul : pas de taux ni de seuil atteint automatiquement ; éventuel parcours réseau seul nécessite politique distincte.

### V6 — Conditions du rapport final partiel

Statut : validé.

Rapport final accessible si couverture V4–V5 au moins 70 %, prérequis identité/périmètre/intégrité/autorisation satisfaits, aucun incident bloquant, statut de traitement explicite par poste inclus, réserve nominative sur chaque actif critique non/partiellement évalué et impact expliqué. Un actif critique non couvert n’interdit pas seul le rapport mais interdit de le présenter exhaustif. Sous 70 % : conservation des résultats et restitution interne d’avancement, sans validation comme rapport final.

### V7 — Budget de finalisation pendant collecte

Statut : validé.

Avant nouvelle collecte ou preuve : vérifier quotas source, limites futur dossier complet et besoins rapports/index/manifestes/signatures/assemblage. Taille variable : borne de capture et supervision. Sans borne compatible établie, pas de lancement sans résolution. Cette validation n’autorise aucune troncature silencieuse ni omission de preuve pour réussir la finalisation.

### V8 — Dépassement préservé et clôture suspendue

Statut : validé.

Dossier hors profil : conserver données acquises, bloquer collectes aggravantes, tracer motif et limites. Pas de suppression de preuve, réduction discrète du périmètre, bundle incomplet présenté complet ou hausse automatique des limites. Pas de clôture complète avant vérification livrables obligatoires et B. Un rapport déjà validé reste validé malgré incident export, sans réécriture d’historique.

### V9 — Profil unique de finalisation V1

Statut : validé.

Un seul profil V1 aux limites acquises ; aucun multipart ni profil de taille supérieure ajouté. Cas réel hors profil : dossier conservé et remise complète différée jusqu’à évolution explicitement spécifiée et qualifiée. Aucune promesse d’application immédiate pendant audit suspendu.

## Raccordements documentaires

- Moteur de règles : remplacer la priorisation abstraite par le contrat V1/V2/V3 ; conserver traçabilité, préconditions et gestion des incertitudes déjà définies. Les règles et tables détaillées non rédigées ne sont pas approuvées par anticipation.
- Couverture : V4/V5/V6 précisent le dénominateur et les conditions de rapport ; retirer la proposition antérieure « six modules sur huit tentés ». Un verdict défavorable évalué compte comme couvert ; couverture ne signifie pas conformité.
- Capacité : V7/V8/V9 raccordent collecte et finalisation sans rouvrir les valeurs T6.
- Pour éviter l’homonymie dans le code, les niveaux de priorité peuvent être nommés PRIORITY_P1 à PRIORITY_P4 ; les arbitrages de raccordement des remédiations P1/P2/P3 conservent leur sens. C’est une convention de nommage, pas une modification métier.
- Les états de publication, remise, réception, ouverture, sauvegarde B et clôture restent distincts.
- Suivi post-audit : reporté V1.5 ; pas de dépendance obligatoire pour terminer V1.
- Conservation : douze mois après validation finale ; CLOSED ne signifie pas purge.

## Paramètres existants préservés

Le fichier exports-t1-t7-parametres-valides.json reste la référence des valeurs : réserve 2 147 483 648 octets (2 Gio), paquet clair 8 589 934 592 octets (8 Gio), fichier 250 000 000 octets (250 Mo), 10 000 fichiers, JSON 16 Mio / contrôles 1 Mio / profondeur 32 et autres budgets/délais déjà validés. Ce registre n’augmente ni ne remplace ces limites.

## Conditions restant avant le gel détaillé

1. Rédiger et relire le registre exhaustif des règles et ses tables de priorité conformément à V1–V3.
2. Intégrer les politiques au pseudo-code général et établir les liens décision → fonction → test.
3. Vérifier les contradictions entre les sources anciennes et les décisions récentes ; ne pas rouvrir les neuf politiques sans changement explicitement proposé.
4. Conserver les adaptateurs, versions et environnements manquants comme dépendances à instancier/qualifier, non comme capacités implicitement opérationnelles.
5. Distinguer gel documentaire, implémentation et qualification. Aucun résultat PASS matériel/crypto/métier ne découle de cette validation utilisateur.

Les trois familles d’arbitrages précédemment ouvertes (règles/priorités, couverture, capacité de finalisation) sont closes au niveau des politiques. Leur rédaction et leur intégration détaillées restent des travaux de spécification, pas un motif de redemander l’approbation des choix V1–V9.
