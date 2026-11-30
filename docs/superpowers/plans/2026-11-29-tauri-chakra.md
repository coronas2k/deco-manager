# Tauri + Chakra conversion

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the egui window with a Tauri 2 shell whose screens are React and Chakra UI v3, while the TMP-over-SSH session stays in the existing Rust crate.

**Architecture:** `app/` becomes a library that owns discovery, the TMP session, and the snapshot. A new `desktop/` Tauri app depends on that library. The webview calls five commands. Rust emits one `snapshot` event. The page never receives a shell permission and never spawns `ssh`.

**Tech Stack:** Tauri 2 (2.12 line), React, TypeScript, Vite, `@chakra-ui/react` v3, `@emotion/react`, `@tauri-apps/api`. Node 20 or newer. Rust edition stays 2021 in `app/`.

## Global Constraints

- Sign-in is the TP-Link account over SSH port 20001. One attempt per Connect.
- The account password is a command argument only. It is not logged, not stored, and not copied into an event payload.
- The webview capability allows only `connect`, `disconnect`, `pull`, `discover`, and `set_client_filter`. No `shell:allow-execute` and no `shell:allow-spawn`.
- A missing read renders "Not reported". A failed read names the failure. "No Deco units are connected to this network." is used only when `units_reported` is true and `units` is empty.
- QoS copy stays "QoS bandwidth setting". Reboot is not offered.
- Do not delete `tmp.rs`, `api.rs`, or the existing unit tests.
- Do not commit unless the owner asks. The commit steps below are for a later execution pass.

---

### Task 1: Library target for the mesh core

**Files:**
- Modify: `app/Cargo.toml`
- Modify: `app/src/main.rs` (keep the egui binary compiling until Task 6)
- Test: `app/src/lib.rs` (new)

**Interfaces:**
- Consumes: existing `tmp`, `state`, `api` modules
- Produces: crate `deco-desktop` as a library. `pub mod state; pub mod tmp; pub mod api;`

- [ ] **Step 1: Add the library target without removing the egui binary**

In `app/Cargo.toml`, under `[package]`, add:

```toml
[lib]
name = "deco_desktop"
path = "src/lib.rs"
```

- [ ] **Step 2: Create `app/src/lib.rs`**

```rust
pub mod api;
pub mod state;
pub mod tmp;
```

Move `mod api; mod state; mod tmp;` out of `main.rs` so the binary uses `deco_desktop::` or `use deco_desktop::{api, state, tmp};`. Leave `mod theme; mod ui;` in `main.rs`.

- [ ] **Step 3: Run the existing tests**

Run: `cargo test --offline` from `app/`
Expected: the current suite passes, including `apply_tmp_wan_reads_nested_status_and_ip`.

---

### Task 2: Tauri React shell with Chakra v3

**Files:**
- Create: `desktop/` via the React-TypeScript Tauri template
- Modify: `desktop/package.json`, `desktop/vite.config.ts`, `desktop/src/main.tsx`
- Create: `desktop/src/theme.ts`, `desktop/src/components/ui/provider.tsx`, `desktop/src/components/ui/color-mode.tsx`

**Interfaces:**
- Consumes: nothing from the mesh crate yet
- Produces: `Provider` wrapping `ChakraProvider` and `ColorModeProvider`. The window opens to a blank Chakra page that follows the system color mode.

- [ ] **Step 1: Scaffold**

From `/Users/nayef/projects/deco`:

```bash
npm create tauri-app@latest desktop -- --template react-ts --manager npm
```

If the CLI asks, choose TypeScript and npm. Do not add a UI kit in the template prompt.

- [ ] **Step 2: Install Chakra v3**

From `desktop/`:

```bash
npm install @chakra-ui/react@latest @emotion/react@latest
npm install -D vite-tsconfig-paths
```

`vite-tsconfig-paths` is the path setup the Chakra Vite guide specifies for Vite 7 and below. If `npm ls vite` reports Vite 8 or newer, drop that plugin and set `resolve.tsconfigPaths: true` in `vite.config.ts` instead.

- [ ] **Step 3: Point the Rust side at the mesh crate**

In `desktop/src-tauri/Cargo.toml` add:

```toml
deco-desktop = { path = "../../app" }
```

Leave the generated `tauri` and `tauri-build` versions the scaffold wrote. Do not pin an older Tauri 1 crate.

- [ ] **Step 4: Provider**

`desktop/src/theme.ts` defines a `createSystem` whose font stack is `system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif`. Brand cyan `#1BCFEB` is an accent token only. Page background, text, and borders come from Chakra's semantic color-mode tokens.

`desktop/src/components/ui/provider.tsx`:

```tsx
import { ChakraProvider } from "@chakra-ui/react"
import { ColorModeProvider } from "@/components/ui/color-mode"
import { system } from "@/theme"

export function Provider(props: React.PropsWithChildren) {
  return (
    <ChakraProvider value={system}>
      <ColorModeProvider>{props.children}</ColorModeProvider>
    </ChakraProvider>
  )
}
```

`color-mode.tsx` is the snippet from the Chakra dark-mode guide (`ColorModeProvider` composed around `next-themes`, with `useColorMode`). Wrap `desktop/src/main.tsx` in `<Provider>`.

Add `"paths": { "@/*": ["./src/*"] }` to `desktop/tsconfig.json` and the Vite path plugin from Step 2.

- [ ] **Step 5: Boot the window**

Run: `npm run tauri dev` from `desktop/`
Expected: a native window whose page uses the system font and switches with the macOS appearance. No mesh data yet.

---

### Task 3: Snapshot the UI can render

**Files:**
- Create: `app/src/dto.rs`
- Modify: `app/src/lib.rs`
- Test: `app/src/dto.rs` (`#[cfg(test)]`)

**Interfaces:**
- Consumes: `state::NetData`, `state::ConnState`
- Produces: `dto::UiSnapshot` with `Serialize` + `Deserialize`. Fields: `status` (`"disconnected" | "connecting" | "connected" | "failed"`), `host`, `error`, `network_name`, `mode`, `internet` (`"online" | "offline" | "unreported"`), `wan`, `units` (mac, nickname, model, ip, online, main, depth, firmware), `units_reported`, `clients` (name, kind, mac, ip, down_kbps, up_kbps, interface), `clients_reported`, `cpu` and `mem` as `Option<f64>`, `ssid`, `qos_down`, `qos_up`, `speedtest_label`, `message_count`, `sync_summary`, `log` (`{ when, endpoint, note, ok }`). No `Instant`. No password.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn unreported_internet_is_not_offline() {
    let mut net = crate::state::NetData::default();
    let snap = UiSnapshot::from_net(&net, "disconnected", "", None);
    assert_eq!(snap.internet, "unreported");
    net.internet.raw = "offline".into();
    net.internet.online = false;
    let snap = UiSnapshot::from_net(&net, "connected", "192.168.15.165", None);
    assert_eq!(snap.internet, "offline");
}
```

- [ ] **Step 2: Run it**

Run: `cargo test --offline --lib unreported_internet -- --exact` from `app/`
Expected: FAIL, `UiSnapshot` is not defined.

- [ ] **Step 3: Implement `UiSnapshot::from_net`**

Map `internet.raw` empty to `"unreported"`, case-insensitive `"online"` to `"online"`, any other non-empty raw value to `"offline"`. Copy `units_reported` and `clients_reported` through. CPU and memory are `Some` only when the performance read set them; add `performance_reported: bool` on `NetData` if that flag does not already exist, default false, set true in `apply_tmp_resource` and `apply_performance`.

- [ ] **Step 4: Run it**

Run: `cargo test --offline --lib unreported_internet -- --exact` from `app/`
Expected: PASS

---

### Task 4: Commands and one event

**Files:**
- Modify: `desktop/src-tauri/src/lib.rs` (the Tauri builder the scaffold generated)
- Modify: `desktop/src-tauri/capabilities/default.json`
- Create: `desktop/src/lib/mesh.ts`

**Interfaces:**
- Consumes: `deco_desktop::dto::UiSnapshot`, the existing worker command set (`Connect`, `Disconnect`, `Pull`, `Discover`, `SetClientFilter`)
- Produces:
  - `connect(host, email, account_password) -> Result<(), String>`
  - `disconnect() -> Result<(), String>`
  - `pull() -> Result<(), String>`
  - `discover() -> Result<(), String>`
  - `set_client_filter(mac: String) -> Result<(), String>`
  - event name `"snapshot"` with payload `UiSnapshot`
  - TypeScript `listenSnapshot(cb: (snap: UiSnapshot) => void): Promise<UnlistenFn>`

- [ ] **Step 1: Move the worker thread into Tauri setup**

Start one worker thread inside `setup`. Commands send on the same `mpsc` channel `main.rs` uses today. When the worker emits a snapshot, `app.emit("snapshot", dto)` on the main app handle. Do not call `std::process::Command` from the webview. SSH stays inside `tmp.rs`.

- [ ] **Step 2: Register only those five commands**

```rust
.invoke_handler(tauri::generate_handler![
    connect, disconnect, pull, discover, set_client_filter
])
```

- [ ] **Step 3: Capability**

`desktop/src-tauri/capabilities/default.json` permissions are `core:default` plus the five command identifiers the Tauri 2 ACL expects for commands in the app binary (`allow-connect`, `allow-disconnect`, `allow-pull`, `allow-discover`, `allow-set-client-filter`). Do not add a shell permission.

- [ ] **Step 4: Frontend client**

```ts
import { invoke } from "@tauri-apps/api/core"
import { listen, type UnlistenFn } from "@tauri-apps/api/event"
import type { UiSnapshot } from "@/lib/types"

export function connect(host: string, email: string, accountPassword: string) {
  return invoke<void>("connect", { host, email, accountPassword })
}
export function listenSnapshot(cb: (snap: UiSnapshot) => void): Promise<UnlistenFn> {
  return listen<UiSnapshot>("snapshot", (event) => cb(event.payload))
}
```

`accountPassword` is the serde rename of `account_password` (Tauri's default camelCase). The TypeScript `UiSnapshot` matches Task 3 field for field.

- [ ] **Step 5: Headless check**

Run: `cargo test --offline --manifest-path desktop/src-tauri/Cargo.toml`
Expected: the app crate tests still pass through the path dependency. A missing command name fails this build.

---

### Task 5: Chakra shell

**Files:**
- Create: `desktop/src/App.tsx`, `desktop/src/pages/Services.tsx`
- Modify: `desktop/src/main.tsx`

**Interfaces:**
- Consumes: `listenSnapshot`, `connect`, `discover`, `disconnect`, `pull`
- Produces: the signed-in shell later pages render inside

- [ ] **Step 1: Layout**

`App` is a `Flex` with `minH="100vh"`. The sidebar is a `Stack` of `Button`s: Dashboard, Deco Units, Clients, Wi-Fi, Messages, Services, About. The selected button uses `variant="subtle"`. The content pane is a `Box` with `p="6"` and `maxW="1120px"`.

Services is the first page, because it is the connect path:

- `Field.Root` + `Input` for Deco address and account email
- `Field.Root` + `Input` `type={show ? "text" : "password"}` and a `Button` labeled Show or Hide
- `Button` Connect, `Button` variant outline Find my Deco
- found units as a `Wrap` of `Button`s that fill the address
- `Button` Refresh data now and Disconnect, rendered only when `status === "connected"`
- errors in a `Text` with `color="fg.error"`

- [ ] **Step 2: Color mode**

A segmented control in the sidebar footer: Light, Dark, System. It calls `setColorMode` from `useColorMode`. The choice is for this window only. Do not write it to disk in this task.

- [ ] **Step 3: Run the window**

Run: `npm run tauri dev` from `desktop/`
Expected: Connect, Show, and Find my Deco are visible without scrolling on a 860×600 window. A failed connect shows the Rust error string and does not show an empty mesh.

---

### Task 6: The other six pages

**Files:**
- Create: `desktop/src/pages/Dashboard.tsx`, `Units.tsx`, `Clients.tsx`, `Wifi.tsx`, `Messages.tsx`, `About.tsx`

**Interfaces:**
- Consumes: `UiSnapshot` from Task 3
- Produces: one sentence per empty, loading, and failure state

Each page is a `Stack gap="6"`.

- Dashboard: a `Card` whose heading is `Internet: Not reported`, `Internet: Online`, or `Internet: Offline` from `snapshot.internet`. `SimpleGrid columns={{ base: 1, md: 2 }}` for units online, clients online, SSID, and CPU/RAM. CPU/RAM text is `Not reported` when `cpu === null`. QoS text is prefixed `QoS bandwidth setting`.
- Units: if `!units_reported` and `sync_summary` is set, one `Alert` with that summary. If `units_reported && units.length === 0`, the sentence `No Deco units are connected to this network.` Otherwise a `Stack` of `Card`s, indented by `depth * 16px`, title nickname or `Main Deco` / `Deco satellite`.
- Clients: a `Table.Root` with name, type, connection, IP, MAC, down, up. Empty reported list: `No clients reported by the unit.`
- Wi-Fi: SSID, guest, bands. Empty SSID with no successful wifi read: `Not reported`.
- Messages: count and the existing read-only note. No approve or reject buttons.
- About: three lines. Data source is the TMP channel over SSH. Writes: none. Refresh: the Rust worker emits a snapshot on connect and on Refresh data now.

- [ ] **Step 1: Implement the six files using only those states**

Do not render `0%` for a null CPU. Do not render the empty-mesh sentence when `units_reported` is false.

- [ ] **Step 2: Visual check**

Run: `npm run tauri dev` from `desktop/`
Expected: at 860px wide, no card text is clipped. The sidebar and the page scroll independently (`overflowY="auto"` on the content pane).

---

### Task 7: Make the Tauri app the one you launch

**Files:**
- Modify: `app/src/main.rs` so `cargo run` in `app/` prints that the window lives in `desktop/` and exits 0, unless `--deco-find` is passed
- Modify: `app/API.md` section 7 and `app/MECHANICS.md` the TMP-only paragraph, one sentence each: the window is the Tauri app in `desktop/`
- Keep `--deco-find` working from `app/` with no window and no login

- [ ] **Step 1: Gate the egui binary**

```rust
fn main() {
    if std::env::args().any(|a| a == "--deco-find") {
        // existing discover_decos path, unchanged
        return;
    }
    eprintln!("The window is the Tauri app. From desktop/: npm run tauri dev");
}
```

Delete the eframe startup only after `npm run tauri dev` has shown Services. Leave `ui.rs` and `theme.rs` on disk until that check passes, then remove them and the `eframe`, `egui`, and `image` dependencies in the same change.

- [ ] **Step 2: Tests**

Run: `cargo test --offline` from `app/`
Expected: PASS. The egui widget tests, if any lived only in `ui.rs`, go away with that file. The `state` and `dto` tests stay.

---

## Self-review

- Stack coverage: Tauri 2 shell, Chakra v3 provider, React pages, Rust core, capability list, and the egui retirement are each a task.
- The password never appears in `UiSnapshot` or the `snapshot` event.
- `units_reported` is the same flag the egui UI already uses, so the empty-mesh sentence cannot regress.
- Chakra component names used here (`ChakraProvider`, `Field.Root`, `Input`, `Button`, `Flex`, `Stack`, `Card`, `Table.Root`, `SimpleGrid`, `Alert`, `Wrap`, `Text`) are the v3 names. No v2 `ChakraProvider` theme prop and no `useColorMode` from `@chakra-ui/react` v2.
