/**
 * Traduction des codes d'erreur stables renvoyés par le backend en messages lisibles.
 *
 * Aucun `Debug` Rust n'est affiché à l'utilisateur ; un code inconnu reste visible entre
 * parenthèses pour le support.
 */

import { getLanguage } from "./i18n";

interface LocalizedMessage {
  readonly fr: string;
  readonly en: string;
}

const MESSAGES: Record<string, LocalizedMessage> = {
  INVALID_CIDR: {
    fr: "Format de plage réseau invalide. Utilisez par exemple 192.168.1.0/24.",
    en: "Invalid network range format. Use e.g. 192.168.1.0/24."
  },
  CIDR_NOT_PRIVATE: {
    fr: "La plage réseau doit être privée (RFC1918) ou de lien local.",
    en: "The network range must be private (RFC1918) or link-local."
  },
  TARGET_LIST_NO_DECLARED_SCOPE: {
    fr: "Déclarez au moins une plage réseau privée (D03) avant d'importer ou de lancer le scan.",
    en: "Declare at least one private network range (D03) before importing or scanning."
  },
  TARGET_LIST_EMPTY: {
    fr: "La liste de cibles est vide.",
    en: "The target list is empty."
  },
  TARGET_LIST_TOO_LARGE: {
    fr: "La liste de cibles dépasse la taille autorisée.",
    en: "The target list exceeds the allowed size."
  },
  TARGET_LIST_OUT_OF_SCOPE: {
    fr: "Une cible est hors des plages réseau déclarées.",
    en: "A target is outside the declared network ranges."
  },
  STAGE5_SCOPE_CIDR_INVALID: {
    fr: "La liste de plages réseau est vide, dépasse 16 entrées ou contient une plage non privée.",
    en: "The network range list is empty, exceeds 16 entries, or contains a non-private range."
  },
  STAGE5_CONTRADICTORY_OR_UNAUTHORIZED_SCOPE: {
    fr: "Le périmètre contient une contradiction ou un BYOD non autorisé.",
    en: "The scope contains a contradiction or unauthorized BYOD."
  },
  STAGE5_PRECONDITION_MISSING: {
    fr: "Une déclaration préalable est manquante ou non vérifiée.",
    en: "A prerequisite declaration is missing or unverified."
  },
  STAGE5_UNAUTHORIZED_ACTOR: {
    fr: "Le rôle courant n'est pas autorisé à effectuer cette déclaration.",
    en: "The current role is not allowed to perform this declaration."
  },
  STAGE5_SESSION_LOCKED_INACTIVITY: {
    fr: "La session est verrouillée après 10 minutes d'inactivité. Déverrouillez-la avec le code dirigeant.",
    en: "The session is locked after 10 minutes of inactivity. Unlock it with the director code."
  },
  STAGE6_LAUNCH_GUARD_FAILED: {
    fr: "Le contrôle de périmètre réseau a échoué : réseau non privé, interface ambiguë ou périmètre obsolète.",
    en: "Network scope check failed: non-private network, ambiguous interface, or stale scope."
  },
  STAGE6_UNAUTHORIZED_ACTOR: {
    fr: "Seul l'auditeur authentifié peut lancer cette opération réseau.",
    en: "Only the authenticated auditor can run this network operation."
  },
  STAGE6_RECONCILIATION_REQUIRED: {
    fr: "Une opération incertaine doit être réconciliée avant de poursuivre.",
    en: "An uncertain operation must be reconciled before continuing."
  },
  KEY_PASSPHRASE_REQUIRED: {
    fr: "La phrase de passe de la Clé A est requise pour créer ou ouvrir une mission en production.",
    en: "The Key A passphrase is required to create or open a production mission."
  },
  KEY_PASSPHRASE_PURPOSE_REQUIRED: {
    fr: "La fenêtre sécurisée n'a pas reçu une demande de phrase de passe Clé A.",
    en: "The secure window did not receive a Key A passphrase request."
  },
  KEY_PASSPHRASE_INVALID: {
    fr: "La phrase de passe de la Clé A est invalide ou trop faible.",
    en: "The Key A passphrase is invalid or too weak."
  },
  WRONG_PASSPHRASE: {
    fr: "Phrase de passe incorrecte.",
    en: "Incorrect passphrase."
  },
  WEAK_PASSPHRASE: {
    fr: "La phrase de passe est trop faible.",
    en: "The passphrase is too weak."
  },
  VOLUME_RECOVERY_NOT_CONFIRMED: {
    fr: "Le code de récupération du volume doit être sauvegardé et confirmé avant l'activation.",
    en: "The volume recovery code must be saved and confirmed before activation."
  },
  RECONCILIATION_REQUIRED: {
    fr: "Une opération incertaine doit être réconciliée avant de poursuivre.",
    en: "An uncertain operation must be reconciled before continuing."
  },
  DIRECTOR_CODE_TOO_SHORT: {
    fr: "Le code dirigeant est trop court.",
    en: "The director code is too short."
  },
  DIRECTOR_CODE_TOO_WEAK: {
    fr: "Le code dirigeant est trop faible.",
    en: "The director code is too weak."
  },
  DIRECTORS_CODE_REPLAYED: {
    fr: "Le code dirigeant a déjà été utilisé pour cette opération.",
    en: "The director code was already used for this operation."
  },
  DIRECTOR_CODE_REPLAYED: {
    fr: "Le code dirigeant a déjà été utilisé pour cette opération.",
    en: "The director code was already used for this operation."
  },
  UNAUTHORIZED: {
    fr: "Action non autorisée pour la session courante.",
    en: "Action not authorized for the current session."
  },
  ACTIVATION_INPUT_REQUIRED: {
    fr: "Une saisie de l'Envelope ID est requise pour poursuivre l'activation.",
    en: "An Envelope ID entry is required to continue activation."
  },
  ACTIVATION_CANCELLED: {
    fr: "Activation annulée.",
    en: "Activation cancelled."
  },
  TARGET_OBSERVATION_REQUIRES_REAL: {
    fr: "L'observation des voisins exige le mode réseau réel.",
    en: "Neighbour observation requires the real network mode."
  },
  NETWORK_PLAN_NOT_APPROVED: {
    fr: "Approuvez d'abord le plan de découverte réseau.",
    en: "Approve the network discovery plan first."
  },
  NETWORK_PLAN_STALE: {
    fr: "Le plan réseau est obsolète : la liste de cibles ou le périmètre a changé.",
    en: "The network plan is stale: the target list or scope changed."
  },
  NETWORK_MODE_SIMULATED_IN_PRODUCTION: {
    fr: "Le mode réseau simulé est refusé en production.",
    en: "Simulated network mode is refused in production."
  },
  BACKUP_B_SIMULATED_PRODUCTION: {
    fr: "Une mission de production refuse la sauvegarde simulée. Aucune clôture n'est possible sans sauvegarde réelle vérifiée.",
    en: "A production mission refuses a simulated backup. Closure requires a verified real backup."
  },
  BACKUP_B_REAL_TEST_ONLY: {
    fr: "La sauvegarde réelle de test n'est autorisée qu'en environnement TEST.",
    en: "The real laboratory backup is allowed only in TEST."
  },
  TARGET_BUILD_REQUIRED: {
    fr: "La version exacte du système cible est requise en production.",
    en: "The exact target OS build is required in production."
  },
  R20_APPROVAL_PENDING: {
    fr: "Un accord R20 est déjà en attente pour cette cible.",
    en: "An R20 approval is already pending for this target."
  },
  R20_APPROVAL_UNKNOWN: {
    fr: "Accord R20 inconnu. Demandez un nouvel accord explicite.",
    en: "Unknown R20 approval. Request a new explicit approval."
  },
  R20_APPROVAL_CONSUMED: {
    fr: "Cet accord R20 a déjà été consommé : un nouvel accord est obligatoire.",
    en: "This R20 approval was already consumed: a new approval is required."
  },
  R20_APPROVAL_STALE: {
    fr: "L'accord R20 est obsolète : le périmètre a changé. Demandez un nouvel accord.",
    en: "The R20 approval is stale: the scope changed. Request a new approval."
  },
  R20_APPROVAL_ID_EXHAUSTED: {
    fr: "Impossible de créer un nouvel accord R20.",
    en: "Unable to create a new R20 approval."
  },
  TARGET_EXCLUDED: {
    fr: "Cette cible est exclue du périmètre.",
    en: "This target is excluded from the scope."
  },
  TARGET_NOT_DECLARED: {
    fr: "Cette cible n'est pas déclarée dans la liste de cibles.",
    en: "This target is not declared in the target list."
  },
  INVALID_TARGET_ADDRESS: {
    fr: "Adresse IPv4 cible invalide.",
    en: "Invalid target IPv4 address."
  },
  NETWORK_REAL_REQUIRED: {
    fr: "Cette opération exige le mode réseau réel.",
    en: "This operation requires real network mode."
  },
  MISSION_SAFE_PAUSED: {
    fr: "La mission est en pause sûre. Reprenez-la avant toute autre action.",
    en: "The mission is safely paused. Resume it before any other action."
  },
  INTEGRITY_OR_STORAGE_FAILURE: {
    fr: "Le contrôle d'intégrité du stockage a échoué.",
    en: "Storage integrity check failed."
  },
  INVALID_SECRET_HANDLE: {
    fr: "La saisie sécurisée a expiré ou n'est plus valide. Réessayez.",
    en: "The secure entry expired or is no longer valid. Try again."
  }
};

function localized(message: LocalizedMessage): string {
  return getLanguage() === "en" ? message.en : message.fr;
}

function extractLegacyCode(raw: string): string {
  const workflow = raw.match(/^Workflow\("([^"]+)"\)$/);
  if (workflow) return workflow[1] ?? raw;
  const unresolved = raw.match(/^PolicyUnresolved\(([^)]+)\)$/);
  if (unresolved) return `POLICY_UNRESOLVED:${unresolved[1] ?? "UNKNOWN"}`;
  return raw;
}

/** Formats any backend or transport error for display. */
export function formatError(error: unknown): string {
  const raw = String(error).trim();
  const code = extractLegacyCode(raw);
  const exact = MESSAGES[code];
  if (exact) return localized(exact);
  if (code.startsWith("POLICY_UNRESOLVED:")) {
    const param = code.slice("POLICY_UNRESOLVED:".length);
    return getLanguage() === "en"
      ? `The policy parameter "${param}" is not resolved in production.`
      : `Le paramètre de politique « ${param} » n'est pas résolu en production.`;
  }
  if (code.startsWith("CAPABILITY_UNAVAILABLE:")) {
    const reason = code.slice("CAPABILITY_UNAVAILABLE:".length);
    return getLanguage() === "en"
      ? `This capability is unavailable on this platform (reason ${reason}).`
      : `Cette capacité n'est pas disponible sur cette plateforme (motif ${reason}).`;
  }
  return getLanguage() === "en"
    ? `The operation was refused (code: ${code || "UNKNOWN"}).`
    : `L'opération a été refusée (code : ${code || "UNKNOWN"}).`;
}
