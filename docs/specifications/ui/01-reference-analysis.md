# 01. Reference analysis

Nine reference images were viewed: desktop at 1440x900 and phone at 412x915 (2x). Sizes and colours below were measured from pixels, so they are approximate. They informed our values; they are not our tokens. Ours are in [02](02-foundations.md).

## What each reference view does well

| Reference view | What works | Adopt | Adapt | Reject |
|---|---|---|---|---|
| Desktop overview (light and dark) | One sentence answers "is it working?". Two large figures. Mesh drawn as a line of nodes with client counts. Online clients on the right. | Verdict, figures, map, clients: in that order | Figures 36px (44px wide) instead of about 48px. Our window is 640px high. Link caption on the map shows link level, not "Ethernet" (no such data) | Rates in KB/s. Live line about pending changes |
| Desktop clients | List of about 416px plus detail of about 576px. Selection keeps the list in view. Offline group collapses. | Split view, groups, selected row fill | List narrows to 340 and 312px. The unit filter and all sort keys are available | Edit name, Reserve, access toggles, preferred-unit pickers. Signal bars per client (no data) |
| Desktop Wi-Fi settings | Single column of about 704px, label left, value right, hairlines, no boxes | Column width and row pattern | 44px rows instead of about 56px | Toggles, password rows |
| Sidebar (all desktop views) | Neutral grey selection, two levels, pinned footer with appearance and sign out | Neutral selection, section labels, pinned footer | 208px compact, 240px wide (reference about 256px). A 3px accent bar is added so selection does not depend on a faint fill | Collapsible shortcut group: 10 items need none |
| Top status line | Connection state always visible, with an action to free the session for the phone | Both ideas | Merged with the page title in one 56px bar to save height | Separate 28px strip, "changes on" state |
| Masked public address | Address hidden with an eye control: safe screenshots | No | The user chose to always show it (README, decision 1) | None |
| Phone overview, clients, "more" | Same content in one column, bottom tabs, sub-pages with Back | One column, bottom bar with three tabs, Back | Our tokens and touch sizes, see [03](03-layout-and-navigation.md#phone-layout) | None |

## Measured from the reference (approximate)

| Item | Light | Dark | Our token |
|---|---|---|---|
| Page | #FFFFFF | #0D0D0F | `--background` #FFFFFF / #0E0F11 |
| Selected or filled surface | #EFF0F2 | #222325 | `--accent` #EEF0F2 / #222427 |
| Hairline | #DEE0E2 | #2D2E30 | `--border` #DFE1E4 / #2D2F33 |
| Main text | #13161B | #F5F5F5 | `--foreground` #13161B / #F4F5F6 |
| Secondary text | #5C6167 | #A4A4AB | `--muted-foreground` #5A6068 / #A6A9B0 |
| Accent text | #006878 | #35BFD1 | `--brand-text` #006778 / #1BCFEB |
