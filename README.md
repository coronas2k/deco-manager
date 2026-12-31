# Deco

> **Status:** the app described here is the first version. It is kept in [`archive/`](archive/README.md) and still builds and passes its tests from there, while a rewrite for macOS, Windows, Linux, Android and iOS (Tauri 2, SolidJS, Solid UI) is prepared. The rewrite lives in `crates/`, `src-tauri/` and `src/`. It signs in to a router by itself, but this was never tried on a real one, and not every screen is finished; how to build it is in [`CLAUDE.md`](CLAUDE.md#rewrite), and its plans are in [`docs/platforms.md`](docs/platforms.md), [`docs/specifications/ui/`](docs/specifications/ui/README.md) and [`docs/specifications/protocol/`](docs/specifications/protocol/README.md).

Read-only macOS desktop monitor for TP-Link Deco mesh Wi-Fi networks, powered by your Deco unit's local TMP-over-SSH control channel.

Deco connects directly to a Deco unit on your LAN—no cloud relay and no demo data—and displays live mesh topology, connected clients, Wi-Fi radios, system health, speed test results, QoS bandwidth, parental control profiles, and message center alerts.

## Features

- **Dashboard** — Internet connectivity, WAN/LAN addresses, operation mode, Deco unit status, online client count, Wi-Fi summary, CPU/memory usage, QoS bandwidth, last router speed test, parental control profiles, and connection/sync error alerts.
- **Deco Units** — Mesh hierarchy ordered via depth-first traversal (main unit and satellites with indentation), per-unit CPU/RAM and live throughput, backhaul signal levels, wireless backhaul bands, unit LED schedule, auto-update, scheduled reboot, system timezone, and firmware catalog / update badges.
- **Clients** — Sortable client table with search, per-unit and online/offline filtering, linked Deco unit display, live rates (enriched by `client_list_speed` and formatted using the Deco app's kbps/Mbps/Gbps cascade), Priority/Paused/Private MAC/Offline badges, and blocked client list.
- **Wi-Fi** — Main, Guest, IoT, and MLO network status with per-band channel and width details, plus Fast Roaming (802.11r), Beamforming, and Client Isolation status.
- **Network** — Read-only IPv6, Secure DNS (DoH), UPnP, SIP ALG, IPTV/VLAN, Fixed WAN Port, MAC Clone, DDNS, LAN/DHCP Server pool, VPN Client, Internet Backup, DPI/AI-QoS, active DHCP leases, static DHCP reservations, port forwarding rules, and static routes.
- **Security** — Read-only HomeShield status, network quality scan result, access control mode & list, Family Time / Family Care status, parental control profiles with schedules/device counts, and blocked clients.
- **Messages** — Read-only message center list with formatted timestamps and unread badges.
- **Services** — LAN unit discovery combobox, TP-Link account sign-in, Keychain credential management (**Forget saved login**), and a collapsible TMP call log.
- **About** — Runtime data source, read-only policy, and active refresh mode summary.
- **Live refresh** — Pausable 15-second visibility-aware auto-refresh (enabled by default; toggled from the sidebar **Settings** menu alongside Light/Dark/System appearance), manual **Refresh data now**, and an `Updated HH:MM:SS` status indicator in page headers.

## Architecture

The repository has three layers:

```text
React UI (archive/desktop/src)
  ↕ Tauri IPC (8 commands + "snapshot" event)
MeshHub (archive/desktop/src-tauri)  ←→  macOS Keychain (credentials.rs)
  ↕ mpsc Cmd / Ev channels
Worker & Core (archive/app/, crate `deco-desktop`) — strictly read-only
  ↕ pydeco::DecoClient (reads only; `set` is never called)
Router Protocol Crate (archive/crates/pydeco, crate `pydeco` v0.2.0)
  ↕ OpenSSH -L forward (<deco-ip>:20001 → 127.0.0.1:20002)
Deco unit TMP daemon
```

- **`archive/crates/pydeco/` (`pydeco` v0.2.0, Rust edition 2021, MIT)** — Standalone Rust port of [`mthsg/pydeco`](https://github.com/mthsg/pydeco) centralizing all live router interactions:
  - `src/opcodes.rs` — Full v0.2.0 business-v2 registry (`73` `READ`, `66` `LIVE_CONFIRMED_READ`, `1` `PUSH` `client_notify` `0x4015`, `45` `WRITE` — `19` confirmed, `26` inferred), `op::*` constants, and lookup helpers.
  - `src/transport.rs` — OpenSSH `-L` tunnel (`20001` → `127.0.0.1:20002`, single-attempt auth, RAII `AskpassGuard` `0o700` cleanup), TMP type-5 / business-v2 framing, CRC-32, keep-alive echo, fragmentation reassembly, `ALLOC` token validation, and `CallRecord` audit log.
  - `src/client.rs` — `DecoClient` (`connect`, `get`, `get_op`, `raw`, `snapshot`, convenience shortcuts, and guarded `set` behind `WriteGuard`).
  - `src/discover.rs` — Passive `/24` LAN port-`20001` probe (`discover_decos`, `FoundDeco`, numeric IPv4 sort).
- **`archive/app/` (`deco-desktop`, Rust edition 2021)** — Core library crate and headless CLI helper, depending on `pydeco` (`../crates/pydeco`):
  - `src/tmp.rs` — Thin re-export facade over `pydeco`.
  - `src/worker.rs` — Background `mpsc` worker loop performing strictly read-only pulls over `pydeco::DecoClient` (`DecoClient::set` is never called), plus discovery requests.
  - `src/state.rs` — Defensive TMP payload parsers, DFS mesh tree ordering, and formatting helpers.
  - `src/dto.rs` — Serializable `UiSnapshot` DTO sent over Tauri IPC.
  - `src/api.rs` — Re-exports `CallRecord`, `FoundDeco`, and `discover_decos` from `pydeco`, while keeping the earlier local LuCI HTTP protocol implementation as historical reference.
  - `src/main.rs` — Headless `--deco-find` LAN scanner CLI.
- **`archive/desktop/` (Tauri 2 + React 19 + TypeScript + Vite 8 + Chakra UI v3)** — Desktop application (`productName: "Deco"`, `identifier: "com.nayef.deco"`, window `960x640`, minimum `860x600`).

## Prerequisites

- **macOS** — Required for the native macOS Keychain credential store (`keyring` with `apple-native-keyring-store`).
- **Rust toolchain** — `cargo` and `rustc` supporting Rust editions 2021 and 2024.
- **Node.js 22.12+** (22.12+, 24+, or 26+, matching `vitest` and `vite`) and `npm`.
- **OpenSSH `ssh` binary** — System `ssh` available on `PATH` (used by `archive/crates/pydeco/src/transport.rs` for the `-L` tunnel to port `20001`).
- **TP-Link Deco unit on your LAN** — Reachable on TCP port `20001`, along with your TP-Link account email and password.

## Quick Start

### Run the desktop app in development mode

```bash
cd archive/desktop
npm install
npm run tauri dev
```

On first launch, open **Services**, scan or enter your Deco unit's IP address, and sign in with your TP-Link account email and password. On a successful sign-in, Deco saves the login to your macOS Keychain and connects automatically on subsequent launches.

### Build a release desktop bundle

```bash
cd archive/desktop
npm run tauri build
```

### Run headless LAN discovery

Scan your local `/24` subnet for Deco units listening on port `20001` without sending any login attempts:

```bash
cd archive/app
cargo run -- --deco-find
```

## Testing and Verification

Run all six checks (121 automated tests total plus 11 visual screenshot baselines and the frontend production build) before shipping changes:

```bash
# pydeco router protocol crate tests (37 tests)
cargo test --offline --manifest-path archive/crates/pydeco/Cargo.toml

# Core Rust library tests & raw TMP-to-UiSnapshot parity contract (46 tests)
cd archive/app && cargo test --offline

# Tauri backend and Keychain codec tests (10 tests)
cargo test --offline --manifest-path archive/desktop/src-tauri/Cargo.toml

# Frontend unit tests (23 Vitest tests)
cd archive/desktop && npm test

# Frontend TypeScript check and production build
cd archive/desktop && npm run build

# Playwright E2E, raw TMP-to-UI parity & screenshot verification (5 tests, 11 baselines)
cd archive/desktop && npm run test:e2e
```

To intentionally refresh visual baselines after a UI change, run `cd archive/desktop && npm run test:e2e:update` and inspect the updated PNGs in `archive/desktop/e2e/__screenshots__/`. All six checks also run automatically on `macos-latest` in the "First version" job of `.github/workflows/ci.yml`, uploading the Playwright HTML report and any screenshot diffs as artifacts.

## Security and Read-Only Design

- **Centralized protocol crate, strictly read-only desktop app** — All live router communication lives in `archive/crates/pydeco` over TMP-over-SSH. While the standalone `pydeco` crate provides guarded writes behind `WriteGuard { confirm, allow_unconfirmed }` for library consumers, the Deco desktop app (`archive/app/src/worker.rs` + `archive/desktop/`) remains strictly read-only: it uses only read-only opcodes (live tier + periodic detail/config tier with graceful optional-opcode degradation) after session allocation (`0x0001`), never calls `DecoClient::set`, and exposes no write operations, Wi-Fi edits, or unit reboots.
- **Single-attempt authentication** — OpenSSH (`archive/crates/pydeco/src/transport.rs`) runs with `NumberOfPasswordPrompts=1` and `PubkeyAuthentication=no` to respect the Deco unit's per-unit failed-login lockout counter. The password is passed to `ssh` via a temporary `0o700` ask-pass helper owned by an RAII `AskpassGuard` that removes it on every exit or error path.
- **Keychain storage and secret isolation** — Saved logins live only in the macOS Keychain (`archive/desktop/src-tauri/src/credentials.rs`, service `"Deco"`, account `"login"`). `MeshHub` caches only the non-secret `{ host, email }` pair in memory; passwords never enter `UiSnapshot`, Tauri events, `Debug` output, or call logs, and keychain errors map to fixed strings. Use **Forget saved login** on the Services screen to remove the Keychain entry.
- **Minimal Tauri ACL and strict CSP** — `archive/desktop/src-tauri/capabilities/default.json` allows only `core:default`, `opener:default`, and 8 application commands (`connect`, `disconnect`, `pull`, `discover`, `set_client_filter`, `saved_login`, `current_snapshot`, `forget_login`), with zero shell permissions. `archive/desktop/src-tauri/tauri.conf.json` enforces a strict Content Security Policy (`default-src 'self'`, `connect-src ipc: http://ipc.localhost`, `object-src 'none'`, `frame-ancestors 'none'`).

## Documentation

- [`archive/crates/pydeco/README.md`](archive/crates/pydeco/README.md) — `pydeco` v0.2.0 Rust crate overview, module reference, usage examples, and MIT attribution.
- [`archive/desktop/README.md`](archive/desktop/README.md) — Tauri frontend/backend development, testing, and build instructions.
- [`CLAUDE.md`](CLAUDE.md) — Engineering guide, repository layout, verification commands, and project invariants.
- [`docs/platforms.md`](docs/platforms.md) — What differs between the five systems of the rewrite: permissions, background behaviour, login storage, minimum versions, signing.
- [`archive/app/API.md`](archive/app/API.md) — Deco service map and TMP-over-SSH opcode reference.
- [`archive/app/MECHANICS.md`](archive/app/MECHANICS.md) — Reverse-engineered Deco iOS app rules, formatting formulas, and protocol notes.
