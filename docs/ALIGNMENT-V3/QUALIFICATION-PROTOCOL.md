# Protocole de qualification EC — option A

Statut : validé par le porteur produit, 7 décembre 2026.
Portée : preuve **par action et par OS** avant `TESTED_ON_IDENTIFIED_CONFIG`.

---

## 1. Principe

Une action n'est qualifiée que si elle a été exécutée sur la configuration de référence et si
les cinq contrôles ci-dessous ont produit une preuve hashée. Une revue de code, une doublure
`SIMULATED` ou une attestation ne remplacent pas ces contrôles.

Configurations de référence :

- macOS 27.2.1 `26B131`, Apple Silicon ;
- Windows 11 26H2 `26300.9974`, x86_64.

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

## 3. Fichier de qualification

Emplacement : `<Clé A>/qualification/macos.json` ou `windows.json`, permissions `0600`.
Aucune variable d’environnement n’est acceptée. La signature détachée
`<os>.sig.json` est obligatoire (Ed25519, domaine `AAK-EC-QUALIFICATION-V1`, clé épinglée).
Le SHA-256 du JSON est stocké dans le snapshot v12 et doit être identique à la réouverture.
Voir `EC-QUALIFICATION-KEY-CEREMONY.md`.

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
    }
  ]
}
```

Règles :

- `os` et `build` doivent correspondre à la machine testée ;
- chaque `id` doit être une action EC du catalogue ;
- `result` doit valoir `PASS` ;
- `evidenceSha256` doit être 64 hexadécimaux ;
- une action absente ou `FAIL` reste `IMPLEMENTED_UNTESTED` ;
- aucun booléen global `accepted` n’est accepté.

Le runtime refuse une action non listée : `support_for` retourne
`Unavailable(EC_UNQUALIFIED_IN_PRODUCTION)`.

Validation locale :

```bash
scripts/check-ec-qualification.sh qualification/macos.json
```

---

## 4. Ordre de campagne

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

Le rapport final et l’UI doivent afficher la provenance réelle (`REAL`/`SIMULATED`) et la
configuration testée.

---

## 6. Interdits

- Qualifier sans exécution réelle.
- Qualifier une action à partir d’une doublure.
- Qualifier globalement un adaptateur à partir d’une seule action.
- Modifier un statut `TESTED_ON_IDENTIFIED_CONFIG` sans nouvelle preuve.
- Tester des actions destructives hors machine jetable ou VM.
