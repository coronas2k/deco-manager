# How the TP-Link Deco app formats its values

Source: the TP-Link Deco app for iOS, bundle `com.tplink.aria`, version 3.10.791 (build 2696).
The rules come from its localization files, theme lists, class and function names and
decompiled code. Hexadecimal numbers such as `0x1006d4258` are addresses in its main
program. Rule 6 of `CLAUDE.md` lists what Deco does differently.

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
  2 → Medium, anything else → Strong.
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
  are joined by the `"%@ %@"` format at `0x103b486c8`.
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
  **0x1006bdb90**, which format over the `"Mbps"` slot at `0x103a76fb0`). The results
  arrive in Kbps (see the QoS auto-fill guard at 0x1000e7aec) and are divided by 1000.
- **Decompiled result tiers** (`-[VMNDCardSpeedTestInfo resultImageName]` at
  **0x1006bd72c**): the download value (Mbps) picks one of five images at
  **≥ 50 / ≥ 15 / ≥ 8 / > 0 / == 0**; the racing-game **score**
  (`-[VMNDCardSpeedTestInfo score]` at **0x1006bd840**) maps the same value to
  **60 / 50 / 40 / 30 / 20 / 10 / 0** at **≥ 100 / ≥ 50 / ≥ 30 / ≥ 15 / ≥ 8 / > 0 /
  == 0** Mbps.
- **Decompiled latency→signal tiers**
  (`-[TAUVPNClientSelectAndPingTableViewCell getSignalImgWithLatency:]` at
  **0x100848ed4**): the app maps a latency in ms to a signal image using the doubles
  `0x4059`/`0x4069`/`0x4079` = **100 / 200 / 300 ms** (best image below 100 ms, then one
  tier per band, worst at ≥ 300 ms, plus a separate no-signal state for an invalid
  latency).
- The test itself runs **on the main Deco router**, not in the app (the app polls
  `userCommandSpeedTestInfoGetDone:` — decompiled for the QoS flow at **0x1000e8ba8**;
  the animation controller `SpeedTestAnimationViewController3` subscribes to results),
  so phase timings are router-side.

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
- Guest network copy: guests get a separate network;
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
from the main program and is cited by entry address:

| Rule | Value / formula | Function | Address |
|---|---|---|---|
| Client rate display | Kbps in → **kbps < 1000, Mbps = kbps/1000 < 1,000,000, Gbps = kbps/1,000,000**; decimals 2 (<1) / 1 (<10) / 0; `-1` → `"- - "` | `-[VMClientInfo stringWithSpeed:]` + `NetworkUIUtils speedValueWithSpeed:` / `speedUnitWithSpeed:` / `getFormatSpeedValue:` | `0x1006d4258` / `0x10060baa0` / `0x10060b9f4` / `0x10060c848` |
| Rate unit constants | `1000.0` and `1000000.0` doubles; units `kbps`/`Mbps`/`Gbps` at `0x1033f4f98/9d/a2`; sentinel `-1` at `0x1032f3140` | `__const` / `__cstring` | `0x1032c3ee8` / `0x1032c45c8` |
| QoS bandwidth auto-fill guard | fill only when upload **and** download ≥ `0x401` (1025 kbps); values converted int→double and passed raw (Kbps) to `setDownloadBandwidth:` / `setUploadBandwidth:`; fields cleared when ≤ 0 | `-[QoSSetTotalBandwidthViewController speedTestSuccessedUploadSpeed:downloadSpeed:]` / `updateDownloadBandwidth:uploadBandwidth:` | `0x1000e7aec` / `0x1000e5f44` |
| Speed-test result consumption | router-polled `userCommandSpeedTestInfoGetDone:` drives the QoS page | `-[QoSSetTotalBandwidthViewController userCommandSpeedTestInfoGetDone:]` | `0x1000e8ba8` |
| Speed-test card value | **`"%0.2f"`** of the Mbps value, **`"--"`** when zero, fixed **Mbps** unit | `-[VMNDCardSpeedTestInfo curDownloadSpeedString]` / `curDownloadUnitString` (and the `curUpload…` pair) | `0x1006bd9b0` / `0x1006bda64` / `0x1006bdadc` / `0x1006bdb90` |
| Speed-test result tiers | image at download **≥ 50 / ≥ 15 / ≥ 8 / > 0 / == 0** Mbps | `-[VMNDCardSpeedTestInfo resultImageName]` | `0x1006bd72c` |
| Speed-test score | **60/50/40/30/20/10/0** at **≥100/≥50/≥30/≥15/≥8/>0/==0** Mbps | `-[VMNDCardSpeedTestInfo score]` | `0x1006bd840` |
| High Priority duration domain | Always = **−1**, 1 h = **3600**, 2 h = **7200**, 4 h = **14400** seconds (constants at `0x1032c4620–0x1032c4638`; 4-entry map) | `+[VMClientInfo highPriorityDurationMap]` / `-[TPFakeDataCenter randomHighPriorityDuration]` | `0x1006d844c` / `0x100639404` |
| Duration value → display string | reverse map used when showing a saved duration | `+[VMClientInfo highPriorityDurationKeyFromValue:]` | `0x1006d8abc` |
| High Priority picked in QoS | duration handed straight to the save path | `-[QoSAviraViewController didTapActionSheetHighPriorityWithDuration:forClient:]` | `0x100101638` |
| High Priority picked in client detail | sheet index mapped, saved via `modifyHighPriorityWithIsSwitch:indexPath:` | `-[ClientDetailViewController didTapActionSheetHighPriorityWithIndex:indexPath:]` | `0x1000f0b2c` |
| Per-device speed-limit display | limits stored in **Kbps**; `cmp #0x3e8`: **< 1000 → raw `kbps`, ≥ 1000 → magic ÷1000 → `Mbps`** (units at `0x103b0ae78/0x103b0ae80`) | `-[ClientSpeedLimitViewController changeNumberToString:]` | `0x10011b1f4` |
| Speed-limit device cap | data-driven `maxSpeedLimitCount`; 64 hardcoded in the key `ClientUpTo64DevicesCanTurnOn` | key/string in `__cstring` | `0x1035ae3b8` / `0x10357cf8d` |
| Reward-time options | **0.5 h / 1 h / 2 h / Unlimited** (doubles `0x3FE/0x3FF/0x400`), default **30 min** (`0x1e`) | `-[TAUMessageCenterSetRewardTimeViewController viewDidLoad]` | `0x10021df84` |
| Reward-time confirm | rewardAction block → `rewardMember:time:bypassTime:` | `-[TAUMessageCenterSetRewardTimeViewController clickConfirmButton]` / `-[ALUnitedParentalControl rewardMember:time:bypassTime:]` | `0x10021ebec` / `0x1000366a4` |
| Latency → signal tier | doubles 100 / 200 / 300 ms, separate invalid-latency state | `-[TAUVPNClientSelectAndPingTableViewCell getSignalImgWithLatency:]` | `0x100848ed4` |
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

## Not found in the app

- Speed-test phase durations: the test runs on the router, and the app only polls
  `userCommandSpeedTestInfoGetDone:`.
- Dark-mode surface colors: only the dark text colors are in the theme lists.
- A red for danger or offline.
