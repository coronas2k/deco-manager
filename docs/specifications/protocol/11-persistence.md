# 11. Stored data, retention and backup

This file says what must survive a restart, for how long, and what must never be stored or exported in clear. The storage engine is your choice: the source uses one embedded SQL database file, and nothing here depends on that.

A read-only implementer needs sections 1 to 3, the retention table, and the login-lock and host-key rows. Skip write jobs, audit, schedules and the "writes stopped" rule. Evidence codes are defined in the [README](README.md#evidence-levels).

## 1. Ground rules

- **PER-001** [READ-ONLY-SAFE · P1] Store every moment as UTC epoch milliseconds. Convert to local time only for display and for local-clock triggers.
- **PER-002** [READ-ONLY-SAFE · P1] Data gathered from a simulated router MUST be kept in a separate store from data gathered from a real one, including login locks, pinned host keys, snapshots and backups. Reason: a snapshot from the simulator must never be written back to real hardware (SW).
- **PER-003** [READ-ONLY-SAFE · P1] Only one running copy of the software may use a store. Take an exclusive lock that the operating system releases when the process dies, also after a crash or a kill. A second copy MUST refuse to start and say that another copy is running. Reason: two copies would fight over the single router session and could each spend a login attempt.
- **PER-004** [READ-ONLY-SAFE · P2] Changes to the storage layout MUST be applied automatically and forward-only at start, before anything reads the store. If one fails, the software MUST NOT start.
- **PER-005** [READ-ONLY-SAFE · P1] The store and its folder MUST be readable only by the account that runs the software, as far as the platform allows. The source sets private permissions itself only on backups. For the store it relies on the service definition or on the folder the user picks. See [12b](12b-platform-differences.md) for what the source does on each platform.
- **PER-006** [READ-ONLY-SAFE · P2] The interface used by screens MUST NOT return stored raw values (snapshots, request bodies, restore bodies, expected values). It returns summaries only.

## 2. What is stored

| Information | Key | Contents | Kept |
|---|---|---|---|
| Login lock | one record | locked or not, reason, when. Also the "login in progress" marker ([04](04-session-lifecycle.md)) | until the user unlocks |
| Pinned host key | one value per router mode | fingerprint | until replaced by the user |
| General settings | name | small structured values with an update time: write stop, bulk job progress, optimisation scan and result, feature preferences | until overwritten |
| Panel sessions | keyed hash of the token, never the token | created, expires, last seen | until expired, then swept |
| Connection history | time of the probe round | see [10b](10b-diagnostics-and-history.md#41-sampling). Null means not measured | 30 days |
| Speed tests | running number | start, end, outcome (ok, partial, rate limited, failed), message, latency, jitter, download, upload, bytes used, method version, blocked-until time | 180 days |
| Events | running number | kind, subject (hashed client address or unit identifier), detail, time | 90 days |
| Client notes | hash of the client's MAC address | alias, free notes, tags, "protected" mark, update time | until deleted by the user |
| Snapshots | running number | which read, its opcode, the decoded reply without secrets that are not needed for undo, when read, firmware then | 30 days, but the newest of each read is never deleted |
| Write jobs | running number | section 4 | 90 days after they finish |
| Audit rows | running number | job, opcode, before, after, result, time | deleted with their job |
| Schedules | running number | action, target (hashed, plus its display name), days, minutes of day, time zone, enabled, next due time, failure count, pause reason, revision, creator (hashed), created, updated | until deleted |
| Schedule runs | schedule and due time, unique together | outcome, detail, job, finish time | 90 days, or with the schedule |

- **PER-010** [READ-ONLY-SAFE · P1] The login lock and its in-progress marker MUST be durable before the password is sent ([04](04-session-lifecycle.md)). If the lock cannot be saved, the running process MUST still behave as locked until the user clears it.
- **PER-011** [READ-ONLY-SAFE · P1] Never store the router password in this store. The source reads it from its settings file at start. A desktop app should prefer the platform's secret store (AUT).
- **PER-012** [READ-ONLY-SAFE · P2] Identify clients in long-lived records by a hash of the normalised MAC address, not the address itself. The source uses an unsalted hash, which can be reversed by trying every address. A keyed hash is stronger and SHOULD be used by a new implementation (AUT).
- **PER-013** [READ-ONLY-SAFE · P2] Do not store client addresses, names or traffic in the connection history. A row holds only status words and numbers.
- **PER-014** [READ-ONLY-SAFE · P2] The connection history SHOULD stay small enough to query directly. Measured by the source: 43,200 rows a month at one a minute, about 7 MB in total with the index and page overhead (SW).
- **PER-015** [READ-ONLY-SAFE · P3] Client notes are local only. The router does not get them, and the screen should say so.

## 3. Retention sweep

- **PER-020** [READ-ONLY-SAFE · P2] Run the sweep at start and every 6 hours.
- **PER-021** [READ-ONLY-SAFE · P2] Delete at most 1,000 rows per kind in one step and pause 1 second before the next step while rows remain, so the sweep never blocks a screen.
- **PER-022** [WRITE · P1] The sweep MUST NOT delete an unfinished job, whatever its age. Its age is counted from its last change.
- **PER-023** [WRITE · P1] The sweep MUST NOT delete the newest snapshot of any read. It is the last known good value.
- **PER-024** [READ-ONLY-SAFE · P2] Expired panel sessions are removed by the same sweep. An expired session is refused even before it is removed.

## 4. Write jobs and audit

- **PER-030** [WRITE · P1] A write job MUST record, before anything is sent: which area and which write; the body; any lead-in requests and how many of them were acknowledged; which read verifies it; the paths it changes and the values expected there; the body that would undo it; the snapshots taken; live or simulated; and the host key in force. This is what makes recovery after a crash possible ([08](08-write-safety.md)).
- **PER-031** [WRITE · P1] While it runs, a job MUST also record: its state, the time of the first send, whether an undo was attempted, the end of the lockout, the undo deadline, the reason for an undo, the result of the connection check, and links between a job and the job that undoes it.
- **PER-032** [WRITE · P1] Creating a job and checking that no other job is in flight MUST be one atomic step in the store.
- **PER-033** [WRITE · P1] Every change of the undo state MUST be conditional on the state it expects to leave. If two actors race (user and timer), exactly one wins.
- **PER-034** [WRITE · P2] Cut error text at 500 characters before storing it, and mask secrets first.
- **PER-035** [WRITE · P1] Passwords that a job no longer needs MUST be removed from its stored bodies. Two of the source's upgrades remove passwords that older versions had stored, so treat old data as suspect too.
- **PER-036** [WRITE · P2] The change history shows the newest rows first, at most 100 per request, and older ones by asking for rows before a given number.

## 5. Nightly backup

- **PER-040** [READ-ONLY-SAFE · P2] Make one backup a day at 03:30 local time. If the software starts on a day without a backup, make it then. Work out the next time from the calendar, not by adding 24 hours, so daylight-saving changes do not shift it.
- **PER-041** [READ-ONLY-SAFE · P2] A backup MUST NOT read from the router.
- **PER-042** [READ-ONLY-SAFE · P2] Each backup has two files named by local date: a complete copy of the store, and a readable reference export.
- **PER-043** [READ-ONLY-SAFE · P2] The reference export holds, for each router read, the newer of the in-memory copy and the last snapshot, with its time, where it came from and the firmware if known. It MUST NOT contain passwords, and it MUST be marked as for reference only. It is not an input for any write.
- **PER-044** [READ-ONLY-SAFE · P2] Write each file under a temporary name and rename it when complete. Write the full copy last: its presence means that today's backup is done.
- **PER-045** [READ-ONLY-SAFE · P2] The backup folder and files MUST be private to the owner (on systems with permission bits: folder 0700, files 0600). The full copy can hold Wi-Fi and dial-up passwords taken from snapshots.
- **PER-046** [WRITE · P1] The copy (not the live store) MUST be marked "writes stopped", with a reason that says it was restored from the backup of that date. If writes were already stopped, keep the earlier reason too. Reason: a restored store may be older than a stop, a lock or a router change.
- **PER-047** [READ-ONLY-SAFE · P2] Keep the newest 14 files of each kind. Remove leftover temporary files of a killed backup. Never touch other files in the folder.
- **PER-048** [READ-ONLY-SAFE · P2] A failed backup MUST be logged, MUST clean up its temporary files, MUST NOT delete older backups and MUST NOT stop the software. The next night tries again.
- **PER-049** [READ-ONLY-SAFE · P3] Release memory used by the copy afterwards. The source saw about 5 MB kept by its database engine.

### Restoring

There is no restore function in the interface. The user stops the software, replaces the store with a copy, removes the engine's side files and starts it again.

- **PER-050** [READ-ONLY-SAFE · P2] Document the restore procedure, including the side files of the storage engine.
- **PER-051** [WRITE · P1] After a restore, the user MUST check the router's settings before clearing the write stop. The restored store brings back that night's login lock and unfinished jobs, and loses newer ones. A restore MUST NOT be offered as a way around a lock.

## 6. Limits of the source

- No encryption at rest. Protection is by file permissions only, and on Windows by the folder the user picks.
- No export or import of settings between installations.
- The full backup copy is on the same disk unless the user copies it away.
