# Deco

Deco shows what your TP-Link Deco mesh Wi-Fi is doing. It runs on macOS, Windows, Linux, Android and iOS, talks to the router directly on your home network, and only reads: it cannot change a router setting. It is not made by TP-Link.

> **Status: in development.** There is no release yet. The screens are built and tested with recorded router replies. The Clients screen and the Connection screen, where you sign in, are not finished on this branch, and nothing here was ever tried on a real router. The first version, for macOS only, still works and is kept in [`archive/`](archive/README.md).

## What it shows

| Screen | Content |
|---|---|
| Overview | Whether the internet works, download and upload of the main Deco, a map of the mesh, the busiest clients |
| Clients | Every device, with search, filters and sorting *(not finished)* |
| Deco units | Each Deco: how it is connected, its rates, load, addresses and firmware version; the maintenance settings of the whole mesh. The list of the latest firmware stays "Not reported", because the app does not ask for it |
| Wi-Fi | Main, guest, IoT and MLO networks, the bands, radio settings |
| Internet | Connection, addresses, last speed test, traffic settings and backup |
| Local network | Router address, DHCP leases and reservations, port forwarding, static routes |
| Security | HomeShield, parental profiles, access control, blocked clients |
| Messages | "Not reported" for now: the app does not ask for the messages, because reading them might mark them as read |
| Connection | Sign in and out, automatic refresh, a log of the calls to the router *(not finished)* |
| About | The version and how the app reads |

"Not reported" means that the Deco did not answer or that the app does not ask. It never means "off" or "none".

The app follows the light or dark appearance of the system, or your choice. It works with a mouse, a keyboard, touch and a screen reader. Ctrl+1 to Ctrl+0 open the ten screens and Ctrl+R reads again (Cmd on a Mac).

## Install a development build

Nobody builds or signs packages for you yet, so you build the app yourself. You need Rust 1.95, Node.js 22.18 or newer, and the packages that [Tauri asks for](https://v2.tauri.app/start/prerequisites/) on your system.

```bash
npm ci
npm run tauri build -- --debug
```

The packages are written to `target/debug/bundle/`.

- **macOS and Windows**: the app is not signed. Expect a warning when you copy it to another computer.
- **Linux** needs WebKitGTK 4.1, version 2.40 or newer. Saving the login needs a login service such as GNOME Keyring or KWallet.
- **Android** (7.0 or newer): build with `npm run tauri android build -- --debug --apk --target aarch64`, copy the APK from `src-tauri/gen/android/app/build/outputs/apk/` to the phone and allow the installation. This also needs JDK 17, the Android SDK and the NDK.
- **iOS** (16.4 or newer) can only be built on a Mac, and a real iPhone needs your own Apple developer account. See [`docs/platforms.md`](docs/platforms.md).

To look at the app without a router, start it with recorded replies:

```bash
npm run tauri dev -- --features recorded-replies
```

## Sign in

*Not finished yet. This is how it will work.*

1. Connect the device to your home network. The app does not work from outside, and it uses no cloud.
2. Open **Connection**. Enter the address of the main Deco, often `192.168.68.1`, or let the app search for it.
3. Enter the email and password of your TP-Link account, the ones you use in the TP-Link Deco app.
4. Press **Connect**.

What to know before you do:

- **One place for both apps.** A Deco accepts one administrator at a time. While Deco is connected, the TP-Link Deco app may be signed out, and the other way round. Use **Pause** to let the TP-Link app in.
- **Wrong passwords.** A router can lock an account after several of them. Deco tries a password once and then waits for you.
- **Where the password is kept.** In the login store of the system: Keychain, Credential Manager, Secret Service or the Android Keystore. Deco never shows it and never writes it to a file of its own. If that store is missing, Deco keeps the password only until you close the app. **Forget saved login** removes it.

## Not tried yet

- A real Deco router: signing in, reading, and every value on screen.
- A real iPhone, iPad, Android phone, Mac or Windows computer.
- A screen reader. The browser tests check names, roles, contrast, focus and target sizes, but nobody has listened to the app.
- The system text size at 200% on a phone.

## Working on it

[`CLAUDE.md`](CLAUDE.md) holds the layout of the repository, every build and test command, and the rules. In short:

```bash
npm test                 # rules of the interface
npm run build            # types and bundle
npm run test:e2e         # browser tests and reference images, in the Playwright image
cargo test --workspace   # Rust
```

| Document | Content |
|---|---|
| [`docs/specifications/ui/`](docs/specifications/ui/README.md) | Screens, wording, colours, accessibility |
| [`docs/specifications/protocol/`](docs/specifications/protocol/README.md) | How the router is read, sessions, the login lock |
| [`docs/platforms.md`](docs/platforms.md) | What differs between the five systems |
| [`archive/README.md`](archive/README.md) | The first version |

The router code goes back to [`mthsg/pydeco`](https://github.com/mthsg/pydeco) (MIT).
