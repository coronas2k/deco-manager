# CLAUDE.md

Project-level engineering guide for the Deco desktop monitor (`crates/pydeco/` + `app/` + `desktop/`).

## Repository Layout

- `crates/pydeco/` — Standalone Rust port of `pydeco` v0.2.0 (`github.com/mthsg/pydeco`, edition 2021, MIT) centralizing all live router interactions:
  - `crates/pydeco/src/lib.rs` — Public module exports and top-level re-exports (`DecoClient`, `WriteGuard`, `discover_decos`, `FoundDeco`, `CallRecord`, `ConnectOptions`, `DecoError`, `DecoTransport`, `DEFAULT_TIMEOUT`, `SSH_PORT`, `TMP_DAEMON`).
  - `crates/pydeco/src/opcodes.rs` — Complete v0.2.0 business-v2 opcode registry (`73` `READ`, `66` `LIVE_CONFIRMED_READ`, `1` `PUSH` `client_notify` `0x4015`, `45` `WRITE` — `19` confirmed, `26` inferred), `op::*` constants, and lookup helpers.
  - `crates/pydeco/src/transport.rs` — OpenSSH `-L` tunnel (`<host>:20001` → `127.0.0.1:20002`, single-attempt auth, RAII `AskpassGuard` `0o700` cleanup, configurable `ConnectOptions` `timeout` and optional `host_key_sha256` pinning via `ssh-keyscan` + `0o600` temp `known_hosts`), TMP type-5 / business-v2 framing, CRC-32, keep-alive echo, fragmentation reassembly, `ALLOC` token validation, and `CallRecord` audit log.
  - `crates/pydeco/src/client.rs` — `DecoClient` (`connect`, `connect_with_options`, `get`, `get_op`, `raw`, `snapshot`, convenience shortcuts, and guarded `set` requiring `WriteGuard { confirm, allow_unconfirmed }`).
  - `crates/pydeco/src/discover.rs` — Passive `/24` LAN port-`20001` discovery (`discover_decos`, `FoundDeco`, numeric IPv4 sort).
  - `crates/pydeco/README.md` — Crate overview, module reference, usage snippet, and MIT attribution.
- `app/` — Rust library crate `deco-desktop` (edition 2021, depends on `pydeco` at `../crates/pydeco`) + headless CLI binary (`--deco-find`):
  - `app/src/lib.rs` — Public module exports (`api`, `dto`, `state`, `tmp`, `worker`).
  - `app/src/tmp.rs` — Thin re-export facade over `pydeco` (`TmpClient`, `TmpErr`, `op`, `SSH_PORT`, `TMP_DAEMON`).
  - `app/src/worker.rs` — Background `mpsc` worker (`Cmd` / `Ev`) performing strictly read-only pulls over `pydeco::DecoClient` (`DecoClient::set` is never called) plus discovery requests.
  - `app/src/state.rs` — Payload parsers, DFS mesh hierarchy ordering, and formatting rules from the Deco iOS binary.
  - `app/src/dto.rs` — Serializable `UiSnapshot` DTO for the Tauri bridge.
  - `app/src/api.rs` — Re-exports `CallRecord`, `FoundDeco`, and `discover_decos` from `pydeco`, while retaining the historical local LuCI HTTP implementation and tests as reference.
  - `app/src/main.rs` — Headless `--deco-find` scanner entrypoint.
  - `app/API.md`, `app/MECHANICS.md` — Protocol map and reverse-engineered iOS app mechanics.
- `desktop/` — Tauri 2 + React 19 + TypeScript + Vite 8 + Chakra UI v3 desktop app (`productName: "Deco"`, `identifier: "com.nayef.deco"`, window `960x640`, min `860x600`):
  - `desktop/src-tauri/src/lib.rs` — `MeshHub`, `run_event_bridge`, auto-connect on startup, and the 8 Tauri commands.
  - `desktop/src-tauri/src/credentials.rs` — macOS Keychain storage (`keyring` with `apple-native-keyring-store`, service `"Deco"`, account `"login"`).
  - `desktop/src-tauri/capabilities/default.json` — Tauri ACL granting strictly `core:default`, `opener:default`, and the 8 app commands.
  - `desktop/src-tauri/tauri.conf.json` — Window geometry, build hooks, and strict CSP.
  - `desktop/src/App.tsx` — Navigation shell (9 screens), appearance menu, visibility-aware 15 s auto-refresh, and `snapshot` event listener.
  - `desktop/src/components/chrome.tsx` — Shared `Page`, `SyncStatus` (`Updated HH:MM:SS` + manual refresh), `Group`, and `GroupRow` primitives.
  - `desktop/src/lib/` — IPC wrapper (`mesh.ts`), TypeScript DTO types (`types.ts`), empty snapshot, formatting helpers, and Vitest unit tests.
  - `desktop/src/pages/` — `Dashboard`, `Units`, `Clients`, `Wifi`, `Network`, `Security`, `Messages`, `Services`, and `About`.
  - `desktop/e2e/` — Playwright E2E, raw TMP-to-UI parity, and screenshot verification suite (`app.spec.ts`, `tmp-parity.spec.ts`, `tauri-mock.ts`, `fixtures/snapshot.ts`, `fixtures/tmp-raw-payloads.json`, Rust-generated contract `fixtures/tmp-parity-snapshot.json`, and committed baselines in `__screenshots__/`), configured in `desktop/playwright.config.ts` and run in CI via `.github/workflows/ci.yml`.

## Build, Run, and Verify Commands

Run all verification commands from the repository root (or the indicated subdirectory):

| Purpose | Command |
|---|---|
| `pydeco` crate tests (37 tests) | `cargo test --offline --manifest-path crates/pydeco/Cargo.toml` |
| Core Rust tests & TMP-to-DTO parity (46 tests) | `cd app && cargo test --offline` |
| Tauri backend tests (10 tests) | `cargo test --offline --manifest-path desktop/src-tauri/Cargo.toml` |
| Frontend unit tests (23 tests) | `cd desktop && npm test` |
| Frontend type-check & build | `cd desktop && npm run build` |
| E2E, TMP-to-UI parity & screenshots (5 tests, 11 baselines) | `cd desktop && npm run test:e2e` |
| Update visual screenshot baselines | `cd desktop && npm run test:e2e:update` |
| Regenerate TMP parity snapshot contract | `cd app && UPDATE_TMP_PARITY_SNAPSHOT=1 cargo test --offline --test tmp_ui_parity` |
| Run Tauri desktop in dev mode | `cd desktop && npm run tauri dev` |
| Build release desktop bundle | `cd desktop && npm run tauri build` |
| Headless LAN discovery scan | `cd app && cargo run -- --deco-find` |

Always run all six verification commands (`crates/pydeco` tests, `app/` tests, `desktop/src-tauri` tests, `npm test`, `npm run build`, and `npm run test:e2e` — 121 automated tests total plus 11 visual screenshot baselines) before declaring a change complete.

## Non-Negotiable Project Invariants

1. **Centralize all live router interactions in `crates/pydeco`, and keep the desktop app strictly read-only.**
   - Every live router call goes through `crates/pydeco` (`<host>:20001` → `127.0.0.1:20002`, `ALLOC` `0x0001` + TMP business v2). While `pydeco` offers guarded writes behind `WriteGuard { confirm, allow_unconfirmed }` for library callers, `app/src/worker.rs` and the desktop app must never call `DecoClient::set` and must read exclusively via read-only opcodes (live tier + periodic detail tier with graceful optional-opcode degradation).
   - Do not expose write operations, Wi-Fi edits, or unit reboots in the desktop app, and do not re-enable live calls to the unit's HTTP LuCI web API.
2. **Never leak secrets into DTOs, events, logs, or error strings.**
   - Passwords must never enter `UiSnapshot`, emitted `"snapshot"` events, `CallRecord` entries, `Debug` representations (`SavedLogin::fmt` redacts `password`), or returned error messages (`credentials::keychain_message` maps `keyring::Error` to fixed strings).
   - `MeshHub::saved_login` stores only the non-secret `{ host, email }` summary (`SavedLoginView`).
3. **Keep the Tauri capability surface minimal and the CSP strict.**
   - `desktop/src-tauri/capabilities/default.json` must list only `core:default`, `opener:default`, and the 8 app commands: `connect`, `disconnect`, `pull`, `discover`, `set_client_filter`, `saved_login`, `current_snapshot`, `forget_login`.
   - Never add shell permissions to Tauri capabilities.
   - Keep the strict CSP in `desktop/src-tauri/tauri.conf.json` (`default-src 'self'`, `connect-src ipc: http://ipc.localhost`, `object-src 'none'`, `frame-ancestors 'none'`).
4. **Never touch the live macOS Keychain in unit tests.**
   - Unit tests in `desktop/src-tauri/src/credentials.rs` and `desktop/src-tauri/src/lib.rs` must only test pure codec/mapping helpers and injected `save_fn`/`delete_fn` closures. Do not call `credentials::load`, `credentials::save`, or `credentials::delete` from tests.
5. **Preserve `crates/pydeco`, `app/src/api.rs`, `app/src/tmp.rs`, and existing test suites.**
   - `crates/pydeco/src/discover.rs` owns active `/24` port-`20001` discovery (`discover_decos`), re-exported via `app/src/api.rs`; `app/src/api.rs` also retains the verified LuCI HTTP implementation and tests as reference, and `app/src/tmp.rs` remains a thin facade over `pydeco`. Do not delete or break them.
   - Keep `NumberOfPasswordPrompts=1`, `PubkeyAuthentication=no`, and RAII `AskpassGuard` cleanup of the `0o700` temporary SSH ask-pass helper in `crates/pydeco/src/transport.rs` so failed auth never burns extra attempts against the Deco lockout counter.
6. **Keep formatting rules faithful to `app/MECHANICS.md`.**
   - Client rates use the Deco iOS app's ÷1000 cascade (`kbps` / `Mbps` / `Gbps`, adaptive 0/1/2 decimals, `-1` → `"- - "` in Rust / `"- -"` in the UI).
   - Speed-test values format as `%.2f` Mbps (`"--"` at zero) with the decompiled result bands, score out of 60, and latency bands (100/200/300 ms).
   - Theme accent stays `#1BCFEB` (`desktop/src/theme.ts`).
