# Flow as a mock app

The reference for the design since 2027-01-01, as a working page built with SolidJS 2 and Solid UI. It uses made-up data, contacts no router and is not part of the app.

| Purpose | Command, in this folder |
|---|---|
| Work on it | `npm ci`, then `npm run dev` |
| Check types and build | `npm run build` |
| Build `docs/specifications/ui/mockup.html`, one file that opens without a server | `npm run single` |

- `src/components/ui/` holds Solid UI components with the looks of `docs/specifications/ui/04-components.md`. `src/flow.css` holds the layout that no component covers.
- The dark bar at the bottom belongs to the mockup: it chooses a state and the appearance.
- The address takes `#state=`, `screen=`, `sel=`, `theme=` and `bare=true` (no bar).
