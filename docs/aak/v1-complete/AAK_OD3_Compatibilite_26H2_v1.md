# AAK — Vérification de compatibilité Windows 11 26H2

Version : 1.1 — 16 novembre 2026
Objet : Dell Pro Tower QCT1250, Windows 11 26H2 Pro x64 build 26300.9974.
Statut : **`NOT_VERIFIED`** — la compatibilité 26H2 n'est pas établie par la source constructeur consultée.

## 1. Configuration examinée

| Élément | Valeur |
|---|---|
| Modèle | Dell Pro Tower QCT1250 |
| CPU | Intel Core i5 (modèle exact à confirmer) |
| RAM | 32 Go DDR5 |
| Stockage | 512 Go PCIe NVMe |
| OS d'usine | Windows 11 Pro 25H2 |
| OS cible | Windows 11 26H2 Pro x64 |
| Build cible | 26300.9974 |
| Architecture | x86_64 |

## 2. Sources consultées

- Dell — *Dell Laptop, Tablet, and Desktops Tested for Windows 11 Compatibility*, KB 000054430, version 60, dernière modification **7 octobre 2026** :
  <https://www.dell.com/support/kbdoc/en-us/000054430/dell-windows-as-a-service-waas-supported-products>
- Microsoft — *An IT pro's guide to Windows 11, version 26H2* :
  <https://techcommunity.microsoft.com/blog/windows-itpro-blog/an-it-pro%E2%80%99s-guide-to-windows-11-version-26h2/4559760>
- Microsoft — *Windows 11, version 26H2 known issues* :
  <https://learn.microsoft.com/windows/release-health/status-windows-11-26h2>

## 3. Constat

La matrice Dell KB 000054430 (version 60) présente les colonnes :

- N-1 : Windows 11 **24H2** ;
- N : Windows 11 **25H2**.

La ligne **Dell Pro Tower QCT1250** est marquée `Yes` pour 24H2 et 25H2. **Aucune colonne 26H2 n'est présente.** Dell ne publie plus de liste de test version-vers-version depuis Windows 11 23H2.

Microsoft indique que Windows 11 26H2 est disponible pour les appareils éligibles. La compatibilité de la configuration exacte doit donc être établie par un test d'installation AAK, pas seulement par une ligne Dell.

## 4. Conclusion

La compatibilité du Dell Pro Tower QCT1250 avec Windows 11 **26H2 build 26300.9974** est **`NOT_VERIFIED`**. Elle ne peut pas être déclarée `VERIFIED` sur la base de cette source.

## 5. Conditions pour lever le blocage

1. Confirmation écrite Dell pour le Dell Pro Tower QCT1250 et Windows 11 26H2 ; ou
2. Installation de 26H2 build 26300.9974 sur la machine dédiée, avec preuve de démarrage, pilotes, TPM/Secure Boot et collecte AAK ; ou
3. Décision explicite de changer de modèle Windows pour une configuration listée 26H2.

Tant que l'une de ces conditions n'est pas remplie, `compatibility_26h2` reste `NOT_VERIFIED` et la campagne Windows reste `BLOCKED`.

## 6. Ce que cette vérification ne fait pas

- Elle ne conclut pas à l'incompatibilité.
- Elle ne remplace pas un test d'installation.
- Elle ne qualifie pas Windows 26H2.
- Elle ne modifie pas la référence macOS 27.2.
