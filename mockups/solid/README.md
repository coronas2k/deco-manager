# Flow as a mock app

The reference for the design since 2027-01-01, as a working page built with SolidJS 2 and Solid UI. Where it differs from `../flow.html`, which it started from, this one counts. It uses made-up data, contacts no router and is not part of the app.

| Purpose | Command, in this folder |
|---|---|
| Work on it | `npm ci`, then `npm run dev` |
| Check types and build | `npm run build` |
| Build `../flow-app.html`, one file that opens without a server | `npm run single` |
| Then bring the copy of the specification up to date | `cp ../flow-app.html ../../docs/specifications/ui/mockup.html` |

- `src/components/ui/` holds Solid UI components with the looks of `docs/specifications/ui/04-components.md`. `src/flow.css` holds the layout that no component covers.
- The dark bar at the bottom belongs to the mockup: it chooses a state and the appearance.
- The address takes `#state=`, `screen=`, `sel=`, `theme=` and `bare=true` (no bar), as in `flow.html`.
