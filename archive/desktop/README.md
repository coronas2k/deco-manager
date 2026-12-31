# Deco Desktop (`desktop/`)

Tauri 2 + React 19 + TypeScript + Vite 8 + Chakra UI v3 desktop shell for the Deco mesh Wi-Fi monitor, backed by the `deco-desktop` Rust crate in [`../app`](../app).

For full architecture, protocol details, and security invariants, see the root [`README.md`](../README.md) and [`CLAUDE.md`](../CLAUDE.md).

## Prerequisites

- macOS (native Keychain credential store via `keyring`)
- Rust toolchain (`cargo` / `rustc`, edition 2024)
- Node.js 22.12+ (22.12+, 24+, or 26+) and `npm`
- System OpenSSH `ssh` binary on `PATH`

## Development

Install frontend dependencies and launch the Tauri desktop window:

```bash
npm install
npm run tauri dev
```

You can also run Vite on its own (`npm run dev`, served at `http://localhost:1420`) to inspect UI layout in a browser, though Tauri IPC commands and live Deco connectivity require `npm run tauri dev`.

## Testing and Building

```bash
# Frontend unit tests (23 Vitest tests)
npm test

# TypeScript type-check and production frontend build (tsc && vite build)
npm run build

# Playwright E2E, raw TMP-to-UI parity & screenshot verification (5 tests, 11 baselines)
npx playwright install chromium   # first run only
npm run test:e2e

# Update committed screenshot baselines after intentional UI changes
npm run test:e2e:update

# Tauri Rust backend and Keychain codec tests (10 tests)
cargo test --offline --manifest-path src-tauri/Cargo.toml

# Production desktop application bundle
npm run tauri build
```

Also run `cargo test --offline` in `../app` when modifying shared Rust code in `deco-desktop`.

## Key Files

- `src/App.tsx` — Sidebar navigation (9 screens), appearance & 15 s auto-refresh Settings menu, and `snapshot` event subscription.
- `src/pages/` — `Dashboard`, `Units`, `Clients`, `Wifi`, `Network`, `Security`, `Messages`, `Services`, and `About`.
- `src/lib/mesh.ts` — Typed wrappers around the 8 Tauri IPC commands and `"snapshot"` listener.
- `src-tauri/src/lib.rs` — `MeshHub`, worker event bridge, Keychain auto-connect, and Tauri command handlers.
- `src-tauri/src/credentials.rs` — macOS Keychain load/save/delete and redaction helpers.
- `src-tauri/capabilities/default.json` — Strict window ACL (8 custom commands; zero shell permissions).
- `src-tauri/tauri.conf.json` — App identity (`com.nayef.deco`), window sizing (`960x640`, min `860x600`), and strict CSP.
