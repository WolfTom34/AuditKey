# Décision D18 — Provenance des paquets REM07/REM22

Statut : **validée par le porteur produit**, 9 décembre 2026.
Références : `EC-PACKAGE-CATALOG.md`, `DECISIONS-D17.md`.

## Décision

1. Le catalogue `ec-packages/catalog.json` porte le signataire attendu :
   - `signerTeamId` (macOS, 10 alphanumériques) ;
   - `signerThumbprint` (Windows, 40 ou 64 hexadécimaux).
   Un paquet sans signataire est refusé en proposition.
2. Le paquet n’est jamais installé depuis le chemin fourni par le client :
   - macOS : copie root dans `/var/db/aak/ec-staging`, hash pendant la copie,
     `pkgutil --check-signature` avec Team ID attendu, `spctl --assess --type install` ;
   - Windows : dossier aléatoire `C:\ProgramData\AAK-ec-staging-<nonce>` créé sans
     `-Force`, contrôle anti-junction, ACL restreinte aux administrateurs et à SYSTEM
     (`icacls`), `Get-AuthenticodeSignature` valide avec le thumbprint attendu,
     `Get-FileHash` sur la copie.
3. L’installation utilise la copie stagée ; le hash et la signature sont revérifiés juste avant.
4. Le staging est nettoyé après l’opération ; un résidu est supprimé au démarrage suivant.
5. L’approbation reste liée au target d’origine, y compris le chemin, le digest et le
   signataire. Le staging ne modifie pas le digest approuvé.

## Conséquences

- Le catalogue existant doit être complété avec les signataires avant PRODUCTION.
- Les tests négatifs (paquet non signé, mauvais digest, mauvais Team ID/thumbprint) sont
  exécutables sans certificat ; le test positif nécessite un paquet réellement signé.
- Le rollback Windows MSI continue d’utiliser le chemin d’origine sur la Clé A ; le rollback
  MSU utilise le KB.
