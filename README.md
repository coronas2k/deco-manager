# Deco

Read-only macOS desktop monitor for TP-Link Deco mesh Wi-Fi networks, powered by your Deco unit's local TMP-over-SSH control channel.

Deco connects directly to a Deco unit on your LAN—no cloud relay and no demo data—and displays live mesh topology, connected clients, Wi-Fi radios, system health, speed test results, QoS bandwidth, parental control profiles, and message center alerts.

## Features

- **Dashboard** — Internet connectivity, WAN/LAN addresses, operation mode, Deco unit status, online client count, Wi-Fi summary, CPU/memory usage, QoS bandwidth, last router speed test, parental control profiles, and connection/sync error alerts.
- **Deco Units** — Mesh hierarchy ordered via depth-first traversal (main unit and satellites with indentation), backhaul signal levels, and firmware update badges.
- **Clients** — Sortable client table with search, per-unit filtering, live rates (formatted using the Deco app's kbps/Mbps/Gbps cascade), and Priority, Paused, and Offline badges.
- **Wi-Fi** — Main, Guest, IoT, and MLO network status with per-band channel and width details.
- **Messages** — Read-only message center list with formatted timestamps and unread badges.
- **Services** — LAN unit discovery combobox, TP-Link account sign-in, Keychain credential management (**Forget saved login**), and a collapsible TMP call log.
- **About** — Runtime data source, read-only policy, and active refresh mode summary.
- **Live refresh** — Pausable 15-second visibility-aware auto-refresh (enabled by default; toggled from the sidebar **Settings** menu alongside Light/Dark/System appearance), manual **Refresh data now**, and an `Updated HH:MM:SS` status indicator in page headers.

## Architecture

The repository has two parts:

```text
React UI (desktop/src)
  ↕ Tauri IPC (8 commands + "snapshot" event)
MeshHub (desktop/src-tauri)  ←→  macOS Keychain (credentials.rs)
  ↕ mpsc Cmd / Ev channels
Worker & Core (app/, crate `deco-desktop`)
  ↕ OpenSSH -L forward (<deco-ip>:20001 → 127.0.0.1:20002)
Deco unit TMP daemon (read-only)
```

- **`app/` (`deco-desktop`, Rust edition 2021)** — Core library crate and headless CLI helper:
  - `src/tmp.rs` — Read-only TMP-over-SSH transport, framing, and 12 business read opcodes (plus session `ALLOC` `0x0001`).
  - `src/worker.rs` — Background `mpsc` worker loop owning the SSH tunnel, discovery requests, and snapshot pulls.
  - `src/state.rs` — Defensive TMP payload parsers, DFS mesh tree ordering, and formatting helpers.
  - `src/dto.rs` — Serializable `UiSnapshot` DTO sent over Tauri IPC.
  - `src/api.rs` — LAN `/24` port-`20001` discovery (`discover_decos`), plus the earlier local LuCI HTTP protocol implementation kept as reference.
  - `src/main.rs` — Headless `--deco-find` LAN scanner CLI.
- **`desktop/` (Tauri 2 + React 19 + TypeScript + Vite 8 + Chakra UI v3)** — Desktop application (`productName: "Deco"`, `identifier: "com.nayef.deco"`, window `960x640`, minimum `860x600`).

## Prerequisites

- **macOS** — Required for the native macOS Keychain credential store (`keyring` with `apple-native-keyring-store`).
- **Rust toolchain** — `cargo` and `rustc` supporting Rust editions 2021 and 2024.
- **Node.js 22.12+** (22.12+, 24+, or 26+, matching `vitest` and `vite`) and `npm`.
- **OpenSSH `ssh` binary** — System `ssh` available on `PATH` (used by `app/src/tmp.rs` for the `-L` tunnel to port `20001`).
- **TP-Link Deco unit on your LAN** — Reachable on TCP port `20001`, along with your TP-Link account email and password.

## Quick Start

### Run the desktop app in development mode

```bash
cd desktop
npm install
npm run tauri dev
```

On first launch, open **Services**, scan or enter your Deco unit's IP address, and sign in with your TP-Link account email and password. On a successful sign-in, Deco saves the login to your macOS Keychain and connects automatically on subsequent launches.

### Build a release desktop bundle

```bash
cd desktop
npm run tauri build
```

### Run headless LAN discovery

Scan your local `/24` subnet for Deco units listening on port `20001` without sending any login attempts:

```bash
cd app
cargo run -- --deco-find
```

## Testing and Verification

Run all four checks before shipping changes:

```bash
# Core Rust library tests (42 tests)
cd app && cargo test --offline

# Tauri backend and Keychain codec tests (10 tests)
cargo test --offline --manifest-path desktop/src-tauri/Cargo.toml

# Frontend unit tests (22 Vitest tests)
cd desktop && npm test

# Frontend TypeScript check and production build
cd desktop && npm run build
```

## Security and Read-Only Design

- **Read-only protocol** — The sole live data channel is TMP-over-SSH (`app/src/tmp.rs`) using 12 read-only opcodes (`0x4001`, `0x4004`, `0x4009`, `0x400F`, `0x4010`, `0x4012`, `0x4028`, `0x40A0`, `0x4219`, `0x4270`, `0x42F0`, `0x4317`) after session allocation (`0x0001`). No write operations, Wi-Fi edits, or unit reboots are exposed.
- **Single-attempt authentication** — OpenSSH runs with `NumberOfPasswordPrompts=1` and `PubkeyAuthentication=no` to respect the Deco unit's per-unit failed-login lockout counter. The password is passed to `ssh` via a temporary `0700` ask-pass helper that is deleted immediately once the tunnel connects or fails.
- **Keychain storage and secret isolation** — Saved logins live only in the macOS Keychain (`desktop/src-tauri/src/credentials.rs`, service `"Deco"`, account `"login"`). `MeshHub` caches only the non-secret `{ host, email }` pair in memory; passwords never enter `UiSnapshot`, Tauri events, `Debug` output, or call logs, and keychain errors map to fixed strings. Use **Forget saved login** on the Services screen to remove the Keychain entry.
- **Minimal Tauri ACL and strict CSP** — `desktop/src-tauri/capabilities/default.json` allows only `core:default`, `opener:default`, and 8 application commands (`connect`, `disconnect`, `pull`, `discover`, `set_client_filter`, `saved_login`, `current_snapshot`, `forget_login`), with zero shell permissions. `desktop/src-tauri/tauri.conf.json` enforces a strict Content Security Policy (`default-src 'self'`, `connect-src ipc: http://ipc.localhost`, `object-src 'none'`, `frame-ancestors 'none'`).

## Documentation

- [`desktop/README.md`](desktop/README.md) — Tauri frontend/backend development, testing, and build instructions.
- [`CLAUDE.md`](CLAUDE.md) — Engineering guide, repository layout, verification commands, and project invariants.
- [`app/API.md`](app/API.md) — Deco service map and TMP-over-SSH opcode reference.
- [`app/MECHANICS.md`](app/MECHANICS.md) — Reverse-engineered Deco iOS app rules, formatting formulas, and protocol notes.
