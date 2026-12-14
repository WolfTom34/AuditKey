/** Textes explicatifs d'Alfred, sans verdict, score, autorisation ni mutation. */

import { h } from "../dom";
import type { ScreenId } from "../shell";

export function alfredText(screen: ScreenId, state: string | null): Node {
  switch (screen) {
    case "activation":
      return h(
        "p",
        {},
        "L'Envelope ID relie la clé au contrat. Il n'authentifie pas personnellement le dirigeant et ne sert jamais de clé de déchiffrement."
      );
    case "entreprise":
      return h(
        "p",
        {},
        "Les informations viennent de la commande V2 et sont en lecture seule. Elles ne modifient aucun verdict."
      );
    case "auditeur":
      return h(
        "p",
        {},
        "D02, D04, D05, D06 et D07 suivent l'ordre strict. Les codes passent par la fenêtre sécurisée, jamais par la page."
      );
    case "login":
      return h(
        "p",
        {},
        "Le code auditeur ouvre une session de 72 h. Il ne déverrouille pas le verrou d'inactivité de 10 minutes."
      );
    case "declaration":
      return h(
        "p",
        {},
        "D03 fige le périmètre. Le BYOD est exclu par défaut et une observation ne crée aucune inclusion automatique."
      );
    case "scan":
      return h(
        "p",
        {},
        "Aucun paquet actif avant l'approbation du plan de découverte. R20 reste une sonde active séparée."
      );
    case "carte":
      return h(
        "p",
        {},
        "La carte compare le déclaré et l'observé. Une observation ne crée aucune inclusion automatique."
      );
    case "securite":
      return h(
        "p",
        {},
        "Les constats réseau sont en lecture seule. Les corrections passent par les décisions et les EC qualifiées."
      );
    case "postes":
      return h(
        "p",
        {},
        "Chaque poste est audité localement, l'un après l'autre. La clé ne réalise aucun audit distant."
      );
    case "poste":
      return h(
        "p",
        {},
        "La baseline initiale n'est jamais écrasée. Les décisions sont tracées et les EC restent en quatre étapes."
      );
    case "remediation":
      return h(
        "p",
        {},
        "Une EC se propose, s'approuve, s'exécute puis se vérifie par relecture indépendante. Le rollback est disponible après application."
      );
    case "cloture":
      return h(
        "p",
        {},
        "La clôture exige la couverture, les gates et une validation dirigeant. La date du prochain audit sera enregistrée dans le registre v3."
      );
    case "rapport":
      return h(
        "p",
        {},
        "Le rapport contient neuf sections publiques. L'annexe interne reste dans U11, sans PDF clair ni impression navigateur."
      );
    case "suivi":
      return h(
        "p",
        {},
        "Le suivi affiche la licence, la séquence et la date du prochain audit. Un audit en retard est signalé sans prolonger la licence."
      );
    case "nouvelAudit":
      return h(
        "p",
        {},
        "Un nouvel audit exige l'audit précédent clôturé, une licence ACTIVE et la séquence suivante. Le rescan comparatif apparaîtra dans la carte après le scan."
      );
    case "expired":
      return h(
        "p",
        {},
        "La licence est expirée ou le temps n'est pas qualifié. Aucun nouvel audit ne peut démarrer ; l'audit existant reste consultable."
      );
    case "missions":
      return h(
        "p",
        {},
        "Le registre affiche un statut non autoritaire. La licence et le snapshot de mission font foi."
      );
    default:
      return h(
        "p",
        {},
        state
          ? "Vérifiez le récapitulatif de la commande et l'état de la licence. Aucun code ni secret n'est affiché ici."
          : "Aucune licence n'est encore enregistrée. L'activation de la clé démarrera la licence de 365 jours."
      );
  }
}
