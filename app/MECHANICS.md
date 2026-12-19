# Deco (desktop reimplementation) — mechanics sheet

Original: TP-Link Deco iOS app, bundle `com.tplink.aria`, version 3.10.791 (build 2696),
arm64 Mach-O at `/Users/nayef/Downloads/Deco.app/Deco` (sha256 `bd0adde9…`, opened
with `core_target_open` as target `t_bd0adde997b3`). Every rule below comes from that
bundle's localization files, theme plists, class/function names and decompiled code —
this pass opened the main program itself and read each function with
`native_function_pseudocode` (waiting for every result), following references from
`native_strings_find`/`native_xrefs_list`. Ghidra cannot open this binary (its analysis
fails), so the pseudocode comes from the built-in clean-room lifter; its raw data reads
show dyld chained-fixup pointers unapplied, and every constant/format string cited below
was decoded by masking the 36-bit target out of the encoded pointer and reading the
string it lands on.

**Re-verification pass (2026-11-29, same Mach-O):** every function in the
"Decompiled rules" table was opened again and its pseudocode awaited and re-checked —
`stringWithSpeed:`/`speedValueWithSpeed:`/`speedUnitWithSpeed:`/`getFormatSpeedValue:`,
`signalLevelStr`, `highPriorityDurationMap`, `speedTestSuccessedUploadSpeed:downloadSpeed:`
(both `0x401` guards and the `ucvtf` int→double hand-off re-seen), `changeNumberToString:`
(magic `0x20C49BA5E353F7CF` ÷1000 with the `csel` keeping raw kbps below 1000), the
reward-time `viewDidLoad` (doubles `0x3FE/0x3FF/0x400`, default `0x1e`, 4-option array),
`curDownloadSpeedString` (`%0.2f` slot, `--` at zero), `resultImageName` (50.0/15.0/8.0),
`score` (0x3c/0x32/0x28/0x1e/0x14 → 60/50/40/30/20/10/0) and `getSignalImgWithLatency:`
(0x4059/0x4069/0x4079 = 100/200/300 ms). The constant pools were re-read as raw bytes:
durations `ffffffffffffffff / 100e… / 201c… / 4038…` (−1/3600/7200/14400) at
`0x1032c4620`, the doubles `1000.0` (`0x408f40…`) at `0x1032c3ee8` and `1000000.0`
(`0x412e8480…`) at `0x1032c45c8`, the `-1` sentinel at `0x1032f3140` and the signal
ints `0/1/2` at `0x1032f3410–0x1032f3420`. The strings were re-located with
`native_strings_find`: `kbps` `0x1033f4f98`, `Mbps` `0x1033f4f9d`, `Gbps` `0x1033f4fa2`,
`maxSpeedLimitCount` `0x1035ae3b8`, `ClientUpTo64DevicesCanTurnOn` `0x10357cf8d`,
`HomecareFamilyCareRewardUnlimited` `0x10350c872`, `%0.2f` `0x103450d5c` (the
`__cstring` copy behind the CFString slot `0x103ba8848` the card formats over).
Nothing needed correcting; the build now also uses the result-tier, racing-score
and latency-band rules (see Speed test).

**Update (TMP only):** the desktop app signs in with the TP-Link account
over SSH and reads every screen from TMP opcodes in `tmp.rs`. It does not
call the unit's HTTP web API, and it does not reboot a unit.
The window is the Tauri app in `desktop/`.

**Earlier pass (superseded by TMP-only above):** the person asked for the real API
with no demo data. That pass removed the embedded demo service and spoke the
**Deco unit's own local web-management API** (§ "Local web API" below, kept as
historical reference) — reverse-engineered from the unit's built-in web page and
verified live against the person's own unit (login handshake proven end-to-end;
wrong-password answer `-5002`, 8 attempts allowed before the lockout). Later passes
moved every screen—including QoS, speed test, parental controls, and messages—onto
read-only TMP over SSH (`tmp.rs`), replacing live HTTP calls entirely.

## Identity

| Item | Value | Source |
|---|---|---|
| App name | Deco | Info.plist CFBundleDisplayName |
| Slogan | "wi-fi everywhere" | en.lproj/Global.strings `DecoLaunchSubTitleNewSlogan` |
| Original version | 3.10.791 (2696) | Info.plist CFBundleShortVersionString / CFBundleVersion |

## Theme (colors)

| Role | Value | Source |
|---|---|---|
| Accent (teal) | `0x1BCFEB`, gradient end `0x1CD0E6` | SideBar.plist `AccountLogoutBtnTitle`, TrafficUsage.plist |
| Primary text | `0x1D2529` | SideBar.plist (light mode keys) |
| Secondary text | `0x999B9E` | SideBar.plist `AboutCopyRightlabelTitle` |
| Page background | `0xF5F7FA` | SideBar.plist |
| Card background | `0xFFFFFF` | SideBar.plist |
| Light teal fills | `0xC0EAF3`, `0xE8F9FB`, `0xF0FBFC` | SideBar.plist |
| Warning yellow | `0xFFCB00` | SideBar.plist |
| Dark mode | text `0xFFFFFF`, same accent | SideBar.plist `dark` variants |
| App icon | teal gradient `#00E8E0` → `#38D3F2`, white device glyph | decoded CgBI `AppIcon60x60@2x.png` |

Dark-mode *surface* colors are not in the plists I read (only text colors are); the dark
card background `0x1D2529`-tinted surfaces used here are **estimated**.

## Dashboard

The home screen is a card dashboard (`NetworkDashboardViewController`): an Internet
summary banner, then cards for Clients, Wi-Fi Settings, Guest Network, Speed Test,
Traffic Usage, QoS, HomeShield security and notifications. Evidence: ObjC class list +
accessors `speedTestCardView`, `trafficUsageCardView`, `wifiSettingsCardView`,
`guestNetworkCardView`, `clientCardView`, `qosCardView`, `tmCardView` (Trend Micro),
plus side-menu strings (`LeftSideMenuNewNetworkBtn` "Create New Network",
`menuAddDeco` "Add a Deco Unit", `menuShareNetwork` "Share This Network",
`LeftSideMenuRoleOwner` "Owner").

## Deco units

- Statuses: Online / Offline / No internet / Disconnected from other Decos
  (`DeviceListVCDeviceWellText` etc.).
- Panel states: "All Decos are online." / "All Decos are offline." / "Some Decos are
  experiencing problems." (`DeviceListPanelAllWellStatus` etc.).
- Location names: Living Room, Bedroom, Kitchen, Hallway, Office, Study, Main Bedroom,
  Home (`location*`, `nicknameType*`).
- Satellite advice when weak: "Weak signal. Please relocate your Deco."
  (`CPEHomePageWeakSignal`).

## Clients

- Types: Phone, Tablet, Laptop, PC, Printer, IoT Device, Entertainment, Other
  (`clientType*`).
- Connections: Wired, 2.4 GHz, 5 GHz, 6 GHz, Bluetooth, Zigbee, PLC
  (`clientConnectionType*`); combined bands exist (2.4+5, 2.4+5+6 …).
- Sort options: By Connection Type / By Device Name / By Device Type / By IP Address /
  By MAC Address / By Network Type (`ClientListSortBy*`).
- Sections: "Online Clients ({1})" / "Offline Clients ({1})"
  (`onlineClientTitle`, `offlineClientTitle`).
- Detail fields: Device Name, Device Type, IP, MAC, Connection Type, Signal Source,
  Linked Deco, Preferred Deco (Auto or a unit), Preferred Wi-Fi Band, Signal, Family
  Member, Device Isolation, Mesh Technology (`clientDetail*`).
- Signal: a 0–3 level value delivered by the router (`signal_level` string; images
  `SignalLevel0..3`), shown as Weak / Medium / Strong (`clientDetailSignal*`);
  linked-Deco levels are 1–3 (`ClientDetailLinkedDecoSignalLevel1..3`).
  The dBm thresholds behind the levels are **router-side and not in this app**.
  **Decompiled** (`-[VMClientInfo signalLevelStr]` at **0x1006d6900**): the level is
  compared with the integers **0 / 1 / 2** stored at `0x1032f3410–0x1032f3420` —
  level **0 returns an empty string** (the app hides the label), 1 → Weak,
  2 → Medium, anything else → Strong. The rebuild's `theme::signal_label` follows
  this (0 → empty).
- **Decompiled client rate display** (`-[VMClientInfo stringWithSpeed:]` at
  **0x1006d4258**, which sends `speedValueWithSpeed:` / `speedUnitWithSpeed:` /
  `getFormatSpeedValue:` to the `NetworkUIUtils` singleton):

  | Input (Kbps, integer) | Displayed value | Unit | Decimals |
  |---|---|---|---|
  | `-1` (sentinel at `0x1032f3140`) | `"- - "` (format `"%@ %@"` at `0x1033f4f5c` over `"- -"` at `0x103400944` + empty string) | — | — |
  | `< 1000` (constant `1000.0` at `0x1032c3ee8`) | raw value | `kbps` (string at `0x1033f4f98`) | 2 below 1, 1 below 10, else 0 |
  | `1000 … < 1,000,000` (constant `1000000.0` at `0x1032c45c8`) | `kbps / 1000` | `Mbps` (string at `0x1033f4f9d`) | 2 below 1, 1 below 10, else 0 |
  | `≥ 1,000,000` | `kbps / 1,000,000` | `Gbps` (string at `0x1033f4fa2`) | same rule |

  The unit cascade is `speedUnitWithSpeed:` at **0x10060b9f4** (two `fcmp`/`csel`
  pairs over the two constants); the scaling is `speedValueWithSpeed:` at
  **0x10060baa0** (divide by 1000 once, then again, only while the value is ≥ the
  matching constant); the adaptive decimals are `getFormatSpeedValue:` at
  **0x10060c848** (`cset`/`csel` against 10.0 and 1.0 → maximum fraction digits
  0/1/2 into an `NSNumberFormatter`). The same pair is also used by the
  client-detail page (`-[ClientDetailNetworkInfoTableViewCell updateWithRowModel:]`,
  `setDownloadSpeed:` **0x10024dc5c**, `setUploadSpeed:` **0x10024e098**), the
  topology view (`-[VMNetworkTopoInfo downloadValueStr]` **0x100662464** /
  `uploadValueStr` **0x100662708**, `downloadUnitStr` **0x10066252c** /
  `uploadUnitStr` **0x1006627d0**) and the device-detail cell
  (`-[DeviceDetailNetworkInfoTableViewCell updateWithRowModel:]` **0x1006fde40**).
  **The rebuild's `Client::rate_label` implements exactly this rule** — the old
  ÷1024 estimate inherited from the unit's web UI was replaced by it.
- Blocked clients: "The client is blocked." (`clientBlockedTips`).

## QoS / High Priority

- High Priority durations: **1 hour / 2 hours / 4 hours / Always**
  (`clientHighPriority1Hour` … `clientHighPriorityAlways`).
- **Decompiled** (`+[VMClientInfo highPriorityDurationMap]` at **0x1006d844c**): the
  duration domain is four `__NSConstantInteger` values at `0x1032c4620–0x1032c4638`:

  | Option | Stored value (seconds) | Constant address |
  |---|---|---|
  | Always | **−1** | `0x1032c4620` |
  | 1 hour | **3600** (`0xE10`) | `0x1032c4628` |
  | 2 hours | **7200** (`0x1C20`) | `0x1032c4630` |
  | 4 hours | **14400** (`0x3840`) | `0x1032c4638` |

  Confirmed twice: the map builds `{@(−1): "Always", @(3600): "1 hour", @(7200):
  "2 hours", @(14400): "4 hours"}`, and `-[TPFakeDataCenter randomHighPriorityDuration]`
  at **0x100639404** picks randomly from the same four constants. The QoS pages hand the
  picked duration to `didTapActionSheetHighPriorityWithDuration:forClient:`
  (**0x100101638**, Avira / **0x1001a1f88**, TM); the client detail page maps a tapped
  index via `didTapActionSheetHighPriorityWithIndex:indexPath:` at **0x1000f0b2c** and
  saves through `modifyHighPriorityWithIsSwitch:indexPath:` at **0x1000f5314**.
- High Priority and Speed Limit are mutually exclusive per device:
  "If you turn on High Priority, the Speed Limit feature will be disabled on this device."
  and the reverse (`ClientIfYouTurnOnHighPriority`, `ClientIfYouTurnOnSpeedLimitTheHigh`).
- Speed Limit applies to up to **64** devices. **Decompiled:** the cap is data-driven —
  the router delivers `maxSpeedLimitCount` (key at `0x1035ae3b8`) and 64 is hardcoded in
  the format key `ClientUpTo64DevicesCanTurnOn` at **`0x10357cf8d`**.
- **Decompiled unit formula** (`-[ClientSpeedLimitViewController changeNumberToString:]`
  at **0x10011b1f4**): per-device limits are stored in **Kbps** and displayed by
  `cmp x2, #0x3e8` — **below 1000 the raw value is kept with the unit `kbps`**
  (unit slot `0x103b0ae78` → string at `0x1033f4f98`); **at ≥ 1000 the value is
  divided by 1000** (magic multiplier `0x20C49BA5E353F7CF` after `>>3`, `>>4`) with
  the unit **`Mbps`** (unit slot `0x103b0ae80`). The localized number and the unit
  are joined by the `"%@ %@"` format at `0x103b486c8`. The rebuild stores limits in Kbps
  and renders them with this exact rule.
- Too many prioritized devices warning: "Having too many devices set as high priority
  may affect their performance." (`addTooManyClientsWarn`).
- Total bandwidth entry: "Enter the exact bandwidth value provided by your ISP."
  (`QosBandwidthHighOrLowWarning`); the entry copy also warns
  "Bandwidth must be at least 1 Mbps" (`QosBandwidthAtLeast1Mbps` at `0x10350c351`).
- **Decompiled** speed-test auto-fill guard
  (`-[QoSSetTotalBandwidthViewController speedTestSuccessedUploadSpeed:downloadSpeed:]`
  at **0x1000e7aec**): the bandwidth fields are filled **only when both the upload and
  the download result reach `0x401` = **1025 kbps** (two guards on the two arguments);
  passing values are converted int→double (`ucvtf`) and handed straight to
  `setDownloadBandwidth:` / `setUploadBandwidth:` (**0x1000ecb84 / 0x1000ecba4** —
  which proves the speed-test results arrive in Kbps), and the fields render the raw
  integer through `updateDownloadBandwidth:uploadBandwidth:` at **0x1000e5f44**
  (a value ≤ 0 clears the field).

## Speed test

- Measures Ping (ms), Download and Upload (Mbps); server selection
  (`stSelectServer`, `stServer`, `ndCardNetworkDelay`, `stDownload`, `stUpload`).
- Start button "Go!", subtitle "Test network speed with our racing game!"
  (`stStartButton`, `stStartButtonHint`).
- Stop/confirm: "Stop the internet speed test?" (`stQuitTitle`, `stQuitButton`).
- "Test Again" (`stTryAgain`); history with charts (`SpeedTestHistoryViewController3`).
- Result tiers use emoji: 🚀 blazing, 🏎 great, 🚗 good, 🛵 acceptable, 🚶‍♂️ offline
  (`ToolBoxSpeedTestResult*Emoji` in Emoji.strings — six keys found in the binary at
  `0x10356be5d`–`0x10356bf09`: Blazing/Super/Great/Good/Acceptable/Offline).
- **Decompiled dashboard-card display** (`-[VMNDCardSpeedTestInfo
  curDownloadSpeedString]` at **0x1006bd9b0** / `curUploadSpeedString` at
  **0x1006bdadc**): the card reads the value from `-[DMNDCardSpeedTestInfo
  curDownloadSpeed]` (via the `dm` getter, selector at `0x10378825a`) and formats it
  with **`"%0.2f"`** (format at `0x103ba8848`); a zero value renders as **`"--"`**
  (CFString at `0x103b46628`, string at `0x1033f1d61`). The unit beside it is a fixed
  **"Mbps"** (`curDownloadUnitString` **0x1006bda64** / `curUploadUnitString`
  **0x1006bdb90**, which format over the `"Mbps"` slot at `0x103a76fb0`). The
  rebuild's `SpeedTest::mbps_label` implements this (value/1000 → `%.2f`, `"--"`
  at zero), with the ÷1000 taken from the app's own Kbps results (the QoS
  auto-fill guard at 0x1000e7aec proves the results arrive in Kbps).
- **Decompiled result tiers** (`-[VMNDCardSpeedTestInfo resultImageName]` at
  **0x1006bd72c**): the download value (Mbps) picks one of five images at
  **≥ 50 / ≥ 15 / ≥ 8 / > 0 / == 0**; the racing-game **score**
  (`-[VMNDCardSpeedTestInfo score]` at **0x1006bd840**) maps the same value to
  **60 / 50 / 40 / 30 / 20 / 10 / 0** at **≥ 100 / ≥ 50 / ≥ 30 / ≥ 15 / ≥ 8 / > 0 /
  == 0** Mbps. **The rebuild's speed-test card now shows both** —
  `SpeedTest::result_band` / `SpeedTest::racing_score` (state.rs) render the band
  ("≥ 50 Mbps" … "no result") and the score out of 60 from the unit's reported
  Kbps ÷1000.
- **Decompiled latency→signal tiers**
  (`-[TAUVPNClientSelectAndPingTableViewCell getSignalImgWithLatency:]` at
  **0x100848ed4**): the app maps a latency in ms to a signal image using the doubles
  `0x4059`/`0x4069`/`0x4079` = **100 / 200 / 300 ms** (best image below 100 ms, then one
  tier per band, worst at ≥ 300 ms, plus a separate no-signal state for an invalid
  latency). The rebuild shows the measured ping's band on the speed-test card
  (`theme::latency_signal_band`: "1 (below 100 ms)" … "4 (300 ms and up)",
  no band when no ping is reported).
- The test itself runs **on the main Deco router**, not in the app (the app polls
  `userCommandSpeedTestInfoGetDone:` — decompiled for the QoS flow at **0x1000e8ba8**;
  the animation controller `SpeedTestAnimationViewController3` subscribes to results),
  so phase timings are router-side; the desktop rebuild simulates ~1.6 s ping, ~5 s
  download, ~4 s upload (**estimated**).

## Parental controls (HomeShield)

- Profiles per family member (`ParentalControl`, `ParentalCtrlOwnerListEmptyDescription`).
- Per profile: Bedtime, Offtime, Time Limits, website filters by category, keyword
  blocking, app blocking, Insights (`HomecareFamilyCareBedTime/OffTime/TimeLimits`,
  `ParentalCtrlFilterLevel*`, `ParentalCtrlFilterLevelAddAKeyword`,
  `ParentalCtrlInsights*`).
- Schedules distinguish Weekdays / Weekend and "School nights" Sun–Thu
  (`ParentalControlTimeLimitsWeekend/Workday`, `ParentalCtrlTimeLimitsSetDailyBedTimeSunToThu`).
- Blocked-content categories include: Adult Content, Gambling, Games, Social
  Networking, Media, Online Shopping, Chat & Messaging, File Sharing, Sex Education…
  (`ParentalCtrlFilterLevel*`).
- Insights older than 7 days require a Pro subscription
  (`HomecareFamilyCareSubscribeViewMoreInsight`).
- Reward-time requests: "{1} asked for reward time." → "How much extra time do you want
  to give {1} today?" with Approve/Reject (`MessageCenterContentMoreInternetTime`,
  `MessageCenterMoreInternetTimeRequestTitle`, `MessageCenterApprove/Reject`).
- **Decompiled reward-time option set**
  (`-[TAUMessageCenterSetRewardTimeViewController viewDidLoad]` at **0x10021df84**):
  the picker is built from the doubles `0x3FE`/`0x3FF`/`0x400` = **0.5 h, 1 h, 2 h**
  plus an "Unlimited" label (`HomecareFamilyCareRewardUnlimited`), and the setup passes
  `0x1e` = **30 minutes as the default selection**. Confirming runs the `rewardAction`
  block into `-[ALUnitedParentalControl rewardMember:time:bypassTime:]` at
  **0x1000366a4** (`clickConfirmButton` at **0x10021ebec**).
- Blocked states: "Blocked for bedtime" / "Blocked for offtime"
  (`HomecareFamilyCareBlockedForBedtime/OffTime`).

## Wi-Fi settings

- Main network, Guest Network, IoT Network (`networkTitle`, `networkGuestNetwork`,
  `ioTNetwork`).
- Guest network copy (paraphrased in the rebuild): guests get a separate network;
  disable it when not needed (`guestNetworkInfo`).
- Guest options (from `Advanced.strings`):
  - Duration: **Always** or **Auto** — "Guest Network turns off automatically if no
    devices are connected to it for **10 minutes**." (`WirelessAutoTurnOff`)
  - Download/Upload **Bandwidth** limits in Mbps (`WirelessGuestNetworkLimitDownloadBandwidth`,
    `WirelessGuestNetworkLimitUploadBandwidth`).
  - "Allow guests to see each other" (`AllowGuestsToSeeEachOther`), "Isolated From
    Main Network" (`WirelessGuestNetworkHostIsolation`), "Allow Local Access"
    (`WirelessGuestNetworkLocalAccessTitle`).
  - Password optional: "If you leave this field blank, Guest Network will not require
    a password." (`WirelessGuestNetworkNoPassWarn`); Share via QR/password
    (`WirelessGuestNetworkShareTitle`).
- Network sharing: QR code / share password (`networkShareQRCode`, `networkSharePassword`).

## Message center

Groups: Parental Controls, Network Security, Firmware Upgrade, App Update,
New Device Detected, Usage Report (weekly/monthly), Smart Home
(`MessageCenterTitle*`). Actions: Approve / Reject / Mark as Read / Details /
"View Report" (`MessageCenter*`). Empty state: "You don't have any notifications yet."
(`MessageCenterEmptyTitle`).

## Decompiled rules (built-in lifter, Deep mode)

Every row was read with `native_function_pseudocode` / `native_function_disassemble`
from the opened main program `/Users/nayef/Downloads/Deco.app/Deco` (target
`t_bd0adde997b3`) and is cited by entry address:

| Rule | Value / formula | Function | Address |
|---|---|---|---|
| Client rate display | Kbps in → **kbps < 1000, Mbps = kbps/1000 < 1,000,000, Gbps = kbps/1,000,000**; decimals 2 (<1) / 1 (<10) / 0; `-1` → `"- - "` | `-[VMClientInfo stringWithSpeed:]` + `NetworkUIUtils speedValueWithSpeed:` / `speedUnitWithSpeed:` / `getFormatSpeedValue:` | `0x1006d4258` / `0x10060baa0` / `0x10060b9f4` / `0x10060c848` |
| Rate unit constants | `1000.0` and `1000000.0` doubles; units `kbps`/`Mbps`/`Gbps` at `0x1033f4f98/9d/a2`; sentinel `-1` at `0x1032f3140` | `__const` / `__cstring` | `0x1032c3ee8` / `0x1032c45c8` |
| QoS bandwidth auto-fill guard | fill only when upload **and** download ≥ `0x401` (1025 kbps); values converted int→double and passed raw (Kbps) to `setDownloadBandwidth:` / `setUploadBandwidth:`; fields cleared when ≤ 0 | `-[QoSSetTotalBandwidthViewController speedTestSuccessedUploadSpeed:downloadSpeed:]` / `updateDownloadBandwidth:uploadBandwidth:` | `0x1000e7aec` / `0x1000e5f44` |
| Speed-test result consumption | router-polled `userCommandSpeedTestInfoGetDone:` drives the QoS page | `-[QoSSetTotalBandwidthViewController userCommandSpeedTestInfoGetDone:]` | `0x1000e8ba8` |
| Speed-test card value | **`"%0.2f"`** of the Mbps value, **`"--"`** when zero, fixed **Mbps** unit | `-[VMNDCardSpeedTestInfo curDownloadSpeedString]` / `curDownloadUnitString` (and the `curUpload…` pair) | `0x1006bd9b0` / `0x1006bda64` / `0x1006bdadc` / `0x1006bdb90` |
| Speed-test result tiers | image at download **≥ 50 / ≥ 15 / ≥ 8 / > 0 / == 0** Mbps | `-[VMNDCardSpeedTestInfo resultImageName]` | `0x1006bd72c` |
| Speed-test score | **60/50/40/30/20/10/0** at **≥100/≥50/≥30/≥15/≥8/>0/==0** Mbps | `-[VMNDCardSpeedTestInfo score]` | `0x1006bd840` |
| High Priority duration domain | Always = **−1**, 1 h = **3600**, 2 h = **7200**, 4 h = **14400** seconds (constants at `0x1032c4620–0x1032c4638`; 4-entry map re-read this pass) | `+[VMClientInfo highPriorityDurationMap]` / `-[TPFakeDataCenter randomHighPriorityDuration]` | `0x1006d844c` / `0x100639404` |
| Duration value → display string | reverse map used when showing a saved duration | `+[VMClientInfo highPriorityDurationKeyFromValue:]` | `0x1006d8abc` |
| High Priority picked in QoS | duration handed straight to the save path | `-[QoSAviraViewController didTapActionSheetHighPriorityWithDuration:forClient:]` | `0x100101638` |
| High Priority picked in client detail | sheet index mapped, saved via `modifyHighPriorityWithIsSwitch:indexPath:` | `-[ClientDetailViewController didTapActionSheetHighPriorityWithIndex:indexPath:]` | `0x1000f0b2c` |
| Per-device speed-limit display | limits stored in **Kbps**; `cmp #0x3e8`: **< 1000 → raw `kbps`, ≥ 1000 → magic ÷1000 → `Mbps`** (units at `0x103b0ae78/0x103b0ae80`) | `-[ClientSpeedLimitViewController changeNumberToString:]` | `0x10011b1f4` |
| Speed-limit device cap | data-driven `maxSpeedLimitCount`; 64 hardcoded in the key `ClientUpTo64DevicesCanTurnOn` | key/string in `__cstring` | `0x1035ae3b8` / `0x10357cf8d` |
| Reward-time options | **0.5 h / 1 h / 2 h / Unlimited** (doubles `0x3FE/0x3FF/0x400`), default **30 min** (`0x1e`) — re-read this pass | `-[TAUMessageCenterSetRewardTimeViewController viewDidLoad]` | `0x10021df84` |
| Reward-time confirm | rewardAction block → `rewardMember:time:bypassTime:` | `-[TAUMessageCenterSetRewardTimeViewController clickConfirmButton]` / `-[ALUnitedParentalControl rewardMember:time:bypassTime:]` | `0x10021ebec` / `0x1000366a4` |
| Latency → signal tier | doubles 100 / 200 / 300 ms, separate invalid-latency state — re-read this pass | `-[TAUVPNClientSelectAndPingTableViewCell getSignalImgWithLatency:]` | `0x100848ed4` |
| Client signal level | level compared with ints **0/1/2** at `0x1032f3410–0x1032f3420`; **0 → hidden**, 1 → Weak, 2 → Medium, else → Strong | `-[VMClientInfo signalLevelStr]` | `0x1006d6900` |
| Kbps→Mbps helpers (legacy) | `VMBandwidth` divides by **1024** (`ucvtf …,#0xa`) with `%.0f/%.1f/%.2f` by fraction, empty below 1; the Internet-Backup cell divides by **1000** (double `1000.0`) with the same format selection. The general display path (`NetworkUIUtils`) is the ÷1000 one. | `+[VMBandwidth transKbpsToMbps:]` / `-[TAUInternetBackupSpeedUpCell transKbpsToMbps:]` | `0x100606f58` / `0x100872094` |
| Bandwidth ≥ 1 Mbps copy | `QosBandwidthAtLeast1Mbps` / `bandwidthAtLeastOneMbps` keys | `__cstring` | `0x10350c351` / `0x103521fcf` |

Lifter caveats (recorded in the evidence ledger): register-level variables, assumed
calling convention, branch conditions rebuilt from flags, and Ghidra unavailable for
this binary — so each row above is cross-checked against a second function or a
constant-pool read before being trusted. ObjC call sites are invisible to plain
xrefs (everything goes through `objc_msgSend` thunks), so callers were found by
walking the thunks (`adrp x1, <selref page>; ldr x1, [x1, #off]; br _objc_msgSend`)
and listing xrefs to the thunk entries.

## Appearance

Light / Dark / "Follow System" (`appearance`, `light`, `followSystem`,
`followSystemTip` — SideBar.strings).

## Estimated values (not found in the bundle)

- Speed-test phase durations (router-side; the decompiled flow confirms the app only
  polls `userCommandSpeedTestInfoGetDone:` — no timings live in the app). The speed
  test itself is no longer part of the rebuild (no real data source).
- Dark-mode surface colors (only dark text colors are in the plists).
- Danger/offline red (no red key found in the plists read; a neutral red is used).
- Deco LAN subnet `192.168.68.x` (common Deco default; was used for sample IPs —
  the rebuild shows real IPs from the unit now).

Previously estimated, now **confirmed by decompilation** (see the Decompiled rules
section): High Priority durations (seconds, Always = −1), the QoS auto-fill guard
(both directions ≥ 1025 kbps), reward-time options (0.5/1/2/Unlimited, default 30 min),
per-device speed-limit units (Kbps, displayed /1000) and the latency signal tiers
(100/200/300 ms). This pass additionally replaced the last web-UI-derived estimate:
**the client-rate display rule is the app's own ÷1000 cascade** (kbps < 1000 →
`kbps`, else ÷1000 → `Mbps`, ÷1,000,000 → `Gbps`, adaptive 0/1/2 decimals, `-1` →
`"- - "`), and the speed-test card format is `"%0.2f"` + fixed `Mbps` with `"--"`
for zero — both now implemented in the rebuild (`state.rs` `rate_label` /
`SpeedTest::mbps_label`).

Previously estimated, now **confirmed live** (see the Local web API section): the
unit's management port (plain HTTP 80 on the unit's own address) and the login
protocol's exact wire format (urlencoded sign/data, error -5002 with 8 attempts
allowed before the lockout).

## Local web API (historical reference — not called by the current desktop app)

The current Tauri desktop app does not call this HTTP API; it reads every screen
over TMP-over-SSH (next section, and API.md §7). The notes below are preserved as
a verified protocol record (retained in `app/src/api.rs` alongside active
port-`20001` LAN discovery), matching API.md §6.

Served by the Deco unit itself on plain HTTP — the same API the unit's own web page
(`/webpages/index.html`, a jQuery app whose scripts were pulled from the person's
live unit at 192.168.15.165). Sources: the unit's `js/libs/encrypt.js`,
`js/libs/tpEncrypt.js`, `modules/login/localLogin/controllers.js`, the per-module
`models.js` files, plus live probes and one controlled browser login recorded as
evidence `ev_169ab4a13f21…`.

**Login handshake** (all values verified against the live unit):

| Step | Request | Answer |
|---|---|---|
| 1 | `POST /cgi-bin/luci/;stok=/login?form=keys` body `{"operation":"read"}` | `result.password = [RSA modulus hex, exponent 010001]` |
| 2 | `POST /cgi-bin/luci/;stok=/login?form=auth` body `{"operation":"read"}` | `result.key = [modulus, exponent]`, `result.seq` |
| 3 | `POST /cgi-bin/luci/;stok=/login?form=login` body **form-urlencoded** `sign=<hex>&data=<b64>` | `{"data":…}` decrypts to `{stok}` or `-5002` |

- The body of step 3 is **form-urlencoded even though the Content-Type header is
  application/json** (jQuery serializes the `{sign,data}` object that way) — a JSON
  body is refused with HTTP 403 (learned from the controlled browser login,
  evidence `ev_169ab4a13f21…`).
- `data` = base64 of AES-128-CBC-PKCS7 over `{"params":{"password":<rsa>},"operation":"login"}`,
  key and iv being random 16-digit strings (tpEncrypt.js `genKey`).
- `password` = the admin password RSA-encrypted (PKCS#1 v1.5, lowercase hex) with the
  *keys* key from step 1 (`$.su.encrypt` in encrypt.js).
- `sign` = RSA of `k=<key>&i=<iv>&h=<md5>&s=<seq+len(data)>` with the *auth* key from
  step 2; strings longer than 53 chars are split at 53 and each half encrypted
  (tpEncrypt.js `getSignature`). `md5` = MD5("admin" + password), lowercase hex
  (`setHash("admin", e)` in localLogin/controllers.js).
- Wrong password → `error_code -5002` with `result.failureCount` / `attemptsAllowed`
  (**8 allowed** on this unit, verified live: failureCount=2 attemptsAllowed=8);
  lockout → `-5003`/`-5007` (localLogin `loginFailDealer`).

**Login semantics and failure behavior (verified this pass):**

- The local web login is titled **"Log In with Owner TP-Link ID"** and its
  password field is the **password of the owner TP-Link ID** — the account
  that set up the Deco network (the unit's own login page language,
  `locale/en_US/lan.js`: `LOGIN.LOCAL_PASSWORD` "Enter the password of the
  owner ID to manage the Deco network", `LOGIN.OWNER_ID` "Owner TP-Link ID
  is the ID that you used to set up the Deco network via the Deco app.").
  The earlier wording "admin password" was ambiguous; the rebuild's form
  now says TP-Link account password.
- The unit's own login controller **disables the login button for 30 s
  after every wrong password** (`countDownSec = 30` in
  `modules/login/localLogin/controllers.js`, read from the live unit) and
  locks at `-5003`/`-5007` after the attempts budget; `attemptsAllowed` is
  data-driven (8 in the 11:38 verification, **9** in this pass's check).
  The rebuild now matches the 30 s pause.
- **Every unit in the mesh serves this login**, and the failure counter is
  per unit. This pass's diagnostic attempt landed on 192.168.15.165 and
  answered `failureCount=1 attemptsAllowed=9` — the counter was **0**
  before it, so the person's earlier failed logins never reached that
  unit's login endpoint (wrong address or the empty-field silent no-op
  the form had before this fix). The two failures spent at 11:38 had also
  reset to 0 within ~1 h (**reset cause unverified** — success or expiry).
- **Network discovery (this pass):** five Deco units answer on this LAN —
  192.168.15.122 (`Deco_6876`), .160 (`Deco_5BC2`), .165 (`Deco_5BC8`),
  .192 (`Deco_ADE0`), .203 (`Deco_B058`), each reporting its factory SSID
  via the unauthenticated `/login?form=default_info` — while the OpenWrt
  gateway 192.168.15.1 does not answer `login?form=keys`, so the probe
  tells Decos from other LuCI routers. The unit's DHCP name
  `deco-3rdfloor` does **not** resolve, which is why a typed name failed.
  The rebuild's "Find my Deco" scans the local /24 that way (1.5–2 s
  measured) and never spends login attempts.
- Session calls: `POST /cgi-bin/luci/;stok=<stok>/<path>?form=<f>` with the same
  urlencoded sign/data over `{"operation":…,"params":…}`, sign = RSA(`h=<md5>&s=<seq+len>`);
  answers `{"data":…}` decrypt to `{result:…, error_code: 0}`; `{"data":""}` means
  the session timed out.

**Data and management endpoints** (from the unit's own model mappings):

| Endpoint | Used for | Key fields |
|---|---|---|
| `/admin/device?form=device_list` | Deco units + topology | mac, device_model, custom_nickname (base64), role (`master`), previous (parent mac), device_ip, group_status, software_ver, hardware_ver, new_version, need_to_upgrade |
| `/admin/client?form=client_list` + params.device_mac (`default` or a unit MAC) | clients | name (base64), client_type, mac, ip, down_speed/up_speed (Kbps), interface (band2_4/band5/band6/mlo/wired/zigbee/bluetooth), enable_internet, enable_priority, online |
| `/admin/network?form=internet` | internet status | ipv4.inet_status ONLINE/OFFLINE |
| `/admin/network?form=wan_ipv4` | WAN | dial_type, ip |
| `/admin/network?form=performance` | CPU/memory | cpu_usage, mem_usage (fractions ×100 shown as %) |
| `/admin/wireless?form=wlan` | radios | band2_4.host.ssid (base64), guest/iot/mlo enable flags, channels |
| `/admin/device?form=mode` | mode | sysmode, workmode |
| `/admin/cloud_account?form=get_deviceInfo` | network name | device_name (base64) |
| `/admin/device?form=system` `{operation:"reboot", params:{mac_list:[{mac}]}}` | reboot one unit | — |

- Polling: the unit's web app reloads **clients every 10 s** (mapClients/controllers.js)
  and performance every 5 s (mapRouter/controllers.js); the earlier HTTP rebuild pulled every 10 s (superseded by the pausable 15 s auto-refresh in the TMP-only Tauri UI below).
- Client rates arrive in Kbps; the unit's web UI shows Kbps below 1024 and
  Mbps above (mapClients real-time-rate renderer). The rebuild deliberately does
  NOT copy the web renderer: it uses the iOS app's own decompiled rule
  (`NetworkUIUtils` ÷1000 cascade, kbps/Mbps/Gbps — see the Clients section),
  which is the behavior of the app this project reimplements.
- Names/SSIDs are base64-encoded by the unit and decoded for display.

**Not served by this API**: Wi-Fi name/password editing (and every write the
desktop app does not expose). Speed test, QoS, parental controls, and the
message center—along with mesh units, clients, WAN/LAN, Wi-Fi radios, and
CPU/memory—are served by the Deco app's own TMP-over-SSH control channel, which
is the desktop app's sole live connection (next section).

## The Deco app channel (TMP over SSH) — the desktop app's sole live connection

The official app's own control channel, spoken locally. Protocol values and the
full opcode registry are ported from **pydeco** v0.2.0 (`github.com/mthsg/pydeco`,
MIT — reverse-engineered from the Deco app `com.tplink.tpm5`, verified against
a captured live session) into the standalone Rust crate `crates/pydeco`, which
`app/src/tmp.rs` re-exports as a thin facade. The desktop app (`app/src/worker.rs`)
uses this channel strictly read-only.

| Value | Rule |
|---|---|
| Transport | SSH to the unit (dropbear, port **20001**), then a direct-tcpip tunnel to the TMP daemon at `127.0.0.1:20002` |
| SSH user | `hex(SHA-1(TP-Link account email))`; password = the account password; **one attempt** (the unit counts failures) |
| Handshake | **none** — opening the channel is the connection; the raw-TCP `[1,1,1,0]` CONNECT must *not* be sent here |
| Session | one ALLOC (`0x0001`, empty body) → 32-hex token, kept, never resent |
| Framing | TMP type-5: `[1][1][5][0][len u16][0][0][seq u32][crc u32]`, CRC-32 computed with placeholder `0x5A6B7C8D` then written back at offset 12; `seq` starts at 1. Business v2 inside: `[1][2][opcode u16][ptype][err][txid u16][crc u32][total u32][offset u32]`, ptype 2 request / 5 response / 4 pull-fragment |
| Read body | `{"config_version": <ms>}` → `{"error_code": 0, "result": …}`; keep-alive (type 4) answered with `[1,1,4,0]` |

**Reads the desktop app uses** (`crates/pydeco/src/opcodes.rs`, re-exported via
`app/src/tmp.rs`; 12 opcodes after `ALLOC` `0x0001`, in pydeco's live-confirmed
set except speed test `0x4010`, which is mapped and answered on the live unit):

| Opcode | Read | Result keys used |
|---|---|---|
| `0x4001` | system info | `group_data`, `operation_mode`, `working_status` |
| `0x4004` | WAN/LAN status | `wan`, `lan` (`ip_info`, `dial_type`, `ipv4.inet_status`) |
| `0x4009` | radio info | `band2_4`, `band5_1`, `band6` (`host`, `guest`, channel, width) |
| `0x400F` | Deco units | `device_list` |
| `0x4010` | speed test results | `down_speed`, `up_speed`, `ping_time`, `last_speed_test_time` |
| `0x4012` | clients | `client_list` |
| `0x4028` | message center | `message_list` |
| `0x40A0` | operation mode | `mode` |
| `0x4219` | QoS bandwidth | `upstream_bandwidth`, `downstream_bandwidth` |
| `0x4270` | parental controls | `owner_list` (profiles) |
| `0x42F0` | Wi-Fi band settings | `band2_4`, `band5`, `band6`, `iot`, `mlo` |
| `0x4317` | per-device resources | filtered by `device_id` (CPU / memory) |

- Reads run on connect, on manual refresh, and on a pausable 15 s
  visibility-aware auto-refresh in the Tauri UI (`desktop/src/App.tsx`); each
  failure is logged in the collapsible call log on the Services page and never
  faked. A dead channel (EOF) is reported and closed.
- Writes over TMP are **not** exposed in the desktop app: `crates/pydeco` keeps
  them behind an explicit `WriteGuard` (`confirm` / `allow_unconfirmed`), most
  payload shapes are capture-unconfirmed, and an immediate reboot opcode is not
  in the live-confirmed set. `app/src/worker.rs` never calls `DecoClient::set`,
  and because the desktop app does not call the HTTP web API either, no writes
  or reboot actions are exposed.
- The SSH layer (`crates/pydeco/src/transport.rs`) uses the system `ssh`
  (OpenSSH) with `-L` forwarding, `NumberOfPasswordPrompts=1`,
  `PubkeyAuthentication=no`; the account password travels via a `0o700`
  ask-pass helper owned by an RAII `AskpassGuard` that removes it the moment
  the tunnel is up or refused. After a successful sign-in, the Tauri backend
  stores the login in the macOS Keychain (`desktop/src-tauri/src/credentials.rs`)
  for auto-connect on launch; passwords never enter snapshots, events, or logs.
  The unit's host key is ignored (`StrictHostKeyChecking=no`, known-hosts files
  `/dev/null`) because dropbear regenerates it on reboot.
- Defensive mapping notes: message item keys are mapped defensively in
  `state.rs`, and speed-test values are treated as Kbps, like every other Deco
  rate field.

## Underlying services (API)

The app reaches its network through five services, all mapped in **API.md** with
string/class addresses. The iOS app's own local path (SPAKE2+/TLS/TMP stream
on raw TCP) is mapped in API.md §4; the same TMP business protocol is also
reachable without SPAKE2+ through the unit's SSH daemon — that is the sole live
channel the desktop app speaks (previous section, API.md §7). The unit's own
local web-management API is no longer called by the desktop app and is kept as
historical reference — see the earlier section and API.md §6.
