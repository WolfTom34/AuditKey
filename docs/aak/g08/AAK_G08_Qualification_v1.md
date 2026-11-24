# AAK G-08 — Plan de qualification

Version : 1.1 — 16 novembre 2026
Statut : **préparé, non exécuté**. macOS 27.2 est prêt pour campagne ; Windows 26H2 reste bloqué par la compatibilité `NOT_VERIFIED` du Dell Pro Tower QCT1250. Aucune campagne n’est déclarée `PASS` ou `QUALIFIED`.

## 1. Décisions

| Réf. | Décision |
|---|---|
| OD-3 | macOS **27.2.1 (26B131)** sur Mac15,6 / M3 Pro / 18 Go ; Windows **11 26H2 Pro x64 build 26300.9974** sur Dell Pro Tower QCT1250. Compatibilité Windows 26H2 `NOT_VERIFIED`. |
| OD-4 | Labo isolé sans Internet, VM/snapshots/rollback, preuves horodatées et hashées, rapport signé par le **responsable produit**. |

## 2. Champs exacts à fournir avant exécution

| Champ | Statut |
|---|---|
| Build macOS 27.2.1 (`26B131`) | `READY` |
| Modèle Mac Apple Silicon + RAM/stockage | `Mac15,6 / M3 Pro / 18 Go` |
| Build Windows 11 26H2 Pro x64 | `26300.9974` |
| Modèle PC physique + CPU/RAM/stockage | `Dell Pro Tower QCT1250 / Intel Core i5 / 32 Go DDR5 / 512 Go NVMe` |
| Topologie labo (LAN isolé, équipements témoins) | `192.168.50.0/24 ; ER605 WAN down ; TL-SG108E SPAN 7 ; Synology NAS .30 ; 4 imprimantes .51–.54` |
| Signataire et référence de rapport | responsable produit (décidé) |

Tant que l'installation physique OD-4 et la compatibilité Windows 26H2 restent ouvertes, la qualification reste `BLOCKED` ; aucun résultat ne peut être qualifié sur une configuration non identifiée.

## 3. Campagnes prévues

| Campagne | Domaine | Contenu | Statut |
|---|---|---|---|
| `C-HOST-MACOS` | Hôte | H-01..H-26 + H04-A sur macOS 27.2.1 (26B131) | `TO_RUN` |
| `C-HOST-WINDOWS` | Hôte | H-01..H-26 + H04-A sur Windows 11 26H2 Pro x64 | `TO_RUN` |
| `C-NETWORK` | Réseau | NET00–NET08, R-01–R-24, ScopeGuard, NET07 passif, R20 séparé | `TO_RUN` |
| `C-EC` | Remédiations | REM-01/02/04/06 ; REM-03/05 bloquées tant que les backends ne sont pas fermés | `PARTIAL` |
| `C-EXPORT` | Export | T1–T7, signature `TEST`, chiffrement des remises, publication relue, lecteur T1.1 | `TO_RUN` |
| `C-BACKUP` | Sauvegarde | Backup B réelle limitée `TEST`, hors secret, relecture/restauration | `TO_RUN` |
| `C-CRYPTO` | Crypto | Profil logiciel OD-1, Argon2id, tamper, absence de code brut | `TO_RUN` |
| `C-RETENTION` | Rétention | 12 mois/dernière activité, exception recette, purge simulée | `TO_RUN` |
| `C-OFFLINE` | Transverse | Aucun appel Internet, aucune télémétrie, aucune requête CVE distante | `TO_RUN` |
| `C-AUDIT` | Transverse | Journal, hash, horodatage, preuves, relecture, signature | `TO_RUN` |

## 4. Preuves attendues par campagne

- Identité de configuration : OS, build, architecture, modèle, ressources.
- Horodatage UTC et source de temps qualifiée.
- Commandes/API utilisées, budgets, résultat par contrôle.
- Hashes SHA-256 des preuves et des rapports.
- Statut par contrôle : `PASS`, `FAIL`, `BLOCKED`, `N/A` motivé, `NOT_RUN` explicite.
- Rapport signé par le responsable produit.
- Aucun secret, hash OS ou code dans les preuves.

## 5. Critères d'acceptation

- Tous les cas obligatoires applicables `PASS`.
- Aucun `NOT_RUN`/`BLOCKED` caché.
- Aucun critique/majeur ouvert sur le chemin publié : mauvaise cible, droit, fuite, faux succès, persistance de secret, troncature, rejeu.
- Configuration exacte identifiée (sinon `BLOCKED`).
- Échec négatif attendu correctement géré = `PASS` ; instrumentation cassée = `BLOCKED`.
- Preuves distinctes : source, accord, artefacts, reçu, Backup B.

## 6. Résultats et fichiers

- Plan machine : `reports/v1/acceptance/qualification-plan.toml`.
- Résultats par campagne : `reports/v1/acceptance/<campagne>.json`.
- Rapport final : `reports/v1/acceptance/F3-bilan.md`.
- Script Windows : `scripts/verify-windows.ps1` (smoke + résultats JSON).
- Test de plan/résultats : `crates/aak-collectors-real/tests/g08_campaign_results.rs`.

## 7. Ce qui peut être exécuté maintenant

- Les tests locaux macOS 27.2 sont désormais la référence ; aucune campagne G-08 n’est encore exécutée.
- La préparation du plan, du script Windows et du manifeste.
- **Pas** la qualification macOS 27.2, **pas** la qualification Windows 26H2, **pas** les campagnes réseau/EC réelles, tant que les builds, modèles et topologie ne sont pas fournis.

## 8. Références

- `docs/aak/AAK_Decisions_2026-11-05.md` OD-3/OD-4.
- `docs/aak/g02/AAK_G02_Adaptateurs_v1.md`, `g03`, `g04`, `g05`, `g06`.
- `docs/aak/corpus/AAK_Export_v2.md` (matrices T7).
- `reports/v1/acceptance/qualification-plan.toml`.
