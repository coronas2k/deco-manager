# 08. Write safety system

A wrong setting on a home router can cut the whole house off, including the machine that would repair it. This file specifies the controls that stand between a user's request and a change on the router. The changes themselves are in the [write catalogue](09-write-catalogue.md).

A read-only implementation needs section 2 (which opcodes may never be sent) and nothing else from this file. Everything tagged WRITE can be left out.

## 1. Principles

- **WSF-001** [WRITE · P1] Every change MUST go through one component, called the write gate here. No feature may send a change by itself.
- **WSF-002** [WRITE · P1] The gate MUST be able to answer three questions before it sends anything: what is the value now, how will success be recognised, and how is the change undone. If one answer is missing for a write that needs it, nothing is sent.
- **WSF-003** [WRITE · P1] A change is successful only when a fresh read shows the wanted value. A positive acknowledgement is not proof: this router acknowledges some changes and ignores them (DEV, see [15](15-quirks-and-open-questions.md)).
- **WSF-004** [WRITE · P1] When the result is unknown, the change MUST be treated as possibly applied. It is read back and never sent a second time.
- **WSF-005** [WRITE · P1] The gate, the request port and the session MUST each check independently that a write is allowed. A mistake in one layer must not reach the router.
- **WSF-006** [WRITE · P1] When the gate meets a state that it does not understand, it stops all further changes until the user clears the stop (section 11).

## 2. Opcode tiers

Every opcode belongs to exactly one tier. The lists with reasons are in the [write catalogue](09-write-catalogue.md#6-never-send-list).

| Tier | Rule |
|---|---|
| Unknown | refused. Covers every number outside `0x4000` to `0x7FFF`, every value that is not a whole number, and every number that the vendor app's own table does not contain |
| Never | refused in every mode, with no override |
| Read | may be sent as a read when it is registered as one |
| Write | needs a gate ticket |
| Guarded write | needs a gate ticket, and also a place in a short, fixed list of guarded opcodes that the software enables |

- **WSF-010** [READ-ONLY-SAFE · P1] The tier check MUST run on every outgoing request, immediately before framing, and MUST fail closed: an opcode without a known tier is refused.
- **WSF-011** [READ-ONLY-SAFE · P1] A read-only implementation MUST allow only registered read opcodes. Any other opcode is refused, whatever its tier.
- **WSF-012** [READ-ONLY-SAFE · P2] Three opcodes answered on the test unit but are missing from the vendor app's table: `0x4061`, `0x4063`, `0x4240` (DEV). They stay refused, because nobody knows what they do.
- **WSF-013** [WRITE · P1] The never tier covers firmware flashing, factory and first-time setup, joining or removing units, ownership and account changes, operating mode, mesh topology, certificates and vendor-cloud functions. A user cannot switch any of it on.

## 3. Evidence grades

Each opcode, and for many writes each body shape, carries a grade.

| Grade | Meaning | Reads | Writes |
|---|---|---|---|
| Verified here | the project sent it to its own unit and saw the effect | allowed | allowed |
| Read here | the project's unit answered the read with data | allowed | not applicable |
| Verified upstream | another project confirmed it on another model | allowed | refused to users |
| Inferred | derived from the vendor app or from similar messages | only in maintenance tools | refused to users, one exception (WSF-022) |
| Absent | the unit answered with status 12 | refused | refused |
| Rejected | the unit answered an empty body with error code 1 | refused | refused |

- **WSF-020** [WRITE · P1] A user's change MUST be refused unless its opcode and its exact body shape are verified on the same model. A supervised test tool may send a lower grade.
- **WSF-021** [WRITE · P1] The body shape is judged separately from the opcode. The wireless write, for example, is verified for a guest switch and only inferred for a change of the main network's security.
- **WSF-022** [WRITE · P2] The single exception is the IPv6 setting: a user may accept an untested shape by typing the confirmation word. A shape that the vendor app could never produce is refused even then.
- **WSF-023** [READ-ONLY-SAFE · P2] An implementation for another model starts with no verified writes. Grades describe one model and firmware, and MUST NOT be carried over to another.

## 4. Areas and confirmation words

- **WSF-030** [WRITE · P1] Changes are divided into areas. Each area is off until the operator switches it on. There MUST be no "all areas" setting. The areas are:

| Group | Areas |
|---|---|
| Clients | client settings; address reservations |
| Wi-Fi | wireless networks; ECO mode; WPS |
| Internet | IPv4 connection; address cloning; WAN port; IPTV and VLAN; IPv6; IPv6 firewall |
| Local network | port forwarding, UPnP and SIP helper; dynamic DNS; static routes; DHCP and router address |
| Units | light; unit names; restart; restart schedule; channel optimisation |
| Other | QoS; monthly report |

- **WSF-031** [WRITE · P1] An area is checked when the change is submitted and again when it is sent. An undo still runs after its area was switched off.
- **WSF-032** [WRITE · P1] A change that can cut the network, or that cannot be undone, needs a confirmation word typed by the user for this one change. The word is different per kind of change, so that a habit from one screen does not confirm another. The server checks the word. A write that needs a word but has none defined can never be sent.
- **WSF-033** [WRITE · P2] Changes made in the simulator's configuration MUST NOT enable areas for a real router.

## 5. The job

One user change is one job. A job survives a restart of the software.

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Snapshot: turn comes
    Queued --> Failed: refused, nothing sent
    Snapshot --> Sending: all checks pass
    Snapshot --> Failed: a check fails, nothing sent
    Sending --> Verifying: answer received, link still open
    Sending --> RouterBusy: link lost or port closed
    Sending --> Failed: proven not sent, or refused by the router
    RouterBusy --> Verifying: port accepts again
    RouterBusy --> Failed: window over, no read-back
    Verifying --> Done: read-back matches
    Verifying --> Restored: mismatch, old value put back
    Verifying --> Failed: mismatch, not repaired
    Done --> [*]
    Restored --> [*]
    Failed --> [*]
```

- **WSF-040** [WRITE · P1] Only one job runs at a time. Jobs wait in order of submission. If a second process of the software shares the same storage, a check inside one storage transaction MUST prevent it from starting a job while the first has one unfinished.
- **WSF-041** [WRITE · P1] A job records, before the first byte is sent: simulated or real router, the pinned host key, the references to its snapshots, the paths it changes, the value expected at each path, the undo body, and whether untested shapes were accepted. After sending it records the time of the first send and how many requests the router acknowledged.
- **WSF-042** [WRITE · P1] Secrets MUST NOT be stored in a job. A body that contains a password exists only in memory while the job needs it. The stored copy has the secret removed.
- **WSF-043** [WRITE · P2] A job has exactly one request. The IPv6 change is the only exception: it may have earlier requests that are sent first, each immediately after the previous acknowledgement and over the same link, as the vendor app does (INF).
- **WSF-044** [WRITE · P2] The user can follow a job: state, area, changed paths, end of the waiting window, error, and the state of the keep-or-undo question. Request and undo bodies are never part of that view.

### 5.1 Checks on submission

- **WSF-050** [WRITE · P1] Submission runs the checks below in this order and stops at the first failure. Nothing is sent and no snapshot is read.

| # | Refused when |
|---|---|
| 1 | a unit restart or channel optimisation is queued or being watched |
| 2 | a channel scan is running, or one went unanswered less than 1 min ago |
| 3 | the software is shutting down |
| 4 | an earlier change still waits for the user to keep or undo it |
| 5 | a speed test runs and this change is a watched write or an optimisation. An undo is exempt |
| 6 | the policy of section 5.2 refuses it |
| 7 | the job is badly formed: a non-disruptive write has no undo; a path has no expected value; a path names a password; extra requests on anything but IPv6; an undo that uses a different write in another area, or a disruptive one, or one that needs a word |
| 8 | a restart or optimisation is requested while any job is active |
| 9 | an optimisation has no scan result from the last 10 min that said it is needed, or that result was used already |

### 5.2 Policy

- **WSF-051** [WRITE · P1] The policy runs in this order: changes stopped (section 11); area enabled; write known; untested shapes accepted only where WSF-022 allows; verification read known; area belongs to this write; body shape allowed ([09](09-write-catalogue.md)); grade of opcode; grade of shape; guarded opcode enabled; confirmation word.
- **WSF-052** [WRITE · P1] Body shapes are an allow-list. A body with one unexpected key is refused. The gate does not try to repair it.
- **WSF-053** [WRITE · P2] A refusal carries a reason that a program can evaluate. It distinguishes at least: missing permission (area not enabled, area does not fit the write, guarded, confirmation word); a request the software does not know or never verified; a badly formed job; a state that forbids changes now (another job, a stop, a read-only session, the end of the process, a LAN address that is changing or has changed); and a failed precondition, including a missing scan.

## 6. Snapshots and preconditions

- **WSF-060** [WRITE · P1] Before sending, the gate MUST read every setting that the change can affect, fresh from the router and not from the cache, and store the replies. Which reads belong to which write is in [09](09-write-catalogue.md).
- **WSF-061** [WRITE · P1] The undo body MUST be built from the snapshot, never from what the screen showed. It passes the same policy as the change itself, before the change is sent. If the undo would be refused, the change is not sent.
- **WSF-062** [WRITE · P1] The job MUST stop without sending when any of these is true at this moment:
  1. changes were stopped while it was queued, or an earlier undo is still owed;
  2. the session became read-only, for example after a firmware change;
  3. a value that the request was based on has changed since;
  4. a path to be changed is missing in the snapshot, unless the write is known to add keys;
  5. a rule that needs fresh data fails (each listed with its write in [09](09-write-catalogue.md)).
- **WSF-063** [WRITE · P1] Snapshots keep Wi-Fi passwords, because an undo needs them. They MUST drop the internet provider's password and the dynamic DNS name and password, because no undo ever sends those.
- **WSF-064** [WRITE · P1] An undo is refused when the router now has another host key or firmware than when the snapshot was taken. The snapshot may describe another router.

## 7. Sending

- **WSF-070** [WRITE · P1] The gate issues a ticket that is bound to one area and one job. The session accepts a write only with such a ticket. Copying the visible contents of a ticket MUST NOT produce a valid one.
- **WSF-071** [WRITE · P1] The post-write waiting window starts at the moment of sending, not at the answer ([04](04-session-lifecycle.md)). It lasts at most 150 s and normally ends earlier (section 8).
- **WSF-072** [WRITE · P1] The result of sending is one of three:

| Result | Recognised by | Next |
|---|---|---|
| Applied or accepted | reply with `error_code` 0 | read back |
| Not applied | a non-zero `error_code`, or proof that no byte left this machine | job fails, waiting window ends at once |
| Unknown | anything else: timeout, link lost, unreadable reply | read back |

- **WSF-073** [WRITE · P1] A write MUST NOT be retried. The only exception is the first send of an undo, and only when it is proven that nothing was sent. Retries happen inside one window of 150 s, with a port check every 5 s, and repeat the checks for host key, firmware and preconditions each time.
- **WSF-074** [WRITE · P3] Error code `-3501` on a client priority change means that the QoS bandwidth has not been set. The user is told that (UP, seen on an X60).

## 8. Read-back

- **WSF-080** [WRITE · P1] Read back immediately on the existing link. If the link is gone, wait: check every 5 s whether the port accepts a TCP connection, without logging in, for at most 150 s from sending. Log in only after the port accepts. Logging in while the port is about to close wastes an attempt and can count against the account (UP).
- **WSF-081** [READ-ONLY-SAFE · P2] Router models behave differently after a change. An X55 closed the port 5 to 14 s after the change and opened it 60 to 95 s after it (UP). The M4R never closed it in tests that watched for 142 to 155 s (DEV). A window that ends as soon as the port was seen closed and open again, or as soon as it was still open 25 s after sending, serves both.
- **WSF-082** [WRITE · P1] Compare only the changed paths. Types MUST match exactly, with two exceptions: MAC addresses compare without regard to case and separators; the guest duration and the guest speed limits may be a number or the same number as text.
- **WSF-083** [WRITE · P1] When the old value is still there, look again before calling it a failure. All of these reads use the existing link only:

| Setting | Wait | Tries |
|---|---|---|
| Wi-Fi, ECO mode | 10 s | 1 |
| Device isolation switch | 10 s | 1 |
| IPv4 connection | 15 s | 1 |
| Port forwarding, UPnP, SIP helper, dynamic DNS, static routes; every undo of a local network change | 10 s | up to 6 |
| DHCP, router address | 10 s | until 180 s after sending |
| Client missing from the list | 5 s | 3 |

The project saw port forwarding, route and DHCP changes take effect 6 to 180 s after they were acknowledged (DEV).

- **WSF-084** [WRITE · P1] After every guest, IoT, ECO, Wi-Fi schedule or optimisation change, also check that the main network is still on or off per band exactly as before. Look a second time after 10 s before raising an alarm. A difference stops further changes. If the change was a guest or IoT change, its own old values are put back once. The main network's values are never sent as a repair.
- **WSF-085** [WRITE · P1] A change on a PPPoE line needs an extra check, because the stored account can be lost. Wait 20 s, then check up to 6 times, 10 s apart, at most 150 s in total: the user name is unchanged; the stored account is unchanged, compared through a hash held in memory only; every setting that the change did not name is unchanged; the line reports `connected`.
  - Account lost: stop further changes, send nothing, and tell the user to enter the account in the vendor app.
  - Line still down: send the snapshot values back, then stop further changes.
- **WSF-086** [WRITE · P1] If the host key differs from the job's when reading back, the job fails and further changes stop.

### 8.1 What happens on a mismatch

- **WSF-087** [WRITE · P1] Use the first matching row:

| Situation | Action |
|---|---|
| No read-back at all | put the old values back if an undo exists, then stop further changes |
| Every path still has the old value; the setting is known to apply late (DHCP, router address) | send the old values back, because the change may still land; stop further changes |
| Every path still has the old value; other settings | send nothing; stop further changes. For port forwarding, UPnP, SIP helper, dynamic DNS and routes also look every 10 s until 180 s after sending, and name a late landing in the stop reason |
| Another value; watched write | send the old values back at once; stop further changes |
| Another value; other disruptive write | send nothing; stop further changes |
| Another value; not disruptive | put the old value back once over the same link. Success gives "restored", failure stops further changes |
| Some requests of a multi-request job were acknowledged and a later one failed | send the old values back at once; stop further changes only if that fails |

- **WSF-088** [WRITE · P2] A repair MUST NOT be sent when it would switch off something that was switched on in the meantime, for example a client priority.

## 9. Watched writes: keep or undo

IPv4, IPv6, address cloning, WAN port, IPTV, DHCP, router address and QoS changes can succeed on the router and still break the connection. After such a change the user must confirm that everything works. Without an answer the software undoes it.

- **WSF-090** [WRITE · P1] The countdown starts only after the waiting window of WSF-071 ended, so the user always gets the full time. The deadline is stored and survives a restart.

| Change | Time to answer | Continuous failure that triggers an early undo |
|---|---|---|
| General | 90 s | 30 s |
| IPv6 | 180 s | 120 s |
| IPv6 with its own provider login | 90 s | 30 s |
| Router address, DHCP | 270 s | 30 s |

IPv6 needs longer because the unit re-establishes the line. With a separate provider login the shorter time applies, to avoid repeated wrong logins at the provider (SW).

- **WSF-091** [WRITE · P1] During the countdown run the [connectivity check](10b-diagnostics-and-history.md) every 5 s. React to measured failures only. A step without a result MUST NOT cause an undo.
- **WSF-092** [WRITE · P1] The question ends in one of these states: kept; undone; undo failed; expired. The reason for an undo is one of: user; no answer; check failed; restart; part of the change failed; read-back mismatch; no read-back; too old.
- **WSF-093** [WRITE · P1] "Keep" is accepted only while the latest check has passed in full and started less than 25 s ago.
- **WSF-094** [WRITE · P1] For DHCP and router address, "keep" is refused until 180 s after sending, because the change can land late. It then reads the setting again and repeats the rules against current reservations and units. At most one such read runs per 10 s.
- **WSF-095** [WRITE · P1] An undo is an ordinary job with its own snapshot and read-back. First compare: each field that this job changed MUST still have the value the job gave it, and every other field in the undo body MUST still have its old value. If not, someone else changed the setting, and nothing is sent.
- **WSF-096** [WRITE · P1] An undo has a direction. Automatic undo MUST NOT switch IPv6 on and MUST NOT switch QoS on. The user can do both by an explicit undo. For IPv6 that needs the confirmation word after a warning that IPv4 may drop. Reason: switching IPv6 on twice cut the IPv4 line of the project's home (DEV).
- **WSF-097** [WRITE · P1] After each undo, check the line for the settle time of the table. If the line could only not be measured, one fresh login may be made to find out. If the line is not proven good, further changes stop.
- **WSF-098** [WRITE · P2] The longest time a user may have to wait for an automatic undo is the sum of the waiting window or late-landing time, the extra WAN and PPPoE checks, the time to answer, and another waiting window. Show this figure before the change, rounded up to half a minute.
- **WSF-099** [WRITE · P1] While the question is open, no other change starts, the session is not released to the phone app, and the user is told not to open the phone app.

## 10. Writes with their own procedure

### 10.1 Restart of a unit

- **WSF-100** [WRITE · P1] Only a satellite may be restarted, and only one at a time. It must be in the node list and connected. The main unit MUST be refused: its restart ends the session, and its host key can change (DEV).
- **WSF-101** [WRITE · P1] Without an acknowledgement the job fails and further changes stop. The request is not repeated.
- **WSF-102** [WRITE · P1] Watch the restart in two ways. Read the node list every 30 s. Also ping the satellite every 4 s together with the main unit. A lost ping counts only when the main unit answered in the same round. Three lost pings in a row mean "away".
- **WSF-103** [WRITE · P1] The restart is complete when the unit is listed as connected in 2 successive reads, at least 5 min have passed since sending, and it answers pings. After 10 min the job fails and further changes stop. If the unit was never seen away, report "finished, restart not proven". Reason: the node list kept showing a satellite as connected while it restarted (DEV).

### 10.2 Removing clients

- **WSF-104** [WRITE · P1] Removing offline clients cannot be undone. Read the client list up to 4 times, 5 s apart. Success means that the removed entries are gone, or are back because the device came online, and that the block list, the reservations and the owner profiles are unchanged. If every entry came back online, report "not proven". A failure stops further changes.

### 10.3 Channel optimisation

- **WSF-105** [WRITE · P1] Optimisation needs a scan of at most 10 min age that found it necessary. Each scan is used once. Scans are at least 2 min apart and time out after 45 s. After a scan without an answer no change starts for 1 min.
- **WSF-106** [WRITE · P1] Before sending, note which units answer a ping. Afterwards wait for the longest of 90 s, the duration that the scan estimated, and 150 s when units were pinged; at most 10 min. All units must then be connected in 2 successive reads 30 s apart. Read the wireless settings and record channels before and after, and any other field that changed.
- **WSF-107** [WRITE · P1] An unacknowledged optimisation always fails the job and stops further changes. It has no undo, because the old channels cannot be set.
- **WSF-108** [WRITE · P1] While a restart or an optimisation is watched, screens get cached values only. They MUST NOT cause a login.

## 11. The stop

- **WSF-110** [WRITE · P1] The stop is a stored state with reason, job and time. It survives a restart. While it is set, every change is refused. Reads continue.
- **WSF-111** [WRITE · P1] It ends when the user types a confirmation word for the job that caused it, and in no other way. Clearing an older stop MUST NOT clear a newer one. Clearing is recorded in the audit log.
- **WSF-112** [WRITE · P2] When several reasons occur, keep the first. The reason text MUST NOT contain a secret or a full MAC address and is limited to 500 characters.

## 12. Restart recovery

- **WSF-120** [WRITE · P1] At start, before new changes are accepted, handle every unfinished job. A request MUST NEVER be sent a second time because of a restart.

| Found at start | Action |
|---|---|
| Not yet sent | mark as failed |
| Sent, result unknown | read back only, then the rules of section 8.1 |
| Sent, but the expected value was a secret that is no longer in memory (IPv6 firewall rule, Wi-Fi password) | mark as failed; stop further changes |
| Restart, removal or optimisation interrupted | mark as failed; stop further changes |
| Multi-request job stopped part-way, sent at most 10 min ago | send the old values back |
| The same, older | stop further changes |
| Waiting for keep or undo, deadline in the future | continue the countdown |
| Deadline passed at most 10 min ago | undo |
| Deadline passed longer ago | mark as expired; stop further changes |
| An undo was decided but not sent, at most 10 min ago | send it |
| An undo finished just before the restart | run its line check, and any stop that was still owed |

- **WSF-121** [WRITE · P1] Before an undo after a restart, compare each field. If it has the old value, there is nothing to do. If it has this job's value, undo it. Any other value belongs to someone else and MUST NOT be overwritten.

## 13. Audit

- **WSF-130** [WRITE · P1] Every sent change, undo, refusal by the router, unlock of the router login and clearing of a stop creates one audit record: time, job, opcode (0 for a panel action), changed fields before and after, and the result.
- **WSF-131** [WRITE · P1] Values MUST be masked when their key looks secret. Match parts of key names without regard to case. Cover at least words for passwords and their usual short forms, keys (also pre-shared and private ones), tokens, credentials, authentication, cookies and anything called secret.
- **WSF-132** [WRITE · P2] The log is shown newest first, at most 100 records per page, continued from the last identifier.

## 14. Decision order at a glance

```mermaid
flowchart TD
    A[User submits a change] --> B{Submission checks}
    B -- fail --> X[Refused, nothing sent]
    B -- pass --> C[Queue]
    C --> D[Fresh snapshot]
    D --> E{Preconditions and undo valid?}
    E -- no --> X
    E -- yes --> F[Send once]
    F -- router refused or proven unsent --> G[Failed, no harm]
    F -- accepted or unknown --> H[Read back]
    H -- wanted value --> I{Watched write?}
    I -- no --> J[Done]
    I -- yes --> K[Ask keep or undo, check line every 5 s]
    K -- keep --> J
    K -- no answer, failing line or undo --> L[Undo job]
    H -- mismatch or no answer --> M[Section 8.1]
    M --> N[Often: stop further changes]
```
