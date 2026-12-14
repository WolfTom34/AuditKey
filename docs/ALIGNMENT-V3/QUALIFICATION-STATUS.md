# Statut de qualification EC — Q4

Statut : arrêté au 14 décembre 2026.
Référence : `QUALIFICATION-PROTOCOL.md`, `DECISIONS-D16.md`, `docs/RELEASE-EVIDENCE.md` §6.

## Résultat

**Aucune action n'est qualifiée `TESTED_ON_IDENTIFIED_CONFIG`.** Toutes restent
`IMPLEMENTED_UNTESTED` : la campagne Q3 n'a produit qu'un pré-état macOS, pas les cinq
contrôles requis.

| Élément | Résultat |
|---|---|
| Mac de référence | macOS 27.2.1 `26B131`, `Mac15,6` |
| Pré-état macOS | Exécuté en lecture seule sur 11 actions (rafraîchi le 14 décembre 2026) |
| Preuve | `reports/qualification/macos/pre-state-2026-12-14.jsonl` (SHA-256 `5521acc4…`) |
| `apply` macOS | **Non exécuté** — Mac de travail non jetable ; aucun VM/outil de virtualisation |
| Windows 26H2 `26300.9974` | **Non disponible** — aucune VM x64 |
| Paquets REM07/REM22 | **Absents** — aucun `ec-packages/catalog.json` |
| Manifeste `qualification/macos.json` | **Aucun** — liste compilée vide |
| Actions qualifiées | **0 / 17** |
| `C_lab` | `9c01547` — `check-release=OK`, binaires non signés |

## Pré-état macOS observé

| Action | État |
|---|---|
| REM01 pare-feu | activé |
| REM03 verrouillage session | non configuré |
| REM04 compte invité | désactivé |
| REM05 partage d’écran | actif |
| REM11 admin local | compte actif admin |
| REM12 partage SMB | partage de test absent |
| REM14 SNMP | inactif |
| REM14 imprimante | CUPS actif |
| REM16 signature SMB | non configurée |
| REM20 extension Chrome | extension de test absente |
| REM21 Time Machine | aucune destination |

## Pourquoi aucun statut n'a changé

Le protocole exige, par action :

1. pré-état lisible ;
2. exécution avec approbation unique ;
3. relecture indépendante ;
4. rollback vérifié ou non promis ;
5. refus.

Le pré-état seul ne satisfait que le contrôle 1. Basculer un statut maintenant serait un faux
verdict et empêcherait le runtime de refuser l'action non qualifiée.

## Conditions pour reprendre Q3/Q4

- VM macOS jetable ou second Mac `26B131` (aucun outillage VM installé sur le poste de travail) ;
- machine ou VM Windows 26H2 `26300.9974` ;
- paquets signés REM07/REM22 + catalogue `ec-packages` ;
- partage de test REM12, extension réelle REM20, volume REM21 ;
- exécution des cinq contrôles et enregistrement des preuves avec
  `scripts/ec-qualification.py record <os> <REMxx> ...` ;
- génération du manifeste avec `scripts/ec-qualification.py manifest <os>` ;
- `scripts/check-ec-qualification.sh <fichier>` doit retourner `OK`.

Séquence D16 : gel de la source, build `C_lab` (`9c01547`, vérifié), E5 sur machines de
référence, génération du manifeste, build `C_rel`, puis R6. `C_lab` et `C_rel` partagent le
même commit ; seul le manifeste compilé diffère. Préflight détaillé :
`reports/qualification/E5-READINESS.md`.

Tant que ces conditions ne sont pas remplies, les actions restent bloquées en PRODUCTION par
`EC_UNQUALIFIED_IN_PRODUCTION`.

## Q4 — audits Security et Review

Les deux audits ont été exécutés. Ils confirment **0 action qualifiée** et listent des
réserves qui interdisent une clôture PRODUCTION.

### Lots E1–E4

| Lot | État |
|---|---|
| E1 — qualification compilée, snapshot v12 | **Implémenté** : `crates/aak-ports/build.rs` valide le manifeste et compile la liste ; plus de clé |
| E2 — probes M2 navigateurs | **Implémenté** (HKLM/HKCU + managed prefs, write re-check) |
| E3 — rollback `StartType` REM14/REM17 | **Implémenté** Windows + launchd macOS |
| E4a — élévation Windows | **Implémenté** : détection et blocage `EC_ELEVATION_REQUIRED` |
| E4a — helper macOS | **Implémenté** : helper `aak-ec-helper`, socket 0600, pair signé (D17), approbation liée cible/pré-état, scripts fixes |
| E4b — intention / `COMMIT_UNKNOWN` | **Implémenté** : intention de dispatch, erreurs après effet → `ReconciliationRequired` |

### Réserves restantes

| Réserve | État |
|---|---|
| Qualification non protégée | **Corrigé (D16)** : liste compilée dans le binaire signé, digest v12, helper aligné |
| M2 politique centrale | Navigateurs couverts ; autres actions encore attestatives |
| Fidélité de rollback | REM12/REM16/REM14/REM17 corrigés ; cas exotiques à qualifier |
| Pré-état privilégié | Windows REM05 fail-closed ; helper macOS livré pour les lectures/écritures |
| Helper macOS | **Livré** : token hors `argv`, socket `chown`, peer UID + code signature (D17), approbation liée cible/pré-état, anti-rejeu, staging REM07/22 (D18), liste compilée ; tests positifs signés à faire avec les certificats |
| Secrets IPC | `Debug` redigé ; sérialisation IPC non zeroizée |

### Bloquants sécurité avant R6

L’audit Security du helper macOS (8 décembre 2026) a confirmé que la liste compilée ne peut
pas être contournée par un fichier runtime. D17 a soldé la liaison approbation/helper et
l’authentification du processus appelant ; il reste une validation dépendante des certificats :

| Bloquant | État |
|---|---|
| Provenance des paquets REM07/REM22 | **Soldé (D18)** : signataire obligatoire dans le catalogue, staging root/admin, hash et signature sur la copie, installation de la copie. |
| Tests positifs signés | L’authentification du pair, la signature du helper, la notarisation et un paquet signé doivent être vérifiés sur une app et un helper signés Developer ID avant R6. |

E5 peut se dérouler en laboratoire (`C_lab`, profil `LabUnqualified`). Les tests positifs
signés restent à rejouer avec les certificats avant R6. Le ré-audit Security du 9 décembre a
confirmé la fermeture de la liaison approbation/helper, de l’authentification du pair par
audit token et de la provenance des paquets ; il reste les tests positifs signés.

Ces réserves devront être soldées avant toute qualification PRODUCTION.
