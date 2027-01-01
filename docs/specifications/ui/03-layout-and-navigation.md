# 03. Layout and navigation

## Window shell

From 600px width. For phones see [Phone layout](#phone-layout).

```
960 x 640
+----------+-----------------------------------------------------+
| [#] Deco | Overview          (o) Connected  Updated 18:30:00 @ |  56  page bar <header>
|----------+-----------------------------------------------------|
| Overview | [ banner, only when there is something to say ]     |  auto
| Clients  |-----------------------------------------------------|
| Deco un. |                                                     |
| Network  |  page content, the only part that scrolls           |
|  Wi-Fi   |                                                     |
|  ...     |                                                     |
|----------|                                                     |
| host     |                                                     |
| account  |                                                     |
| [S|L|D]  |                                                     |
+----------+-----------------------------------------------------+
   208                          752
```

| Region | Element | Size | Rule |
|---|---|---|---|
| Root | `div`, CSS grid, `height: 100dvh`, no page scroll | columns `208px 1fr`; `240px 1fr` from 1200px | Set `min-width: 0` on both columns |
| Sidebar | `<nav aria-label="Main">` plus footer | full height, 1px right hairline | Nav part scrolls if it must; footer never does |
| App row | mark 20px, "Deco" | 56px high, 20px left inset | Not a link |
| Nav item | `<button>` | 36px high, 8px side margin, 12px inner padding | See C-01 |
| Group label | `<h2>` caption | 12px top, 4px bottom padding | "Network", "App" |
| Footer | host, account, appearance | 1px top hairline, 8px padding | About 94px high |
| Page bar | `<header>` (banner landmark) | 56px, 1px bottom hairline, side padding as page | `<h1>` left, status right |
| Banner slot | `div` | full width, inside page padding, 12px above | See C-14 |
| Content | `<main id="content" tabindex="-1">` | fills the rest, `overflow: auto` | Scroll position resets on screen change |

Do not use Solid UI's `sidebar.tsx`. It is 733 lines, sets a cookie, binds Ctrl/Cmd+B and turns into a sheet under 768px. A plain `<nav>` does the job.

**Desktop systems.** Use the system title bar (window title "Deco"). Draw no window buttons and no drag region. Do not style scrollbars; reserve space with `scrollbar-gutter: stable` on the content and list panes, because Windows and Linux scrollbars take width. If WebKitGTK ignores the property, nothing breaks.

## Breakpoints

Viewport width in CSS pixels. The desktop window is at least 860x600. Under 600px width or 480px height, [Phone layout](#phone-layout) applies instead of this table.

| Name | Width | Sidebar | Split list | Detail pane | Overview |
|---|---|---|---|---|---|
| rail | 600 to 719 (small tablets, split screen, display scaling) | 56px icons, labels become tooltips and accessible names | list above detail, one column | full width | one column |
| small | 720 to 899 | 208 | 312 | 340 at 860 | one column, 604 at 860 |
| default | 900 to 1199 | 208 | 340 | 412 at 960 | one column, 704 at 960 |
| wide | 1200 and up | 240 | 416 | 624 at 1280, 704 maximum | two columns, gap 48: left `1fr`, right `clamp(340px, 38%, 440px)` |

| At this window | Main column | Content width | Overview columns |
|---|---|---|---|
| 860 | 652 | 604 | 604 |
| 960 | 752 | 704 | 704 |
| 1280 | 1040 | 976 | 557 + 371 |
| 1440 | 1200 | 1136 | 656 + 432 |
| 1920 | 1680 | 1200 (maximum) | 712 + 440 |

These widths were checked with a throwaway HTML mock at 860x600, 960x640, 1280x800 and 1440x900 in Chromium. All ten nav items fit without scrolling at 600px height.

Single-column screens (Wi-Fi, Internet, Security, Messages, Connection, About) use a 704px maximum, left aligned. Tables on Local network may use 960px. Extra space stays empty on the right; do not centre.

Height: below 640px only the content scrolls. At 860x600 Overview shows verdict, figures, map and the Internet row without scrolling.

## Navigation

| Group | Item | Accessible name | Badge | Shortcut (Cmd on macOS) |
|---|---|---|---|---|
| (none) | Overview | Overview | | Ctrl+1 |
| | Clients | Clients | | Ctrl+2 |
| | Deco units | Deco units | | Ctrl+3 |
| Network | Wi-Fi | Wi-Fi | | Ctrl+4 |
| | Internet | Internet | | Ctrl+5 |
| | Local network | Local network | | Ctrl+6 |
| | Security | Security | | Ctrl+7 |
| App | Messages | "Messages, 2 unread" | unread count from `snap.messages[].read`; hidden at 0; "99+" above 99 | Ctrl+8 |
| | Connection | "Connection" or "Connection, needs attention" | 8px dot, `--warn` or `--destructive`, when the state is not connected, connecting or signed out | Ctrl+9 |
| | About | About | | Ctrl+0 |

- **Start screen:** Connection when there is no saved login. With a saved login, start on Overview, which shows "Connecting".
- After a successful manual Connect from the Connection screen, go to Overview once. Never navigate on later refreshes or on failure.
- All items stay usable when signed out. Data screens then show the "Not connected" empty state (C-13).
- Links inside screens (for example "All clients") call the same navigation function. There are no URLs.
- Screen changes move focus to the `<h1>` (`tabindex="-1"`) only when they come from a link inside content. From the sidebar or a shortcut, focus stays where it is.

## Page bar status

Right side, in this order: dot, state word, time, Pause button (while Connected, not on phones), Refresh button.

| State | Dot | Word | Time text |
|---|---|---|---|
| Signed out | idle | "Signed out" | none |
| Connecting | idle | "Connecting" | none |
| Connected | ok | "Connected" | "Updated 18:30:00" |
| Refreshing | ok | "Refreshing" | keeps the last time |
| Stale | warn | "Out of date" | "Updated 18:30:00" |
| Failed | destructive | "Connection failed" | "Updated 18:30:00" if there is data |
| Locked | destructive | "Sign-in stopped" | if there is data |
| Paused | warn | "Paused" | if there is data |
| Waiting for the TP-Link Deco app | warn | "Waiting" | if there is data |
| Not reachable | warn | "Not reachable" | if there is data |
| Identity changed | destructive | "Not trusted" | if there is data |
| Unsupported | destructive | "Not supported" | none |

Time is `formatClockTime(snap.pulled_at_unix)`. It is the oldest of the fast reads without the client list, which may be up to two minutes older. If it is null, leave it out. When the date is not today, show `formatTimestamp` instead, so yesterday's data is not mistaken for today's.

In a browser there is one more state, "Server not reachable" ([07](07-web.md#server-not-reachable)).

## State function

One pure function `connectionView(snap, local, now)` decides the state. Everything else reads its result. First match wins.

| Order | State | Condition |
|---|---|---|
| 1 | Locked, paused, waiting, not reachable, identity changed, unsupported | `snap.connection.state` says so |
| 2 | Connecting | `snap.status` is `connecting`, or a phone app came back to the screen and waits for its connection |
| 3 | Failed | `snap.status` is `failed` |
| 4 | Signed out | `snap.status` is `disconnected` or unknown |
| 5 | Refreshing | `connected` and a `pull` is in flight (local flag, cleared by the next snapshot or after 30 s) |
| 6 | Stale | `connected` and now minus `snap.pulled_at_unix` is over 60 s with auto-refresh on, or over 300 s with it off |
| 7 | Connected | otherwise |

- Evaluate "stale" every 5 s with one timer. Auto-refresh stops while the window is hidden, so when it becomes visible again, refresh first and wait 5 s before showing "Out of date".
- `snap.sync_summary` not empty is a separate notice (C-14) and can appear together with Connected.
- Data is kept on Failed: only Disconnect clears it. "There is data" means `snap.pulled_at_unix` is not null.
- `snap.error` is shown as it is. Do not parse it to guess a state.

## Connection contract

The types are `UiConnection` and `UiConnectionState` in `src/bindings/`.

| Path | Type | Meaning |
|---|---|---|
| `snap.connection.state` | `"locked" \| "paused" \| "waiting" \| "unreachable" \| "host_key_changed" \| "unsupported" \| ""` | Empty when none applies |
| `snap.connection.retry_at_unix` | number or null | Next automatic try, for "waiting" |
| `snap.connection.old_fingerprint` | string | SHA-256 fingerprint trusted before |
| `snap.connection.new_fingerprint` | string | SHA-256 fingerprint offered now |
| `snap.connection.login_not_saved` | boolean | Connected, but the login store refused the login |

| Command | Used by | Note |
|---|---|---|
| `pause_session` | Pause, and a phone app that leaves the screen (`background`) | Ends the SSH session, keeps the last data and the login |
| `resume_session` | Resume, "Try again" in the banner, and a phone app that returns | Refused while waiting: it does not shorten that time (SES-025) |
| `trust_host_key` | "Trust this Deco" | Must send the fingerprint that was shown, so another key cannot be accepted by accident |

These are local session decisions, not router writes. The user approved them (README, decision 4) and `CLAUDE.md` lists them. A command that is refused answers with a sentence, which the danger banner "The app could not do that" shows (C-14).

## Phone layout

Applies under 600px width, or under 480px height (a phone on its side). Tablets use the layouts from 600px up, with touch sizes. A desktop window reaches this layout only through display scaling, and then it must work with a keyboard too.

```
390 x 844, a tab                     390 x 844, a pushed screen
+----------------------------+       +----------------------------+
| (safe area)                |       | (safe area)                |
| Overview                @  | 56    | <  Living Room iPhone   @  | 56
| (o) Connected · 18:30:00   |       | (o) Connected · 18:30:00   |
|----------------------------|       |----------------------------|
| [ banner ]                 |       |                            |
| page content, scrolls      |       | page content, scrolls      |
|                            |       |                            |
|----------------------------|       |----------------------------|
| Overview  Clients   More   | 56    | Overview  Clients   More   | 56
| (safe area)                |       | (safe area)                |
+----------------------------+       +----------------------------+
```

| Region | Rule |
|---|---|
| Page bar | 56px plus the top safe area. `<h1>` (title style, one line, ellipsis) with a second line: dot, state word, time. Refresh at the right, Back at the left on pushed screens |
| Content | One column, 16px side padding. The only part that scrolls |
| Bottom bar | `<nav aria-label="Main">`, 56px plus the bottom safe area, 1px top hairline. Three equal tabs: icon 22 above a caption. Hidden while the on-screen keyboard is open |
| Tabs | Overview, Clients, More. Current tab: `aria-current="page"`, text 600, icon `--foreground`, 3px `--nav-marker` bar at its top edge. More is current for every screen it leads to |
| Badge on More | 8px dot when Messages has unread items or Connection needs attention. The accessible name says which: "More, 2 unread messages" |

**More** lists the other eight screens in 52px rows with their icons, badges and the groups of the sidebar ("Deco units" first, without a group), then the footer of the sidebar: address, account, appearance.

**Moving around**

- Choosing a row in Clients, Deco units or More pushes a screen with a Back button named "Back to Clients" and so on. Nothing is selected at first; the list does not open its first item by itself.
- Deco units is a list that starts with "All Decos". A map node on Overview pushes that unit's detail; Back returns to Overview.
- Back restores the scroll position and puts focus on the row that was opened. A pushed screen puts focus on its `<h1>`.
- Tapping the current tab returns to its first screen, then scrolls to the top.
- Android's Back closes, in this order: an open dialog or list, the pushed screen, then goes to Overview. On Overview, do not register a Back handler, so that the system leaves the app with its own animation. Use `onBackButtonPress` from `@tauri-apps/api/app` only while there is something to go back to.
- iOS: the Back button is enough. An edge swipe is not part of this build.
- Turning the device or resizing keeps the screen, the selected item, filters and typed text, across the 600px line too.

**Screens**

| Screen | On a phone |
|---|---|
| Overview | One column. The map uses its tree list when the columns do not fit (C-08). 5 online clients |
| Clients | Search on its own line, then the two selects side by side, then count and sort. The toolbar scrolls away with the list |
| Client and unit detail | Metrics in two columns, so four values make two rows |
| Local network | Tables scroll sideways inside their own region; the first column stays in place |
| Connection | Form at full width. When the keyboard opens, the focused field and its error stay visible, and "Connect" can be reached by scrolling |
| Page bar Pause | Not in the bar. It stays on Connection. Leaving the app already frees the session |
| All others | The same rows, 52px high, at full width |

## Touch

Applies with `@media (pointer: coarse)`, at any width.

| Item | Size |
|---|---|
| Everything that can be tapped | at least 48 x 48px, including the space around a smaller icon |
| Buttons, inputs, selects, sidebar items | 48px high |
| List rows | at least 52px; client rows keep 68px |
| Text in inputs and selects | 16px, because iOS zooms the page for anything smaller |

- Nothing may depend on hover. A tooltip only repeats what the screen or the accessible name already says.
- Text that a list cuts with an ellipsis is complete in the detail.
- Fill a pressed item with `--accent`. Turn off the browser's own tap highlight.
- Do not add pull-to-refresh, long-press menus or swipe actions. Set `overscroll-behavior: contain` on scroll areas.
- Values such as addresses can be selected; navigation and buttons cannot.

## Safe areas and system bars

- `viewport-fit=cover` in the viewport tag, and padding from `env(safe-area-inset-*)` on the page bar, the bottom bar, dialogs and the sides when the phone is on its side. Android draws behind its system bars too.
- Do not block zoom in the viewport tag.
- Some Android WebView versions report zero for these values. Test it; if so, pass the sizes in from the native side.
- Status bar icons must stay readable when the app's appearance differs from the system's.

## When the app leaves the screen

Phones only. The app ends the router session when it is no longer visible and reconnects once on return ([`docs/platforms.md`](../../platforms.md#background-and-return)). On return, show the last data at once with its time and the state "Connecting". Do not show skeletons or an error first. This is not the "Paused" state: Paused is chosen by the user and lasts until Resume.
