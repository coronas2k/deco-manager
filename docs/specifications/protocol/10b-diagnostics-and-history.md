# 10b. Diagnostics, connection history and speed test

This file covers four related features: the connectivity check used after risky changes, the on-demand network diagnosis, the background connection history, and the internet speed test. All of them are read-only towards the router.

Read [04 Session lifecycle](04-session-lifecycle.md) and [07 Polling and caching](07-polling-and-caching.md) first: the "fresh read" and "stale" terms come from there. Evidence codes are defined in the [README](README.md#evidence-levels).

## 1. Where the evidence comes from

The router offers no local ping, traceroute, resolver test or system log over this protocol (UP and INF: none exists in the vendor app's opcode table or in an independent catalogue for another model). So active probes run on the **panel host**, and the router contributes only its own status fields.

- **DIA-001** [READ-ONLY-SAFE · P1] Active probes (echo, route trace, large-packet test, name lookup, throughput) MUST run on the computer that hosts the software, never through the router protocol.
- **DIA-002** [READ-ONLY-SAFE · P1] A probe that cannot run on this host (tool missing, permission denied) MUST be reported as "unavailable". It MUST NOT count as packet loss or as a failed link.
- **DIA-003** [READ-ONLY-SAFE · P1] Probe targets MUST be IPv4 literals, IPv6 literals or strictly validated host names. Anything else MUST be refused before a tool starts. A value that starts with a hyphen MUST never reach a command line.
- **DIA-004** [READ-ONLY-SAFE · P1] External tools MUST be started with an argument list, never through a shell, with a minimal environment (search path, and a fixed neutral locale where the platform supports one). The panel's own environment holds secrets and MUST NOT be passed on.
- **DIA-005** [READ-ONLY-SAFE · P2] No default or configured probe target may be a host name that belongs to the router vendor. Defaults used by the source: two public IPv4 resolvers (`1.1.1.1`, `8.8.8.8`), one public IPv6 resolver (`2606:4700:4700::1111`) and the lookup name `example.com`. Targets are configurable.
- **DIA-006** [READ-ONLY-SAFE · P2] The software MUST NOT contact the modem or optical terminal in front of the router. With PPPoE on the router, a request to the usual modem address would travel into the provider's network (INF).

### 1.1 Probe definitions

| Probe | Parameters | Result |
|---|---|---|
| Single echo | 1 packet, 3 s wait, IPv4 only | answered, silent, or unavailable |
| Echo series | 5 packets, 200 ms apart, 2 s wait for the last, tool killed 2 s after its expected end | sent, received, loss %, min/avg/max round trip in ms, "too big" flag, MTU named by the path, "no route" flag |
| Large echo | 1 packet, chosen payload, do-not-fragment set | same as the series |
| Route trace | numeric output, at most 8 hops, 25 s total | hop number, address or silent, round trip; "target reached"; path MTU if the tool reports one |
| Name lookup | address (A) query at a named server or the system's servers, one try, 3 s | success or failure, time, address count, error code |

- **DIA-010** [READ-ONLY-SAFE · P1] A silent target MUST be reported as a completed series with 100 % loss, which is different from "unavailable".
- **DIA-011** [READ-ONLY-SAFE · P2] A route trace that runs out of time MUST keep the hops already reported.
- **DIA-012** [READ-ONLY-SAFE · P2] On start, the software SHOULD test once whether it can ping the loopback address and record how: privileged, unprivileged sockets, or not at all. The diagnosis result carries this value so a user can tell a host limitation from a network fault.
- **DIA-013** [READ-ONLY-SAFE · P3] On Windows, success MUST be decided from reply lines, not from the exit status: the system tool can exit successfully when an intermediate host reports "unreachable". Recognise reply lines by shape (a number with a unit after an equals or less-than sign, on an unindented line) because the text is localised. Count "less than 1 ms" as 0.5 ms.
- **DIA-014** [READ-ONLY-SAFE · P3] On Windows, a do-not-fragment test over IPv6 MUST be "unavailable", because the tool offers the option for IPv4 only. The trace tool there reports no path MTU. The "too big" and "no route" flags are recognised only from English text; in another language they degrade to plain loss.

## 2. Connectivity check

A short check with one result per step. The write gate uses it to decide whether a change broke the internet ([08 Write safety](08-write-safety.md)). It is itself read-only.

| Step | Pass | Warn | Fail | Unknown / skipped |
|---|---|---|---|---|
| Router says online | IPv4 internet status is `online` and the dial status is `connected` or absent | | any other reply | unknown: the read failed |
| WAN address | address and gateway present | address but no gateway, on a tunnel connection | no address; or no gateway on a plain connection | unknown: the read failed |
| Gateway echo | gateway answers one echo | silent gateway on a tunnel connection | silent gateway on a plain connection | skipped: no usable IPv4 gateway, or this host cannot ping |
| Name lookup | the test name resolves | | it does not resolve | |

"Tunnel connection" means the connection type is `pppoe`, `l2tp` or `pptp`. There the gateway is the provider's peer, which often ignores echo requests (INF, not tested by that project).

- **DIA-020** [READ-ONLY-SAFE · P2] The check MUST return the time and the steps in the fixed order above. The overall result is good when no step failed. Warnings, skipped steps and unknown steps do not make it bad.
- **DIA-021** [READ-ONLY-SAFE · P2] An unreadable router MUST be "unknown", not a failure, and the lookup MUST still run.

## 3. Network diagnosis

### 3.1 Running it

- **DIA-030** [READ-ONLY-SAFE · P1] Only one run may exist at a time. A second request during a run MUST join it and receive the same result.
- **DIA-031** [READ-ONLY-SAFE · P1] A new run within 30 s of the end of the previous run MUST be refused with the time at which it is allowed.
- **DIA-032** [READ-ONLY-SAFE · P1] A run MUST ask the router again. The internet status read (`0x400C`) goes first and is the only read that may open a login. If it does not produce a value read during this run, the run MUST NOT send any other read and uses cached values for display only. This avoids a queue of timeouts against a router that is not there.
- **DIA-033** [READ-ONLY-SAFE · P1] After a successful first read, request the IPv4 settings (`0x4004`), IPv6 settings (`0x4006`), node list (`0x400F`), backhaul signal list (`0x4094`) and WAN port information (`0x4242`), over the existing link only. If the link drops in between, do not log in again.
- **DIA-034** [READ-ONLY-SAFE · P1] A value counts as "from this run" only if it is not stale and was read at or after the start of the run. Older values MUST NOT influence the verdict.
- **DIA-035** [READ-ONLY-SAFE · P2] When a router-based check has no result from this run but an older value would give one, show the older finding with its age and force its status to "unknown".
- **DIA-036** [READ-ONLY-SAFE · P2] Probe addresses MAY be taken from cached replies of any age, because the answer to a probe is current either way. Use the router's reported LAN address, else the configured address.
- **DIA-037** [READ-ONLY-SAFE · P2] After the router reads, run in parallel: echo to the router, echo to the WAN gateway (from `0x400C`, else `0x4004`), echo to each public target, one trace to the first public IPv4 target, and lookups of the test name at the router, at the first public IPv4 target, and at the provider's first DNS server.
- **DIA-038** [READ-ONLY-SAFE · P2] Then, if a public IPv4 target answered, send one do-not-fragment echo to it. Payload = WAN MTU minus 28 bytes (IPv4 and ICMP headers). Use the MTU from `0x4004`, or 1480 if it is missing.
- **DIA-039** [READ-ONLY-SAFE · P1] A run MUST always end with a verdict, also when nothing could be read or probed. An exception inside a probe counts as "unavailable".

The result contains: start and end time, how this host can ping, the age of the oldest router value and whether any was stale, the list of checks, and the verdict. Each check has a stable identifier, its layer, a status, a short name, one line of evidence text, and its measured values. The evidence text MUST NOT contain credentials.

Check statuses: `pass`, `warn`, `fail`, `unknown` (nothing to judge), `unavailable` (this host cannot test it). The last two are never a fault.

### 3.2 Judging an echo series

| Condition, first match | Status |
|---|---|
| Not run | unknown |
| Host cannot ping | unavailable |
| No reply at all | fail |
| Loss at least 20 %, or average round trip at least 150 ms | warn |
| Otherwise | pass |

### 3.3 Layers and rules

Layers are ordered from the panel host outwards. The order decides the verdict.

**Layer 1, panel host link**

| Condition | Status |
|---|---|
| No non-loopback IPv4 address on this host | fail |
| An address exists, the router's address is known, and none shares its subnet | warn |
| Otherwise | pass |

**Layer 2, router on the LAN.** Two checks.

| Check | Condition | Status |
|---|---|---|
| Echo to the router | series result is not "fail" | the series result |
| | no reply, but something was read from the router in this run | warn (up, but does not answer echo) |
| | no reply and nothing read in this run | fail (unreachable) |
| Router status read | at least one value from this run | pass |
| | only older values, or none | warn; it may be locked, released, or in use by the phone app |

**Layer 3, mesh.** One check for each node in the node list, first match:

| Condition | Status, reason |
|---|---|
| Membership (`group_status`) present and not `connected`, or cause (`inet_error_msg`) is one of `disconnected`, `disconnected_master`, `isolated`, `loop`, `loop_lan`, `plc`, `plc_backhaul_disconnected` | fail, with that cause (or `disconnected` if the cause is another value) |
| Cause is `weak` or `low_connection` | warn, with that cause |
| Satellite with a wireless backhaul whose level is above 0 and below 2 | warn, weak backhaul |
| Satellite whose slow-link flag (`speed_diagnose`) is true | warn, slow wired backhaul |
| Otherwise | pass |

Backhaul type: `connection_type` contains `wired` means wired. Otherwise `band5`, else `band2_4`, means wireless on that band. Level: the node's entry in `0x4094`, else the `signal_level` value for that band in the node list. Level 0 means "no reading" and is never weak.

**Layer 4, WAN port**

| Condition | Status |
|---|---|
| Internet status not read and the main node gives no cause | unknown |
| `link_status` is `unplugged`, or the main node's cause is `unplugged` or `fixed_wan_port_unplugged` | fail |
| Port reads as connected but there is no WAN address and the session is not `connected`, or the "no reply" condition of layer 5 holds | unknown |
| Otherwise | pass |

The third row exists because the M4R v2 kept reporting `plugged` with the cable pulled out (DEV).

**Layer 5, provider session.** Definitions:

- "No reply": no WAN address, and either the main node's cause is `without_ip_pppoe_not_respond` or the IPv4 error code is -2103.
- "Public targets dead": this host can ping, and no public IPv4 target answered.

First match wins:

| Condition | Status, reason |
|---|---|
| Main node's cause is `pppoe`, `without_ip_pppoe` or `without_ip_pppoe_not_respond`, unless the session is `connected` with an address and the public targets are not dead | fail; "no reply" if defined above, else "no session" |
| Internet status not read | unknown |
| Dial status `connecting` or `disconnecting`, and either there is an address or the public targets are not dead | unknown (settling; run again shortly) |
| Dial status `connecting` or `disconnecting` otherwise | fail (see reason below) |
| Dial status `disconnected`, or a tunnel connection that is not `connected` and has no address | fail (see reason below) |
| No WAN address | fail, "no address" |
| Otherwise | pass |

Reason for the two "see below" rows: error code -2101 means "credentials refused"; else "no reply" if defined above; else "no session". A non-zero error code is explained in words with the table in section 3.5.

**Layer 6, provider gateway.** "Router blames the provider" means: internet status was read, dial status is `connected`, and either IPv4 internet status is `offline` or the main node's cause is one of `isp`, `once_online`, `with_ip_pppoe`, `with_ip_dynamic_ip`, `with_ip_static_ip`, `with_ip_l2tp`, `with_ip_pptp`. "Internet works" means a public IPv4 target answered, or this host cannot ping and the direct lookup at the public resolver succeeded.

| Condition | Status |
|---|---|
| Gateway answers | pass |
| No gateway address, or this host cannot ping | fail if the router blames the provider and the internet does not work; else unknown |
| Silent, tunnel connection | same rule as the row above |
| Silent, plain connection | warn if the internet works; else fail |

The failure reason is "provider side" when the router blames the provider, otherwise "gateway silent".

**Layer 7, beyond the provider**

| Condition | Status |
|---|---|
| No target configured | unknown |
| This host cannot ping | pass if the direct lookup succeeded, else unavailable |
| No public IPv4 target answered | fail |
| An answering target has a "warn" series | warn, lossy or slow |
| Otherwise | pass |

The route trace is a second check on this layer. It is evidence only: pass if the target was reached, else unknown, or unavailable. Silent hops are normal, so it never fails or warns.

**Layer 8, names**

| Lookup at the router | Lookup at the public resolver | Status |
|---|---|---|
| not known | any | unknown |
| works | fails | warn (direct lookups blocked) |
| works | works or not known | pass |
| fails | works | fail (router or provider resolver) |
| fails | fails | fail if the internet works, else warn (a consequence of the outage) |
| fails | not known | unknown |

"Not known" means not run or unavailable. The lookup at the provider's server is shown but not judged.

**Layer 9, IPv6**

| Condition | Status |
|---|---|
| IPv6 not read, or off | unknown |
| On, and the router says IPv6 is `offline` | fail |
| On, at least one IPv6 target was tried with a route, and none answered | fail |
| On, internet status read | pass |
| On, internet status not read | unknown |

A host without an IPv6 route is not evidence against the line.

**Layer 10, path quality.** Two checks.

| Check | Condition | Status |
|---|---|---|
| Path MTU | not run | unknown |
| | host cannot send it | unavailable |
| | the large echo was answered | pass |
| | refused as too big, or silent although small echoes work | warn |
| WAN link speed | neither internet status nor a main node was read | unknown |
| | the slow-link flag is set on the internet status or main node, or the linked WAN port runs below 1000 Mbps | warn |
| | otherwise | pass |

The WAN port speed is `ethernet_physical_speed` of the port whose number equals `linked_port` in `0x4242`.

- **DIA-040** [READ-ONLY-SAFE · P1] The checks MUST follow the tables in this section.
- **DIA-041** [READ-ONLY-SAFE · P1] `link_status = plugged` MUST NOT be used as proof that a cable is present while there is no session.

### 3.4 Verdict

- **DIA-050** [READ-ONLY-SAFE · P1] Sort the checks by layer, keeping the original order inside a layer. The first `fail` decides the verdict. If there is none, the first `warn` decides it.
- **DIA-051** [READ-ONLY-SAFE · P1] With no `fail` and no `warn`: the outcome is "healthy" only if both the router status read and the "beyond the provider" check passed. Otherwise it is "inconclusive", and the verdict lists every check that was unknown or unavailable.
- **DIA-052** [READ-ONLY-SAFE · P2] The verdict MUST contain the outcome (`healthy`, `warning`, `problem`, `inconclusive`), the deciding layer, a title, an explanation, a list of actions, and the identifiers of the checks it rests on.

What each verdict must tell the user:

| Deciding finding | Information and advice to convey |
|---|---|
| Host has no network | All later tests were skipped. The user should look at the network connection of the host. For a container: share the network of the host. |
| Host on another subnet | Router checks may not work from here. Join the router's network or correct the configured address. |
| Router unreachable | The state of everything behind the router is unknown. Causes to name: no power, a cable, a router that is still starting, a changed LAN address. |
| Router up but ignores echo | No action needed. |
| Router status unreadable | The result rests on the tests of the host. Likely causes: the vendor app is logged in, or a recent change made the router close its control port for some minutes. |
| Node off the mesh, loop, weak or slow backhaul | Name the node. Give the matching remedy: power, unplug the loop, move closer, or use a better cable. |
| WAN port without link | Cable loose or broken, or modem off. Check the modem's power and LAN light first. |
| No reply from the provider | Three possible causes: the cable to the modem, the modem or its line, the provider. Say that the router can report a cable that is not there. |
| Credentials refused | Check the account details. Warn against repeated tries, because some providers lock accounts. |
| No WAN address | Check the connection type, then the provider. |
| No session (other) | Check cable, then modem lights, then provider, in that order. |
| Provider side | The session is up but carries no traffic; contact the provider. |
| Gateway silent | Neither the gateway nor anything beyond answers. |
| Nothing beyond, gateway answers | The fault is past the home line. |
| Nothing beyond, session passed | The router looks fine but no public address answers. |
| Nothing beyond, session not known | The cause cannot be placed. Close the vendor app and run again. |
| Lossy or slow | Run again to see if it persists. |
| Names fail at the router | Check the DNS servers set on the router. |
| Names fail everywhere | DNS traffic may be blocked by a filter. |
| Direct lookups blocked | No action needed. |
| IPv6 broken | IPv4 works. Compare the settings with the provider's, or turn IPv6 off. |
| Low WAN speed, low MTU | Check the cable and port; compare the MTU with the provider's value. |

### 3.5 Router cause values and dial error codes

`inet_error_msg` appears on each node in the node list. Values and meanings come from the vendor app's handling (UP); the ones marked DEV were seen on the M4R v2.

| Value | Meaning |
|---|---|
| `well` (DEV) | healthy |
| `unplugged` (DEV, in one sample only) | WAN cable missing |
| `fixed_wan_port_unplugged` | the port fixed as WAN has no cable |
| `pppoe`, `without_ip_pppoe` | no PPPoE session, no address |
| `without_ip_pppoe_not_respond` (DEV) | the PPPoE server does not answer |
| `with_ip_pppoe` (DEV) | session trouble with an address; also seen for a short time during a cable pull, without an address |
| `with_ip_dynamic_ip`, `with_ip_static_ip`, `with_ip_l2tp`, `with_ip_pptp` | address obtained, no internet |
| `without_ip_dynamic_ip` | no address, no internet |
| `isp`, `once_online` | provider problem; was online, then dropped |
| `disconnected`, `isolated`, `disconnected_master` | node cut off, or main node offline |
| `master_unplugged`, `master_unknown` | reported by a satellite; the fault is at the main node |
| `strong`, `weak`, `low_connection` | backhaul quality |
| `loop`, `loop_lan` | network loop |
| `plc`, `plc_backhaul_disconnected` | powerline models |
| `unknown`, `unknown_slave`, `missing` | not known |

Other models add families for DSL, cellular, backup links and Japanese IPv4-over-IPv6 services. Treat unknown values as "not known", never as a failure.

| IPv4 code | IPv6 code | Meaning (UP, except as marked) |
|---|---|---|
| 0 | 0 | no error (DEV) |
| | -2001 | IPv4 details are missing |
| -2101 | -2002 | user name or password refused |
| -2102 | -2003 | cannot connect |
| -2103 | -2004 | no answer in time (IPv4 value DEV) |
| -2104 | -2005 | other PPPoE failure |
| 1 | 1 | seen on IPv6 when IPv6 is off, and briefly on IPv4 early in a cable pull (DEV) |

- **DIA-055** [READ-ONLY-SAFE · P2] `error_code` 1 in the IPv6 part, together with an `unknown` dial state, means that IPv6 was never set up. It MUST NOT count as a fault.

### 3.6 Client diagnosis

- **DIA-060** [READ-ONLY-SAFE · P2] For one client, return a Wi-Fi verdict from its level and the backhaul of the node it uses. An unknown client is "not found". Unreadable client data is "unavailable", with the retry time.

| Condition, first match | Level |
|---|---|
| Offline | offline |
| Wired | wired; signal does not apply |
| Level missing or 0 | unknown |
| Level 3 or more | strong |
| Level 2 | medium |
| Level 1 | weak; suggest moving closer, and on 5 GHz mention its shorter reach |

- **DIA-061** [READ-ONLY-SAFE · P2] If the client's node has a wireless backhaul with level 1, the verdict MUST also say that the node's own link is weak and suggest moving or wiring that node.
- **DIA-062** [READ-ONLY-SAFE · P2] The router's level decides. The dBm value is evidence only: the vendor app has no dBm thresholds (UP). Observed pairs on the M4R v2: level 3 at -39, level 2 at -67 and -69, level 1 at -87 (DEV).

## 4. Connection history

### 4.1 Sampling

- **DIA-070** [READ-ONLY-SAFE · P1] While the software runs, take one sample about every minute: the first at start, each next one 60 s after the previous one **ended**. Samples never overlap. A failed sample is logged and does not stop the loop.
- **DIA-071** [READ-ONLY-SAFE · P1] Sampling MUST NOT cause a router read or a login. It looks at values that other parts already read.
- **DIA-072** [READ-ONLY-SAFE · P1] Record the router's own status only if the cached internet status was read within the last 60 s. Otherwise store "not measured".
- **DIA-073** [READ-ONLY-SAFE · P2] Remember the last known router address, gateway and IPv6 on/off state, so probes continue while the cached values age. The configured address is the starting value.

Each sample holds the time, the router's IPv4 internet, dial and link status, and a latency and loss pair for each of five targets:

| Target | Probe | Latency | Loss |
|---|---|---|---|
| Router | 3 echoes | average | % |
| Gateway | 3 echoes | average | % |
| Names | 1 lookup at the system's servers | lookup time | 0 on success, 100 on failure |
| Public IPv4 | 3 echoes to each target | mean of the averages of targets that answered | mean over all targets that could be tested |
| Public IPv6, only while IPv6 is on | as above | as above | as above |

"Not measured" is a separate value, never 0 or 100.

- **DIA-074** [READ-ONLY-SAFE · P2] Store at most one sample per millisecond timestamp. Keep samples for 30 days.

### 4.2 Is a sample an outage?

First match wins. "Public lost" means public IPv4 loss is exactly 100 %, and public IPv6 loss is 100 % or not measured.

| # | Condition | Layer | Cause | Source, rank |
|---|---|---|---|---|
| 1 | Router says `offline` and link is `unplugged` | WAN port | no cable | router says offline, 2 |
| 2 | Router says `offline`, and dial status is known, not `unknown` and not `connected` | provider session | no session | router says offline, 2 |
| 3 | Router says `offline` | provider gateway | session up, no traffic | router says offline, 2 |
| 4 | Public is not lost | none | not an outage | |
| 5 | Router loss is 100 % | router on the LAN | router unreachable from this host | router unreachable, 0 |
| 6 | Every echo to the gateway was lost, and an older sample in the range has an answer from it | provider gateway | gateway silent | internet unreachable, 1 |
| 7 | Gateway loss is measured and below 100 % | beyond | fault past the gateway | internet unreachable, 1 |
| 8 | Otherwise, router status not recorded | beyond | cause not known | internet unreachable, 1 |
| 9 | Otherwise | beyond | nothing answers beyond the router | internet unreachable, 1 |

Partial loss is slowness, not an outage. A sample where nothing was measured is not an outage.

- **DIA-080** [READ-ONLY-SAFE · P1] Classify samples with this table. A gateway that was never seen answering MUST NOT be blamed for being silent.

### 4.3 From samples to outages

- **DIA-081** [READ-ONLY-SAFE · P1] Walk the samples in time order with these rules:
  1. If two neighbouring samples are more than 3 minutes apart, record a "no data" gap between them. Close an open outage at the earlier sample plus one interval (60 s).
  2. A bad sample opens an outage at its own time, or continues the open one.
  3. A good sample closes the open outage at the time of the good sample.
  4. At the end, an open outage is "ongoing" if the last sample is at most 3 minutes old. Otherwise it ends at the last sample plus 60 s.
- **DIA-082** [READ-ONLY-SAFE · P1] An outage takes its layer and cause from its highest-ranked sample. At equal rank, the earlier one stays.
- **DIA-083** [READ-ONLY-SAFE · P1] Merge an outage into the previous one if it starts at most 60 s after the previous one ended. The merged outage keeps the higher-ranked cause.
- **DIA-084** [READ-ONLY-SAFE · P1] A gap means the software was not running. It MUST be shown as "no data" and MUST NOT count as an outage.

```mermaid
flowchart LR
  A[Samples in range] --> B{Gap over 3 min?}
  B -- yes --> C[Record no-data gap, close outage]
  B -- no --> D{Sample bad?}
  C --> D
  D -- yes --> E[Open outage or raise its cause]
  D -- no --> F[Close outage at this sample]
  E --> G[Merge outages at most 60 s apart]
  F --> G
```

### 4.4 Query

- **DIA-090** [READ-ONLY-SAFE · P2] A query takes a start and an end time. Default: the last 24 hours. Refuse a start that is not before the end, and a range longer than 30 days.
- **DIA-091** [READ-ONLY-SAFE · P2] Return at most about 500 averaged points. Bucket length = the larger of 60 s and the range divided by 500, rounded up. Buckets start at the range start; empty buckets are omitted.
- **DIA-092** [READ-ONLY-SAFE · P2] Each point holds the bucket start, the mean latency and loss for each target over measured values only (one decimal, half up), "offline" if any sample said so, else "online" if any said so, else unknown, and whether any sample in it was an outage.
- **DIA-093** [READ-ONLY-SAFE · P2] The summary holds the number of samples, the uptime (100 × (1 − bad samples ÷ samples), one decimal, null without samples), the number and total length of outages (an ongoing one counts up to now), and the mean latency and loss for each target.
- **DIA-094** [READ-ONLY-SAFE · P3] When computing uptime and the "outage" mark of a point, the source classifies each sample alone, without rule 6's memory of the gateway. Only the cause can differ, not the good or bad result.
- **DIA-095** [READ-ONLY-SAFE · P3] A month holds about 43,000 samples. The source's target for a query is 50 ms, which it meets with a compact in-memory copy that is updated incrementally. Any design that meets the target is fine.

### 4.5 Worked example

Synthetic samples one minute apart, session type PPPoE. Router loss is 0 unless stated.

| Minute | Router says | Public IPv4 loss | Router loss | Rule |
|---|---|---|---|---|
| 0 | online | 0 | 0 | good |
| 1 | not measured | 100 | 100 | 5 |
| 2 | not measured | 100 | 0 | 8 (gateway loss not measured) |
| 3 | offline, `connecting` | 100 | 0 | 2 |
| 4 | online | 0 | 0 | good |
| 5 | online | 100 | 0 | 9 (gateway loss not measured) |
| 6 | online | 0 | 0 | good |

Result: one outage from minute 1 to minute 6 with cause "no session", because minute 5 starts 60 s after minute 4. Uptime is 3 of 7 samples = 42.9 %.

## 5. Behaviour seen during a real cable pull

DEV, M4R v2, firmware 1.8.2, two pulls on one evening:

1. Within about 20 s, echoes to the router itself were lost for a short time and a status read timed out.
2. The link status stayed `plugged` in every reply. The cause `unplugged` appeared once.
3. About 90 s in: `offline`, `connecting`, error 1, cause `with_ip_pppoe`, no address.
4. About 2 to 3 minutes in: error -2103, cause `without_ip_pppoe_not_respond` on both nodes.
5. The wired satellite moved to a weak 2.4 GHz backhaul for a time.
6. After reconnecting, pings recovered before the status read did. All was healthy after about 40 to 90 s.

An implementer can use this sequence as an acceptance scenario ([14 Tests](14-test-and-simulator.md)).

## 6. Speed test

The speed test measures the path of the **panel host**, not the router's own WAN speed. The method for latency and the endpoints come from the public MIT-licensed Cloudflare speed test library (UP). The throughput method is that project's own (SW).

- **DIA-100** [READ-ONLY-SAFE · P2] Run only on a user's request, one at a time, and at least 5 minutes after the last run ended. Say when the next run is allowed. The feature can be turned off, and then does not exist for callers.
- **DIA-101** [READ-ONLY-SAFE · P2] Refuse to start while a change to the router is being applied or waits for keep or revert. While a test runs, a change that needs a connectivity check MUST NOT start: a saturated line could cause a false revert.
- **DIA-102** [READ-ONLY-SAFE · P2] Do not send cookies, tokens, accounts or identifying headers. Do not send results to the provider's results endpoint. Do not use a proxy.

### 6.1 Method

Endpoints on `https://speed.cloudflare.com`: `GET /__down?bytes=N` returns N bytes; `POST /__up` accepts N bytes.

1. **Latency.** 10 sequential requests for 0 bytes, 5 s timeout each. Sample = time to first byte minus the server's own time, not below 0. Take the server's own time from the `server-timing` header: `cfReqDur;dur=`, else the sum of all `cfSpeed…;dur=` entries, else 0. Report the median, interpolated between the two middle samples. Jitter = mean absolute difference between neighbouring samples; it needs at least two.
2. **Download**, then **upload**. 12 parallel HTTP/1.1 connections, each repeating 25,000,000-byte requests for 5 s. Count bytes while they stream, so slow lines also give a figure.
3. **Rate** = bytes counted from second 2 on, times 8, divided by the length of that period. At least 1 s of measuring time is needed.
4. **Upload bound.** Where the operating system exposes a sent-bytes counter for the outgoing interface, use the smaller of both counts. This removes data that is still in local buffers.

- **DIA-110** [READ-ONLY-SAFE · P3] Limits for a run: 30 s in total and 2,000,000,000 bytes in both directions together. Enforce the byte limit while streaming.
- **DIA-111** [READ-ONLY-SAFE · P3] On HTTP 429, stop that direction at once and do not retry. Keep the figure if the measuring time was long enough. Block new runs for the time in `retry-after` (seconds), 60 minutes if it is missing or unreadable, at most 24 hours. The block MUST survive a restart. A 429 during latency skips the download, and the upload still runs.
- **DIA-112** [READ-ONLY-SAFE · P3] A rate above the link speed of the outgoing interface is impossible. Drop the figure and mark the run failed. Skip this test if the link speed is not known.
- **DIA-113** [READ-ONLY-SAFE · P3] An empty successful download reply MUST end that connection as failed, not start a request loop.

| Run status | When |
|---|---|
| ok | everything measured |
| partial | something was measured, but a limit, timeout or failed request applied |
| rate limited | a 429 was received |
| failed | nothing measured, no contact, or an impossible rate |

"Failed" for an impossible rate has priority over "rate limited", which has priority over "partial".

- **DIA-114** [READ-ONLY-SAFE · P3] Store for each run: start, end, status, message, latency, jitter, both rates in Mbps, bytes moved, method version, and the end of any block. Keep runs for 180 days and list the newest 20. Mark results from an older method, because they are not comparable.

Measured by that project on a gigabit line (DEV, its own host): one connection reached far less than the line rate, 6 came close, and 12 reached it. Downloads were limited after about 1.3 GB in a few minutes, with a wait of one hour.
