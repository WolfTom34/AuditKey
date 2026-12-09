# Kit E5 — collecte des preuves de qualification EC

Statut : préparation, 9 décembre 2026.
Portée : produire `qualification/<os>.json` à partir des cinq contrôles E5, sans matériel
supplémentaire.

---

## 1. Arborescence

```
reports/qualification/<os>/
  REM01.record.json          # résultat + digest de l'artefact
  REM01/evidence.json        # sortie brute, relecture, rollback, refus
  ...
qualification/<os>.json      # manifeste compilé par le build
```

`<os>` vaut `macos` ou `windows`. Le manifeste n'est jamais édité à la main : il est généré
depuis les enregistrements.

---

## 2. Enregistrer une action

```bash
scripts/ec-qualification.py record macos REM16 PASS \
  reports/qualification/macos/REM16/evidence.json
```

Le script :

1. vérifie l'identifiant EC et l'OS ;
2. exige un artefact pour `PASS` ;
3. vérifie que l'artefact est sous `reports/qualification/` ;
4. calcule son SHA-256 ;
5. écrit `reports/qualification/<os>/<REMxx>.record.json`.

Pour un refus ou une action non exécutée :

```bash
scripts/ec-qualification.py record macos REM09 SKIP "" "machine non jetable"
```

`FAIL` et `SKIP` exigent une raison.

---

## 3. Générer le manifeste

```bash
scripts/ec-qualification.py manifest macos
```

Le script agrège les enregistrements, écrit `qualification/macos.json`, puis appelle
`scripts/check-ec-qualification.sh`. Le build échoue si le manifeste est invalide.

Le manifeste est **finalisé une seule fois** avant le build `C_rel`. Toute nouvelle preuve
après le build impose une reconstruction et une nouvelle signature.

---

## 4. Checklist par action

Pour chaque action, l'artefact doit contenir :

| # | Contrôle | Élément attendu |
|---|---|---|
| 1 | Pré-état | sortie brute + digest SHA-256 |
| 2 | Approbation unique | identifiant d'approbation + code retour |
| 3 | Relecture indépendante | sortie post-état + verdict |
| 4 | Rollback | pré-état restauré, ou « non promis » explicite |
| 5 | Refus | cible absente, mauvais OS, politique centrale, pré-état illisible, timeout |

Une action sans les cinq contrôles reste `IMPLEMENTED_UNTESTED` et ne doit pas être
enregistrée en `PASS`.

---

## 5. Machines et snapshots

- macOS `26B131` : snapshot avant chaque action destructive, restauration après rollback.
- Windows `26300.9974` : snapshot ou VM, restauration après chaque action.
- REM09 (BitLocker/FileVault) : machine dédiée, jamais un poste de production.
- Les preuves sont copiées hors de la machine avant restauration du snapshot.

---

## 6. Après E5

1. `scripts/ec-qualification.py manifest macos` et `... windows`.
2. `scripts/check-ec-qualification.sh qualification/<os>.json`.
3. Build `C_rel` avec `AAK_REQUIRE_EC_QUALIFICATION=1`.
4. Vérifier que le digest du manifeste est identique dans le snapshot v12 et le manifeste de
   release.
