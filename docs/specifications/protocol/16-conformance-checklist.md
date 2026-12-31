# 16. Conformance checklist

All 742 requirements, in the order of the files. This list was generated from them, and the full text there is what counts. "Tests" names the acceptance tests in [14](14-test-and-simulator.md) that check the item. A dash means that no listed test names it: check it by review or add a test.

| Tag | P1 | P2 | P3 | Total |
|---|---|---|---|---|
| READ-ONLY-SAFE | 256 | 180 | 38 | 474 |
| WRITE | 188 | 63 | 17 | 268 |
| Total | 444 | 243 | 55 | 742 |

A read-only product is conformant when every READ-ONLY-SAFE item with P1 is met and it sends no opcode that is not a read in [05](05-read-catalogue.md). A full product also meets every WRITE item with P1.

## 01. System overview

File: [01-system-overview.md](01-system-overview.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | SYS-001 | READ-ONLY-SAFE | P1 | There MUST be exactly one path to the router, through the session. Screens, background ... | - |
| [ ] | SYS-002 | READ-ONLY-SAFE | P1 | The software MUST NOT contact the vendor's cloud or website. It has no account ... | T-196 |
| [ ] | SYS-003 | READ-ONLY-SAFE | P1 | A read-only product leaves out the write gate and everything that is tagged WRITE. ... | T-197 |
| [ ] | SYS-010 | READ-ONLY-SAFE | P1 | No router traffic without a reason: a visible screen, a user's action, a running ... | T-198 |
| [ ] | SYS-011 | READ-ONLY-SAFE | P1 | Every value shown can be traced to the time it was read. | T-210 |
| [ ] | SYS-020 | READ-ONLY-SAFE | P1 | Treat each side of each boundary as in the table. | T-196 |
| [ ] | SYS-021 | READ-ONLY-SAFE | P2 | Tell the user which outside hosts the software contacts and when: the diagnosis targets ... | - |
| [ ] | SYS-030 | READ-ONLY-SAFE | P2 | The mode is fixed while the software runs and always visible. | - |

## 02. Discovery and SSH transport

File: [02-discovery-and-ssh.md](02-discovery-and-ssh.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | DSC-001 | READ-ONLY-SAFE | P1 | Before every new SSH connection the client MUST send the discovery request to the ... | T-002 |
| [ ] | DSC-002 | READ-ONLY-SAFE | P1 | The request MUST be exactly 16 bytes, laid out as above, with no body. | T-001 |
| [ ] | DSC-003 | READ-ONLY-SAFE | P1 | The serial MUST be chosen at random per discovery and MUST be below 2^28. ... | T-199 |
| [ ] | DSC-004 | READ-ONLY-SAFE | P1 | The checksum is the ordinary CRC-32 (reflected polynomial `EDB88320`, initial and final XOR `FFFFFFFF`, ... | T-001 |
| [ ] | DSC-005 | READ-ONLY-SAFE | P1 | A reply MUST be ignored, without ending the wait, when any of these is ... | T-003 |
| [ ] | DSC-006 | READ-ONLY-SAFE | P1 | When the target is a literal unicast IP address, a datagram from any other ... | T-003 |
| [ ] | DSC-007 | READ-ONLY-SAFE | P1 | Timing: total wait 6 s; exactly one retransmission, 3 s after the first send, ... | T-002 |
| [ ] | DSC-008 | READ-ONLY-SAFE | P2 | Discovery is a query to one configured address. The original does not search the ... | - |
| [ ] | DSC-009 | READ-ONLY-SAFE | P1 | Derive four decisions from the reply: | T-004 |
| [ ] | DSC-010 | READ-ONLY-SAFE | P1 | When SSH is not allowed the client MUST NOT connect. It reports the "TLS ... | T-005 |
| [ ] | DSC-011 | READ-ONLY-SAFE | P1 | When the alternative version line is needed the client MUST either send `TPS-2.0-…` in ... | T-006 |
| [ ] | DSC-012 | READ-ONLY-SAFE | P1 | Build the username from the vendor account's e-mail address: | T-007 |
| [ ] | DSC-013 | READ-ONLY-SAFE | P1 | The password is the vendor account's password, sent byte for byte as the user ... | T-008 |
| [ ] | TRN-001 | READ-ONLY-SAFE | P1 | Connect by TCP to the address that answered discovery, on the derived port (20001 ... | T-200 |
| [ ] | TRN-002 | READ-ONLY-SAFE | P1 | Send the client software name `JSCH-0.1.54`, so that the full line is `SSH-2.0-JSCH-0.1.54`. Reason: ... | T-009 |
| [ ] | TRN-003 | READ-ONLY-SAFE | P1 | Use password authentication only: no keyboard-interactive, no public key, no agent. Exactly one attempt ... | T-010 |
| [ ] | TRN-004 | READ-ONLY-SAFE | P1 | Offer these algorithms, in this order of preference. The order of the host key ... | T-009 |
| [ ] | TRN-005 | READ-ONLY-SAFE | P1 | Take the host key fingerprint as `SHA256:` followed by the unpadded Base64 of the ... | T-201 |
| [ ] | TRN-006 | READ-ONLY-SAFE | P1 | The connection MUST reach the authenticated state within 15 s. | T-201 |
| [ ] | TRN-007 | READ-ONLY-SAFE | P2 | Disable Nagle's algorithm on the TCP socket once authenticated. With it on, small frames ... | - |
| [ ] | TRN-008 | READ-ONLY-SAFE | P1 | Open one SSH channel of type `direct-tcpip` to `127.0.0.1` port `20002` as seen from ... | T-200 |
| [ ] | TRN-009 | READ-ONLY-SAFE | P1 | The client MUST be able to say, for every failed connection, whether the credentials ... | T-011 |
| [ ] | TRN-010 | READ-ONLY-SAFE | P1 | Any error or closure of the SSH connection or of the channel after that ... | T-202 |
| [ ] | TRN-011 | READ-ONLY-SAFE | P2 | Secrets handling: the password, the e-mail address, the derived username and the session token ... | T-013 |
| [ ] | TRN-014 | READ-ONLY-SAFE | P1 | Before adopting an SSH library, check that it supports all of these: P-521 host ... | T-201 |
| [ ] | TRN-015 | READ-ONLY-SAFE | P2 | Support for older units needs `ssh-rsa` signatures with SHA-1 and acceptance of 512-bit RSA ... | - |
| [ ] | TRN-016 | READ-ONLY-SAFE | P2 | Which algorithms were negotiated and whether legacy entries were needed SHOULD be available in ... | - |
| [ ] | TRN-012 | READ-ONLY-SAFE | P2 | The check MUST run a discovery first, stop with "not reachable" when there is ... | T-012 |
| [ ] | TRN-013 | READ-ONLY-SAFE | P1 | Checks and connection attempts to the control port MUST be at least 5 s ... | T-012 |

## 03. Framing and request exchange

File: [03-framing-and-exchange.md](03-framing-and-exchange.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | FRM-001 | READ-ONLY-SAFE | P1 | There is no handshake at the start of the stream. The client's first bytes ... | T-200 |
| [ ] | FRM-002 | READ-ONLY-SAFE | P1 | The reader MUST work on an arbitrary chunking of the stream: several frames in ... | T-021, T-022 |
| [ ] | FRM-003 | READ-ONLY-SAFE | P1 | A wrong version, a kind outside 1 to 6, a wrong checksum, or a ... | T-023 |
| [ ] | FRM-004 | READ-ONLY-SAFE | P1 | The client numbers its own data frames from 1, increasing by 1 for every ... | T-200 |
| [ ] | FRM-005 | READ-ONLY-SAFE | P1 | When flag bit 0 is set in a received frame: verify the checksum over ... | T-024 |
| [ ] | FRM-006 | READ-ONLY-SAFE | P1 | A data frame with an empty payload is a refusal of the current request ... | T-025 |
| [ ] | FRM-007 | READ-ONLY-SAFE | P2 | A payload can be at most 65535 bytes because of the length field. | - |
| [ ] | FRM-010 | READ-ONLY-SAFE | P1 | A pull has no body, body checksum 0 and total length 0. Only its ... | T-026 |
| [ ] | FRM-011 | READ-ONLY-SAFE | P1 | A request body MUST fit in one packet. The limit is 8156 bytes, the ... | T-027 |
| [ ] | FRM-012 | READ-ONLY-SAFE | P1 | A reply packet shorter than 20 bytes, or with another version, fails the request ... | T-031 |
| [ ] | FRM-013 | READ-ONLY-SAFE | P2 | The original reads the offset and body checksum of reply packets but verifies neither, ... | T-034 |
| [ ] | FRM-020 | READ-ONLY-SAFE | P1 | The first exchange on a link requests a session token: opcode `0001`, type 2, ... | T-200 |
| [ ] | FRM-021 | READ-ONLY-SAFE | P1 | Only one exchange may be in progress on a link. Others wait. | T-030 |
| [ ] | FRM-022 | READ-ONLY-SAFE | P1 | Leave at least 400 ms between the end of one exchange (success or failure) ... | T-030 |
| [ ] | FRM-023 | READ-ONLY-SAFE | P1 | Give every exchange the next transaction number, 16 bits, starting at 0 and wrapping ... | T-028 |
| [ ] | FRM-024 | READ-ONLY-SAFE | P1 | One deadline covers the whole exchange, all pulls included, counted from after the 400 ... | T-029 |
| [ ] | FRM-025 | READ-ONLY-SAFE | P1 | Both variants MUST work: an acknowledgement followed by a pull, and an immediate reply. ... | T-026 |
| [ ] | FRM-026 | READ-ONLY-SAFE | P1 | Unrequested packets are normal. The router can push opcode `4015` (client events) at any ... | T-028 |
| [ ] | FRM-027 | READ-ONLY-SAFE | P1 | A timeout fails the request but keeps the link. A late reply is then ... | T-029 |
| [ ] | FRM-028 | READ-ONLY-SAFE | P2 | Frames that arrived before the link failed are still delivered: a request whose complete ... | T-032 |
| [ ] | FRM-040 | READ-ONLY-SAFE | P1 | A read without parameters sends `{"config_version": T}` where T is the client's clock in ... | T-200 |
| [ ] | FRM-041 | WRITE | P1 | A write sends `{"operation": "<verb>", "params": …}` with or without `config_version` as listed per ... | T-220 |
| [ ] | FRM-042 | READ-ONLY-SAFE | P1 | A complete reply MUST parse as a JSON object. A reply that is not ... | T-031 |
| [ ] | FRM-043 | READ-ONLY-SAFE | P1 | The reply object has `error_code` and usually `result`. A non-zero `error_code` means the router ... | T-031 |
| [ ] | FRM-044 | READ-ONLY-SAFE | P1 | Status 12 MUST be reported separately as "this firmware does not have this function", ... | T-031 |
| [ ] | FRM-030 | READ-ONLY-SAFE | P1 | Answer each heartbeat immediately with the four bytes `01 01 04 00`, also while ... | T-022 |
| [ ] | FRM-031 | READ-ONLY-SAFE | P1 | A goodbye ends the link. Its reason decides what happens next: | T-202 |
| [ ] | FRM-032 | READ-ONLY-SAFE | P1 | An association refusal (kind 3) is treated like reasons 3, 7 and 16. | T-052 |
| [ ] | FRM-045 | READ-ONLY-SAFE | P1 | The client MUST expose these classes distinctly and MUST NOT retry a failed request ... | T-031 |
| [ ] | FRM-050 | READ-ONLY-SAFE | P1 | An implementation MUST reproduce V1 to V4 and V6 to V9 byte for byte, ... | T-001, T-020 |

## 04. Session lifecycle

File: [04-session-lifecycle.md](04-session-lifecycle.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | SES-001 | READ-ONLY-SAFE | P1 | At most one connection to the router exists at any time, across everything the ... | T-041 |
| [ ] | SES-002 | READ-ONLY-SAFE | P1 | The connection is opened only when a request needs it. Starting the program or ... | T-040 |
| [ ] | SES-003 | READ-ONLY-SAFE | P1 | One request MUST cause at most one login attempt. No layer retries a login ... | T-010, T-041 |
| [ ] | SES-004 | READ-ONLY-SAFE | P1 | The status view answers from memory and storage only. It never causes router traffic. | T-040 |
| [ ] | SES-005 | READ-ONLY-SAFE | P1 | Implement this precedence. Besides the state, status carries: read-only flag and reason, firmware version ... | T-203 |
| [ ] | SES-006 | READ-ONLY-SAFE | P1 | "Disconnected" is a healthy state: it is what an idle panel looks like. The ... | T-198 |
| [ ] | SES-010 | READ-ONLY-SAFE | P1 | Before any packet is sent, check in this order and refuse with the matching ... | T-203 |
| [ ] | SES-011 | READ-ONLY-SAFE | P1 | Then: | T-203 |
| [ ] | SES-012 | READ-ONLY-SAFE | P1 | A new link starts read-only. Only a successful firmware check in step 7 lifts ... | T-203 |
| [ ] | SES-040 | READ-ONLY-SAFE | P1 | Trust on first use: with no stored fingerprint, accept the key of the first ... | T-048 |
| [ ] | SES-041 | READ-ONLY-SAFE | P1 | With a stored fingerprint, a different key stops the attempt before authentication. It is ... | T-048 |
| [ ] | SES-042 | READ-ONLY-SAFE | P1 | Accepting requires the user to confirm the exact fingerprint shown. Compare it with the ... | T-049 |
| [ ] | SES-043 | WRITE | P1 | Accepting MUST be refused while a write is running, and while a LAN address ... | T-225 |
| [ ] | SES-044 | READ-ONLY-SAFE | P2 | The key waiting for acceptance is held in memory only. After a restart the ... | - |
| [ ] | SES-045 | READ-ONLY-SAFE | P1 | Tell the user that a changed key is expected after a router reboot. On ... | T-219 |
| [ ] | SES-046 | READ-ONLY-SAFE | P2 | A simulated router used for demonstration MUST have its pin stored apart from the ... | T-059 |
| [ ] | SES-020 | READ-ONLY-SAFE | P1 | Idle release. Close the link after 2 minutes without a request, so that the ... | T-050 |
| [ ] | SES-021 | READ-ONLY-SAFE | P1 | Release on request. The user can hand the session to the phone app: wait ... | T-051 |
| [ ] | SES-022 | WRITE | P1 | Releasing MUST be refused while a write runs, while a change waits for keep ... | T-226 |
| [ ] | SES-023 | READ-ONLY-SAFE | P1 | Back-off. After a goodbye with reason 3, 7 or 16 or an association refusal, ... | T-052 |
| [ ] | SES-024 | READ-ONLY-SAFE | P2 | A goodbye that arrives while the link is idle starts the back-off when it ... | T-054 |
| [ ] | SES-025 | READ-ONLY-SAFE | P1 | Resuming clears only the user's own pause. It MUST NOT shorten the back-off, reset ... | T-055 |
| [ ] | SES-026 | READ-ONLY-SAFE | P1 | Goodbyes with other reasons (reboot, upgrade, …) and plain connection loss do not start ... | T-053 |
| [ ] | SES-030 | READ-ONLY-SAFE | P1 | Set a persistent lock after one failed login, where failed means: the router rejected ... | T-011, T-042 |
| [ ] | SES-031 | READ-ONLY-SAFE | P1 | While locked, refuse every login, in this process and after any restart. There is ... | T-042 |
| [ ] | SES-032 | READ-ONLY-SAFE | P1 | Crash during login. Before the password is sent, save a marker "attempt in progress ... | T-043 |
| [ ] | SES-033 | READ-ONLY-SAFE | P1 | Storage failures. | T-044, T-045 |
| [ ] | SES-034 | READ-ONLY-SAFE | P1 | These MUST NOT set the lock: no discovery answer; refused TCP connection; key exchange ... | T-011, T-046 |
| [ ] | SES-035 | READ-ONLY-SAFE | P1 | Unlock procedure. Needs all of: | T-047 |
| [ ] | SES-036 | READ-ONLY-SAFE | P2 | A program that stores the password itself, rather than reading it from configuration, SHOULD ... | - |
| [ ] | SES-050 | READ-ONLY-SAFE | P1 | Directly after login read the unit list (opcode `400F`) and take each unit's `software_ver`. ... | T-058 |
| [ ] | SES-051 | WRITE | P1 | Allow writes on this link only when at least one version was read and ... | T-058 |
| [ ] | SES-052 | WRITE | P1 | Check the flag at the last moment, with an open link. A write therefore ... | T-058 |
| [ ] | SES-053 | READ-ONLY-SAFE | P1 | The channel scan (opcode `424F`) counts as an action and obeys the same rule. | T-058 |
| [ ] | SES-054 | READ-ONLY-SAFE | P1 | A failing version read is a failed connection, not a read-only one: drop the ... | T-058 |
| [ ] | SES-070 | READ-ONLY-SAFE | P1 | All work that touches the link goes through one queue, one item at a ... | T-041 |
| [ ] | SES-071 | READ-ONLY-SAFE | P2 | Items are of two sorts. *Screen reads* carry a priority number: the number of ... | - |
| [ ] | SES-072 | READ-ONLY-SAFE | P2 | Choose the next item: | T-076 |
| [ ] | SES-073 | READ-ONLY-SAFE | P2 | Make the choice only after the current burst of synchronous submissions has finished, which ... | - |
| [ ] | SES-074 | READ-ONLY-SAFE | P2 | A screen read whose every requester has gone (for example, the user left the ... | T-077 |
| [ ] | SES-075 | READ-ONLY-SAFE | P1 | A failing item MUST NOT stop the queue. | T-204 |
| [ ] | SES-076 | READ-ONLY-SAFE | P1 | A request may state "existing link only". It is refused, without any network traffic, ... | T-204 |
| [ ] | SES-060 | WRITE | P2 | When a change moves the router to a new LAN address, the panel aims ... | T-192 |
| [ ] | SES-061 | WRITE | P2 | The move is stored, tied to the configured address. If the configured address is ... | T-192 |
| [ ] | SES-062 | WRITE | P2 | Do nothing when the panel was not aimed at the address that changed. | T-192 |
| [ ] | SES-080 | READ-ONLY-SAFE | P1 | Only opcodes in the catalogues may be sent, each only as the kind (read ... | T-033 |
| [ ] | SES-081 | WRITE | P1 | A write is accepted only from the write system, proven by a token that ... | T-173 |
| [ ] | SES-090 | READ-ONLY-SAFE | P1 | On an orderly stop, finish the running request, close the link and refuse further ... | T-057 |
| [ ] | SES-091 | READ-ONLY-SAFE | P1 | In the original, "unreachable" is cleared only by a successful login, and its read ... | T-056 |

## 05. Read catalogue

File: [05-read-catalogue.md](05-read-catalogue.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | RD-001 | READ-ONLY-SAFE | P1 | A read is a request with one of the opcodes below. Unless the table ... | T-205 |
| [ ] | RD-002 | READ-ONLY-SAFE | P1 | Treat every field as optional. Models and firmware versions leave keys out, add keys ... | T-092 |
| [ ] | RD-003 | READ-ONLY-SAFE | P1 | Unknown keys MUST be ignored for display and MUST NOT cause an error. | T-205 |
| [ ] | RD-004 | READ-ONLY-SAFE | P1 | A read that answers status 12 does not exist on this firmware. The feature ... | T-075 |
| [ ] | RD-005 | READ-ONLY-SAFE | P1 | Do not decide by the feature list from `0x4001` whether a feature exists. With ... | T-205 |
| [ ] | RD-006 | READ-ONLY-SAFE | P1 | Each read has a privacy class. Values of class S (secret) MUST NOT be ... | T-098 |
| [ ] | RD-007 | READ-ONLY-SAFE | P1 | Several ordinary looking reads contain secrets on some firmware: `0x4009`, `0x400C`, `0x4006`, `0x40D0`. Remove ... | T-098 |
| [ ] | RD-010 | READ-ONLY-SAFE | P1 | `0x4234` makes the router ask its neighbours for their addresses (INF), so it causes ... | - |
| [ ] | RD-011 | READ-ONLY-SAFE | P1 | `0x424F` looks like a read but starts a radio scan. A read-only monitor MUST ... | T-197 |
| [ ] | RD-012 | READ-ONLY-SAFE | P1 | `0x4001` and `0x4002` contain the firmware region and hardware data. The firmware version used ... | T-205 |
| [ ] | RD-020 | READ-ONLY-SAFE | P1 | `group_status` can say `connected` for a unit that is restarting. It did so through ... | T-206 |
| [ ] | RD-030 | READ-ONLY-SAFE | P1 | Delete `user_info` when this reply is parsed. No feature needs it. | T-098 |
| [ ] | RD-031 | READ-ONLY-SAFE | P2 | `link_status` once stayed `plugged` after the cable was pulled (DEV). It is a hint, ... | - |
| [ ] | RD-040 | READ-ONLY-SAFE | P1 | The list includes devices that are offline. A blocked device appears as offline and ... | T-207 |
| [ ] | RD-050 | READ-ONLY-SAFE | P2 | The number of months that a unit keeps is not known. The test unit ... | - |
| [ ] | RD-060 | READ-ONLY-SAFE | P2 | `0x4240` (remote management by a provider), `0x4061` and `0x4063` (copies of the MAC clone ... | - |
| [ ] | RD-070 | READ-ONLY-SAFE | P1 | An implementation for another model SHOULD ask each read once, record whether it is ... | T-205 |
| [ ] | RD-071 | READ-ONLY-SAFE | P1 | Never sweep unknown numbers. Try only numbers in this file, one after another with ... | T-197 |
| [ ] | RD-080 | READ-ONLY-SAFE | P1 | Parsers MUST accept numbers written as text and the reverse for every number in ... | T-099 |

## 06. Data normalisation and derived values

File: [06-normalisation.md](06-normalisation.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | NRM-001 | READ-ONLY-SAFE | P1 | Text that may be Base64 is decoded with these steps. The first step that ... | T-090 |
| [ ] | NRM-002 | READ-ONLY-SAFE | P1 | Reason for NRM-001: client names are Base64, but unit locations and route names on ... | T-090 |
| [ ] | NRM-003 | READ-ONLY-SAFE | P1 | A client whose decoded name is empty is shown by its MAC address. | T-090 |
| [ ] | NRM-004 | READ-ONLY-SAFE | P1 | The name of a unit: | T-090 |
| [ ] | NRM-010 | READ-ONLY-SAFE | P1 | To compare two MAC addresses, change both to lower case and remove every character ... | T-091 |
| [ ] | NRM-011 | READ-ONLY-SAFE | P2 | MAC addresses that the user types are accepted with colons, hyphens, dots, spaces or ... | T-091 |
| [ ] | NRM-012 | READ-ONLY-SAFE | P2 | Maker lookup, offline only: | T-091 |
| [ ] | NRM-013 | READ-ONLY-SAFE | P1 | The lookup MUST NOT use an online service, because this would publish the household's ... | T-091 |
| [ ] | NRM-020 | READ-ONLY-SAFE | P1 | IPv6 addresses are compared and shown in the canonical form of RFC 5952. A ... | T-207 |
| [ ] | NRM-021 | READ-ONLY-SAFE | P3 | A short form of an IPv6 address keeps the last two groups, because they ... | - |
| [ ] | NRM-022 | READ-ONLY-SAFE | P1 | An empty address, and any address of an offline client, is shown as "none". | T-207 |
| [ ] | NRM-030 | READ-ONLY-SAFE | P1 | The unit with role `master` is the main unit; every other unit is a ... | T-206 |
| [ ] | NRM-031 | READ-ONLY-SAFE | P1 | A unit is online when `group_status` is `connected`. When the key is missing, the ... | T-206 |
| [ ] | NRM-032 | READ-ONLY-SAFE | P1 | The link of a satellite to the mesh, first match wins: | T-206 |
| [ ] | NRM-033 | READ-ONLY-SAFE | P1 | Signal strength is given only for a wireless link, from the key of the ... | T-206 |
| [ ] | NRM-034 | READ-ONLY-SAFE | P1 | The number of clients of a unit is the number of online clients whose ... | T-206 |
| [ ] | NRM-040 | READ-ONLY-SAFE | P1 | A client is online only if `online` is true. A missing key means offline. | T-207 |
| [ ] | NRM-041 | READ-ONLY-SAFE | P1 | For an offline client do not show address, unit, band, signal or speed, even ... | T-093 |
| [ ] | NRM-042 | READ-ONLY-SAFE | P1 | The link of a client, first match wins: `band5`, `band2_4`, `wired` in its connection ... | T-207 |
| [ ] | NRM-043 | READ-ONLY-SAFE | P1 | Device kinds for display: | T-207 |
| [ ] | NRM-044 | READ-ONLY-SAFE | P1 | Speeds are joined by MAC. If the speed read was answered but has no ... | T-207 |
| [ ] | NRM-045 | READ-ONLY-SAFE | P1 | The total speed is the sum over online clients. If the speed read failed, ... | T-094 |
| [ ] | NRM-046 | READ-ONLY-SAFE | P2 | Signal bars: 0 none, 1 weak, 2 medium, 3 or 4 strong. Always give ... | - |
| [ ] | NRM-047 | READ-ONLY-SAFE | P2 | Priority: off when the flag is false or 0 seconds are left; "always" for ... | - |
| [ ] | NRM-048 | READ-ONLY-SAFE | P2 | "This device": compare the address of the viewer's connection with the online clients, by ... | - |
| [ ] | NRM-050 | READ-ONLY-SAFE | P1 | Internet state is `online` or `offline` only when the router says exactly that. Any ... | T-092 |
| [ ] | NRM-051 | READ-ONLY-SAFE | P1 | The cable is plugged when `link_status` is `plugged`, unplugged for any other value and ... | T-208 |
| [ ] | NRM-052 | READ-ONLY-SAFE | P1 | WAN address and connection type come from `0x4004`. If this read is not available, ... | T-208 |
| [ ] | NRM-053 | READ-ONLY-SAFE | P2 | One status line summarises the network. First match wins: | - |
| [ ] | NRM-054 | READ-ONLY-SAFE | P2 | Connection types have readable names: PPPoE, dynamic address (`dhcp`, `dynamic_ip`), static address (`static`, `static_ip`), ... | - |
| [ ] | NRM-060 | READ-ONLY-SAFE | P1 | The router does not use one unit for speed: | T-095 |
| [ ] | NRM-061 | READ-ONLY-SAFE | P1 | Speeds below 1000 are shown as whole KB/s. From 1000 they are divided by ... | T-095 |
| [ ] | NRM-062 | READ-ONLY-SAFE | P2 | Traffic: below 1024 KB as whole KB; below 1024² KB as MB with one ... | T-095 |
| [ ] | NRM-063 | READ-ONLY-SAFE | P2 | QoS rates are shown in Mbps, rounded to two decimals. | T-095 |
| [ ] | NRM-064 | READ-ONLY-SAFE | P1 | Special values: | T-095 |
| [ ] | NRM-065 | READ-ONLY-SAFE | P2 | Measured speeds (Mbps) and latencies (ms) are shown whole from 100 and with one ... | - |
| [ ] | NRM-070 | READ-ONLY-SAFE | P1 | Times that the software records are UTC. They are shown in the viewer's time ... | T-213 |
| [ ] | NRM-071 | READ-ONLY-SAFE | P1 | The router stores a time of day as a count of minutes since 00:00, ... | T-096 |
| [ ] | NRM-072 | READ-ONLY-SAFE | P1 | Weekdays are 0 = Monday to 6 = Sunday. Many date libraries start with ... | T-096 |
| [ ] | NRM-073 | READ-ONLY-SAFE | P3 | In the monthly report the first daily value is day 1 (INF). Dates arrive ... | - |
| [ ] | NRM-074 | READ-ONLY-SAFE | P3 | Durations: seconds below one minute, minutes below one hour, hours and minutes below one ... | - |
| [ ] | NRM-080 | READ-ONLY-SAFE | P1 | The router keeps separate values for each band, but most screens show one network. ... | T-209 |
| [ ] | NRM-081 | READ-ONLY-SAFE | P1 | The guest network is on when it is on in both bands and off ... | T-097 |
| [ ] | NRM-082 | READ-ONLY-SAFE | P2 | The IoT network is on when it is on in any band. Its normal ... | - |
| [ ] | NRM-083 | READ-ONLY-SAFE | P2 | The channel in use is `backhaul.channel`; `radio.channel` is only the configured value. A band ... | - |
| [ ] | NRM-084 | READ-ONLY-SAFE | P1 | Passwords are never part of a general view. A password is fetched with its ... | T-098 |
| [ ] | NRM-085 | READ-ONLY-SAFE | P3 | A join code for phones uses the common text form `WIFI:T:<WPA or nopass>;S:<name>;P:<password>;H:<true or ... | - |
| [ ] | NRM-090 | READ-ONLY-SAFE | P1 | A view made of several reads carries the oldest read time. It is stale ... | T-078 |
| [ ] | NRM-091 | READ-ONLY-SAFE | P1 | Each view knows which reads it needs and which are optional. If a needed ... | T-210 |
| [ ] | NRM-092 | READ-ONLY-SAFE | P2 | Lists that the router returns without names (reservations, leases, speeds) are joined with the ... | - |
| [ ] | NRM-100 | READ-ONLY-SAFE | P2 | Months: newest first. Clients in the report: most traffic first, at most ten. Clients ... | - |
| [ ] | NRM-101 | READ-ONLY-SAFE | P3 | A list sorted by speed is sorted again at each poll, so rows can ... | - |

## 07. Polling, caching, queueing and staleness

File: [07-polling-and-caching.md](07-polling-and-caching.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | POL-001 | READ-ONLY-SAFE | P1 | Router traffic MUST be driven by demand. When no screen is open and no ... | T-071 |
| [ ] | POL-002 | READ-ONLY-SAFE | P1 | All parts of the software MUST share one read cache, so that ten viewers ... | T-070 |
| [ ] | POL-003 | READ-ONLY-SAFE | P1 | At least 400 ms MUST pass between the end of one request and the ... | T-030 |
| [ ] | POL-004 | READ-ONLY-SAFE | P1 | No read may be repeated within its window, whoever asks. Windows: | T-070 |
| [ ] | POL-005 | READ-ONLY-SAFE | P2 | A screen SHOULD request only the reads it shows. Splitting an overview into cards ... | - |
| [ ] | POL-010 | READ-ONLY-SAFE | P1 | Answer a request for a cached read with the first rule that applies: | T-073, T-074 |
| [ ] | POL-011 | READ-ONLY-SAFE | P1 | A read that failed only because the session waits to reconnect MUST NOT start ... | T-074 |
| [ ] | POL-012 | READ-ONLY-SAFE | P2 | A caller that may only use an existing link MUST NOT make others share ... | - |
| [ ] | POL-013 | READ-ONLY-SAFE | P1 | When the router answers "not implemented" (status 12), remember it as absent, so that ... | T-075 |
| [ ] | POL-014 | READ-ONLY-SAFE | P2 | Offer a way to look at a cached value without causing a read. | - |
| [ ] | POL-015 | READ-ONLY-SAFE | P3 | Log every read that takes longer than 1 s, by name and duration only. | - |
| [ ] | POL-020 | READ-ONLY-SAFE | P1 | An expired value MAY be served at once while one background read runs, only ... | T-072, T-073 |
| [ ] | POL-021 | READ-ONLY-SAFE | P2 | Background reads have the lowest priority. A read for a user who waits goes ... | - |
| [ ] | POL-022 | READ-ONLY-SAFE | P1 | When a value is shown while stale, the interface MUST show when it was ... | T-072 |
| [ ] | POL-030 | WRITE | P1 | When a write ends, successfully or not, drop the cached values it may have ... | T-079 |
| [ ] | POL-031 | WRITE | P1 | A read that was already on its way when the value was dropped MUST ... | T-079 |
| [ ] | POL-032 | WRITE | P1 | Checks that belong to a write MUST read from the router, never from the ... | T-222 |
| [ ] | POL-033 | WRITE | P1 | During the quiet period after a write, and while a restart or optimisation is ... | T-080 |
| [ ] | POL-040 | READ-ONLY-SAFE | P2 | Reads for a newer screen request go before reads for an older one, so ... | T-076 |
| [ ] | POL-041 | READ-ONLY-SAFE | P2 | When a caller goes away, its reads that were not yet sent MUST be ... | T-077 |
| [ ] | POL-042 | READ-ONLY-SAFE | P2 | A screen request waits at most 15 s for the router. After that it ... | - |
| [ ] | POL-045 | READ-ONLY-SAFE | P2 | A view built from several reads carries: the oldest of their read times; stale ... | T-078 |
| [ ] | POL-046 | READ-ONLY-SAFE | P2 | A view MUST still work when an optional read is missing. Mark the affected ... | - |
| [ ] | POL-050 | READ-ONLY-SAFE | P1 | Polling MUST stop for screens that are not shown and SHOULD stop while the ... | T-198 |
| [ ] | POL-051 | READ-ONLY-SAFE | P2 | When an answer is "stale and refreshing", ask once more after 15 s. This ... | T-081 |
| [ ] | POL-052 | READ-ONLY-SAFE | P2 | Do not show a "stale" label during the first 16 s of that wait. ... | T-151 |
| [ ] | POL-053 | READ-ONLY-SAFE | P2 | Keep the previous content on screen while new data loads. Do not retry failed ... | - |
| [ ] | POL-054 | READ-ONLY-SAFE | P2 | Client diagnosis is not repeated after 15 s, because its reads are never served ... | - |

## 08. Write safety system

File: [08-write-safety.md](08-write-safety.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | WSF-001 | WRITE | P1 | Every change MUST go through one component, called the write gate here. No feature ... | T-222 |
| [ ] | WSF-002 | WRITE | P1 | The gate MUST be able to answer three questions before it sends anything: what ... | T-222 |
| [ ] | WSF-003 | WRITE | P1 | A change is successful only when a fresh read shows the wanted value. A ... | T-174 |
| [ ] | WSF-004 | WRITE | P1 | When the result is unknown, the change MUST be treated as possibly applied. It ... | T-177 |
| [ ] | WSF-005 | WRITE | P1 | The gate, the request port and the session MUST each check independently that a ... | T-223 |
| [ ] | WSF-006 | WRITE | P1 | When the gate meets a state that it does not understand, it stops all ... | T-223 |
| [ ] | WSF-010 | READ-ONLY-SAFE | P1 | The tier check MUST run on every outgoing request, immediately before framing, and MUST ... | T-033 |
| [ ] | WSF-011 | READ-ONLY-SAFE | P1 | A read-only implementation MUST allow only registered read opcodes. Any other opcode is refused, ... | T-033 |
| [ ] | WSF-012 | READ-ONLY-SAFE | P2 | Three opcodes answered on the test unit but are missing from the vendor app's ... | - |
| [ ] | WSF-013 | WRITE | P1 | The never tier covers firmware flashing, factory and first-time setup, joining or removing units, ... | T-172 |
| [ ] | WSF-020 | WRITE | P1 | A user's change MUST be refused unless its opcode and its exact body shape ... | T-220 |
| [ ] | WSF-021 | WRITE | P1 | The body shape is judged separately from the opcode. The wireless write, for example, ... | T-220 |
| [ ] | WSF-022 | WRITE | P2 | The single exception is the IPv6 setting: a user may accept an untested shape ... | - |
| [ ] | WSF-023 | READ-ONLY-SAFE | P2 | An implementation for another model starts with no verified writes. Grades describe one model ... | - |
| [ ] | WSF-030 | WRITE | P1 | Changes are divided into areas. Each area is off until the operator switches it ... | T-221 |
| [ ] | WSF-031 | WRITE | P1 | An area is checked when the change is submitted and again when it is ... | T-221 |
| [ ] | WSF-032 | WRITE | P1 | A change that can cut the network, or that cannot be undone, needs a ... | T-221 |
| [ ] | WSF-033 | WRITE | P2 | Changes made in the simulator's configuration MUST NOT enable areas for a real router. | T-138 |
| [ ] | WSF-040 | WRITE | P1 | Only one job runs at a time. Jobs wait in order of submission. If ... | T-222 |
| [ ] | WSF-041 | WRITE | P1 | A job records, before the first byte is sent: simulated or real router, the ... | T-222 |
| [ ] | WSF-042 | WRITE | P1 | Secrets MUST NOT be stored in a job. A body that contains a password ... | T-224 |
| [ ] | WSF-043 | WRITE | P2 | A job has exactly one request. The IPv6 change is the only exception: it ... | - |
| [ ] | WSF-044 | WRITE | P2 | The user can follow a job: state, area, changed paths, end of the waiting ... | - |
| [ ] | WSF-050 | WRITE | P1 | Submission runs the checks below in this order and stops at the first failure. ... | T-170 |
| [ ] | WSF-051 | WRITE | P1 | The policy runs in this order: changes stopped (section 11); area enabled; write known; ... | T-170 |
| [ ] | WSF-052 | WRITE | P1 | Body shapes are an allow-list. A body with one unexpected key is refused. The ... | T-171 |
| [ ] | WSF-053 | WRITE | P2 | A refusal carries a reason that a program can evaluate. It distinguishes at least: ... | - |
| [ ] | WSF-060 | WRITE | P1 | Before sending, the gate MUST read every setting that the change can affect, fresh ... | T-174 |
| [ ] | WSF-061 | WRITE | P1 | The undo body MUST be built from the snapshot, never from what the screen ... | T-225 |
| [ ] | WSF-062 | WRITE | P1 | The job MUST stop without sending when any of these is true at this ... | T-180 |
| [ ] | WSF-063 | WRITE | P1 | Snapshots keep Wi-Fi passwords, because an undo needs them. They MUST drop the internet ... | T-224 |
| [ ] | WSF-064 | WRITE | P1 | An undo is refused when the router now has another host key or firmware ... | T-225 |
| [ ] | WSF-070 | WRITE | P1 | The gate issues a ticket that is bound to one area and one job. ... | T-173 |
| [ ] | WSF-071 | WRITE | P1 | The post-write waiting window starts at the moment of sending, not at the answer ... | T-179 |
| [ ] | WSF-072 | WRITE | P1 | The result of sending is one of three: | T-175 |
| [ ] | WSF-073 | WRITE | P1 | A write MUST NOT be retried. The only exception is the first send of ... | T-177, T-178 |
| [ ] | WSF-074 | WRITE | P3 | Error code `-3501` on a client priority change means that the QoS bandwidth has ... | - |
| [ ] | WSF-080 | WRITE | P1 | Read back immediately on the existing link. If the link is gone, wait: check ... | T-174, T-179 |
| [ ] | WSF-081 | READ-ONLY-SAFE | P2 | Router models behave differently after a change. An X55 closed the port 5 to ... | T-179 |
| [ ] | WSF-082 | WRITE | P1 | Compare only the changed paths. Types MUST match exactly, with two exceptions: MAC addresses ... | T-230 |
| [ ] | WSF-083 | WRITE | P1 | When the old value is still there, look again before calling it a failure. ... | T-176 |
| [ ] | WSF-084 | WRITE | P1 | After every guest, IoT, ECO, Wi-Fi schedule or optimisation change, also check that the ... | T-181 |
| [ ] | WSF-085 | WRITE | P1 | A change on a PPPoE line needs an extra check, because the stored account ... | T-230 |
| [ ] | WSF-086 | WRITE | P1 | If the host key differs from the job's when reading back, the job fails ... | T-225 |
| [ ] | WSF-087 | WRITE | P1 | Use the first matching row: | T-176 |
| [ ] | WSF-088 | WRITE | P2 | A repair MUST NOT be sent when it would switch off something that was ... | T-181 |
| [ ] | WSF-090 | WRITE | P1 | The countdown starts only after the waiting window of WSF-071 ended, so the user ... | T-182 |
| [ ] | WSF-091 | WRITE | P1 | During the countdown run the connectivity check every 5 s. React to measured failures ... | T-182, T-191 |
| [ ] | WSF-092 | WRITE | P1 | The question ends in one of these states: kept; undone; undo failed; expired. The ... | T-182 |
| [ ] | WSF-093 | WRITE | P1 | "Keep" is accepted only while the latest check has passed in full and started ... | T-182 |
| [ ] | WSF-094 | WRITE | P1 | For DHCP and router address, "keep" is refused until 180 s after sending, because ... | T-182, T-184 |
| [ ] | WSF-095 | WRITE | P1 | An undo is an ordinary job with its own snapshot and read-back. First compare: ... | T-182 |
| [ ] | WSF-096 | WRITE | P1 | An undo has a direction. Automatic undo MUST NOT switch IPv6 on and MUST ... | T-183 |
| [ ] | WSF-097 | WRITE | P1 | After each undo, check the line for the settle time of the table. If ... | T-225 |
| [ ] | WSF-098 | WRITE | P2 | The longest time a user may have to wait for an automatic undo is ... | - |
| [ ] | WSF-099 | WRITE | P1 | While the question is open, no other change starts, the session is not released ... | T-226 |
| [ ] | WSF-100 | WRITE | P1 | Only a satellite may be restarted, and only one at a time. It must ... | T-189 |
| [ ] | WSF-101 | WRITE | P1 | Without an acknowledgement the job fails and further changes stop. The request is not ... | T-189 |
| [ ] | WSF-102 | WRITE | P1 | Watch the restart in two ways. Read the node list every 30 s. Also ... | T-189 |
| [ ] | WSF-103 | WRITE | P1 | The restart is complete when the unit is listed as connected in 2 successive ... | T-189 |
| [ ] | WSF-104 | WRITE | P1 | Removing offline clients cannot be undone. Read the client list up to 4 times, ... | T-232 |
| [ ] | WSF-105 | WRITE | P1 | Optimisation needs a scan of at most 10 min age that found it necessary. ... | T-190 |
| [ ] | WSF-106 | WRITE | P1 | Before sending, note which units answer a ping. Afterwards wait for the longest of ... | T-190 |
| [ ] | WSF-107 | WRITE | P1 | An unacknowledged optimisation always fails the job and stops further changes. It has no ... | T-190 |
| [ ] | WSF-108 | WRITE | P1 | While a restart or an optimisation is watched, screens get cached values only. They ... | T-226 |
| [ ] | WSF-110 | WRITE | P1 | The stop is a stored state with reason, job and time. It survives a ... | T-186 |
| [ ] | WSF-111 | WRITE | P1 | It ends when the user types a confirmation word for the job that caused ... | T-186 |
| [ ] | WSF-112 | WRITE | P2 | When several reasons occur, keep the first. The reason text MUST NOT contain a ... | T-186 |
| [ ] | WSF-120 | WRITE | P1 | At start, before new changes are accepted, handle every unfinished job. A request MUST ... | T-185 |
| [ ] | WSF-121 | WRITE | P1 | Before an undo after a restart, compare each field. If it has the old ... | T-185 |
| [ ] | WSF-130 | WRITE | P1 | Every sent change, undo, refusal by the router, unlock of the router login and ... | T-187 |
| [ ] | WSF-131 | WRITE | P1 | Values MUST be masked when their key looks secret. Match parts of key names ... | T-187 |
| [ ] | WSF-132 | WRITE | P2 | The log is shown newest first, at most 100 records per page, continued from ... | - |

## 09. Write catalogue

File: [09-write-catalogue.md](09-write-catalogue.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | WCT-001 | WRITE | P1 | A write body is a JSON object with two keys: `operation` (a word) and ... | T-220 |
| [ ] | WCT-002 | WRITE | P2 | The vendor app uses a different envelope: `config_version` (time in milliseconds) and `params`, without ... | - |
| [ ] | WCT-003 | WRITE | P1 | The words in use are: | T-220 |
| [ ] | WCT-004 | WRITE | P1 | `error_code` 0 means accepted. It does not mean applied. Any other value means refused, ... | T-175 |
| [ ] | WCT-010 | WRITE | P1 | Copy, never invent. When a body must contain values that the user did not ... | T-220 |
| [ ] | WCT-011 | WRITE | P1 | Smallest body that works. Send only the part that the table below allows. A ... | T-220 |
| [ ] | WCT-012 | WRITE | P1 | Whitelisted shape. The write gate checks the complete body against the permitted shapes. An ... | T-171 |
| [ ] | WCT-013 | WRITE | P1 | Compare before sending. Every settings form carries a fingerprint of the values that it ... | T-180 |
| [ ] | WCT-014 | WRITE | P2 | No empty change. A change that equals the present value is refused, except in ... | - |
| [ ] | WCT-015 | WRITE | P1 | List changes. Success of an add is: one more item, and an item with ... | T-227 |
| [ ] | WCT-016 | WRITE | P1 | The undo of a list removal is an add, and the item then gets ... | T-227 |
| [ ] | WCT-017 | WRITE | P2 | Text fields are Base64 of UTF-8 where the table says "b64". Lengths are checked ... | - |
| [ ] | WCT-018 | WRITE | P1 | MAC addresses are written exactly as the router wrote them. A MAC that the ... | T-220 |
| [ ] | WCT-020 | WRITE | P1 | The software MUST know which device made the request. It uses the address of ... | T-188 |
| [ ] | WCT-021 | WRITE | P1 | The host MUST have an address inside the router's LAN. Otherwise its own entry ... | T-188 |
| [ ] | WCT-022 | WRITE | P1 | The block guard refuses, in this order: an unknown requester; a device that the ... | T-188 |
| [ ] | WCT-023 | WRITE | P1 | The change guard is the block guard without the "protected" test. It is used ... | T-188 |
| [ ] | WCT-024 | WRITE | P1 | The reservation guard refuses edits and removals for the requester's device, the panel host, ... | T-188 |
| [ ] | WCT-030 | WRITE | P1 | Blocking copies the name and the type exactly as the client list gives them, ... | T-227 |
| [ ] | WCT-031 | WRITE | P1 | A block is confirmed by the blocked list: one more entry, the same MAC, ... | T-227 |
| [ ] | WCT-032 | WRITE | P1 | `0x4013` accepts exactly one client per request and one of these shapes: | T-228 |
| [ ] | WCT-033 | WRITE | P1 | `user_set_name_type` is a write-only flag. Without it a rename is acknowledged and ignored (DEV). ... | T-228 |
| [ ] | WCT-034 | WRITE | P1 | The isolation flag of a client works only while the network-wide isolation switch is ... | T-228 |
| [ ] | WCT-035 | WRITE | P2 | `link_priority` contains `band_auto`, `device_auto`, plus `band` (a list with one of `band2_4`, `band5`) only ... | - |
| [ ] | WCT-036 | WRITE | P2 | Priority needs QoS switched on with rates set, and fewer prioritised clients than the ... | - |
| [ ] | WCT-037 | WRITE | P2 | Rename, mesh, isolation and link changes are refused while the client has priority on ... | - |
| [ ] | WCT-038 | WRITE | P1 | After any `0x4013` write, the fields that were not meant to change (name, type, ... | T-228 |
| [ ] | WCT-039 | WRITE | P1 | The isolation switch may be turned on only if every client reports its own ... | T-228 |
| [ ] | WCT-040 | WRITE | P2 | Removing clients (`0x4090`) is for devices that are offline, not blocked and not reserved, ... | - |
| [ ] | WCT-045 | WRITE | P1 | A reserved address must be an IPv4 address inside the LAN and inside the ... | T-195 |
| [ ] | WCT-046 | WRITE | P1 | An add is refused if the device already has a reservation or the list ... | T-227 |
| [ ] | WCT-050 | WRITE | P1 | The body MUST contain only the named part. It never contains the `radio` or ... | T-220 |
| [ ] | WCT-051 | WRITE | P1 | The body is built from a fresh read, not from a cache. Every key ... | T-220 |
| [ ] | WCT-052 | WRITE | P1 | Any wireless write restarts the radios. Wi-Fi clients drop for 10 to 30 seconds ... | T-229 |
| [ ] | WCT-053 | WRITE | P1 | The main 5 GHz band cannot be switched off. It may carry the wireless ... | T-229 |
| [ ] | WCT-054 | WRITE | P1 | Limits: a network name is 1 to 32 bytes of UTF-8. A password is ... | T-195 |
| [ ] | WCT-055 | WRITE | P1 | After sending a wireless write the software waits 10 seconds before the first read-back. | T-229 |
| [ ] | WCT-056 | WRITE | P2 | A password that the user types is registered with the log filter before anything ... | - |
| [ ] | WCT-057 | WRITE | P2 | The ECO body is `enable`, `has_set_eco_mode` = true, `power_mode` {`type`, `schedule_mode`, `time_begin`, `time_end`} and ... | - |
| [ ] | WCT-058 | WRITE | P2 | The Wi-Fi schedule body is `enable`, `time_begin`, `time_end`, `enable_band2_4` and `has_set_wifi_schedule` = true. While ... | - |
| [ ] | WCT-059 | WRITE | P3 | A WPS item has `device_id`, `wps_state` (`scanning` or `idle`), `remaing_time` (the router's own spelling; ... | - |
| [ ] | WCT-065 | WRITE | P1 | These are always refused: a change of connection type, a change of the PPPoE ... | T-230 |
| [ ] | WCT-066 | WRITE | P1 | MTU is 576 to 1492 for PPPoE and 576 to 1500 for the other ... | T-195 |
| [ ] | WCT-067 | WRITE | P1 | Static address rules: a mask from /1 to /30; address and gateway in the ... | T-195 |
| [ ] | WCT-068 | WRITE | P1 | A manual DNS server must not be `0.0.0.0`, `255.255.255.255`, a multicast or loopback address, ... | T-195 |
| [ ] | WCT-069 | WRITE | P1 | Every change except the ping switch dials the connection again. IPv6 over the same ... | T-230 |
| [ ] | WCT-070 | WRITE | P2 | The connection types `l2tp`, `pptp`, `dslite`, `v6_plus` and `ocn` are shown by name only ... | - |
| [ ] | WCT-071 | WRITE | P3 | `clone_mode` is `custom` or `connected_device`. The MAC is upper case with hyphens, not all ... | - |
| [ ] | WCT-072 | WRITE | P3 | A fixed WAN port may only be the port that has the link now. ... | - |
| [ ] | WCT-073 | WRITE | P3 | VLAN can only be turned off. The port map must read back unchanged. If ... | - |
| [ ] | WCT-075 | WRITE | P1 | To switch off, send `{enable_ipv6:false}` and nothing else. To switch on, send `enable_ipv6` = ... | T-230 |
| [ ] | WCT-076 | WRITE | P1 | If the read has no `wan_version`, or it is below 1, the change is ... | T-230 |
| [ ] | WCT-077 | WRITE | P1 | Verified on the test model: off; and PPPoE with a shared session, automatic address, ... | T-230 |
| [ ] | WCT-078 | WRITE | P1 | When the connection uses an IPv6 PPPoE account of its own, a change that ... | T-230 |
| [ ] | WCT-079 | WRITE | P1 | Read-only keys are never sent back: `ip_info.ip`, `lan.ip`, `lan.prefix`, `wan_version`. | T-220 |
| [ ] | WCT-080 | WRITE | P1 | The user is told before sending: turning IPv6 on can interrupt IPv4 (it happened ... | T-191 |
| [ ] | WCT-081 | WRITE | P2 | Changing the IPv6 type can erase the IPv6 firewall rules (UP). They are part ... | - |
| [ ] | WCT-085 | WRITE | P1 | `ip` is a canonical IPv6 address, `port` a number from 1 to 65535, `protocol` ... | T-195 |
| [ ] | WCT-086 | WRITE | P1 | Just before sending, a fresh `0x4006` must say that IPv6 is on and give ... | T-195 |
| [ ] | WCT-087 | WRITE | P1 | The address must lie in the router's /64 prefix. Refused addresses: the router's own ... | T-195 |
| [ ] | WCT-088 | WRITE | P1 | The list must equal what the user saw, must not be full (32 on ... | T-227 |
| [ ] | WCT-089 | WRITE | P1 | If the read-back fails, all further changes stop until the user clears the stop. | T-227 |
| [ ] | WCT-095 | WRITE | P1 | In the DHCP body `gateway` and `ip_amount_in_use` are sent as read. There is no ... | T-220 |
| [ ] | WCT-096 | WRITE | P1 | Pool rules: both ends are canonical IPv4 addresses inside the LAN, neither being the ... | T-195 |
| [ ] | WCT-097 | WRITE | P1 | LAN address rules: the mask is `255.255.255.0`, `255.255.252.0`, `255.255.0.0` or `255.0.0.0`; the whole network ... | T-195 |
| [ ] | WCT-098 | WRITE | P1 | The LAN address read-back also checks that the DHCP pool and gateway lie in ... | T-192 |
| [ ] | WCT-100 | WRITE | P1 | Forward rules: a name of 1 to 32 characters without surrounding spaces; ports 1 ... | T-195 |
| [ ] | WCT-101 | WRITE | P1 | The external side must not include 67, 68, 546, 547, 20001 or 20002. Those ... | T-227 |
| [ ] | WCT-102 | WRITE | P1 | An external range must not overlap another forward with the same protocol. `all` overlaps ... | T-227 |
| [ ] | WCT-103 | WRITE | P2 | A forward has no on/off key. It can only be deleted. | - |
| [ ] | WCT-104 | WRITE | P1 | Changes in this group, routes and DHCP can take effect late, from 6 seconds ... | T-184 |
| [ ] | WCT-105 | WRITE | P2 | Dynamic DNS can only be switched off. Switching the vendor's own service on makes ... | - |
| [ ] | WCT-110 | WRITE | P1 | The name is plain text on the test model (DEV) and b64 on an ... | T-227 |
| [ ] | WCT-111 | WRITE | P1 | Route rules: a name of 1 to 32 characters; a contiguous mask of at ... | T-195 |
| [ ] | WCT-112 | WRITE | P1 | The gateway lies inside the LAN and is not the network or broadcast address, ... | T-227 |
| [ ] | WCT-113 | WRITE | P1 | A destination outside `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, `100.64.0.0/10` and `169.254.0.0/16` takes traffic away from the ... | T-227 |
| [ ] | WCT-120 | WRITE | P2 | `nickname` is one of the router's preset keys. Offered: `bedroom`, `hallway`, `kitchen`, `living_room`, `master_bedroom`, ... | - |
| [ ] | WCT-121 | WRITE | P1 | The main unit is never restarted: this ends the session, the internet and DHCP ... | T-189 |
| [ ] | WCT-122 | WRITE | P2 | In the restart schedule `mode` is `every_day` or `every_week`, `time` is minutes after midnight ... | - |
| [ ] | WCT-123 | WRITE | P2 | The light has three modes: always on (`enable` true, night mode false), off at ... | - |
| [ ] | WCT-130 | WRITE | P1 | The QoS body is `enable`, `has_set_bandwidth` = true, `bandwidth_mode` = `custom`, `upstream_bandwidth`, `downstream_bandwidth`, `upstream_bandwidth_max`, ... | T-220 |
| [ ] | WCT-131 | WRITE | P1 | A unit on which QoS was never set reports a rate of 100 and ... | T-232 |
| [ ] | WCT-132 | WRITE | P2 | Any write sets `has_set_bandwidth` for good (UP, X60). An undo therefore compares the switch, ... | - |
| [ ] | WCT-133 | WRITE | P2 | Whether switching the report off deletes earlier months is unknown. The user is told. | - |
| [ ] | WCT-134 | WRITE | P1 | Optimisation chooses new radio channels for the whole mesh. It needs a scan result ... | T-232 |
| [ ] | WCT-140 | WRITE | P1 | A write that is not in section 3 is refused, even if its number ... | T-171 |
| [ ] | WCT-150 | WRITE | P1 | Section 3 describes bodies for `0x420E`, `0x4216`, `0x4227` and `0x4243`. The software builds and ... | T-234 |
| [ ] | WCT-151 | READ-ONLY-SAFE | P1 | A read-only implementation refuses every opcode in this section. | T-197 |
| [ ] | WCT-160 | READ-ONLY-SAFE | P1 | The opcodes below MUST be refused in every mode, with no setting, tool or ... | T-172 |
| [ ] | WCT-161 | READ-ONLY-SAFE | P1 | Numbers outside `0x4000` to `0x7FFF` MUST be refused as business requests. Lower numbers are ... | T-172 |
| [ ] | WCT-162 | READ-ONLY-SAFE | P1 | Some harmless-looking numbers MUST NOT be probed either, because they act or reveal secrets: ... | T-197 |

## 09b. Recorded opcodes that nothing uses

File: [09b-recorded-opcodes.md](09b-recorded-opcodes.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | WCT-170 | READ-ONLY-SAFE | P1 | No opcode in this file may be sent. Most were never sent by the ... | T-197 |
| [ ] | WCT-171 | READ-ONLY-SAFE | P2 | Refuse any number that is in no catalogue, even if it lies in the ... | - |

## 10. Behaviour of each feature

File: [10-features.md](10-features.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | FEA-001 | READ-ONLY-SAFE | P1 | Every view that holds router data carries: the time of the read, whether it ... | T-210 |
| [ ] | FEA-002 | READ-ONLY-SAFE | P1 | Every value has three cases that MUST look different: a value, "the router does ... | T-092 |
| [ ] | FEA-003 | READ-ONLY-SAFE | P1 | A view fails only if its main read has no usable value, not even ... | T-210 |
| [ ] | FEA-004 | WRITE | P1 | Every setting carries "can be changed: yes or no" and the reason if not. ... | T-221 |
| [ ] | FEA-005 | WRITE | P1 | A request for a change has exactly one of these results: | T-222 |
| [ ] | FEA-006 | WRITE | P1 | A change that would set the present value again is refused as "nothing to ... | T-222 |
| [ ] | FEA-007 | WRITE | P1 | Before a change the software makes a fresh read of what it depends on ... | T-222 |
| [ ] | FEA-010 | READ-ONLY-SAFE | P1 | The overview has three independent parts: internet, units, clients. Each loads, fails and ages ... | T-152 |
| [ ] | FEA-011 | READ-ONLY-SAFE | P1 | It shows: the status line (NRM-053), total download and upload speed (NRM-045), a map ... | T-208 |
| [ ] | FEA-012 | READ-ONLY-SAFE | P2 | The WAN address is masked until the user asks to see it, because the ... | - |
| [ ] | FEA-013 | READ-ONLY-SAFE | P2 | In the map each unit shows its name, whether it is the main unit, ... | - |
| [ ] | FEA-014 | READ-ONLY-SAFE | P2 | The internet part has a named state for "unknown". It never falls back to ... | - |
| [ ] | FEA-020 | READ-ONLY-SAFE | P1 | The list has online and offline clients in two groups with counts. Each online ... | T-207 |
| [ ] | FEA-021 | READ-ONLY-SAFE | P1 | A client is linked to its unit by the unit's identifier. If the unit ... | T-207 |
| [ ] | FEA-022 | READ-ONLY-SAFE | P2 | Search looks in the name on the router, the user's own local name, IPv4 ... | - |
| [ ] | FEA-023 | READ-ONLY-SAFE | P2 | IPv6 addresses come from their own slow read (`0x4234`). It is made only after ... | - |
| [ ] | FEA-024 | READ-ONLY-SAFE | P1 | The detail view adds: all IPv6 addresses, MAC address with maker or "private address", ... | T-207 |
| [ ] | FEA-025 | READ-ONLY-SAFE | P2 | A client that is not in the router's list gives "not found", not an ... | - |
| [ ] | FEA-026 | READ-ONLY-SAFE | P2 | The user's notes stay in the software. The router does not get them. Fields: ... | - |
| [ ] | FEA-027 | WRITE | P1 | "Protected" means the software refuses to block, isolate or remove this client, by hand, ... | T-188 |
| [ ] | FEA-028 | WRITE | P1 | Guards for block, isolate and remove: the client that asks, the computer that runs ... | T-188 |
| [ ] | FEA-029 | WRITE | P2 | After a priority change ask the user to check the name of the client. ... | - |
| [ ] | FEA-030 | READ-ONLY-SAFE | P2 | Both lists show the number of entries and the maximum the router reports, for ... | - |
| [ ] | FEA-031 | READ-ONLY-SAFE | P2 | A reservation also shows whether the client is online. A reservation for a client ... | - |
| [ ] | FEA-032 | WRITE | P1 | A reservation needs an address that is inside the LAN, inside the DHCP pool, ... | T-227 |
| [ ] | FEA-033 | WRITE | P2 | When the user picks a client for a new reservation, fill in its present ... | - |
| [ ] | FEA-034 | READ-ONLY-SAFE | P2 | Show the state of the general switch and the clients marked as isolated. A ... | - |
| [ ] | FEA-035 | WRITE | P1 | The switch can be turned on only while no client is marked and every ... | T-228 |
| [ ] | FEA-036 | WRITE | P2 | Removing all offline clients is a separate action with a typed word and a ... | - |
| [ ] | FEA-040 | WRITE | P2 | Block, rename and reserve work for up to 10 clients in one batch. Each ... | - |
| [ ] | FEA-041 | WRITE | P1 | A batch is a series of ordinary single changes with all their checks. Steps: | T-193 |
| [ ] | FEA-042 | WRITE | P1 | States of one item: | T-193 |
| [ ] | FEA-043 | WRITE | P1 | After a restart the batch is finished: "sending" becomes unknown, "waiting" becomes not tried, ... | T-193 |
| [ ] | FEA-044 | WRITE | P2 | Clients that cannot take part are listed with the reason before the start: it ... | - |
| [ ] | FEA-045 | WRITE | P3 | The last finished batch stays visible until the user dismisses it, also after a ... | - |
| [ ] | FEA-050 | READ-ONLY-SAFE | P1 | The list shows for each unit: name, main or satellite, model, firmware, address, MAC ... | T-206 |
| [ ] | FEA-051 | READ-ONLY-SAFE | P2 | The unit view adds the link to the mesh and its clients. There is ... | - |
| [ ] | FEA-052 | WRITE | P2 | The location can be changed only from one preset to another preset. A unit ... | - |
| [ ] | FEA-053 | WRITE | P1 | Only a connected satellite can be restarted, with a typed word. The main unit ... | T-232 |
| [ ] | FEA-054 | READ-ONLY-SAFE | P2 | After a restart command the unit list keeps reporting the satellite as connected for ... | - |
| [ ] | FEA-055 | READ-ONLY-SAFE | P3 | Three modes: always on, always off, off at set times. Rule: light disabled means ... | - |
| [ ] | FEA-056 | WRITE | P3 | The change sends all four fields as read and changes only the switches. Only ... | - |
| [ ] | FEA-057 | READ-ONLY-SAFE | P3 | Show on or off, every day or a weekday, and the time in router ... | - |
| [ ] | FEA-058 | WRITE | P3 | Saving needs a typed word because the whole network restarts. On the test model ... | - |
| [ ] | FEA-060 | READ-ONLY-SAFE | P1 | Show for each network: name, on or off, security, hidden or not, the bands ... | T-209 |
| [ ] | FEA-061 | READ-ONLY-SAFE | P1 | Never put a password into the view. Only say whether one exists. Showing it ... | T-098 |
| [ ] | FEA-062 | READ-ONLY-SAFE | P2 | The guest network also shows: whether guests can reach the local network (the inverse ... | - |
| [ ] | FEA-063 | READ-ONLY-SAFE | P2 | If the reply lacks a part (guest, IoT, a band), show "not reported by ... | - |
| [ ] | FEA-064 | WRITE | P1 | Changing the main network's name, password or visibility needs a typed word. Before it ... | T-229 |
| [ ] | FEA-065 | WRITE | P2 | The guest network can be switched, renamed and given a password and duration. Changing ... | - |
| [ ] | FEA-066 | WRITE | P2 | The IoT network can be changed only while it is off. It can only ... | - |
| [ ] | FEA-067 | READ-ONLY-SAFE | P3 | Show for each unit: waiting, open for a device with the seconds left, a ... | - |
| [ ] | FEA-068 | WRITE | P3 | Start it on one unit at a time, with a typed word; the window ... | - |
| [ ] | FEA-070 | READ-ONLY-SAFE | P3 | Energy saving: on or off, whole day or set times in router time. Wi-Fi ... | - |
| [ ] | FEA-071 | WRITE | P2 | Energy saving can be switched when it is set to the low power mode ... | - |
| [ ] | FEA-072 | WRITE | P2 | The Wi-Fi schedule is shown but not changed on the test model. It can ... | - |
| [ ] | FEA-073 | READ-ONLY-SAFE | P3 | Two switches from `0x4208` and `0x421B`. If the read gives nothing, show "not reported" ... | - |
| [ ] | FEA-074 | WRITE | P3 | Both can be switched without a typed word. Say that some old devices cannot ... | - |
| [ ] | FEA-080 | READ-ONLY-SAFE | P1 | Status part: online, offline or unknown; address, mask, gateway, both DNS servers, connection type, ... | T-208 |
| [ ] | FEA-081 | READ-ONLY-SAFE | P2 | Say when IPv6 uses the IPv4 account, because a change of IPv4 then also ... | - |
| [ ] | FEA-082 | WRITE | P1 | Can be changed: DNS servers (automatic or two addresses), the address values of a ... | T-230 |
| [ ] | FEA-083 | WRITE | P1 | A connection change is a watched change: it is undone unless the user keeps ... | T-230 |
| [ ] | FEA-084 | READ-ONLY-SAFE | P2 | "Answer pings from the internet" is read from `0x4004`. For the direction of this ... | - |
| [ ] | FEA-085 | WRITE | P2 | Switching it needs a typed word. | - |
| [ ] | FEA-086 | READ-ONLY-SAFE | P1 | Status part: on or off; type; internet state from `0x400C`; WAN address from `0x4006`, ... | T-208 |
| [ ] | FEA-087 | READ-ONLY-SAFE | P2 | If the reply lacks a key or names an unknown type, show the status ... | - |
| [ ] | FEA-088 | WRITE | P1 | While IPv6 is off, the router does not report how it was set up. ... | T-230 |
| [ ] | FEA-089 | WRITE | P1 | Options that were never tried are marked. To send one the user ticks a ... | T-230 |
| [ ] | FEA-090 | READ-ONLY-SAFE | P2 | Show each rule: target address, port or port text, protocol, name, and the number ... | - |
| [ ] | FEA-091 | WRITE | P2 | Rules can be added and edited only while IPv6 is on and has a ... | - |
| [ ] | FEA-092 | WRITE | P3 | Presets for common services fill in name, port and protocol. If the client list ... | - |
| [ ] | FEA-093 | READ-ONLY-SAFE | P3 | MAC clone: on or off, source, address, and the client it belongs to. | - |
| [ ] | FEA-094 | READ-ONLY-SAFE | P3 | WAN port: automatic or fixed, the port in use (the fixed port, else the ... | - |
| [ ] | FEA-095 | READ-ONLY-SAFE | P3 | VLAN and TV: on if any of the three flags is true, unknown if ... | - |
| [ ] | FEA-096 | WRITE | P3 | The project decided not to offer changes for these three, because a wrong value ... | - |
| [ ] | FEA-100 | READ-ONLY-SAFE | P2 | DHCP view: pool start and end, gateway, DNS servers handed out, whether the router's ... | - |
| [ ] | FEA-101 | READ-ONLY-SAFE | P2 | LAN view: address, mask, and what depends on them: number of reservations, forwards, routes. | - |
| [ ] | FEA-102 | WRITE | P1 | Only the DNS servers of DHCP can be changed. The pool is shown only. ... | T-231 |
| [ ] | FEA-103 | WRITE | P1 | The check of a new pool or LAN needs all of: reservations, leases, unit ... | T-231 |
| [ ] | FEA-104 | READ-ONLY-SAFE | P2 | Port forwarding: list with name, protocol, external port or range, internal address and port, ... | - |
| [ ] | FEA-105 | WRITE | P2 | A route to a destination outside the private address ranges needs a typed word, ... | - |
| [ ] | FEA-106 | READ-ONLY-SAFE | P3 | UPnP and SIP helper: one switch each. DDNS: on or off, provider, domain, status. | - |
| [ ] | FEA-107 | WRITE | P3 | UPnP and the SIP helper can be switched. UPnP can take minutes to show ... | - |
| [ ] | FEA-110 | READ-ONLY-SAFE | P2 | Show on or off, download and upload rate in Mbps, the maxima, and the ... | - |
| [ ] | FEA-111 | WRITE | P2 | The rate can be changed while QoS is on, from 1 to 1000 Mbps ... | - |
| [ ] | FEA-112 | WRITE | P3 | Warn when the new rate is less than half of the last measured speed. ... | - |
| [ ] | FEA-113 | WRITE | P3 | Fill in from a speed test: 90 % of the measured speed, rounded down, ... | - |
| [ ] | FEA-120 | READ-ONLY-SAFE | P2 | Show for each band the channel in use and whether the configured value is ... | - |
| [ ] | FEA-121 | WRITE | P1 | The scan has a read opcode but makes the router act. Therefore: only on ... | T-232 |
| [ ] | FEA-122 | WRITE | P1 | Record the attempt before sending. If it surely never left, take the record back ... | T-232 |
| [ ] | FEA-123 | READ-ONLY-SAFE | P2 | Result states: no scan yet, running, improvement possible, none needed, scan too old. A ... | - |
| [ ] | FEA-124 | WRITE | P1 | Optimise needs a fresh scan that recommends it, a typed word, and every satellite ... | T-232 |
| [ ] | FEA-125 | WRITE | P2 | The result shows the channel of each band before and after, says when all ... | - |
| [ ] | FEA-126 | WRITE | P3 | On firmware with the newer method, the scan answers only with a duration, and ... | - |
| [ ] | FEA-130 | READ-ONLY-SAFE | P2 | Read the report only when the user opens it or asks for new data. ... | - |
| [ ] | FEA-131 | READ-ONLY-SAFE | P2 | For each month show: total traffic, traffic for each day, connected clients for each ... | - |
| [ ] | FEA-132 | READ-ONLY-SAFE | P3 | Three separate cases: the report is empty (no months yet), recording is off, the ... | - |
| [ ] | FEA-133 | WRITE | P3 | Switching recording off may erase the old months. Nobody tried it, so the change ... | - |
| [ ] | FEA-140 | WRITE | P2 | Actions: guest network on, guest network off, block one client, unblock one client. The ... | - |
| [ ] | FEA-141 | WRITE | P2 | A schedule has an action, one to seven weekdays, a time to the minute, ... | T-194 |
| [ ] | FEA-142 | WRITE | P2 | The next run is computed from the wall clock in the stored zone. If ... | T-194 |
| [ ] | FEA-143 | WRITE | P1 | The timer looks every 15 seconds. For each due schedule, in this order: | T-194 |
| [ ] | FEA-144 | WRITE | P1 | Executing a run: repeat the steps below, 30 seconds apart, until it ends or ... | T-194 |
| [ ] | FEA-145 | WRITE | P2 | When the session is "unreachable" (SES-091), first test the port with a bare connection ... | T-194 |
| [ ] | FEA-146 | WRITE | P1 | States of a run: pending, sending, done, already so, skipped, failed, missed, unknown. After ... | T-194 |
| [ ] | FEA-147 | WRITE | P2 | After the third consecutive failure the schedule pauses. Keep that state and store the ... | T-194 |
| [ ] | FEA-148 | WRITE | P1 | Guest network on: refuse unless both bands use WPA2 and keep guests off the ... | T-194 |
| [ ] | FEA-149 | WRITE | P1 | Block: the guards of FEA-028 apply. The software also stores which client made the ... | T-194 |
| [ ] | FEA-150 | WRITE | P2 | Tell the user: the software must be running; late runs are not caught up; ... | T-194 |
| [ ] | FEA-151 | WRITE | P2 | Show for each schedule: next run, last run with result, why it is paused, ... | - |
| [ ] | FEA-160 | READ-ONLY-SAFE | P3 | Menu entries for features that are missing on purpose SHOULD say so and give ... | - |

## 10b. Diagnostics, connection history and speed test

File: [10b-diagnostics-and-history.md](10b-diagnostics-and-history.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | DIA-001 | READ-ONLY-SAFE | P1 | Active probes (echo, route trace, large-packet test, name lookup, throughput) MUST run on the ... | T-211 |
| [ ] | DIA-002 | READ-ONLY-SAFE | P1 | A probe that cannot run on this host (tool missing, permission denied) MUST be ... | T-111 |
| [ ] | DIA-003 | READ-ONLY-SAFE | P1 | Probe targets MUST be IPv4 literals, IPv6 literals or strictly validated host names. Anything ... | T-114 |
| [ ] | DIA-004 | READ-ONLY-SAFE | P1 | External tools MUST be started with an argument list, never through a shell, with ... | T-114 |
| [ ] | DIA-005 | READ-ONLY-SAFE | P2 | No default or configured probe target may be a host name that belongs to ... | T-114 |
| [ ] | DIA-006 | READ-ONLY-SAFE | P2 | The software MUST NOT contact the modem or optical terminal in front of the ... | - |
| [ ] | DIA-010 | READ-ONLY-SAFE | P1 | A silent target MUST be reported as a completed series with 100 % loss, ... | T-111 |
| [ ] | DIA-011 | READ-ONLY-SAFE | P2 | A route trace that runs out of time MUST keep the hops already reported. | - |
| [ ] | DIA-012 | READ-ONLY-SAFE | P2 | On start, the software SHOULD test once whether it can ping the loopback address ... | - |
| [ ] | DIA-013 | READ-ONLY-SAFE | P3 | On Windows, success MUST be decided from reply lines, not from the exit status: ... | T-118 |
| [ ] | DIA-014 | READ-ONLY-SAFE | P3 | On Windows, a do-not-fragment test over IPv6 MUST be "unavailable", because the tool offers ... | - |
| [ ] | DIA-020 | READ-ONLY-SAFE | P2 | The check MUST return the time and the steps in the fixed order above. ... | - |
| [ ] | DIA-021 | READ-ONLY-SAFE | P2 | An unreadable router MUST be "unknown", not a failure, and the lookup MUST still ... | - |
| [ ] | DIA-030 | READ-ONLY-SAFE | P1 | Only one run may exist at a time. A second request during a run ... | T-112 |
| [ ] | DIA-031 | READ-ONLY-SAFE | P1 | A new run within 30 s of the end of the previous run MUST ... | T-112 |
| [ ] | DIA-032 | READ-ONLY-SAFE | P1 | A run MUST ask the router again. The internet status read (`0x400C`) goes first ... | T-211 |
| [ ] | DIA-033 | READ-ONLY-SAFE | P1 | After a successful first read, request the IPv4 settings (`0x4004`), IPv6 settings (`0x4006`), node ... | T-211 |
| [ ] | DIA-034 | READ-ONLY-SAFE | P1 | A value counts as "from this run" only if it is not stale and ... | T-113 |
| [ ] | DIA-035 | READ-ONLY-SAFE | P2 | When a router-based check has no result from this run but an older value ... | T-113 |
| [ ] | DIA-036 | READ-ONLY-SAFE | P2 | Probe addresses MAY be taken from cached replies of any age, because the answer ... | - |
| [ ] | DIA-037 | READ-ONLY-SAFE | P2 | After the router reads, run in parallel: echo to the router, echo to the ... | - |
| [ ] | DIA-038 | READ-ONLY-SAFE | P2 | Then, if a public IPv4 target answered, send one do-not-fragment echo to it. Payload ... | - |
| [ ] | DIA-039 | READ-ONLY-SAFE | P1 | A run MUST always end with a verdict, also when nothing could be read ... | T-211 |
| [ ] | DIA-040 | READ-ONLY-SAFE | P1 | The checks MUST follow the tables in this section. | T-110 |
| [ ] | DIA-041 | READ-ONLY-SAFE | P1 | `link_status = plugged` MUST NOT be used as proof that a cable is present ... | T-110 |
| [ ] | DIA-050 | READ-ONLY-SAFE | P1 | Sort the checks by layer, keeping the original order inside a layer. The first ... | T-110 |
| [ ] | DIA-051 | READ-ONLY-SAFE | P1 | With no `fail` and no `warn`: the outcome is "healthy" only if both the ... | T-110 |
| [ ] | DIA-052 | READ-ONLY-SAFE | P2 | The verdict MUST contain the outcome (`healthy`, `warning`, `problem`, `inconclusive`), the deciding layer, a ... | - |
| [ ] | DIA-055 | READ-ONLY-SAFE | P2 | `error_code` 1 in the IPv6 part, together with an `unknown` dial state, means that ... | - |
| [ ] | DIA-060 | READ-ONLY-SAFE | P2 | For one client, return a Wi-Fi verdict from its level and the backhaul of ... | - |
| [ ] | DIA-061 | READ-ONLY-SAFE | P2 | If the client's node has a wireless backhaul with level 1, the verdict MUST ... | - |
| [ ] | DIA-062 | READ-ONLY-SAFE | P2 | The router's level decides. The dBm value is evidence only: the vendor app has ... | - |
| [ ] | DIA-070 | READ-ONLY-SAFE | P1 | While the software runs, take one sample about every minute: the first at start, ... | T-212 |
| [ ] | DIA-071 | READ-ONLY-SAFE | P1 | Sampling MUST NOT cause a router read or a login. It looks at values ... | T-115 |
| [ ] | DIA-072 | READ-ONLY-SAFE | P1 | Record the router's own status only if the cached internet status was read within ... | T-212 |
| [ ] | DIA-073 | READ-ONLY-SAFE | P2 | Remember the last known router address, gateway and IPv6 on/off state, so probes continue ... | - |
| [ ] | DIA-074 | READ-ONLY-SAFE | P2 | Store at most one sample per millisecond timestamp. Keep samples for 30 days. | - |
| [ ] | DIA-080 | READ-ONLY-SAFE | P1 | Classify samples with this table. A gateway that was never seen answering MUST NOT ... | T-116 |
| [ ] | DIA-081 | READ-ONLY-SAFE | P1 | Walk the samples in time order with these rules: | T-116 |
| [ ] | DIA-082 | READ-ONLY-SAFE | P1 | An outage takes its layer and cause from its highest-ranked sample. At equal rank, ... | T-116 |
| [ ] | DIA-083 | READ-ONLY-SAFE | P1 | Merge an outage into the previous one if it starts at most 60 s ... | T-116 |
| [ ] | DIA-084 | READ-ONLY-SAFE | P1 | A gap means the software was not running. It MUST be shown as "no ... | T-116 |
| [ ] | DIA-090 | READ-ONLY-SAFE | P2 | A query takes a start and an end time. Default: the last 24 hours. ... | T-117 |
| [ ] | DIA-091 | READ-ONLY-SAFE | P2 | Return at most about 500 averaged points. Bucket length = the larger of 60 ... | T-117 |
| [ ] | DIA-092 | READ-ONLY-SAFE | P2 | Each point holds the bucket start, the mean latency and loss for each target ... | T-117 |
| [ ] | DIA-093 | READ-ONLY-SAFE | P2 | The summary holds the number of samples, the uptime (100 × (1 − bad ... | T-117 |
| [ ] | DIA-094 | READ-ONLY-SAFE | P3 | When computing uptime and the "outage" mark of a point, the source classifies each ... | T-117 |
| [ ] | DIA-095 | READ-ONLY-SAFE | P3 | A month holds about 43,000 samples. The source's target for a query is 50 ... | T-117 |
| [ ] | DIA-100 | READ-ONLY-SAFE | P2 | Run only on a user's request, one at a time, and at least 5 ... | T-119 |
| [ ] | DIA-101 | READ-ONLY-SAFE | P2 | Refuse to start while a change to the router is being applied or waits ... | T-119 |
| [ ] | DIA-102 | READ-ONLY-SAFE | P2 | Do not send cookies, tokens, accounts or identifying headers. Do not send results to ... | T-119 |
| [ ] | DIA-110 | READ-ONLY-SAFE | P3 | Limits for a run: 30 s in total and 2,000,000,000 bytes in both directions ... | T-119 |
| [ ] | DIA-111 | READ-ONLY-SAFE | P3 | On HTTP 429, stop that direction at once and do not retry. Keep the ... | T-119 |
| [ ] | DIA-112 | READ-ONLY-SAFE | P3 | A rate above the link speed of the outgoing interface is impossible. Drop the ... | T-119 |
| [ ] | DIA-113 | READ-ONLY-SAFE | P3 | An empty successful download reply MUST end that connection as failed, not start a ... | T-119 |
| [ ] | DIA-114 | READ-ONLY-SAFE | P3 | Store for each run: start, end, status, message, latency, jitter, both rates in Mbps, ... | T-119 |

## 11. Stored data, retention and backup

File: [11-persistence.md](11-persistence.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | PER-001 | READ-ONLY-SAFE | P1 | Store every moment as UTC epoch milliseconds. Convert to local time only for display ... | T-213 |
| [ ] | PER-002 | READ-ONLY-SAFE | P1 | Data gathered from a simulated router MUST be kept in a separate store from ... | T-059 |
| [ ] | PER-003 | READ-ONLY-SAFE | P1 | Only one running copy of the software may use a store. Take an exclusive ... | T-130 |
| [ ] | PER-004 | READ-ONLY-SAFE | P2 | Changes to the storage layout MUST be applied automatically and forward-only at start, before ... | - |
| [ ] | PER-005 | READ-ONLY-SAFE | P1 | The store and its folder MUST be readable only by the account that runs ... | T-213 |
| [ ] | PER-006 | READ-ONLY-SAFE | P2 | The interface used by screens MUST NOT return stored raw values (snapshots, request bodies, ... | - |
| [ ] | PER-010 | READ-ONLY-SAFE | P1 | The login lock and its in-progress marker MUST be durable before the password is ... | T-043 |
| [ ] | PER-011 | READ-ONLY-SAFE | P1 | Never store the router password in this store. The source reads it from its ... | T-213 |
| [ ] | PER-012 | READ-ONLY-SAFE | P2 | Identify clients in long-lived records by a hash of the normalised MAC address, not ... | - |
| [ ] | PER-013 | READ-ONLY-SAFE | P2 | Do not store client addresses, names or traffic in the connection history. A row ... | - |
| [ ] | PER-014 | READ-ONLY-SAFE | P2 | The connection history SHOULD stay small enough to query directly. Measured by the source: ... | - |
| [ ] | PER-015 | READ-ONLY-SAFE | P3 | Client notes are local only. The router does not get them, and the screen ... | - |
| [ ] | PER-020 | READ-ONLY-SAFE | P2 | Run the sweep at start and every 6 hours. | - |
| [ ] | PER-021 | READ-ONLY-SAFE | P2 | Delete at most 1,000 rows per kind in one step and pause 1 second ... | - |
| [ ] | PER-022 | WRITE | P1 | The sweep MUST NOT delete an unfinished job, whatever its age. Its age is ... | T-131 |
| [ ] | PER-023 | WRITE | P1 | The sweep MUST NOT delete the newest snapshot of any read. It is the ... | T-131 |
| [ ] | PER-024 | READ-ONLY-SAFE | P2 | Expired panel sessions are removed by the same sweep. An expired session is refused ... | - |
| [ ] | PER-030 | WRITE | P1 | A write job MUST record, before anything is sent: which area and which write; ... | T-222 |
| [ ] | PER-031 | WRITE | P1 | While it runs, a job MUST also record: its state, the time of the ... | T-222 |
| [ ] | PER-032 | WRITE | P1 | Creating a job and checking that no other job is in flight MUST be ... | T-222 |
| [ ] | PER-033 | WRITE | P1 | Every change of the undo state MUST be conditional on the state it expects ... | T-222 |
| [ ] | PER-034 | WRITE | P2 | Cut error text at 500 characters before storing it, and mask secrets first. | - |
| [ ] | PER-035 | WRITE | P1 | Passwords that a job no longer needs MUST be removed from its stored bodies. ... | T-224 |
| [ ] | PER-036 | WRITE | P2 | The change history shows the newest rows first, at most 100 per request, and ... | - |
| [ ] | PER-040 | READ-ONLY-SAFE | P2 | Make one backup a day at 03:30 local time. If the software starts on ... | - |
| [ ] | PER-041 | READ-ONLY-SAFE | P2 | A backup MUST NOT read from the router. | - |
| [ ] | PER-042 | READ-ONLY-SAFE | P2 | Each backup has two files named by local date: a complete copy of the ... | - |
| [ ] | PER-043 | READ-ONLY-SAFE | P2 | The reference export holds, for each router read, the newer of the in-memory copy ... | - |
| [ ] | PER-044 | READ-ONLY-SAFE | P2 | Write each file under a temporary name and rename it when complete. Write the ... | T-132 |
| [ ] | PER-045 | READ-ONLY-SAFE | P2 | The backup folder and files MUST be private to the owner (on systems with ... | - |
| [ ] | PER-046 | WRITE | P1 | The copy (not the live store) MUST be marked "writes stopped", with a reason ... | T-133 |
| [ ] | PER-047 | READ-ONLY-SAFE | P2 | Keep the newest 14 files of each kind. Remove leftover temporary files of a ... | T-132 |
| [ ] | PER-048 | READ-ONLY-SAFE | P2 | A failed backup MUST be logged, MUST clean up its temporary files, MUST NOT ... | T-132 |
| [ ] | PER-049 | READ-ONLY-SAFE | P3 | Release memory used by the copy afterwards. The source saw about 5 MB kept ... | - |
| [ ] | PER-050 | READ-ONLY-SAFE | P2 | Document the restore procedure, including the side files of the storage engine. | - |
| [ ] | PER-051 | WRITE | P1 | After a restore, the user MUST check the router's settings before clearing the write ... | T-133 |

## 12. Login, server interface, configuration and setup

File: [12-panel-platform.md](12-panel-platform.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | PNL-001 | READ-ONLY-SAFE | P1 | If the software listens on a network, every request except a health check and ... | T-214 |
| [ ] | PNL-002 | READ-ONLY-SAFE | P1 | Store the password only as a slow salted hash. The source uses scrypt with ... | T-214 |
| [ ] | PNL-003 | READ-ONLY-SAFE | P1 | After 5 attempts within 15 minutes, refuse all attempts for 15 minutes. Count an ... | T-135 |
| [ ] | PNL-004 | READ-ONLY-SAFE | P1 | A login creates a random 32-byte token. Give it to the browser in a ... | T-214 |
| [ ] | PNL-005 | READ-ONLY-SAFE | P2 | A login lasts 7 days without use and 30 days at most. Record use ... | - |
| [ ] | PNL-006 | READ-ONLY-SAFE | P1 | Refuse any request that can change state if it lacks a custom header, or ... | T-136 |
| [ ] | PNL-010 | READ-ONLY-SAFE | P1 | Validate every input. Refuse unknown values. Never pass user text into a command, a ... | T-214 |
| [ ] | PNL-011 | READ-ONLY-SAFE | P1 | An unexpected fault returns a generic error. Details go to the log only. | T-214 |
| [ ] | PNL-012 | READ-ONLY-SAFE | P2 | Live data MUST NOT be cached by browsers or proxies. Files whose names contain ... | - |
| [ ] | PNL-013 | READ-ONLY-SAFE | P3 | Compress replies larger than 4,096 bytes. | - |
| [ ] | PNL-014 | READ-ONLY-SAFE | P1 | When a request ends early because the user left, drop its waiting router reads ... | T-077 |
| [ ] | PNL-015 | WRITE | P1 | To protect the user from cutting off their own device, find the requesting device ... | T-233 |
| [ ] | PNL-020 | READ-ONLY-SAFE | P1 | Use the router password exactly as typed. Do not trim it. Trim the account ... | T-008 |
| [ ] | PNL-021 | READ-ONLY-SAFE | P1 | After a refused router login, unlocking needs all of this: 15 minutes since the ... | T-047 |
| [ ] | PNL-022 | READ-ONLY-SAFE | P2 | Record each unlock in the change history. | - |
| [ ] | PNL-030 | READ-ONLY-SAFE | P1 | The default is the simulated router. Live operation MUST be a separate, deliberate choice. ... | T-138 |
| [ ] | PNL-031 | WRITE | P1 | Write areas that were allowed for the simulator MUST NOT apply to a real ... | T-138 |
| [ ] | PNL-032 | READ-ONLY-SAFE | P1 | A production start MUST refuse to listen on all interfaces, in any spelling of ... | T-137 |
| [ ] | PNL-033 | READ-ONLY-SAFE | P2 | A wrong setting stops the start with a message that names the setting. It ... | - |
| [ ] | PNL-034 | WRITE | P1 | A new kind of write in a later version MUST stay off until the ... | T-221 |
| [ ] | PNL-040 | READ-ONLY-SAFE | P1 | Mask secrets in every log line: the configured secrets, and secrets typed at run ... | T-013, T-134 |
| [ ] | PNL-041 | READ-ONLY-SAFE | P1 | Then mask everything that looks like a MAC address. | T-134 |
| [ ] | PNL-042 | READ-ONLY-SAFE | P2 | Log at start: listening address, live or simulated, and the allowed write areas. | - |
| [ ] | PNL-050 | READ-ONLY-SAFE | P1 | Follow this order. In particular, nothing may contact the router before the claim in ... | T-215 |
| [ ] | PNL-051 | READ-ONLY-SAFE | P1 | On a normal stop, close the router session so the vendor's app can log ... | T-057 |
| [ ] | PNL-052 | READ-ONLY-SAFE | P2 | After an unexpected fatal fault, log it and exit, so that a supervisor can ... | - |
| [ ] | PNL-060 | READ-ONLY-SAFE | P1 | Ask everything first and save at the end. Cancelling changes nothing. | T-139 |
| [ ] | PNL-061 | READ-ONLY-SAFE | P1 | Setup may send only the discovery datagram (02). It MUST NOT connect or log ... | T-139 |
| [ ] | PNL-062 | READ-ONLY-SAFE | P1 | Send discovery only to `192.168.68.1` and to the first address of each private IPv4 ... | T-216 |
| [ ] | PNL-063 | READ-ONLY-SAFE | P1 | Before asking for the account password, say that the router checks it locally, that ... | T-216 |
| [ ] | PNL-064 | WRITE | P1 | Offer the write permission as: nothing (default), everyday changes, everything (with a second confirmation ... | T-221 |
| [ ] | PNL-065 | READ-ONLY-SAFE | P2 | The product's own password has at least 8 characters. | - |
| [ ] | PNL-066 | READ-ONLY-SAFE | P2 | Ask who may open it: this computer only (default), or other devices at home. ... | - |
| [ ] | PNL-067 | READ-ONLY-SAFE | P1 | Save atomically and readable only by the owner. Keep unknown lines of an existing ... | T-141 |
| [ ] | PNL-068 | READ-ONLY-SAFE | P1 | When switching to live, write the live choice last. When leaving live, write it ... | T-140 |
| [ ] | PNL-069 | WRITE | P1 | Warn before setup continues on a live installation: a change that still waits for ... | T-226 |
| [ ] | PNL-070 | READ-ONLY-SAFE | P2 | At the end, tell the user to reserve this computer's address in the router ... | - |
| [ ] | PNL-080 | READ-ONLY-SAFE | P2 | A launcher runs setup if it was never completed, then starts the software and ... | - |
| [ ] | PNL-081 | READ-ONLY-SAFE | P2 | If the software already runs in the same mode, only open the interface. If ... | - |
| [ ] | PNL-082 | READ-ONLY-SAFE | P2 | If the configured private address is not present yet, wait up to 60 seconds, ... | - |
| [ ] | PNL-083 | READ-ONLY-SAFE | P3 | A port that is taken or reserved gives a message that names the port ... | - |

## 12b. Platform differences

File: [12b-platform-differences.md](12b-platform-differences.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | PLT-001 | READ-ONLY-SAFE | P1 | The router protocol (02 to 04) MUST behave the same on every platform. The ... | T-217 |
| [ ] | PLT-002 | READ-ONLY-SAFE | P1 | A feature that a platform cannot support MUST report "unavailable" there. It MUST NOT ... | T-111 |
| [ ] | PLT-003 | WRITE | P1 | If a platform cannot tell the software its own network addresses, changes that could ... | T-233 |
| [ ] | PLT-010 | READ-ONLY-SAFE | P1 | List the computer's IPv4 interfaces with address, mask and name, without the loopback. Use ... | T-216 |
| [ ] | PLT-011 | READ-ONLY-SAFE | P2 | Count as a home network only 10.0.0.0/8, 172.16.0.0/12 and 192.168.0.0/16. This leaves out link-local ... | - |
| [ ] | PLT-012 | READ-ONLY-SAFE | P2 | Sort virtual adapters last: virtual switches, virtual machines, containers, bridges, Linux subsystems and tunnels. ... | - |
| [ ] | PLT-013 | READ-ONLY-SAFE | P2 | Read the interface list when it is needed, not once at start. Addresses change. | - |
| [ ] | PLT-014 | READ-ONLY-SAFE | P2 | A container needs the host's real network. In a separate container network, discovery, interface ... | - |
| [ ] | PLT-020 | WRITE | P1 | Use the neighbour table for "is this the device you are using" before a ... | T-233 |
| [ ] | PLT-021 | READ-ONLY-SAFE | P2 | Only read the local table. Do not send packets for it. | - |
| [ ] | PLT-030 | READ-ONLY-SAFE | P1 | Never decide "reachable" on Windows from the exit code or from translated words. | T-118 |
| [ ] | PLT-031 | READ-ONLY-SAFE | P2 | Start tools without showing a window. | - |
| [ ] | PLT-032 | READ-ONLY-SAFE | P2 | If the trace is stopped by its time limit, use the hops printed so ... | - |
| [ ] | PLT-033 | READ-ONLY-SAFE | P2 | Prefer sending echo requests from the program itself where the platform allows it without ... | - |
| [ ] | PLT-040 | READ-ONLY-SAFE | P1 | On every platform the router password MUST be readable only by the user who ... | T-213 |
| [ ] | PLT-041 | READ-ONLY-SAFE | P2 | Warn against folders that are synchronised or shared. | - |
| [ ] | PLT-042 | READ-ONLY-SAFE | P2 | A bind-mounted folder that the container runtime creates belongs to root, and a normal ... | - |
| [ ] | PLT-050 | READ-ONLY-SAFE | P1 | Closing the window or stopping the service MUST release the router session first (04). ... | T-217 |
| [ ] | PLT-051 | READ-ONLY-SAFE | P2 | On Linux, do not handle the hang-up signal, so that the software can keep ... | - |
| [ ] | PLT-052 | READ-ONLY-SAFE | P2 | At computer start the network may not be ready. Wait for the address as ... | - |
| [ ] | PLT-060 | READ-ONLY-SAFE | P1 | After resume, treat the router connection as unknown. Close it and reconnect on the ... | T-217 |
| [ ] | PLT-061 | WRITE | P1 | While a change is running or waits for a decision, tell the user not ... | T-226 |
| [ ] | PLT-062 | READ-ONLY-SAFE | P2 | If the vendor app might have taken the session during sleep, the normal "app ... | - |
| [ ] | PLT-063 | READ-ONLY-SAFE | P1 | Before the first login after a network change, run discovery and check the host ... | T-217 |
| [ ] | PLT-064 | READ-ONLY-SAFE | P2 | If the computer has no address in the router's network, say so and wait. ... | - |
| [ ] | PLT-065 | WRITE | P1 | For changes of internet, local network, address server, IPv6 or Wi-Fi settings, advise a ... | T-233 |
| [ ] | PLT-070 | READ-ONLY-SAFE | P2 | On first start ask for the server address. Accept `http` or `https`. With no ... | - |
| [ ] | PLT-071 | READ-ONLY-SAFE | P1 | Refuse an address with user information, a backslash, an invalid port, an invalid host ... | T-218 |
| [ ] | PLT-072 | READ-ONLY-SAFE | P1 | Without encryption (`http`), accept only addresses that cannot be on the internet: private IPv4 ... | T-218 |
| [ ] | PLT-073 | READ-ONLY-SAFE | P1 | The view stays on the saved origin (scheme, host and port). A link to ... | T-218 |
| [ ] | PLT-074 | READ-ONLY-SAFE | P2 | Switch off file access, content access, mixed content and extra windows. Exclude all data ... | - |
| [ ] | PLT-075 | READ-ONLY-SAFE | P2 | If the page cannot be loaded, or its certificate is bad, show a screen ... | - |
| [ ] | PLT-076 | READ-ONLY-SAFE | P3 | "Back" goes back in the page, then leaves the app. The address can also ... | - |
| [ ] | PLT-077 | READ-ONLY-SAFE | P3 | The page tells the app whether it is dark, so the system bars match. | - |
| [ ] | PLT-080 | READ-ONLY-SAFE | P2 | An update MUST keep settings and data. Update only when no change is active ... | - |
| [ ] | PLT-081 | READ-ONLY-SAFE | P2 | Publish nothing until every package of that version was built and started once in ... | - |
| [ ] | PLT-082 | READ-ONLY-SAFE | P2 | Check downloaded build inputs against a fixed checksum. | - |
| [ ] | PLT-083 | READ-ONLY-SAFE | P3 | Version numbers used by an operating system to order updates must always grow. | - |

## 13. Behaviour of the user interface

File: [13-client-behaviour.md](13-client-behaviour.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | CLI-001 | READ-ONLY-SAFE | P2 | Offer three main sections: overview, clients, and a menu of everything else. On a ... | - |
| [ ] | CLI-002 | READ-ONLY-SAFE | P2 | Every screen and every selected client has its own address, so it can be ... | - |
| [ ] | CLI-003 | READ-ONLY-SAFE | P3 | The menu can be searched by title and by common alternative words. A matching ... | - |
| [ ] | CLI-004 | READ-ONLY-SAFE | P2 | Features that exist in the vendor's app but not here are listed as not ... | - |
| [ ] | CLI-005 | READ-ONLY-SAFE | P3 | Theme choice is system, light or dark, stored on the device. If storage is ... | - |
| [ ] | CLI-006 | READ-ONLY-SAFE | P2 | An about screen states that the software is unofficial, that it does not contact ... | - |
| [ ] | CLI-007 | READ-ONLY-SAFE | P1 | A permanent mark shows "simulated" or "live" and "read-only" or "changes allowed". | T-219 |
| [ ] | CLI-010 | READ-ONLY-SAFE | P1 | Validate every reply against its expected shape before using it. A reply that does ... | T-219 |
| [ ] | CLI-011 | READ-ONLY-SAFE | P1 | A screen MUST NOT retry failed requests automatically in quick succession. The next regular ... | T-219 |
| [ ] | CLI-012 | READ-ONLY-SAFE | P2 | Cancel a screen's requests when the user leaves it, so the router queue does ... | - |
| [ ] | CLI-013 | READ-ONLY-SAFE | P1 | When a reply says "old value, refresh under way", ask once more shortly after. ... | T-081 |
| [ ] | CLI-014 | READ-ONLY-SAFE | P1 | Keep the last data on screen while new data loads. Exception: never show one ... | T-154 |
| [ ] | CLI-015 | READ-ONLY-SAFE | P3 | After the first data has arrived, the code of the main screens may be ... | - |
| [ ] | CLI-016 | READ-ONLY-SAFE | P2 | The monthly report and the per-client diagnosis are not refetched on window focus and ... | - |
| [ ] | CLI-020 | READ-ONLY-SAFE | P1 | When data is stale, show the clock time of the last known data. When ... | T-151 |
| [ ] | CLI-021 | READ-ONLY-SAFE | P2 | Hold the notice back for 16 seconds while a refresh is under way, so ... | T-151 |
| [ ] | CLI-022 | READ-ONLY-SAFE | P2 | A screen built from several reads uses the oldest read time. It is stale ... | - |
| [ ] | CLI-023 | READ-ONLY-SAFE | P1 | When there is no data at all, show the reason, point to the connection ... | T-210 |
| [ ] | CLI-024 | READ-ONLY-SAFE | P1 | When one part of a screen fails, show the others. The overview is "unavailable" ... | T-152 |
| [ ] | CLI-025 | READ-ONLY-SAFE | P2 | Show placeholders of the final size while loading for the first time, so the ... | - |
| [ ] | CLI-026 | READ-ONLY-SAFE | P1 | Empty is different from unknown. "No clients" may be shown only after a successful ... | T-153 |
| [ ] | CLI-030 | READ-ONLY-SAFE | P1 | Show the states of 04 with the content and order above. A read-only product ... | T-150 |
| [ ] | CLI-031 | READ-ONLY-SAFE | P1 | When the software's own server cannot be reached, say exactly that. Do not blame ... | T-150 |
| [ ] | CLI-032 | WRITE | P1 | Block "release for the phone app" while a change is running or waits for ... | T-226 |
| [ ] | CLI-033 | READ-ONLY-SAFE | P1 | The unlock dialog asks for the router password and for a confirmation that the ... | T-219 |
| [ ] | CLI-034 | READ-ONLY-SAFE | P1 | The host-key dialog shows the pinned and the seen fingerprint and asks for a ... | T-219 |
| [ ] | CLI-040 | READ-ONLY-SAFE | P2 | Overview: total rates, mesh map, connection state, online clients (5 on a small screen, ... | - |
| [ ] | CLI-041 | READ-ONLY-SAFE | P1 | Client list: search over name, IPv4, IPv6 in any valid spelling, MAC, unit and ... | T-207 |
| [ ] | CLI-042 | READ-ONLY-SAFE | P2 | MAC addresses are partly hidden until the user reveals them. | - |
| [ ] | CLI-043 | READ-ONLY-SAFE | P2 | Mark the device that shows the screen, if known. | - |
| [ ] | CLI-044 | READ-ONLY-SAFE | P2 | Client details open beside the list on a large screen and over it on ... | - |
| [ ] | CLI-045 | READ-ONLY-SAFE | P2 | Show the connection diagnosis only for online wireless clients. | - |
| [ ] | CLI-046 | READ-ONLY-SAFE | P3 | The last network diagnosis stays available with its time when the user returns to ... | - |
| [ ] | CLI-047 | READ-ONLY-SAFE | P2 | If a manual test is refused because it ran too recently, show the seconds ... | - |
| [ ] | CLI-048 | READ-ONLY-SAFE | P2 | A setting that is shown but cannot be changed here says so and names ... | - |
| [ ] | CLI-050 | WRITE | P1 | Never show a new value before a read from the router confirmed it. There ... | T-157 |
| [ ] | CLI-051 | WRITE | P1 | If changes of an area are switched off, disable its controls and put a ... | T-221 |
| [ ] | CLI-052 | WRITE | P1 | A refresh MUST NOT overwrite fields the user has edited but not saved. | T-156 |
| [ ] | CLI-053 | WRITE | P2 | Leaving a form of internet settings with unsaved edits asks first, also when the ... | - |
| [ ] | CLI-054 | WRITE | P2 | Show invalid input as one message about the first wrong field, and move focus ... | - |
| [ ] | CLI-055 | WRITE | P1 | Destructive actions come last, look different, and ask for confirmation. | T-235 |
| [ ] | CLI-056 | WRITE | P1 | A typed confirmation must match exactly, including case. It is cleared each time the ... | T-221 |
| [ ] | CLI-057 | WRITE | P2 | After any job ends, refetch all router data on screen. After a session action, ... | - |
| [ ] | CLI-060 | WRITE | P1 | Show one notice per change and update it in place. It cannot be closed ... | T-226 |
| [ ] | CLI-061 | WRITE | P1 | While a change waits for a decision, show the time left, the result of ... | T-226 |
| [ ] | CLI-062 | WRITE | P1 | When a change was undone, say who or what caused it: the user, the ... | T-225 |
| [ ] | CLI-063 | WRITE | P2 | Work that covers several clients shows one combined notice: progress, current client, estimated time, ... | - |
| [ ] | CLI-064 | WRITE | P1 | An undo that would switch IPv6 back on asks for a typed word, because ... | T-225 |
| [ ] | CLI-070 | WRITE | P2 | Let the user pick a known client, which fills in its address, or type ... | - |
| [ ] | CLI-071 | WRITE | P2 | Selecting several clients at once is limited to 10. | - |
| [ ] | CLI-080 | READ-ONLY-SAFE | P1 | Everything works with a keyboard and has a visible focus and a name for ... | T-155 |
| [ ] | CLI-081 | READ-ONLY-SAFE | P2 | When a panel or dialog closes, focus returns to the element that opened it, ... | T-155 |
| [ ] | CLI-082 | READ-ONLY-SAFE | P2 | Freshness and progress changes are announced politely. Danger notices are announced at once. | - |
| [ ] | CLI-083 | READ-ONLY-SAFE | P2 | Never use colour as the only signal for a state. | - |
| [ ] | CLI-084 | READ-ONLY-SAFE | P3 | Entrance animations run once and respect the system's reduced-motion setting. | - |
| [ ] | CLI-090 | READ-ONLY-SAFE | P2 | If the product has its own login, an expired login leads to the sign-in ... | - |
| [ ] | CLI-100 | READ-ONLY-SAFE | P2 | Targets of the source, measured with cached data: first screen within 1.5 s, change ... | - |

## 14. Simulated router and acceptance tests

File: [14-test-and-simulator.md](14-test-and-simulator.md)

| Done | Number | Tag | Priority | Begins with | Tests |
|---|---|---|---|---|---|
| [ ] | SIM-001 | READ-ONLY-SAFE | P1 | The simulator MUST speak the real protocol on real sockets: discovery over UDP, SSH ... | - |
| [ ] | SIM-002 | READ-ONLY-SAFE | P1 | It MUST listen on loopback only, on free ports chosen at start, with host ... | - |
| [ ] | SIM-003 | READ-ONLY-SAFE | P1 | No automatic test may contact a real router. Tests against a real unit are ... | - |
| [ ] | SIM-004 | READ-ONLY-SAFE | P2 | Its data MUST be synthetic: invented names, locally administered MAC addresses, documentation address ranges. | - |
| [ ] | SIM-005 | READ-ONLY-SAFE | P2 | The same simulator SHOULD serve as the demonstration mode for users, clearly marked as ... | - |
| [ ] | SIM-006 | READ-ONLY-SAFE | P1 | A passing simulator test proves that the client follows this specification. It does not ... | - |
| [ ] | SIM-010 | READ-ONLY-SAFE | P1 | Discovery: check the request's checksum and answer with the same serial, a correct checksum ... | - |
| [ ] | SIM-011 | READ-ONLY-SAFE | P1 | SSH: accept one user name, which is derived from the configured e-mail as in ... | - |
| [ ] | SIM-012 | READ-ONLY-SAFE | P1 | Channel: allow a forward to `127.0.0.1:20002` only. | - |
| [ ] | SIM-013 | READ-ONLY-SAFE | P1 | Exchange: hand out a new token per link, check it on every request, answer ... | - |
| [ ] | SIM-014 | READ-ONLY-SAFE | P1 | Reads: one synthetic reply for each read in 05 that the product uses. | - |
| [ ] | SIM-015 | WRITE | P1 | Writes: apply each write to the matching read, so that a read-back shows the ... | - |
| [ ] | SIM-016 | READ-ONLY-SAFE | P2 | Counters: logins, open links, requests by opcode with time, and writes received. Give tests ... | - |
| [ ] | SIM-017 | WRITE | P2 | After a change of the router's own address, answer only at the new address. | - |
| [ ] | SIM-018 | READ-ONLY-SAFE | P2 | Let tests control time. Waiting rules of minutes and days MUST be testable in ... | - |
| [ ] | SIM-020 | READ-ONLY-SAFE | P1 | Support each row that is relevant to the product. Each can be switched on ... | - |
| [ ] | SIM-030 | READ-ONLY-SAFE | P2 | Run 24 virtual hours with several viewers and a seeded random mix of the ... | - |
| [ ] | SIM-031 | WRITE | P2 | With writes: no body is sent twice, and every lost answer ends in a ... | - |
| [ ] | SIM-040 | READ-ONLY-SAFE | P2 | Test by a search of your own source that only one place opens sockets ... | - |
| [ ] | SIM-041 | READ-ONLY-SAFE | P1 | For a read-only product, add a test that the set of opcodes it can ... | - |
| [ ] | SIM-050 | READ-ONLY-SAFE | P1 | Proceed in this order, each step started by a person: discovery only; port check; ... | - |
| [ ] | SIM-051 | READ-ONLY-SAFE | P2 | Save replies only after removing secrets, replacing MAC addresses, names and public addresses. Then ... | - |
