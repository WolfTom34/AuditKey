# D31 — Conflits de politique EC : fail-closed et attestation bornée

Statut : **implémenté**, 11 décembre 2026.
Références : retour partenaire B-18, plan consolidé Lot 0.3.

## 1. Constat

`execute_ec` passait `no_central_policy_conflict: true` en dur. Seuls les scripts de
remédiation navigateur vérifiaient une policy. Une EC hors navigateur pouvait donc
s’exécuter sans aucune vérification de conflit avec les règles de l’entreprise.

## 2. Décision

Le booléen est remplacé par une précondition fail-closed :

- TEST (`LabUnqualified`) : la précondition reste satisfaite, l’essai est marqué TEST.
- PRODUCTION :
  - extension navigateur (`REM20`) : contrôle automatique dans l’adaptateur, considéré
    comme vérifié ;
  - toute autre EC : une **attestation explicite** est requise avant l’approbation.

L’attestation :

- est émise par l’auditeur authentifié ;
- cite une source consultée (GPO, MDM, EDR, procédure interne), bornée à 200 octets ;
- est liée au digest exact de la cible ;
- est refusée si la proposition est déjà approuvée ou consommée ;
- est revalidée à l’exécution : un digest différent produit
  `EC_POLICY_CONFLICT_UNVERIFIED`.

Un organisme sans source automatisée peut donc exécuter une EC, mais avec une déclaration
auditable, et jamais par défaut.

## 3. Surface

- Backend : `UiEvent::Stage7AttestNoPolicyConflict { source_ref }`, `EcProposal` porte
  l’attestation et le digest, `approve_ec` et `execute_ec` appliquent la règle.
- IPC : `UiEventDto::Stage7AttestNoPolicyConflict`.
- UI : la carte « 2 · Approuver » expose un champ de source et le bouton « Attester
  l’absence de conflit » avant l’approbation.

## 4. Preuves

- `policy_conflict_is_fail_closed_in_production` : TEST accepté, production sans
  attestation refusée, mauvais digest refusé, navigateur accepté, digest exact accepté.
- `ec_policy_attestation_is_bound_and_required_before_approval` : source vide refusée,
  attestation acceptée, attestation tardive refusée après approbation.
- UI : typecheck et 195 tests Vitest OK.
- `cargo test -p aak-tauri --all-features --lib` : en cours de validation complète.

## 5. Limite

L’attestation est une mesure procédurale, pas une preuve technique de l’absence de conflit.
Elle est adaptée à une V1 hors ligne sans flux MDM/GPO central ; les contrôles automatiques
peuvent être ajoutés action par action sans changer le contrat.
