/**
 * Miroir TypeScript de `AAK-ORDER-V2`.
 *
 * L'autorité reste Rust : ce module ne valide pas la commande, ne déchiffre rien et ne décide
 * aucune autorisation. Il sert uniquement à typer l'affichage et à normaliser l'Envelope ID
 * pour la comparaison visuelle. Les valeurs sont toujours rendues comme du texte.
 */

export type DirectorRole = "GERANT" | "PRESIDENT" | "DIRECTEUR_GENERAL" | "AUTRE";
export type ItManagement = "INTERNE" | "PRESTATAIRE" | "MIXTE" | "AUCUNE";
export type PerceivedRiskLevel = "FAIBLE" | "MODERE" | "ELEVE" | "TRES_ELEVE" | "NE_SAIT_PAS";

export interface OrderV2Block {
  reference: string;
  envelopeIdExpected: string;
  contractSignedAt: string;
  termsVersion: string;
  termsAcceptedAt: string;
}

export interface CompanyV2Block {
  legalName: string;
  siret: string;
  sector: string;
}

export interface DirectorV2Block {
  firstName: string;
  lastName: string;
  role: DirectorRole;
  roleOther: string | null;
  email: string;
  phone: string | null;
}

export interface SiteV2Block {
  name: string;
  city: string;
}

export interface OrganisationV2Block {
  employees: number;
  sites: readonly SiteV2Block[];
}

export interface ItV2Block {
  estimatedWorkstations: number | null;
  management: ItManagement;
}

export interface PerceivedRiskV2Block {
  level: PerceivedRiskLevel;
  note: string | null;
}

export interface OfferV2Block {
  product: string;
  licenseDays: number;
}

export interface OrderV2 {
  schema: "AAK-ORDER-V2";
  preparedAt: string;
  order: OrderV2Block;
  company: CompanyV2Block;
  director: DirectorV2Block;
  organisation: OrganisationV2Block;
  it: ItV2Block;
  activity: string;
  perceivedRisk: PerceivedRiskV2Block;
  offer: OfferV2Block;
}

/** Normalisation d'affichage identique à la règle AAK : espaces ASCII extérieurs + minuscules. */
export function normalizeEnvelopeId(value: string): string {
  return value.replace(/^ +| +$/g, "").toLowerCase();
}

/** Récapitulatif minimal pour l'écran « Votre commande » et le rapport. */
export interface OrderV2Recap {
  readonly reference: string;
  readonly legalName: string;
  readonly siret: string;
  readonly sector: string;
  readonly directorName: string;
  readonly sites: readonly SiteV2Block[];
  readonly activity: string;
  readonly perceivedRisk: PerceivedRiskLevel;
  readonly product: string;
  readonly licenseDays: number;
}

export function orderV2Recap(order: OrderV2): OrderV2Recap {
  return {
    reference: order.order.reference,
    legalName: order.company.legalName,
    siret: order.company.siret,
    sector: order.company.sector,
    directorName: `${order.director.firstName} ${order.director.lastName}`.trim(),
    sites: order.organisation.sites,
    activity: order.activity,
    perceivedRisk: order.perceivedRisk.level,
    product: order.offer.product,
    licenseDays: order.offer.licenseDays
  };
}
