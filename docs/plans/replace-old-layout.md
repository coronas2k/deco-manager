# Plan: replace the old layout and retire it

Status: proposed on 2027-01-01. Step 0 is done. The last step deletes this file.

**Goal.** The app shows the design of [`docs/specifications/ui/`](../specifications/ui/README.md): four pages, the flow, panels and Find. The sidebar, the ten screens and everything that only they use are gone.

**Not part of it.** No change in Rust, in the commands, in the settings that can be changed, or in when the app signs in. A wish that needs one of these becomes its own task.

## How

1. **Fence the old layout off first.** It moves into one folder, `src/old/`. New code never imports from it. Retiring it then means deleting a folder, not searching for leftovers.
2. **Choose the layout when building.** `DECO_LAYOUT=new` builds and tests the new one into the same `dist/`. Without it, everything stays as it is. Nobody using the app can switch, and a build contains only one layout.
3. **One branch, `feat/flow-layout`**, with a commit or more for each step, pushed as they are done (the owner's decision, 2027-01-01). `main` keeps the old layout until the branch is merged by a pull request.

| Part | Steps | The branch afterwards |
|---|---|---|
| A. Build | 0 to 9 | shows the old layout; the new one is complete and tested |
| B. Switch | 10 | shows the new layout; going back is one line |
| C. Retire | 11 | has only the new layout |

Between B and C the owner uses the new layout on the real Deco.

Each commit builds and passes the tests of both layouts. CI runs only for pull requests and `main`, so the checks of `CLAUDE.md` run by hand before each push until there is a pull request. The mock app in `mockups/solid/` is the source for looks and markup. It has made-up data and a state of its own, so its components are copied and connected to the real session, and its `state.ts` and `data.ts` are not used.

## What replaces what

| Old screen | New place |
|---|---|
| Overview | Network: headline, Download and Upload, the flow |
| Clients: list, search, filters, sorting | Devices: table with sorting and four filters. Search is Find |
| Clients: detail | Panel of a device |
| Deco units: one Deco | Panel of a Deco |
| Deco units: All Decos | Settings, Decos |
| Wi-Fi, Internet, Local network, Security | Settings, the sections of the same names. Long tables and lists become list pages |
| Messages | Messages |
| Connection: signing in, and every state that needs an answer | Pages without a menu |
| Connection: while connected | Connection panel |
| Connection: call log | Settings, Log; a page of its own where there is no menu |
| About | About Deco, opened from Settings |
| "More" on phones | gone: four items fit |

Compared field by field on 2027-01-01: every field of `UiSnapshot`, `UiUnit` and `UiClient` has a place in the specification, except `firmware_list` with its flag `firmware_reported`, which the app never reads from a Deco, and `client_filter`, which no screen shows today either.

## Steps

### A. Build

**0. Commit the design.** The specification, the mock app, and the changes in `CLAUDE.md` and `vite.config.ts` that wait in this worktree. Tailwind's search for class names is limited to `src/`, because it would also read `mockups/`. Done on 2027-01-01.

**1. Fence off the old layout.** No visible change.
- Move `src/screens/`, `src/components/`, `src/index.css`, `src/clients-state.ts` and `src/lib/nav.ts` to `src/old/`.
- Split `src/state.ts`. What belongs to the session goes to `src/session.ts`: snapshot, login, refreshing, leaving and returning, connecting, settings, appearance. What belongs to the screens goes to `src/old/navigation.ts`. The session reports "signed in" and "state changed"; the layout decides where to go and what gets the focus.
- `src/main.tsx` loads one of the two layouts, each with its own CSS.
- CI runs the job `interface` once per layout.
- *Done when* all present tests pass and none of the 51 reference images changes.

**2. Foundations and Solid UI.** Tokens, type and the variants `phone`, `tablet` and `hit` from the mock app; `@fontsource-variable/geist-mono` 6.0.2; the Solid UI components that the specification names in 04, as restyled in the mock app.
- `phone` also applies under 480px height. The mock app does not do that.
- *Done when* the contrast test covers the new tokens and a test page with every component has no violation of the content security policy in Chromium and WebKit.

**3. Rules without a screen**, in `src/lib/`, each with unit tests: headline; Columns or Tree and the tracks of the connectors; groups, order and the 8 busiest devices; sorting, filters and their counts; the rows of Settings for a router and for an access point; Find; the order of Back.
- Extend the present functions (`mesh.ts`, `units.ts`, `mode.ts`, `information.ts`, `format.ts`) where they fit.
- *Done when* the cases of 06, "Tests to add", marked *unit* pass, including 200 devices on 10 Decos.

**4. Shell and connection.** Page bar, menu, strips, pages without a menu, Connection panel, Log, About Deco. First, because every other page depends on the states.
- *Done when* each state from a fixture shows the right page, and the tests of `connection.spec.ts` on attempts, blank passwords, leaving and returning pass with the same expectations as before. Only how they find a control may change.

**5. Network.** Columns, Tree, Highlight, panels of a device and a Deco. *Done when* UI-101 to UI-119 and UI-201 to UI-212 pass, and a refresh keeps order, focus, scroll position and panel.

**6. Devices.** Table, sorting, filters, the list on phones. *Done when* UI-230 to UI-243 pass with 61 and 200 devices.

**7. Settings and Messages.** Sections, switches, questions, list pages.
- New behaviour: a switch moves only when the Deco reports the new value (C-23). Today it moves with the press.
- *Done when* the tests of `settings.spec.ts` on one send per press, an unclear result and blocked switches pass, and no control for any other setting exists (UI-012).

**8. Find, keys and Back.** Ctrl+F and Ctrl+1 to Ctrl+4 in the apps, none in a browser; Back on Android and in a narrow browser, in the order of 03.

**9. Check the whole.**
- Show the owner the parts that the mock app does not draw (05, "Not drawn yet").
- A test that puts a distinct text into every field of the snapshot and finds each one in the new layout.
- Accessibility, sizes and touch targets as in 06, from 320px up; the reference images of 06 and 07, made in the Playwright image.
- The web version: `web.spec.ts` and `server.e2e.ts` with the new pages; CI runs the job `server` once per layout.
- Compare the size of `dist/` with the old layout and report it.

### B. Switch

**10. Make the new layout the default.** In the same commit: `README.md` (table of screens, shortcuts, "ten screens"), `CLAUDE.md` (layout table, commands, "Clients screen" in rule 5), `docs/platforms.md` (navigation, WEB-02), and the *planned* marks in the specification.

Then the owner tries it on the real Deco, first the web version, then an app:

- [ ] Signing in, Pause, Resume, Disconnect
- [ ] Devices, Decos, speeds and addresses agree with the TP-Link Deco app
- [ ] The sections of an access point are right
- [ ] Night mode off and on with the new switch
- [ ] A real phone: touch, keyboard on the sign-in page, turning it, Back

A wrong value or a broken sign-in means going back to the old default until it is fixed. Updating the running web server is a step of its own and needs the owner's word.

### C. Retire

**11. Delete the old layout.** Only after the owner has confirmed the list above.

| Delete | Size on 2027-01-01 |
|---|---|
| `src/old/`: 10 screens, 23 components, 4 Solid UI files, CSS, navigation, state of Clients | about 4,500 lines of screens, components and CSS |
| The old browser tests and `e2e/pages.ts` in its old form | 7 files are rewritten in A: `app`, `clients`, `information`, `connection`, `settings`, `access-point`, `accessibility` |
| The old reference images | 51 |
| `DECO_LAYOUT`, in `vite.config.ts`, `src/main.tsx`, the Playwright configurations and CI | |
| Functions in `src/lib/` that nothing uses any more, with their tests | probably `overview.ts`, and parts of `clients.ts`, `units.ts` and `format.ts` |
| This file | |

*Done when*:
- `grep -rn "src/old\|~/old\|DECO_LAYOUT\|sidebar\|nav-marker\|segment-thumb" src e2e .github vite.config.ts` finds nothing
- a search for unused exports in `src/` finds nothing that only the old layout needed
- no document speaks of ten screens, a sidebar or *planned* for this design
- every command in `CLAUDE.md` passes on the final code, and CI is green on all systems

The mock app stays: it is the reference of the specification.

## Risks

| Risk | What keeps it small |
|---|---|
| Splitting `state.ts` causes a second password attempt | Step 1 changes no behaviour; the tests on attempts run unchanged against both layouts and against the real server with the simulated router |
| Menus, Find and sheets fail on the oldest systems (iOS 16.4, macOS 13.3, WebKitGTK 2.40). The library uses `popover` and has a fallback for systems without it | Test the fallback in step 2 by removing `showPopover`. A real old system is not available here, so this stays named as untried |
| Solid UI's base library is a beta | The exact version is pinned, and the components are our own copies |
| The two layouts drift apart while both exist | No new features in the old layout; only repairs, and those in both |
| Many new reference images make the review hard | They come in one commit of their own |
