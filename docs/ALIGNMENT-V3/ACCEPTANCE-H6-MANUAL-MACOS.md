# Acceptance manuelle macOS — pré-acceptation H6

Statut : **à exécuter par le porteur produit**. Résultat attendu : preuve de
pré-acceptation, pas une acceptance H6 finale.
Machine de référence : macOS 27.2.1 (26B131), Apple Silicon.
Build : branche `feature/order-helper`, commit de départ `be16aa5`, **non signé**.

> Ne pas utiliser de données client réelles. Utiliser le kit de test
> `~/Desktop/AAK-order-test` et des volumes de test locaux.

## 1. Préparation

1. Vérifier le build :
   ```bash
   git log --oneline -1
   git status --short
   ```
2. Lancer l'application :
   ```bash
   cargo tauri dev
   ```
   ou ouvrir le bundle de développement déjà construit.
3. Créer des volumes de test :
   ```bash
   KEY_A="$(mktemp -d /tmp/aak-key-a.XXXXXX)"
   KEY_B="$(mktemp -d /tmp/aak-key-b.XXXXXX)"
   mkdir -p "$KEY_A/order"
   cp ~/Desktop/AAK-order-test/commande.age "$KEY_A/order/"
   cp ~/Desktop/AAK-order-test/order-identity.age "$KEY_A/order/"
   echo "KEY_A=$KEY_A"
   echo "KEY_B=$KEY_B"
   ```
4. Lire les identifiants de test (sans afficher le mot de passe) :
   ```bash
   python3 - <<'PY'
   import json, os
   p = os.path.expanduser("~/Desktop/AAK-order-test/commande.json")
   d = json.load(open(p))
   print("audit_id:", d["audit_id"])
   print("key_a_id:", d["key_a_id"])
   print("envelope_id:", d["envelope_id"])
   PY
   ```

## 2. Création de mission

Dans « Nouvelle mission » :

- Audit ID, Key A ID, Envelope ID : valeurs ci-dessus ;
- Key A : `$KEY_A` ;
- Key B : `$KEY_B` ;
- environnement : TEST ;
- OS : macOS ;
- réseau : SIMULÉ ;
- espace libre : 10 000 000.

Créer la mission.

**Attendu**

- [ ] La commande est détectée comme `ORDER_PASSPHRASE_REQUIRED`.
- [ ] Aucun récapitulatif entreprise n'est affiché avant déverrouillage.
- [ ] L'activation est indisponible.

## 3. Déverrouillage de la commande

1. Cliquer « Déverrouiller la commande ».
2. Saisir le mot de passe lu dans `recovery.json` via `SECRET_UI`.
3. Vérifier le récapitulatif.

**Attendu**

- [ ] `VERIFIED`, entreprise et dirigeant corrects.
- [ ] Le mot de passe n'apparaît ni dans l'UI après validation, ni dans un log.
- [ ] Un mauvais mot de passe produit `ORDER_DECRYPT_FAILED` et permet de réessayer.

## 4. Activation et parcours

1. Saisir l'Envelope ID et activer.
2. Parcourir la présentation (S01–S07), choisir un mode et passer aux déclarations.
3. Renseigner D01, D02, D03, créer le code dirigeant, confirmer D05, générer et remettre
   le code auditeur, puis saisir D07.
4. Réseau : approuver le plan, lancer la phase simulée, inclure le poste, clôturer la
   baseline.
5. Rapport : préparer, soumettre, valider avec le code dirigeant.

**Attendu**

- [ ] Chaque étape affiche un état explicite.
- [ ] Aucun code, mot de passe ou secret n'apparaît dans les logs ou le snapshot.
- [ ] Le rapport est validé avec la couverture attendue.

## 5. Publication du rapport

1. Cliquer « Préparer les livrables ».
2. Vérifier l'aperçu shareable.
3. Cliquer « Publier les livrables ».
4. Révéler le secret d'export (60 s) et vérifier le paquet.
5. Remettre le paquet en local.

**Attendu**

- [ ] `export/export-test-1/` contient :
  `report.internal.aakp`, `report.shareable.aakp`, `descriptor.internal.json`,
  `descriptor.shareable.json`, `publication.sig.json`, `trust-anchor.json`,
  `readback.json`, `readback.sig.json`.
- [ ] Aucun `report.pdf/json/md`, `ciphertext.bin`, `manifest.sig.json`,
  `descriptor.json` ou `content-proof.json` en clair.
- [ ] `export_delivery/export-test-1/` contient uniquement le shareable, jamais
  `report.internal.aakp`.
- [ ] « Consulter le rapport interne » ouvre la fenêtre isolée `report-reader` ; le cockpit principal ne reçoit pas le rapport.
- [ ] `aak-verify --report-package` vérifie le paquet shareable avec le secret.

Inspection rapide :

```bash
(cd "$KEY_A/export/export-test-1" && ls -1 | sort)
(cd "$KEY_A/export_delivery/export-test-1" && ls -1 | sort)
```

## 6. Backup B et clôture

1. Saisir une phrase de passe Backup B.
2. Lancer « Backup B v2 + clôture ».
3. Vérifier que la mission passe en `CLOSED`.

**Attendu**

- [ ] `backup_b_*.aakb` est produite sur `$KEY_B`.
- [ ] La sauvegarde s'ouvre avec le seul mot de passe B.
- [ ] Aucun secret d'export, code ou mot de passe de commande n'est présent dans B.
- [ ] La clôture est refusée si B est absente ou inconnue.

## 7. Redémarrages

1. Fermer l'application, puis rouvrir la mission.
2. Vérifier que la commande redemande le mot de passe.
3. Déverrouiller à nouveau et vérifier le récapitulatif.
4. Vérifier que le rapport interne reste accessible via le lecteur.

**Attendu**

- [ ] Le mot de passe est redemandé après redémarrage.
- [ ] Le digest de commande est revérifié.
- [ ] Aucun secret n'est restauré depuis le snapshot.

## 8. Contrôles de non-fuite

```bash
grep -R "AGE-SECRET-KEY\|EXPORT-SECRET\|Dir#" "$KEY_A" "$KEY_B" 2>/dev/null || true
find "$KEY_A" "$KEY_B" -name 'report.pdf' -o -name 'report.json' -o -name 'report.md'
```

- [ ] Aucun sidecar clair.
- [ ] Aucune clé privée ni secret d'export.
- [ ] Le snapshot ne contient ni nom du dirigeant ni mot de passe.

## 9. Preuves à consigner

- Date, build, hash du bundle utilisé.
- Captures des écrans d'activation, rapport interne, publication et clôture.
- Sortie des commandes `find` et `grep`.
- Statut de chaque case ci-dessus, avec observations.
- Mention explicite : **build non signé, pré-acceptation provisoire**.

## 10. Limites connues

- Site, endpoint H3 et pipeline réel absents.
- Build non signé/notarié.
- Pas de test Windows.
- Le lecteur Tauri affiche le rapport interne ; l'export PDF déchiffré vers un fichier
  utilisateur reste une confirmation manuelle non couverte par ce runbook.
