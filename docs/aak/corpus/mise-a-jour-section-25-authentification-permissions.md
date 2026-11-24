# Mise à jour du pseudo-code — section 25 : authentification et permissions

Révision du 22 octobre 2026 — décisions A1 à A7 confirmées à 19 h 27 ; réinitialisation du code dirigeant confirmée à 19 h 30.

## Portée et intégration

Ce document constitue le remplacement de la section 25 du pseudo-code consolidé. Il est fourni séparément pour ne pas écraser les autres consolidations à partir du document initial joint, plus ancien. Il ne constitue pas une nouvelle version intégrale des sections 1 à 39. Les raccordements ci-dessous doivent prévaloir sur toute fonction ancienne contradictoire.

Statut : décisions fonctionnelles du bloc 1 closes. Les contrats ci-dessous sont une traduction technique à implémenter et tester, pas un logiciel qualifié.

## 25. Authentification, sessions et permissions

### 25.1 Règles de référence

- Un auditeur par mission ; le dirigeant conserve l’autorité de délégation.
- Code auditeur valable 72 heures et renouvelable par le dirigeant.
- Trois échecs consécutifs bloquent le code dirigeant ou auditeur concerné ; les compteurs persistent entre redémarrages.
- Un nouveau code auditeur est généré par le dirigeant ; l’ancien code est invalidé.
- Dix minutes d’inactivité utilisateur verrouillent la session ; le code dirigeant est requis pour la déverrouiller.
- L’élévation et la purge sont les actions sensibles identifiées ; les corrections conservent leur confirmation explicite propre.
- Élévation réservée à l’auditeur, limitée à l’opération cataloguée ; aucun identifiant administrateur conservé ni processus privilégié volontairement maintenu après l’opération.
- Purge déclenchée par le dirigeant avec nouvelle saisie de son code et confirmation exacte du dossier et des supports. L’auditeur seul ne peut pas la déclencher.
- Journaliser décisions, refus, blocages, confirmations, révocations et usages des autorisations, sans secrets en clair.
- Audit isolé d’Internet ; une procédure opérateur extérieure ne déclenche pas une connexion de l’application pendant la mission.

### 25.2 Décisions A1 à A7

| Réf. | Événement | Effet confirmé |
|---|---|---|
| A1 | Expiration code auditeur | Bloquer toute nouvelle opération ; laisser finir une collecte lecture seule déjà autorisée dans ses bornes ; renouvellement dirigeant requis |
| A2 | Retrait délégation | Révoquer code et confirmations en attente, bloquer les nouveaux lancements, conserver l’état et verrouiller la session auditeur |
| A3 | 10 minutes d’inactivité | Verrouiller l’interface ; les événements automatiques ne remettent pas le compteur à zéro ; collecte autorisée déjà lancée terminable |
| A4 | Déverrouillage dirigeant | Ne renouvelle pas une délégation expirée/révoquée ; contrôles indépendants |
| A5 | Élévation | Privilège limité à l’opération ; ni identifiants conservés ni processus privilégié maintenu après usage |
| A6 | Purge | Dirigeant uniquement, réauthentification fraîche et confirmation exacte du dossier/supports |
| A7 | Modification en cours affectée par expiration/révocation/verrouillage | Procédure d’arrêt sûr propre à l’action ; aucune interruption brutale ni rejeu automatique ; vérification et revue avant reprise |

### 25.3 Matrice d’autorité du bloc

| Opération | Dirigeant | Auditeur | Condition |
|---|---|---|---|
| Générer/renouveler code auditeur | Oui | Non | Authentification dirigeant valide ; ancien code invalidé |
| Révoquer délégation | Oui | Non | Révocation persistée, confirmations invalidées |
| Déverrouiller session | Oui | Non seul | Code dirigeant valide ; délégation recontrôlée séparément |
| Collecte d’audit cataloguée | Pas par le seul rôle dirigeant | Oui | Session ouverte, délégation valide, état/périmètre/outil autorisés |
| Demander élévation | Non | Oui | Opération cataloguée nécessitant ce droit et confirmation spécifique |
| Exécuter correction | Pas d’autorisation implicite par ce bloc | Selon catalogue de remédiations | Confirmation exacte et contrat de correction à définir au bloc 3 |
| Purger | Oui | Non | Nouvelle saisie code, dossier et supports explicitement confirmés, politique de rétention applicable |
| Réinitialiser code dirigeant | Via autorisation signée | Non | Identité vérifiée hors application par l’opérateur ; jeton local vérifié |
| Autoriser une opération | Jamais Alfred | Jamais par seule sortie IA | Contrôleur indépendant et droits effectifs |

Cette matrice ne remplace pas les règles propres à l’export, au suivi ou à la validation métier du rapport. Une entrée non définie pour une opération et un état est refusée par défaut, sans prétendre que l’opération est définitivement exclue du produit.

### 25.4 Modèle minimal

```text
Credential:
  credential_id, actor_id, role, audit_id
  verifier, consecutive_failures, blocked, revoked
  issued_at, expires_at, generation

Session:
  session_id, actor_id, audit_id, locked
  last_user_activity_monotonic, boot_id
  delegation_generation

Approval:
  approval_id, actor_id, audit_id
  operation_id, operation_version, target_ids
  canonical_parameters_hash, credential_generation
  issued_at, expires_at, consumed

AuthorizationEvent:
  event_id, sequence, source_time, time_confidence
  actor_id, role, audit_id, session_id
  operation_id, target_ids, decision, reason
```

Un recul d’horloge ne prolonge jamais silencieusement une délégation : si son expiration ne peut pas être évaluée avec suffisamment de certitude, bloquer les nouveaux lancements et demander régularisation au dirigeant. Ce garde-fou est une traduction technique, non une nouvelle modification du seuil temporel 5/15 minutes.

### 25.5 Authentification et verrouillage

```text
FUNCTION AuthenticateCredential(credential_id, supplied_code):
  LOCK CredentialRecord(credential_id)
  TRY:
    credential = LoadCredential(credential_id)
    IF credential IS MISSING OR credential.blocked OR credential.revoked THEN
      RETURN JournalAndDeny("CREDENTIAL_UNAVAILABLE")
    ENDIF
    IF CredentialExpiredOrExpiryUnverifiable(credential) THEN
      RETURN JournalAndDeny("CREDENTIAL_EXPIRED_OR_TIME_UNCERTAIN")
    ENDIF
    IF NOT VerifySecretAgainstProtectedVerifier(supplied_code, credential.verifier) THEN
      credential.consecutive_failures += 1
      IF credential.consecutive_failures >= 3 THEN
        credential.blocked = TRUE
      ENDIF
      CALL PersistCredentialAtomically(credential)
      RETURN JournalAndDeny("INVALID_CODE")
    ENDIF
    credential.consecutive_failures = 0
    CALL PersistCredentialAtomically(credential)
    RETURN AuthenticatedActor(credential.actor_id, credential.role)
  FINALLY:
    CALL ClearTransientSecretBuffersAsSupported(supplied_code)
    UNLOCK CredentialRecord(credential_id)
END FUNCTION

FUNCTION EnforceInactivityLock(session):
  IF MonotonicNow() - session.last_user_activity_monotonic >= 10 MINUTES THEN
    CALL LockSessionAndInvalidatePendingApprovals(session, "INACTIVITY")
    CALL HandleRunningOperationsAfterAuthorizationLoss(session, "SESSION_LOCKED")
  ENDIF
END FUNCTION

FUNCTION UnlockSession(session, director_credential, supplied_code):
  actor = AuthenticateCredential(director_credential, supplied_code)
  REQUIRE actor.role == DIRECTOR
  REQUIRE actor.authorized_client_id == ClientOfAudit(session.audit_id)
  session.locked = FALSE
  session.last_user_activity_monotonic = MonotonicNow()
  CALL PersistAndJournalSessionUnlock(session, actor)
  IF NOT AuditorDelegationValidForSession(session) THEN
    RETURN UnlockedButAuditActionsBlocked("DELEGATION_RENEWAL_REQUIRED")
  ENDIF
  RETURN Unlocked()
END FUNCTION
```

Seuls les événements utilisateur reconnus mettent à jour l’activité ; progression de collecte, journalisation et sortie IA ne la prolongent pas.

### 25.6 Expiration, révocation et opérations en cours

```text
FUNCTION RevokeAuditorDelegation(audit_id, director_authorization):
  REQUIRE ValidDirectorAuthorizationForAudit(director_authorization, audit_id)
  ATOMIC:
    CALL RevokeCurrentAuditorCredential(audit_id)
    CALL IncrementDelegationGeneration(audit_id)
    CALL InvalidatePendingApprovals(audit_id)
    CALL LockAuditorSessions(audit_id)
    CALL PersistRevocationAndJournal(audit_id)
  END ATOMIC
  CALL HandleRunningOperationsAfterAuthorizationLoss(audit_id, "REVOKED")
END FUNCTION

FUNCTION HandleRunningOperationsAfterAuthorizationLoss(target, reason):
  CALL DenyNewOperationStarts(target)
  FOR EACH operation IN RunningOperations(target):
    IF operation.class == READ_ONLY THEN
      CALL PermitCompletionWithinOriginalScopeTimeoutAndOutputLimits(operation)
      CALL PersistResultWithoutUnlockingSession(operation)
    ELSE
      CALL EnterOperationSpecificSafeStop(operation, reason)
      CALL VerifyPostInterruptionState(operation)
      CALL MarkHumanReviewRequired(operation)
      CALL ProhibitAutomaticReplay(operation)
    ENDIF
  END FOR
END FUNCTION
```

Terminer une collecte ne permet pas d’enchaîner automatiquement un nouveau contrôle. Une correction dépourvue de contrat d’arrêt sûr qualifié n’est pas rendue exécutable par une fonction générique.

### 25.7 Contrôle obligatoire avant chaque lancement

```text
FUNCTION AuthorizeOperation(context, session, operation, target, parameters):
  REQUIRE AuditKeyPresent(context)
  REQUIRE ProductIntegrityVerified(context)
  CALL EnforceInactivityLock(session)
  IF session.locked THEN
    RETURN JournalAndDeny("SESSION_LOCKED")
  ENDIF
  IF NOT ActorCredentialValid(session.actor) THEN
    RETURN JournalAndDeny("CREDENTIAL_INVALID")
  ENDIF
  IF session.actor.role == AUDITOR AND NOT AuditorDelegationValid(context, session.actor) THEN
    RETURN JournalAndDeny("DELEGATION_INVALID")
  ENDIF
  IF NOT PermissionMatrixAllows(session.actor.role, context.state, operation.id) THEN
    RETURN JournalAndDeny("ROLE_OR_STATE_DENIED")
  ENDIF
  IF NOT ScopeAllows(context, operation, target) THEN
    RETURN JournalAndDeny("OUT_OF_SCOPE")
  ENDIF
  IF operation.requires_confirmation AND NOT ExactUnconsumedApprovalValid(
      session.actor, context.audit_id, operation.id, operation.version, target, parameters) THEN
    RETURN PendingConfirmation()
  ENDIF
  RETURN JournalAndAllow()
END FUNCTION
```

Raccordement : contrôle dans ValidateIntent puis revalidation immédiatement avant l’exécution. Le passage validation → consommation d’une confirmation → lancement est synchronisé avec révocation/expiration ; si les droits ont changé, le lancement est refusé. Une confirmation à usage unique ne couvre pas deux lancements.

### 25.8 Élévation et purge

```text
FUNCTION RunElevatedCataloguedOperation(context, session, operation, target, parameters):
  REQUIRE session.actor.role == AUDITOR
  REQUIRE operation.requires_elevation
  REQUIRE AuthorizeOperation(context, session, operation, target, parameters) == ALLOWED
  privilege = RequestOSPrivilegeForThisOperationWithoutStoringCredentials(operation)
  IF privilege.status != GRANTED THEN
    CALL RecordPartialCoverageAndElevationRefusal(context, operation)
    RETURN Denied("ELEVATION_REFUSED")
  ENDIF
  TRY:
    RETURN ExecuteBoundedCataloguedOperation(operation, target, parameters, privilege)
  FINALLY:
    CALL ReleasePrivilegeAndTerminatePrivilegedHelperWhenSafe(privilege)
    CALL IncludeElevationOutcomeInReport(context, operation)
END FUNCTION

FUNCTION AuthorizePurge(context, session, director_code, exact_targets):
  REQUIRE AuthenticateFreshDirectorForAudit(context, director_code)
  REQUIRE RetentionAndPurgePolicyAllows(context, exact_targets)
  REQUIRE ExplicitExactPurgeConfirmation(context.audit_id, exact_targets)
  CALL JournalPurgeAuthorizationWithoutSecrets(context, exact_targets)
  RETURN SingleUsePurgeApproval(context.audit_id, exact_targets)
END FUNCTION
```

La purge et l’élévation ne confèrent aucun droit d’exécution libre. Le détail de chaque correction reste au catalogue de remédiations.

### 25.9 Code dirigeant bloqué — décision confirmée

Après vérification de l’identité du dirigeant par l’organisation opératrice, remise d’une autorisation de réinitialisation signée, à usage unique, liée au client et à la clé. L’application la vérifie localement puis permet un nouveau code et invalide l’ancien. Cette procédure est distincte de la récupération chiffrée par la clé B et ne donne aucun pouvoir de déchiffrement à l’opérateur.

```text
FUNCTION ResetBlockedDirectorCode(runtime, signed_authorization, new_code):
  token = VerifyResetAuthorizationSignature(signed_authorization, runtime.trusted_reset_keys)
  REQUIRE token.purpose == "RESET_DIRECTOR_CODE"
  REQUIRE token.client_id == runtime.client_id
  REQUIRE token.audit_key_id == runtime.audit_key_id
  REQUIRE TokenValidityVerifiableAndCurrent(token)
  REQUIRE NOT ResetAuthorizationConsumed(token.authorization_id)
  REQUIRE NewCodeConformsToConfiguredCredentialPolicy(new_code)
  ATOMIC:
    CALL MarkResetAuthorizationConsumed(token.authorization_id)
    CALL ReplaceDirectorCredentialWithProtectedVerifier(new_code)
    CALL InvalidateOldDirectorCredentialAndItsPendingApprovals()
    CALL JournalDirectorResetWithoutSecret(token.authorization_id)
  END ATOMIC
  CALL ClearTransientSecretBuffersAsSupported(new_code)
  RETURN ResetCompletedWithoutDecryptingAuditData()
END FUNCTION
```

La vérification de signature ne remplace pas les facteurs nécessaires au déchiffrement du dossier. Le registre de consommation doit résister aux restaurations/rejeux dans le périmètre matériel retenu ; sa qualification est un travail technique obligatoire. La référence DocuSign peut servir à la vérification d’identité mais n’est pas recyclée comme secret utilisateur.

### 25.10 Tests d’acceptation du bloc

| Test | Attendu |
|---|---|
| Troisième code erroné puis redémarrage | Code reste bloqué |
| Code expiré, session ouverte | Aucun nouveau lancement |
| Révocation pendant collecte | Résultat borné conservé, aucun enchaînement |
| Inactivité pendant collecte | Interface verrouillée ; collecte seule terminable |
| Déverrouillage avec délégation expirée | Déverrouillage réussi, opérations auditeur toujours bloquées |
| Révocation entre validation et lancement | Lancement refusé |
| Changement de cible/paramètres après confirmation | Nouvelle confirmation requise |
| Purge par auditeur seul | Refus |
| Purge sans nouvelle saisie dirigeant | Refus |
| Refus élévation OS | Contrôle dégradé, audit restant poursuivable |
| Correction en cours et verrouillage | Arrêt sûr, vérification, revue, aucun rejeu |
| Jeton de reset pour autre client/clé | Refus |
| Jeton de reset expiré ou déjà consommé | Refus |
| Reset code sans facteur de déchiffrement | Aucun contournement de la protection des données |

Ces tests sont à implémenter/exécuter ; ils ne sont pas annoncés comme réussis.

## Statut et suite

Bloc 1 clos sur les décisions fonctionnelles. Les mécanismes cryptographiques, la persistance anti-rejeu et les helpers doivent être qualifiés lors de l’implémentation. Ils ne rouvrent pas les arbitrages A1–A7.

Bloc suivant : catalogue de commandes. Son périmètre fonctionnel (socle réseau et 50 contrôles R/H) est déjà validé ; le travail porte sur les fiches techniques exactes et leur raccordement, sans nouvelle extension fonctionnelle.
