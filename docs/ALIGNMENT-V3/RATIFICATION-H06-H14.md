# Ratification des hypothèses H-06, H-10, H-11, H-14

Statut : **ratifié pour l’ingénierie**, 11 décembre 2026.
Référence : `PRODUCTION-PLAN.md` PR0, `DECISIONS-D20-D28.md`, validation du plan consolidé
par le porteur produit (GO du 11 décembre 2026).

| Hypothèse | Décision ratifiée | Preuve dans le dépôt |
|---|---|---|
| **H-06** | Multi-missions **séquentielles** ; un seul orchestrateur actif ; le registre v3 porte la séquence et le lien `previousAuditId`. | `mission_registry.rs`, `open_mission`/`create_mission`, projection `suivi`/`nouvelAudit` |
| **H-10** | Split `aak-adapters-sim` / `aak-test-doubles` ; les doublures sont hors du graphe release. | `crates/aak-test-doubles`, `test-harness`, `check-production.sh` |
| **H-11** | Clé d’export **organisation V1** avec `K_export` ; rotation/délégation ultérieure. | `OrganizationKeyVault`, `K_export`, `SoftwareOrganizationSigningAuthority` |
| **H-14** | Profondeur `R01` : `NEGOTIATE`, `SESSION_SETUP` anonyme et `TREE_CONNECT IPC$` d’abord ; SRVSVC ensuite. | `network_real/smb2.rs`, tests SMB2 |

## Portée

- H-06, H-10, H-11 et H-14 ne sont plus des hypothèses ouvertes du plan de production.
- H-10 est effectivement livré par le split runtime/doublures ; H-11 reste une clé
  organisation V1 sans rotation automatisée ; H-14 reste borné à la session/tree tant que
  SRVSVC n’est pas livré.
- La qualification réelle de `R01` et des builds reste une preuve PR8/R6, pas une
  ratification de plan.

## Signatures

- Porteur produit : validation du plan consolidé, 11 décembre 2026.
- Ingénierie : consignation des preuves ci-dessus, 11 décembre 2026.
- Sécurité : revue des hypothèses intégrée à la revue finale ; signature formelle à
  apposer avant PR8.
