# Deco

Deco shows what your TP-Link Deco mesh Wi-Fi is doing. It runs on macOS, Windows, Linux, Android and iOS, talks to the router directly on your home network, and only reads: it cannot change a router setting. It is not made by TP-Link.

> **Status: in development.** There is no release yet. A web version, for a browser on your home network, is planned. The screens are built and tested with recorded router replies and against a simulated router. Nothing here was ever tried on a real router. The first version, for macOS only, still works and is kept in [`archive/`](archive/README.md).

## What it shows

| Screen | Content |
|---|---|
| Overview | Whether the internet works, download and upload of the main Deco, a map of the mesh, the busiest clients |
| Clients | Every device, with search, filters and sorting |
| Deco units | Each Deco: how it is connected, its rates, load, addresses and firmware version; the maintenance settings of the whole mesh. The list of the latest firmware stays "Not reported", because the app does not ask for it |
| Wi-Fi | Main, guest, IoT and MLO networks, the bands, radio settings |
| Internet | Connection, addresses, last speed test, traffic settings and backup |
| Local network | Router address, DHCP leases and reservations, port forwarding, static routes |
| Security | HomeShield, parental profiles, access control, blocked clients |
| Messages | "Not reported" for now: the app does not ask for the messages, because reading them might mark them as read |
| Connection | Sign in and out, automatic refresh, a log of the calls to the router |
| About | The version and how the app reads |

"Not reported" means that the Deco did not answer or that the app does not ask. It never means "off" or "none".

The app follows the light or dark appearance of the system, or your choice. It works with a mouse, a keyboard, touch and a screen reader. Ctrl+1 to Ctrl+0 open the ten screens and Ctrl+R reads again (Cmd on a Mac).

## Install a development build

Every CI run saves unsigned debug builds for Windows, macOS (Apple silicon), Linux and Android, kept for 14 days. Each one is saved as soon as its own job passes, so a run marked as failed can still have them. They are not signed for store or release distribution.

To download one: sign in to GitHub (required to download workflow artifacts), open the **Actions** tab, open the newest finished **CI** run, and scroll down to **Artifacts**. If the app you need is not there, open an older run:

- **Windows** (`deco-windows`): unzip the download and run the `-setup.exe` installer. Windows Defender SmartScreen will warn **"Windows protected your PC"** because the installer is unsigned. Choose **More info**, then **Run anyway**.
- **macOS, Apple silicon** (`deco-macos-apple-silicon`): unzip the download, then double-click `Deco.app.zip` to unpack `Deco.app` (it is packed twice so its permissions and symlinks survive the download) and move `Deco.app` to **Applications**. The app is ad-hoc signed only, so macOS will warn **"Apple could not verify 'Deco'"** (or that the developer cannot be verified). Click **Done** (or **Cancel**), open **System Settings → Privacy & Security**, scroll to Security and click **Open Anyway**.
- **Linux** (`deco-linux`): unzip the download and install the `.deb` package on Debian- or Ubuntu-based distributions with `sudo apt install ./Deco_*.deb` (or open it in your software installer). It is built on Ubuntu 24.04, so an older system, such as Ubuntu 22.04 or Debian 12, may not be able to start it. It needs WebKitGTK 4.1, version 2.40 or newer; saving the login needs a login service such as GNOME Keyring or KWallet.
- **Android** (`deco-android-arm64`, Android 7.0 or newer, 64-bit ARM): unzip the download, copy `app-universal-debug.apk` to the phone and open it. Allow **Install unknown apps** for the browser or file manager you use; if Google Play Protect warns about an unknown developer, choose **More details → Install anyway**. If an earlier CI debug APK is already installed, uninstall it first: each run can sign the APK with a different debug key, which stops Android from updating in place.
- **iOS** (16.4 or newer): CI only builds for the iOS simulator, which cannot be installed on a phone. A real iPhone needs a Mac and your own Apple developer account. See [`docs/platforms.md`](docs/platforms.md).

### Build it yourself

You need Rust 1.95, Node.js 22.18 or newer, and the packages that [Tauri asks for](https://v2.tauri.app/start/prerequisites/) on your system.

```bash
npm ci
npm run tauri build -- --debug
```

The packages are written to `target/debug/bundle/`. For Android, run `npm run tauri android build -- --debug --apk --target aarch64` (this also needs JDK 17, the Android SDK and the NDK); the APK is written to `src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`.

To look at the app without a router, start it with recorded replies:

```bash
npm run tauri dev -- --features recorded-replies
```

## Sign in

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
| [`docs/platforms.md`](docs/platforms.md) | What differs between the systems, and the planned web version |
| [`archive/README.md`](archive/README.md) | The first version |

The router code goes back to [`mthsg/pydeco`](https://github.com/mthsg/pydeco) (MIT).
