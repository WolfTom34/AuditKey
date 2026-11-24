# AAK Cockpit (Tauri 2 + TypeScript)

## Development

```bash
npm install
npm run dev          # browser preview with MockBridge (development only)
npm run tauri dev    # Tauri 2 desktop shell
```

`npm run dev` is a browser-only demonstration: it never touches Clé A/B and always displays the
`SIMULATED (TEST)` origin. The real shell is `npm run tauri dev`.

## Verification

```bash
npm run typecheck
npm run test
npm run build
npx tauri build --no-bundle
```

## Mission creation

The first screen asks for the two mounted volume directories (`Clé A`, `Clé B`), the audit/key/asset
identifiers, the Envelope ID, the environment (`TEST` / `PRODUCTION`) and the target OS. The
directories must already exist; the backend refuses missing or unbound volumes.

Two actions are available:

- **Créer la mission** provisions a fresh mission on `Clé A` (refused if a credential record already
  exists).
- **Ouvrir une mission existante** restores the latest verified snapshot without reprovisioning;
  the user must re-authenticate because secrets/handles are never restored. Before D04 the screen
  keeps the limited bootstrap authority (D01-D04 only); after D04/D07 it asks for the Director and/or
  Auditor code. At Stage 8 both role sessions are required for validation and publication.
- **Réconciliation** : une intention durable laissée par une opération interrompue ouvre l’écran
  « Réconcilier l’interruption » ; l’événement interrompu n’est jamais rejoué.
- **Renouvellement auditeur** : un code expiré ou perdu est renouvelé par le dirigeant, avec un
  nouvel epoch, une nouvelle remise et un nouveau D07, y compris après le passage en réseau/postes.

## Security notes

- Raw codes and the export secret are only handled by the isolated `SECRET_UI` modal.
- No secret is stored in `localStorage`, `sessionStorage`, projections, or Alfred context.
- The production bundle refuses to start outside Tauri instead of falling back to the mock.
