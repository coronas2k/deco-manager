# 14. Simulated router and acceptance tests

A simulator lets you test every rule without a real unit. This matters more here than in most projects: a real unit has one admin session, locks out after few wrong passwords, and can cut the household's internet. This file says what the simulator must do, which failures it must inject, and which tests to pass.

A read-only product needs sections 1 to 3 without the write rows, and the tests tagged R in section 4. Evidence codes are defined in the [README](README.md#evidence-levels).

## 1. Purpose and limits

- **SIM-001** [READ-ONLY-SAFE · P1] The simulator MUST speak the real protocol on real sockets: discovery over UDP, SSH with a password, one forwarded channel, framing and packets ([02](02-discovery-and-ssh.md), [03](03-framing-and-exchange.md)). The client under test runs unchanged. Do not replace the transport with a stub for these tests.
- **SIM-002** [READ-ONLY-SAFE · P1] It MUST listen on loopback only, on free ports chosen at start, with host keys and a password made for that run. Nothing is saved to disk.
- **SIM-003** [READ-ONLY-SAFE · P1] No automatic test may contact a real router. Tests against a real unit are started by a person, one step at a time.
- **SIM-004** [READ-ONLY-SAFE · P2] Its data MUST be synthetic: invented names, locally administered MAC addresses, documentation address ranges.
- **SIM-005** [READ-ONLY-SAFE · P2] The same simulator SHOULD serve as the demonstration mode for users, clearly marked as simulated.
- **SIM-006** [READ-ONLY-SAFE · P1] A passing simulator test proves that the client follows this specification. It does not prove that a real router does. Keep the two kinds of evidence apart.

## 2. Normal behaviour

- **SIM-010** [READ-ONLY-SAFE · P1] Discovery: check the request's checksum and answer with the same serial, a correct checksum and a JSON result that names the SSH port and says whether SSH is allowed.
- **SIM-011** [READ-ONLY-SAFE · P1] SSH: accept one user name, which is derived from the configured e-mail as in [DSC-012](02-discovery-and-ssh.md), and one password. Identify as `dropbear_2020.81`. Offer one P-521 ECDSA key and one RSA key of 2048 bits. Count every login attempt, right or wrong, so that tests can assert the number.
- **SIM-012** [READ-ONLY-SAFE · P1] Channel: allow a forward to `127.0.0.1:20002` only.
- **SIM-013** [READ-ONLY-SAFE · P1] Exchange: hand out a new token per link, check it on every request, answer an unknown opcode with status 12, and support both reply forms (acknowledgement then pulls, and direct reply). Let the test choose the slice size, down to a few bytes.
- **SIM-014** [READ-ONLY-SAFE · P1] Reads: one synthetic reply for each read in [05](05-read-catalogue.md) that the product uses.
- **SIM-015** [WRITE · P1] Writes: apply each write to the matching read, so that a read-back shows the change. A write whose body is not `{operation, params}` gets `error_code` 1. The effect must follow [09](09-write-catalogue.md): an added list item gets a new identifier, a client write changes only the sent keys, and so on.
- **SIM-016** [READ-ONLY-SAFE · P2] Counters: logins, open links, requests by opcode with time, and writes received. Give tests a hook that sees each request as it arrives.
- **SIM-017** [WRITE · P2] After a change of the router's own address, answer only at the new address.
- **SIM-018** [READ-ONLY-SAFE · P2] Let tests control time. Waiting rules of minutes and days MUST be testable in milliseconds. Real sockets with a virtual clock need care: advance the clock only when no packet is on its way.

Where the simulator has to guess (for example, that a changed router address moves the DHCP pool too), mark the guess in the simulator and test the opposite case as well.

## 3. Failures to inject

- **SIM-020** [READ-ONLY-SAFE · P1] Support each row that is relevant to the product. Each can be switched on and off during a test.

| Group | Failure | R/W |
|---|---|---|
| Discovery | no answer | R |
| | extra or changed result keys: other port, SSH not allowed, other version line, error code | R |
| | stray datagram first: wrong serial, wrong checksum, too short, other sender | R |
| Before login | SSH port closed | R |
| | connection accepted, then silent | R |
| | another host key set, switched while running | R |
| Login | every password refused | R |
| | link closed as soon as the password arrives | R |
| | password accepted by the socket but never answered | R |
| After login | channel request never answered | R |
| | token request answered with association refusal | R |
| | goodbye with a chosen reason, at the token request or at the next request | R |
| | vendor app takes the session: goodbye 16 now and goodbye 3 for each new login during a chosen time | R |
| Exchange | refusal frame for chosen opcodes | R |
| | chosen `error_code` for chosen opcodes | R |
| | status 12 for chosen opcodes that normally exist | R |
| | no answer for chosen opcodes | R |
| | all replies late by a chosen time | R |
| | unrequested event packet, and a late reply to an earlier transaction with the same opcode, before each reply | R |
| | heartbeat in the middle of a fragmented reply | R |
| | bytes that break the framing | R |
| | a valid frame that holds no valid packet | R |
| | link cut before the request is processed | R |
| | link cut after the request was processed, with no answer | R/W |
| Device | another firmware string on one unit or on all | R |
| | internet status offline, with each cause | R |
| After a write | port closes after a short delay and refuses connections for a chosen time | W |
| | write acknowledged and not applied | W |
| | write applied only after a chosen time | W |
| | n-th write of an opcode refused | W |
| | isolation flag of a client ignored while the general switch is off | W |
| | IPv4 goes down while IPv6 is on, and comes back when it is off | W |
| Restart, optimisation | unit stays in the list as connected while it does not answer pings | W |
| | unit does not come back | W |
| | optimisation answers late, keeps the channels, leaves a unit offline, or changes the state of a band | W |
| | scan answers late, or says that nothing is needed | W |

Outside the router, the tests also need: a store that refuses writes, a store left by a killed process, missing echo tools, echo output of each supported system in several languages, and a speed-test provider that fails, throttles or ends early.

## 4. Acceptance tests

"R" tests apply to a read-only product. "W" tests need the write system. Each row is one behaviour. Most need several cases.

### 4.1 Discovery and SSH

| Test | Expected | Kind | Checks |
|---|---|---|---|
| T-001 | The published discovery request is reproduced byte for byte | R | DSC-002, DSC-004, FRM-050 |
| T-002 | No answer: one repeat after 3 s, end after 6 s, no TCP connection is opened | R | DSC-001, DSC-007 |
| T-003 | A short datagram, a wrong serial, a wrong checksum and a foreign sender are ignored, and the correct answer that follows is used | R | DSC-005, DSC-006 |
| T-004 | The port is taken from the reply in the specified order, else 22 | R | DSC-009 |
| T-005 | SSH not allowed: state "TLS only", no connection | R | DSC-010 |
| T-006 | A unit that needs the other version line is refused before a connection, or gets that line | R | DSC-011 |
| T-007 | The user name for a mixed-case e-mail with spaces around it equals the published example | R | DSC-012 |
| T-008 | A password with leading and trailing spaces arrives unchanged | R | DSC-013, PNL-020 |
| T-009 | The algorithm offer on the wire equals the list, in order. The client name is right | R | TRN-002, TRN-004 |
| T-010 | A wrong password causes exactly one attempt | R | TRN-003, SES-003 |
| T-011 | A closed port, a wrong key, a wrong password, a connection that ends after the password was sent and a silent channel are five different outcomes. Only the third and fourth say "credentials may have been sent and failed" | R | TRN-009, SES-030, SES-034 |
| T-012 | The port check opens no login, runs discovery first and keeps the 5 s distance | R | TRN-012, TRN-013 |
| T-013 | Logs, errors and status of all tests above contain neither password, e-mail, user name nor token | R | TRN-011, PNL-040 |

### 4.2 Framing and exchange

| Test | Expected | Kind | Checks |
|---|---|---|---|
| T-020 | All published vectors are encoded and decoded | R | FRM-050 |
| T-021 | A reply arrives in chunks of 1 byte, and in one chunk with others: same result | R | FRM-002 |
| T-022 | Heartbeats between the parts of a reply are answered, and the reply is complete | R | FRM-002, FRM-030 |
| T-023 | A wrong version, kind or checksum drops the link; the next request makes a new one | R | FRM-003 |
| T-024 | A compressed frame is checked, then inflated. A bad one drops the link | R | FRM-005 |
| T-025 | An empty data frame fails one request only | R | FRM-006 |
| T-026 | Acknowledgement plus pulls and a direct reply give the same object, for slices of 1 byte up to the maximum | R | FRM-010, FRM-025 |
| T-027 | A body above the limit is refused before sending | R | FRM-011 |
| T-028 | An event packet and an old transaction are skipped | R | FRM-023, FRM-026 |
| T-029 | A timeout fails one request; its late answer does not disturb the next | R | FRM-024, FRM-027 |
| T-030 | Two parallel requests are sent one after the other with at least 400 ms between them, also after a failure | R | FRM-021, FRM-022, POL-003 |
| T-031 | Status 12, other status, `error_code`, refusal, timeout, not JSON and lost link are distinct | R | FRM-012, FRM-042 to FRM-045 |
| T-032 | A reply that is complete before a goodbye is delivered | R | FRM-028 |
| T-033 | A refused opcode never reaches the socket, in any mode | R | WSF-010, WSF-011, SES-080 |
| T-034 | Slices out of order or with a wrong total or body checksum are detected (a rule beyond the source) | R | FRM-013 |

### 4.3 Session, lock, key, back-off

| Test | Expected | Kind | Checks |
|---|---|---|---|
| T-040 | Starting the software and reading its status causes no packet | R | SES-002, SES-004 |
| T-041 | Many requests at once cause one login and one link | R | SES-001, SES-003, SES-070 |
| T-042 | One refused password sets the lock. Later requests cause no packet, also after a restart | R | SES-030, SES-031 |
| T-043 | A process killed between "password sent" and the outcome starts locked | R | SES-032, PER-010 |
| T-044 | If the marker cannot be saved, no password is sent | R | SES-033 |
| T-045 | If the lock cannot be saved, the running process still refuses logins | R | SES-033 |
| T-046 | A failure before the password does not lock | R | SES-034 |
| T-047 | Unlocking: too early, wrong password, missing confirmation, and too many attempts are refused. A correct one unlocks and causes no login by itself | R | SES-035, PNL-021 |
| T-048 | The first key is stored. Another key stops the attempt before the password. No lock is set | R | SES-040, SES-041 |
| T-049 | Accepting another fingerprint than the one shown is refused. Accepting the right one allows the next login | R | SES-042 |
| T-050 | 2 min without a request: the link closes. A new request opens another | R | SES-020 |
| T-051 | Release waits for the running request, then closes the link. No login for 10 min | R | SES-021 |
| T-052 | Goodbyes 3, 7, 16 and an association refusal cause waits of 30 s, 60 s, up to 10 min. The first request that succeeds resets the growth | R | SES-023, FRM-032 |
| T-053 | A goodbye for a restart causes no back-off, only the 5 s distance | R | SES-026 |
| T-054 | A goodbye while idle is noticed at the next request, without a login | R | SES-024 |
| T-055 | "Resume" ends the user's pause and does not shorten a back-off | R | SES-025 |
| T-056 | After "unreachable" the software recovers by itself when the router is back (a rule beyond the source) | R | SES-091 |
| T-057 | An orderly stop closes the link. No request is accepted afterwards | R | SES-090, PNL-051 |
| T-058 | Another or unreadable firmware string on any unit makes the link read-only; reads work | W | SES-050 to SES-054 |
| T-059 | Simulated and real key pins are separate | R | SES-046, PER-002 |

### 4.4 Queue, cache, polling

| Test | Expected | Kind | Checks |
|---|---|---|---|
| T-070 | Ten callers of one read inside its window cause one request | R | POL-002, POL-004 |
| T-071 | With no caller there is no traffic for an hour of virtual time | R | POL-001 |
| T-072 | An expired value is served at once with its read time, and one refresh runs | R | POL-020, POL-022 |
| T-073 | A value above the maximum age is not served as refreshable; a caller gets a fresh one or an error | R | POL-010, POL-020 |
| T-074 | A failing read is not repeated within the pause. A session wait does not start that pause | R | POL-010, POL-011 |
| T-075 | A read answered with status 12 is remembered as absent | R | POL-013, RD-004 |
| T-076 | A newer screen's reads overtake waiting older ones. A running request is never cut | R | POL-040, SES-072 |
| T-077 | A caller that leaves removes its waiting read, unless another caller shares it | R | POL-041, SES-074, PNL-014 |
| T-078 | A combined view has the oldest time, and is stale if a part is stale | R | POL-045, NRM-090 |
| T-079 | A read that started before a write does not enter the cache afterwards | W | POL-030, POL-031 |
| T-080 | During the quiet period, only cached values are served and marked | W | POL-033 |
| T-081 | A stale answer with refresh under way causes exactly one follow-up | R | POL-051, CLI-013 |

### 4.5 Values

| Test | Expected | Kind | Checks |
|---|---|---|---|
| T-090 | Base64 names, plain names that look like Base64, invalid UTF-8 and empty names | R | NRM-001 to NRM-004 |
| T-091 | MAC spellings compare equal. A private address is not looked up as a maker | R | NRM-010 to NRM-013 |
| T-092 | Missing, unknown and "off" are three results for every optional field | R | RD-002, FEA-002, NRM-050 |
| T-093 | An offline client shows no old address, unit, signal or speed | R | NRM-041 |
| T-094 | Totals are unknown when the speed read failed, and not 0 | R | NRM-045 |
| T-095 | Unit switches at 1000 for speed and 1024 for traffic, and every special value | R | NRM-060 to NRM-064 |
| T-096 | Router times are shown as router times. Weekday 0 is Monday | R | NRM-071, NRM-072 |
| T-097 | Different guest states in the two bands give "mixed" | R | NRM-081 |
| T-098 | Secret fields never leave the parser: compare the complete output of every view with the secrets of the synthetic data | R | RD-006, RD-007, RD-030, NRM-084, FEA-061 |
| T-099 | Numbers as text and text as numbers are accepted | R | RD-080 |

### 4.6 Diagnosis, history, speed test

| Test | Expected | Kind | Checks |
|---|---|---|---|
| T-110 | One case for every row of the rule tables in [10b](10b-diagnostics-and-history.md), and for each order of precedence between rows | R | DIA-040, DIA-041, DIA-050, DIA-051 |
| T-111 | A missing echo tool gives "unavailable", 100 % loss gives "failed" | R | DIA-002, DIA-010, PLT-002 |
| T-112 | A second run joins the first. A run within 30 s is refused with a time | R | DIA-030, DIA-031 |
| T-113 | An old router value is marked and cannot decide the verdict | R | DIA-034, DIA-035 |
| T-114 | Targets such as `-f`, a name with spaces, or a vendor host are refused. No shell is used | R | DIA-003 to DIA-005 |
| T-115 | A day of samples causes no router read | R | DIA-071 |
| T-116 | The worked outage example, a gap, a merge at 60 s, and an outage still open | R | DIA-080 to DIA-084 |
| T-117 | Averages, uptime and the limit of points for 24 h, 7 days and 30 days | R | DIA-090 to DIA-095 |
| T-118 | Echo output of Linux and Windows, in at least English, German, French and one text in another script | R | DIA-013, PLT-030 |
| T-119 | Speed test: throttled, empty reply, time limit, byte limit, faster than the link, cancelled | R | DIA-100 to DIA-114 |

### 4.7 Store, logs, configuration, setup

| Test | Expected | Kind | Checks |
|---|---|---|---|
| T-130 | A second copy cannot use the store. After a crash the claim is free | R | PER-003 |
| T-131 | The sweep never removes an unfinished job or the last snapshot per read | W | PER-022, PER-023 |
| T-132 | A backup that fails at any step leaves no partial file and keeps the older ones | R | PER-044, PER-047, PER-048 |
| T-133 | A restored copy refuses changes until the user clears the stop | W | PER-046, PER-051 |
| T-134 | Secrets in text, nested errors, objects, escaped and encoded form are masked, and MAC addresses too | R | PNL-040, PNL-041 |
| T-135 | Login attempts to the product: the sixth is refused, also when sent in parallel and after a restart | R | PNL-003 |
| T-136 | A state-changing request without the header or from another origin is refused | R | PNL-006 |
| T-137 | Every spelling of "all interfaces" is refused in production | R | PNL-032 |
| T-138 | "Live" in the general settings is refused. Simulator write areas do not carry over | W | PNL-030, PNL-031, WSF-033 |
| T-139 | Setup that is cancelled at each question changes nothing. It sends discovery datagrams only | R | PNL-060, PNL-061 |
| T-140 | Setup that fails between its two files leaves the simulator active | R | PNL-068 |
| T-141 | Passwords with quotes, spaces, `#`, `$` and backslashes survive saving and loading, or are refused | R | PNL-067 |

### 4.8 User interface

| Test | Expected | Kind | Checks |
|---|---|---|---|
| T-150 | Each session state shows its reason, its next step and nothing else | R | CLI-030, CLI-031 |
| T-151 | Stale data shows its time after 16 s of refresh, or at once when nothing refreshes | R | CLI-020, CLI-021, POL-052 |
| T-152 | One failing part does not hide the others | R | CLI-024, FEA-010 |
| T-153 | "No clients" appears only after a successful read | R | CLI-026 |
| T-154 | Changing the selected client never shows the previous one's data | R | CLI-014 |
| T-155 | All functions work by keyboard. Focus returns to the opener | R | CLI-080, CLI-081 |
| T-156 | A refresh does not overwrite edited fields | W | CLI-052 |
| T-157 | No new value is shown before it was read back | W | CLI-050 |

### 4.9 Writes

| Test | Expected | Kind | Checks |
|---|---|---|---|
| T-170 | For each refusal in the order of submission checks: no packet, no job | W | WSF-050, WSF-051 |
| T-171 | For each write: the permitted bodies pass, and a body with one extra key, a missing key or a wrong type is refused | W | WSF-052, WCT-012, WCT-140 |
| T-172 | Every opcode in the never-send list is refused with all switches on and a valid ticket | W | WSF-013, WCT-160, WCT-161 |
| T-173 | A write without a ticket, with one for another area, or with a used one is refused by the session | W | WSF-070, SES-081 |
| T-174 | A successful write: snapshot, send once, read back, done | W | WSF-060, WSF-003, WSF-080 |
| T-175 | Refused by the router: failed, no undo needed, read back | W | WSF-072, WCT-004 |
| T-176 | Acknowledged and not applied: looks again as specified, then the mismatch table | W | WSF-083, WSF-087 |
| T-177 | Answer lost, change applied: done, sent once | W | WSF-004, WSF-073 |
| T-178 | Answer lost, change not applied: reported as not applied, not sent again | W | WSF-073 |
| T-179 | The port closes for 90 s after a write: no login during that time, then a read-back | W | WSF-071, WSF-080, WSF-081 |
| T-180 | The setting changed between display and sending: refused | W | WCT-013, WSF-062 |
| T-181 | The main network goes down after a guest change: the repair or undo of the rules | W | WSF-084, WSF-088 |
| T-182 | Countdown: keep, undo by user, undo by timer, undo by failed check, "keep" without a fresh check | W | WSF-090 to WSF-095 |
| T-183 | An automatic undo never turns IPv6 or QoS on | W | WSF-096 |
| T-184 | A change that lands 170 s late is noticed; "keep" is refused before 180 s for the address settings | W | WSF-094, WCT-104 |
| T-185 | Kill the software at every stage of a job and start it again: nothing is sent twice, and the end state follows the recovery table | W | WSF-120, WSF-121 |
| T-186 | A state that is not understood stops all changes until the user clears it for that job | W | WSF-110 to WSF-112 |
| T-187 | Records of every change hold no secret and mask MAC addresses | W | WSF-130, WSF-131 |
| T-188 | The user's own device, the host, units and protected clients cannot be blocked, by hand, in a batch or by schedule | W | WCT-020 to WCT-024, FEA-027, FEA-028 |
| T-189 | Satellite restart: silent list, absence by ping, return, timeout. The main unit is refused | W | WSF-100 to WSF-103, WCT-121 |
| T-190 | Optimisation without a scan, with an old or used scan, without acknowledgement, with a unit that stays away | W | WSF-105 to WSF-107 |
| T-191 | IPv6 on takes IPv4 down: undone, and IPv4 is back | W | WSF-091, WCT-080 |
| T-192 | Address change: the software follows the router, keeps the old address as an alternative and undoes at the right one | W | SES-060 to SES-062, WCT-098 |
| T-193 | A batch of 10 with one refusal and one unknown result stops or goes on as specified; a restart does not repeat items | W | FEA-041 to FEA-043 |
| T-194 | Schedules: missed by more than 5 min, repeated or skipped hour at a clock change, three failures, edited while running, software stopped while sending | W | FEA-141 to FEA-150 |
| T-195 | Validation limits of every form: the last good and the first bad value | W | WCT-045, WCT-054, WCT-066 to WCT-068, WCT-085 to WCT-087, WCT-096, WCT-097, WCT-100, WCT-111 |

### 4.10 Long run

- **SIM-030** [READ-ONLY-SAFE · P2] Run 24 virtual hours with several viewers and a seeded random mix of the failures in section 3. Print the seed. At the end check:
  1. never two links, two logins at a time or two requests at a time;
  2. never a second login after a refused password;
  3. at least 400 ms between requests and 5 s between connections;
  4. no login during a release, a back-off, a lock or an unaccepted key;
  5. every caller got an answer or an error;
  6. memory use and the number of timers do not grow (AUT);
  7. the software shows fresh data again after the last failure ended.
- **SIM-031** [WRITE · P2] With writes: no body is sent twice, and every lost answer ends in a state that matches the router's real one.

### 4.11 Remaining P1 requirements

| Test | What to do, and what to expect | Kind | Checks |
|---|---|---|---|
| T-196 | Watch all traffic of the software for an hour with a viewer open: it goes only to the router and the documented diagnosis targets | R | SYS-002, SYS-020 |
| T-197 | A read-only build is asked, from inside, to send each number outside its list: refused before the socket | R | SYS-003, WCT-151, WCT-162, WCT-170, RD-011, RD-071 |
| T-198 | No viewer and no due work: no router traffic for an hour, and the link is closed | R | SYS-010, SES-006, POL-050 |
| T-199 | 100 discoveries: serials differ and stay below 2^28 | R | DSC-003 |
| T-200 | The simulator records the SSH channel request, the first bytes, the token request and the frame numbers: they are as specified | R | TRN-001, TRN-008, FRM-001, FRM-004, FRM-020, FRM-040 |
| T-201 | Key exchange and fingerprint with a P-521 host key; a login that stalls ends after the limit | R | TRN-005, TRN-006, TRN-014 |
| T-202 | SSH closes, the channel closes, a goodbye arrives, each while idle and while a request waits: the link ends and the request gets an answer or an error | R | TRN-010, FRM-031 |
| T-203 | Two blocking conditions at once, for every pair: the status and the refusal follow the order of precedence | R | SES-005, SES-010, SES-011, SES-012 |
| T-204 | A failing request between two good ones: both good ones are answered. "Existing link only" without a link: refused without traffic | R | SES-075, SES-076 |
| T-205 | Replies with unknown keys, with missing optional keys and with an unexpected feature list: values are shown, no feature disappears because of the list | R | RD-001, RD-003, RD-005, RD-012, RD-070 |
| T-206 | Units: main, wired satellite, wireless satellite on each band, offline, no signal value, missing group state, restarting while still "connected" | R | NRM-030 to NRM-034, RD-020, FEA-050 |
| T-207 | Clients: missing online key, each link type, no speed entry, offline with an old address, unknown unit, several IPv6 addresses in odd spellings | R | NRM-020, NRM-022, NRM-040, NRM-042 to NRM-044, RD-040, FEA-020, FEA-021, FEA-024, CLI-041 |
| T-208 | Internet: cable out, unknown link word, `0x4004` missing, IPv6 off | R | NRM-051, NRM-052, FEA-011, FEA-080, FEA-086 |
| T-209 | Wi-Fi bands with equal and with different values | R | NRM-080, FEA-060 |
| T-210 | For each view, drop its main read, then each optional read: error with reason, then a partial view. Every value carries its time | R | NRM-091, FEA-001, FEA-003, SYS-011, CLI-023 |
| T-211 | Diagnosis with the router silent, then with each following read failing: probes run on the host, and there is always a verdict | R | DIA-001, DIA-032, DIA-033, DIA-039 |
| T-212 | Sampling for ten minutes with a simulated clock: about ten samples, no router request, and the router status only when a recent one is cached | R | DIA-070, DIA-072 |
| T-213 | Inspect the store: UTC times, private permissions, no router password | R | PER-001, PER-005, PER-011, PLT-040, NRM-070 |
| T-214 | Call every operation without a login, with an expired login, with unknown fields and with a forced internal fault | R | PNL-001, PNL-002, PNL-004, PNL-010, PNL-011 |
| T-215 | Record the order of the start with a store in use and with bad settings: no router traffic before the claim | R | PNL-050 |
| T-216 | Setup on a host with several networks: only the permitted addresses are asked, and the password question comes after the explanation | R | PNL-062, PNL-063, PLT-010 |
| T-217 | Run the protocol tests on every supported platform. Close, suspend, resume and change the network on each | R | PLT-001, PLT-050, PLT-060, PLT-063 |
| T-218 | Mobile viewer: a list of good and bad addresses, public names over plain `http`, links to another origin | R | PLT-071 to PLT-073 |
| T-219 | Screens: a malformed reply, repeated failures, mode marks, the unlock and the host-key dialogs | R | CLI-007, CLI-010, CLI-011, CLI-033, CLI-034, SES-045 |
| T-220 | For every write in the catalogue: the simulator receives exactly the listed keys, a copied value equals the fresh read, and a body with one more key is refused | W | FRM-041, WSF-020, WSF-021, WCT-001, WCT-003, WCT-010, WCT-011, WCT-018, WCT-050, WCT-051, WCT-079, WCT-095, WCT-130 |
| T-221 | Each area off, switched off while a job waits, a missing typed word, a new kind of write after an update | W | WSF-030 to WSF-032, FEA-004, PNL-034, PNL-064, CLI-051, CLI-056 |
| T-222 | Two changes submitted together; a change equal to the present state; the job record read before the first byte is sent | W | WSF-001, WSF-002, WSF-040, WSF-041, FEA-005 to FEA-007, PER-030 to PER-033, POL-032 |
| T-223 | Remove one of the checks in the gate, the port or the session in a test build: the other two still refuse | W | WSF-005, WSF-006 |
| T-224 | Search store and backups after a password change: no password in the job; the snapshot follows its rule | W | WSF-042, WSF-063, PER-035 |
| T-225 | Undo after another host key, another firmware or a value changed elsewhere; the undo equals the snapshot | W | WSF-061, WSF-064, WSF-086, WSF-097, SES-043, CLI-062, CLI-064 |
| T-226 | While a change is watched: release, a second change and a host-key acceptance are refused; screens use cached values; the remaining time is right | W | WSF-099, WSF-108, SES-022, CLI-032, CLI-060, CLI-061, PLT-061, PNL-069 |
| T-227 | Lists (blocked, reservations, forwards, routes): add, add twice, full, overlapping, reserved ports, public destination, changed by someone else, read-back fails | W | WCT-015, WCT-016, WCT-030, WCT-031, WCT-046, WCT-088, WCT-089, WCT-101, WCT-102, WCT-110, WCT-112, WCT-113, FEA-032 |
| T-228 | Client edits: rename without the flag, isolation flags with the switch on and off, untouched fields stay | W | WCT-032 to WCT-034, WCT-038, WCT-039, FEA-035 |
| T-229 | Wireless: refuse to switch off the main 5 GHz band; first read-back after the wait; warning and typed word | W | WCT-052, WCT-053, WCT-055, FEA-064 |
| T-230 | WAN and IPv6: refused kinds of change, extra PPPoE check, missing or old version number, own IPv6 account, untried options | W | WSF-082, WSF-085, WCT-065, WCT-069, WCT-075 to WCT-078, FEA-082, FEA-083, FEA-088, FEA-089 |
| T-231 | LAN pool change with a reservation, a lease and a unit outside the new range | W | FEA-102, FEA-103 |
| T-232 | QoS never set before; scan refused by age; optimise with a satellite offline; restart of an offline satellite; removal of offline clients while one returns | W | WCT-131, WCT-134, WSF-104, FEA-053, FEA-121, FEA-122, FEA-124 |
| T-233 | The software cannot tell which device the user is on: changes that could cut it off are refused | W | PNL-015, PLT-003, PLT-020, PLT-065 |
| T-234 | Build bodies for the guarded bodies that are built and not offered: the port refuses them | W | WCT-150 |
| T-235 | Keyboard and look: a destructive action is last, distinct and confirmed | W | CLI-055 |

SYS-001 is checked by SIM-040.

## 5. Structure checks

- **SIM-040** [READ-ONLY-SAFE · P2] Test by a search of your own source that only one place opens sockets to the router, only one place starts external programs, only one place writes logs and, with writes, only one place creates write tickets. The original project does this, and it catches accidents that behaviour tests miss (SW).
- **SIM-041** [READ-ONLY-SAFE · P1] For a read-only product, add a test that the set of opcodes it can send equals its published read list.

## 6. First contact with a real unit

- **SIM-050** [READ-ONLY-SAFE · P1] Proceed in this order, each step started by a person: discovery only; port check; key exchange without a password; one login and one read (`0x400F`); then the remaining reads, one by one, and stop when the link is lost. Know the vendor app's own working password first. Stop at the first refused login.
- **SIM-051** [READ-ONLY-SAFE · P2] Save replies only after removing secrets, replacing MAC addresses, names and public addresses. Then use their structure, not their values, to extend the simulator.
