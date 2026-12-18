# CLAUDE.md

Project-level engineering guide for the Deco desktop monitor (`app/` + `desktop/`).

## Repository Layout

- `app/` — Rust library crate `deco-desktop` (edition 2021) + headless CLI binary (`--deco-find`):
  - `app/src/lib.rs` — Public module exports (`api`, `dto`, `state`, `tmp`, `worker`).
  - `app/src/tmp.rs` — Sole live data channel: TMP-over-SSH client (`<host>:20001` → `127.0.0.1:20002`, `ALLOC` `0x0001` + 12 read opcodes).
  - `app/src/worker.rs` — Background `mpsc` worker (`Cmd` / `Ev`) managing SSH sessions, discovery, and snapshot pulls.
  - `app/src/state.rs` — Payload parsers, DFS mesh hierarchy ordering, and formatting rules from the Deco iOS binary.
  - `app/src/dto.rs` — Serializable `UiSnapshot` DTO for the Tauri bridge.
  - `app/src/api.rs` — Local `/24` port-`20001` discovery (`discover_decos`) plus historical local LuCI HTTP implementation and tests kept as reference.
  - `app/src/main.rs` — Headless `--deco-find` scanner entrypoint.
  - `app/API.md`, `app/MECHANICS.md` — Protocol map and reverse-engineered iOS app mechanics.
- `desktop/` — Tauri 2 + React 19 + TypeScript + Vite 8 + Chakra UI v3 desktop app (`productName: "Deco"`, `identifier: "com.nayef.deco"`, window `960x640`, min `860x600`):
  - `desktop/src-tauri/src/lib.rs` — `MeshHub`, `run_event_bridge`, auto-connect on startup, and the 8 Tauri commands.
  - `desktop/src-tauri/src/credentials.rs` — macOS Keychain storage (`keyring` with `apple-native-keyring-store`, service `"Deco"`, account `"login"`).
  - `desktop/src-tauri/capabilities/default.json` — Tauri ACL granting strictly `core:default`, `opener:default`, and the 8 app commands.
  - `desktop/src-tauri/tauri.conf.json` — Window geometry, build hooks, and strict CSP.
  - `desktop/src/App.tsx` — Navigation shell (7 screens), appearance menu, visibility-aware 15 s auto-refresh, and `snapshot` event listener.
  - `desktop/src/components/chrome.tsx` — Shared `Page`, `SyncStatus` (`Updated HH:MM:SS` + manual refresh), `Group`, and `GroupRow` primitives.
  - `desktop/src/lib/` — IPC wrapper (`mesh.ts`), TypeScript DTO types (`types.ts`), empty snapshot, formatting helpers, and Vitest unit tests.
  - `desktop/src/pages/` — `Dashboard`, `Units`, `Clients`, `Wifi`, `Messages`, `Services`, and `About`.

## Build, Run, and Verify Commands

Run all verification commands from the repository root (or the indicated subdirectory):

| Purpose | Command |
|---|---|
| Core Rust tests (42 tests) | `cd app && cargo test --offline` |
| Tauri backend tests (10 tests) | `cargo test --offline --manifest-path desktop/src-tauri/Cargo.toml` |
| Frontend unit tests (22 tests) | `cd desktop && npm test` |
| Frontend type-check & build | `cd desktop && npm run build` |
| Run Tauri desktop in dev mode | `cd desktop && npm run tauri dev` |
| Build release desktop bundle | `cd desktop && npm run tauri build` |
| Headless LAN discovery scan | `cd app && cargo run -- --deco-find` |

Always run all four verification commands (`app/` tests, `desktop/src-tauri` tests, `npm test`, and `npm run build`) before declaring a change complete.

## Non-Negotiable Project Invariants

1. **Read-only TMP-over-SSH is the sole live data channel.**
   - Every live screen reads exclusively through `app/src/tmp.rs` (port `20001` → `127.0.0.1:20002`, `ALLOC` + 12 read opcodes).
   - Do not expose write operations, Wi-Fi edits, or unit reboots, and do not re-enable live calls to the unit's HTTP LuCI web API.
2. **Never leak secrets into DTOs, events, logs, or error strings.**
   - Passwords must never enter `UiSnapshot`, emitted `"snapshot"` events, `CallRecord` entries, `Debug` representations (`SavedLogin::fmt` redacts `password`), or returned error messages (`credentials::keychain_message` maps `keyring::Error` to fixed strings).
   - `MeshHub::saved_login` stores only the non-secret `{ host, email }` summary (`SavedLoginView`).
3. **Keep the Tauri capability surface minimal and the CSP strict.**
   - `desktop/src-tauri/capabilities/default.json` must list only `core:default`, `opener:default`, and the 8 app commands: `connect`, `disconnect`, `pull`, `discover`, `set_client_filter`, `saved_login`, `current_snapshot`, `forget_login`.
   - Never add shell permissions to Tauri capabilities.
   - Keep the strict CSP in `desktop/src-tauri/tauri.conf.json` (`default-src 'self'`, `connect-src ipc: http://ipc.localhost`, `object-src 'none'`, `frame-ancestors 'none'`).
4. **Never touch the live macOS Keychain in unit tests.**
   - Unit tests in `desktop/src-tauri/src/credentials.rs` and `desktop/src-tauri/src/lib.rs` must only test pure codec/mapping helpers and injected `save_fn`/`delete_fn` closures. Do not call `credentials::load`, `credentials::save`, or `credentials::delete` from tests.
5. **Preserve `app/src/api.rs`, `app/src/tmp.rs`, and existing test suites.**
   - `app/src/api.rs` owns active `/24` port-`20001` discovery (`discover_decos`) and retains the verified LuCI HTTP implementation and tests as reference. Do not delete or break it.
   - Keep `NumberOfPasswordPrompts=1`, `PubkeyAuthentication=no`, and immediate deletion of the `0700` temporary SSH ask-pass helper in `app/src/tmp.rs` so failed auth never burns extra attempts against the Deco lockout counter.
6. **Keep formatting rules faithful to `app/MECHANICS.md`.**
   - Client rates use the Deco iOS app's ÷1000 cascade (`kbps` / `Mbps` / `Gbps`, adaptive 0/1/2 decimals, `-1` → `"- - "` in Rust / `"- -"` in the UI).
   - Speed-test values format as `%.2f` Mbps (`"--"` at zero) with the decompiled result bands, score out of 60, and latency bands (100/200/300 ms).
   - Theme accent stays `#1BCFEB` (`desktop/src/theme.ts`).
