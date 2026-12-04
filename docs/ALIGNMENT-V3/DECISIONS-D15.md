# Décision D15 — Reclassement de REM23 en AM

Statut : **validée par le porteur produit le 4 décembre 2026**.
Portée : amendement de D14. Ne vaut pas qualification.

| Sujet | Décision |
|---|---|
| REM23 | Passe de EC à **AM guidée** |
| Cible | **17 EC / 10 AM / 0 HV1** |
| EC | REM01–REM07, REM09, REM11, REM12, REM14, REM16, REM17, REM19, REM20, REM21, REM22 |
| AM | REM08, REM10, REM13, REM15, REM18, **REM23**, REM24, REM25, REM26, REM27 |
| Classes | `REVERSIBLE` (13), `MAINTENANCE` (3 : REM07/21/22), `IRREVERSIBLE` (1 : REM09) |
| Manifeste | 158 entrées ; `EcRemediationId` couvre 17 actions |

Justification : il n'existe aucun adaptateur constructeur qualifié pour le firmware. Exécuter
un paquet constructeur générique serait une commande arbitraire (contraire à T6) et le risque
de brique ne peut pas être borné par le contrat EC actuel. macOS livre le firmware via les
mises à jour OS (REM07), pas via REM23.

Conséquences :

- `EcRemediationId` perd `Rem23FirmwareUpdate` ; les 17 autres bits restent inchangés.
- La 10e fiche AM du cockpit couvre firmware/BIOS/UEFI avec prérequis constructeur, alimentation,
  modèle exact et chemin de récupération.
- Une reclassification future vers EC exigerait un adaptateur par constructeur/modèle, un paquet
  signé et une preuve de laboratoire avec récupération.

Références : `DECISIONS-D14.md`, `REMEDIATION-CLASSIFICATION-V3.md`,
`docs/ACCEPTANCE-PRODUCTION.md`.
