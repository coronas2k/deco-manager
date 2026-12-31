# 01. System overview

The software lets a household see and manage its TP-Link Deco mesh from its own computer. It talks to the main unit over the home network in the way the vendor's phone app does, and it does not use the vendor's cloud. This file shows the parts, how data moves, whom each part may trust, and what happens from start to stop.

The parts below describe responsibilities. They are not a proposal for how to divide your code. Evidence codes are defined in the [README](README.md#evidence-levels).

## 1. Parts and responsibilities

```mermaid
flowchart LR
  U[User's screen] <--> I[Own interface<br/>login, checks]
  I <--> F[Feature views<br/>parse, combine, hide secrets]
  F <--> C[Read cache<br/>age limits, sharing]
  I --> G[Write gate<br/>policy, snapshot, verify, undo]
  G --> P
  C --> P[Request port<br/>opcode rules]
  P --> S[Router session<br/>one queue, one link, lock, back-off]
  S <--> R[(Main unit)]
  H[Host probes<br/>echo, trace, name lookup] --> N[(Internet)]
  H --> R
  X[Diagnosis and history] --> H
  X --> C
  D[(Local store)] --- G
  D --- S
  D --- X
```

| Responsibility | Does | Does not | File |
|---|---|---|---|
| Discovery and transport | finds the port, opens SSH, frames, checks sums | decide whether to log in | [02](02-discovery-and-ssh.md), [03](03-framing-and-exchange.md) |
| Session | one link, one queue, login lock, host key, back-off, release | know what a request means | [04](04-session-lifecycle.md) |
| Request port | refuses forbidden numbers and unapproved writes | contact the router on its own | [08](08-write-safety.md) |
| Read cache | shares and ages values | refresh without a caller | [07](07-polling-and-caching.md) |
| Feature views | parse, normalise, remove secrets | send raw router data to a screen | [05](05-read-catalogue.md), [06](06-normalisation.md), [10](10-features.md) |
| Write gate | everything about a change | trust an acknowledgement | [08](08-write-safety.md), [09](09-write-catalogue.md) |
| Diagnosis, history, speed test | probes from the host, rules, samples | log in to the router for a sample | [10b](10b-diagnostics-and-history.md) |
| Store | jobs, snapshots, audit, samples, lock, key | hold the router password | [11](11-persistence.md) |
| Own interface | login, validation, configuration, setup | expose anything without a login except health | [12](12-panel-platform.md) |
| Screens | show, ask, confirm | show an unconfirmed value | [13](13-client-behaviour.md) |

- **SYS-001** [READ-ONLY-SAFE · P1] There MUST be exactly one path to the router, through the session. Screens, background work and tools all use it.
- **SYS-002** [READ-ONLY-SAFE · P1] The software MUST NOT contact the vendor's cloud or website. It has no account login there.
- **SYS-003** [READ-ONLY-SAFE · P1] A read-only product leaves out the write gate and everything that is tagged WRITE. It MUST then refuse every opcode outside its read list at the request port, so that no mistake elsewhere can change the router.

## 2. How a screen gets its data

1. The screen asks for a feature. The own interface checks the login.
2. The feature view asks the cache for the reads it needs.
3. The cache answers with a fresh value, or with an old one while it starts a refresh, or it waits ([07](07-polling-and-caching.md)).
4. For a needed read the session takes the request into its queue. If there is no link it runs discovery, checks lock, key and back-off, logs in, gets a token and reads the unit list for the firmware rule.
5. The request is framed and sent. The reply is assembled, checked and parsed as JSON.
6. The view normalises the values, removes secrets, and adds the time of the read.
7. The screen shows the values and their age. It asks again after its interval, as long as it is visible.

After two minutes without a request, the link is closed.

- **SYS-010** [READ-ONLY-SAFE · P1] No router traffic without a reason: a visible screen, a user's action, a running change or a due schedule.
- **SYS-011** [READ-ONLY-SAFE · P1] Every value shown can be traced to the time it was read.

## 3. How a change runs

1. The user edits a form and confirms, with a typed word where needed.
2. The software reads the present state again and builds the smallest body.
3. The gate checks policy, takes a snapshot, sends once, waits if the model needs it, and reads back.
4. For a change that can cut the internet, it then watches the line and asks the user to keep the change. Otherwise, or without an answer, it restores the old state.
5. The result goes to the change history.

The details are in [08](08-write-safety.md).

## 4. Trust boundaries

| Boundary | Threat | Protection |
|---|---|---|
| Software to router | another device answers at the router's address and collects the password | host key stored at first use; no password to an unknown key |
| Router to software | broken or unexpected data | length limits, checksums, every field optional, no crash on odd types |
| Router data to screen | Wi-Fi and provider passwords, vendor account data in ordinary replies | removal when parsing; the test on complete output |
| Browser to own interface | other people on the network; other web pages | login, limit on attempts, origin check |
| User input to host tools | command injection | argument lists, strict targets, no shell |
| User input to the router | wrong or harmful bodies | allow-list of shapes, validation, never-send list |
| Files on disk | other users of the computer | private permissions; secrets not in the store |
| Logs | secrets, household data | masking of secrets and MAC addresses |
| Internet | tracking, vendor contact | only the diagnosis targets and, on request, the speed-test provider |

- **SYS-020** [READ-ONLY-SAFE · P1] Treat each side of each boundary as in the table.
- **SYS-021** [READ-ONLY-SAFE · P2] Tell the user which outside hosts the software contacts and when: the diagnosis targets once a minute while it runs, a name lookup during a diagnosis, and the speed-test provider when the user starts a test.

What the host key check cannot do: on the test model the key changes at each restart (DEV), so users will get used to accepting new keys. Show the fingerprint and the likely reason, and make accepting a deliberate act.

## 5. Life of the process

```mermaid
stateDiagram-v2
  [*] --> Checking: start
  Checking --> [*]: bad settings, or store in use
  Checking --> Recovering: store claimed
  Recovering --> Running: unfinished jobs handled, old data swept
  Running --> Running: screens, samples, schedules, nightly backup
  Running --> Stopping: stop signal or window closed
  Stopping --> [*]: running request done, router session released
```

- At start nothing contacts the router, unless an unfinished job needs a check.
- While running, background work that does not touch the router continues: a connection sample each minute, a sweep every 6 hours, a backup each night.
- A forced kill loses no accepted change: its record is in the store and the next start deals with it. The router may hold the admin session for an unknown time.

## 6. Two routers: real and simulated

The software can run against a simulator with the same protocol ([14](14-test-and-simulator.md)). Mode, store, host key and write permissions are separate for the two.

- **SYS-030** [READ-ONLY-SAFE · P2] The mode is fixed while the software runs and always visible.

## 7. Scale and limits

One mesh, one router address, one set of router credentials, one household. The test installation had two units. Lists are limited by the router (for example 64 reservations). Nothing in the source supports several meshes or several users with different rights.
