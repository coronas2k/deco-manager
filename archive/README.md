# Archived app (first version)

The original read-only macOS app: Tauri 2, React and Chakra UI, with a Rust core. It is kept as a working reference for the cross-platform rewrite.

- `crates/pydeco/`: router protocol crate (MIT, port of [`mthsg/pydeco`](https://github.com/mthsg/pydeco)).
- `app/`: payload parsing, formatting and the background worker. `API.md` and `MECHANICS.md` hold the protocol and formatting notes.
- `desktop/`: the Tauri shell, the React screens and the Playwright tests.

The three folders were moved together, so their links to each other still work. Documents inside them were not edited: read any path they mention as relative to this folder.

Frozen: no new features here. The raw router replies and expected snapshot in `desktop/e2e/fixtures/` are the reference results for the rewrite.
