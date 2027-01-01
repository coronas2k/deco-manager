# 04. Session lifecycle

This file defines when the panel connects, how long it stays connected, and every reason to stay away. The main unit accepts one admin session at a time, shared with the vendor's phone app, and a wrong password can lock the vendor account. Both facts shape all rules here.

## 1. Principles

- **SES-001** [READ-ONLY-SAFE · P1] At most one connection to the router exists at any time, across everything the program does (screens, background work, writes, diagnostics).
- **SES-002** [READ-ONLY-SAFE · P1] The connection is opened only when a request needs it. Starting the program or opening its status view MUST NOT connect.
- **SES-003** [READ-ONLY-SAFE · P1] One request MUST cause at most one login attempt. No layer retries a login by itself.
- **SES-004** [READ-ONLY-SAFE · P1] The status view answers from memory and storage only. It never causes router traffic.

## 2. States

The visible state is computed on demand from several independent conditions. The first true row wins.

| Order | State | Condition | Retry time shown | Who clears it |
|---:|---|---|---|---|
| 1 | Not configured | address, e-mail or password missing | none | user, by configuration |
| 2 | Login locked | a persisted login lock or an orphaned attempt marker exists | none | user, unlock procedure |
| 3 | Host key changed | a different key was seen and not yet accepted | none | user, by accepting; or program restart (see SES-044) |
| 4 | Released for the phone app | pause end lies in the future | pause end | time or user |
| 5 | App holds the session | back-off end lies in the future | back-off end | time |
| 6 | Connected | a link exists and has not failed | none | idle release, failure |
| 7 | Reconnect wait | last attempt began or ended less than 5 s ago, and no standing problem from row 8 | attempt + 5 s | time |
| 8 | Unreachable, or TLS only | the last attempt found no discovery answer, or a unit without SSH | none | the next successful login |
| 9 | Disconnected | none of the above | none | next request connects |

- **SES-005** [READ-ONLY-SAFE · P1] Implement this precedence. Besides the state, status carries: read-only flag and reason, firmware version last seen, retry time, lock reason, pinned fingerprint, and a fingerprint waiting for acceptance. It MUST NOT carry the e-mail address, username, password or token.
- **SES-006** [READ-ONLY-SAFE · P1] "Disconnected" is a healthy state: it is what an idle panel looks like. The user interface SHOULD NOT present it as an error.

```mermaid
stateDiagram-v2
  [*] --> Disconnected
  Disconnected --> Connecting: request
  Connecting --> Connected: login and firmware check done
  Connecting --> Unreachable: no discovery answer
  Connecting --> TlsOnly: SSH not offered
  Connecting --> LoginLocked: rejected, or lost after password was sent
  Connecting --> HostKeyChanged: key differs from pin
  Connecting --> AppHolds: goodbye 3, 7, 16 or association refused
  Connecting --> ReconnectWait: other failure
  Connected --> Disconnected: idle for 2 min
  Connected --> AppHolds: goodbye 3, 7, 16
  Connected --> Disconnected: other link failure
  Connected --> Released: user releases for the app
  ReconnectWait --> Disconnected: 5 s
  Unreachable --> Connecting: next attempt
  AppHolds --> Disconnected: back-off over
  Released --> Disconnected: 10 min or user resumes
  LoginLocked --> Disconnected: user unlocks
  HostKeyChanged --> Disconnected: user accepts
```

## 3. Transition table

"Attempt" means the sequence in section 4.

| From | Event | Guard | Action | To |
|---|---|---|---|---|
| any | request | link alive | send | Connected |
| Disconnected | request | all checks of SES-010 pass | attempt | see below |
| not Connected | request that may only use an existing link | | refuse, send nothing | unchanged |
| Connecting | no discovery answer | second address known (SES-060) | discover there | Connecting |
| Connecting | no discovery answer | no other address | none; not a failed login | Unreachable |
| Connecting | SSH not offered | | no connection | TLS only |
| Connecting | attempt marker cannot be saved | | no connection | Reconnect wait |
| Connecting | key differs from pin | | abort before the password; remember the seen key; clear marker | Host key changed |
| Connecting | TCP refused, key exchange failed, channel refused | password not sent, or login accepted | clear marker | Reconnect wait |
| Connecting | password rejected | | save lock, then clear marker | Login locked |
| Connecting | connection lost after the password went out | | save lock, then clear marker | Login locked |
| Connecting | goodbye 3/7/16 or association refusal | | clear marker, start back-off | App holds |
| Connecting | connected | no pin stored | clear marker, store pin | firmware check |
| Connecting | connected | pin equal | clear marker | firmware check |
| Firmware check | versions read, all equal the verified one | | writes possible | Connected |
| Firmware check | versions read, any other or none readable | | mark read-only | Connected (read-only) |
| Firmware check | read fails | | drop link; back-off if goodbye 3/7/16 | App holds or Reconnect wait |
| Connected | request succeeds | | reset back-off growth, restart idle timer | Connected |
| Connected | request fails | link alive | restart idle timer | Connected |
| Connected | request fails | link dead, goodbye 3/7/16 | drop, back-off | App holds |
| Connected | request fails | link dead, other cause | drop | Disconnected |
| Connected | link dies while idle | | nothing until the next request or idle expiry, then as the two rows above | |
| Connected | 2 min without a request | | drop | Disconnected |
| Connected | release for the phone app | | finish the running request, drop, pause 10 min | Released |
| Released | resume, or 10 min passed | | clear pause | Disconnected |
| App holds | time passed | | none | Disconnected |
| Login locked | unlock procedure succeeds | | delete lock and marker, audit | Disconnected |
| Host key changed | user accepts exactly the shown fingerprint | | replace pin; do not connect | Disconnected |
| any | program stops | | finish the running request, drop | ended |

## 4. One login attempt

- **SES-010** [READ-ONLY-SAFE · P1] Before any packet is sent, check in this order and refuse with the matching state: configured; not login-locked; no unaccepted host key; not released; no back-off; at least 5 s since the start and since the end of the previous attempt, whatever its result.
- **SES-011** [READ-ONLY-SAFE · P1] Then:
  1. Record the attempt time.
  2. Discover ([02](02-discovery-and-ssh.md)). Stop when there is no answer or no SSH.
  3. Save the attempt marker durably (section 7). If that fails, stop; the password is not sent.
  4. Connect, verify the host key, authenticate once, open the channel, request the token.
  5. Remove the marker once the outcome is known (exception in SES-033).
  6. Store the host key if none was pinned.
  7. Read the firmware versions (section 8).
  8. Record the attempt time again.
- **SES-012** [READ-ONLY-SAFE · P1] A new link starts read-only. Only a successful firmware check in step 7 lifts that. Dropping the link restores it.

## 5. Host key pinning

- **SES-040** [READ-ONLY-SAFE · P1] Trust on first use: with no stored fingerprint, accept the key of the first successful login and store it.
- **SES-041** [READ-ONLY-SAFE · P1] With a stored fingerprint, a different key stops the attempt before authentication. It is not a failed login and MUST NOT set the login lock. Keep the seen fingerprint and refuse every further attempt until the user decides.
- **SES-042** [READ-ONLY-SAFE · P1] Accepting requires the user to confirm the exact fingerprint shown. Compare it with the one held; refuse a stale one. The user interface asks for a typed word. Accepting stores the new pin and does not connect.
- **SES-043** [WRITE · P1] Accepting MUST be refused while a write is running, and while a LAN address change waits for its keep-or-revert decision, because a changed address could lead to another machine.
- **SES-044** [READ-ONLY-SAFE · P2] The key waiting for acceptance is held in memory only. After a restart the next attempt meets the mismatch again.
- **SES-045** [READ-ONLY-SAFE · P1] Tell the user that a changed key is expected after a router reboot. On the project's M4R v2 the key changed after a reboot with the same firmware (DEV). This weakens pinning on that model: an implementer should keep the check, and make acceptance clear rather than alarming.
- **SES-046** [READ-ONLY-SAFE · P2] A simulated router used for demonstration MUST have its pin stored apart from the real one.

## 6. The single admin session

- **SES-020** [READ-ONLY-SAFE · P1] **Idle release.** Close the link after 2 minutes without a request, so that the phone app can log in. Every finished request, successful or not, restarts the timer. The close waits for its turn like a request (section 9). A program that polls faster than this never releases by itself; the web client therefore stops polling when it is not visible ([13](13-client-behaviour.md)).
- **SES-021** [READ-ONLY-SAFE · P1] **Release on request.** The user can hand the session to the phone app: wait for the running request, close the link, and refuse logins for 10 minutes. The user can end the pause early.
- **SES-022** [WRITE · P1] Releasing MUST be refused while a write runs, while a change waits for keep or revert, and while an undo runs. An automatic undo could otherwise not log in.
- **SES-023** [READ-ONLY-SAFE · P1] **Back-off.** After a goodbye with reason 3, 7 or 16 or an association refusal, do not connect for 30 s. Each further occurrence doubles the wait up to 10 minutes. Any request that succeeds resets the growth. Without this, panel and phone app would keep removing each other. (Whether the phone app is really the other party cannot be known; the project treats these reasons as such. UP, INF)
- **SES-024** [READ-ONLY-SAFE · P2] A goodbye that arrives while the link is idle starts the back-off when it is noticed: at the next request or at idle release, whichever comes first. No login happens in between.
- **SES-025** [READ-ONLY-SAFE · P1] Resuming clears only the user's own pause. It MUST NOT shorten the back-off, reset its growth, clear the login lock or accept a key. The original refuses the resume action during a back-off.
- **SES-026** [READ-ONLY-SAFE · P1] Goodbyes with other reasons (reboot, upgrade, …) and plain connection loss do not start the back-off. Only the 5 s spacing applies.

## 7. Login lock

The lock prevents a second password attempt after a failure. The original relies on upstream reports that the vendor account or the unit locks after repeated failures. One upstream project saw a newer model report eight permitted attempts (UP). The M4's limit is unknown.

- **SES-030** [READ-ONLY-SAFE · P1] Set a persistent lock after one failed login, where failed means: the router rejected the password, or the connection ended or timed out after the password could have been sent and before the answer arrived.
- **SES-031** [READ-ONLY-SAFE · P1] While locked, refuse every login, in this process and after any restart. There is no automatic expiry.
- **SES-032** [READ-ONLY-SAFE · P1] **Crash during login.** Before the password is sent, save a marker "attempt in progress since T". Remove it when the outcome is known. A marker found by a process that did not write it means the outcome was never seen, and counts as a lock whose reason is "stopped during a login". The process making the attempt does not treat its own marker as a lock. A second process on the same storage does, which is the safe reading.
- **SES-033** [READ-ONLY-SAFE · P1] **Storage failures.**

| Failure | Behaviour |
|---|---|
| Marker cannot be saved | do not log in |
| Lock cannot be saved | hold the lock in memory for the life of the process, and leave the marker in place which locks the next start as well |
| Marker cannot be removed after a good login | go on; write to the log that a restart will ask for an unlock |

- **SES-034** [READ-ONLY-SAFE · P1] These MUST NOT set the lock: no discovery answer; refused TCP connection; key exchange failure; host key mismatch; channel or token failure after an accepted login; goodbye after login.
- **SES-035** [READ-ONLY-SAFE · P1] **Unlock procedure.** Needs all of:
  1. The panel is locked (otherwise report a conflict).
  2. At least 15 minutes passed since the lock was set. Report when it will be possible.
  3. The user states that they have just logged in to the vendor app with this password.
  4. The user types the vendor password again and it equals the configured one. Compare in constant time. This check never contacts the router.
  5. The unlock guard allows it: 3 wrong entries within 15 minutes block this prompt for 1 hour. The count is persistent, and is raised before the comparison.

  On success delete the lock and the marker, reset the guard, and write an audit entry with reason and time of the old lock. Do not connect. A wrong entry should tell the user that the configured password differs and must be corrected in the configuration.
- **SES-036** [READ-ONLY-SAFE · P2] A program that stores the password itself, rather than reading it from configuration, SHOULD treat "save a new password" as the confirmation in step 4, and keep the other steps. (AUT)

## 8. Firmware gate

- **SES-050** [READ-ONLY-SAFE · P1] Directly after login read the unit list (opcode `400F`) and take each unit's `software_ver`. Remember the main unit's version for display; if there is no main unit, the first one found.
- **SES-051** [WRITE · P1] Allow writes on this link only when at least one version was read and every version read equals the verified string, `1.8.2 Build 20251027 Rel. 36869`, character for character. A unit that reports no version is not counted. Otherwise the link is read-only with a reason: version unreadable, or version differs. Reads continue to work.
- **SES-052** [WRITE · P1] Check the flag at the last moment, with an open link. A write therefore may cause the login and then be refused without having been sent.
- **SES-053** [READ-ONLY-SAFE · P1] The channel scan (opcode `424F`) counts as an action and obeys the same rule.
- **SES-054** [READ-ONLY-SAFE · P1] A failing version read is a failed connection, not a read-only one: drop the link. The version string is evidence for one model only. An implementation for other models needs its own list, per model. (AUT)

## 9. Order of requests

- **SES-070** [READ-ONLY-SAFE · P1] All work that touches the link goes through one queue, one item at a time: reads, writes, release, idle close, address change, shutdown.
- **SES-071** [READ-ONLY-SAFE · P2] Items are of two sorts. *Screen reads* carry a priority number: the number of the newest user request waiting for them, or 0 for a refresh nobody waits for. Everything else is *fixed*.
- **SES-072** [READ-ONLY-SAFE · P2] Choose the next item:
  1. If the oldest item is fixed, take it.
  2. Take the oldest item if it is a screen read with a waiting time of at least 15 s.
  3. Otherwise consider the oldest item and all screen reads directly after it, up to the first item of another kind. Take the one with the highest number; on a tie the oldest.

  So a fixed item is never overtaken and never overtakes.
- **SES-073** [READ-ONLY-SAFE · P2] Make the choice only after the current burst of synchronous submissions has finished, which lets one screen's reads compete with each other.
- **SES-074** [READ-ONLY-SAFE · P2] A screen read whose every requester has gone (for example, the user left the screen) is removed if it has not started. A started read runs to its end, and its reply is cached.
- **SES-075** [READ-ONLY-SAFE · P1] A failing item MUST NOT stop the queue.
- **SES-076** [READ-ONLY-SAFE · P1] A request may state "existing link only". It is refused, without any network traffic, when no live link exists. The write system uses this for read-backs ([08](08-write-safety.md)).

## 10. Router address

- **SES-060** [WRITE · P2] When a change moves the router to a new LAN address, the panel aims at the new address and remembers the previous one as an alternative. It drops the link and keeps the 5 s spacing. If discovery fails at the current address it tries the alternative once and, if that answers, makes it current.
- **SES-061** [WRITE · P2] The move is stored, tied to the configured address. If the configured address is later edited, the stored move no longer applies. Moving back to the configured address deletes the record.
- **SES-062** [WRITE · P2] Do nothing when the panel was not aimed at the address that changed.

## 11. Which operations may send

- **SES-080** [READ-ONLY-SAFE · P1] Only opcodes in the catalogues may be sent, each only as the kind (read or write) it is listed as. Reads that are known only from inference are refused in normal operation.
- **SES-081** [WRITE · P1] A write is accepted only from the write system, proven by a token that only that system can create and that is bound to one write area and one job ([08](08-write-safety.md)).

## 12. Shutdown

- **SES-090** [READ-ONLY-SAFE · P1] On an orderly stop, finish the running request, close the link and refuse further requests, so that the router's admin slot is free at once. A forced kill leaves the slot occupied until the router notices. (SW; how long the router takes is not recorded)

## 13. Known weakness of the original

- **SES-091** [READ-ONLY-SAFE · P1] In the original, "unreachable" is cleared only by a successful login, and its read layer refuses to start a read in that state ([07](07-polling-and-caching.md)). So after one failed discovery the screens stay on old data until some other part of the program (a schedule, a write) or a restart causes an attempt. A new implementation MUST instead allow a new attempt from the "unreachable" state on the next poll, no more often than every 30 s, and on an explicit user retry. (SW, AUT)

## 14. Timing summary

| Item | Value |
|---|---|
| Discovery total / retransmission | 6 s / 3 s |
| SSH authentication, channel opening | 15 s each |
| Request deadline / long operations | 15 s / 45 s |
| Gap between requests | 400 ms |
| Gap between attempts or port checks | 5 s |
| Idle release | 2 min |
| Release for the phone app | 10 min |
| Back-off | 30 s, doubling, at most 10 min |
| Unlock waiting time | 15 min |
| Unlock guard | 3 wrong in 15 min, then 1 h |
| Longest queue wait before priority is ignored | 15 s |
