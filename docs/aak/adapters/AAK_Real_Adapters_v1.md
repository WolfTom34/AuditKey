# AAK — Adaptateurs réels réseau et EC

Version : 2.2 — 19 novembre 2026
Statut : **implémentés, non qualifiés** ; aucune campagne labo exécutée. Contrats de pré-état, de retour arrière et de preuve brute ajoutés le 19 novembre 2026.

## 1. Réseau réel

`crates/aak-collectors-real/src/network_real.rs` fournit `RealNetworkAdapter`.

| Opération | État |
|---|---|
| `NET00`/`NET01` — contexte local | réel via `read_minimal_identity` |
| `NET02` — cache ARP/voisinage | réel macOS `arp -an`, Windows `Get-NetNeighbor` |
| `NET03` — balayage borné | réel `ping` sur cibles autorisées (`NetworkTarget`) |
| `NET04` — résolution locale | réel via `ToSocketAddrs` sur hostname autorisé |
| `NET05` — LLMNR/NBT-NS/mDNS | réel via résolution locale sur hostname autorisé |
| `NET06` — passerelle par défaut | réel macOS `route -n get default`, Windows `Get-NetRoute` |
| `NET07` — capture passive | réel macOS `tcpdump` ; Windows `UNAVAILABLE` |
| `NET08` — enrichissement service | réel TCP banner sur cible/port autorisés |
| `R01` | réel macOS `smbutil view -N` (SMB anonyme) ; Windows `UNAVAILABLE` |
| `R02` | `UNAVAILABLE` — aucune source d'identifiants par défaut autorisée |
| `R03`/`R15` | réel HTTP HEAD sur cible/port autorisés |
| `R04`–`R08`, `R12`, `R16` | réel TCP banner/ouverture sur ports catalogués |
| `R09` | réel RTSP `OPTIONS` sur TCP 554 |
| `R10` | réel TCP 9100 (connexion + bannière) et HTTP d'administration ; aucun document imprimé |
| `R11` | réel macOS `showmount -e` (NFS), port 2049 |
| `R13` | réel `openssl s_client -brief` si OpenSSL présent ; sinon `UNAVAILABLE` |
| `R14` | strictement passif : écoute SSDP 1900, zéro paquet émis ; absence d'annonce = `UNKNOWN` |
| `R17` | `UNAVAILABLE` — hors produit (CVE, OD-17) |
| `R18` | classification probable par port observé, confiance faible (`Partial`) |
| `R19` | `UNKNOWN` — aucun inventaire déclaré n'est exposé au port |
| `R20` | réel LLMNR sur nom aléatoire, sous `NetworkProbeApproval` ; NBT-NS/mDNS non sondés |
| `R21` | réel : une requête DNS de test, résultat toujours `UNKNOWN` sans référentiel validé |
| `R22` | réel : test TCP source→cible, résultat toujours `UNKNOWN` sans politique de segmentation |
| `R23` | `UNAVAILABLE` — backend de négociation SMB signing absent |
| `R24` | réel macOS `networksetup`, Windows `netsh wlan` |

Toute cible active est vérifiée dans un CIDR autorisé (`NetworkScope`). Les contrôles
`R20`/`R21`/`R22` ne sont accessibles que par
`NetworkPort::execute_network_control_approved_on` avec un `NetworkProbeApproval` lié à la
version de périmètre ; l'entrée non approuvée renvoie `UNAVAILABLE` (19).

## 2. EC réelles

`crates/aak-collectors-real/src/remediation_real.rs` et `ec_exec.rs` fournissent :

- `EcTargetParams` : profil pare-feu, Defender temps réel, SID invité, règle entrante ;
- `EcCommandPlan` : lecture, écriture et relecture indépendante projetées en JSON ;
- `RealRemediationAdapter` : profils `Refused` (défaut), `LabUnqualified`, `ProductionQualified` ;
- `ec_exec` : contrat de relecture, encodage `-EncodedCommand`, enveloppe d'élévation bornée.

| EC | Lecture / écriture / relecture | État |
|---|---|---|
| `REM01` pare-feu | `Get-NetFirewallProfile` / `Set-NetFirewallProfile` / `Get-` | implémenté |
| `REM02` Defender temps réel | `Get-MpComputerStatus` / `Set-MpPreference` / `Get-` | implémenté |
| `REM03` verrouillage de session | aucun backend nommé | `UNAVAILABLE` |
| `REM04` compte invité | `Get-LocalUser -SID` / `Disable-LocalUser -SID` / `Get-` | implémenté |
| `REM05` RDP local | aucun backend nommé | `UNAVAILABLE` |
| `REM06` règle entrante | `Get-NetFirewallRule` / `Disable-NetFirewallRule` / `Get-` | implémenté |

`REM03`/`REM05` restent bloquées parce que le catalogue interdit explicitement de déclarer une
commande générique non qualifiée ; aucune valeur n'est inventée.

### Profils d'exécution

| Profil | Support déclaré | Exécution |
|---|---|---|
| `Refused` (défaut) | `UNAVAILABLE` | refusée |
| `LabUnqualified` | `IMPLEMENTED_UNTESTED` | `TEST` uniquement, approbation à usage unique |
| `ProductionQualified` | `AVAILABLE_VERIFIED` | après campagne labo enregistrée |

### Pré-état, retour arrière et preuve brute

- `read_pre_state(remediation, target, budget)` retourne `(sha256, brut)` ; c'est ce digest que
  porte `SingleUseEcApproval::before_state_digest`.
- `rollback_ec_remediation` restaure la valeur capturée. Un pré-état illisible est refusé ; aucun
  défaut n'est créé à la place d'une valeur absente ; le retour arrière ne vaut jamais correction.
- `execute_network_control_evidence_on` retourne `NetworkEvidence { output, raw }` ; `raw` est le
  payload à persister sur `Clé A`. Les entrées non approuvées restent refusées pour `R20–R22`.
- Les voisins découverts sont exposés par `parse_arp_neighbors` et
  `parse_windows_neighbor_entries` (IP + MAC explicites) ; `RealNetworkAdapter::read_neighbors`
  les lit directement et `catalogue_port` expose le port attendu par contrôle.
- Le périmètre autorisé vient des CIDR déclarés au D03 (`Stage5State.authorized_cidrs`, 16 max),
  jamais de l'adresse de l'hôte.

### Séquence d'exécution

1. garde de profil et d'environnement ;
2. vérification `target_digest`, `target_kind`, approbation non consommée ;
3. lecture de l'état initial et comparaison au digest approuvé — divergence : refus ;
4. écriture bornée, élévation demandée pour cette seule opération ;
5. relecture indépendante et projection JSON ;
6. `SUCCESS_VERIFIED` seulement si la relecture prouve la condition ;
7. preuve `AAK-EC-EVIDENCE-V1` : remédiation, cible, digest pré-état, digest post-état, code de
   sortie, verdict de relecture.

Aucun processus privilégié n'est maintenu, aucun mot de passe n'est conservé, et le code retour
de la commande d'écriture ne vaut jamais preuve.

## 3. Invariants

- Aucun scan actif hors périmètre.
- Aucune installation, aucun redémarrage, aucune remédiation non approuvée.
- `UNAVAILABLE` explicite, jamais un faux succès.
- La clé reste hors ligne ; le cœur AAK reste network-denied.
- Aucune exécution EC sans approbation à usage unique, digest de pré-état et relecture.

## 4. Tests

`cargo test -p aak-collectors-real --lib`

Couverture : fixtures ARP/voisinage/passerelle, SMB/RTSP/NFS, TLS, SSDP, classification de port,
construction DNS, refus d'approbation absente ou périmée, profils EC, projections JSON,
encodage `-EncodedCommand`, refus REM03/REM05.

## 5. Limites

- Aucun test live réseau ni EC ; tout reste `IMPLEMENTED_UNTESTED`.
- `R02`, `R23` et `R17` restent `UNAVAILABLE` avec motif explicite.
- `R20` ne couvre que LLMNR ; NBT-NS et mDNS ne sont pas sondés activement.
- `R21`/`R22` produisent une observation, jamais un verdict, faute de référentiel/politique.
- Les adaptateurs réels ne sont pas encore branchés dans l'orchestrateur Tauri ; `NetworkMode::Real` est refusé hors `TEST` et ne pilote pas encore l'étape 6 (liste de cibles opérateur requise).
