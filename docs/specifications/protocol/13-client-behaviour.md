# 13. Behaviour of the user interface

This file describes how the screens behave: what they refresh, how they show old or missing data, what they ask before a change, and what assistive technology must get. It does not describe the look. Your own design is expected.

A read-only implementer needs sections 1 to 5 and 9 to 11. Sections 6 to 8 matter only with writes. Evidence codes are defined in the [README](README.md#evidence-levels). Everything here is the source's own choice (SW) unless marked.

## 1. Navigation

- **CLI-001** [READ-ONLY-SAFE · P2] Offer three main sections: overview, clients, and a menu of everything else. On a phone they sit in a bottom bar, on a tablet in a narrow side rail, on a desktop in a full side list.
- **CLI-002** [READ-ONLY-SAFE · P2] Every screen and every selected client has its own address, so it can be linked, reloaded and reached with "back".
- **CLI-003** [READ-ONLY-SAFE · P3] The menu can be searched by title and by common alternative words. A matching group shows all its items. An unknown address shows a "not found" screen, not an empty one.
- **CLI-004** [READ-ONLY-SAFE · P2] Features that exist in the vendor's app but not here are listed as not available, folded away, so users do not hunt for them.
- **CLI-005** [READ-ONLY-SAFE · P3] Theme choice is system, light or dark, stored on the device. If storage is blocked, fall back to the system theme without an error.
- **CLI-006** [READ-ONLY-SAFE · P2] An about screen states that the software is unofficial, that it does not contact the vendor's cloud, whether it runs on real or simulated data, and which changes are allowed.
- **CLI-007** [READ-ONLY-SAFE · P1] A permanent mark shows "simulated" or "live" and "read-only" or "changes allowed".

## 2. Fetching data

| Data | Refetched while its screen is visible |
|---|---|
| Overview, client list | every 30 s |
| Connection to the router | every 5 s |
| A running change | every 1 s |
| Connection history | every 60 s |
| Client IPv6 addresses | every 5 min |

These are questions to the panel's own cache, not to the router ([07](07-polling-and-caching.md)).

- **CLI-010** [READ-ONLY-SAFE · P1] Validate every reply against its expected shape before using it. A reply that does not fit is an error, not partial data.
- **CLI-011** [READ-ONLY-SAFE · P1] A screen MUST NOT retry failed requests automatically in quick succession. The next regular refresh or the user retries.
- **CLI-012** [READ-ONLY-SAFE · P2] Cancel a screen's requests when the user leaves it, so the router queue does not fill with reads nobody waits for.
- **CLI-013** [READ-ONLY-SAFE · P1] When a reply says "old value, refresh under way", ask once more shortly after. Do this once per such reply, never in a loop.
- **CLI-014** [READ-ONLY-SAFE · P1] Keep the last data on screen while new data loads. Exception: never show one client's or one unit's details under another's name.
- **CLI-015** [READ-ONLY-SAFE · P3] After the first data has arrived, the code of the main screens may be loaded ahead. Data for them MUST NOT be requested ahead.
- **CLI-016** [READ-ONLY-SAFE · P2] The monthly report and the per-client diagnosis are not refetched on window focus and not retried. Each costs several router reads.

## 3. Freshness and missing data

- **CLI-020** [READ-ONLY-SAFE · P1] When data is stale, show the clock time of the last known data. When it is fresh, show nothing.
- **CLI-021** [READ-ONLY-SAFE · P2] Hold the notice back for 16 seconds while a refresh is under way, so normal refreshes do not flash it. Keep its space reserved, so nothing moves when it appears.
- **CLI-022** [READ-ONLY-SAFE · P2] A screen built from several reads uses the oldest read time. It is stale if any part is stale or failed. It is "refreshing" only if every stale part is being refreshed.
- **CLI-023** [READ-ONLY-SAFE · P1] When there is no data at all, show the reason, point to the connection notice, and offer a retry of everything on that screen.
- **CLI-024** [READ-ONLY-SAFE · P1] When one part of a screen fails, show the others. The overview is "unavailable" only when all its parts failed.
- **CLI-025** [READ-ONLY-SAFE · P2] Show placeholders of the final size while loading for the first time, so the layout does not jump.
- **CLI-026** [READ-ONLY-SAFE · P1] Empty is different from unknown. "No clients" may be shown only after a successful read.

## 4. Connection notices

One notice is shown at a time in a bar of fixed height, with the number of further notices. The first row that applies wins.

| Order | Situation | Tone | Must tell the user | Action |
|---|---|---|---|---|
| 1 | Writes stopped | danger | why, and that settings must be checked | clear the stop |
| 2 | Router login locked | danger | the router refused the login, nothing more will be tried | unlock |
| 3 | Host key changed | danger | the key that was seen, and when that is normal | review and accept |
| 4 | Firmware not supported | warning | the software is read-only on this firmware | none |
| 5 | Unfinished changes of the other mode | warning | how many | dismiss. It returns if the set changes |
| 6 | Vendor app holds the session | warning | until when the software stays away | none |
| 7 | Released for the vendor app | info | until when | resume now |
| 8 | Not configured, disconnected, reconnecting, unreachable, unsupported login method | info or warning | the state, and the next attempt if one is planned | none |
| 9 | Connected | quiet | firmware | release for the phone app |

- **CLI-030** [READ-ONLY-SAFE · P1] Show the states of [04](04-session-lifecycle.md) with the content and order above. A read-only product leaves out rows 1 and 5.
- **CLI-031** [READ-ONLY-SAFE · P1] When the software's own server cannot be reached, say exactly that. Do not blame the router.
- **CLI-032** [WRITE · P1] Block "release for the phone app" while a change is running or waits for a decision.
- **CLI-033** [READ-ONLY-SAFE · P1] The unlock dialog asks for the router password and for a confirmation that the user has just signed in with it in the vendor's app. It explains that this only compares the password with the configured one and does not log in.
- **CLI-034** [READ-ONLY-SAFE · P1] The host-key dialog shows the pinned and the seen fingerprint and asks for a typed word.

## 5. Screens

- **CLI-040** [READ-ONLY-SAFE · P2] Overview: total rates, mesh map, connection state, online clients (5 on a small screen, 8 on a large one) with a link to the full list. The public address is hidden until the user asks for it.
- **CLI-041** [READ-ONLY-SAFE · P1] Client list: search over name, IPv4, IPv6 in any valid spelling, MAC, unit and manufacturer. Sort by name, download or upload, with the name breaking ties. Online and offline clients in separate groups with counts. The offline group is folded unless a search is active.
- **CLI-042** [READ-ONLY-SAFE · P2] MAC addresses are partly hidden until the user reveals them.
- **CLI-043** [READ-ONLY-SAFE · P2] Mark the device that shows the screen, if known.
- **CLI-044** [READ-ONLY-SAFE · P2] Client details open beside the list on a large screen and over it on a small one. Each part loads on its own. If reading the existing notes failed, show no form for them. Otherwise the user could overwrite them with an empty one.
- **CLI-045** [READ-ONLY-SAFE · P2] Show the connection diagnosis only for online wireless clients.
- **CLI-046** [READ-ONLY-SAFE · P3] The last network diagnosis stays available with its time when the user returns to that screen. It is not stored after a reload.
- **CLI-047** [READ-ONLY-SAFE · P2] If a manual test is refused because it ran too recently, show the seconds until it is allowed.
- **CLI-048** [READ-ONLY-SAFE · P2] A setting that is shown but cannot be changed here says so and names the vendor's app as the place to change it.

## 6. Changing a setting

- **CLI-050** [WRITE · P1] Never show a new value before a read from the router confirmed it. There are no optimistic updates.
- **CLI-051** [WRITE · P1] If changes of an area are switched off, disable its controls and put a note above the first one: which area, and how to allow it. For a change that no real unit has confirmed, give that as the reason instead.
- **CLI-052** [WRITE · P1] A refresh MUST NOT overwrite fields the user has edited but not saved.
- **CLI-053** [WRITE · P2] Leaving a form of internet settings with unsaved edits asks first, also when the window is closed. It does not ask when the user is being sent to sign-in, or once the change has started.
- **CLI-054** [WRITE · P2] Show invalid input as one message about the first wrong field, and move focus there.
- **CLI-055** [WRITE · P1] Destructive actions come last, look different, and ask for confirmation.
- **CLI-056** [WRITE · P1] A typed confirmation must match exactly, including case. It is cleared each time the dialog opens. It can also depend on a tick box.
- **CLI-057** [WRITE · P2] After any job ends, refetch all router data on screen. After a session action, refetch the session state, overview, clients and internet data, and mark the rest as stale.

## 7. Progress of a change

- **CLI-060** [WRITE · P1] Show one notice per change and update it in place. It cannot be closed while the change is in flight. It fades about 6 seconds after success. Failed and undone changes stay until closed.
- **CLI-061** [WRITE · P1] While a change waits for a decision, show the time left, the result of each connection check, "keep" (only once keeping is allowed) and "undo now".
- **CLI-062** [WRITE · P1] When a change was undone, say who or what caused it: the user, the timer, a failed check, a restart of the software, a partly applied change, or a mismatch. Say clearly when the undo itself failed or could not be confirmed.
- **CLI-063** [WRITE · P2] Work that covers several clients shows one combined notice: progress, current client, estimated time, a way to end after the current client, and the lists done, failed, unknown and not tried. It survives a reload.
- **CLI-064** [WRITE · P1] An undo that would switch IPv6 back on asks for a typed word, because that may cut the internet line.

## 8. Reservations and similar editors

- **CLI-070** [WRITE · P2] Let the user pick a known client, which fills in its address, or type a MAC address. Show the local network's range next to the field.
- **CLI-071** [WRITE · P2] Selecting several clients at once is limited to 10.

## 9. Accessibility

- **CLI-080** [READ-ONLY-SAFE · P1] Everything works with a keyboard and has a visible focus and a name for assistive technology.
- **CLI-081** [READ-ONLY-SAFE · P2] When a panel or dialog closes, focus returns to the element that opened it, or to the page heading if that element is gone.
- **CLI-082** [READ-ONLY-SAFE · P2] Freshness and progress changes are announced politely. Danger notices are announced at once.
- **CLI-083** [READ-ONLY-SAFE · P2] Never use colour as the only signal for a state.
- **CLI-084** [READ-ONLY-SAFE · P3] Entrance animations run once and respect the system's reduced-motion setting.

## 10. Signing in

- **CLI-090** [READ-ONLY-SAFE · P2] If the product has its own login, an expired login leads to the sign-in screen and back. A user who is already signed in does not see the sign-in screen.

## 11. Speed targets

- **CLI-100** [READ-ONLY-SAFE · P2] Targets of the source, measured with cached data: first screen within 1.5 s, change of screen within 200 ms, reaction to input within 200 ms, no layout movement, at most 235 KB of compressed code at first load. Use them as a reference, not as proof that they were always met.
