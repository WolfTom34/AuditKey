# AAK — Empaquetage de l'application

Version : 1.0 — 19 novembre 2026
Statut : configuration prête ; aucun paquet signé ni notarié produit à ce jour.

## 1. Prérequis

| Élément | macOS | Windows 11 26H2 |
|---|---|---|
| Rust stable | requis | requis |
| Node.js + npm | requis | requis |
| WebView2 | fourni par macOS | requis (runtime Microsoft) |
| WiX / NSIS | — | installé par `tauri build` |

La construction se fait **sur la plateforme cible** : pas de compilation croisée.

## 2. Commandes

```bash
# Dépendances front
npm --prefix src-ui ci

# Vérification statique de l'empaquetage
./scripts/verify-package.sh

# Construction du paquet de la plateforme courante
npm --prefix src-ui run tauri build
```

Sorties :

- macOS : `src-tauri/target/release/bundle/macos/Alliance Audit Key.app` et `.dmg` ;
- Windows : `src-tauri/target/release/bundle/msi/` et `nsis/`.

## 3. Contenu de la configuration

`src-tauri/tauri.conf.json` fixe :

- `productName` : `Alliance Audit Key` ;
- `identifier` : `com.alliance.auditkey` ;
- `version` : `0.1.0` ;
- CSP restrictive : `default-src 'self'`, `script-src 'self'`, images limitées à `self` et `data:` ;
- icônes : `32x32.png`, `128x128.png`, `128x128@2x.png`, `icon.icns`, `icon.ico`.

## 4. Vérifications statiques

`scripts/verify-package.sh` refuse :

- un `bundle.active` à `false` ;
- une liste d'icônes vide ou un fichier d'icône absent ;
- une CSP absente ou trop permissive ;
- la présence de `.env`, `*.pem`, `*.key`, `*.p12`, `*.pfx` dans l'arbre d'empaquetage.

Il ne remplace pas une construction réelle : il vérifie les entrées.

## 5. Limites connues

- L'icône source fournie est en **128 px** ; les tailles supérieures sont interpolées. Une source
  1024 px est requise avant toute diffusion externe.
- Aucune signature de code, notarisation Apple ou signature Authenticode n'est configurée.
- Aucun paquet n'a été produit ni installé sur Windows 26H2 à ce jour.
- La construction Windows dépend de la toolchain de la Phase 3 (OD-3/OD-4).
