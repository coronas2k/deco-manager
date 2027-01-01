# 02. Foundations

All values here are final choices for our app. The [mock app](mockup.html) uses the same colours.

## Where tokens live

- Solid UI generates `solid-ui.css`. Do not edit it. Put the overrides below in `index.css`, after that import.
- Light values go in `:root`, dark values in `.dark`. Extra tokens are exposed to Tailwind with `@theme inline` (example at the end of this section).
- `<html>` always carries exactly one class, `light` or `dark`. "System" resolves to one of them and follows `prefers-color-scheme` changes live. Also set `color-scheme` to the same value so native selects and scrollbars match.
- In Solid UI `--accent` is the **neutral** hover and selection fill. It is not the brand accent. The brand accent has its own `--brand*` tokens.

## Colour tokens

### Solid UI variables

| Variable | Light | Dark | Use |
|---|---|---|---|
| `--background` | #FFFFFF | #0E0F11 | Page |
| `--foreground` | #13161B | #F4F5F6 | Main text |
| `--popover` | #FFFFFF | #1A1B1E | Combobox list, menu, tooltip, dialog |
| `--primary` | #00758A | #1BCFEB | Primary button |
| `--primary-foreground` | #FFFFFF | #062A31 | Text on primary button |
| `--secondary` | #EEF0F2 | #222427 | Secondary button, badge fill |
| `--muted` | #F3F4F6 | #1A1B1E | Skeleton, code block |
| `--muted-foreground` | #5A6068 | #A6A9B0 | Secondary text, icons |
| `--accent` | #EEF0F2 | #222427 | Hover and selected fill, segmented track |
| `--destructive` | #B3191F | #FF7B75 | Error text, icon, offline internet |
| `--border` | #DFE1E4 | #2D2F33 | Hairlines (decorative) |
| `--input` | #858B94 | #6F747C | Outline of inputs and selects |
| `--ring` | #00758A | #1BCFEB | Focus ring |
| `--sidebar` | #FFFFFF | #0E0F11 | Sidebar |
| `--sidebar-accent` | #EEF0F2 | #222427 | Hover and selected nav item |
| `--sidebar-border` | #DFE1E4 | #2D2F33 | Sidebar edge |

`--card`, `--card-foreground`, `--popover-foreground`, `--secondary-foreground`, `--accent-foreground`, `--sidebar-foreground`, `--sidebar-accent-foreground` equal `--foreground` or `--background` as their name suggests. `--sidebar-primary` = `--primary`, `--sidebar-ring` = `--ring`. `--chart-1` to `--chart-5` are unused: leave the generated values.

### Added variables

| Variable | Light | Dark | Use |
|---|---|---|---|
| `--primary-hover` | #006275 | #5ADDF2 | Primary button hover and pressed |
| `--brand` | #1BCFEB | #1BCFEB | Brand mark only on light; accent on dark |
| `--brand-foreground` | #062A31 | #062A31 | Glyph on brand |
| `--brand-text` | #006778 | #1BCFEB | Links and text buttons |
| `--nav-marker` | #00758A | #1BCFEB | 3px bar on selected item, outline of selected segment |
| `--ok` | #0B6B31 | #3BDC73 | Good |
| `--ok-surface` | #E9F6ED | #0F2718 | Good badge fill |
| `--warn` | #8A4B00 | #F5B642 | Attention |
| `--warn-surface` | #FFF4E0 | #2B200B | Attention banner and badge fill |
| `--danger-surface` | #FDECEC | #2F1516 | Error banner fill |
| `--info-surface` | #E6F8FB | #0A2A31 | Information banner fill |
| `--idle` | #767C85 | #81868F | Offline or unknown dot |
| `--map-line` | #767C85 | #81868F | Map connectors and node outline |
| `--segment-thumb` | #FFFFFF | #44474D | Selected segment fill; goes with the segmented control of the earlier design |
| `--flow-past` (*planned*) | #4594A3 | #17899A | Connectors, bars and Deco outlines while the data is not live |
| `--branch` (*planned*) | #A9B0B9 | #59616B | Thin lines from a Deco to its devices. Decorative |

The `--sidebar*` tokens have no use in the design of 2027-01-01. Remove them from `index.css` and from the table below in the commit that removes the sidebar. `contrast.test.ts` compares the two.

### Using the accent

The owner likes the teal and wants it to stay visible in every state. It marks the live flow and the place where the user is:

| Use | Light | Dark |
|---|---|---|
| Connectors, traffic bars, outline and icon of a Deco | `--primary` #00758A | #1BCFEB |
| The same while the data is not live | `--flow-past` #4594A3 | #17899A |
| Fill of a Deco box, of the current menu item and of a filter in use | `--info-surface` #E6F8FB | #0A2A31 |
| Text of the current menu item and of a filter in use, unread count, text links | `--brand-text` #006778 | #1BCFEB |
| Primary button, a switch that is on, selected segment | `--primary`, white text | #1BCFEB, dark text |
| Focus ring | `--ring` #00758A | #1BCFEB |

Old data is never drawn in grey alone: it keeps the softer teal, grey numbers and the strip with its time.

Never put #1BCFEB text, icons or thin lines on a light surface: it measures 1.88:1 on white. Never put white text on #1BCFEB.

### Status colours

| Meaning | Token | Always paired with |
|---|---|---|
| Good, online, connected | `--ok` | "Online", "Connected" |
| Needs attention | `--warn` | "Update available", "Out of date", "Paused" |
| Failed, offline internet | `--destructive` | "Offline", "Failed" |
| Offline client or unit, unknown, signed out | `--idle` | "Offline", "Not reported" |

An offline **device** is normal and uses `--idle`. An offline **Deco** uses `--warn`. An offline **internet** link uses `--destructive`.

### Measured contrast

Computed with the WCAG 2.x formula from the hex values above. Text needs 4.5:1. Icons, dots, control outlines, focus rings and map lines need 3:1.

| Foreground | On | Light | Dark | Needs |
|---|---|---|---|---|
| `--foreground` | `--background` | 18.13 | 17.57 | 4.5 |
| `--foreground` | `--muted` | 16.47 | 15.78 | 4.5 |
| `--foreground` | `--accent` | 15.87 | 14.25 | 4.5 |
| `--muted-foreground` | `--background` | 6.35 | 8.15 | 4.5 |
| `--muted-foreground` | `--muted` | 5.77 | 7.32 | 4.5 |
| `--muted-foreground` | `--accent` | 5.56 | 6.61 | 4.5 |
| `--brand-text` | `--background` | 6.54 | 10.20 | 4.5 |
| `--brand-text` | `--muted` | 5.94 | 9.16 | 4.5 |
| `--brand-text` | `--accent` | 5.72 | 8.28 | 4.5 |
| `--brand-text` | `--info-surface` | 5.97 | 8.05 | 4.5 |
| `--ok` | `--background` | 6.64 | 10.66 | 4.5 |
| `--ok` | `--muted` | 6.04 | 9.57 | 4.5 |
| `--ok` | `--accent` | 5.81 | 8.65 | 4.5 |
| `--ok` | `--ok-surface` | 5.97 | 8.82 | 4.5 |
| `--warn` | `--background` | 6.80 | 10.64 | 4.5 |
| `--warn` | `--muted` | 6.18 | 9.56 | 4.5 |
| `--warn` | `--accent` | 5.95 | 8.63 | 4.5 |
| `--warn` | `--warn-surface` | 6.24 | 8.87 | 4.5 |
| `--destructive` | `--background` | 6.83 | 7.62 | 4.5 |
| `--destructive` | `--muted` | 6.20 | 6.84 | 4.5 |
| `--destructive` | `--accent` | 5.98 | 6.18 | 4.5 |
| `--destructive` | `--danger-surface` | 5.98 | 6.73 | 4.5 |
| `--primary-foreground` | `--primary` | 5.37 | 8.08 | 4.5 |
| `--primary-foreground` | `--primary-hover` | 6.99 | 9.44 | 4.5 |
| `--brand-foreground` | `--brand` | 8.08 | 8.08 | 4.5 |
| `--sidebar-accent-foreground` | `--sidebar-accent` | 15.87 | 14.25 | 4.5 |
| `--sidebar-foreground` | `--sidebar` | 18.13 | 17.57 | 4.5 |
| `--foreground` | `--info-surface` | 16.56 | 13.86 | 4.5 |
| `--foreground` | `--ok-surface` | 16.29 | 14.53 | 4.5 |
| `--foreground` | `--warn-surface` | 16.64 | 14.64 | 4.5 |
| `--foreground` | `--danger-surface` | 15.87 | 15.52 | 4.5 |
| `--muted-foreground` | `--info-surface` | 5.80 | 6.43 | 4.5 |
| `--muted-foreground` | `--warn-surface` | 5.83 | 6.79 | 4.5 |
| `--muted-foreground` | `--danger-surface` | 5.56 | 7.20 | 4.5 |
| `--foreground` | `--segment-thumb` | 18.13 | 8.53 | 4.5 |
| `--brand-text` | `--warn-surface` | 6.00 | 8.50 | 4.5 |
| `--brand-text` | `--danger-surface` | 5.73 | 9.01 | 4.5 |
| `--brand-text` | `--popover` | 6.54 | 9.16 | 4.5 |
| `--ring` | `--background` | 5.37 | 10.20 | 3 |
| `--ring` | `--muted` | 4.88 | 9.16 | 3 |
| `--ring` | `--accent` | 4.70 | 8.28 | 3 |
| `--ring` | `--sidebar` | 5.37 | 10.20 | 3 |
| `--input` | `--background` | 3.43 | 4.08 | 3 |
| `--ok` | `--background` | 6.64 | 10.66 | 3 |
| `--warn` | `--background` | 6.80 | 10.64 | 3 |
| `--destructive` | `--background` | 6.83 | 7.62 | 3 |
| `--idle` | `--background` | 4.21 | 5.24 | 3 |
| `--idle` | `--accent` | 3.68 | 4.25 | 3 |
| `--idle` | `--sidebar` | 4.21 | 5.24 | 3 |
| `--map-line` | `--background` | 4.21 | 5.24 | 3 |
| `--nav-marker` | `--sidebar-accent` | 4.70 | 8.28 | 3 |
| `--muted-foreground` | `--segment-thumb` | 6.35 | 3.96 | 3 |
| `--input` | `--warn-surface` | 3.15 | 3.40 | 3 |
| `--input` | `--danger-surface` | 3.01 | 3.60 | 3 |
| `--input` | `--info-surface` | 3.14 | 3.22 | 3 |
| `--input` | `--popover` | 3.43 | 3.66 | 3 |
| `--ring` | `--warn-surface` | 4.93 | 8.50 | 3 |
| `--ring` | `--danger-surface` | 4.70 | 9.01 | 3 |
| `--ring` | `--info-surface` | 4.90 | 8.05 | 3 |
| `--ring` | `--popover` | 5.37 | 9.16 | 3 |
| `--nav-marker` | `--accent` | 4.70 | 8.28 | 3 |

Planned, for the two new tokens. Move these rows into the table above, in its form, in the commit that adds the tokens:

| Foreground and surface | Light | Dark | Needs |
|---|---|---|---|
| `--primary` on `--info-surface` | 4.90 | 8.05 | 3 |
| `--flow-past` on `--background` | 3.49 | 4.64 | 3 |
| `--flow-past` on `--info-surface` | 3.19 | 3.66 | 3 |
| `--warn` on `--background` (offline Deco) | 6.80 | 10.64 | 3 |

69 pairs were checked in each theme. The 8 not listed repeat a surface with the same or a neighbouring colour (`--sidebar`, `--card`, `--secondary`, `--popover`) and pass. Lowest text ratio: 5.37:1.

`--border` is decorative (1.31:1 light, 1.43:1 dark) and so is `--branch` (2.19:1, 3.06:1). They may only separate or accompany what position already says. Anything the user must see to operate a control uses `--input` or `--ring`.

### CSS skeleton

```css
@custom-variant dark (&:is(.dark *));

:root {
  --radius: 0.625rem;
  --brand: #1bcfeb;
  --brand-text: #006778;
  /* …all light values from the tables above */
}
.dark {
  --brand-text: #1bcfeb;
  /* …all dark values */
}
@theme inline {
  --color-brand: var(--brand);
  --color-brand-foreground: var(--brand-foreground);
  --color-brand-text: var(--brand-text);
  --color-nav-marker: var(--nav-marker);
  --color-ok: var(--ok);
  --color-ok-surface: var(--ok-surface);
  --color-warn: var(--warn);
  --color-warn-surface: var(--warn-surface);
  --color-danger-surface: var(--danger-surface);
  --color-info-surface: var(--info-surface);
  --color-idle: var(--idle);
  --color-map-line: var(--map-line);
  --color-segment-thumb: var(--segment-thumb);
}
@theme {
  --breakpoint-pane: 56.25rem; /* 900px */
  --breakpoint-wide: 75rem;    /* 1200px */
}
```

## Typography

- Family: `"Geist Variable", system-ui, "Segoe UI", "Noto Sans", sans-serif`, from the bundled `@fontsource-variable/geist`. It has no Arabic, Hebrew or CJK glyphs, so such names use the system font. That is expected.
- Monospace is used only for SSH fingerprints and the log: `"Geist Mono Variable", ui-monospace, monospace`, from the bundled `@fontsource-variable/geist-mono` (*planned*: a new package, a font file and no code, version 6.0.2 like `geist`). Without it every system shows another font, and a Linux without a code font shows a narrow CJK one.
- Digits are `tabular-nums` everywhere, so that addresses and times stay easy to read and compare: proportional, `192.168.68.1` in Geist looks like `192168.681`.
- Never use all capitals for labels.

Seven sizes, each with one job. They are theme variables in `src/index.css`, so the Tailwind class has the name of the role: `text-body`. Do not write a size in a component, and add a new role to `cn` in `src/lib/utils.ts` too.

| Role | Size / line | On phones | Weight | Use |
|---|---|---|---|---|
| title | 22 / 28 | same | 600 | Title of a page without a menu |
| heading | 20 / 28 | same | 600, figures 500 | Headline of Network, title of every other page, Download and Upload |
| subheading | 17 / 24 | same | 600 | Name in a panel |
| name | 15 / 20 | 16 / 22 | 600 | Name of a Deco, section heading in Settings, app name |
| body | 14 / 20 | 15 / 22 | 400, 500 for names, buttons and menu, 600 for strong words | Default: rows, tables, fields, every sentence |
| caption | 13 / 18 | same | 400, 500 on connectors | Second lines, labels of figures, table headers |
| code | 12 / 19 | same | 400 | Log and fingerprints, always in monospace, whose letters are wider |

- A heading is always larger than the rows below it, and bolder than their labels.
- "On phones" means the phone layout with `pointer: coarse`. Tablets keep the normal sizes.
- title, heading and subheading use a letter-spacing of -0.015em. Nothing else does. Text in a field is 16px on every touch screen, because iOS zooms the page for anything smaller.
- Nothing is smaller than 13px, except the role code.
- Sentences are at most `max-w-prose` (65ch) wide. Headings use `text-wrap: balance`, paragraphs `pretty`.

## Spacing

4px base.

| Use | Computer | Phone |
|---|---|---|
| Page side padding | 28 | 16 |
| Page top / bottom padding | 24 / 32 | 6 / 24 |
| Headline to flow | 30 | 16 |
| Between sections of Settings | 30 | 30 |
| Between the columns of Settings | 56 | one column |
| Label to value, minimum gap | 16 | 16 |
| Icon to text | 10 to 12 | 10 |
| Panel padding | 22 24 | 16 |

## Radius, border, elevation

| Item | Value |
|---|---|
| `--radius` | 0.625rem (10px); Solid UI derives sm 6, md 8, lg 10, xl 14 |
| Buttons, inputs, entries of a menu | 8px (`rounded-md`) |
| Items of the main menu and of the list of sections, pills, Highlight, rows of the tree | 7px |
| Node boxes, notes, questions, menus, strip on phones | 10px (`rounded-lg`) |
| Find | 12px |
| Sheet on phones, upper corners | 18px (`rounded-t-2xl`) |
| Dots, switches | full |
| Hairline | 1px solid `--border` |
| Control outline | 1px solid `--input` |
| Elevation 0 | everything on the page: no shadow |
| Elevation 1 (combobox list, menu, tooltip, Find, a panel over the content) | 1px `--border` plus `0 8px 24px rgb(0 0 0 / 0.14)` light, `0 8px 24px rgb(0 0 0 / 0.5)` dark |
| Dialog backdrop | `rgb(0 0 0 / 0.4)` light, `rgb(0 0 0 / 0.6)` dark |

## Focus

`outline: 2px solid var(--ring); outline-offset: 2px`, on `:focus-visible` only. Inside clipped lists use `outline-offset: -2px`. Replace Solid UI's `ring-ring/50`: at half opacity the contrast is no longer the measured value.

## Motion

| Token | Value | Use |
|---|---|---|
| `--dur-fast` | 120ms ease-out | Hover and pressed fill |
| `--dur-base` | 180ms ease-out | Thumb of a switch, Find, menus |
| `--dur-bar` (*planned*) | 500ms ease-out | Length of a traffic bar after a refresh |
| Refresh icon | 800ms linear, one turn repeated while refreshing | Header |
| Skeleton | `animate-pulse`, 2s | First load |

- Numbers do not count up. Rows do not animate when they re-sort. Connectors do not move: no dots or dashes run along them, because a speed every 30 s is not a live stream.
- With `prefers-reduced-motion: reduce`: all durations 0ms, skeleton static, refresh icon static. The word "Refreshing" already carries the state.
- With `forced-colors: active` (Windows high contrast): selected items keep a 3px `Highlight` bar, dots get a 1px `CanvasText` outline.

## Icon inventory

Use the `@lucide/solid` package (the Solid 2 one; `lucide-solid` is for Solid 1). It renders inline SVG, so the strict CSP holds. One file, `icons.tsx`, re-exports the icons under the names below; screens import from there only. Draw a shape by hand only if Lucide has no fitting one. Stroke 1.75, `currentColor`, `aria-hidden="true"`. Rendered at 17px in rows, buttons and the strip, 19px in the boxes of Internet and Router, 26px for a Deco in its box.

| Name | Purpose |
|---|---|
| `DecoIcon(model)` | Deco in the flow (C-08). Drawn by hand: Lucide has nothing like it |
| `IconNetwork`, `IconDevices`, `IconSettings`, `IconMessages` | The menu, on phones only (network, monitor-smartphone, settings, bell), 21px |
| `IconInternet` | Internet in the flow (globe) |
| `IconRouter` | The router of an access point (router) |
| `IconRefresh` | Refresh data |
| `IconPause` | Pause the session |
| `IconSearch`, `IconClose` | Find; close a panel or Find |
| `IconChevronDown` | Address list; a filter that is not in use, 14px |
| `IconChevronRight` | Ends a row that opens a page |
| `IconBack` | Back (arrow) |
| `IconSort` | The pill Sort on phones (arrow-up-down), 15px |
| `IconSortUp`, `IconSortDown` | The sorted column of Devices (arrows), 14px |
| `IconCopy`, `IconCheck` | Copy, copied; `IconCheck` also marks a choice in a menu, 16px |
| `IconEye`, `IconEyeOff` | Show and hide the typed password |
| `IconWarning`, `IconError`, `IconInfo` | Strip and notes (triangle, octagon, circle i) |
| `IconLock` | Locked and changed-identity states |
| `IconPhone`, `IconTablet`, `IconLaptop`, `IconComputer`, `IconPrinter`, `IconTv`, `IconGame`, `IconWatch`, `IconIot`, `IconDevice` | Client type; `IconDevice` for unknown. In the tree, in Devices and in Find |

Type to icon: `phone` IconPhone; `tablet` IconTablet; `laptop` IconLaptop; `pc`, `desktop`, `computer` IconComputer; `printer` IconPrinter; `tv`, `smarttv`, `entertainment` IconTv; `game`, `gameconsole`, `console` IconGame; `watch`, `wearable` IconWatch; `iot`, `iotdevice` IconIot; anything else IconDevice. These match the cases in `kindLabel`.
