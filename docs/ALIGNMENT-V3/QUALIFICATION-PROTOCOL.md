# Protocole de qualification EC — option A

Statut : validé par le porteur produit, 8 décembre 2026 (D16).
Portée : preuve **par action et par OS** avant `TESTED_ON_IDENTIFIED_CONFIG`.

---

## 1. Principe

Une action n'est qualifiée que si elle a été exécutée sur la configuration de référence et si
les cinq contrôles ci-dessous ont produit une preuve hashée. Une revue de code, une doublure
`SIMULATED` ou une attestation ne remplacent pas ces contrôles.

Configurations de référence :

- macOS 27.2.1 `26B131`, Apple Silicon ;
- Windows 11 26H2 `26300.9974`, x86_64.

La qualification est une **propriété de build** : elle est compilée dans le candidat, pas
chargée depuis un fichier à l'exécution. Il n'y a pas de clé de qualification EC dédiée ;
la signature de l'application couvre la liste compilée.

---

## 2. Cinq contrôles par action

| # | Contrôle | Preuve attendue |
|---|---|---|
| 1 | Pré-état lisible | Sortie brute + digest SHA-256 |
| 2 | Exécution avec approbation unique | Identifiant d’approbation + code retour |
| 3 | Relecture indépendante | Sortie post-état + verdict |
| 4 | Rollback | Pré-état restauré **à l’identique** pour REM12/REM16 (partage, flags, interfaces) ; équivalence booléenne admise pour les actions booléennes ; « non promis » explicite pour REM09 |
| 5 | Refus | Cible absente, mauvais OS, politique centrale, pré-état illisible, timeout |

---

## 3. Manifeste de qualification

Emplacement dans le dépôt : `qualification/<os>.json` (`macos.json` ou `windows.json`).

Exemple **non validant** (le digest et l’artefact sont des placeholders) :

```json
{
  "os": "macos",
  "build": "26B131",
  "actions": [
    {
      "id": "REM03",
      "result": "PASS",
      "evidenceSha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
      "artifact": "reports/qualification/macos/REM03.json"
    },
    {
      "id": "REM09",
      "result": "SKIP",
      "reason": "machine non jetable"
    }
  ]
}
```

Règles :

- `os` et `build` doivent correspondre à la machine testée ;
- chaque `id` doit être une action **EC** du catalogue (17 identifiants) ;
- `result` vaut `PASS`, `FAIL` ou `SKIP` ;
- un `PASS` exige `evidenceSha256` (64 hexadécimaux) et un `artifact` relatif sûr ;
- une action absente, `FAIL` ou `SKIP` reste `IMPLEMENTED_UNTESTED` ;
- aucun booléen global `accepted` n’est accepté.

`crates/aak-ports/build.rs` :

- valide le manifeste au build ;
- n'embarque que les actions `PASS` ;
- stocke le SHA-256 exact du manifeste et le build de référence ;
- échoue toujours si le manifeste est invalide ;
- échoue si `AAK_REQUIRE_EC_QUALIFICATION=1` et que le manifeste est absent ou vide.

Sans manifeste, le build de développement embarque une liste vide : toutes les EC sont
refusées en PRODUCTION.

Le runtime et le helper refusent une action non listée :
`Unavailable(EC_UNQUALIFIED_IN_PRODUCTION)`.

Validation locale :

```bash
scripts/check-ec-qualification.sh qualification/macos.json
```

Le script vérifie le format, l’OS, le build, l’unicité des actions et le **SHA-256 de chaque
artefact de preuve** ; les scripts de release l’appellent avant le build et enregistrent le
digest du manifeste dans le manifeste de release. Le validateur Rust partagé
`aak_ports::ec_qualification_manifest` est utilisé par `build.rs` et par les tests unitaires.

---

## 4. Ordre de campagne

E5 se déroule **avant** le build de release :

1. gel de la source `S` ;
2. build `C_lab` depuis `S`, sans liste de production ;
3. E5 sur les machines de référence ;
4. génération et revue de `qualification/<os>.json` ;
5. build `C_rel` depuis `S` + manifeste, signé et notarié ;
6. R6 sur `C_rel`, puis Phase C et PR8.

Ordre des actions :

1. **macOS** : REM01, 03, 04, 05, 07, 11, 12, 14, 16, 20, 21, 22.
2. **Windows** : REM01, 02, 03, 04, 05, 06, 07, 09, 11, 12, 14, 16, 17, 19, 20, 22.
3. Les actions `UNAVAILABLE`/`NA` ne sont pas qualifiées et restent refusées.

Priorité haute : REM09 (irréversible), REM12 (rollback), REM20 (navigateur), REM21 (sauvegarde),
REM03/REM05 (session/RDP).

---

## 5. Statuts

| Résultat | Statut manifeste |
|---|---|
| Cinq contrôles PASS + preuve hashée | `TESTED_ON_IDENTIFIED_CONFIG` |
| Preuve incomplète ou absente | `IMPLEMENTED_UNTESTED` |
| Action non livrée sur cet OS | `UNAVAILABLE` / `NOT_APPLICABLE_WITH_REASON` |
| Doublure `SIMULATED` | Refusée en PRODUCTION |

Le manifeste de release et le snapshot conservent la configuration testée et le digest du
manifeste compilé. L’UI affiche le build, le digest, les actions qualifiées et l’état du build
hôte/du helper. Le rapport final reprend ces éléments dans le manifeste de release ; leur
ligne dédiée dans le rapport reste à ajouter.

---

## 6. Interdits

- Qualifier sans exécution réelle.
- Qualifier une action à partir d’une doublure.
- Qualifier globalement un adaptateur à partir d’une seule action.
- Modifier un statut `TESTED_ON_IDENTIFIED_CONFIG` sans nouvelle preuve.
- Tester des actions destructives hors machine jetable ou VM.
- Modifier le manifeste après le build `C_rel` sans reconstruire et requalifier.
