# 03. Layout and navigation

To see in [mockup.html](mockup.html). The [README](README.md#the-mock-app-and-this-text) lists where this text wins over it.

## Window shell

Above 720px width and from 480px height. Anything smaller uses the [Phone layout](#phone-layout).

```
1440 x 900
+--------------------------------------------------------------------------------+
| Deco [Network] Devices Settings Messages 1  [Find anything] (o) Connected || @ | 54  page bar
|--------------------------------------------------------------------------------|
| (i) strip, only when there is something to say                       [Button]  | auto
|----------------------------------------------------------+---------------------|
|                                                          | Living room TV  [x] |
|  page content                                            | details, only when  |
|                                                          | something is chosen |
+----------------------------------------------------------+---------------------+
                                                                    320
```

| Region | Element | Size | Rule |
|---|---|---|---|
| Root | `div`, `height: 100dvh`, no page scroll | | `min-width: 0` on every column |
| Page bar | `<header>` | 54px, 1px bottom hairline, side padding 28 | In this order: app name, menu, Find, connection button, Pause, Refresh |
| Menu | `<nav aria-label="Main">` | C-01 | Four items, and no more: see [Navigation](#navigation) |
| Strip | `div` | full window width, padding 10 28 | C-14. Under the page bar, on every page |
| Content | `<main id="content" tabindex="-1">` | fills the rest, `overflow: auto`, padding 24 28 32 | Starts at the top after a page change |
| Panel | `<aside>` | 320px wide, 1px left hairline, scrolls by itself | C-24. Only while something is chosen |

**Desktop systems.** Use the system title bar (window title "Deco"). Draw no window buttons and no drag region. Do not style scrollbars; reserve space with `scrollbar-gutter: stable` on the content and the panel, because Windows and Linux scrollbars take width. If WebKitGTK ignores the property, nothing breaks.

## Breakpoints

Viewport in CSS pixels. The desktop window opens at 960x640 and is at least 860x600.

| Width | What changes |
|---|---|
| up to 720, or height under 480 | Phone layout |
| 721 to 859 | The connection button leaves out the time |
| 721 to 899 | In the tree only name and download |
| 721 to 1000 | Find is an icon |
| 1001 and up | Find is a field of up to 240px |
| 1180 and up | The panel stands beside the content. Below, it lies over the right side of it, with a shadow and without a backdrop. Devices shows the MAC address, with a panel open only from 1440px |

Settings is a list of its sections, 168px, a gap of 44px, and one column of at most 640px. The list pages use at most 1080px, Messages 760px, About and the page Log 640px. All are left aligned. The flow and the table of devices use the whole width.

### Columns or tree

The network page shows the flow in one of two forms. The app chooses; there is no switch for it.

```
lead   = space for Internet, and for Router in access point mode
pitch  = (content width - lead) / number of Decos
```

| Rule | Value |
|---|---|
| `lead` | 136px, or 272px with a router. 100px and 172px if the content is under 1000px wide or the pitch would be under 210px |
| Columns | pitch at least 175px |
| Tree | otherwise, and always in the phone layout |

A panel beside the content takes its 320px first. If the columns then no longer fit, the panel lies over the content instead: choosing a device never changes the form of the flow.

| Window | Decos | Form |
|---|---|---|
| 860x600 | 4 | Columns |
| 860x600, access point | 4 | Tree |
| 960x640 | 4, or 4 as access points | Columns |
| 960x640 | 5 | Tree |
| 1120x720 | 5, or 4 as access points | Columns |
| 1440x900 | 7 | Columns |
| 768x1024 | 4 | Tree |

## Navigation

| Item | Accessible name | Badge | Shortcut (Cmd on macOS) |
|---|---|---|---|
| Network | Network | | Ctrl+1 |
| Devices | Devices | | Ctrl+2 |
| Settings | Settings | | Ctrl+3 |
| Messages | "Messages, 2 unread" | unread count; hidden at 0; "99+" above 99 | Ctrl+4 |

**When more is added.** A new setting goes into a section of Settings, or into a new section: that list grows downwards (C-27). The menu holds four pages, because at 860px and on a phone of 320px there is no room for a fifth. If a fifth page is ever needed, the menu becomes a bar of icons, 56px wide, at the left. Do not shorten or shrink the words instead.

The rest is reached from where it belongs:

| What | Opened from |
|---|---|
| A device | the flow, Devices, Find |
| A Deco | the flow, Find |
| Connection | the connection button in the page bar |
| Log | its section in Settings, the Connection panel, the strip after a partial read, every page without a menu |
| About Deco | Settings, every page without a menu |
| A long list, such as port forwarding | its row in Settings |

- **Start:** the sign-in page without a saved login, otherwise Network.
- After a successful Connect, go to Network once. Never navigate on later refreshes or after a failure.
- About Deco, the list pages and the page Log begin with a Back button that returns to the page, scroll position and row they were opened from. The menu keeps marking the page they belong to.
- There are no URLs. A page change moves the focus to its `<h1>` (`tabindex="-1"`), except from the menu or a shortcut, where the focus stays.
- The filters and the order of Devices stay when another page is opened ([05](05-screens.md#devices)).
- Choosing another item replaces what the panel shows. A page change closes it.

## Page bar status

One button: dot, state word, time. It opens the Connection panel. Its accessible name is "Connection: " and the state word. Without data it is plain text, because the page itself is about the connection.

| State | Dot | Word | Time |
|---|---|---|---|
| Signed out | idle | "Signed out" | none |
| Connecting | idle | "Connecting" | if there is data |
| Connected | ok | "Connected" | "Updated 18:30:00" |
| Refreshing | ok | "Refreshing" | keeps the last time |
| Stale | warn | "Out of date" | "Updated 18:30:00" |
| Failed | destructive | "Connection failed" | if there is data |
| Locked | destructive | "Sign-in stopped" | if there is data |
| Paused | warn | "Paused" | if there is data |
| Waiting for the TP-Link Deco app | warn | "Waiting" | if there is data |
| Not reachable | warn | "Not reachable" | if there is data |
| Identity changed | destructive | "Not trusted" | if there is data |
| Unsupported | destructive | "Not supported" | none |

Time is `formatClockTime(snap.pulled_at_unix)`. It is the oldest of the fast reads without the client list, which may be up to two minutes older. If it is null, leave it out. When the date is not today, show `formatTimestamp` instead, so yesterday's data is not mistaken for today's.

Pause and Refresh stand beside it only while Connected or Refreshing. In every other state the strip has the one step that helps.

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

### Which page a state shows

"Live" means Connected, Refreshing, or Connecting over data that is not old.

| State | With data | Without data |
|---|---|---|
| Connected, Refreshing | the pages | the placeholders of C-15 |
| Connecting | the pages, without a strip | the placeholders; after Connect on the sign-in page, that page with "Connecting…" |
| Stale, paused, waiting, not reachable, failed, server not reachable | the pages, not live, with the strip | a page without a menu |
| Locked, identity changed | a page without a menu first. Its button "See the last reading" shows the pages, not live, with the strip | the same page without that button |
| Signed out, unsupported | | a page without a menu |

"See the last reading" lasts until the state changes. The strip then leads back to the page without a menu.

The pages without a menu are in [05, Connection](05-screens.md#connection). They keep the page bar with the app name and the status.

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
| `resume_session` | Resume, "Try again" while not reachable, and a phone app that returns | Refused while waiting: it does not shorten that time (SES-025) |
| `pull` with `byUser` | Refresh, and "Try again" after a failed connection with data | Connects once if the session has ended |
| `trust_host_key` | "Trust this Deco" | Must send the fingerprint that was shown, so another key cannot be accepted by accident. It does not sign in |

Each press causes at most one sign-in (`CLAUDE.md`, rule 2). A command that is refused answers with a sentence, which the strip "The app could not do that" shows (C-14).

## Phone layout

Applies up to 720px width, or under 480px height (a phone on its side). A desktop window reaches it only through display scaling, and then it must work with a keyboard too.

```
390 x 844                            a device, a Deco or Connection
+----------------------------+       +----------------------------+
| (safe area)                |       | (safe area)                |
| Deco      Q  (o) Conn..  @ | 54    | Deco      Q  (o) Conn..  @ |
|----------------------------|       | Living room TV         [x] |
| [ strip ]                  |       | TV, online                 |
| (o) Everything is online   |       |----------------------------|
|  tree, scrolls             |       | panel over the whole page, |
|                            |       | scrolls                    |
|----------------------------|       |----------------------------|
| Netw. Devices Settings Me. | 58    | Netw. Devices Settings Me. |
| (safe area)                |       | (safe area)                |
+----------------------------+       +----------------------------+
```

| Region | Rule |
|---|---|
| Page bar | 54px plus the top safe area: app name, Find as an icon, the connection button without the time, Refresh. Under 360px the app name is left out, so that "Server not reachable" fits. With larger text the status takes a second line. No Pause: it is in the Connection panel |
| Strip | A rounded box inside the page, its button at full width below the text |
| Content | One column, 16px side padding on every page, in the panel and on the pages without a menu. The only part that scrolls |
| Right edge | Refresh, close and copy stand with the icon itself on the 16px edge, not with the 48px that take the press. Without Refresh, the state word ends there |
| Menu | The same `<nav>`, at the bottom: 58px plus the bottom safe area, four items of the same width, each an icon above its word. Hidden while the on-screen keyboard is open |
| Panel | Covers the page between the page bar and the menu |
| Find | The same dialog, 16px from the sides |
| Menus | A sheet from the lower edge, over a backdrop (C-28) |

**Moving around**

- Closing a panel or going Back restores the scroll position and puts the focus on the row that was opened.
- Tapping the current menu item closes the panel, then scrolls to the top.
- Android's Back closes, in this order: an open menu or list, Find, an open question, the panel, a page with a Back button, then goes to Network. On Network, do not register a Back handler, so that the system leaves the app with its own animation. Use `onBackButtonPress` from `@tauri-apps/api/app` only while there is something to go back to.
- iOS: the buttons are enough. An edge swipe is not part of this build.
- Turning the device or resizing keeps the page, the chosen item and typed text, across the 720px line too.

## Touch

Applies with `@media (pointer: coarse)`, at any width.

| Item | Size |
|---|---|
| Everything that can be tapped | at least 48 x 48px, including the space around a smaller icon |
| Buttons, inputs, entries of a menu that opens, the list of sections beside Settings | 48px high |
| The menu and Find in the page bar above 720px | look 36px high and take presses on 48px. The items of the menu stand 2px apart, so theirs grows only up and down |
| Pills, Highlight, Appearance, and the list of sections on phones | look 36px high and take presses on 48px. So leave 12px between two rows of them, and do not clip them with `overflow` |
| Rows, also those that open the other devices, and the header of a table that sorts | at least 48px; a Deco in the tree 58px. A header is also at least 48px wide |
| Text in inputs | 16px, because iOS zooms the page for anything smaller |

- Nothing may depend on hover. A tooltip only repeats what the page or the accessible name already says.
- Text that a row cuts with an ellipsis is complete in the panel.
- Fill a pressed item with `--accent`. Turn off the browser's own tap highlight.
- Do not add pull-to-refresh, long-press menus or swipe actions. Set `overscroll-behavior: contain` on scroll areas.
- Values such as addresses can be selected; navigation and buttons cannot.

## Safe areas and system bars

- `viewport-fit=cover` in the viewport tag, and padding from `env(safe-area-inset-*)` on the page bar, the menu, the panel, Find and the sides when the phone is on its side. Android draws behind its system bars too.
- Do not block zoom in the viewport tag.
- Some Android WebView versions report zero for these values. Test it; if so, pass the sizes in from the native side.
- Status bar icons must stay readable when the app's appearance differs from the system's.

## When the app leaves the screen

Phones only. The app ends the router session when it is no longer visible and reconnects once on return ([`docs/platforms.md`](../../platforms.md#background-and-return)). On return, show the last data at once with its time and the state "Connecting". Do not show placeholders or an error first. This is not the "Paused" state: Paused is chosen by the user and lasts until Resume.
