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
réserves qui interdisent une clôture PRODUCTION :

| Réserve | État |
|---|---|
| Fichier de qualification non signé | Atténué : chemin fixe `<Clé A>/qualification/<os>.json`, permissions `0600`, build/digest/artifact/duplicats vérifiés. **Signature Alliance encore requise.** |
| M2 politique centrale | `no_central_policy_conflict` reste une attestation ; les navigateurs ne couvrent pas encore MDM/GPO de façon exhaustive. REM20 reste `IMPLEMENTED_UNTESTED`. |
| Fidélité de rollback | REM12 (Deny ACE) et REM16 NBT (par interface) corrigés ; REM14/REM17 restaurent encore un démarrage `Automatic` au lieu du `StartType` capturé. |
| Pré-état privilégié | Certaines lectures (pare-feu, partages) peuvent être incomplètes sans élévation ; les lectures REM05 échouent désormais fermé. |
| Budgets / `UNKNOWN` | Budgets par classe ajoutés, mais un timeout après effet n’est pas encore persisté en `COMMIT_UNKNOWN` avant reprise. |
| Secrets | `Debug` de l’adaptateur redige la clé ; la sérialisation IPC et certains buffers ne sont pas encore zeroizés. |
| Transparence d’approbation | La cible exacte non secrète est désormais exposée dans la projection et affichée avant approbation. |

Ces réserves sont suivies dans les audits et devront être soldées avant toute qualification
PRODUCTION.
