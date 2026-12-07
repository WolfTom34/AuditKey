# Statut de qualification EC — Q4

Statut : arrêté au 7 décembre 2026.
Référence : `QUALIFICATION-PROTOCOL.md`, `docs/RELEASE-EVIDENCE.md` §6.

## Résultat

**Aucune action n'est qualifiée `TESTED_ON_IDENTIFIED_CONFIG`.** Toutes restent
`IMPLEMENTED_UNTESTED` : la campagne Q3 n'a produit qu'un pré-état macOS, pas les cinq
contrôles requis.

| Élément | Résultat |
|---|---|
| Mac de référence | macOS 27.2.1 `26B131`, `Mac15,6` |
| Pré-état macOS | Exécuté en lecture seule sur 11 actions |
| Preuve | `reports/qualification/macos/pre-state.jsonl` |
| `apply` macOS | **Non exécuté** — Mac de référence non jetable |
| Windows 26H2 `26300.9974` | **Non disponible** |
| Fichier `AAK_EC_QUALIFICATION_FILE` | **Aucun** |
| Actions qualifiées | **0 / 17** |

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

- VM macOS jetable ou second Mac `26B131` ;
- machine ou VM Windows 26H2 `26300.9974` ;
- paquets signés REM07/REM22 ;
- partage de test REM12, extension réelle REM20, volume REM21 ;
- exécution des cinq contrôles et génération du fichier de qualification par action ;
- `scripts/check-ec-qualification.sh <fichier>` doit retourner `OK`.

Tant que ces conditions ne sont pas remplies, les actions restent bloquées en PRODUCTION par
`EC_UNQUALIFIED_IN_PRODUCTION`.

## Q4 — audits Security et Review

Les deux audits ont été exécutés. Ils confirment **0 action qualifiée** et listent des
réserves qui interdisent une clôture PRODUCTION.

### Lots E1–E4

| Lot | État |
|---|---|
| E1 — clé dédiée, signature, snapshot v12 | **Implémenté** ; clé PRODUCTION à générer hors ligne |
| E2 — probes M2 navigateurs | **Implémenté** (HKLM/HKCU + managed prefs, write re-check) |
| E3 — rollback `StartType` REM14/REM17 | **Implémenté** Windows + launchd macOS |
| E4a — élévation Windows | **Implémenté** : détection et blocage `EC_ELEVATION_REQUIRED` |
| E4a — helper macOS | **Implémenté** : helper `aak-ec-helper`, socket 0600, autorisation unique, scripts fixes |
| E4b — intention / `COMMIT_UNKNOWN` | **Implémenté** : intention de dispatch, erreurs après effet → `ReconciliationRequired` |

### Réserves restantes

| Réserve | État |
|---|---|
| Fichier de qualification non signé | **Corrigé** : signature Ed25519 obligatoire, clé dédiée, digest v12 |
| M2 politique centrale | Navigateurs couverts ; autres actions encore attestatives |
| Fidélité de rollback | REM12/REM16/REM14/REM17 corrigés ; cas exotiques à qualifier |
| Pré-état privilégié | Windows REM05 fail-closed ; helper macOS livré pour les lectures/écritures |
| Helper macOS | **Livré** ; revue Security dédiée et packaging signé restent à faire |
| Secrets IPC | `Debug` redigé ; sérialisation IPC non zeroizée |

Ces réserves devront être soldées avant toute qualification PRODUCTION.
