# 07. Polling, caching, queueing and staleness

The router handles one admin session and answers one request at a time, slowly. This file specifies how the software keeps screens current without loading the router. The session and its request queue are in [04](04-session-lifecycle.md#9-order-of-requests). Which read belongs to which tier is in the [read catalogue](05-read-catalogue.md).

## 1. Principles

- **POL-001** [READ-ONLY-SAFE · P1] Router traffic MUST be driven by demand. When no screen is open and no job runs, the software sends no router reads. The connection history does not count, because it only looks at cached values ([10b](10b-diagnostics-and-history.md#41-sampling)).
- **POL-002** [READ-ONLY-SAFE · P1] All parts of the software MUST share one read cache, so that ten viewers cost the router as much as one.
- **POL-003** [READ-ONLY-SAFE · P1] At least 400 ms MUST pass between the end of one request and the start of the next. All requests run one after another. Upstream clients use the same spacing (UP). The project read 60 values in a row this way without an error (DEV).
- **POL-004** [READ-ONLY-SAFE · P1] No read may be repeated within its window, whoever asks. Windows:

| Tier | Window | Reads |
|---|---|---|
| Fast | 30 s | client list `0x4012`, client speeds `0x4014`, node list `0x400F`, node speeds `0x422F`, internet status `0x400C` |
| Slow | 5 min | every other cached read |
| Never cached | none | reads that carry a secret for display, and reads made for a write check |

The project calls 30 s the fastest loop it accepts until a measurement shows the router copes with more (SW).

## 2. Cost on a real unit

DEV, M4R v2, firmware 1.8.2, one session, gap included:

| Measure | Value |
|---|---|
| Login plus first read (discovery, SSH, token, firmware check, feature list) | 5.7 s |
| One read | median 0.65 s, minimum 0.4 s, maximum 3.9 s |
| The five fast reads | 13.3 s, 12 KB of JSON |
| Slowest reads | client list for address cloning `0x4293` 3.9 s; `0x4239` 3.5 s; client list 3.3 s; internet status 3.3 s; node list 3.2 s; node speeds 2.6 s |
| All 60 registered reads | 64.5 s, 22 KB |

A screen that needs all five fast reads therefore keeps the link busy for almost half of every 30 s window. That is the reason for the stale-while-refresh rules below.

- **POL-005** [READ-ONLY-SAFE · P2] A screen SHOULD request only the reads it shows. Splitting an overview into cards that each wait only for their own reads lowered the hourly count with one open overview from 612 to 492 (calculated by the project).

## 3. The read cache

A cached entry holds the value and the time it was read. A caller receives:

| Item | Meaning |
|---|---|
| Value | the decoded reply |
| Read time | when the router answered |
| Stale | the value is older than its window, or the router cannot be asked now |
| Refreshing | a newer value is already being fetched |

### 3.1 Answering a request

- **POL-010** [READ-ONLY-SAFE · P1] Answer a request for a cached read with the first rule that applies:

| # | Condition | Answer |
|---|---|---|
| 1 | The session may not be used (table below) and a value exists | the value, always marked stale, however new it is |
| 2 | The session may not be used and no value exists | "not available": session state, time of the next try, and whether the read is known to be absent |
| 3 | Value within its window, and not older than the caller's "read after" time if one was given | the value, not stale |
| 4 | The same read is already on its way | the old value, stale and refreshing, if section 3.2 allows it; otherwise wait and share the result (see POL-012) |
| 5 | The last try failed less than 10 s ago (20 s if section 3.2 allows the old value) | the value, stale; or "not available" |
| 6 | Section 3.2 allows the old value | the old value, stale and refreshing; start one background read |
| 7 | Otherwise | read now. On success the new value; on failure the old value, stale, or "not available" |

| Session state | May start a read |
|---|---|
| connected, or closed after idle time | yes; opens the session when needed |
| waiting to reconnect | only if nothing is cached; the read waits for the login |
| any other (locked, released, backing off, host key changed, blocked) | no |

- **POL-011** [READ-ONLY-SAFE · P1] A read that failed only because the session waits to reconnect MUST NOT start the failure pause of rule 5.
- **POL-012** [READ-ONLY-SAFE · P2] A caller that may only use an existing link MUST NOT make others share its read, because its failure mode is different.
- **POL-013** [READ-ONLY-SAFE · P1] When the router answers "not implemented" (status 12), remember it as absent, so that the interface can hide the feature instead of showing an error.
- **POL-014** [READ-ONLY-SAFE · P2] Offer a way to look at a cached value without causing a read.
- **POL-015** [READ-ONLY-SAFE · P3] Log every read that takes longer than 1 s, by name and duration only.

### 3.2 Stale-while-refresh

- **POL-020** [READ-ONLY-SAFE · P1] An expired value MAY be served at once while one background read runs, only if all of these hold:
  1. the caller is a screen, not a check, a diagnosis or a write;
  2. the value is less than 10 minutes old;
  3. it was read after the last invalidation of that read;
  4. it is not older than the caller's "read after" time;
  5. no write is unsettled: no change being applied, waiting or finished since the value was read, no quiet period after a write, no restart or optimisation watch, no undo.
- **POL-021** [READ-ONLY-SAFE · P2] Background reads have the lowest priority. A read for a user who waits goes first.
- **POL-022** [READ-ONLY-SAFE · P1] When a value is shown while stale, the interface MUST show when it was read. It MUST NOT present an old value as current.

### 3.3 Invalidation

- **POL-030** [WRITE · P1] When a write ends, successfully or not, drop the cached values it may have changed.
- **POL-031** [WRITE · P1] A read that was already on its way when the value was dropped MUST be delivered to those who wait for it but MUST NOT enter the cache, because it may show the state before the write.
- **POL-032** [WRITE · P1] Checks that belong to a write MUST read from the router, never from the cache. Values read back **after** the write may be stored in the cache. The snapshot taken **before** the write MUST NOT be.
- **POL-033** [WRITE · P1] During the quiet period after a write, and while a restart or optimisation is watched, serve only cached values, marked stale. If nothing is cached, answer "busy". User actions are never served from the cache and are refused.

### 3.4 Priority and abandoned requests

- **POL-040** [READ-ONLY-SAFE · P2] Reads for a newer screen request go before reads for an older one, so a user who changes screens does not wait for the previous screen.
- **POL-041** [READ-ONLY-SAFE · P2] When a caller goes away, its reads that were not yet sent MUST be dropped, unless another caller shares them. A request that is on the wire is never cut off.
- **POL-042** [READ-ONLY-SAFE · P2] A screen request waits at most 15 s for the router. After that it gets the cached value, marked stale, or an error.

### 3.5 Combining several reads

- **POL-045** [READ-ONLY-SAFE · P2] A view built from several reads carries: the oldest of their read times; stale if any is stale; refreshing only if every stale part is being refreshed.
- **POL-046** [READ-ONLY-SAFE · P2] A view MUST still work when an optional read is missing. Mark the affected fields as unknown. Only a missing main read makes the view unavailable.

## 4. Client-side polling

"Client" means the user interface, in whichever process it runs.

| What | Interval | Reaches the router |
|---|---|---|
| Session and job status | 5 s | no |
| Progress of a running write | 1 s | no |
| Screens with router data | 30 s, only while visible | at most as often as the windows allow |
| Client IPv6 addresses | 5 min | yes; the read makes the router ping its neighbours |
| Connection history | 60 s | no |

- **POL-050** [READ-ONLY-SAFE · P1] Polling MUST stop for screens that are not shown and SHOULD stop while the window is hidden. The source relies on its web library's default for hidden windows; it does not state a rule.
- **POL-051** [READ-ONLY-SAFE · P2] When an answer is "stale and refreshing", ask once more after 15 s. This covers the 13.3 s of the five fast reads. One follow-up only: if the second answer is still stale, wait for the next normal poll.
- **POL-052** [READ-ONLY-SAFE · P2] Do not show a "stale" label during the first 16 s of that wait. Show it at once when nothing is being refreshed.
- **POL-053** [READ-ONLY-SAFE · P2] Keep the previous content on screen while new data loads. Do not retry failed screen requests automatically; the next poll does it.
- **POL-054** [READ-ONLY-SAFE · P2] Client diagnosis is not repeated after 15 s, because its reads are never served while refreshing and a second request could reach the router.

## 5. Sequence for one expired screen

```mermaid
sequenceDiagram
  participant UI as Screen
  participant C as Read cache
  participant R as Router
  UI->>C: request view
  C-->>UI: old value, stale + refreshing
  C->>R: read A
  Note over C,R: at least 400 ms gap
  C->>R: read B
  R-->>C: replies
  Note over UI: 15 s later
  UI->>C: request view again
  C-->>UI: new value
```

## 6. Limits table

| Limit | Value | Reason |
|---|---|---|
| Gap between requests | 400 ms | upstream practice |
| Fast window | 30 s | caution towards the router |
| Slow window | 5 min | configuration rarely changes |
| Pause after a failed read | 10 s; 20 s when an old value exists | avoid a queue of timeouts |
| Oldest value served while refreshing | 10 min | older data would mislead |
| Longest wait of a screen request | 15 s | |
| Follow-up after a stale answer | 15 s | measured fast cycle |
| Server-side time for a cached view | 50 ms (95th percentile) | project budget |

## 7. Known weakness

The source can stop reading after the state "unreachable" and recover only through a scheduled wake-up or a manual action. See SES-091 in [04](04-session-lifecycle.md). An implementer should add an automatic slow retry instead.
