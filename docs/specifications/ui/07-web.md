# 07. In a browser

The web version is the desktop app in a browser: the same pages from the same source, with the same layout, menu, order and wording, no more and no less. On a small page it looks like the phone app. An address that is opened leads straight to them; there is no sign-in to the server.

This file lists every difference. Each one is there only because the app's own way would be untrue or would not work in a browser. Do not add others. The rules behind it are WEB-01 to WEB-32 in [`docs/platforms.md`](../../platforms.md#web).

## Where the login is kept

The apps keep the login in the device's secure storage. Here the server keeps it, in memory only.

| Text on the sign-in page and in the Connection panel | In the apps | In a browser |
|---|---|---|
| Help, with a known login | "Saved on this device. Leave the password blank to use it." | "Kept on the server. Leave the password blank to use it." |
| Help, without one | "Used only to sign in. Stored in this device's secure storage." | "Used only to sign in. Kept in the server's memory, never saved." |
| Question before forgetting | "The address, email and password are removed from this device. …" | "The address, email and password are removed from the server. …" |

## Server not reachable

Without this state, old data would look current. It comes before every other one. The page tries again by itself every few seconds and causes no password attempt.

| Where | What |
|---|---|
| Page bar | warn, "Server not reachable", with the time of the data. Pause and Refresh are gone |
| With data | The pages, not live, and a warn strip: "Server not reachable". "This page tries again by itself. Showing data from {time}." No button |
| Without data | A page without a menu: "Server not reachable". "This page tries again by itself. Nothing was read from your Deco yet." |
| Connection panel | Last update, Auto-refresh and Log only: nobody knows the rest, and no button would work |

## Keys and Back

- No keyboard shortcuts, and none in the tooltips or in the field of Find: Ctrl+R, F5, Ctrl+F and Ctrl+1 belong to the browser. Find opens from its field.
- On a narrow page the browser's Back does what Android's Back does (03): it closes a menu, Find, a question, a panel or a page with a Back button. From Network it leaves the page. Forward does nothing. The history holds exactly one entry for each step, also when one thing closes and another opens at once, as when Find leads to a device.

## Several pages

Several pages can be open, on several devices. A step on one of them changes all: each shows the state of the server, not its own. Nothing on the screen says so. Appearance and automatic refresh are kept in each browser. The filters and the order of Devices belong to each page.

## Acceptance criteria

UI-1001 to UI-1003 were about the sign-in to the server, which the owner removed on 2026-12-31.

| ID | Criterion |
|---|---|
| UI-1004 | When the server stops, the data stays with its time. When it is back, the page goes on by itself and sends neither `connect` nor `resume_session` |
| UI-1005 | A hidden page holds no open stream. A page never sends `pause_session` or `resume_session` because it was hidden or shown |
| UI-1006 | "this device" and "secure storage" do not appear next to the login |
| UI-1007 | The browser's shortcuts work as always |
| UI-1008 | On a narrow page, Back goes back inside the app first |
| UI-1010 | After Find led from any page to a device, each Back takes one step, and none leaves the app before Network |
| UI-1009 | The address opens the same first screen as the app. With the same data, all pages have the same text and the same controls as in the app, apart from the texts above |

## Screenshots

`web-sign-in-light`, `web-server-gone-light`, `web-server-gone-empty-dark`. The other pages look the same as in the apps.
