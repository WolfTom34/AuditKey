# AAK — Addendum M01 : système, mises à jour, EOL et CVE

Version : 1.0 — 17 novembre 2026
Statut : addendum de travail au corpus ; ne remplace pas la copie source `AAK_Parcours_Utilisateur_v3.md`.
Décision : OD-16.

## 1. Objet

M01 devient le point unique de contrôle :

1. `H01` — version exacte de l’OS ;
2. `H04-A` — disponibilité des mises à jour ;
3. `H02` — support OS minimal, table réduite ;
4. `H23` — CVE **hors produit**, non-goal permanent ;
5. `H03` — redémarrage en attente.

## 2. Contrôle H04-A

Commande read-only de recherche de mises à jour, sans installation et sans redémarrage.

### Windows 11 26H2

Recherche via `Microsoft.Update.Session` :

```powershell
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$result = $searcher.Search('IsInstalled=0 and IsHidden=0')
```

Résultat normalisé : nombre de mises à jour, titre, KB, sévérité, redémarrage requis.

### macOS 27.2

```bash
LC_ALL=C softwareupdate --list
```

Résultat normalisé : label, titre, version, taille, recommandation, action.

## 3. Résultats

| Résultat | Sens |
|---|---|
| `UPDATES_AVAILABLE` | au moins une mise à jour est proposée |
| `NO_UPDATES_FOUND` | source joignable, aucune mise à jour proposée |
| `SOURCE_UNREACHABLE` | aucune conclusion |
| `NOT_CHECKED` | contrôle non exécuté |
| `ERROR` | échec explicite |

`NO_UPDATES_FOUND` n’est pas une conformité. `UPDATES_AVAILABLE` n’est pas une vulnérabilité.

## 4. Réseau et clé

- `Clé A` : hors ligne, aucun accès réseau.
- Cœur AAK : network-denied, aucun HTTP/DNS/socket.
- Helper H04-A : seule opération autorisée à utiliser la connexion Internet de l’hôte.
- Audit réseau : LAN isolé uniquement, jamais Internet.
- Aucune installation, aucun redémarrage, aucune remédiation automatique.

## 5. Support OS et CVE

- H02 utilise une table minimale de support OS :
  - Windows 26H2 → 10 octobre 2028 ;
  - Windows 25H2 → 13 octobre 2027 ;
  - macOS 27.2 → `ACTIVE_SECURITY_UPDATES`, EOL non publiée.
- H23/CVE est un **non-goal permanent** (OD-17) : aucune base CVE, aucun matching, aucune revendication.
- H23 reste dans G-01 comme `OUT_OF_SCOPE_PRODUCT`, exclu de la couverture.
- Si le support est terminé et qu’aucune mise à jour/upgrade n’est installable : `SUPPORT_ENDED_NO_UPGRADE_PATH`, priorité P1, audit poursuivi.

## 6. Preuves M01

- version OS et build ;
- commande H04-A, source, date, résultat et liste ;
- version/date/validité du snapshot EOL/CVE ;
- conclusions H02/H23 ;
- état H03 ;
- réserves explicites ;
- SHA-256 des preuves.

## 7. Limites

- H04-A dépend de la source de mise à jour de l’hôte.
- Sans source joignable, le résultat est `SOURCE_UNREACHABLE`.
- H23 n’est jamais évalué ; H02 utilise la table minimale.
- Aucun jugement « à jour » ou « sûr » n’est déduit de H04-A.
