# 04. Components

Tokens are defined in [02](02-foundations.md). "Plain" means native HTML with Tailwind classes. Solid UI's base library is beta, so it is used only where it saves real work: `button`, `input`, `badge`, `tooltip`, `dialog`, `skeleton`. Do not add `switch`, `select`, `sidebar`, `sheet`, `tabs` or `card`.

| ID | Component | Built from |
|---|---|---|
| C-01 | NavItem | plain `<button>` |
| C-02 | AppearanceControl | plain radio group |
| C-03 | StatusDot | plain `<span>` |
| C-04 | SectionHeading | plain `<h2>` |
| C-05 | ValueRow | plain `<dl>` |
| C-06 | Badge | Solid UI `badge` |
| C-07 | Metric | plain |
| C-08 | MeshMap | plain list plus inline SVG lines |
| C-09 | ClientRow and UnitRow | plain `role="option"` |
| C-10 | LinkIndicator | plain |
| C-12 | CopyButton | Solid UI `button`, `tooltip` |
| C-13 | EmptyState | plain |
| C-14 | Banner | plain |
| C-15 | LoadingRows | Solid UI `skeleton` |
| C-16 | SearchField, SelectField, SortControl | Solid UI `input`, native `<select>` |
| C-17 | DataTable | plain `<table>` |
| C-18 | Disclosure | plain `<button>` plus region |
| C-19 | AddressCombobox | plain, ARIA combobox pattern |
| C-20 | Buttons | Solid UI `button` |
| C-21 | ConfirmDialog | Solid UI `dialog` |
| C-22 | BottomBar and BackButton (phone) | plain `<nav>`, plain `<button>` |
| C-23 | SwitchRow | plain `<button role="switch">` |

Sizes below are for a mouse. With a touch screen use the sizes in [03, Touch](03-layout-and-navigation.md#touch).

## Text rules for all components

- **Router-supplied text** (names, SSIDs, messages): render as text, never as HTML. Wrap in an element with `dir="auto"` and `text-align: left`, so Arabic and Hebrew names read correctly but stay in line.
- **Long text in list rows, nav and map:** one line with an ellipsis, full text in `title`. **In value rows, details and tables:** wrap, with `overflow-wrap: anywhere`. Never cut a value the user cannot see elsewhere.
- **Missing text:** use the wording in the table below. Never leave a blank.

| Case | Show |
|---|---|
| String field empty (`""`) | "Not reported" in `--muted-foreground` |
| Number is null | "Not reported"; "—" where half of a pair is missing |
| Rate below 0 | "- -", read as "No rate" |
| List flag `*_reported` is false | "Not reported" |
| List flag true, list empty | The screen's own empty sentence |

## C-01 NavItem

| Part | Value |
|---|---|
| Size | 36px high, radius 8, inner padding 0 12, icon 18, gap 12, body text |
| Default | icon `--muted-foreground`, text `--foreground` |
| Hover | fill `--accent` |
| Selected | fill `--sidebar-accent`, text 600, icon `--foreground`, bar 3px wide, inset 8px top and bottom, `--nav-marker`, at the left edge |
| Focus | ring, offset -2px |
| Badge | right aligned, caption 600, no fill |

`<button type="button" aria-current="page">` when selected. Tab moves through items; no arrow-key handling. Put the full name, including the unread count, in `aria-label`; do not add hidden text, because tests look up visible words such as "Unread". In rail width the label becomes `aria-label` plus tooltip, and the badge becomes a dot with the count in the label.

## C-02 AppearanceControl

Three segments: System, Light, Dark. Track 32px high, `--accent` fill, radius 8, padding 2. Segment 28px high, icon 16. Selected: `--segment-thumb` fill plus 1px inset `--nav-marker` outline, icon `--foreground`. Others: `--muted-foreground`.

`role="radiogroup"` with `aria-label="Appearance"`; native radio inputs, visually hidden, each named "System", "Light", "Dark". Arrow keys change the choice at once. Tooltip shows the name. Stored locally. Default "System".

The same component with text labels serves "Auto-refresh" on Connection. These are app preferences, the only two choice controls. Router settings use C-23.

## C-03 StatusDot

8px circle (10px in map nodes, with a 2px `--background` halo). Tones: ok, warn, destructive, idle. `aria-hidden="true"`. A word always sits beside it. Never animate it.

## C-04 SectionHeading

`<h2>`, heading style, `--foreground`, optional count after it in body style, `--muted-foreground` ("Online 3"). 24px above (32 from 1200px), 4px below. Optional text button at the right ("All clients").

## C-05 ValueRow

The read-only row for every setting that the app does not change. For the others see C-23.

```
Label ............................................ Value [Show] [Copy]
-----------------------------------------------------------------------
```

| Part | Value |
|---|---|
| Height | 44px minimum, padding 12 0, grows with wrapped text |
| Label | body 500, `--foreground`, does not shrink, maximum 45% of the row |
| Value | body 400, `--muted-foreground`, right aligned, wraps |
| Divider | 1px `--border` under each row, none under the last |
| Second line | optional caption under the label, for a short explanation |

- Markup: `<dl>` per section; each row `<div><dt/><dd/></div>`. Rows are not focusable and have no hover fill, so they do not look clickable.
- On and Off are plain text, exactly as the snapshot gives them ("On", "Off", "On · Cloudflare"). No tint, no dot, no check mark: a setting that is off is not a fault.
- "Not reported" keeps the same style.

## C-06 Badge

22px high, padding 0 8, full radius, caption 500. Used only for facts about an item in a list.

| Variant | Fill / text | Used for |
|---|---|---|
| neutral | `--accent` / `--foreground` | "Main", "Priority", "Private MAC", "Listed" |
| warn | `--warn-surface` / `--warn` | "Update available", "Update 1.3.6 …", "Paused", offline Deco |
| idle | none, 1px `--border` / `--muted-foreground` | "Offline" client |
| danger | `--danger-surface` / `--destructive` | "Blocked" |
| brand | `--info-surface` / `--brand-text` | "Unread" |

Maximum width 240px, then ellipsis with `title`. Badges are never buttons. At most two in a list row; order: Paused, Offline, Priority.

## C-07 Metric

```
Download          caption, muted
128 Mbps          display, unit in body
```

- Splits the output of `rateLabel` into number and unit at the last space. "- -" has no unit.
- Minimum width 144px, gap 48 to the next metric, wraps to a new line if needed.
- Markup: `<dl>`. The value is read as one string, for example "128 Mbps". No live region: it changes every 30 s.
- Compact variant for detail panes: figure instead of display, four in a row (Download, Upload, CPU, RAM), minimum width 72px, gap 24. Two columns on phones.

## C-08 MeshMap

```
 (globe)-----(deco 1)-----(deco 1)-----(deco 0)
 Internet    3rd Floor    First Floor   Outside
 Online      Main         Strong link   Medium link
```

| Part | Value |
|---|---|
| Node | 48px circle, 1.5px `--map-line` outline, `--background` fill, icon 22 |
| Status dot | 10px, bottom right. Online ok, offline Deco warn. Internet: ok, destructive or idle |
| Count pill | top right, 20px high, minimum 20px wide, `--accent` fill, caption 500. Online clients on that Deco. Hidden when clients are not reported. Not on Internet |
| Name | caption 600, centred, ellipsis |
| Caption | caption muted: "Main", or the link level, or "Offline" |
| Connector | 1.5px `--map-line`, starts and ends 6px from the circles; dashed 4 4 when the unit at its right end is offline |
| Column pitch | region width divided by columns, limited to 120 to 160px. Nodes start at the left |
| Row pitch | 112px |
| Region | 16px above and below |

**Building the tree** (pure function `meshTree(units)`, unit tested):

1. Root is Internet. Its child is the unit with `main` true, or the first unit if none has it.
2. Every other unit attaches to the unit whose `mac` equals its `parent_mac`. If that is empty, unknown, itself, or would close a loop, attach it to the main unit.
3. Keep the snapshot order among siblings. Columns follow the tree depth. The first child shares its parent's row; each later sibling takes the next free row, joined by a right-angled connector.

**Fallback.** Use the tree list instead when there are more than 4 rows, or columns x 120 is wider than the region. The tree list uses the same data in ValueRow style: name indented 16px per level (4 levels at most), caption and client count at the right. The same fallback serves the phone layout.

**Link level.** `linkLevel(signal)` reads the numbers in `snap.units[].signal` with `/GHz (\d+)/g` and takes the highest: 0 or no match gives no caption, 1 "Weak link", 2 "Medium link", 3 and above "Strong link". It follows the level rule in `docs/MECHANICS.md`. Do not write "Ethernet" or "Wireless": the snapshot does not say which one is in use.

**Accessibility.** The map is a nested `<ul aria-label="Mesh map">`; lines and icons are hidden from screen readers. Each Deco is a `<button>` whose name says it all: "First Floor, online, strong link, connected through 3rd Floor, 1 client online". Activating it opens Deco units with that unit selected. Internet is not a button.

## C-09 ClientRow and UnitRow

```
|| [icon] Living Room iPhone  [Paused]          v 19 Mbps
||        6 GHz · First Floor                   ^ 1.2 Mbps
||        192.168.68.21
```

| Part | Client in split list | Client on Overview | Unit |
|---|---|---|---|
| Height | 70 | 52 | 52 |
| Lines | name; link · unit; IP | name; link · unit | name; model · IP. Badges that leave too little room for the name go on a line of their own, as for a client |
| Icon | 18, type | 18, type | 18, `IconDeco` |
| Right side | two caption lines, down then up, tabular | same | same |
| Padding | 0 12, radius 8 | 0 | 0 12, plus 16 per depth level (4 at most) |

- Rate wording: "Idle" on one line when both rates are 0; "- -" when below 0; nothing for offline clients. Each arrow icon has hidden text "Down" or "Up".
- Line 2 omits the part that is missing. If both are missing, "Not reported".
- Selected: `--accent` fill, 3px `--nav-marker` bar, name 600. Hover: `--accent` fill, no bar. Divider inset to the text start; hidden next to a selected or hovered row.
- Offline: icon and name in `--muted-foreground`. Do not lower the opacity.
- Name fallback: client "Unknown device"; unit `unitTitle`.

**Behaviour in a split list.** Each group is a `role="listbox"` with one tab stop. Up, Down, Home and End move and select at once. On phones the rows are buttons in a `<ul>` instead, because choosing one opens a new screen. Typing letters is not handled (use search). Rows are `role="option"` with `aria-selected`. Selection is held by MAC, so it survives refresh and re-sorting. If the MAC is empty, use name plus IP. Rows contain no buttons.

On Overview the row is a `<button>` in a `<ul>`; it opens Clients with that client selected.

Render every row up to 200 clients. Do not add a virtual list. Key rows by MAC so a refresh updates text and does not rebuild the list or lose focus.

## C-10 LinkIndicator

Text only, from `connLabel`: "2.4 GHz", "5 GHz", "6 GHz", "MLO", "Wired". No signal bars for clients: `UiClient` has no signal value. Units show their full `signal` string in the detail pane.

## C-11 (removed)

Was a control that hid public IP addresses. The user chose to always show them (README, decision 1). The number is not reused.

## C-12 CopyButton

Icon button 28px, `IconCopy`. On success show `IconCheck` for 2 s and announce "Copied" once. Offered for: client IP and MAC, unit IP and MAC, WAN, gateway and IPv6 addresses, fingerprints. Uses `navigator.clipboard.writeText`. If it throws, show "Could not copy" beside the value and select the text. Test it in WebKitGTK, WebView2, WKWebView (macOS and iOS) and Android WebView; add no Tauri plugin or permission for it.

## C-13 EmptyState

Left aligned, no illustration. Title body 500, one sentence of muted body text, at most one button. 24px above.

| Use | Title | Text | Button |
|---|---|---|---|
| Signed out, any data screen | "Not connected" | "Sign in to your Deco to see this screen." | "Go to Connection" |
| Connecting, no data yet | LoadingRows | | |
| Failed, no data | "No data yet" | "The connection failed before anything was read." | "Go to Connection" |
| Locked, paused, waiting, not reachable, identity changed or unsupported, no data | "No data yet" | "Nothing was read from this Deco yet." | "Go to Connection" |
| Whole section not reported | "Not reported" | "This Deco did not answer the request for this information." Messages has its own text (`05-screens.md`) | none |
| Search without result | "No matching clients" | "Try another name, IP or MAC, or clear the filters." | "Clear filters" |

## C-14 Banner

Under the page bar, on every screen. Full content width, radius 10, padding 12 16, icon 16, gap 12. Title body 600, text body. Buttons at the right, or below under 900px. At most two banners: one connection banner, then the partial-read notice.

| State | Tone | Title | Body | Buttons |
|---|---|---|---|---|
| Failed | danger | "Connection failed" | `snap.error`, then "Showing data from {time}." if there is data | "Go to Connection" |
| Stale | warn | "This data may be out of date" | "Last updated {time}." | "Refresh" |
| Partial read | warn | "Some information could not be read" | `snap.sync_summary` | "View call log" |
| Locked | danger | "Sign-in stopped" | `snap.error`, which says why (refused, or ended without an answer), then "Nothing will be tried again until you enter the password, because repeated attempts can lock the account." | "Enter password" |
| Paused | info | "Paused" | "The TP-Link Deco app can sign in now. Showing data from {time}." | "Resume" |
| Waiting | warn | "The TP-Link Deco app is using the Deco" | "Trying again in {m:ss}. Showing data from {time}." | "Pause" |
| Identity changed | danger | "This Deco's identity has changed" | "Nothing was sent. Check it on the Connection screen before you continue." | "Review" |
| Not reachable | warn | "Can't reach your Deco" | "Connect to your home Wi-Fi and try again. If you are at home, check that Deco may use the local network in the system settings." then "Showing data from {time}." if there is data | "Try again" |
| Unsupported | danger | "This Deco is not supported" | "It accepts only a TLS connection, which this app cannot use yet." | "Go to Connection" |

- Danger banners: `role="alert"`. Others: `role="status"`. Render the text into a container that already exists, so it is announced.
- The countdown is `aria-hidden`; the announced text is "Trying again soon". It is not repeated each second.
- Banners cannot be dismissed. They leave when the state ends.
- On the Connection screen the banner has no button for a step that the screen itself offers. Only "Refresh" stays.
- A command that is refused shows a danger banner "The app could not do that" with the sentence it answered, until the next step or snapshot. It takes the place of the partial-read notice.
- Surfaces: `--danger-surface`, `--warn-surface`, `--info-surface`. Text `--foreground`; only the icon takes the status colour.

## C-15 LoadingRows

Shown only when connecting without data. Skeleton bars in the shape of the screen: 44px rows, label bar 96px, value bar 144px, `--muted` fill. Wait 200ms before showing. Container `aria-busy="true"` with hidden text "Loading". During a refresh keep the old values; never go back to skeletons.

## C-16 SearchField, SelectField, SortControl

| Item | Value |
|---|---|
| Search | 36px high, 1px `--input`, radius 8, icon at left 12, clear button 24px at right when not empty. `type="search"`, native clear icon hidden. Escape clears it |
| Select | native `<select>`, 32px high, 1px `--input`, radius 8, body text, `--background` fill |
| Sort direction | icon button 32px; name "Sort ascending" or "Sort descending" describes what it is now, `title` the same |

Filtering is immediate, with no delay. Native select is chosen because it is accessible everywhere.

## C-17 DataTable

Real `<table>` with `<caption class="sr-only">` and `<th scope="col">`. Header 36px, caption 500 muted. Rows 40px minimum, padding 8 12 (first and last cell 0 at the outer edge), body text, top aligned, hairline between rows, no zebra, no hover fill. Not sortable. Names wrap; IP, MAC and ports do not. If the table is still wider than the region, only the table scrolls sideways, in a focusable `role="region"` with the caption as its name. On phones the first column stays in place while the rest scrolls.

## C-18 Disclosure

36px row, `IconChevronRight` (closed) or `IconChevronDown` (open), heading and count as in C-04. `<button aria-expanded aria-controls>`. Enter and Space toggle. State is remembered while the app runs. Used for client groups and the call log.

## C-19 AddressCombobox

Text input for the Deco address with a suggestion list. Follow the ARIA combobox pattern: `role="combobox"`, `aria-expanded`, `aria-controls`, `aria-activedescendant`.

- Input 36px high; button at the right named "Toggle suggestions".
- Opening the list starts `discover` once. While it runs: first row "Looking for Decos…", not selectable, `role="status"`.
- Result rows 40px: `found[].ip`, then `found[].model` in muted text. Without a model, the IP alone.
- Nothing found: "No Decos found on this network. Type the address instead." with a "Search again" button after the list, not inside it.
- Discovery error: show the returned text in the same place, in `--destructive`.
- Typing is always possible, also during discovery. Closing the list does not cancel discovery; opening it again does not start a second one.
- Down opens the list; Up and Down move; Enter picks; Escape closes and keeps the text.

## C-20 Buttons

| Variant | Look | Use |
|---|---|---|
| Primary | `--primary` fill, `--primary-foreground` | One per screen: "Connect", "Resume" |
| Outline | 1px `--input`, `--foreground` text, transparent | "Disconnect", "Forget saved login", banner actions |
| Text | `--brand-text`, no underline, underline on hover | "All clients" |
| Icon | 32px square, `--muted-foreground`, hover `--accent` | Refresh, sort, clear |

Height 32, radius 8, padding 0 12, body 500. Disabled only when the action is impossible right now (for example Connect without an address): 50% opacity plus a visible reason in the form. A busy button keeps its width and changes its label ("Connecting…").

**Refresh** (page bar) keeps the accessible name "Refresh data now". While refreshing the icon turns, `aria-disabled="true"` is set and clicks are ignored. It is disabled when signed out.

## C-21 ConfirmDialog

Used for "Forget saved login" and "Trust this Deco". 400px wide, padding 24, elevation 1. On phones: screen width minus 32px, buttons below each other at full width, cancel last. Title, one sentence, two buttons at the right: cancel first. Focus starts on cancel, stays inside, and returns to the opener. Escape cancels.

| Dialog | Title | Text | Buttons |
|---|---|---|---|
| Forget | "Forget the saved login?" | "The address, email and password are removed from this device. You will need the password to connect again." | "Cancel", "Forget login" |
| Trust | "Trust this Deco from now on?" | "Only do this if you reset or replaced the Deco. Otherwise another device may be answering at this address." | "Cancel", "Trust this Deco" |

## C-22 BottomBar and BackButton

Phone layout only; sizes and behaviour are in [03](03-layout-and-navigation.md#phone-layout). The bar is a `<nav aria-label="Main">` with three `<button>` elements; Tab moves between them. The Back button is 48px square with `IconChevronLeft`, stands before the `<h1>` in source order, and its accessible name says where it goes. Only one main navigation is in the page at a time: do not hide the sidebar with CSS and keep it in the document.

## C-23 SwitchRow

A ValueRow with a switch at its right edge, for a router setting that `CLAUDE.md`, rule 1, lists. Every later on/off change uses it too. The value is the text of the snapshot; the switch comes from the command `setting_state`.

- Same height, text and divider as a ValueRow. The value stays, so the row still reads as a fact.
- Track 36 x 20, 1px `--input`, thumb 14. On: `--primary` fill, thumb `--primary-foreground` at the right. The position tells the state, not only the colour. With touch the target is 48 x 48.
- `<button role="switch" aria-checked>` with a name that says what it turns on. A press sends the change, without a question, unless it interrupts Wi-Fi: then a ConfirmDialog asks first.
- **Saving:** the switch stands where the user put it, and the value reads "Saving…". It keeps the focus and takes no second press.
- **Done:** nothing is added. A screen reader hears the result.
- **Refused, or nothing sent:** the switch goes back, and the reason stands below the row.
- **Waiting or unclear:** the switch is dimmed. After an unclear result the note of that row has the button "I have checked it". Every other switch is dimmed too, with "Waits for the result of the last change: Beamforming."
- **Cannot be changed:** no switch. The reason stands below in caption style.
