# 06. Accessibility and testing

Target: WCAG 2.2 level AA in both themes, on WebView2 (Windows), WebKitGTK (Linux), WKWebView (macOS, iOS) and Android WebView.

## Accessibility requirements

| Criterion | What it means here |
|---|---|
| 1.1.1, 4.1.2 Names | Every icon button has an accessible name. Decorative icons and dots are `aria-hidden` |
| 1.3.1 Structure | One `<h1>` per screen, `<h2>` per section, landmarks `banner`, `navigation`, `main`. Rows are `<dl>`, tables are `<table>` |
| 1.4.1 Colour | Each status has a word. The selected item has a bar and `aria-current` or `aria-selected` |
| 1.4.3, 1.4.11 Contrast | Only token pairs from [02](02-foundations.md#measured-contrast) |
| 1.4.4 Text size, 1.4.10 Reflow | At 200% scaling a 960px window is 480 CSS pixels: phone layout, one column, nothing cut off. Everything works at 320px width. On phones, text at 200% of the system size stays readable and usable; Android WebView follows that setting by itself, on iOS it has to be tried. Only tables may scroll sideways |
| 1.4.12 Text spacing | Use minimum heights, never fixed heights, on elements that contain text (exceptions: list rows with one-line ellipsis) |
| 1.4.13 Hover content | Tooltips open on focus too, close with Escape, and stay while hovered |
| 2.1.1 Keyboard | Everything works without a mouse, including map nodes and side-scrolling tables. The content, a detail or a table takes the focus while there is something to scroll in it, and only then |
| 2.4.7, 2.4.11 Focus | 2px ring, never covered by the page bar or list toolbar (`scroll-padding-top` 48px in list panes) |
| 2.5.8 Target size | Mouse: 24x24px at least; our smallest is the 24px search clear button. Touch: 48x48px |
| 1.3.4 Orientation | Both directions work. Do not lock one |
| 2.5.1 Gestures | A single tap does everything |
| 3.3.1, 3.3.8 Forms | Errors in text next to the field. Pasting a password works; password managers are not blocked |
| 4.1.3 Status messages | See live regions |

**Focus order on phones:** Back, title, Refresh, banner buttons, content, bottom bar.

**Focus order:** skip link ("Skip to content", visible on focus), navigation items, appearance, Pause, Refresh, banner buttons, content in source order. In split views: search, unit, status, sort, direction, Online group button, Online list, Offline group button, Offline list, Blocked group button, detail.

**Live regions**

| Event | How | Text |
|---|---|---|
| Connection state changes | one `role="status"` in the page bar | "Connected", "Connecting", "Paused" |
| Failure, locked, identity changed | `role="alert"` banner | Title and body |
| Manual refresh finished | `role="status"` | "Updated 18:30:00" |
| Automatic refresh | **silent** | none |
| Filter result | `role="status"`, after 500ms | "Showing 3 of 4" |
| Copy | `role="status"` | "Copied" |
| Discovery | `role="status"` | "Looking for Decos…", then "2 Decos found" |

**Shortcuts** (Cmd instead of Ctrl on macOS)

| Keys | Action |
|---|---|
| Ctrl+1 to Ctrl+9, Ctrl+0 | Screens in navigation order |
| Ctrl+R, F5 | Refresh data. Always prevent the webview's own page reload |
| Ctrl+F | On Clients: focus search. Elsewhere: nothing special |
| Escape | Clear search, close list, tooltip or dialog |

No single-letter shortcuts. Show each shortcut in the item's `title`.

## Acceptance criteria

### Shell, tokens and states

| ID | Criterion |
|---|---|
| UI-001 | The sidebar lists the ten items in the order and groups of 03. The current one has `aria-current="page"`, neutral fill and the 3px bar |
| UI-002 | Desktop: at 860x600 all ten items and the footer are visible without scrolling |
| UI-003 | Sidebar is 208px below 1200px and 240px from 1200px; split list is 312, 340 and 416px at 860, 960 and 1200px |
| UI-004 | No horizontal page scroll at 860, 960, 1280, 1440 and 1920px, nor at 320, 360, 390, 480 and 768px |
| UI-005 | Appearance has System, Light and Dark. The choice survives a restart. System follows the OS live |
| UI-006 | Page bar shows dot, state word and time for each state in 03 |
| UI-007 | Refresh calls `pull` once per press, is ignored while refreshing, and gives up after 30 s |
| UI-008 | With auto-refresh on, data older than 60 s shows "Out of date" and the stale banner; with it off, after 300 s |
| UI-009 | Failed with data keeps the data and shows the danger banner with `snap.error` and the time, on every data screen |
| UI-010 | Failed without data, connecting without data, and signed out show their own view, never empty rows |
| UI-011 | A non-empty `snap.sync_summary` shows the partial-read banner on every screen |
| UI-012 | No rendered page contains `role="switch"`, a checkbox, or an input, select or button for a router setting |
| UI-013 | All fonts, icons and images come from the bundle; no CSP error in the console |
| UI-014 | With reduced motion, nothing moves |
| UI-015 | Empty strings show "Not reported"; "Off" is never used for missing data |
| UI-016 | All shortcuts work and Ctrl+R does not reload the page |
| UI-017 | Router-supplied text with HTML in it is shown as plain text. Arabic names start at the left edge and read correctly |

### Overview

| ID | Criterion |
|---|---|
| UI-101 | Verdict follows the table in 05, first match wins |
| UI-102 | Summary shows "3/3 online", "3/4 online" and the update count; the update part is absent at 0 |
| UI-103 | Download and Upload are the main Deco's own reading and the note says "Main Deco"; "- -" when it is missing or negative |
| UI-104 | Map joins units by `snap.units[].parent_mac`. Unknown, empty, own and looping parents attach to the main unit without error |
| UI-105 | More than 4 map rows, or too many columns, shows the tree list instead |
| UI-106 | Each map unit is a button with the full name described in C-08 and opens that unit |
| UI-107 | The Internet address is shown in full; there is no Show or Hide control for it |
| UI-108 | Online clients: 5 rows below 1200px, 10 from 1200px, busiest first; rows do not reorder on refresh |
| UI-109 | From 1200px clients are in the right column; focus order is unchanged |
| UI-110 | Verdict, metrics, map and Internet address are visible at 860x600 without scrolling when no banner is shown |

### Clients

| ID | Criterion |
|---|---|
| UI-201 | Search matches name, IP, MAC, type and link, ignoring case |
| UI-202 | Unit and status filters combine with search. "Showing X of Y" is right |
| UI-203 | All seven sort keys work in both directions; IP sorts as numbers |
| UI-204 | Online is open, Offline and Blocked are closed at first; Offline opens for the "Offline" filter and for a search hit |
| UI-205 | Arrow keys move and select; the detail follows |
| UI-206 | Selection, scroll position and focus survive a refresh |
| UI-207 | A vanished client keeps its detail with "No longer reported by the Deco" |
| UI-208 | Paused, Offline and Priority show as badges; Private MAC shows in the detail |
| UI-209 | Offline clients show no rate in the list and "- -" in the detail |
| UI-210 | 200 clients: typing in search updates the list within 100ms on a mid-range laptop |
| UI-211 | A 64-character name is cut with an ellipsis in the list and wraps in the detail |
| UI-212 | Not reported, no clients and no match are three different messages |

### Other screens

| ID | Criterion |
|---|---|
| UI-301 | "All Decos" is selected first and shows the five mesh settings and the firmware list |
| UI-302 | Units are indented by depth, 4 levels at most |
| UI-303 | Unit detail shows every field of the table in 05 in order |
| UI-304 | Null CPU, RAM or rates show "—"; the other values still show |
| UI-305 | "Show clients" opens Clients filtered to that unit |
| UI-306 | An offline unit has the warn badge and "Satellite · Offline" |
| UI-401 | Networks, bands and radio rows appear in the order of 05 with today's text |
| UI-402 | Missing bands show one "Not reported" row |
| UI-403 | The word "password" does not appear on the Wi-Fi screen |
| UI-501 | All 19 entries of the Internet table are present |
| UI-502 | WAN, gateway and IPv6 addresses are shown in full |
| UI-503 | Speed test values use `rateLabel` ("942 Mbps"); zero is "--" |
| UI-504 | No speed test shows "No result", no answer shows "Not reported", and neither shows a start button |
| UI-601 | LAN IP uses `snap.lan_config`, else `snap.lan` |
| UI-602 | Four tables have captions, column headers and today's columns |
| UI-603 | Each table tells "Not reported" from its empty sentence |
| UI-604 | At 860px a wide table scrolls inside its own region and can be scrolled by keyboard |
| UI-701 | All rows and three lists are present in the order of 05 |
| UI-702 | Profile caption leaves out the parts that do not apply |
| UI-703 | Each list tells "Not reported" from its empty sentence |
| UI-801 | Known raw titles are translated; unread messages have the "Unread" badge and are counted in the sidebar |
| UI-802 | The three empty cases in 05 are distinct; the read-only note is always there |
| UI-951 | About shows the version and the three rows about reading; "Writes" is "None"; the refresh text follows the auto-refresh setting |

### Connection

| ID | Criterion |
|---|---|
| UI-901 | Without a saved login the app starts here; with one it starts on Overview |
| UI-902 | Opening the address list starts one `discover`; results show IP and model; typing stays possible |
| UI-903 | Nothing found, and a discovery error, each show their text and "Search again" |
| UI-904 | Submitting empty fields shows field errors and calls no command |
| UI-905 | Blank password is accepted only when address and email equal the saved login |
| UI-906 | The password field is emptied after Connect; the password is not in the DOM, storage, console or call log |
| UI-907 | "Forget saved login" asks first; cancel changes nothing |
| UI-908 | Disconnect clears the data and keeps the saved login |
| UI-909 | Call log: newest first, right counts, failed lines marked with a word |
| UI-910 | The locked state never retries by itself and does not accept a blank password |
| UI-911 | Paused shows Resume; waiting shows a countdown that is not announced each second, and no button to try earlier |
| UI-912 | An identity change shows both fingerprints, focuses "Stay disconnected", and needs a second confirmation to trust |

### Phones and tablets

| ID | Criterion |
|---|---|
| UI-020 | Under 600px width, or under 480px height, the bottom bar replaces the sidebar. Only one main navigation is in the document |
| UI-021 | More lists the other eight screens in the sidebar's groups, then address, account and appearance. Its tab is current on each of them |
| UI-022 | Choosing a client, a unit or a screen under More pushes it. Back returns to the same scroll position and focuses the row |
| UI-023 | Android's Back follows the order in 03 and leaves the app only from Overview |
| UI-024 | With `pointer: coarse`, every control is at least 48x48px and input text is 16px |
| UI-025 | Page bar, bottom bar and dialogs keep clear of the safe areas, upright and on the side |
| UI-026 | With the keyboard open, the focused field and its error are visible and "Connect" can be reached |
| UI-027 | Turning the device keeps the screen, selection, filters and typed text |
| UI-028 | No function needs hover, a long press or a swipe |
| UI-029 | Leaving the app ends the router session. Returning shows the last data at once, then "Connecting", then new data |
| UI-030 | An unreachable Deco shows "Can't reach your Deco", never a password error, and no password is sent |
| UI-031 | Planned: the system's local network question does not cancel a sign-in |

## Existing e2e tests

Files: `desktop/e2e/app.spec.ts`, `desktop/e2e/tmp-parity.spec.ts`. The parity fixtures and the Rust contract do not change. Assertions about values stay; mostly the place where the value is looked up changes.

**Must keep passing without edits:** the Wi-Fi strings; Security strings except "Kids"; Messages texts; call log lines and the button `/TMP call log/`; About rows; labels "Filter by status", "Filter by Deco unit", "Account email", "Account password", "Toggle suggestions"; placeholder `/Filter by name/i`; "Showing X of Y"; "Refresh data now"; `html` class `light`; "3/3 online", "3/4 online", "16% / 50%"; recorded calls `pull`, `discover`, `connect`; no page errors.

**Must change:**

| Assertion today | Change | Why |
|---|---|---|
| Any test start | Fix the clock: `page.clock.setFixedTime(...)` at the snapshot time plus 5 s, before `goto` | Fixture times are fixed, so the new stale state would show and "18:30:00" would appear twice |
| Nav clicks by button name | Look up inside `getByRole("navigation")`, `exact: true` for items without a badge | "Clients" also matches "All clients" |
| "Dashboard", "Services", "Network" | "Overview", "Connection", "Internet" and "Local network" | Renamed or split |
| `banner.getByText("Deco Units", { exact: true })` | "Deco units" | Sentence case; exact match is case sensitive |
| Button "Connect" | add `exact: true` | Also matches "Connection" |
| "Disconnected" | "Signed out" | New state word |
| `tbody tr` counts 4, 3, 2, 1 on Clients | `getByRole("option")`: 3 (Offline is closed), 3, 2, 1 | List instead of table |
| "Workstation", "Living Room iPhone", "19 Mbps", "Priority", "Paused" on Clients | Scope to the listbox | The detail repeats the selected client |
| "Private MAC" count 2 | Select each of the two clients and check the detail | Moved to the detail |
| "Smart Plug" row, parity | Open the Offline group first | Closed at first |
| "CPU / RAM 16% / 50%", "CPU / RAM 14% / 50% · Down 28 Mbps · Up 4.2 Mbps", "Down 12 Mbps · Up 850 kbps", unit MACs | Select the unit, then check CPU, RAM, Download, Upload and MAC | Split into metrics and rows |
| "Update 1.3.6 …" count 2 | Once in the firmware list, once in the unit's detail | List badge says "Update available" |
| "Online" exact, parity | "Internet is online" | Verdict sentence |
| WAN "Dynamic IP · 203.0.113.42", gateway and IPv6 | Same text; check on Overview (WAN) and Internet (all three) | Always shown (decision 1) |
| Gateway, DNS, QoS on Dashboard | Check on Internet | Moved |
| LAN IP on Dashboard | Check on Local network | Moved |
| Parental name on Dashboard; "Kids" on Security | Check on Security, scoped to its section | Moved; name can appear twice there |
| `/Down 942 Mbps · Up 419 Mbps · 12 ms/` | "942 Mbps", "419 Mbps" and "12 ms" on Internet | Now separate figures (decision 2) |
| "WireGuard" on Network | Check on Internet | Split |
| Settings button, `menuitemradio` "Light", "Off" | `radio` "Light" in the sidebar; `radio` "Off" on Connection | Menu removed |
| After Connect: "Disconnect" and "4 calls" visible | Expect Overview, then open Connection and check | The app now goes to Overview |

All 11 image baselines are replaced. One of them is already out of date: `dashboard-dark.png` shows "Down 943 kbps" while the code and fixture give Mbps. The 2% pixel tolerance hides it. For the new set use a lower tolerance (0.005 suggested; confirm that it is stable in CI).

## Tests to add

| Test | Kind |
|---|---|
| `connectionView`, verdict, `meshTree` (loop, unknown parent, no main, 10 units), `linkLevel`, main Deco reading (none, null, negative), sort, message titles, speed format | unit |
| Each connection state from a fixture | e2e |
| No write controls (UI-012) on all ten screens | e2e |
| Every string field emptied: no blank value, no "undefined" or "null" | e2e |
| 60 clients, 10 units in 4 levels, 64-character and Arabic names | e2e |
| Sizes 860x600, 960x640, 1280x800, 1440x900 without horizontal scroll | e2e |
| Sizes 320x568, 360x640, 390x844, 412x915, 844x390, 768x1024, 1024x768 with touch (`hasTouch`, `isMobile`): no horizontal scroll, target sizes, the right navigation | e2e |
| Push, Back, scroll position, focus, and turning the device, in Chromium and WebKit | e2e |
| Back order as a pure function | unit |
| Token contrast from the CSS file | unit |

Manual, on each OS: clipboard, font fallback for Arabic names, select and scrollbar look in dark mode, display scaling at 150% and 200%, one screen reader pass (NVDA, Orca, VoiceOver, TalkBack). Chromium tests do not cover WebKitGTK or WKWebView.

Manual, on a real phone of each kind: safe areas, keyboard on the Connection screen, system text size at 200%, Back, the local network question (allow and refuse), leaving and returning, changing to another Wi-Fi. The iOS simulator does not ask for local network access.

## Screenshots to capture

960x640 unless noted.

| Name | Theme | Content |
|---|---|---|
| `overview-dark`, `overview-light` | both | Connected |
| `overview-1440-dark`, `overview-1440-light` | both | 1440x900 |
| `overview-860-light` | light | 860x600 |
| `overview-failed-dark` | dark | Failed, data kept |
| `overview-stale-light` | light | Stale |
| `overview-many-units-dark` | dark | 10 units, tree list |
| `clients-dark`, `clients-light` | both | Client selected |
| `clients-many-1280-light` | light | 60 clients, long and Arabic names, 1280x800 |
| `clients-no-match-dark` | dark | Empty search result |
| `units-all-dark`, `units-detail-light` | one each | All Decos; one unit with an update |
| `wifi-dark` | dark | |
| `internet-dark` | dark | All rows, addresses shown |
| `local-network-dark` | dark | Full page |
| `security-dark` | dark | |
| `messages-dark` | dark | |
| `connection-signed-out-dark`, `connection-signed-out-light` | both | Form |
| `connection-discovery-dark` | dark | List open with results |
| `connection-connected-dark` | dark | Call log open |
| `connection-failed-light` | light | |
| `about-dark` | dark | |
| `phone-overview-dark`, `phone-overview-light` | both | 390x844 |
| `phone-overview-360-light` | light | 360x640 |
| `phone-clients-light`, `phone-client-detail-dark` | one each | 390x844 |
| `phone-more-dark` | dark | 390x844, unread messages |
| `phone-units-light` | light | 390x844 |
| `phone-local-network-dark` | dark | 390x844, table scrolled sideways |
| `phone-connection-signed-out-light` | light | 390x844 |
| `phone-landscape-dark` | dark | 844x390, Overview |
| `tablet-clients-light` | light | 768x1024, touch sizes |
| `not-reported-dark` | dark | Internet with all fields empty |
| `connection-locked-dark`, `connection-paused-dark`, `connection-waiting-dark`, `connection-identity-dark`, `connection-unsupported-dark` | dark | One state each |
| `connection-unreachable-light` | light | |
| `connection-trust-light`, `phone-connection-forget-dark` | one each | The two questions of C-21, the second at 390x844 |
