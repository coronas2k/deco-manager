# 02. Discovery and SSH transport

This file covers everything that happens before the first application byte: finding the router over UDP, deciding whether SSH is possible, building the SSH username, opening the SSH connection and opening the forwarded channel. The bytes inside the channel are in [03](03-framing-and-exchange.md). When to connect, and when to stay away, is in [04](04-session-lifecycle.md).

Evidence codes (DEV, UP, INF, AUT, SW) are defined in the [README](README.md#evidence-levels).

## 1. Discovery datagram

The router listens on UDP port 20002. One request datagram gets one JSON reply. All integers are big-endian.

**Header, 16 bytes, used in both directions**

| Offset | Size | Field | Request value | Reply value |
|---:|---:|---|---|---|
| 0 | 1 | Protocol version | `02` | `02` |
| 1 | 1 | Reserved | `00` | not checked |
| 2 | 2 | Operation | `0001` (discover) | not checked |
| 4 | 2 | Body length in bytes | `0000` | length of the JSON body |
| 6 | 1 | Flags | `21` (unicast query) | not checked |
| 7 | 1 | Reserved | `00` | not checked |
| 8 | 4 | Serial | random, see DSC-003 | same serial |
| 12 | 4 | Checksum | see DSC-004 | see DSC-004 |

Requirements:

- **DSC-001** [READ-ONLY-SAFE · P1] Before every new SSH connection the client MUST send the discovery request to the router's address on UDP port 20002, and MUST NOT open an SSH connection for login when no valid reply arrives. Reason: the reply carries the SSH port and the username rule, and some units appear to keep the SSH port shut until a discovery datagram has been seen. (Reply on 20002: DEV. "Port shut until probed": UP, not reproduced on the project's own device.)
- **DSC-002** [READ-ONLY-SAFE · P1] The request MUST be exactly 16 bytes, laid out as above, with no body.
- **DSC-003** [READ-ONLY-SAFE · P1] The serial MUST be chosen at random per discovery and MUST be below 2^28. It is the only thing that ties a reply to its request.
- **DSC-004** [READ-ONLY-SAFE · P1] The checksum is the ordinary CRC-32 (reflected polynomial `EDB88320`, initial and final XOR `FFFFFFFF`, as in zlib and Ethernet) computed over the whole datagram, header and body, while the four checksum bytes temporarily hold `5A6B7C8D`. The result is then stored in those four bytes. The same rule applies to replies and to data frames in [03](03-framing-and-exchange.md). (DEV, UP)
- **DSC-005** [READ-ONLY-SAFE · P1] A reply MUST be ignored, without ending the wait, when any of these is true: shorter than 16 bytes; first byte is not 2; serial differs; checksum differs; declared body length runs past the datagram; body is not JSON; the envelope's `error_code` is present and non-zero; a known result field has the wrong JSON type. Bytes after the declared body length are outside the JSON but inside the checksum.
- **DSC-006** [READ-ONLY-SAFE · P1] When the target is a literal unicast IP address, a datagram from any other source address MUST be ignored even if it is otherwise valid. When the target is a host name or the limited broadcast address, any source is accepted.
- **DSC-007** [READ-ONLY-SAFE · P1] Timing: total wait 6 s; exactly one retransmission, 3 s after the first send, of the identical datagram with the identical serial. The first valid reply wins. A socket error, or an error on the first send, ends the discovery at once with "no answer"; an error on the retransmission is ignored.
- **DSC-008** [READ-ONLY-SAFE · P2] Discovery is a query to one configured address. The original does not search the network for routers. Broadcast discovery is known from upstream projects (UP) and is optional.

**Reply body.** A JSON object `{"error_code": 0, "result": {…}}`. The fields that matter:

| Field in `result` | Type | Optional | Meaning |
|---|---|---|---|
| `device_model` | string | yes | Model label, for display |
| `role` | string | yes | `master` for the main unit |
| `tmp_port` | array of numbers | yes | Ports that speak the control protocol; the first is used |
| `need_account_digest` | boolean | yes | Username must be hashed (section 2) |
| `banner_type`, `ssh_banner_type` | number | yes | Value 1 in either means the unit expects a different SSH version line |
| `tpap` | object or null | yes | Describes the newer TLS-based access method |
| `tpap.port` | number | yes | Port for that access method |
| `tpap.pake`, `tpap.noc` | anything | yes | Presence of a non-null value means SSH is not offered |

Unknown fields MUST be tolerated. Observed on the project's M4R v2: role `master`, control port list `[20001]`, digest required, no banner request, no `tpap` block (DEV). A recorded M5 reply from an upstream project shows the same decisions (UP).

- **DSC-009** [READ-ONLY-SAFE · P1] Derive four decisions from the reply:

| Decision | Rule |
|---|---|
| SSH allowed | No, when `tpap` is an object and `pake` or `noc` in it is neither missing nor null. Otherwise yes. A `tpap` object with neither still allows SSH. |
| SSH port | First usable of `tpap.port`, `tmp_port[0]`, 22. Zero counts as not usable. |
| Hash the username | Only when `need_account_digest` is exactly `true`. |
| Alternative version line needed | When `banner_type` or `ssh_banner_type` equals 1. |

- **DSC-010** [READ-ONLY-SAFE · P1] When SSH is not allowed the client MUST NOT connect. It reports the "TLS only" state ([04](04-session-lifecycle.md)). No TLS login is implemented; upstream work describes a password-authenticated key exchange for it (UP).
- **DSC-011** [READ-ONLY-SAFE · P1] When the alternative version line is needed the client MUST either send `TPS-2.0-…` in place of `SSH-2.0-…` or refuse before opening a socket. The original refuses, because its SSH library cannot change that prefix. Its stand-alone probe can send it. (UP; never seen on the project's device)

## 2. SSH username and password

- **DSC-012** [READ-ONLY-SAFE · P1] Build the username from the vendor account's e-mail address:
  1. Remove leading and trailing white space.
  2. Convert to lower case.
  3. If hashing is required, replace it by the SHA-1 digest of its UTF-8 bytes, written as 40 lower-case hexadecimal digits. Otherwise use the text itself.
- **DSC-013** [READ-ONLY-SAFE · P1] The password is the vendor account's password, sent byte for byte as the user typed it. It MUST NOT be trimmed or normalised. (DEV)

## 3. SSH connection

- **TRN-001** [READ-ONLY-SAFE · P1] Connect by TCP to the address that answered discovery, on the derived port (20001 on the known devices; DEV, UP).
- **TRN-002** [READ-ONLY-SAFE · P1] Send the client software name `JSCH-0.1.54`, so that the full line is `SSH-2.0-JSCH-0.1.54`. Reason: the vendor app uses that library version and some firmware is said to check it (UP). Whether the M4 checks it is not known.
- **TRN-003** [READ-ONLY-SAFE · P1] Use password authentication only: no keyboard-interactive, no public key, no agent. Exactly one attempt per connection. See [SES-030](04-session-lifecycle.md) for what a failure does.
- **TRN-004** [READ-ONLY-SAFE · P1] Offer these algorithms, in this order of preference. The order of the host key list MUST stay fixed across releases: units hold more than one host key, and a different order would select another key and look like a changed identity.

| Purpose | Offered, most preferred first |
|---|---|
| Host key | `ssh-ed25519`, `ecdsa-sha2-nistp521`, `ecdsa-sha2-nistp384`, `ecdsa-sha2-nistp256`, `rsa-sha2-512`, `rsa-sha2-256`, `ssh-rsa` |
| Key exchange | `curve25519-sha256`, `ecdh-sha2-nistp256`, `ecdh-sha2-nistp384`, `ecdh-sha2-nistp521`, `diffie-hellman-group14-sha256`, `diffie-hellman-group14-sha1`, `diffie-hellman-group1-sha1` |
| Cipher | `aes128-ctr`, `aes192-ctr`, `aes256-ctr`, `aes128-gcm@openssh.com`, `aes256-gcm@openssh.com`, `aes128-cbc`, `aes192-cbc`, `aes256-cbc`, `3des-cbc` |
| Integrity | `hmac-sha2-256`, `hmac-sha2-512`, `hmac-sha1` |

What the project's device offers (DEV): key exchange ECDH P-521, P-384, P-256 and group 14 with SHA-256; host keys ECDSA P-521 and `ssh-rsa`; ciphers AES-128 and AES-256 in counter mode; integrity SHA-256 and SHA-512. So the older entries are not needed on that firmware. They exist for older units: published research reports RSA host keys of only 512 bits on some mesh units (UP). An SSH library that has dropped `ssh-rsa` or refuses short RSA keys cannot talk to such units.

- **TRN-005** [READ-ONLY-SAFE · P1] Take the host key fingerprint as `SHA256:` followed by the unpadded Base64 of the SHA-256 digest of the raw public key blob from the key exchange. This equals what common SSH tools print. Compare it with the pinned value during key exchange, before authentication starts. On a difference abort, so that the username and password are never sent. Pinning rules are in [04](04-session-lifecycle.md#5-host-key-pinning).
- **TRN-006** [READ-ONLY-SAFE · P1] The connection MUST reach the authenticated state within 15 s.
- **TRN-007** [READ-ONLY-SAFE · P2] Disable Nagle's algorithm on the TCP socket once authenticated. With it on, small frames plus delayed acknowledgements add roughly 40 ms to each hop (measured by the project; SW).
- **TRN-008** [READ-ONLY-SAFE · P1] Open one SSH channel of type `direct-tcpip` to `127.0.0.1` port `20002` as seen from the router, giving `127.0.0.1` port `54321` as the originator. That channel is the control byte stream. No shell, command or subsystem is requested. It MUST open within 15 s, otherwise destroy the connection. (DEV, UP)
- **TRN-009** [READ-ONLY-SAFE · P1] The client MUST be able to say, for every failed connection, whether the credentials may already have reached the router:

| Moment of failure | Reported as | Credentials considered sent |
|---|---|---|
| TCP refused, reset or timed out; key exchange fails | connection failed | no |
| Pinned host key differs | host key mismatch, with both fingerprints | no |
| The server rejects the password | login rejected | yes |
| Error, close or timeout after key exchange finished and before authentication was confirmed | connection failed | yes |
| Authenticated, but the channel cannot be opened | connection failed | no: the login itself was accepted |

- **TRN-010** [READ-ONLY-SAFE · P1] Any error or closure of the SSH connection or of the channel after that point marks the whole link unusable. The first cause is the one reported to every later request.
- **TRN-011** [READ-ONLY-SAFE · P2] Secrets handling: the password, the e-mail address, the derived username and the session token MUST NOT appear in logs, errors or status output.

### 3.1 Notes for an in-process SSH library

The source uses an SSH library inside its own process, not the operating system's `ssh` program. An implementer who does the same needs the following facts. They are platform-neutral: nothing here depends on the operating system.

**Reasons for each choice**

| Choice | Reason given by the source |
|---|---|
| Fixed host key order | The unit has two host keys. If the library's default order decided, a library update could pick the other key, and the pin would report a change that did not happen. |
| ECDSA P-521 before RSA | Newer algorithms are preferred. On the project's device this selects the P-521 key, which is the one it pins. |
| `ssh-rsa` last | Kept for older units that have nothing else. |
| Group 14 and group 1 with SHA-1, CBC ciphers, 3DES, HMAC-SHA-1 | The vendor app's SSH library (JSch 0.1.54) negotiates these, so older units may offer nothing newer (UP). |
| Software name `JSCH-0.1.54` | Look like the vendor app (UP). |
| No keyboard-interactive | One password attempt must mean one attempt on the router's failure counter. |
| Fail before authentication on a changed key | The password must not reach an unknown server. |

**What was seen on real units**

| Fact | Project's M4R v2, firmware 1.8.2 (DEV) | Other units (UP) |
|---|---|---|
| Server version line | `SSH-2.0-dropbear`, without a version number | Dropbear is also reported in published research |
| Host key types | `ecdsa-sha2-nistp521`, `ssh-rsa` | RSA keys of only 512 bits on some units |
| Host key sizes | P-521 follows from the name. The RSA size was not recorded. | 512 bits |
| Key exchange list, in the server's order | `ecdh-sha2-nistp521`, `ecdh-sha2-nistp384`, `ecdh-sha2-nistp256`, `diffie-hellman-group14-sha256`, `kexguess2@matt.ucc.asn.au` | not recorded |
| Ciphers | `aes128-ctr`, `aes256-ctr` | not recorded |
| Integrity | `hmac-sha2-256`, `hmac-sha2-512` | not recorded |
| `rsa-sha2-256` and `rsa-sha2-512` | not offered, only `ssh-rsa` | not recorded |

`kexguess2@matt.ucc.asn.au` is a marker of the Dropbear server, not a usable method. A library MUST ignore it.

With the client lists of TRN-004, the first common entries on that device are `ecdh-sha2-nistp256`, `ecdsa-sha2-nistp521`, `aes128-ctr` and `hmac-sha2-256` (AUT, from the SSH rule that the client's order wins; the source confirms only the host key).

- **TRN-014** [READ-ONLY-SAFE · P1] Before adopting an SSH library, check that it supports all of these: P-521 host key verification; ECDH on the three NIST curves; AES in counter mode with separate integrity; a freely chosen software name; a fixed preference order; access to the raw host key blob in time to refuse it before authentication; and `direct-tcpip` channels. Without P-521 host keys the only other key on the project's device is `ssh-rsa`, whose signature uses SHA-1.
- **TRN-015** [READ-ONLY-SAFE · P2] Support for older units needs `ssh-rsa` signatures with SHA-1 and acceptance of 512-bit RSA keys. If the library refuses either, state that such units are not supported and report a clear "no common algorithm" or "key too short" error. Never fall back to skipping host key verification.
- **TRN-016** [READ-ONLY-SAFE · P2] Which algorithms were negotiated and whether legacy entries were needed SHOULD be available in debug output. Do not include secrets.

The project tested two libraries against its own simulated router and found that both could negotiate `ssh-rsa` with SHA-1 key exchange, verify a 512-bit RSA key and send the chosen software name. A newer major version of one of them had removed `ssh-rsa` (DEV, simulator only).

The source is silent on: compression (it sets none and leaves the library default), rekeying, SSH-level keep-alive messages (it sets none; liveness comes from the frames in [03](03-framing-and-exchange.md)), and the "strict key exchange" extension.

## 4. Checking that the port is open without logging in

After some changes the router shuts its control port for a while ([04](04-session-lifecycle.md), [08](08-write-safety.md)). A plain check is needed that does not count as a login.

- **TRN-012** [READ-ONLY-SAFE · P2] The check MUST run a discovery first, stop with "not reachable" when there is no answer or SSH is not allowed, then open a TCP connection to the SSH port and wait for the first bytes from the server (its version line). Success is "bytes arrived"; an accepted connection without any bytes is not success. The client sends nothing and closes. Limit 3 s.
- **TRN-013** [READ-ONLY-SAFE · P1] Checks and connection attempts to the control port MUST be at least 5 s apart. The spacing comes from an upstream project (UP); the original counts frequent knocking on a closed port among the ways to wedge it (INF).

## 5. Ports seen on the project's device

DEV, M4R v2: TCP 80, 443 and 20001 open; TCP 22, 20002 and 30001 closed; UDP 20002 answers discovery. The web interface on 80 and 443 uses another login and protocol; the panel does not use it.

## 6. What is not known

See [15](15-quirks-and-open-questions.md): whether the software name line is checked, whether discovery really opens the port, and how a unit behaves that asks for the alternative version line.
