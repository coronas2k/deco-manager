# Deco UI specification

Status: the owner approved the design on 2027-01-01. On the same day the mock app, [mockup.html](mockup.html), became its reference, and this specification describes it. *Planned*: the app still has the earlier design, with a sidebar and ten screens. That one is described in this folder at commit `8e25499`. Target stack: Tauri 2, SolidJS 2, Solid UI (copied components), Tailwind CSS 4.

This folder tells the implementing agent what to build: layout, tokens, components, screens, states, wording and acceptance criteria. The first design was inspired by screenshots of an existing control panel, the present one by panels of other router makers ([01](01-reference-analysis.md)). Of the first, only the images were viewed. None of that project's source, documentation or repository pages were opened for this spec, and its name, logo and sentences must not appear in our app.

## Files

| File | Read it for |
|---|---|
| [mockup.html](mockup.html) | The mock app: the design as a working page in one file, to open in a browser. It shows every state with made-up data; the dark bar at the bottom chooses them. Its source is [`mockups/solid/`](../../../mockups/solid/README.md), built with SolidJS 2 and the Solid UI components of [04](04-components.md) |
| [01-reference-analysis.md](01-reference-analysis.md) | What we took from other panels, and from the first reference |
| [02-foundations.md](02-foundations.md) | Colour, type, spacing, motion tokens as CSS variables; measured contrast; icon inventory |
| [03-layout-and-navigation.md](03-layout-and-navigation.md) | Window shell, breakpoints, navigation, phone layout |
| [04-components.md](04-components.md) | Every shared component: anatomy, sizes, states, keyboard, screen reader |
| [05-screens.md](05-screens.md) | Each screen: wireframes, field order, data path, format, wording, states; "Needs new data" |
| [06-accessibility-and-testing.md](06-accessibility-and-testing.md) | WCAG requirements, acceptance criteria (UI-###), tests, screenshot list |
| [07-web.md](07-web.md) | What differs in a browser: where the login is kept, "Server not reachable", keys and Back |

## The mock app and this text

The mock app decides how things look and behave. Where it is simpler than the real app must be, this text wins:

| Subject | Mock app | The app |
|---|---|---|
| A phone on its side | The layout follows the width only | Under 480px height it is the phone layout too ([03](03-layout-and-navigation.md#phone-layout)) |
| Scrolling | The whole page scrolls | Only the content and the panel scroll ([03](03-layout-and-navigation.md#window-shell)) |
| Order of rows | The table of Devices sorts again on each refresh | Rows do not jump ([05](05-screens.md#network)) |
| Find | Devices, Decos and settings; a setting opens its section | Lists too, "and 12 more, keep typing", the number of hits is announced, and a setting opens at its row |
| Panels and Settings | No copy buttons for addresses, no row Hardware, "Not reported" only for two settings | As in 05 |
| Questions | "Wi-Fi drops for a few seconds while this changes." | The longer text in 05, which also names the device in use |
| Messages | No note under the list | The note is always there |
| Keys and Back | Ctrl+F only; Back does not close an open menu, Find or a question first | All shortcuts, and the order of Back in 03 |

## Principles

1. **Answer first.** One sentence says whether everything is online, before any detail.
2. **Show the path.** The home page is the flow: internet, each Deco, its devices. What is wrong is seen where it is wrong.
3. **Only listed changes.** Router settings are text. No switch, picker, edit field or disabled control ever stands for a router setting. The only exception is a change listed in `CLAUDE.md`, rule 1. It is a switch on the row of its value (C-23), in every version.
4. **Say what is not known.** "Not reported", "Off" and an empty list are three different things and always read differently.
5. **Old data looks old.** Values from a lost or paused session stay on screen, with their time and a strip. The teal stays too, only softer.
6. **Quiet surface.** No cards. Hairlines, alignment and type weight do the grouping. Teal is the live flow and the place where the user is; other colours mean status.
7. **Colour is never alone.** Each status has a word next to it.

## How to use it

1. Build tokens (02), then the shell for both desktop and phone (03), then components (04), then pages in this order: Network with its panels, Devices, Settings, Connection, the rest.
2. Data paths are written `snap.field`, matching `UiSnapshot` in `src/bindings/UiSnapshot.ts`. `login.*` is `SavedLoginView`, `found[].*` is `UiFoundDeco`.
3. Views read the connection state from the state function only, so that every state can be tested with a fixture (03, "Connection contract").
4. If this spec and `CLAUDE.md` disagree, `CLAUDE.md` wins. Report the conflict. It already reflects the confirmed decisions below.
5. Pixel values are CSS pixels. Root font size is 16px. Write text sizes in `rem`, so that they can follow the system's text size.
6. Sizes are for a mouse unless they say touch. [03, Touch](03-layout-and-navigation.md#touch) gives the touch sizes. What differs per operating system is in [`docs/platforms.md`](../../platforms.md).

## Hard limits for the implementer

- The app calls only the commands that `CLAUDE.md` lists in rule 5.
- No password is ever displayed, returned to the UI, or mentioned as "hidden". There is no Wi-Fi password row.
- Strict CSP stays: fonts, icons and images are bundled. Icons are inline SVG.
- Formatting follows `docs/MECHANICS.md`, in `src/lib/format.ts`: kbps, Mbps, Gbps with a divisor of 1000.

## Confirmed decisions

| # | Subject | Decision |
|---|---|---|
| 1 | Public IP address | Always shown in full. There is no Show or Hide control. |
| 2 | Speed test format | The live-rate format, `rateLabel`: `942 Mbps`. Zero stays "--". |
| 3 | Clients screen | Replaced on 2027-01-01 by the flow, a panel for each device, Find, and the page Devices: one table that can be sorted and filtered. The filters were added later the same day, see 12. |
| 4 | New commands | Pause session, resume session and trust new host key are allowed. None of them writes a router setting. |
| 5 | Navigation | Replaced on 2027-01-01: four menu items at the top, Network, Devices, Settings and Messages. New settings go into Settings, which has its own list of sections at the left. |
| 6 | Big Download and Upload figures | The main Deco's own reading, `down_kbps` and `up_kbps` of the unit with `main` true. The description of the figures says so. |
| 7 | Form of the flow | Columns on computers, Tree on phones and wherever the columns do not fit. |
| 8 | Router of an access point | Called "Router", with no second line. |
| 9 | Icons of the Decos | Look like the real units: BE63 and X55 Pro have their own. |
| 10 | Teal | Stays in every state, softer while the data is not live. |
| 11 | Many devices | The flow shows the 8 busiest devices of each Deco, the others behind a count. |
| 12 | Filters of Devices | Four pills: Deco, Type, Link, Status. Several choices in each, built from Solid UI's menu. |
| 13 | Reference | The mock app, since 2027-01-01. Before, it was a drawing, `mockups/flow.html`. |
