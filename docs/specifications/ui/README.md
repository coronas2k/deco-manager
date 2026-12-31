# Deco UI specification

Status: confirmed by the user on 2026-12-31. Extended the same day from desktop to phones and tablets, when the target became macOS, Windows, Linux, Android and iOS; the phone parts (marked in 03 to 06) have not been reviewed by the user yet. Target stack: Tauri 2, SolidJS 2, Solid UI (copied components), Tailwind CSS 4.

This folder tells the implementing agent what to build: layout, tokens, components, screens, states, wording and acceptance criteria. The look is inspired by the screenshots of an existing control panel (structure, density, hierarchy, tone). Only the images were viewed. None of that project's source, documentation or repository pages were opened for this spec, and its name, logo and sentences must not appear in our app.

## Files

| File | Read it for |
|---|---|
| [01-reference-analysis.md](01-reference-analysis.md) | What we adopt, adapt and reject from each reference image, and what changes from today's UI |
| [02-foundations.md](02-foundations.md) | Colour, type, spacing, motion tokens as CSS variables; measured contrast; icon inventory |
| [03-layout-and-navigation.md](03-layout-and-navigation.md) | Window shell, breakpoints, navigation, phone layout, old-to-new mapping of every field |
| [04-components.md](04-components.md) | Every shared component: anatomy, sizes, states, keyboard, screen reader |
| [05-screens.md](05-screens.md) | Each screen: wireframes, field order, data path, format, wording, states; "Needs new data" |
| [06-accessibility-and-testing.md](06-accessibility-and-testing.md) | WCAG requirements, acceptance criteria (UI-###), e2e changes, screenshot list |
| [07-web.md](07-web.md) | What differs in a browser: the sign-in to the server, "Server not reachable", wording, keys and Back |

## Principles

1. **Answer first.** Overview says whether the internet works before it shows any detail.
2. **Read-only by construction.** Router settings are text. No switch, picker, edit field or disabled control ever stands for a router setting.
3. **Say what is not known.** "Not reported", "Off" and an empty list are three different things and always read differently.
4. **Old data looks old.** Values from a lost or paused session stay on screen, with their time and a banner.
5. **Quiet surface.** No cards. Hairlines, alignment and type weight do the grouping. Colour means status or "this is the current item".
6. **Colour is never alone.** Each status has a word next to it.

## How to use it

1. Build tokens (02), then the shell for both desktop and phone (03), then components (04), then screens in this order: Connection, Overview, Clients, Deco units, the rest.
2. Data paths are written `snap.field`, matching `UiSnapshot` in `desktop/src/lib/types.ts`. `login.*` is `SavedLogin` in `desktop/src/lib/mesh.ts`, `found[].*` is `FoundUnit`.
3. Views read the connection state from the state function only, so that every state can be tested with a fixture (03, "Connection contract").
4. If this spec and `CLAUDE.md` disagree, `CLAUDE.md` wins. Report the conflict. It already reflects the confirmed decisions below.
5. Pixel values are CSS pixels. Root font size is 16px. Write text sizes in `rem`, so that they can follow the system's text size.
6. Sizes are for a mouse unless they say touch. [03, Touch](03-layout-and-navigation.md#touch) gives the touch sizes. What differs per operating system is in [`docs/platforms.md`](../../platforms.md).

## Hard limits for the implementer

- The app calls only the ten commands that `CLAUDE.md` lists in rule 5. Three of them, pause session, resume session and trust new host key, came with the rewrite (decision 4). In a browser it also signs in to and out of the server ([07](07-web.md)).
- No password is ever displayed, returned to the UI, or mentioned as "hidden". There is no Wi-Fi password row.
- Strict CSP stays: fonts, icons and images are bundled. Icons are inline SVG.
- Formatting follows `app/MECHANICS.md` and `desktop/src/lib/format.ts`: kbps, Mbps, Gbps with a divisor of 1000.

## Confirmed decisions

| # | Subject | Decision |
|---|---|---|
| 1 | Public IP address | Always shown in full. There is no Show or Hide control. |
| 2 | Speed test format | The live-rate format, `rateLabel`: `942 Mbps`. Zero stays "--". This replaces the earlier two-decimal rule. |
| 3 | Clients screen | A list with a detail pane. All 7 sort keys stay, in a "Sort by" menu. |
| 4 | New commands | Pause session, resume session and trust new host key are allowed, with the connection rewrite. None of them writes a router setting. |
| 5 | Network screen | Split into Internet and Local network, giving 10 destinations. |
| 6 | Big Download and Upload figures | The main Deco's own reading, `down_kbps` and `up_kbps` of the unit with `main` true. The label says so. |
