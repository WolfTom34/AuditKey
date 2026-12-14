# AAK G-02 — Adaptateurs multi-OS

Version : 1.3 — 16 novembre 2026
Statut : inventaire de statuts vérifié ; les collecteurs `H10..H26` livrés sont exercés sur l'hôte macOS de développement, avec les non-applicabilités et indisponibilités déclarées. Aucune capacité non testée n'est déclarée `AVAILABLE_VERIFIED`.
Périmètre : adaptateurs locaux et doublures `TEST` des étapes 6 et 7, sur macOS 27.2 Apple Silicon et Windows 11 26H2 x64 (cibles OD-15/OD-3).

> **Lecture actuelle (14 décembre 2026)** : les tableaux ci-dessous sont l’inventaire du
> 16 novembre. F1–F3 ont livré `NET00/NET01` réels, `R01` Windows, `R13` Windows, `H09/H11`
> macOS/Windows et les EC Windows `REM01–REM20/REM22` en `IMPLEMENTED_UNTESTED` (sauf
> `REM21` `UNAVAILABLE:7`). Aucune capacité n’est `AVAILABLE_VERIFIED`.

## 1. Vocabulaire

| Statut | Sens |
|---|---|
| `AVAILABLE_VERIFIED` | Exécuté et vérifié sur la configuration de référence identifiée. |
| `IMPLEMENTED_UNTESTED` | Implémenté, exécutable, mais non vérifié sur macOS 27.2 / Windows 26H2. |
| `SIMULATED_TEST_ONLY` | Résultat produit par une doublure `TEST` identifiée ; jamais réel. |
| `SPECIFIED_NOT_DELIVERED` | Spécifié dans le corpus, non livré dans ce build. |
| `UNAVAILABLE` | Indisponible sur cet OS/configuration, avec code de raison. |
| `NOT_APPLICABLE_WITH_REASON` | Non applicable justifié (ex. H-15 UAC sur macOS). |

## 2. Adaptateur local réel (`aak-collectors-real`)

Configuration actuelle : hôte macOS 27.2 (référence V1) ; aucune campagne de qualification Windows ni macOS 27.2. Les statuts `IMPLEMENTED_UNTESTED` sont donc volontaires.

| Contrôle | macOS | Windows | Commande/API | Parseur | Budget / arrêt |
|---|---|---|---|---|---|
| HST01 | Implémenté non testé | Implémenté non testé | `sw_vers` + `ioreg` / `getmac` + `powershell` | identité minimale | 5 s / 64 Kio, `CancelToken` |
| H-01 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `sw_vers` / `Get-CimInstance Win32_OperatingSystem` | observation brute, code 1 | 5 s / 64 Kio |
| H-02 | `SPECIFIED_NOT_DELIVERED` | `SPECIFIED_NOT_DELIVERED` | aucune table EOL | — | — |
| H-03 | `UNAVAILABLE(30)` | `IMPLEMENTED_UNTESTED` | macOS inconnu / `reg query` RebootPending + RebootRequired | codes 0/1 | 5 s / 64 Kio |
| H-04 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `softwareupdate --history` / `Get-HotFix` | `Partial`, code 2 | 5 s / 64 Kio |
| H-05 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `socketfilterfw --getglobalstate` / `netsh advfirewall show allprofiles state` | `parse_socketfilter_state` / `parse_netsh_firewall` | 5 s / 64 Kio |
| H-06 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | présence XProtect / `Get-MpComputerStatus` | booléen / `Partial` | 5 s / 64 Kio |
| H-07 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | version XProtect / `RealTimeProtectionEnabled` | booléen / `Partial` | 5 s / 64 Kio |
| H-08 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `fdesetup status` / `manage-bde -status C:` | `parse_filevault_status` / `parse_bde_protection` | 5 s / 64 Kio |
| H-09 | `SPECIFIED_NOT_DELIVERED` | `IMPLEMENTED_UNTESTED` | macOS non privilégié absent / `Confirm-SecureBootUEFI` | booléen / `NOT_UEFI` | 5 s / 64 Kio |
| H-10 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `dscl` groupe `admin` / `Get-LocalGroupMember` SID | membres locaux | 5 s / 64 Kio |
| H-11 | `SPECIFIED_NOT_DELIVERED` | `SPECIFIED_NOT_DELIVERED` | aucune lecture de hash | — | — |
| H-12 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `pwpolicy` + `dscl` / `Get-LocalUser` | expiration par compte | 5 s / 64 Kio |
| H-13 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `GuestEnabled` / `Get-LocalUser Guest` | état invité | 5 s / 64 Kio |
| H-14 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `sysadminctl -screenLock` / registre + GPO | délai ≤ 15 min | 5 s / 64 Kio |
| H-15 | `NOT_APPLICABLE_WITH_REASON(15)` | `IMPLEMENTED_UNTESTED` | UAC hors macOS / `EnableLUA` | `0x1` | 5 s / 64 Kio |
| H-16 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `lsof` TCP/UDP / `Get-Net*` | inventaire sockets | 5 s / 64 Kio |
| H-17 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `sharing -l` / `Get-SmbShare` | noms/type, aucun contenu | 5 s / 64 Kio |
| H-18 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `lsof` ESTABLISHED / `Get-NetTCPConnection` | instantané TCP | 5 s / 64 Kio |
| H-19 | `NOT_APPLICABLE_WITH_REASON(19)` | `IMPLEMENTED_UNTESTED` | USBSTOR Windows uniquement | indices, jamais preuve d'usage | 5 s / 64 Kio |
| H-20 | `UNAVAILABLE(1120)` | `IMPLEMENTED_UNTESTED` | aucune source macOS documentée / USBSTOR + FVE | politique locale | 5 s / 64 Kio |
| H-21 | `NOT_APPLICABLE_WITH_REASON(21)` | `IMPLEMENTED_UNTESTED` | récents Windows uniquement | total + extensions, aucun nom | 5 s / 64 Kio |
| H-22 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `mdfind` / registre Uninstall | inventaire, `Partial` | 5 s / 64 Kio |
| H-23 | `OUT_OF_SCOPE_PRODUCT` | `OUT_OF_SCOPE_PRODUCT` | CVE non-goal permanent (OD-17) ; exclu de la couverture | — | — |
| H-24 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | profils Chromium + Firefox | ID/version/activation, `Partial` | 5 s / 64 Kio |
| H-25 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | `tmutil` / tâches + File History | configuration seule | 5 s / 64 Kio |
| H-26 | `DECLARED` | `DECLARED` | déclaration attribuée P17, stockée sur `Clé A`, sans verdict | formulaire + validation | 5 s / 64 Kio |

Invariants d'exécution :
- commandes absolues ou noms système explicites, **aucun shell libre** ;
- `timeout` et `max_bytes` obligatoires ; dépassement = `BudgetExceeded`, jamais troncature silencieuse ;
- `CancelToken` vérifié avant l'opération et après le sous-processus ;
- aucun secret, aucun hash de mot de passe, aucune élévation persistante ;
- aucun audit distant d'un autre poste.

## 3. Doublure hôte `TEST` (`aak-adapters-sim`)

La doublure `SimNetworkHostRemediationAdapter` fournit H-01..H-26 en `TEST`, avec `origin = SIMULATED`.

| Contrôles | Statut doublure | Remarque |
|---|---|---|
| H-01, H-03 Windows, H-04..H-08, H-09 Windows, H-10..H-14, H-15 Windows, H-16..H-26 | `SIMULATED_TEST_ONLY` | Résultat étiqueté, jamais `AVAILABLE_VERIFIED`. |
| H-02 | `SPECIFIED_NOT_DELIVERED` | Table EOL absente. |
| H-03 macOS | `UNAVAILABLE(30)` | Inconnu macOS. |
| H-09 macOS | `SPECIFIED_NOT_DELIVERED` | Pas de source non privilégiée. |
| H-15 macOS | `NOT_APPLICABLE_WITH_REASON(15)` | UAC hors Windows. |

La couverture `TEST` distingue l'origine simulée ; elle ne vaut pas couverture réelle pour la réception technique.

En `TEST` (V1 limitée), la doublure couvre `H10..H26` conformément au périmètre Q3 ; en `PRODUCTION`, elle n'est jamais utilisée et les deux origines restent tracées séparément.

## 4. Adaptateurs réseau

| Opérations | Adaptateur | Statut | Limite |
|---|---|---|---|
| NET00/NET01 (contexte local) | `RealNetworkAdapter` | `IMPLEMENTED_UNTESTED` | Contexte local réel branché dans `run_network_real`. |
| NET02..NET08 | `RealNetworkAdapter` | `IMPLEMENTED_UNTESTED` | NET07 passif natif ; R20 exige une approbation séparée. |
| R-01..R-24 | `RealNetworkAdapter` | `IMPLEMENTED_UNTESTED` | R02 `PU`, R17 hors produit, R11 Windows `UNAVAILABLE:28` ; ScopeGuard et plans obligatoires. |

## 5. Remédiations EC

| Remédiation | macOS | Windows | Statut |
|---|---|---|---|
| REM-01/02/03/04/05/06 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | Adaptateurs réels non qualifiés ; refus macOS REM02/06. |
| REM-03/05 | `IMPLEMENTED_UNTESTED` | `IMPLEMENTED_UNTESTED` | Backends livrés, non qualifiés. |

Aucune EC n'est déclarée `AVAILABLE_VERIFIED` ; l'exécution réelle reste hors V1 limitée.

## 6. Règles de routage et limites

- En `TEST` (V1 limitée), `H01..H09` restent réels et `H10..H26` gardent la doublure identifiée. En `PRODUCTION` (V1 complète), `H10..H26` utilisent le collecteur réel s'il est exécutable, sinon son statut déclaré ; aucun résultat `SIMULATED` n'est injecté.
- `H11` reste bloqué par la contradiction shadow/hash ; aucune lecture de hash n'est effectuée.
- `H23` est un non-goal permanent (OD-17) ; aucune collecte CVE, aucune revendication, exclu de la couverture.
- `H26` est déclaratif : la déclaration P17 est attribuée, persistée et relue sur `Clé A`, sans verdict et sans restauration. Le statut de capacité est `DECLARED`.
- `H20` n'a pas de source de politique USB non privilégiée documentée sur macOS ; le statut est `UNAVAILABLE(1120)`.
- Le registre G-01 déclare `H19`/`H21` Windows-only via `platforms` mais laisse `na_on = []`; le collecteur porte donc le `NOT_APPLICABLE_WITH_REASON` sur macOS sans modifier le registre validé. Une correction de `na_on` relève d'une décision G-01 explicite.
- `H22` inventorie les noms de bundles sur macOS et les entrées Uninstall sur Windows ; la version n'est pas garantie, d'où `Partial`.
- `H24` couvre Chromium/Chrome/Edge/Brave et Firefox ; Safari et l'état d'activation Chromium ne sont pas garantis, d'où `Partial`.
- `H12` macOS contrôle la politique globale et chaque compte local régulier ; un compte sans expiration produit un constat défavorable couvert.
- `H25` ne prouve ni exécution ni restaurabilité ; `H26` ne lance aucune restauration.
- Aucun test Windows 11 26H2 ni macOS 27.2 : les statuts restent `IMPLEMENTED_UNTESTED`.
- Conséquence de couverture macOS : avant P17, `H02`, `H03`, `H09`, `H11`, `H20`, `H23`, `H26` restent non couverts et `H15`/`H19`/`H21` sont hors périmètre, soit 16/22 (69,6 %). Après livraison de H26 (OD-14), la couverture passe à 17/22 (73,9 %) ; `H02`/`H03`/`H09`/`H11`/`H20` restent des réserves visibles ; `H23` est hors produit. Aucun seuil n'est contourné.
- `g02_os_matrix.rs` vérifie qu'aucun adaptateur ne revendique `AVAILABLE_VERIFIED` sans preuve.
- `g02_host_m04_m08.rs` vérifie la matrice H10..H26 et exécute les collecteurs réels macOS.
- `g02_parser_fixtures.rs` vérifie les fixtures macOS/Windows et le refus des formats inconnus.

## 7. Références

- `docs/aak/corpus/AAK_Catalogue_Commandes_v2.md` §8, §10.
- `docs/aak/AAK_Etape_7_Pseudocode_Complet_Faisabilite_Verification.md` modules M01–M08.
- `capabilities/v1/manifest.json`.
- `crates/aak-collectors-real/src/{probe,reason_codes,m01_to_m03_collectors,m04_identity_collectors,m05_exposure_collectors,m06_peripherals_collectors,m07_software_collectors,m08_backup_collectors}.rs`.
- `crates/aak-adapters-sim/src/sim_ports_and_alfred.rs`.
