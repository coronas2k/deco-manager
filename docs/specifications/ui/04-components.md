# 04. Components

Tokens are defined in [02](02-foundations.md). "Plain" means native HTML with Tailwind classes.

**Solid UI first** (the owner's decision, 2027-01-01): where [Solid UI](https://www.solid-ui.com) has a component that fits, use it. This holds although its base library, `@ui-sdk/solid`, is beta.

- Add a component with `solidui-cli add`, which copies it into `src/components/ui/`. The copy is ours: give it the looks and sizes of this document. Where this document and the component differ in looks, markup, roles or keys, this document wins.
- Each one must work under the app's content security policy in the browser tests, with no error in the console, and on a touch screen. If it cannot, fix the copy. If that fails too, build it plain and write the reason here.
- A part is plain only where no component fits. A new part starts with the same check.

| ID | Component | Built from |
|---|---|---|
| C-01 | MenuItem | Solid UI `button` |
| C-02 | AppearanceControl | Solid UI `radio-group` |
| C-03 | StatusDot | plain `<span>` |
| C-04 | SectionHeading | plain `<h2>` |
| C-05 | ValueRow | plain `<dl>` |
| C-07 | Figure | plain |
| C-08 | Flow: Columns and Tree | plain lists plus inline SVG lines |
| C-09 | DeviceRow | plain `<button>` |
| C-10 | LinkLabel | plain |
| C-12 | CopyButton | Solid UI `button`, `tooltip` |
| C-14 | Strip | Solid UI `alert` |
| C-15 | Placeholders | Solid UI `skeleton` |
| C-17 | DataTable | Solid UI `table` |
| C-19 | AddressCombobox | Solid UI `autocomplete` |
| C-20 | Buttons | Solid UI `button` |
| C-21 | Question | plain group, Solid UI `button` |
| C-22 | BackButton | Solid UI `button` |
| C-23 | SwitchRow | Solid UI `switch` |
| C-24 | Panel | plain `<aside>`, Solid UI `button` |
| C-25 | Find | Solid UI `command` in `dialog`, `kbd` |
| C-26 | Highlight | Solid UI `toggle-group` |
| C-27 | SectionList | plain `<nav>`, Solid UI `button` |
| C-28 | Pill | Solid UI `dropdown-menu`, `button` |
| C-29 | ChangeForm | Solid UI `field`, `input`, `button` |

The fields of the sign-in form ([05](05-screens.md)) are Solid UI `field`, `label` and `input`, and `input-group` for the password with its show button.

Plain, and why: C-03 to C-05, C-07, C-08 and C-10 are text, lists or drawing with no fitting component (`tree` would give the Flow other roles and keys). C-09 is a two-line row with a bar, which nothing fits. C-21 is asked in place, so not `alert-dialog`. C-24 is not modal and does not take the focus, so not `sheet`. The menu and section list are not `sidebar` or `tabs`: they are page navigation.

Removed with the design of 2027-01-01, numbers not reused: C-06 Badge, C-13 EmptyState, C-16 SearchField, SelectField and SortControl (C-28 now does the sorting on phones), C-18 Disclosure. C-11 went earlier.

Sizes below are for a mouse. With a touch screen use the sizes in [03, Touch](03-layout-and-navigation.md#touch).

## Text rules for all components

- **Router-supplied text** (names, SSIDs, messages): render as text, never as HTML. Wrap in an element with `dir="auto"` and `text-align: left`, so Arabic and Hebrew names read correctly but stay in line.
- **Long text in the flow and in rows:** one line with an ellipsis, full text in `title`. **In value rows, panels and tables:** wrap, with `overflow-wrap: anywhere`. Never cut a value the user cannot see elsewhere.
- **Missing text:** use the wording in the table below. Never leave a blank.

| Case | Show |
|---|---|
| String field empty (`""`) | "Not reported" in `--muted-foreground` |
| Number is null | "Not reported"; "—" where half of a pair is missing |
| Rate below 0 | "- -", read as "No rate" |
| List flag `*_reported` is false | "Not reported" |
| List flag true, list empty | The screen's own empty sentence |

## C-01 MenuItem

34px high, 36 with touch, radius 7, padding 0 11, body 500, no icon, gap 2. Default `--muted-foreground`; hover `--foreground`; current fill `--info-surface`, text `--brand-text`. The unread count follows the word in `--brand-text`, 600.

Phones: a quarter of the bar each, an icon of 21px above the word, caption 500. Current: icon and word `--brand-text`, no fill. The unread count sits at the top right of the icon, `--primary-foreground` on `--primary`.

`<button type="button" aria-current="page">` when current. Tab moves through the items; no arrow keys. Put the full name, with the unread count, in `aria-label`; do not add hidden text. `title` shows the shortcut.

## C-02 AppearanceControl

Three segments with words: System, Light, Dark. 1px `--input` outline, radius 8, padding 2, segments 28px high, 36 on phones and with touch, 11px side padding, body 500. Selected: `--primary` fill, `--primary-foreground` text. Others `--muted-foreground`.

A radio group named "Appearance"; the radio circles are not drawn. Arrow keys change the choice at once. Stored locally. Default "System". Besides the pills of Devices (C-28), it is the only choice control of the app.

## C-03 StatusDot

9px circle. Tones: ok, warn, destructive, idle. `aria-hidden="true"`. A word always sits beside it. Never animate it.

## C-04 SectionHeading

`<h2>`, name style, 8px below, 30px between sections. No count, no button.

## C-05 ValueRow

The read-only row in Settings and in the panels. For settings that the app changes see C-23.

```
Label ............................................ Value [Show] [Copy]
-----------------------------------------------------------------------
```

| Part | Value |
|---|---|
| Height | 42px minimum, 48 with touch, padding 9 0, grows with wrapped text |
| Label | body 400, `--foreground`, does not shrink, maximum 45% of the row |
| Value | body 400, `--muted-foreground`, right aligned, wraps |
| Divider | 1px `--border` above each row |
| Second line | optional caption under the label, for a short explanation |
| Row that opens a page | the whole row is a `<button>`, `IconChevronRight` after the value, label underlined on hover |

- Markup: `<dl>` per section; each row `<div><dt/><dd/></div>`. Other rows are not focusable and have no hover, so they do not look clickable.
- On and Off are plain text, exactly as the snapshot gives them ("On", "Off", "On · Cloudflare"). No tint, no dot, no check mark: a setting that is off is not a fault.
- "Not reported" keeps the same style.

## C-07 Figure

```
Download          caption, muted
88 Mbps           heading style, weight 500, number and unit alike
```

Only Download and Upload of the main Deco, at the right of the headline, gap 32. On phones they stand below it at the left, gap 28. Markup: `<dl>`; the value is read as one string. No live region: it changes every 30 s.

## C-08 Flow

Internet, then the router if there is one, then the Decos, each followed by its devices. What it shows is in [05](05-screens.md#network); when it is Columns and when Tree is in [03](03-layout-and-navigation.md#columns-or-tree). Both draw from one pure function, so they cannot differ.

**Building it** (`meshTree(units)`, unit tested):

1. The first Deco is the unit with `main` true, or the first unit if none has it.
2. Every other unit hangs on the unit whose `mac` equals its `parent_mac`. If that is empty, unknown, itself, or would close a loop, it hangs on the main unit.
3. The order is depth first: a Deco, then the Decos behind it, in snapshot order.

**Node**

| Part | Value |
|---|---|
| Box | 40px square, radius 10, 1px outline |
| Deco | outline and icon `--primary`, fill `--info-surface`; not live: outline `--flow-past` |
| Offline Deco | 1.5px dashed `--warn`, icon `--warn`, no fill |
| Internet | outline `--input`, icon `--foreground`; down: 1.5px `--destructive` |
| Router | outline `--branch`, fill `--muted`, icon `--muted-foreground` |
| Name | name style, ellipsis |
| Caption | "Main Deco", or the link level, then ", update ready"; "Offline" in `--warn` |
| Chosen | outline `--ring`, 2px |

**Icons.** `DecoIcon(model)` is drawn by hand, 24 x 24, stroke 1.5, `currentColor`: a tall cylinder with a ring on top and a line down its side for the BE63, a low one with a filled lid and a small notch for models that begin with "X55". Any other model gets the tall one. The paths are in `mockups/solid/src/components/icons.tsx`. Do not use TP-Link's pictures or logo.

**Link level.** `linkLevel(signal)` reads the numbers in `snap.units[].signal` with `/GHz (\d+)/g` and takes the highest: 0 or no match gives no caption, 1 "Weak link", 2 "Good link", 3 and above "Strong link". It follows the level rule in `docs/MECHANICS.md`, where 2 is called Medium. Do not write "Ethernet" or "Wireless": the snapshot does not say which one is in use.

### Columns

| Part | Value |
|---|---|
| Column | as wide as the pitch less a gap of 36px, or 22px with the small lead. Rows start 40px in, under the name |
| Connector | 2px `--primary`, from box to box at their middle; not live `--flow-past`; to an offline Deco `--map-line`, dashed 4 5; Internet to Router `--map-line` |
| To a Deco that is not the next column | leaves the line 22px after the box, runs above the boxes and comes down 22px before its Deco, corners 10px. Each such connector has its own track, 24px apart, the longest on top |
| Speed on a connector | caption 500 in its middle, with 10px of `--background` around it. Left out if the line is shorter than 80px |
| Lines to the devices | 1.5px `--branch`, decorative: the column already says the same |
| Rows | C-09. When a row has less than 190px, it shows the name with the download below it, and nothing else |
| Overflow | never sideways. The page scrolls down |

### Tree

| Column | Width | From 900px | Narrower |
|---|---|---|---|
| Name | the rest | indent 28px per level, icon, name | indent 20px on phones, 16px under 360px |
| Link | 0.5 share, at least 70 | link; a Deco: its model | left out |
| Address | 0.6 share, at least 110 | IP | left out |
| Download | 200 | bar of up to 100px, then the rate | rate only |
| Upload | 100 | rate | left out |

Rows 36px, a Deco 42px; on phones and with touch 48 and 58. On phones the caption stands under the name. Header row in caption style from 900px. The lines on the left are `--branch`. Indent at most 4 levels. On phones every icon has the same room, 21px, so that the names on one level stand in one line, and the line to the next level comes down from the middle of the icon above it. The count of the other devices has `IconChevronDown` in the place of the icon, turned round while it is open.

**Accessibility.** Both forms are nested `<ul aria-label="Network">`; lines, bars and icons are hidden from screen readers. Every node and row is a `<button>` whose name says it all: "Study, online, strong link, connected through Main Hall, 52 Mbps down, 5 devices", "Living room TV, wired, 25 Mbps down, 310 kbps up". The header row of the tree is `aria-hidden`.

## C-09 DeviceRow

```
Living room TV         25 Mbps      name 500           rate
Wired               310 kbps up     caption, muted     caption, muted
================----------------    2px: share of the busiest device
```

- The bar is `--primary` on a 1px `--border`, as long as the device's download divided by the largest download on the page, at least 2px. No bar at 0. Not live: `--flow-past`. In the tree it is 4px high and stands before the rate.
- "Idle" in place of the rate when both are 0, "Paused" when `internet_paused` is true, "- -" when below 0, "Offline". Name, icon and text of these rows are `--muted-foreground`. Do not lower the opacity.
- The second line leaves out a part that is missing.
- Name fallback "Unknown device". In the tree a type icon (02) stands before the name.
- Hover underlines the name. Chosen: fill `--accent`, `aria-pressed="true"`.
- The count behind which the other devices of a Deco fold is a `<button aria-expanded>` in the same place as a row: "18 more active, 14 idle, 1 offline", without the parts that are 0, then "Show less".

The choice is held by MAC, so it survives refresh and re-sorting. If the MAC is empty, use name plus IP. Render every row up to 200 devices. Do not add a virtual list. Key rows by MAC, so a refresh updates text and does not rebuild the list or lose focus.

## C-10 LinkLabel

Text only, from `connLabel`: "2.4 GHz", "5 GHz", "6 GHz", "MLO", "Wired". No signal bars for devices: `UiClient` has no signal value.

## C-11 (removed)

Was a control that hid public IP addresses. The user chose to always show them (README, decision 1). The number is not reused.

## C-12 CopyButton

Icon button 34px, `IconCopy`. On success show `IconCheck` for 2 s and announce "Copied" once. Offered for: client IP and MAC, unit IP and MAC, WAN, gateway and IPv6 addresses, fingerprints. Uses `navigator.clipboard.writeText`. If it throws, show "Could not copy" beside the value and select the text. Test it in WebKitGTK, WebView2, WKWebView (macOS and iOS) and Android WebView; add no Tauri plugin or permission for it.

## C-14 Strip

One line under the page bar, on every page, while the data is not live or something is missing. Full window width, padding 10 28, icon 17, gap 12, title 600 and text in one paragraph, button at the right. Phones: inside the page, radius 10, title on its own line, button below at full width. At most two: one about the connection, then one about a refused step or a partial read.

| State | Tone | Title | Text | Button |
|---|---|---|---|---|
| Paused | info | "Paused" | "The TP-Link Deco app can sign in now. Showing data from {time}." | "Resume" |
| Stale | warn | "This data may be out of date" | "Last updated {time}, 12 minutes ago." | "Refresh" |
| Waiting | warn | "The TP-Link Deco app is using the Deco" | "Trying again in {m:ss}. Showing data from {time}." | "Pause" |
| Not reachable | warn | "Can't reach your Deco" | "Connect to your home Wi-Fi and try again. If you are at home, check that Deco may use the local network in the system settings. Showing data from {time}." | "Try again" |
| Failed | danger | "Connection failed" | `snap.error`, then "Showing data from {time}." | "Try again" |
| Locked | danger | "Sign-in stopped" | `snap.error`, then "Nothing will be tried again until you enter the password. Showing data from {time}." | "Enter password" |
| Identity changed | danger | "This Deco's identity has changed" | "Nothing was sent. Check it before you continue. Showing data from {time}." | "Review" |
| Partial read | warn | "Some information could not be read" | `snap.sync_summary` | "View log" |
| Refused step | danger | "The app could not do that" | the sentence the command answered | none |

- Danger: `role="alert"`. Others: `role="status"`, so override the role that `alert` sets. Render the text into a container that already exists, so it is announced.
- The countdown is `aria-hidden`; the announced text is "Trying again soon." It is not repeated each second. "12 minutes ago" changes once a minute, without an announcement.
- A strip cannot be dismissed. It leaves when the state ends. A refused step leaves with the next step or snapshot and takes the place of the partial read.
- Surfaces `--danger-surface`, `--warn-surface`, `--info-surface`. Text `--foreground`; only the icon takes the status colour. The red note on a page without a menu looks the same, with radius 10.

## C-15 Placeholders

Shown only while the first reading is on its way. The shape of the flow: two bars for the headline, then three boxes, their connectors and three rows each, in `--muted`; on phones the boxes stand below each other. On the other pages rows with a 96px and a 144px bar. Wait 200ms before showing. Container `aria-busy="true"` with hidden text "Loading". During a refresh keep the old values; never go back to placeholders.

## C-17 DataTable

Real `<table>` with `<caption class="sr-only">` and `<th scope="col">`. Header 36px, caption 500 muted. Rows 40px minimum, padding 8 12 (first and last cell 0 at the outer edge), body text, top aligned, hairline between rows, no zebra, no hover fill. Only the table of Devices can be sorted. Names wrap; IP, MAC and ports do not. If the table is still wider than the region, only the table scrolls sideways, in a focusable `role="region"` with the caption as its name. On phones the first column stays in place while the rest scrolls.

**Devices** is this table with a few differences:

- Each column header is a `<button>` in its `<th>`. The sorted one is `--foreground`, has an arrow up or down in `--primary` and `aria-sort` on the `<th>`; the others are `--muted-foreground` without an arrow. The header row stays at the top while the page scrolls.
- Rows are 40px, 48 with touch, and one line; the header is 36px, 48 with touch; names end in an ellipsis. The name takes 36% of the width, the others share the rest. Rates are right aligned.
- The name is a `<button aria-pressed>` that opens the panel; its accessible name is that of a DeviceRow. A press anywhere else in the row does the same, except when it selects text. Hover underlines the name; chosen: fill `--accent`.
- The count of the offline devices is a row as high as the others, with a `<button aria-expanded>` over its whole width: `IconChevronDown`, turned round while open, then "201 offline", `--muted-foreground`, hover `--foreground`. It keeps its text and its place, so that it can be closed again without going through the whole list.
- It never scrolls sideways: [03](03-layout-and-navigation.md#breakpoints) says when the MAC address is left out.
- Phones: no header. Each device has two lines, name and rate, then "Study, 5 GHz" and the IP address as caption. If neither the Deco nor the link was reported, "Not reported" stands there once. The pill "Sort" (C-28) stands beside the title. It is still a `<table>` for screen readers: set the roles, because `display` removes them.

## C-19 AddressCombobox

Text input for the Deco address with a suggestion list. Follow the ARIA combobox pattern: `role="combobox"`, `aria-expanded`, `aria-controls`, `aria-activedescendant`. Typed text does not filter the list.

- Input 40px high, as the other fields of the form, 48 with touch; button at the right named "Toggle suggestions".
- Opening the list starts `discover` once. While it runs: first row "Looking for Decos…", not selectable, `role="status"`.
- Result rows 40px: `found[].ip`, then `found[].model` in muted text. Without a model, the IP alone.
- Nothing found: "No Decos found on this network. Type the address instead." with a "Search again" button after the list, not inside it.
- Discovery error: show the returned text in the same place, in `--destructive`.
- Typing is always possible, also during discovery. Closing the list does not cancel discovery; opening it again does not start a second one.
- Down opens the list; Up and Down move; Enter picks; Escape closes and keeps the text.

## C-20 Buttons

| Variant | Look | Use |
|---|---|---|
| Primary | `--primary` fill, `--primary-foreground` | One per page: "Connect", "Resume", "Try again" |
| Outline | 1px `--input`, `--foreground` text, transparent | "Disconnect", "Forget saved login", the button of a strip |
| Text | `--brand-text`, no underline, underline on hover | "Change", "Log", a Deco in "Connected through" |
| Icon | 34px square, `--muted-foreground`, hover `--accent` | Pause, Refresh, close, copy |

Height 36, 38 on the pages without a menu, 48 with touch, radius 8, padding 0 14, body 500. Disabled only when the action is impossible right now (for example Connect without an address): 50% opacity plus a visible reason in the form. A busy button keeps its width and changes its label ("Connecting…").

**Refresh** (page bar) keeps the accessible name "Refresh data now". While refreshing the icon turns, `aria-disabled="true"` is set and clicks are ignored.

## C-21 Question

Asked in place, right under the button or the row it is about, not in a dialog. Radius 10, `--warn-surface` fill, padding 12, the text, then two buttons: the step (primary), then the one that changes nothing (outline). It opens with the focus on the second. On phones the two share the width. Escape cancels. Closing returns the focus to the opener. `role="group"`, named by its text. Only one question is open at a time.

| Question | Text | Buttons |
|---|---|---|
| Forget | "The address, email and password are removed from this device. You will need the password to connect again." | "Forget login", "Cancel" |
| Trust | "Trust this Deco from now on?" "Only do this if you reset or replaced the Deco. Otherwise another device may be answering at this address." | "Trust this Deco", "Cancel" |
| Fast roaming, Beamforming | the text in [05](05-screens.md#settings) | "Turn off fast roaming", "Keep it on"; the other way round "Turn on fast roaming", "Keep it off" |

## C-22 BackButton

First thing on About Deco, the list pages and the page Log: an arrow and "Back", `--muted-foreground`, 28px high, 48 with touch. Its accessible name says where it goes: "Back to Settings".

## C-23 SwitchRow

A ValueRow with a switch at its right edge, for a router setting that `CLAUDE.md`, rule 1, lists. Every later on/off change uses it too. The value is the text of the snapshot; the switch comes from the command `setting_state`.

- Same height, text and divider as a ValueRow. The word stays, so the row still reads as a fact.
- Track 40 x 24, 1.5px `--input`, thumb 14, then the word "On" or "Off", 500. A value that says more, such as the hours of night mode, stands as caption under the label. On: `--primary` fill, thumb `--primary-foreground` at the right. The position tells the state, not only the colour. On phones the word ends at the right edge, like every other value. With touch the target is 48 x 48.
- `<button role="switch" aria-checked>` with a name that says what it turns on. A press sends the change, without a question, unless it interrupts Wi-Fi: then a question (C-21) opens under the row.
- **Sending:** the switch moves only when the Deco reports the new value, because only the read shows that a change worked. Until then it stays where it was, and below the label stands "Sending…", then "Checking…" while the app reads back. It keeps the focus. No switch takes a press meanwhile.
- **Done:** the switch moves, and below the label stands "On, confirmed by the Deco" or "Off, confirmed by the Deco", in place of the caption. A screen reader hears it.
- **Refused, or nothing sent:** the switch has not moved, and the reason stands below the row.
- **Waiting or unclear:** the switch is dimmed. After an unclear result the note of that row has the button "I have checked it". Every other switch is dimmed too, with "Waits for the result of the last change: Beamforming."
- **Not live:** no switch, only the value. A change that waits for the user keeps its note and its button.
- **Cannot be changed:** no switch. The reason stands below in caption style.

- **A word:** some changes (`CLAUDE.md`, rule 1) need more than a yes. Then a form (C-29) opens under the row instead of the question, with what will happen, one field "Type ECO to confirm", and "Turn on" or "Turn off". Rust compares the word.

The same row without a switch holds a pill (C-28), whose choice is sent at once or after a question, or the button "Change", which opens a form (C-29). Two rows can belong to one change, such as multi-link and its bands. Then only the first one tells how it went.

Auto-refresh in the Connection panel looks the same, but is not a router setting.

## C-24 Panel

`<aside>` named after its `<h2>`. Title 17/24, a muted line below it, a close button named "Close", then ValueRows. Opening it moves no focus on computers; on phones the focus goes to the title. Escape and the close button close it, but while a menu or Find is open, Escape closes only that. Both return the focus to the button that opened it. It has its own scroll position, which starts at the top for each new item. Refresh changes its values in place.

## C-25 Find

A field in the page bar that is a `<button>`: search icon, "Find anything", and the shortcut in caption style. It opens a modal dialog at 12% of the height, up to 560px wide, radius 12: a text field with the focus, "Device, address or setting" as placeholder, and below it the hits.

- ARIA combobox with a listbox: Up and Down move, Enter opens, Escape closes. The first hit is chosen.
- A hit: name in 500, its value muted at the right. What it finds and opens is in [05](05-screens.md#find-anything).
- The number of hits is announced 500ms after typing stops: "4 results".
- Closing empties the field. Nothing typed is stored.
- **Shortcut:** Ctrl+F, or Cmd+F on macOS, shown in the field. Not "/": a shortcut of one character without Ctrl is not allowed unless it can be switched off (WCAG 2.1.4). In a browser there is none ([07](07-web.md#keys-and-back)).

## C-26 Highlight

"Highlight" in muted text, then one button per link that an online device uses, in the order Wired, MLO, 6 GHz, 5 GHz, 2.4 GHz, each with the number of online devices. 32px high, 36 on phones and with touch, 1px `--border`, radius 7; pressed: outline and text `--foreground`, `aria-pressed="true"`. At most one is pressed. The group is one Tab stop, and arrow keys move within it. Pressing it dims the content of all other devices to 28%, not the lines and not the Decos; pressing it again ends that. Dimmed rows stay usable, and their names say nothing about it. On phones the word "Highlight" stands above the buttons, which share the width of one line; under 360px they stand two by two. Hidden with fewer than two kinds of link.

## C-27 SectionList

`<nav aria-label="Sections">` at the left of Settings, one `<button>` per section, in the order of the page. 34px high, 48 with touch, radius 7, padding 0 11, body 500, gap 2. Default `--muted-foreground`, hover `--foreground`, current `--info-surface` with `--brand-text` and `aria-current="true"`. It stays in place while the page scrolls, and scrolls by itself if it is higher than the window.

- A press scrolls its section to the top, without an animation, moves the focus to the heading of the section and marks it.
- While the user scrolls, the mark follows: the last section whose heading is above 160px. At the end of the page it is the last one, also if its heading never gets that far up.
- Phones: the same buttons below the title, in as many lines as they need, 36px high, 12px between the lines, 1px `--border`, and no mark. They scroll away with the page.

## C-28 Pill

A small button that opens a menu: the four filters of [Devices](05-screens.md#devices) and, on phones, its Sort.

```
[Deco v]  [Type Phone]  [Link 2]  [Status v]        Sort on phones: [arrows Name]
```

| Part | Value |
|---|---|
| Pill | 32px high, 36 on phones and with touch ([03](03-layout-and-navigation.md#touch)); radius 7, 1px `--border`, padding 0 10, body 500, gap 6, `--muted-foreground` |
| Hover, open | outline `--input`, text `--foreground` |
| Filter | its title, then `IconChevronDown` |
| Filter in use | fill `--info-surface`, text `--brand-text`, no outline. In place of the arrow the chosen name in 600, or the number of choices if there are more |
| Sort | `IconSort`, then the order in use. Accessible name "Sort: Download" |
| Menu | 6px below the pill, at least 176px wide, radius 10, padding 4, elevation 1. Scrolls by itself if the window is too low |
| Entry | 34px, 48 with touch, radius 8; `IconCheck` in `--primary` at the left if chosen, the name, for a filter its count at the right in `--muted-foreground`. Hover and focus: fill `--accent` |
| Filters on phones | always one line over the whole width, so that the list below never moves. The name of a single choice stands alone, without the title, and is cut with an ellipsis if there is no room; the accessible name keeps both. Under 360px without arrows |
| Menu on phones | `presentation="auto"`: a sheet over the whole width at the lower edge, with a backdrop, clear of the safe area. The title of the pill stands above the entries |

- Entries of a filter are `menuitemcheckbox`: the menu stays open, so that several can be chosen, and the page behind it follows at once. Entries of Sort are `menuitemradio` and close it.
- Enter, Space or Down opens the menu, Up and Down move, Space chooses, Escape closes it. Closing returns the focus to the pill. Each pill is a Tab stop.
- The four filters stand in a `role="group"` named "Filter devices", 6px apart. On phones they fill one line, and a chosen pill shortens its text for that; they take a second line only with larger text.

## C-29 ChangeForm

Values that go out together, asked in place like a question (C-21): under its row in a panel, above the table on a list page. `--muted` fill, radius 10, padding 12, up to 420px wide. Its title, an optional muted line, the fields, then "Save" (primary) and "Cancel" (outline). A field for a word of confirmation is the last one and starts empty.

- It opens with the focus in the first field. Enter sends, Escape and Back close it. Closing returns the focus to the button that opened it. Only one form or question is open at a time.
- A refresh never touches what the user typed.
- It closes when the change was taken, and stays with its values when it was not. The reason stands below. Rust checks every value; the page checks none.
