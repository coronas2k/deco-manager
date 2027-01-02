# Deco

Deco shows what your TP-Link Deco mesh Wi-Fi is doing. It runs on macOS, Windows, Linux, Android and iOS, or [in a browser](#in-a-browser) from a computer at home. It talks to the router directly on your home network. It can also change some things, listed [below](#what-it-can-change). Everything else it only reads. Only night mode has been tried on a real Deco so far. It is not made by TP-Link.

> **Status: in development.** There is no release yet. The pages are built and tested with recorded router replies and against a simulated router, and so is the web version. On 2026-12-31 the web version signed in to a real Deco for the first time and read it. On 2027-01-01 the Mac app did too. The other apps use the same code but were not tried on a real router yet.

## What it shows

| Page | Content |
|---|---|
| Network | Whether everything is online, download and upload of the main Deco, and the way from the internet through each Deco to its busiest devices |
| Devices | Every device in one table, with sorting and filters for Deco, type, link and status |
| Settings | Wi-Fi, internet, local network, security and the Decos themselves, what Deco can change there, the appearance of the app, and a log of the calls to the router |
| Messages | "Not reported" for now: the app does not ask for the messages, because reading them might mark them as read |

A press on a device or a Deco opens its details: speeds, path, addresses, load and firmware version. **Find anything** looks through devices, Decos, settings and lists. The connection button at the top says how old the data is, and opens Pause, Disconnect and the saved login.

## What it can change

| Where | What |
|---|---|
| Settings | The status light and its night mode, fast roaming, beamforming, the monthly report, the guest network with its time, isolation and speed limits, multi-link (MLO), ECO mode. Only as a router: client isolation, UPnP, the SIP helper, the QoS bandwidth |
| A device | Its name, whether the Decos may move it to a better one, whether it stays with its Deco and band, and blocking it. Only as a router: high priority for one hour, and client isolation |
| A Deco | Its location, if it has one of the ten names that the Deco offers |
| Lists | Unblock a device. Only as a router: reserve addresses, routes to private networks, the priority of kinds of apps |

A change that interrupts Wi-Fi or cuts a device off asks first, and three of them ask for a word. Each change is sent once, and the app shows the result only after it has read it back from the Deco. Nothing is changed by itself.

"Not reported" means that the Deco did not answer or that the app does not ask. It never means "off" or "none".

The app follows the light or dark appearance of the system, or your choice. It works with a mouse, a keyboard, touch and a screen reader. Ctrl+1 to Ctrl+4 open the four pages, Ctrl+F opens Find and Ctrl+R reads again (Cmd on a Mac; in a browser these keys belong to the browser).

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

## In a browser

A small server runs on one computer in your home network, such as a home server, and shows the same pages to every browser at home. Everybody shares its one connection to the Deco.

**There is no sign-in.** Everyone on your home network can open the page, see all the data and use its buttons. That includes every change of the router, disconnecting, and connecting again with the TP-Link login that the server knows. Each press of Connect with a wrong TP-Link password is one attempt, and several of them can make the Deco refuse sign-ins for a while. Never make it reachable from the internet, also not through a proxy without a sign-in of its own.

The server keeps the TP-Link password in memory only, so after a restart somebody types it again (or see `DECO_LOGIN_FILE`).

### As a container

You need Linux with Docker. In a copy of this repository, with the address of that computer instead of `192.0.2.10`:

```bash
echo 'DECO_LISTEN=192.0.2.10:8470' > .env
docker compose build
docker compose up -d
docker compose logs deco
```

Then open `https://192.0.2.10:8470`. No image is published; you build it yourself.

The container uses the network of the computer itself. With a published port instead, the search for Decos finds nothing (type the address), `DECO_LISTEN` is `0.0.0.0:8470`, and `DECO_HOSTS` must name the address that browsers use.

### As a plain program

```bash
npm ci
npm run build
cargo build --release -p deco-server
target/release/deco-server
```

Without settings only this computer can open it, at `http://127.0.0.1:8470`. Set `DECO_LISTEN` for the others. It needs neither root nor a window system.

### The warning about the certificate

Every address but the computer's own uses HTTPS. Without a certificate of yours the server makes one, and browsers warn about it once on each device, because nobody else vouches for it. Before you go on, compare the SHA-256 fingerprint that the browser shows with the one in the log of the server. To avoid the warning, set `DECO_TLS_CERT` and `DECO_TLS_KEY`, or use a reverse proxy that has a certificate.

### Behind a reverse proxy

The proxy needs a sign-in of its own if anybody outside your home network can reach it. Let the server listen on loopback and name the proxy and the name that browsers use:

```bash
DECO_PROXY=127.0.0.1
DECO_HOSTS=deco.example.com
```

The proxy must serve HTTPS, keep the `Host` header, and set `X-Forwarded-Proto`. With Caddy, `reverse_proxy 127.0.0.1:8470` does all of that. A proxy on another computer reaches the server over HTTPS, and `DECO_PROXY` is the address of that computer. The server answers only to the proxies you name.

### Settings

All are environment variables. For the container, `compose.yaml` passes the first three on.

| Name | Meaning |
|---|---|
| `DECO_LISTEN` | Address and port. `127.0.0.1:8470` if not set |
| `DECO_HOSTS` | Names and addresses that browsers use, separated by commas, without a port. The address in `DECO_LISTEN` is known already |
| `DECO_PROXY` | IP addresses of your reverse proxy |
| `DECO_DATA` | Folder for the login lock, the trusted Decos and the certificate. `/data` in the container, else `~/.local/share/deco-server` |
| `DECO_TLS_CERT`, `DECO_TLS_KEY` | Your certificate chain and key, as PEM files |
| `DECO_LOGIN_FILE` | A file with the TP-Link login: `{"host": "192.168.68.1", "email": "…", "password": "…"}`. The server reads it at start and signs in once. A refused password locks it, also after a restart |

## Sign in

1. Connect the device to your home network. The app does not work from outside, and it uses no cloud.
2. Enter the address of the main Deco, often `192.168.68.1`, or let the app search for it.
3. Enter the email and password of your TP-Link account, the ones you use in the TP-Link Deco app.
4. Press **Connect**.

What to know before you do:

- **One place for both apps.** A Deco accepts one administrator at a time. While Deco is connected, the TP-Link Deco app may be signed out, and the other way round. Use **Pause** to let the TP-Link app in.
- **Wrong passwords.** A router can lock an account after several of them. Deco tries a password once and then waits for you.
- **Where the password is kept.** In the login store of the system: Keychain, Credential Manager, Secret Service or the Android Keystore. Deco never shows it and never writes it to a file of its own. If that store is missing, Deco keeps the password only until you close the app. **Forget saved login** removes it. In a browser, the server keeps it in memory and never saves it.

## Not tried yet

- The Windows, Linux, Android and iOS apps on a real Deco. The web version and the Mac app signed in to one and read it, but nobody compared every value on screen with the TP-Link app. The four pages were looked at with a real Deco on 2027-01-01, in access point mode and in the web version only; no switch was pressed there. A refused password was only tried with the simulated router.
- Every change except night mode for the lights. The others follow a specification that was checked on other Deco models.
- The web version with several people at once on a real home network, or behind a real reverse proxy.
- A real iPhone, iPad, Android phone or Windows computer.
- A screen reader. The browser tests check names, roles, contrast, focus and target sizes, but nobody has listened to the app.
- The system text size at 200% on a phone.

## Working on it

[`CLAUDE.md`](CLAUDE.md) holds the layout of the repository, every build and test command, and the rules. In short:

```bash
npm test                 # rules of the interface
npm run build            # types and bundle
npm run test:e2e         # browser tests and reference images, in the Playwright image
cargo test --workspace   # Rust
npm run test:server      # the web version with a simulated router; CLAUDE.md has the steps before it
e2e/container.sh         # the container of the web version
```

| Document | Content |
|---|---|
| [`docs/specifications/ui/`](docs/specifications/ui/README.md) | Pages, wording, colours, accessibility |
| [`docs/specifications/protocol/`](docs/specifications/protocol/README.md) | How the router is read, sessions, the login lock |
| [`docs/platforms.md`](docs/platforms.md) | What differs between the systems, and the rules of the web version |
| [`docs/MECHANICS.md`](docs/MECHANICS.md) | How the TP-Link app formats its values |

The router code goes back to [`mthsg/pydeco`](https://github.com/mthsg/pydeco) ([MIT](crates/pydeco/LICENSE)).
