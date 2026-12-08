# Statut de qualification EC — Q4

Statut : arrêté au 8 décembre 2026.
Référence : `QUALIFICATION-PROTOCOL.md`, `DECISIONS-D16.md`, `docs/RELEASE-EVIDENCE.md` §6.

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
| Manifeste `qualification/macos.json` | **Aucun** — liste compilée vide |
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
- exécution des cinq contrôles et génération du manifeste de qualification par action ;
- `scripts/check-ec-qualification.sh <fichier>` doit retourner `OK`.

Séquence D16 : gel de la source, build `C_lab`, E5 sur machines de référence, génération du
manifeste, build `C_rel`, puis R6. `C_lab` et `C_rel` partagent le même commit ; seul le
manifeste compilé diffère.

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
| E4a — helper macOS | **Implémenté** : helper `aak-ec-helper`, socket 0600, autorisation unique, scripts fixes |
| E4b — intention / `COMMIT_UNKNOWN` | **Implémenté** : intention de dispatch, erreurs après effet → `ReconciliationRequired` |

### Réserves restantes

| Réserve | État |
|---|---|
| Qualification non protégée | **Corrigé (D16)** : liste compilée dans le binaire signé, digest v12, helper aligné |
| M2 politique centrale | Navigateurs couverts ; autres actions encore attestatives |
| Fidélité de rollback | REM12/REM16/REM14/REM17 corrigés ; cas exotiques à qualifier |
| Pré-état privilégié | Windows REM05 fail-closed ; helper macOS livré pour les lectures/écritures |
| Helper macOS | **Livré** : token hors `argv`, socket `chown` + peer UID, liste compilée, sidecar configuré ; signature/notarisation à valider |
| Liaison approbation/helper | **Bloquant avant R6** : le helper ne vérifie pas encore la signature de l’app ni l’approbation à usage unique ; un processus du même UID peut exécuter une action autorisée s’il obtient le token |
| Secrets IPC | `Debug` redigé ; sérialisation IPC non zeroizée |

### Bloquants sécurité avant R6

L’audit Security du helper macOS (8 décembre 2026) a confirmé que la liste compilée ne peut
pas être contournée par un fichier runtime, mais il reste trois bloquants à solder avant
d’utiliser le helper en PRODUCTION :

| Bloquant | État |
|---|---|
| Liaison approbation / helper | Le helper vérifie l’UID pair et la liste compilée, mais pas la signature de l’app ni l’approbation à usage unique. Un processus du même UID qui obtient le token peut exécuter une action autorisée. |
| Provenance des paquets REM07/REM22 | Le chemin et le digest du paquet sont fournis par le client ; le helper doit copier le paquet dans un staging root, vérifier la signature/Team ID et installer cette copie (pas de TOCTOU). |
| Signature du helper | Le chemin est contrôlé (symlink, mode, propriétaire), mais pas encore la signature code du binaire ni celle du processus appelant. |

Tant que ces bloquants ne sont pas soldés, E5 peut se dérouler en laboratoire (`C_lab`,
profil `LabUnqualified`) mais aucune EC ne doit être autorisée en PRODUCTION.

Ces réserves devront être soldées avant toute qualification PRODUCTION.
