# 07. In a browser

The web version shows the same ten screens from the same source. This file lists every difference. What it does not name is as in 02 to 06, also on a phone. The rules behind it are WEB-01 to WEB-32 in [`docs/platforms.md`](../../platforms.md#web).

**Two passwords.** The *access password* belongs to the server and lets somebody open the page. The *account password* is the one of the TP-Link account and belongs to the Deco. No text uses one word for both, and the two fields are never on the same page. "Sign in" and "Sign out" are used for the server, "Connect" and "Disconnect" for the Deco.

## Sign-in page

One column, 360 wide, in the middle. No navigation, no address, no account: nothing about the home network is shown before the sign-in.

| # | Element | Text and behaviour |
|---|---|---|
| 1 | Brand | Mark and "Deco" |
| 2 | `<h1>` | "Sign in to this server" |
| 3 | Password field | "Access password", with "Show password". Focus starts here. `autocomplete="current-password"` |
| 4 | Error | Under the field: "Enter the access password." or the sentence that the server answered. The field is emptied and gets the focus |
| 5 | Help | "The password that was chosen for this server. It is not your TP-Link password." |
| 6 | Button | "Sign in", while it runs "Signing in…" |

A sign-in that has ended leads back to this page, from every screen.

## Server not reachable

This state comes before every other one: the page cannot know anything newer. The page tries again by itself every few seconds and causes no sign-in to the Deco.

| Where | What |
|---|---|
| Page bar | warn, "Server not reachable", with the time of the data. Refresh is disabled, Pause is gone |
| Banner | warn, "Server not reachable". "This page tries again by itself." then "Showing data from {time}." No button |
| Connection screen | "Server not reachable" with "The server that shows this page does not answer. Check that it runs, and that this device is in your home network." No form and no session buttons |
| Page opened in this state | Brand, `<h1>` "Server not reachable", "The server that shows this page does not answer. This page tries again by itself." |

## Connection screen

| Element | In a browser |
|---|---|
| Help text of the form | With a known login: "The server still knows this login. Leave the password blank to use it." Otherwise: "Used only to sign in to the Deco. The server keeps it in memory and never saves it." |
| Fields | Email `autocomplete="email"`, password `autocomplete="new-password"`: the browser must not offer the access password here |
| Under the session buttons | "Everybody who uses this server shares this connection. These buttons work for all of them." |
| Forget dialog | "The server forgets the address, email and password, for everybody who uses it. You will need the password to connect again." |
| New section "This server", after Refresh | "You are signed in to the server that shows this page. Signing out does not disconnect the Deco." and the outline button "Sign out of this server" |
| Not reachable (the Deco) | "Check that the Deco is on, and that the server is in the same network." |

Several pages can be open. A step on one of them changes all: each shows the state of the server, not its own.

## Keys and Back

- No keyboard shortcuts, and none in the tooltips: Ctrl+R, F5 and Ctrl+1 belong to the browser.
- On a narrow page the browser's Back does what Android's Back does (03): it closes a detail or leaves a screen under More. From Overview it leaves the page. Forward does nothing.
- Appearance is kept per browser.

## Acceptance criteria

| ID | Criterion |
|---|---|
| UI-1001 | Without a sign-in the page shows only the sign-in page, in light and dark, from 320px |
| UI-1002 | A refused access password is announced with the field, which is empty and has the focus |
| UI-1003 | "Sign out of this server" leads to the sign-in page and sends no `disconnect` |
| UI-1004 | When the server stops, the data stays with its time. When it is back, the page goes on by itself and sends neither `connect` nor `resume_session` |
| UI-1005 | A hidden page holds no open stream. A page never sends `pause_session` or `resume_session` because it was hidden or shown |
| UI-1006 | "this device" and "secure storage" do not appear next to the login |
| UI-1007 | The browser's shortcuts work as always |
| UI-1008 | On a narrow page, Back goes back inside the app first |

## Screenshots

`web-sign-in-light`, `web-sign-in-refused-dark`, `phone-web-sign-in-dark`, `web-connection-dark`, `phone-web-connection-light`, `web-connection-signed-out-light`, `web-server-gone-light`, `web-connection-gone-dark`.
