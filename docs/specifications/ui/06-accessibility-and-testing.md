# 06. Accessibility and testing

Target: WCAG 2.2 level AA in both themes, on WebView2 (Windows), WebKitGTK (Linux), WKWebView (macOS, iOS) and Android WebView.

## Accessibility requirements

| Criterion | What it means here |
|---|---|
| 1.1.1, 4.1.2 Names | Every icon button has an accessible name. Decorative icons and dots are `aria-hidden` |
| 1.3.1 Structure | One `<h1>` per page, `<h2>` per section and panel, landmarks `banner`, `navigation`, `main`, `complementary`. The flow is a nested list. Rows are `<dl>`, tables are `<table>` |
| 1.4.1 Colour | Each status has a word. The current menu item has a fill and `aria-current`, a chosen row a fill and `aria-pressed`. An offline Deco is dashed, not only amber |
| 1.4.3, 1.4.11 Contrast | Only token pairs from [02](02-foundations.md#measured-contrast) |
| 1.4.4 Text size, 1.4.10 Reflow | At 200% scaling a 960px window is 480 CSS pixels: phone layout with the tree, nothing cut off. Everything works at 320px width. On phones, text at 200% of the system size stays readable and usable; Android WebView follows that setting by itself, on iOS it has to be tried. Only tables may scroll sideways |
| 1.4.12 Text spacing | Use minimum heights, never fixed heights, on elements that contain text (exceptions: list rows with one-line ellipsis) |
| 1.4.13 Hover content | Tooltips open on focus too, close with Escape, and stay while hovered |
| 2.1.1 Keyboard | Everything works without a mouse, including the flow, Find and side-scrolling tables. The content, a panel or a table takes the focus while there is something to scroll in it, and only then |
| 2.1.4 Character keys | No shortcut is a single character without Ctrl or Cmd |
| 2.4.7, 2.4.11 Focus | 2px ring, never covered by the page bar or by a panel over the content: a focused row behind the panel closes it |
| 2.5.8 Target size | Mouse: 24x24px at least; our smallest are the switch, 24px high, and Back, 28px. Touch: 48x48px |
| 1.3.4 Orientation | Both directions work. Do not lock one |
| 2.5.1 Gestures | A single tap does everything, also in a sheet |
| 3.3.1, 3.3.8 Forms | Errors in text next to the field. Pasting a password works; password managers are not blocked |
| 4.1.3 Status messages | See live regions |

**Focus order:** skip link ("Skip to content", visible on focus), menu, Find, connection button, Pause, Refresh, strip button, content in source order, panel. In Devices: Sort on phones, the four filters, "Clear filters" before them while it is there, then the table. In the flow: Internet, router, then each Deco followed by its devices, the same in Columns and Tree. On phones the menu comes last.

**Live regions**

| Event | How | Text |
|---|---|---|
| Connection state changes | one `role="status"` in the page bar | "Connected", "Connecting", "Paused" |
| Failure, locked, identity changed | `role="alert"` strip or note | Title and text |
| Manual refresh finished | `role="status"` | "Updated 18:30:00" |
| Automatic refresh | **silent** | none |
| Find | `role="status"`, after 500ms | "4 results" |
| A filter of Devices changes | `role="status"` | "3 of 21 devices"; nothing without a filter |
| Copy | `role="status"` | "Copied" |
| Discovery | `role="status"` | "Looking for Decos…", then "2 Decos found" |

**Shortcuts** (Cmd instead of Ctrl on macOS)

| Keys | Action |
|---|---|
| Ctrl+1 to Ctrl+4 | Network, Devices, Settings, Messages |
| Ctrl+R, F5 | Refresh data. Always prevent the webview's own page reload |
| Ctrl+F | Open Find, on every page with a menu |
| Escape | Close, in this order: menu, list or tooltip, Find, question, panel |

Show each shortcut in the `title` of its item, and that of Find in its field.

## Acceptance criteria

Numbers of earlier criteria that no longer apply are not reused: UI-002, UI-003, UI-021, UI-022, UI-204, UI-205, UI-210, UI-211, UI-301, UI-302, UI-306, UI-604.

### Shell, tokens and states

| ID | Criterion |
|---|---|
| UI-001 | The menu lists Network, Devices, Settings and Messages in that order. The current one has `aria-current="page"`, the teal fill and teal text |
| UI-004 | No horizontal page scroll at 860, 960, 1120, 1280, 1440 and 1920px, nor at 320, 360, 390, 480, 720, 721 and 768px |
| UI-005 | Appearance has System, Light and Dark. The choice survives a restart. System follows the OS live |
| UI-006 | The page bar shows dot, state word and time for each state in 03, and opens the Connection panel while there is data |
| UI-007 | Refresh calls `pull` with `byUser` once per press, is ignored while refreshing, and gives up after 30 s |
| UI-008 | With auto-refresh on, data older than 60 s shows "Out of date" and its strip; with it off, after 300 s |
| UI-009 | Every state that is not live keeps the data and shows its strip, with the time, on every page with a menu |
| UI-010 | Every state without data shows its own page from 05, never empty rows. The table "Which page a state shows" in 03 holds for each cell |
| UI-011 | A non-empty `snap.sync_summary` shows the strip for a partial read, and "View log" opens Settings at Log |
| UI-012 | Apart from the changes listed in `CLAUDE.md`, rule 1, and Auto-refresh, no rendered page contains `role="switch"`, a checkbox, or an input, select or button for a router setting |
| UI-013 | All fonts, icons and images come from the bundle; no CSP error in the console |
| UI-014 | With reduced motion, nothing moves |
| UI-015 | Empty strings show "Not reported"; "Off" is never used for missing data |
| UI-016 | All shortcuts work, no single character is one, and Ctrl+R does not reload the page |
| UI-017 | Router-supplied text with HTML in it is shown as plain text. Arabic names start at the left edge and read correctly |
| UI-018 | While not live, connectors, bars and Deco outlines use `--flow-past`, numbers `--muted-foreground`, and no setting has a switch. Live, they use `--primary` |

### Network

| ID | Criterion |
|---|---|
| UI-101 | Headline and sentence follow the tables in 05, first match wins |
| UI-102 | The sentence shows "4 Decos, 19 of 21 devices", "1 Deco", and says when either was not reported |
| UI-103 | Download and Upload are the main Deco's own reading, and their description says so; "- -" when it is missing or negative |
| UI-104 | Decos join by `snap.units[].parent_mac`. Unknown, empty, own and looping parents join the main Deco without error |
| UI-105 | Columns or Tree follows the table in 03, for each window and number of Decos in it. Opening a panel does not change the form |
| UI-106 | Every Deco and device is a button with the full name described in C-08 and opens its panel |
| UI-107 | Columns and Tree show the same Decos, devices, counts and order from the same snapshot |
| UI-108 | Busy devices come first, by download. Rows do not change places on an automatic refresh |
| UI-109 | The bar of a device is its download divided by the largest one on the page |
| UI-110 | At 860x600 with 4 Decos, the headline, both figures, every Deco and the first two devices of each are visible without scrolling when no strip is shown |
| UI-111 | Two or more connectors that pass other Decos do not overlap each other, a box or a speed |
| UI-112 | A Deco shows at most 8 devices, the busiest. All others stand behind a count with the right numbers; pressing it shows and hides them, and the choice is kept |
| UI-113 | A device without a known Deco appears under "Deco not reported". No device of the snapshot is missing from the page |
| UI-114 | An offline Deco has a dashed amber box, a dashed connector without a speed, and the word "Offline" |
| UI-115 | A BE63 and an X55 have their own icons, and any other model has the tall one |
| UI-116 | An access point shows "Router" between Internet and the main Deco, without a second line |
| UI-117 | Highlight offers only links in use, with the right numbers, dims all other devices and can be switched off |
| UI-118 | 10 Decos in 4 levels and 200 devices: no overlap, and a refresh takes less than 100ms on a mid-range laptop |
| UI-119 | A 64-character name is cut with an ellipsis in the flow and wraps in the panel |
| UI-120 | An access point shows no value that only a router has, and Settings names what the router does |
| UI-121 | Any other mode, also an empty one, shows every row |
| UI-122 | A change without a clear result can be cleared on its row although the mode has changed |

### Panels and Find

| ID | Criterion |
|---|---|
| UI-201 | Find matches name, IP, MAC, type, link, Deco, setting, value and list entry, ignoring case |
| UI-202 | A device that stands behind a closed count opens its group when it is found |
| UI-203 | Each hit opens what the table in 05 says, and a setting scrolls into view |
| UI-206 | The chosen item, scroll position and focus survive a refresh |
| UI-207 | A vanished device keeps its panel with "No longer reported by the Deco" |
| UI-208 | "Paused" stands in the row of a device without internet access; Private MAC and Priority stand in the panel |
| UI-209 | An offline device shows "Offline" in its row and "- -" in the panel |
| UI-212 | Not reported, no devices and nothing found are three different messages |
| UI-220 | Find opens from its field and from Ctrl+F, holds the focus and returns it |
| UI-221 | Find works with Up, Down, Enter and Escape alone |
| UI-222 | From 1180px a panel stands beside the content, unless the columns would no longer fit; below, it lies over it |
| UI-223 | On phones a panel covers the page, and closing it returns to the same row |
| UI-224 | What was typed in Find is not stored |
| UI-230 | Devices lists every device of the snapshot once, with the columns of 05 |
| UI-231 | A press on a header sorts, a second one turns the order round, and `aria-sort` says so. It works by keyboard |
| UI-232 | IP addresses sort as numbers, rates from the highest. Offline devices are last in every order, in both directions |
| UI-233 | Rows do not change places on an automatic refresh |
| UI-234 | A row opens its panel. Closing it returns the focus to the row |
| UI-235 | The header row stays visible while scrolling and does not cover the focused row |
| UI-236 | The table never scrolls sideways, above 720px, with and without a panel |
| UI-237 | On phones, the pill "Sort" offers the same orders, and sorting by upload shows uploads |
| UI-238 | Choices in one filter add up, the four filters together narrow down, and sorting works on what is left |
| UI-239 | Each choice shows the number of devices that it gives together with the other filters |
| UI-240 | A filter in use names its choice or the number of choices, not only by colour. The line under the title says "3 of 21 devices" and is announced |
| UI-241 | "Clear filters" shows all devices again and puts the focus on the title. Without a match the page says so and keeps the filters |
| UI-242 | Filters stay through a refresh and on other pages, and are gone after Disconnect and after a restart |
| UI-243 | The pills work by keyboard alone: open, move, choose several, close, and the focus returns to the pill. On phones the menu is a sheet, and Back closes it |
| UI-244 | Offline devices stand behind a count after the online ones, and are shown at once if there are no others or the user filters for them. Their link is never the name of a network |
| UI-303 | The Deco panel shows every field of the table in 05 in order |
| UI-304 | Null CPU, RAM or rates never hide the other values |
| UI-305 | "Connected through" opens the panel of that Deco |
| UI-307 | The switch for the lights sends one change for one press, with the answer on the page. It moves only when the Deco reports the new value, and says "Sending…", "Checking…" and then that the Deco confirmed it. It takes no press while it sends, waits or is unclear. There is no switch before the setting was read. The other switches do the same (UI-404) |
| UI-308 | An online satellite without a speed of its own shows the sum of its online devices, on its connector and in its panel, and the panel says so |

### Settings and Messages

| ID | Criterion |
|---|---|
| UI-401 | The seven sections and their rows appear in the order and with the text of 05. Every field of `UiSnapshot` has a place in 05, except `firmware_list`, `firmware_reported`, `client_filter`, `cpu` and `mem` |
| UI-402 | Missing bands show one "Not reported" row |
| UI-403 | The word "password" does not appear in Settings |
| UI-404 | Fast roaming and Beamforming ask before they send, and Cancel sends nothing. While one change has no clear result, no switch takes a press |
| UI-405 | A list row opens its page only when there are entries, or when the first one can be added there. "None" and "Not reported" are different |
| UI-406 | The seven list pages have captions, column headers and the columns of 05; a wide table scrolls inside its own region, also by keyboard |
| UI-407 | Back returns to the row that opened a page, at the same scroll position |
| UI-408 | The list of sections names every section in order. A press brings its heading to the top and the focus to it; the mark follows while scrolling and ends at the last section |
| UI-409 | Appearance and About Deco are in "This app" |
| UI-410 | Every form keeps what was typed during a refresh and after a refusal, and sends nothing before "Save" |
| UI-411 | A change of a device, a Deco or a list sends one typed action with the fingerprint of what the page showed. With an unclear change no control takes a press, and the change can be cleared at its place and at the top of Settings |
| UI-412 | A change that drops Wi-Fi, cuts one device off or needs a word sends nothing on the first press. The question or form says what will happen, and its focus is not on the button that sends |
| UI-501 | All 15 rows of Internet are present for a router |
| UI-502 | WAN, gateway and IPv6 addresses are shown in full |
| UI-503 | Speed test values use `rateLabel` ("942 Mbps"); zero is "--" |
| UI-504 | No speed test shows "No result", no answer shows "Not reported", and neither shows a start button |
| UI-601 | Router address uses `snap.lan_config`, else `snap.lan` |
| UI-602 | Firmware names each Deco that can be updated |
| UI-603 | The sum of entries on a list page equals the count in its row |
| UI-701 | All rows and three lists of Security are present in the order of 05 |
| UI-702 | The limits of a profile leave out the parts that do not apply |
| UI-703 | Each list tells "Not reported" from "None" |
| UI-801 | Known raw titles are translated; unread messages begin with "New" and are counted in the menu |
| UI-802 | The three empty cases in 05 are distinct; the read-only note is always there |
| UI-951 | About Deco shows the version and the rows about reading; the settings it names are the ones this Deco has; the refresh text follows the auto-refresh setting |

### Connection

| ID | Criterion |
|---|---|
| UI-901 | Without a saved login the app starts on the sign-in page; with one it starts on Network |
| UI-902 | Opening the address list starts one `discover`; results show IP and model; typing stays possible |
| UI-903 | Nothing found, and a discovery error, each show their text and "Search again" |
| UI-904 | Submitting empty fields shows field errors and calls no command |
| UI-905 | Blank password is accepted only when address and email equal the saved login |
| UI-906 | The password field is emptied after Connect; the password is not in the DOM, storage, console or log |
| UI-907 | "Forget saved login" asks first; cancel changes nothing |
| UI-908 | Disconnect clears the data and keeps the saved login |
| UI-909 | Log: newest first, right counts, failed lines marked with a word. All calls are in a box that scrolls by mouse, touch and keyboard, never sideways, and that fits in the window at every size from 320x568 up; "Copy log" copies all. In every state it is reached either in Settings or as a page |
| UI-910 | The locked state never retries by itself and does not accept a blank password |
| UI-911 | Paused shows Resume; waiting shows a countdown that is not announced each second, and no button to try earlier |
| UI-912 | An identity change shows both fingerprints, focuses "Stay disconnected", and needs a second answer to trust. Trusting calls `trust_host_key` and nothing else |
| UI-913 | "Try again" makes one attempt for each press, in the strip, the panel and on the page |
| UI-914 | "See the last reading" is there only with data, calls no command and leaves the app locked |
| UI-915 | The Connection panel offers the button of the table in 05 for each state |
| UI-916 | "Change" on the locked page keeps the address and email and never unlocks by itself |

### Phones and tablets

| ID | Criterion |
|---|---|
| UI-020 | Up to 720px width, or under 480px height, the menu stands at the bottom and the flow is a tree. Only one main navigation is in the document |
| UI-023 | Android's Back follows the order in 03 and leaves the app only from Network |
| UI-024 | With `pointer: coarse`, every control takes presses on at least 48x48px, measured by pressing around it, not by its box. No two of these areas overlap. This holds on phones and on wide windows, such as 768, 1024 and 1280px. Input text is 16px |
| UI-025 | Page bar, menu, panel and Find keep clear of the safe areas, upright and on the side |
| UI-026 | With the keyboard open, the focused field and its error are visible and "Connect" can be reached |
| UI-027 | Turning the device keeps the page, the chosen item and typed text |
| UI-028 | No function needs hover, a long press or a swipe |
| UI-029 | Leaving the app ends the router session. Returning shows the last data at once, then "Connecting", then new data |
| UI-030 | An unreachable Deco shows "Can't reach your Deco", never a password error, and no password is sent |
| UI-031 | Planned: the system's local network question does not cancel a sign-in |
| UI-032 | At 320, 360 and 390px every page starts at 16px on the left, and values, the word of a switch and the icons of Refresh, close and copy end at 16px on the right. Names of the devices of one Deco stand in one line |
| UI-033 | At 320, 360 and 390px the four filters stand in one line, also with four choices in use, and the list does not move when a filter is set or cleared |

## Tests to add

| Test | Kind |
|---|---|
| `connectionView`, which page a state shows, headline, `meshTree` (loop, unknown parent, no main, 10 Decos), Columns or Tree, tracks of the connectors, groups, order and limit of the devices, sorting, filters and their counts in the table, `linkLevel`, `DecoIcon`, main Deco reading (none, null, negative), Find, message titles, speed format | unit |
| Each connection state from a fixture | e2e |
| No write controls except the listed changes (UI-012) on every page | e2e |
| Every string field emptied: no blank value, no "undefined" or "null" | e2e |
| 61 devices on 5 Decos, 200 devices on 10 Decos in 4 levels, 64-character and Arabic names | e2e |
| Sizes 860x600, 960x640, 1120x720, 1280x800, 1440x900 without horizontal scroll | e2e |
| Sizes 320x568, 360x640, 390x844, 412x915, 844x390, 768x1024, 1024x768 with touch (`hasTouch`, `isMobile`): no horizontal scroll, target sizes, the right navigation | e2e |
| Panel, Back, scroll position, focus, and turning the device, in Chromium and WebKit | e2e |
| Back order as a pure function | unit |
| Token contrast from the CSS file | unit |

Manual, on each OS: clipboard, font fallback for Arabic names, scrollbar look in dark mode, display scaling at 150% and 200%, one screen reader pass (NVDA, Orca, VoiceOver, TalkBack). Chromium tests do not cover WebKitGTK or WKWebView.

Manual, on a real phone of each kind: safe areas, keyboard on the sign-in page, system text size at 200%, Back, the local network question (allow and refuse), leaving and returning, changing to another Wi-Fi. The iOS simulator does not ask for local network access.

## Screenshots to capture

960x640 unless noted.

| Name | Theme | Content |
|---|---|---|
| `network-dark`, `network-light` | both | Connected, 4 Decos |
| `network-1440-dark`, `network-1440-light` | both | 1440x900, idle devices open |
| `network-860-light` | light | 860x600 |
| `network-many-1120-light` | light | 5 Decos, 61 devices, 1120x720 |
| `network-many-dark` | dark | The same at 960x640: tree |
| `network-long-1440-light` | light | 120 devices, 26 busy on one Deco, 1440x900 |
| `devices-1440-dark`, `devices-light` | one each | 1440x900 by name; by download |
| `devices-panel-1180-light` | light | With a panel, 1180x720 |
| `devices-filter-dark`, `devices-filter-none-light` | one each | 1280x800: two filters in use, the menu Type open; no match |
| `network-deco-offline-dark`, `network-down-light` | one each | A Deco offline; the internet down |
| `network-highlight-light` | light | 5 GHz highlighted |
| `network-access-point-light` | light | With Router |
| `network-no-deco-light` | light | Devices under "Deco not reported", long and Arabic names |
| `network-device-1440-light`, `network-deco-dark` | one each | Panel beside the flow; panel over it |
| `network-paused-dark`, `network-stale-light`, `network-failed-light`, `network-partial-light` | one each | The strips |
| `find-dark`, `find-nothing-light` | one each | Hits; nothing found |
| `settings-dark`, `settings-light` | both | 960x640, whole page |
| `settings-access-point-dark` | dark | Whole page |
| `settings-question-light`, `settings-unclear-dark` | one each | Question of fast roaming; a change with an unclear result |
| `settings-list-dark` | dark | Port forwarding |
| `settings-reservations-light`, `settings-routes-dark`, `settings-apps-light` | one each | A form for an entry; for a new route, 1180x720; the kinds of apps |
| `settings-unclear-device-light` | light | An unclear change of a device, at the top |
| `settings-changes-dark` | dark | Every control of Settings, with the form for the QoS bandwidth, 960x2900 |
| `settings-guest-question-light`, `devices-block-dark`, `phone-eco-word-light` | one each | A question before Wi-Fi drops; before a device is blocked, 1180x1000; a word, at 390x844 |
| `devices-change-light`, `network-deco-change-dark`, `phone-device-change-dark` | one each | 1180x900: the form for a name; the place of a Deco. The form at 390x844 |
| `messages-dark`, `about-dark` | one each | |
| `settings-log-light`, `sign-in-log-dark` | one each | The section after a partial read; the page after a failed sign-in |
| `connection-panel-light` | light | Connected |
| `sign-in-dark`, `sign-in-light`, `sign-in-list-dark` | | Form; address list open |
| `sign-in-failed-light`, `sign-in-locked-dark`, `sign-in-paused-dark`, `sign-in-waiting-dark`, `sign-in-unreachable-light`, `sign-in-unsupported-dark`, `sign-in-identity-dark`, `sign-in-trust-light` | | One page each |
| `loading-dark` | dark | Placeholders |
| `not-reported-dark` | dark | Settings with all fields empty |
| `phone-network-dark`, `phone-network-light` | both | 390x844 |
| `phone-network-320-light` | light | 320x568, access point |
| `phone-devices-light`, `phone-devices-320-dark` | one each | 390x844; 320x568 by upload |
| `phone-devices-sheet-light` | light | 390x844, the sheet of a filter |
| `phone-device-dark`, `phone-find-light`, `phone-settings-light`, `phone-log-dark` | one each | 390x844 |
| `phone-sign-in-light`, `phone-forget-dark` | one each | 390x844 |
| `phone-landscape-dark` | dark | 844x390, Network |
| `tablet-network-light` | light | 768x1024, touch sizes |
