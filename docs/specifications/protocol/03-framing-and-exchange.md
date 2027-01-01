# 03. Framing and request exchange

This file defines the bytes inside the SSH channel from [02](02-discovery-and-ssh.md): the outer frame, the inner request packet, how a request is acknowledged and its reply collected, keep-alives and refusals. It ends with worked test vectors.

All integers are big-endian. "Router" is the main unit; "client" is the panel.

## 1. Two layers

```mermaid
flowchart TB
  A[SSH channel byte stream] --> B[Outer frame: 4-byte control frame or 16-byte data header + payload]
  B --> C[Inner packet: 20-byte header + JSON slice]
  C --> D[JSON document, possibly spread over several inner packets]
```

- **FRM-001** [READ-ONLY-SAFE · P1] There is no handshake at the start of the stream. The client's first bytes are the token request (FRM-020). The association control codes below are never sent by the client. (DEV)

## 2. Outer frames

Every outer frame starts with four bytes: version `01 01`, a kind byte, and a reason byte.

| Kind | Meaning | Length on the wire | Client's reaction |
|---:|---|---|---|
| 1 | Association request | 4 bytes | ignore |
| 2 | Association accepted | 4 bytes | ignore |
| 3 | Association refused | 4 bytes | link fails: "another admin session is active" (FRM-032) |
| 4 | Heartbeat | 4 bytes | answer at once (FRM-030) |
| 5 | Data | 16-byte header + payload | see below |
| 6 | Goodbye, reason in byte 3 | 4 bytes | link fails with that reason (FRM-031) |

**Data frame header**

| Offset | Size | Field | Notes |
|---:|---:|---|---|
| 0 | 2 | Version | `01 01` |
| 2 | 1 | Kind | `05` |
| 3 | 1 | Reason | `00` |
| 4 | 2 | Payload length | bytes after the 16-byte header, as transmitted |
| 6 | 1 | Flags | bit 0: payload is zlib-compressed |
| 7 | 1 | Error byte | read but not used by the panel |
| 8 | 4 | Frame sequence number | see FRM-004 |
| 12 | 4 | Checksum | rule DSC-004 over header and payload as transmitted |

- **FRM-002** [READ-ONLY-SAFE · P1] The reader MUST work on an arbitrary chunking of the stream: several frames in one chunk, one frame over many chunks, control frames between data frames.
- **FRM-003** [READ-ONLY-SAFE · P1] A wrong version, a kind outside 1 to 6, a wrong checksum, or a payload that fails to decompress means the stream is out of step. The client MUST drop the link and MUST NOT try to resynchronise.
- **FRM-004** [READ-ONLY-SAFE · P1] The client numbers its own data frames from 1, increasing by 1 for every data frame it sends, pulls included. The panel does not check the router's sequence numbers. (UP for the numbering)
- **FRM-005** [READ-ONLY-SAFE · P1] When flag bit 0 is set in a received frame: verify the checksum over the compressed bytes first, then inflate (zlib format, with its two-byte header). The inflated size MUST be capped; the original's cap is 8 MiB. The client itself never compresses. Whether real units send compressed frames is not recorded. (UP)
- **FRM-006** [READ-ONLY-SAFE · P1] A data frame with an empty payload is a refusal of the current request (the packet layer has no name or number for it). It fails that request only.
- **FRM-007** [READ-ONLY-SAFE · P2] A payload can be at most 65535 bytes because of the length field.

## 3. Inner packet

| Offset | Size | Field | Notes |
|---:|---:|---|---|
| 0 | 2 | Version | `01 02` |
| 2 | 2 | Opcode | see [05](05-read-catalogue.md) and [09](09-write-catalogue.md) |
| 4 | 1 | Packet type | table below |
| 5 | 1 | Status | 0 in requests; table in section 6 |
| 6 | 2 | Transaction number | same in all packets of one exchange |
| 8 | 4 | Body checksum | plain CRC-32 of the body, no placeholder; 0 when there is no body |
| 12 | 4 | Total body length | of the whole document, not of this slice |
| 16 | 4 | Offset | position of this slice; in a pull, the position wanted |
| 20 | n | Body slice | |

| Type | Sent by | Meaning |
|---:|---|---|
| 2 | client | Request, carries the complete body |
| 3 | router | Request received, answer must be pulled |
| 4 | client | Pull: send the reply from this offset |
| 5 | router | Reply data |

- **FRM-010** [READ-ONLY-SAFE · P1] A pull has no body, body checksum 0 and total length 0. Only its offset changes.
- **FRM-011** [READ-ONLY-SAFE · P1] A request body MUST fit in one packet. The limit is 8156 bytes, the slice size known from the vendor app (UP). Larger bodies MUST be refused locally; request fragmentation is not implemented.
- **FRM-012** [READ-ONLY-SAFE · P1] A reply packet shorter than 20 bytes, or with another version, fails the request as a protocol error. The link stays usable.
- **FRM-013** [READ-ONLY-SAFE · P2] The original reads the offset and body checksum of reply packets but verifies neither, and it concatenates slices in arrival order. A new implementation SHOULD verify that the offset equals the number of bytes already held. It MAY verify the body checksum, but the original's authors never established whether it covers the slice or the whole document, so a mismatch SHOULD only be logged until that is known. (SW, AUT; [open question](15-quirks-and-open-questions.md))

## 4. Exchange of one request

- **FRM-020** [READ-ONLY-SAFE · P1] The first exchange on a link requests a session token: opcode `0001`, type 2, empty body, transaction 0, frame sequence 1. The router answers with a short text token (32 characters on the project's device, DEV). The token MUST be non-empty, otherwise the link is unusable. It MUST NOT be stored, logged or sent back: no later request needs it. If this exchange fails for any reason, close the connection.
- **FRM-021** [READ-ONLY-SAFE · P1] Only one exchange may be in progress on a link. Others wait.
- **FRM-022** [READ-ONLY-SAFE · P1] Leave at least 400 ms between the end of one exchange (success or failure) and the start of the next. The token request counts. Reason: the firmware is reported to refuse bursts (UP). 400 ms is the spacing upstream clients use (UP), and 60 different reads in a row at that spacing all succeeded on the project's device (DEV).
- **FRM-023** [READ-ONLY-SAFE · P1] Give every exchange the next transaction number, 16 bits, starting at 0 and wrapping from 65535 to 0.
- **FRM-024** [READ-ONLY-SAFE · P1] One deadline covers the whole exchange, all pulls included, counted from after the 400 ms gap. Default 15 s; 45 s for the channel-scan read and the optimise write.

Steps:

1. Refuse the opcode locally if the deny rules say so ([08](08-write-safety.md#2-opcode-tiers)).
2. Wait for the gap, start the deadline, take a transaction number.
3. Send a type 2 packet with the body.
4. Take the next data frame. If its payload is empty, fail: refused.
5. If opcode or transaction number differs from the request, drop the packet, remember the opcode for diagnostics, and go to step 4.
6. If the status byte is not 0, fail with that status (section 6). This check comes before the type is looked at.
7. If the type is 3, send a pull for offset 0 and go to step 4.
8. If the type is not 5, fail: protocol error.
9. If the declared total exceeds 8 MiB, fail: protocol error.
10. Append the slice. If the total is 0, or at least the total number of bytes is held, the reply is complete.
11. Otherwise send a pull whose offset is the number of bytes held, and go to step 4.

```mermaid
sequenceDiagram
  participant C as Client
  participant R as Router
  C->>R: type 2, request body
  alt acknowledged first
    R-->>C: type 3
    C->>R: type 4, offset 0
  end
  R-->>C: type 5, total N, first slice
  loop until N bytes are held
    C->>R: type 4, offset = bytes held
    R-->>C: type 5, next slice
  end
```

- **FRM-025** [READ-ONLY-SAFE · P1] Both variants MUST work: an acknowledgement followed by a pull, and an immediate reply. Upstream projects disagree on which one firmware uses (UP).
- **FRM-026** [READ-ONLY-SAFE · P1] Unrequested packets are normal. The router can push opcode `4015` (client events) at any time (UP, DEV). They are dropped by step 5. The panel does not use their content.
- **FRM-027** [READ-ONLY-SAFE · P1] A timeout fails the request but keeps the link. A late reply is then dropped by step 5, because its transaction number no longer matches.
- **FRM-028** [READ-ONLY-SAFE · P2] Frames that arrived before the link failed are still delivered: a request whose complete answer is already buffered succeeds even if a goodbye followed it.

## 5. JSON bodies

- **FRM-040** [READ-ONLY-SAFE · P1] A read without parameters sends `{"config_version": T}` where T is the client's clock in milliseconds since 1970. A read with parameters adds `"params": {…}`. (UP, DEV)
- **FRM-041** [WRITE · P1] A write sends `{"operation": "<verb>", "params": …}` with or without `config_version` as listed per opcode in [09](09-write-catalogue.md). The router answers `error_code` 1 when the envelope is missing. (UP, DEV)
- **FRM-042** [READ-ONLY-SAFE · P1] A complete reply MUST parse as a JSON object. A reply that is not JSON, or is an array, string, number or null, is a protocol error for that request.
- **FRM-043** [READ-ONLY-SAFE · P1] The reply object has `error_code` and usually `result`. A non-zero `error_code` means the router understood and refused; keep the number and the optional `msg`. A missing `error_code` counts as success.

## 6. Status byte in reply packets

| Value | Meaning | Source |
|---:|---|---|
| 0 | OK | DEV |
| 2 | Business type error | UP |
| 3 | Version error | UP |
| 4 | Operation error | UP |
| 5 | Flag error | UP |
| 6 | Transaction number error | UP |
| 7 | Checksum error | UP |
| 8 | Total length error | UP |
| 9 | Start position error | UP |
| 10 | Token expired | UP |
| 11 | Token allocation failed | UP |
| 12 | Handler failed or does not exist | DEV: every opcode the firmware lacks answers this |

- **FRM-044** [READ-ONLY-SAFE · P1] Status 12 MUST be reported separately as "this firmware does not have this function", so that the feature can be hidden instead of retried. All other non-zero values are generic failures carrying the number.

## 7. Heartbeat, goodbye, refusal

- **FRM-030** [READ-ONLY-SAFE · P1] Answer each heartbeat immediately with the four bytes `01 01 04 00`, also while a request is waiting. The client never starts a heartbeat of its own. It does not detect a silent peer except through request deadlines.
- **FRM-031** [READ-ONLY-SAFE · P1] A goodbye ends the link. Its reason decides what happens next:

| Reason | Meaning (UP) | Treated as "the phone app has the session" |
|---:|---|---|
| 0 | none given | no |
| 2 | heartbeat timeout | no |
| 3 | client limit reached | **yes** |
| 4 | unit is rebooting | no |
| 5 | wireless going down | no |
| 6 | firmware upgrade | no |
| 7 | too many users | **yes** |
| 8 | account or password changed | no |
| 16 | this client was removed by another login | **yes** |
| 17 | component set changed | no |

- **FRM-032** [READ-ONLY-SAFE · P1] An association refusal (kind 3) is treated like reasons 3, 7 and 16.

What "yes" leads to is in [04](04-session-lifecycle.md#6-the-single-admin-session).

## 8. Failure classes a caller must be able to tell apart

| Class | Link afterwards |
|---|---|
| Refused by local deny rules; nothing sent | usable |
| Refused by an empty frame | usable |
| Function not present (status 12) | usable |
| Other non-zero status | usable |
| `error_code` not 0 | usable |
| Malformed reply packet or JSON | usable |
| Deadline passed | usable |
| Bad outer frame, wrong checksum | dead |
| Goodbye or association refusal | dead |
| Channel or connection closed | dead |

- **FRM-045** [READ-ONLY-SAFE · P1] The client MUST expose these classes distinctly and MUST NOT retry a failed request by itself at this layer.

## 9. Test vectors

All vectors are synthetic. They were computed for this specification with an independent script and checked again from the text of this file.

**V1. Discovery request**, serial `0A1B2C3D`, 16 bytes, checksum `3B65B0BB`:

```hex v1
02000001000021000a1b2c3d3b65b0bb
```

**V1b. Discovery reply** to V1, 126 bytes, body length `006E` (110), checksum `FE4DB496`. The body is
`{"error_code":0,"result":{"device_model":"X00","role":"master","tmp_port":[20001],"need_account_digest":true}}`:

```hex v1b
02000001006e00000a1b2c3dfe4db496
7b226572726f725f636f6465223a302c22726573756c74223a7b22646576696365
5f6d6f64656c223a22583030222c22726f6c65223a226d6173746572222c22746d
705f706f7274223a5b32303030315d2c226e6565645f6163636f756e745f646967
657374223a747275657d7d
```

Expected decisions: SSH allowed, port 20001, hash the username, normal version line.

**V2. Token request**, frame sequence 1, transaction 0, 36 bytes, checksum `50384E94`:

```hex v2
010105000014000000000001 50384e94
0102000102000000000000000000000000000000
```

**V3. Small data frame**: read of opcode `400F`, frame sequence 2, transaction 1, body `{"config_version":1700000000000}` (32 bytes, body checksum `35A0220F`), 68 bytes, frame checksum `D0B5D7D6`:

```hex v3
010105000034000000000002 d0b5d7d6
0102400f0200000135a0220f0000002000000000
7b22636f6e6669675f76657273696f6e223a313730303030303030303030307d
```

**V4. Reply in two slices** for opcode `401A`, transaction 2. The document is `{"error_code":0,"result":{"enable":1}}`, 38 bytes. The router uses frame numbers 7 to 9, the client 4 and 5.

Router acknowledges:

```hex v4a
010105000014000000000007 ed81fbef
0102401a03000002000000000000000000000000
```

Client pulls from 0:

```hex v4b
010105000014000000000004 2595b5c9
0102401a04000002000000000000000000000000
```

Router sends 20 bytes, total `26` hex (38), offset 0:

```hex v4c
010105000028000000000008 cdba18ed
0102401a0500000211bcdb140000002600000000
7b226572726f725f636f6465223a302c22726573
```

Client pulls from 20 (`14` hex):

```hex v4d
010105000014000000000005 9ac4f1ba
0102401a04000002000000000000000000000014
```

Router sends the last 18 bytes, offset 20:

```hex v4e
010105000026000000000009 bc638571
0102401a05000002c1f9089f0000002600000014
756c74223a7b22656e61626c65223a317d7d
```

In these synthetic slices the body checksum covers the slice. FRM-013 says why this must not be taken as proof of router behaviour.

**V5. Compressed frame**: the same 38-byte document in one packet, zlib-compressed, frame sequence 10, flag bit 0 set, checksum `7849D625`. Compare after inflating; another compressor may give other bytes.

```hex v5
01010500003e01000000000a7849d625
78da63647290626560600adb3bbf898181410d8819aa95528b8af28be293f3535295ac0c74948a528b4b734a94ac8012798949394041c3da5a008aec0fe0
```

**V6. Refusal** (empty data frame), frame sequence 11, checksum `F8EA5C30`:

```hex v6
01010500000000000000000bf8ea5c30
```

**V7. Heartbeat answer**: `01 01 04 00`. **Goodbye, removed by another login**: `01 01 06 10`.

**V8. Username**: the address `"  User@Example.com "` with hashing gives `63a710569261a24b3766275b7000ce8d7b32e2f7`; without hashing it gives `user@example.com`.

**V9. Fingerprint** of an Ed25519 key blob whose 32 key bytes are `00` to `1F`: `SHA256:ZkAslGjFiUHdGf/WUL8rQvkib4PTvQatUV0OUQSncCA`.

- **FRM-050** [READ-ONLY-SAFE · P1] An implementation MUST reproduce V1 to V4 and V6 to V9 byte for byte, and MUST decode V5.

A handy cross-check for the checksum rule: it also equals the CRC-32 of the frame with a zeroed checksum field when the running CRC starts from the value `E63EB2DE` instead of 0 (UP; confirmed for V1 and V2).
