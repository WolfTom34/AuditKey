# Décision D16 — Qualification EC compilée, sans clé dédiée

Statut : **validée par le porteur produit**, 8 décembre 2026.
Remplace : E1 « clé de qualification, signature détachée » de `QUALIFICATION-PROTOCOL.md`.
Références : `QUALIFICATION-PROTOCOL.md`, `docs/RELEASE-EVIDENCE.md` §6.

## Décision

1. **Aucune clé de qualification EC dédiée.** Les clés `qualification-keys.toml`,
   `qualification_keys.rs`, la cérémonie et le provisionnement sont supprimés.
2. E5 produit `qualification/<os>.json` : preuves **par action**, build OS de référence et
   artefacts hashés.
3. `crates/aak-ports/build.rs` valide le manifeste et compile dans le candidat :
   - la liste des actions `PASS` ;
   - le SHA-256 exact du manifeste ;
   - l'OS et le build de référence.
4. La **signature de l'application** (Apple Developer ID / Authenticode) couvre cette liste.
   Aucun fichier de qualification n'est chargé à l'exécution.
5. En PRODUCTION, toute action absente de la liste compilée est refusée par l'application
   **et** par le helper privilégié macOS (`EC_UNQUALIFIED_IN_PRODUCTION`).
6. La clé O2 (commande Alliance) reste **distincte** et inchangée : elle protège une donnée
   externe, pas une propriété de build.

## Conséquence de séquencement

La qualification devient une propriété du binaire. E5 doit donc précéder le build de release :

1. gel de la **source** `S` ;
2. build `C_lab` depuis `S`, sans liste de production, pour E5 ;
3. campagne E5 sur les machines de référence ;
4. génération de `qualification/<os>.json` et revue ;
5. build `C_rel` depuis `S` + manifeste, signé et notarié ;
6. R6 sur `C_rel`, puis Phase C et PR8.

`C_lab` et `C_rel` partagent le même commit source ; seul le manifeste compilé diffère. Les
deux hashes, le commit et le digest des preuves sont enregistrés dans le manifeste de release.

## Conséquences sur les statuts

- Une action `PASS` dans le manifeste peut passer `TESTED_ON_IDENTIFIED_CONFIG` au moment du
  build `C_rel`.
- Une action absente, `FAIL` ou `SKIP` reste `IMPLEMENTED_UNTESTED` et refusée en PRODUCTION.
- Aucun statut ne peut être modifié sans un nouveau manifeste et un nouveau build.

## Ce qui est abandonné

- Clé Ed25519 de qualification, registre de clés publiques, signature détachée
  `AAK-EC-QUALIFICATION-V1`.
- Fichier runtime sous `<Clé A>/qualification/<os>.json` et permissions `0600`.
- Rotation, révocation et custody de la clé de qualification.

## Ce qui est conservé

- Les cinq contrôles E5 : pré-état, approbation unique, exécution, relecture indépendante,
  rollback/refus.
- Le digest des preuves, désormais compilé dans le binaire, enregistré dans le manifeste de
  release et le snapshot ; l’UI affiche le build, le digest et les actions qualifiées. La ligne
  dédiée du rapport final reste à ajouter.
- Le refus en PRODUCTION de toute action non qualifiée.
- La clé O2 et la signature de commande.

## Risque accepté

La liste compilée ne peut pas être mise à jour sans rebuild. C'est cohérent avec E5, qui se
déroule avant le gel de release. Si une autorité qualité distincte doit signer la liste, il
faudra revenir à une clé dédiée ; ce n'est pas le cas retenu pour la V1.
