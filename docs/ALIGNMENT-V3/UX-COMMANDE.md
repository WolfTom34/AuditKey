# UX-commande — Décisions de protection de la commande client

Statut : **décisions validées les 6 et 7 décembre 2026** par le porteur produit.
Emplacement : `docs/ALIGNMENT-V3/UX-COMMANDE.md`.

Périmètre : parcours client de commande, génération d'identité, protection du JSON,
récupération, rapport. Ne couvre pas la phase C, PR8 ni POST-PILOTE.

---

## 1. Contexte

Le client commande sur le site, remplit un formulaire, et reçoit une Clé A contenant
la commande. Le JSON contient l'identité de l'entreprise, le dirigeant, le contrat et
l'offre. Le client est **néophyte** : il ne doit manipuler ni clé, ni terminal, ni
fichier technique.

Objectif : **confidentialité**. Seul le détenteur du mot de passe de commande doit
pouvoir lire le JSON. Le vol de la Clé A seule ne doit pas permettre la lecture.

Décision de protection : **B1** — chiffrement X25519/age vers AAK, sans signature
Alliance. La provenance n'est pas vérifiée. La chaîne de build est supposée de confiance.

---

## 2. Décisions validées

| Réf. | Décision |
|---|---|
| U1 | La création d'identité est **intégrée au formulaire de commande** et invisible pour le client. |
| U2 | **Une identité X25519 par commande**, pas une identité par compte. |
| U3 | Le mot de passe de commande est **généré** (43 caractères base64url, CSPRNG). |
| U4 | L'identité privée est chiffrée avec ce mot de passe et stockée sur la Clé A sous `order/order-identity.age`. |
| U5 | Le navigateur génère l'identité, chiffre l'identité, et envoie au site **uniquement** la clé publique et l'identité chiffrée. Le mot de passe et la clé privée ne quittent jamais le navigateur. |
| U6 | Le pipeline de build chiffre `commande.json` vers la clé publique : `order/commande.age`. |
| U7 | Le binaire de l'application est **générique**. Le JSON n'est jamais compilé dans le binaire. |
| U8 | Pas de signature Alliance (B1). Aucun `commande.sig.json`, aucun `order_keys.rs` pour la commande. |
| U9 | À l'activation, l'application demande le mot de passe, déchiffre l'identité puis la commande, vérifie le schéma et les IDs, puis zéroise. |
| U10 | Le client peut **télécharger un unique fichier `recovery.json` en clair**, contenant le mot de passe généré et les métadonnées ; jamais la clé privée en clair. |
| U11 | Le rapport est protégé : paquet chiffré, sidecars PDF/JSON/MD en clair supprimés, version partageable expurgée. Le nom du dirigeant reste dans l'UI et dans le rapport interne chiffré. |

---

## 3. Parcours client

### 3.1 Première commande

```text
1. Le client remplit le formulaire entreprise / dirigeant / contrat.
2. Dernière étape : « Protégez votre commande ».
3. Le navigateur génère l'identité X25519 en arrière-plan.
4. Le site affiche un mot de passe généré, avec :
   - bouton copier ;
   - bouton télécharger le kit de récupération ;
   - case « J'ai sauvegardé mon kit ».
5. Le navigateur chiffre l'identité avec le mot de passe.
6. Le navigateur envoie au site : clé publique + identité chiffrée.
7. Le site enregistre la commande et déclenche le pipeline de build.
8. Le client reçoit la Clé A.
9. À l'activation, il saisit le mot de passe.
```

### 3.2 Commandes suivantes

Chaque commande a sa propre identité et son propre mot de passe. Le client doit
télécharger un kit de récupération par commande. Aucun geste technique supplémentaire.

### 3.3 Ce que le client ne voit jamais

- `age1…` ;
- `AGE-SECRET-KEY-1…` ;
- `commande.json` ;
- `order-identity.age` ;
- un terminal, OpenSSL ou `age-keygen`.

---

## 4. Parcours technique

```text
Navigateur
  ├─ génère X25519
  ├─ chiffre l'identité avec le mot de passe (scrypt/age)
  ├─ envoie clé publique + identité chiffrée
  └─ télécharge le kit de récupération

Site / back-office
  ├─ stocke clé publique + identité chiffrée + commande
  ├─ ne stocke jamais le mot de passe
  └─ ne peut pas déchiffrer l'identité

Pipeline de build
  ├─ chiffre commande.json vers la clé publique
  ├─ écrit order/commande.age
  ├─ écrit order/order-identity.age
  └─ installe le binaire générique

Clé A
  ├─ app/aak-tauri
  ├─ order/commande.age
  └─ order/order-identity.age

Application AAK à l'activation
  ├─ demande le mot de passe
  ├─ déchiffre order-identity.age
  ├─ déchiffre commande.age
  ├─ vérifie le schéma et les IDs
  ├─ affiche le récapitulatif
  └─ zéroise
```

---

## 5. Contenu de la Clé A

```text
Clé A/
  app/
    aak-tauri
  order/
    commande.age
    order-identity.age
```

Aucun `commande.json`, aucun `commande.sig.json`, aucun rapport en clair.

---

## 6. Récupération

### 6.1 Décision

Le client peut télécharger un **fichier de récupération en clair**. Deux formats
possibles, à figer :

- **Option 1** : un seul `recovery.json` contenant le mot de passe, l'`order_id`,
  la clé publique et l'identité chiffrée en base64.
- **Option 2** : deux fichiers — `recovery.json` (mot de passe + métadonnées) et
  `order-identity.age` (identité chiffrée).

Recommandation : **Option 1**, plus simple pour un néophyte, avec un avertissement
de sécurité explicite. Le fichier est un secret : toute personne qui le possède peut
lire la commande.

### 6.2 Contenu minimal

```json
{
  "schema": "AAK-ORDER-RECOVERY-V1",
  "orderId": "…",
  "createdAtUtcS": 1796600000,
  "publicKey": "age1…",
  "password": "…",
  "encryptedIdentityB64": "…",
  "instructions": "Conservez ce fichier hors de la Clé A. Sans lui, la commande est illisible."
}
```

Ne jamais inclure :

- la clé privée en clair (`AGE-SECRET-KEY-1…`) ;
- des données de carte bancaire ou d'authentification ;
- le contenu de la commande en clair.

### 6.3 Règles UX

- Téléchargement **obligatoire** avant confirmation de la commande.
- Case à cocher « J'ai téléchargé et sauvegardé mon kit ».
- Avertissement : « Ce fichier permet de lire votre commande. Ne le stockez pas sur la
  Clé A. Conservez-le dans un endroit sûr. »
- Le site ne stocke pas le mot de passe ; il ne peut pas régénérer le kit.
- Le site peut stocker l'identité chiffrée pour rééditer une Clé A, mais sans le mot
  de passe elle reste illisible.

### 6.4 Perte

- Mot de passe perdu : commande illisible, sans récupération.
- Kit perdu : même conséquence.
- Une nouvelle commande peut être chiffrée vers une nouvelle identité, mais l'ancienne
  reste perdue.

---

## 7. Rapport

Le rapport 9 sections contient l'identité entreprise et le nom du dirigeant. Décision :

- le paquet de rapport est chiffré ;
- les sidecars `report.pdf`, `report.json`, `report.md` en clair sont supprimés de la
  Clé A ;
- la version partageable est expurgée du nom du dirigeant ;
- la version interne chiffrée conserve le nom ;
- l'UI peut afficher le nom en mémoire, jamais dans un log, un snapshot ou un fichier
  en clair.

Cela transforme l'ancien point POST-PILOTE « rapport en clair » en exigence de
confidentialité pour ce parcours.

---

## 8. Points ouverts

| Réf. | Point | État |
|---|---|---|
| O1 | Fallback si le navigateur ne supporte pas X25519/age | **Proposition en attente de validation** : WASM age épinglé + page de blocage (voir §13) |
| O2 | Format de récupération : un ou deux fichiers | **Tranché : un seul `recovery.json`** |
| O3 | Génération/affichage du mot de passe : copier, télécharger, gestionnaire de mots de passe | À concevoir |
| O4 | Une identité par commande = plusieurs mots de passe et kits | UX à valider |
| O5 | Rétention du JSON en clair côté serveur | À minimiser ; chiffrer au plus tôt |
| O6 | Bibliothèque navigateur, CSP, intégrité du JS | À figer |
| O7 | Politique d'expurgation du rapport partageable | À valider |
| O8 | Tests d'acceptance du parcours navigateur | À définir |
| O9 | Réédition d'une Clé A sans le mot de passe | Impossible ; documenter |

---

## 9. Risques acceptés

| Risque | Décision |
|---|---|
| Pas de signature Alliance | Une personne avec la clé publique peut chiffrer un faux ordre. La chaîne de build doit être de confiance. |
| Kit de récupération en clair | Toute personne qui le possède peut lire la commande. Stockage hors Clé A obligatoire. |
| Mot de passe perdu | Commande définitivement illisible. |
| Clé A volée seule | Illisible sans le mot de passe. |
| Clé A + kit volés | Lecture possible. |
| Navigateur compromis | Le mot de passe ou la clé privée peut fuir. |
| X25519 non post-quantique | Limite documentée. |

---

## 10. Implications d'implémentation

| Élément | Changement |
|---|---|
| Site web | Génération d'identité navigateur, téléchargement du kit, stockage clé publique + identité chiffrée |
| Pipeline de build | Chiffrement `age` vers la clé publique, écriture des fichiers sur la Clé A |
| `order.rs` | Déchiffrement de l'identité puis de la commande |
| `SECRET_UI` | Purpose `ORDER_PASSPHRASE` |
| UI activation | Saisie du mot de passe, états d'erreur |
| Snapshot | Aucun clair, aucun nom de dirigeant |
| Rapport | Chiffrement, suppression des sidecars, expurgation |
| `order_keys.rs` | Supprimé pour la commande |
| Tests | Vecteurs chiffrés, mauvais mot de passe, altération, rotation, récupération |
| Documentation | `ORDER-PROTECTION-CONTRACT.md`, `UX-COMMANDE.md`, mise à jour O2/acceptance |

---

## 11. Non-goals

- Signature Alliance dans la commande.
- Clé privée sur le serveur ou dans le dépôt.
- JSON en clair sur la Clé A.
- Rapport en clair sur la Clé A.
- Identité par client ou par compte (décision : par commande).
- Récupération par le support sans le mot de passe.

---

## 12. Journal

| Date | Événement |
|---|---|
| 2026-12-04 | Premières décisions : B1, identité sur Clé A, binaire générique |
| 2026-12-06 | Validation UX : identité intégrée au formulaire, mot de passe généré, identité par commande, kit de récupération en clair, rapport protégé |
| 2026-12-07 | Format de récupération tranché : un seul `recovery.json`. Proposition de fallback navigateur soumise (§13). |

---

## 13. Fallback navigateur — proposition

Statut : **validé le 7 décembre 2026**. Le helper desktop n'est plus reporté : il entre dans le périmètre immédiat (voir §14).

### 13.1 Principe

Une seule implémentation age, compilée en **WebAssembly**, sert de chemin principal sur
tous les navigateurs modernes. Si WebAssembly ou la bibliothèque ne peut pas être chargé,
le parcours s'arrête sur une **page de blocage explicite** ; il n'y a **pas** de seconde
implémentation cryptographique et **pas** de génération de clé côté serveur.

### 13.2 Pourquoi ce choix

| Option | Verdict |
|---|---|
| WASM age épinglé | **Retenu** : même code que le pipeline et l'application, un seul format, large support |
| WebCrypto X25519 natif | Écarté comme chemin principal : support variable, deux codes à tester, intégration age complexe |
| Génération serveur | Écarté : le serveur verrait la clé privée, contraire à « seule AAK peut lire » |
| P-256/ECIES | Écarté : second profil cryptographique, plus de risque et de code |
| Helper desktop | **Retenu pour V1** : voir §14, pour les environnements où WebAssembly est indisponible |
| Passphrase symétrique de secours | Écarté : le serveur devrait connaître le mot de passe |

### 13.3 Chaîne de fallback

```text
1. Le site charge l'implémentation age WASM depuis sa propre origine.
   └─ version épinglée, hash SRI, CSP avec 'wasm-unsafe-eval'
2. Si le chargement réussit : génération X25519 + chiffrement de l'identité.
3. Si WebAssembly est indisponible ou si le hash échoue :
   └─ page de blocage : « Votre navigateur ne permet pas de protéger la commande. »
   └─ liens vers Chrome / Edge / Safari / Firefox à jour
   └─ numéro/contact support
   └─ aucune commande n'est validée sans kit de récupération
4. Si le client change de navigateur : reprise du formulaire, nouvelle tentative.
```

### 13.4 Contraintes de mise en œuvre

- Bibliothèque servie en **same-origin**, jamais depuis un CDN tiers.
- Version et SHA-256 épinglés ; vérification au chargement.
- CSP : `script-src 'self' 'wasm-unsafe-eval'` ; pas de script tiers sur la page de commande.
- Build reproductible du WASM ; audit de la bibliothèque.
- Aucun appel réseau depuis le WASM.
- Tests sur Safari, Chrome, Edge et Firefox, desktop et mobile.
- Test de charge scrypt sur appareil modeste : objectif < 5 s pour l'enveloppe d'identité.
- La page de blocage apparaît **avant** la saisie du formulaire, pas après paiement.

### 13.5 Critères d'acceptation

- [ ] Génération + chiffrement + déchiffrement de l'identité sur les quatre navigateurs.
- [ ] Hash WASM vérifié ; échec = page de blocage, jamais de clé serveur.
- [ ] Aucune clé privée ni mot de passe transmis au serveur.
- [ ] Page de blocage testée avec WebAssembly désactivé.
- [ ] Parcours de reprise après changement de navigateur.
- [ ] Aucun fallback silencieux vers un algorithme différent.

### 13.6 Décision validée

Le principe **WASM age épinglé + page de blocage** est validé, sans génération serveur ni
second profil cryptographique. Le helper desktop est ajouté au périmètre V1 (§14).

---

## 14. Helper desktop — spécification et plan

Statut : **dans le périmètre V1**, validé le 7 décembre 2026.

### 14.1 Rôle

Le helper est une petite application locale qui remplace la génération navigateur lorsque
WebAssembly est indisponible, ou lorsque le client préfère un outil local. Il produit les
mêmes artefacts que le navigateur :

- une identité X25519 ;
- un mot de passe généré ;
- une identité chiffrée ;
- un `recovery.json` ;
- une clé publique à transmettre au site.

Il ne transmet **jamais** la clé privée ni le mot de passe au serveur.

### 14.2 Cibles

| OS | Build | Architecture |
|---|---|---|
| macOS | 27.2.1 `26B131` | arm64 |
| Windows | 11 26H2 `26300.9974` | x64 |

Aucune élévation administrateur. Signature Apple/notarisation et Authenticode obligatoires.

### 14.3 UX

Trois écrans, aucun terme technique :

1. **Accueil** : « Cet assistant protège votre commande. La clé reste sur cet appareil. »
2. **Protection** :
   - génération en cours ;
   - mot de passe généré affiché une fois, avec bouton copier ;
   - téléchargement obligatoire de `recovery.json` ;
   - case « J'ai sauvegardé mon kit ».
3. **Envoi** :
   - « Envoyer au site » via un lien/one-time token ;
   - ou « Copier la clé publique » pour un collage manuel ;
   - confirmation « Votre commande est protégée ».
4. **Terminé** : rappel de conservation du kit, fermeture.

Le helper ne demande jamais de données bancaires, de code Alliance ou de mot de passe
existant.

### 14.4 Formats

`recovery.json` :

```json
{
  "schema": "AAK-ORDER-RECOVERY-V1",
  "orderId": "…",
  "createdAtUtcS": 1796600000,
  "publicKey": "age1…",
  "password": "…",
  "encryptedIdentityB64": "…",
  "helperVersion": "…",
  "instructions": "Conservez ce fichier hors de la Clé A."
}
```

Fichiers optionnels pour l’upload :

```text
order-public.age
order-identity.age
```

Les formats doivent être **identiques** à ceux du navigateur et du pipeline de build.

### 14.5 Sécurité

- Aucun réseau par défaut.
- Upload uniquement en HTTPS vers le site AAK, avec un **one-time token** lié au compte
  et à la commande, TTL 15 minutes, usage unique.
- Aucun télémétrie, aucun analytics, aucun auto-update.
- Clé privée et mot de passe uniquement en mémoire ; zéroisation après usage.
- Aucun secret dans les logs, fichiers temporaires ou rapports de crash.
- Le `recovery.json` est en clair : avertissement explicite, stockage hors Clé A.
- Binaire signé/notarisé, hash SHA-256 publié, SBOM inclus.
- Exécution sans admin ; hardened runtime macOS ; pas de service persistant.

### 14.6 Architecture

- Nouveau binaire workspace `aak-order-helper`.
- Crate partagée `aak-order-keygen` : X25519, age, scrypt, `recovery.json`.
- GUI Tauri minimale, réutilisant la toolchain et les scripts de packaging existants.
- Même version de la crate `age` que l’application et le pipeline.
- Aucun appel réseau hors upload explicite.
- Build macOS `.app`/DMG et Windows `.exe`/MSI, signés.

### 14.7 Flux d’upload

1. Le site génère un `key_upload_token` à usage unique pour la commande.
2. Le helper reçoit le token par lien `aak-order://key-upload?token=…` ou saisie manuelle.
3. Le helper poste uniquement :
   ```json
   {
     "orderId": "…",
     "publicKey": "age1…",
     "encryptedIdentityB64": "…",
     "helperVersion": "…"
   }
   ```
4. Le serveur vérifie le token, la taille, le schéma et le destinataire age, puis stocke.
5. En cas d’échec : collage manuel de la clé publique et upload des fichiers.

Aucun mot de passe, aucune clé privée, aucun JSON de commande ne transite.

### 14.8 Phasage

| Phase | Contenu |
|---|---|
| H1 | Crate `aak-order-keygen` + CLI + tests |
| H2 | GUI Tauri minimale, sauvegarde du kit, copier/coller |
| H3 | Endpoint d’upload + one-time token |
| H4 | Signature/notarisation, packaging, SBOM, gate release |
| H5 | Page de fallback du site + téléchargement du helper |
| H6 | Acceptance macOS/Windows, tests croisés navigateur/helper/app |

### 14.9 Tests

- Vecteurs de génération et de chiffrement.
- Déchiffrement de l’identité et de la commande.
- Mauvais mot de passe, ciphertext altéré, identité absente.
- `recovery.json` complet et lisible.
- Aucun réseau hors upload ; aucun secret dans les logs.
- Token expiré, token réutilisé, mauvais compte, taille excessive.
- Compatibilité croisée navigateur WASM ↔ helper ↔ application ↔ pipeline.
- Signature/notarisation, exécution sans admin.

### 14.10 Risques

| Risque | Parade |
|---|---|
| Nouvelle app signée à maintenir | Réutiliser la toolchain Tauri et les certificats existants |
| Malware ciblant le helper | Téléchargement same-origin, hash, signature, pas d’auto-update |
| Dérive de version crypto | Crate partagée + vecteurs croisés |
| Perte du kit | Même limite que le navigateur ; avertissement |
| Le helper devient un second profil | Interdit : même format age, mêmes tests |

### 14.11 Décisions à confirmer

1. **GUI** : Tauri (cohérent avec l’existant) ou `eframe` (plus léger) ?
2. **Upload** : token one-time + upload direct, avec collage manuel en secours ?
3. **Signature** : mêmes certificats Apple/Windows que l’application, bundle ID distinct ?
4. **Distribution** : page de téléchargement same-origin, hash publié, pas d’auto-update ?
5. **Périmètre OS** : macOS arm64 + Windows x64 pour la V1 ?

### 14.12 Journal

| Date | Événement |
|---|---|
| 2026-12-07 | Fallback navigateur validé ; helper desktop ajouté au périmètre V1 |

