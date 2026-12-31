# 12. Login, server interface, configuration and setup

The source is a small server on the home network with a web interface. It therefore needs its own login, request checks and a listening address. A desktop app without a listening port needs only sections 3 to 5 and the rules on secrets and logs.

Compatibility with the source's setting names, addresses or file layout is not a goal. Evidence codes are defined in the [README](README.md#evidence-levels). Platform differences are in [12b](12b-platform-differences.md).

## 1. The product's own login

- **PNL-001** [READ-ONLY-SAFE · P1] If the software listens on a network, every request except a health check and the login calls MUST require a login. Without a configured password, nobody can log in, and the software says so.
- **PNL-002** [READ-ONLY-SAFE · P1] Store the password only as a slow salted hash. The source uses scrypt with N 16384, r 8, p 1, a 16-byte salt and a 64-byte result. When reading a stored hash, refuse parameters outside sane bounds (N a power of two up to 2^20, r up to 32, p up to 16), so a damaged setting cannot exhaust memory. Compare in constant time.
- **PNL-003** [READ-ONLY-SAFE · P1] After 5 attempts within 15 minutes, refuse all attempts for 15 minutes. Count an attempt before checking the password, so parallel guesses cannot slip through. A correct password resets the count. The count survives a restart. The refusal carries the time when it ends.
- **PNL-004** [READ-ONLY-SAFE · P1] A login creates a random 32-byte token. Give it to the browser in a cookie that scripts cannot read and that is never sent from other sites. Store only a keyed hash of it.
- **PNL-005** [READ-ONLY-SAFE · P2] A login lasts 7 days without use and 30 days at most. Record use at most once a minute, to avoid a storage write per request.
- **PNL-006** [READ-ONLY-SAFE · P1] Refuse any request that can change state if it lacks a custom header, or if its origin names another host. This stops other web pages from using the login.

Weak points of the source, which a new design should not repeat (AUT, from reading the code):

- The interface uses plain HTTP, so the password and cookie cross the local network unencrypted, and the cookie is not limited to encrypted connections.
- If the token-hashing key is not configured, a fixed built-in value is used.
- No browser security headers are set (no content policy, no framing rule).

## 2. Server interface

The capabilities, grouped. Names are yours to choose.

| Capability | Input | Output | Errors |
|---|---|---|---|
| Health | none, no login needed | running, live or simulated, enabled write areas. Nothing secret | none |
| Status | none | session state ([04](04-session-lifecycle.md)), mode, enabled areas, write stop, active job, unfinished jobs of the other mode | none |
| Release for the phone app | none | new status | conflict while a change is undecided or in flight |
| Resume | none | new status | conflict while the vendor app is known to hold the session |
| Accept a new host key | fingerprint the user saw | new status | invalid if it is not the pending one. Conflict while a write or a local-address change is open |
| Unlock the router login | router password, confirmation | new status | wrong password; too many attempts with retry time |
| Clear the write stop | typed word, job it refers to | new status | invalid word, or another job is the reason now |
| Read a feature | feature, sometimes a device | the data, when it was read, stale or not, refresh under way | unavailable, with the session state and retry time, when nothing can be shown |
| Change a feature | the wanted values | the job number | refused with a reason code ([08](08-write-safety.md)) |
| Follow a job | job number | state, changed paths, lockout end, error, undo state with deadline and checks | not found |
| Keep or undo | job number, sometimes a typed word | the job | conflict when it no longer waits; invalid when the word is missing |
| Change history | page size up to 100, older than a number | rows, newest first | none |
| Diagnosis, history, speed test, schedules, report, notes, bulk work | see [10](10-features.md) and [10b](10b-diagnostics-and-history.md) | | |

- **PNL-010** [READ-ONLY-SAFE · P1] Validate every input. Refuse unknown values. Never pass user text into a command, a query or a router body without a check.
- **PNL-011** [READ-ONLY-SAFE · P1] An unexpected fault returns a generic error. Details go to the log only.
- **PNL-012** [READ-ONLY-SAFE · P2] Live data MUST NOT be cached by browsers or proxies. Files whose names contain a hash of their contents may be cached forever. The entry page is checked every time.
- **PNL-013** [READ-ONLY-SAFE · P3] Compress replies larger than 4,096 bytes.
- **PNL-014** [READ-ONLY-SAFE · P1] When a request ends early because the user left, drop its waiting router reads ([07](07-polling-and-caching.md)). A change that was accepted continues.
- **PNL-015** [WRITE · P1] To protect the user from cutting off their own device, find the requesting device by the address of the connection and by the host's neighbour table. Never trust an address in a request header.

## 3. Router credentials and unlock

- **PNL-020** [READ-ONLY-SAFE · P1] Use the router password exactly as typed. Do not trim it. Trim the account e-mail.
- **PNL-021** [READ-ONLY-SAFE · P1] After a refused router login, unlocking needs all of this: 15 minutes since the refusal, the correct configured password typed again, and the user's confirmation that it works in the vendor's app. Unlocking only compares. It does not log in. Three wrong entries within 15 minutes block unlocking for 1 hour.
- **PNL-022** [READ-ONLY-SAFE · P2] Record each unlock in the change history.

## 4. Configuration

| Setting | Default | Rules |
|---|---|---|
| Router address | none | IPv4 |
| Account e-mail, password | none | secret |
| Live or simulated | simulated | see PNL-030 |
| Allowed write areas | none | list of known names. Any other name is an error. No word for "all" |
| Which mode the write areas were chosen for | unset | simulated or live |
| Listening address and port | address: must be set for production use; port 47780 | see PNL-032 |
| Own password hash, token key | none | secret |
| Time zone | system | for schedules and backups |
| Speed test | on | can be switched off, which removes the feature |
| Diagnosis targets | see [10b](10b-diagnostics-and-history.md) | literal addresses or a plain host name. The vendor's hosts are refused |
| Data folder | beside the program | |

- **PNL-030** [READ-ONLY-SAFE · P1] The default is the simulated router. Live operation MUST be a separate, deliberate choice. The source refuses "live" in its general settings file, so a copied file or a developer tool can never reach a real router by accident.
- **PNL-031** [WRITE · P1] Write areas that were allowed for the simulator MUST NOT apply to a real router. The user has to choose again.
- **PNL-032** [READ-ONLY-SAFE · P1] A production start MUST refuse to listen on all interfaces, in any spelling of that address. If the configured address is not one of the computer's own, stop with a clear explanation.
- **PNL-033** [READ-ONLY-SAFE · P2] A wrong setting stops the start with a message that names the setting. It never prints secret values.
- **PNL-034** [WRITE · P1] A new kind of write in a later version MUST stay off until the user allows it by name.

## 5. Logs and secrets

- **PNL-040** [READ-ONLY-SAFE · P1] Mask secrets in every log line: the configured secrets, and secrets typed at run time, in plain, lower-case (e-mail), Base64 and JSON-escaped form. Replace longer secrets first. Look inside error objects and up to 5 nested causes.
- **PNL-041** [READ-ONLY-SAFE · P1] Then mask everything that looks like a MAC address.
- **PNL-042** [READ-ONLY-SAFE · P2] Log at start: listening address, live or simulated, and the allowed write areas.

## 6. Start and stop

1. Read and check the settings. Register secrets for masking.
2. Claim the data store ([11](11-persistence.md)). Exit if another copy holds it.
3. Open the store and upgrade its layout.
4. Run the retention sweep and plan the next one.
5. Create the router session, the write gate and the background tasks. Resume unfinished jobs.
6. Back up if today's copy is missing.
7. Start listening.

- **PNL-050** [READ-ONLY-SAFE · P1] Follow this order. In particular, nothing may contact the router before the claim in step 2.
- **PNL-051** [READ-ONLY-SAFE · P1] On a normal stop, close the router session so the vendor's app can log in, then exit. Allow up to 30 seconds.
- **PNL-052** [READ-ONLY-SAFE · P2] After an unexpected fatal fault, log it and exit, so that a supervisor can restart the software. Do not continue in an unknown state.

## 7. First-time setup

The source asks its questions in a terminal. A desktop app would use a window. The rules are the same.

- **PNL-060** [READ-ONLY-SAFE · P1] Ask everything first and save at the end. Cancelling changes nothing.
- **PNL-061** [READ-ONLY-SAFE · P1] Setup may send only the discovery datagram ([02](02-discovery-and-ssh.md)). It MUST NOT connect or log in.
- **PNL-062** [READ-ONLY-SAFE · P1] Send discovery only to `192.168.68.1` and to the first address of each private IPv4 network this computer is on. Offer the units that answered. Prefer the saved address, then the first answer. The user may type another address.
- **PNL-063** [READ-ONLY-SAFE · P1] Before asking for the account password, say that the router checks it locally, that it is not sent to the vendor's cloud, and that a wrong one blocks logins for at least 15 minutes. Ask for it twice, hidden. On a later setup, an empty entry keeps the saved one.
- **PNL-064** [WRITE · P1] Offer the write permission as: nothing (default), everyday changes, everything (with a second confirmation on a real router), or one by one. When the user goes from simulated to live, start from "nothing" again.
- **PNL-065** [READ-ONLY-SAFE · P2] The product's own password has at least 8 characters.
- **PNL-066** [READ-ONLY-SAFE · P2] Ask who may open it: this computer only (default), or other devices at home. For the second, offer this computer's private addresses, first those in the router's network. List virtual, container and tunnel adapters last.
- **PNL-067** [READ-ONLY-SAFE · P1] Save atomically and readable only by the owner. Keep unknown lines of an existing settings file. Read the result back before replacing the file, and refuse a value that cannot be stored exactly.
- **PNL-068** [READ-ONLY-SAFE · P1] When switching to live, write the live choice last. When leaving live, write it first. A failure in between then leaves the simulator active.
- **PNL-069** [WRITE · P1] Warn before setup continues on a live installation: a change that still waits for a decision must be answered first, because the software cannot undo anything while stopped.
- **PNL-070** [READ-ONLY-SAFE · P2] At the end, tell the user to reserve this computer's address in the router if other devices use it. If writes are allowed, tell them to note the internet login and Wi-Fi passwords first and to begin with something small.

## 8. Starting by hand

- **PNL-080** [READ-ONLY-SAFE · P2] A launcher runs setup if it was never completed, then starts the software and opens the interface once the health check answers. It waits at most 60 seconds and checks every 500 ms.
- **PNL-081** [READ-ONLY-SAFE · P2] If the software already runs in the same mode, only open the interface. If it runs in the other mode, refuse and say so.
- **PNL-082** [READ-ONLY-SAFE · P2] If the configured private address is not present yet, wait up to 60 seconds, looking every 2 seconds. If the computer has exactly one address in the same /24 network instead, use that for this run only and tell the user to save it.
- **PNL-083** [READ-ONLY-SAFE · P3] A port that is taken or reserved gives a message that names the port and how to change it.
