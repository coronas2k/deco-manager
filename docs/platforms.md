# Platforms

Deco runs on macOS, Windows, Linux, Android and iOS (iPad included) from one code base. A sixth target is the [web](#web). This file holds what differs. Router behaviour is in `specifications/protocol/`, screens are in `specifications/ui/`.

Written on 2026-12-31 from public documentation and from test builds. Nothing here has run on a phone, on Windows or on macOS yet. See [What was checked](#what-was-checked).

## Minimum versions

| System | Minimum | Reason |
|---|---|---|
| macOS | 13.3 | Tailwind CSS 4 needs Safari 16.4 |
| iOS, iPadOS | 16.4 | same. Tauri's default of 15.0 is too low |
| Windows | 10 with WebView2 | WebView2 updates itself |
| Linux | WebKitGTK 4.1 API, 2.40 or newer | the engine version that matches Safari 16.4 |
| Android | 7.0 (API 24), with Android System WebView 111 or newer | login storage needs API 24, Tailwind needs Chrome 111 |

Set them in the Tauri configuration (`bundle.macOS.minimumSystemVersion`, `bundle.iOS.minimumSystemVersion`, `bundle.android.minSdkVersion`). On an engine that is too old, show a plain page that says what to update, not a broken layout.

## Differences at a glance

| Subject | macOS, Windows, Linux | Android, iOS |
|---|---|---|
| One running copy | `tauri-plugin-single-instance` | the system does it |
| Window size and position | `tauri-plugin-window-state` | no window |
| Updates | `tauri-plugin-updater`, when configured | app stores |
| Opening links | `tauri-plugin-opener` | same plugin, web links only |
| Navigation | menu at the top, shortcuts | menu at the bottom, Back |
| When the app is not visible | keeps the session, stops refreshing | ends the session |

Put the three desktop plugins under a desktop-only dependency target and `#[cfg(desktop)]`. Their own metadata says they do not support phones.

Entry point: `src-tauri/src/lib.rs` holds `run()` with `#[cfg_attr(mobile, tauri::mobile_entry_point)]`; `main.rs` only calls it. The library is named `app_lib` with crate types `staticlib`, `cdylib` and `rlib`.

## Saved login

Use `keyring-core` with one store per system. The `keyring` crate's default set does not cover phones.

| System | Store crate | Where the login goes |
|---|---|---|
| macOS | `apple-native-keyring-store`, feature `keychain` | Keychain |
| iOS | `apple-native-keyring-store`, feature `protected` | Keychain, readable while the device is unlocked. Needs a signed app |
| Windows | `windows-native-keyring-store` | Credential Manager |
| Linux | `zbus-secret-service-keyring-store`, feature `crypto-rust` | Secret Service (GNOME Keyring, KWallet) |
| Android | `android-native-keyring-store` | App storage, encrypted with a key held by the Android Keystore |

- Create the store when it is first needed, not on the main thread. If creation fails, try again at the next use.
- Every failure to create, read or write means "the login cannot be saved here". Keep it in memory for this run and say so. Never fall back to a file. On Linux without a login service, creating the store fails with `PlatformFailure`; a locked one gives `NoStorageAccess`.
- iOS: do not turn on iCloud synchronisation for the entry.
- Android: set `android:allowBackup="false"`. A backup would copy the encrypted entry without its key. Treat an entry that cannot be decrypted as "no saved login".

## Local network permission

| System | What happens | What we do |
|---|---|---|
| iOS | The system asks at the first local connection. The attempt that triggers the question can fail before the user answers | `NSLocalNetworkUsageDescription` in `src-tauri/Info.ios.plist` |
| macOS | The same. Unsigned builds behave unpredictably, because the choice is tied to the signature | The same key in `src-tauri/Info.plist` |
| Android, target API 36 | Allowed without a question | Nothing. Do not declare `ACCESS_LOCAL_NETWORK` |
| Android, target API 37 | Blocked until the user allows `ACCESS_LOCAL_NETWORK` (permission group "Nearby devices"). The WebView follows the same permission | See below |
| Windows, Linux | No question. A firewall may block | Nothing |

Text for the key: "Deco connects to your Deco router on this network to show its status."

**Android target.** Set `targetSdk = 36`. Tauri's generated project uses 37, which would silently block the router. Google Play accepts 36 today and raises the minimum about once a year. Moving to 37 needs a small Kotlin plugin that asks for the permission when the user presses Connect or searches for Decos, never at start.

**Rules**

- Start the first local connection only after the user asked for it, so that the question makes sense.
- Discovery on iOS and macOS: if the first sweep finds nothing, sweep once more. This sends no password.
- iOS has no general way to ask whether access was refused, and how a refusal looks to our sockets is untested on both phone systems. When the router does not answer, name both causes: another network, or no local network access.
- Discovery asks each address by itself with a UDP packet to port 20002. Do not use multicast or broadcast: on iOS they need an entitlement that Apple must approve.
- Do not assume an interface name such as `en0`. Limit how many addresses are tried at once; start with 64 and adjust after a test on a phone.

## Background and return

The router has one admin session. On a phone the TP-Link Deco app may be opened a second later, on the same phone, so the session must be free by then. Phones also stop our connections without notice.

1. **Leaving.** When the page becomes hidden, stop refreshing and end the router session. On Android, Tauri's `WindowEvent::Suspended` ends it as well, in case that signal does not arrive, and `WindowEvent::Resumed` counts as the return. Both signals together make one attempt. While the app is away no sign-in starts, whatever asks for it: it waits for the return.
2. **Do not react to `Suspended` alone on iOS.** It also fires for system questions, such as the local network one, so iOS ignores it. A question must not cancel a sign-in: on both systems a running sign-in goes on through `Suspended`, and a hidden page stops it only as long as no password was sent. On Android the password itself waits for `Resumed`, and the sign-in then starts once more.
3. **Returning.** Treat the old connection as dead. Show the last data with its time, then reconnect once. A lock, a changed host key, a pause by the user or the wait after another app took the session still apply.
4. **Not at home.** A phone changes networks all day. Before a password is sent, the device must answer on the Deco port and show the host key we already trust. If it does not answer, show "Can't reach your Deco" and wait for the user. Do not count it as a failed login.
5. A refused login stays locked across all of this, as `CLAUDE.md` rule 2 says.
6. No background refresh, no notifications, no foreground service.

## Closing the app

The router keeps a session for a while when nobody says goodbye, so the app does it. Tauri's exit request is held back once, the session is closed (5 seconds at most), and then the app exits. Quit in the macOS menu can skip that request; the same is then done during the exit.

Closing on Android and iOS is left to the system: the session has already ended when the app left the screen.

## Web

Deco in a browser, on any computer, tablet or phone at home, without installing an app.

A browser cannot open the SSH connection to the router. So a small server program runs on one computer in the home network, for example a home server, holds the router session and serves the same screens. It is meant for one household. It is not a cloud service and must not be opened to the internet.

**What it must do**

| Number | Requirement |
|---|---|
| WEB-01 | It is a separate program. The desktop and phone apps do not contain it and never listen on the network |
| WEB-02 | It uses the same router crate, core, session rules and screens as the apps. All pages show the same data. There is no second copy of the session rules |
| WEB-03 | It offers the same commands as the app (`CLAUDE.md`, rule 5) and pushes new snapshots to open pages. It has no command that the app does not have. It can send the same changes as the app (`CLAUDE.md`, rule 1), by the owner's decision of 2027-01-01 |
| WEB-04 | It runs on Linux, as a plain program and as a container. The container does not run as root |
| WEB-05 | The pages load nothing from the internet |

**One session for everybody**

| Number | Requirement |
|---|---|
| WEB-10 | One task in the server owns the router session. All browsers share it, with one lock, one cache and one snapshot |
| WEB-11 | While the session is open, or a sign-in is running, loading, reloading, a second tab, a lost connection to the server, or several people pressing a button at once never adds a password attempt. One press of Connect makes at most one attempt |
| WEB-12 | The router is read only while at least one page is visible. A page that is hidden or closed does not end the session while another one is visible. When the last one goes, the session ends after about a minute, so that a reload does not cause a new sign-in. The next visible page then reconnects once, for everybody, by the rules for a phone app that returns: never while locked, paused or waiting |
| WEB-13 | The login lock, the marker "a password is on its way" and the trusted host keys are kept in the server's data folder and survive a restart. A server that restarts again and again makes no further attempt. If the folder cannot be written, no password is sent |
| WEB-14 | On a stop signal the server ends the router session before it exits, within 5 seconds |

**Who may open it**

| Number | Requirement |
|---|---|
| WEB-20 | Without configuration it listens on loopback only. The owner can choose another address. There is no sign-in, so the server then writes one line to its log: everyone on that network can open the page and use it, also to change the Deco |
| WEB-21 | *Removed by the owner on 2026-12-31.* It asked for an access password |
| WEB-22 | On any other address it uses HTTPS: with the owner's certificate, or with one it makes itself at the first start. A reverse proxy that handles HTTPS is possible, but the owner has to name it. There is no setting that sends passwords over plain HTTP between two devices |
| WEB-23 | *Removed by the owner on 2026-12-31.* It asked for a sign-in with every request |
| WEB-24 | Every request under `/api`, also one that only reads, must come from the server's own page: a wrong origin is refused, and so is a request that says nothing about where it comes from. The server answers only to host names and addresses it knows, against DNS rebinding. *The sign-in cookie was removed by the owner on 2026-12-31* |
| WEB-25 | The content security policy is as strict as the app's, with `connect-src 'self'` |

**Router login**

| Number | Requirement |
|---|---|
| WEB-30 | The router password typed in a browser stays in the server's memory. The server never writes it to disk, and never sends it back to a browser. The screens say so instead of "stored in this device's secure storage" |
| WEB-31 | The owner can provide the login in a file that the server only reads, such as a container secret. It counts as the saved login: one sign-in at start, never while locked |
| WEB-32 | No password appears in answers, logs, errors, addresses or command-line arguments |

Searching for Decos uses the network of the server. In a container without the host's network it finds nothing; the address can always be typed.

**How it is built**

| Topic | Decision |
|---|---|
| Transport | Each command is `POST /api/<command>`. Snapshots come as server-sent events from `/api/snapshots`. A page holds that stream only while it is visible, so open streams are the visible pages. The server ends a stream after two minutes and the page opens a new one: a page that vanished without a word stops counting then |
| Origin | `POST` needs an `Origin` that is exactly the server's own. `GET` needs that or `Sec-Fetch-Site: same-origin`, because browsers leave the origin out there. A `Sec-Fetch-Site` with another value is always refused |
| Certificate | Made with every name in `DECO_HOSTS` and the listening address, valid for 800 days, renewed at a start in the last 90 days or when the names change. TLS 1.3 only |
| Data folder | `session.json` (below), `certificate.json` and the lock file `in-use`. One server for each folder |
| Settings | Environment variables only; `README.md` lists them. An unknown `DECO_` variable stops the start |

**Limits that stay**

- Everyone who can reach the address can open the page, see all data and use every button: disconnect, pause, connect with the login that the server knows, trust a new host key, forget the login. The checks of host name and origin stop other web pages, not people or programs on the network.
- On loopback that means every user and every program of that computer.
- For a change that must not cut off the device that asks for it, the server takes that device's address from the connection, never from a header. Behind a proxy it does not know the device, and refuses such a change.
- It must never be reachable from the internet, also not through a proxy that has no sign-in of its own.
- Whoever controls the computer of the server controls everything it knows.

## Files

`session.json` in the app's data folder holds the login lock, the marker "a password is on its way" and the trusted host key of each router address. It holds no secret and no email address. If it cannot be written, no password is sent. If it cannot be read, the app counts as locked. On macOS, Linux and phones only the user can read it.

## Building

| System | Builds on | Needs |
|---|---|---|
| macOS, iOS | a Mac only | Xcode 26 or newer (required for App Store uploads) |
| Windows | Windows | Visual Studio C++ build tools |
| Linux | Linux | WebKitGTK 4.1 and D-Bus development files |
| Android | any of the three | Java, Android SDK, NDK r28 or newer (it builds the 16 KB pages that Google Play requires) |

Commit `src-tauri/gen/android` and `src-tauri/gen/apple`: they hold our manifest changes. Release tests need real devices: the iOS simulator does not ask for local network access.

## Signing and stores

The project owner provides all of these. Never create, print or commit them.

| Item | For |
|---|---|
| Apple Developer Program membership (99 USD a year) | distributing on iOS, and macOS builds that open without a warning |
| Apple signing certificate, provisioning profile, App Store Connect key | iOS and macOS releases |
| Android upload keystore and `keystore.properties` | Android releases |
| Google Play developer account | Google Play only. An APK can also be installed directly |
| Updater signing key and release address | desktop updates |

Open questions for the owner before a store release:

- **Name.** "Deco" is TP-Link's product name. A store may refuse it for an app that is not from TP-Link.
- **Review.** A store reviewer has no Deco router. Apple usually needs a demonstration video or a demo mode.
- **Encryption.** The app contains SSH. App Store Connect asks for an export compliance answer (`ITSAppUsesNonExemptEncryption`).

## What was checked

Test project with every approved Rust package, Rust 1.95, on a Linux machine.

| System | Result |
|---|---|
| Android, 64-bit ARM | The library builds and links with NDK r30, with 16 KB pages. No APK built, not run |
| Android, 32-bit ARM | The library builds and links. No APK built, not run |
| Linux | The project builds. Saving, reading, deleting, a locked keyring and a missing service were run with GNOME Keyring |
| Windows | Rust code passes `cargo check` for the GNU target. The MSVC target, which releases use, was not checked. Not linked, not run |
| macOS, iOS | Rust code passes `cargo check` with stand-ins for Apple's tools. The native parts were not compiled, not linked, not run |

## Sources

- Android: [local network permission](https://developer.android.com/privacy-and-security/local-network-permission), [Google Play target level](https://developer.android.com/google/play/requirements/target-sdk), [16 KB pages](https://developer.android.com/guide/practices/page-sizes)
- Apple: [TN3179, local network privacy](https://developer.apple.com/documentation/technotes/tn3179-understanding-local-network-privacy), [upcoming requirements](https://developer.apple.com/news/upcoming-requirements/)
- Tauri: [prerequisites](https://v2.tauri.app/start/prerequisites/), [Android signing](https://v2.tauri.app/distribute/sign/android/), [iOS signing](https://v2.tauri.app/distribute/sign/ios/), [App Store](https://v2.tauri.app/distribute/app-store/)
- Tailwind CSS: [browser support](https://tailwindcss.com/docs/compatibility)
