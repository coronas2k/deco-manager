# CLAUDE.md

Deco is a monitor for TP-Link Deco mesh Wi-Fi, for macOS, Windows, Linux, Android and iOS, and in a browser through a small server on the home network. It talks to the router on the local network only. It reads, and every version can also send the changes of rule 1.

**Status: in development.** It signed in to a real Deco for the first time on 2026-12-31, as the web version. It uses Tauri 2, SolidJS 2, Solid UI and a Rust core. Everything marked *planned* does not exist yet. Whoever builds it removes the mark in the same commit.

## Sources of truth

| Topic | Source |
|---|---|
| Router protocol, sessions, login lock, polling | `docs/specifications/protocol/` (start with its `README.md`) |
| Expanded safe-write implementation specification (Rule 1) | `docs/specifications/safe-writes-implementation.md` |
| Pages, wording, colours, accessibility. `mockup.html` there is a copy of the mock app, which decides how things look | `docs/specifications/ui/` |
| What differs per system: permissions, background, login storage, minimum versions, signing. The web target and its access rules | `docs/platforms.md` |
| Rate, speed-test and latency formatting | `docs/MECHANICS.md`, with the exception in rule 6 |
| Expected parsing results | `fixtures/`: recorded router replies and the snapshot they produce |

If a specification disagrees with this file, this file wins. Report the conflict.

The protocol specification describes everything an existing control panel does, including router changes. Skip every item tagged `WRITE`, except those that a safe change of rule 1 needs. For phones, `docs/platforms.md` replaces its section on Android: that describes a different kind of app. For the web target, the section "Web" of `docs/platforms.md` wins over the panel's own server, accounts and storage.

### Clean room

The new connection code is written from the protocol specification, not from the panel it describes. Do not open the repository, packages, releases, screenshots or forks of any other Deco panel, monitor or client, and do not ask a person or tool to look something up there. The specification's `README.md` has the full rules. If the specification is unclear, record the question and ask for the specification to be corrected.

## Layout

| Path | Holds |
|---|---|
| `crates/pydeco/` | All contact with the router: the list of reads, search, discovery, in-process SSH and framing. `Router` is the entry point; `Connector` and `Link` are the traits to test against. The feature `simulator` adds a simulated router on loopback, for tests only: never switch it on in a release build. `change.rs` is the complete list of changes. `RawReply` is a reply that still holds its passwords: only a change is built from it |
| `crates/deco-core/` | Parsing, formatting, the snapshot type, the session rules (`session.rs`: lock, trusted keys, back-off, pause), and the read plan with its cache (`reads.rs`). No Tauri, no network |
| `crates/deco-session/` | What every version does with the router: the one task that owns the link (`session.rs`; the gate for changes is `session/changes.rs`, with the checks before a change in `changes/apply.rs` and what a page may offer in `changes/offers.rs`; `action.rs` lists the changes that a screen can ask for, `addresses.rs` which addresses and routes fit the home, `setting.rs` the settings with a switch, and `guard.rs` the devices that a change must never cut off; `Shell` is what it needs around it, and `Shell::shared` is true where several pages share the link), the check of every argument (`arguments.rs`), the file with the lock and the trusted keys (`record.rs`), and the login type. No Tauri, no login store |
| `crates/deco-server/` | The web version: HTTP and HTTPS, who may use it (`access.rs`, `gate.rs`), the commands (`api.rs`), which pages are visible (`pages.rs`), settings (`config.rs`). It embeds `dist/`. Its packages never get into the apps. `examples/simulated.rs` is the server with a simulated router |
| `src-tauri/` | Thin shell: window, commands, events, saved login (`credentials.rs`). `gen/android` is committed; `gen/apple` is *planned*, because `tauri ios init` needs a Mac |
| `src/` | SolidJS app: `pages/` (the four of the menu, and those with a Back button), `panels/` (a device, a Deco, the connection), `components/` (`components/ui/`: Solid UI files, owned by us), `styles/` (one file per area), `lib/` (rules without a screen), `session.ts` (the router session as the interface sees it), `state.ts` (the way through the pages, and everything they share), `bindings/` (generated, never edited by hand) |
| `mockups/solid/` | The source of the mock app, with made-up data. `npm run single` there builds `mockup.html` of the UI specification. Nothing in it gets into the app |
| `e2e/` | Playwright tests and screenshots. They open the built `dist/` with a stand-in for the Rust side, under the app's own content security policy. `web.ts` is the stand-in for the server; `server.e2e.ts` uses the real server and a simulated router |
| `Dockerfile`, `compose.yaml` | The server as a container. `e2e/container.sh` checks both |
| `fixtures/` | Recorded router replies, and the snapshot they must give. Never regenerate them: they are the reference results |

One Cargo workspace and one npm project, both at the root.

## Commands

Run from the repository root.

| Purpose | Command |
|---|---|
| Rust format and lint | `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` |
| Rust tests, and type generation into `src/bindings/` | `cargo test --workspace` |
| Interface tests | `npm test` |
| Type check and build | `npm run build` |
| Browser tests and screenshots | `npm run build && npm run test:e2e`, in the image `mcr.microsoft.com/playwright:v1.65.0-noble` |
| Browser tests with the real server and a simulated router | `npm run build && cargo build -p deco-server --example simulated && npm run test:server`, in the same image. `DECO_TEST_SERVER` names the program if it was built elsewhere |
| Build and check the server's container | `e2e/container.sh`. It needs Docker, uses loopback and a network that leads nowhere, and removes what it started |
| Desktop app with the recorded replies instead of a router | `npm run tauri dev -- --features recorded-replies` |
| The real window with the simulated router, for looking at it by hand | See `src-tauri/src/window_test.rs`. Only in a container without a network |
| Android debug app | `npm run tauri android build -- --debug --apk --target aarch64` |

Run `npm ci` first, and `npm run build` before any Cargo command: the app embeds `dist/`. Lint and test once more with `--features deco/recorded-replies`.

The reference images come from that Playwright image, which has the same version as `@playwright/test`. Other systems draw text differently, so compare and update them (`-- --update-snapshots`) only there.

Linux needs the packages from Tauri's [prerequisites](https://v2.tauri.app/start/prerequisites/). Android needs JDK 17, SDK platform 37, build tools 36.0.0 and NDK r30.

## Rules

1. **Only listed changes.** `crates/pydeco` sends only opcodes listed as reads, and the changes in this table. It refuses every other number. No screen offers any other change, not even as a disabled control. Do not call the router's web interface.

   A change is strictly safe when all of this is true in `09-write-catalogue.md`: it cuts no connection, it has an undo, this exact body was seen working on a real Deco, it needs no confirmation word, it opens nothing to the internet, and its number is neither guarded nor on the never-send list. The owner has also explicitly enabled the conditionally safe, hardware-verified changes in this table (those that briefly drop Wi-Fi or affect one client, or require a confirmation dialog or typed confirmation word), governed by `docs/specifications/safe-writes-implementation.md`. The never-send list (`WCT-160`), guarded-refused list (`WCT-150`), internet-exposing writes (port forwarding, IPv6 firewall, VPN, WPS), and forms that are only inferred stay out. *Planned* means not built yet:

   | Change | Opcode | Only | Confirm | Proven on our Decos |
   |---|---|---|---|---|
   | Status light | `0x401B` | night mode on or off while the light is on; the light itself on or off (off also sends `enable_night_mode: false`, WCT-123) | one press | the light itself: no. Night mode: yes (off and on again): main Deco BE63 1.3.5, satellites BE63 1.3.5 and X55Pro 1.7.5 (2027-01-01) |
   | Fast roaming | `0x4209` | on or off | dialog | no |
   | Beamforming | `0x421C` | on or off | dialog | no |
   | Client isolation (network) | `0x4303` | on or off, router mode only; on only while every client reports its own flag as off (WCT-039) | one press | no |
   | UPnP | `0x424B` | on or off, router mode only | one press | no |
   | SIP helper | `0x421E` | on or off, router mode only | one press | no |
   | Client rename | `0x4013` | shape "Rename" (WCT-032, WCT-033, WCT-037) | one press | no |
   | Client mesh steering | `0x4013` | shape "Mesh steering", client online (WCT-032, WCT-037) | one press | no |
   | Client isolation (single device), *planned* | `0x4013` | shape "Isolation", router mode only, client online, network isolation on, block guard (WCT-022, WCT-034, WCT-037) | dialog | no |
   | Client high priority, *planned* | `0x4013` | shape "High priority" (1 hour or off), router mode only, QoS on with rates set (WCT-036) | one press | no |
   | Client preferred unit & band, *planned* | `0x4013` | shape "Preferred unit and band" (verified forms only: auto, or pin to current unit & band; WCT-035, WCT-037) | word (pin) / dialog (auto) | no |
   | Client unblock | `0x4019` | plain MAC list from fresh `0x4018` (WCT-015) | one press | no |
   | Client block, *planned* | `0x4017` | copy exact `{mac, name, client_type}` from fresh `0x4012`; block guard (WCT-022, WCT-030, WCT-031) | dialog | no |
   | Location of a Deco | `0x4003` | from one preset to another (WCT-120) | one press | no |
   | Address reservations | `0x40C1`, `0x40C2`, `0x40C3` | router mode only; with the guards of WCT-024, WCT-045 and WCT-046 | one press | no |
   | Private-subnet static routes | `0x4299`, `0x4297`, `0x4296` | router mode only; private RFC1918/CGNAT/link-local destinations only (`WCT-110` to `WCT-113`); public destinations refused | one press | no |
   | App / DPI QoS | `0x4379` | router mode only; priority mode selection (full `dpi_qos_mode_info` echo) or disable (`{"enable": false}`); WCT-132a | one press | no |
   | QoS total bandwidth, *planned* | `0x421A` | router mode only; rate change while QoS stays on, >= 1024 kbps floor (WCT-130 to WCT-132) | word | no |
   | Monthly report switch | `0x4223` | `{enable}` on or off; warn user that turning off may delete prior months (WCT-133) | one press (on) / dialog (off) | no |
   | Guest network, *planned* | `0x4008` | `guest.enable` (same value on non-separate bands only, WCT-056a); plus `guest.access_duration`, `guest.host_isolation` (guest off), and `guest.bandwidth_limit` (guest off, numeric values); never `host`, `iot`, `radio`, or `backhaul` | dialog | no |
   | Multi-link (MLO) network, *planned* | `0x43B1` | complete `mlo` object minus `band_list` from fresh `0x43B0` (never partial; password stays inside `pydeco`, WCT-056b) | dialog | no |
   | ECO mode, *planned* | `0x43C1` | verified forms only: off, or on all day (`low_power` + `all_day`); schedule form stays refused (WCT-057) | word | no |

   - Another change enters this table only if it passes the same test, or if the owner names it.
   - **Every version can write** (the owner's decision, 2027-01-01): desktop, phones and the web version, with the same commands and the same screens. There is no switch for changes, no special build and no list of allowed firmware. The web version has no sign-in, so everyone who can open the page can send these changes.
   - **Confirmation levels.** Every change uses the level in the table:
     - **One press:** zero-disruption changes send on one press.
     - **Dialog:** changes that interrupt Wi-Fi, cut one client, or may discard stored reports require an explicit confirmation dialog first.
     - **Word:** high-impact reversible changes (strict client `link_priority` pin, ECO mode `0x43C1`, QoS total bandwidth `0x421A`) require the user to type a per-change confirmation word verified on the Rust side (`WSF-032`).
   - **Untried changes** may be released. The specification proved its bodies on other models, and proof does not carry over (WSF-023). So the last column says what was seen on our Decos, and whoever releases an untried change says so to the owner. What protects a Deco with another firmware is the form: if a reply has a field, a type or a value that the code does not know, nothing is sent.
   - **One way out.** Every change goes through one gate (`08-write-safety.md`, `docs/specifications/safe-writes-implementation.md`): fresh read, exact body with nothing invented, send once, read back. Success is what the read shows, never the answer to the change. UPnP, the SIP helper, and static routes may take three minutes (WCT-104), so the result is read again until then, and other work goes on.
   - **Never send twice.** A note is written to disk before sending; if that fails, nothing is sent. After a lost answer or a restart, only read. An unclear result blocks further changes until the user clears it. Secrets (such as Wi-Fi or MLO passwords echoed inside `pydeco`) MUST never enter the disk note, logs, errors, or UI (`WSF-042`).
   - **Nothing by itself.** Every send follows one press of a button, also an undo. This replaces the automatic repair of WSF-087 and automatic watched undo of WSF-090.
   - **No sign-in for a change.** It needs an open session. If the session ends after sending, check the port without signing in, then sign in once to read back.
   - **Guest network (`0x4008`).** `0x4008` also changes the main network, so the gate accepts only the permitted `guest.*` shapes in the table and refuses every other key (`host`, `iot`, `radio`, `backhaul`).
     - Before sending, the user confirms this warning: Wi-Fi drops for about 10 to 30 seconds for every wireless device, also this computer if it uses Wi-Fi.
     - Turning it on needs a stored name. Wait 10 seconds before the first read-back (WCT-050 to WCT-055).
     - Afterwards the main network must be on or off on each band as before (WSF-084). If not, block further changes and tell the user.
     - **Tri-band / 6 GHz guard (WCT-056a, Q-54):** Multi-band guest toggles include only `band*` entries whose `guest` is an object with `is_separate` absent or `false`. Bands with `guest.is_separate == true` are skipped so an unconfigured 6 GHz OWE network is never turned on accidentally. If `band6.guest` exists without `is_separate`, refuse on 6 GHz until observed on our BE63.
   - **Device guards (`WCT-020` to `WCT-024`).** Client block (`0x4017`), per-client isolation (`0x4013`), and address reservations (`0x40C1`–`0x40C3`) MUST enforce the block/reservation guard against the requester's peer IP (never HTTP headers), the host's own addresses/MACs, every mesh unit's MAC/BSSID/IP, and the gateway.
   - In access point mode, do not offer reservations, UPnP, the SIP helper, client isolation (network or per-client), static routes, QoS total bandwidth, App / DPI QoS, or client priority: TP-Link says that a Deco does not have them then. Screens leave out every value that only a router has (`docs/specifications/ui/05-screens.md`, "Router or access point").
2. **One login attempt.** A wrong password can lock the user out of their router. One user action causes at most one password attempt, and nothing retries a login by itself. After a refused or uncertain login, stay locked, also after a restart, until the user acts (`04-session-lifecycle.md`, section 7). A changed host key stops the login before the password is sent.
   - At start the app signs in once with the saved login, unless it is locked.
   - The user unlocks by typing the password again and pressing Connect, which makes one attempt. The saved password is never used while the app is locked. There is no waiting time on top (this replaces SES-035).
   - Before a password goes out, a marker is written to disk. If that fails, the password is not sent. A start that finds the marker is locked.
   - After another app took the session, there is one automatic attempt at the end of the wait, only while the window is visible. After any other loss the next refresh connects once.
3. **One session.** The router accepts one admin session, shared with the TP-Link Deco app. Do not fight that app for it. On desktop, run one copy of the app. On phones, end the session when the app leaves the screen, and reconnect once when it returns (`docs/platforms.md`).
   - **Pace** (the owner's decision, 2027-01-01). One request at a time, 100 ms after the one before; this replaces the 400 ms of FRM-022 and POL-003. If the router refuses a read, it is asked once more after 400 ms. If that helps, or if a read gets no answer or the link breaks during it, the pause stays 400 ms until the app restarts. A change always waits 400 ms and is never repeated. Seen on our main Deco (BE63 1.3.5, 2027-01-01): a whole first load with 100 ms, and no read was refused because of it.
   - **Client list.** Read every two minutes, not every 30 seconds (this replaces POL-004), because 120 KB take a Deco nine seconds. After a press on Refresh it is due after 30 seconds. The other fast reads, also the speeds, stay at 30 seconds.
4. **No leaked secrets.** Passwords never appear in data sent to the UI, events, logs, call records, `Debug` output or error text. Turn keychain and SSH errors into fixed messages. The UI gets only the saved address and email.
5. **Small permission surface.**
   - Capabilities: `core:default`, `opener:default` and the app's own commands, nothing else. No shell permission. Use plugins from Rust, so that they need no entry. The same list applies on phones.
   - Commands: `connect`, `disconnect`, `discover`, `pause_session`, `resume_session`, `trust_host_key`, `pull`, `current_snapshot`, `saved_login`, `forget_login`. `trust_host_key` must send the fingerprint the user saw. Every argument is checked in `arguments.rs`. There is no command for the client filter: it is local to the page Devices. For the changes of rule 1: `setting_state` (sends nothing), `change_setting` (existing boolean switches), `apply_change` (`change` on the web) with one of the typed changes of `action.rs`, defined in `docs/specifications/safe-writes-implementation.md` (each carrying the seen snapshot/reply and, where required, a typed confirmation word verified on the Rust side), and `clear_change` (the user has checked an unclear result). Never add a generic or raw opcode/JSON write command.
   - Content security policy: `default-src 'self'`, `connect-src ipc: http://ipc.localhost`, `object-src 'none'`, `frame-ancestors 'none'`. `style-src` is `'self'`, without `'unsafe-inline'`: set styles from script or CSS, never with a `style` attribute in HTML. The development server is the only exception.
6. **Formatting is our own code.** Rates divide by 1000 and use kbps, Mbps and Gbps as in `docs/MECHANICS.md`. Exception: speed-test values use the same rate format (`942 Mbps`), not two decimals. Zero stays `--`. The accent colour is `#1BCFEB`.
7. **Say what is unknown.** "Not reported", "off" and an empty list are different states in the data and on screen. An optional read that fails must not fail the whole refresh.
8. **Know the network.** Send a password only to a device whose host key is trusted. Phones change networks all day: no answer from the router is "not reachable", never a failed login.
9. **Tests never touch the real keychain or a real router.** Use injected functions, recorded replies or a simulator.

10. **Web: one server, same rules.** A browser cannot reach the router, so a separate server program does, with the same core, the same session rules and the same screens. The desktop and phone apps never listen on the network.
   - All browsers share the one router session, one lock and one snapshot. While that session is open, nothing a browser does, such as reloading or opening a second tab, causes a password attempt. After the last page has gone, the session ends, and the next visible page reconnects once for everybody, as on a phone.
   - The server listens on this computer only, unless the owner sets another address. There it needs HTTPS, so the router password never crosses the network unencrypted.
   - There is no sign-in to the server (the owner's decision): everyone on that network can use the page. What keeps other web pages away is the check of the host name and the origin of every `/api` request, also of the stream and of reads. Never weaken it.
   - A browser shows what the desktop app shows, no more and no less, also the changes of rule 1. `docs/specifications/ui/07-web.md` lists the few differences.
   - It never writes the router password to disk. Details: `docs/platforms.md`, section "Web".

## Dependencies

- Rust 1.95, with `resolver = "3"` and `rust-version = "1.95"` in the workspace, and a committed `Cargo.lock`. Without that resolver, Cargo picks a Tauri dependency that needs Rust 1.97.
- Pin exact versions, in Cargo and npm, and the images in `Dockerfile` by digest.
- Solid 2 only. Use `@lucide/solid` for icons, not `lucide-solid`. Solid UI is the only UI kit.
- Compose the UI in this order, and take the next step only when the one before has nothing that fits:
  1. A Solid UI component, copied into `src/components/ui/` with `solidui-cli add`.
  2. A `@ui-sdk/solid` component, styled by us. Do not import `@ui-sdk/core/web.css`: it is a second default look.
  3. Our own part, built on the behaviours of `@ui-sdk/core`.
- Before using ui-sdk, read its installed docs, which match our version: the skill `node_modules/@ui-sdk/core/skills/ui-sdk/SKILL.md` and the index `node_modules/@ui-sdk/solid/docs/llms.txt`. To build a part, also search `node_modules/@ui-sdk/solid/docs/core.md` by heading and read `rendering.md` next to it.
- `ts-rs` generates `src/bindings/`. Set `TS_RS_LARGE_INT=number`, or 64-bit integers become `bigint`.
- Check every new package on all five systems before adding it. Packages that only the web server needs stay out of the desktop and phone apps. Put a package that is missing on some system under a target-specific dependency.
- Saved login: `keyring-core` with one store crate per system (`docs/platforms.md`). Do not use the `keyring` crate: its defaults do not work on phones.
  - Any store can be missing or locked. The app must still work: say that the login cannot be saved, keep it in memory, and ask again next time. Never fall back to a file.
  - An unlock prompt can block the call. Never call the store on the main thread.
- `tauri-plugin-single-instance`, `tauri-plugin-window-state` and `tauri-plugin-updater` are desktop only: desktop dependency target and `#[cfg(desktop)]`.
- Send times to the UI as Unix seconds and format them there. Rust's time zone lookup is unproven on phones.
- Do not use `solid-sonner`: the content security policy blocks its styles.
- Do not register `tauri-plugin-updater` without its configuration: the app will not start. The signing key and release address come from the project owner.
- Never create or commit signing material: updater keys, Android keystores and `keystore.properties`, Apple certificates, profiles and `.p8` keys.

## Compatibility

- Keep the name `Deco`, the identifier `com.nayef.deco`, and the saved login under service `Deco`, account `login`.
- Minimum versions: macOS 13.3, iOS 16.4, Windows 10, Android 7.0 (API 24), WebKitGTK 2.40. Android `targetSdk` is 36: Tauri's default of 37 blocks the router until a permission request exists.
- Desktop window: opens at 960 x 640, not below 860 x 600.
- Phones: usable from 320 CSS pixels wide, in both directions, with touch only.

## Before calling work done

- Run every command above that covers what you changed, on the final code.
- Show that the recorded replies still produce the snapshot in `fixtures/`. List intended differences.
- CI builds all five systems on pull requests and on pushes to `main`: iOS for the simulator on a macOS runner, without signing. The job `server` opens the web version in browsers and checks its container. It creates `gen/apple` on each run until that is committed. Compare screenshots on one system only.
- Check layout changes at phone and desktop sizes.
- State what was not tried on a real Deco or a real device. Proven on one real Deco, with the web version: signing in, and the reads of both tiers, except that it answered network quality (`0x4265`) with error 1. Proven with an earlier build on a Mac: night mode of the status light, off and on again, each read back from the Deco, and the lights were dark at night afterwards. The web version switched it off and on again too (2027-01-01). Not proven yet: every value on screen against the TP-Link app, a refused password, whether reading messages (`0x4028`) marks them as read, the apps on Linux with a real Deco, every change except night mode, and anything on Android, iOS or Windows.
- Update this file and `README.md` in the commit that makes them out of date.
