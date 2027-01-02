# Safe Writes Implementation Specification

This specification tells a clean-room implementer how to build every write operation enabled in Rule 1 of `CLAUDE.md`. Work solely from this file, `CLAUDE.md`, `docs/specifications/protocol/`, `docs/specifications/ui/`, and the existing codebase. Do not open any other Deco client or panel repository.

## 1. Non-negotiable invariants

Every new write MUST preserve all existing safety properties of the repository:

1. **Strict allowlist only (`crates/pydeco`).** Only the opcodes listed in `CLAUDE.md` Rule 1 may be constructed as a `Change`. There MUST NEVER be a generic `Change::raw(opcode, params)` constructor, HTTP route, or Tauri command.
2. **Never-send and guarded-refused lists remain enforced.** All opcodes in `09-write-catalogue.md` §6 (`WCT-160`, `WCT-161`, `WCT-162`) and §5 refused list (`WCT-150`) — plus internet-exposing writes (`0x40B1`–`0x40B3` port forwarding, `0x4231`–`0x4233` IPv6 firewall, `0x4362`–`0x4375` VPN, `0x4216` WPS) and the router's LuCI web interface — MUST remain unreachable and covered by refusal tests.
3. **One write gate (`crates/deco-session/src/session/changes.rs`).** Every write flows through the single session task:
   - Requires an open, live session (no automatic sign-in before a write).
   - Takes fresh router read(s) directly before building the body, never from cache.
   - Compares fresh read(s) against the value the UI displayed (`WCT-013`).
   - Validates exact reply schema and refuses unknown keys/types with `NoChange::UnknownForm` (`WSF-052`); refuses no-ops with `NoChange::Nothing` (`WCT-014`).
   - Writes a durable `ChangeNote` to disk before sending a single byte (`WSF-041`); if persistence fails, nothing is sent.
   - Sends the request **once** after at least 400 ms request spacing (`CLAUDE.md` Rule 3). Never retries writes automatically.
   - Verifies success strictly via fresh read-back, never from `error_code: 0` alone (`WSF-003`).
   - Blocks all further changes on an unclear outcome until the user explicitly invokes `clear_change` (`WSF-006`).
   - Never runs automatic repairs or automatic undos (`CLAUDE.md` Rule 1: "Nothing by itself"). Every undo is an explicit user action built from the snapshot.
4. **No leaked secrets (`CLAUDE.md` Rule 4, `WSF-042`).** Wi-Fi passwords, MLO passwords, ISP passwords, and router passwords MUST NEVER appear in `ChangeNote`, snapshots sent to `deco-core`/UI, error strings, `Debug` output, or call logs.
5. **Access-point mode gating.** When `is_access_point()` is true, refuse (in Rust) and hide (in UI) all router-only writes: address reservations (`0x40C1`–`0x40C3`), UPnP (`0x424B`), SIP helper (`0x421E`), client isolation switch (`0x4303`), per-client isolation (`0x4013`), client priority (`0x4013`), private static routes (`0x4299`/`0x4297`/`0x4296`), QoS total bandwidth (`0x421A`), and App / DPI QoS (`0x4379`).
6. **Same capabilities on desktop, mobile, and web.** Every write works identically via Tauri commands and `deco-server` endpoints, preserving `deco-server`'s `Host`/`Origin`/`Sec-Fetch-Site` gate (`crates/deco-server/src/gate.rs`).

---

## 2. Core transport & protocol foundations

### 2.1 Envelope operations (`crates/pydeco/src/change.rs`)

Currently `Change::body()` hardcodes `"operation": "set"`. Extend `Change` to store a closed enum matching `WCT-003`:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Set,     // "set"
    Add,     // "add"
    Edit,    // "edit"
    Remove,  // "remove"
    Block,   // "block"
    Unblock, // "unblock"
}
```

`Change::body()` serializes `{"operation": <word>, "params": <params>}`.

Mapping by opcode:
- `Set`: `0x401B`, `0x4209`, `0x421C`, `0x4303`, `0x424B`, `0x421E`, `0x4013`, `0x4003`, `0x4008`, `0x43B1`, `0x4379`, `0x4223`, `0x43C1`, `0x421A`
- `Add`: `0x40C1`, `0x4299`
- `Edit`: `0x40C2`, `0x4297`
- `Remove`: `0x40C3`, `0x4296`
- `Block`: `0x4017`
- `Unblock`: `0x4019`

### 2.2 Secret-preserving fresh read inside `crates/pydeco`

`crates/pydeco/src/exchange.rs` removes `"password"` and other secret fields before returning any `Value` from `Link::read` (`RD-007`). Two enabled writes (`0x43B1` MLO network and `0x4008` `guest.bandwidth_limit` on firmware that requires full guest echo) must echo the router's own `password` field verbatim.

Design requirement:
- Add an opaque, memory-only wrapper inside `crates/pydeco` (for example `pub struct RawReply` whose fields are private and whose `Debug` implementation prints a redaction placeholder — never the JSON).
- Expose a narrow method on `Link` (for example `read_for_change(read: Read) -> Result<(Value, RawReply), ReadError>`) allowed **only** for `Read::Mlo` and `Read::WifiBandsInfo`:
  - Returns the normal secret-stripped `Value` (used for comparing against `seen`, display, and disk `ChangeNote`) alongside the opaque `RawReply` (used solely by `Change::mlo(...)` and `Change::guest_bandwidth_limit(...)` inside `crates/pydeco`).
- `Change` MUST expose two views:
  - `pub(crate) fn body(&self) -> String` (the wire body, may contain the echoed password inside `pydeco` only; `Change`'s `Debug` impl MUST redact secret fields).
  - `pub fn redacted_wanted(&self) -> Value` (secret-stripped expected values for `ChangeNote` persistence and read-back comparison against stripped reads).
- Extend `crates/pydeco/src/tests/leaks.rs` to prove that neither `Debug` on `Change`/`RawReply`, nor `ChangeNote`, nor any error or log string can ever contain the simulated Wi-Fi or MLO password (plain or Base64).

### 2.3 Additional reads to register (`crates/pydeco/src/opcodes.rs`, `crates/deco-core/src/reads.rs`)

Add these four read opcodes in ascending numeric order to `pydeco::Read`:

| Variant | Opcode | Name | Polling tier in `deco-core/src/reads.rs` |
|---|---|---|---|
| `MonthlyReportSwitch` | `0x4222` | `"monthly_report_switch"` | slow (5 min) |
| `SystemRoutes` | `0x4298` | `"system_routes"` | snapshot-only (on demand before static route writes) |
| `EcoMode` | `0x43C0` | `"eco_mode"` | slow (5 min) |
| `WifiSchedule` | `0x43C2` | `"wifi_schedule"` | snapshot-only (read as snapshot before `0x43C1` ECO mode; NEVER written) |

Compatibility with `fixtures/`:
- `fixtures/replies.json` does not contain these four keys. Missing reads MUST leave their snapshot fields as `None` / `"Not reported"` so existing `fixtures/snapshot.json` tests continue to pass (or explicitly document any added optional fields in `snapshot.json` per `CLAUDE.md` "Before calling work done").
- Never add `0x4028` (messages), `0x424F` (radio scan), `0x4301` (firmware list), or any `WCT-162` opcode to `Read`.

---

## 3. Confirmation tiers & server-side verification

Define three confirmation levels enforced on the Rust side (`crates/deco-session`):

| Level | Meaning | Rust check |
|---|---|---|
| `OnePress` | Zero-disruption, cleanly reversible | No confirmation parameter needed |
| `Dialog` | Brief Wi-Fi drop, single-client disruption, or potential history loss | UI shows C-21 confirmation dialog before submitting |
| `Word(word)` | High-impact reversible change (`WSF-032`) | Command carries `confirm_word: String`; Rust rejects unless `confirm_word.trim().eq_ignore_ascii_case(expected)` |

Assign distinct, short confirmation words per change kind so muscle memory from one dialog never confirms another (`WSF-032`):
- Client `link_priority` strict pin (`0x4013`): `"PIN"`
- ECO mode (`0x43C1`): `"ECO"`
- QoS total bandwidth (`0x421A`): `"QOS"`

---

## 4. Device guards (`WCT-020` to `WCT-024`)

Required for:
- Client block (`0x4017`) — **block guard** (`WCT-022`)
- Per-client isolation (`0x4013`) — **block guard** (`WCT-022`)
- Address reservations (`0x40C1`, `0x40C2`, `0x40C3`) — **reservation guard** (`WCT-024`)

### 4.1 Identifying the requester and host (`WCT-020`, `WCT-021`)

Add a `Requester` context passed into the session write gate:
- **Desktop / mobile (Tauri):** `Requester::LocalHost`.
- **Web server (`crates/deco-server`):** `Requester::PeerIp(SocketAddr::ip())` extracted strictly from the TCP socket peer address — **NEVER** from `X-Forwarded-For`, `Forwarded`, or any HTTP header (`WCT-020`).
  - If `DECO_PROXY` is in use and the socket peer is a loopback/configured proxy without verified client identity, treat requester as unknown and refuse guarded device writes rather than trusting headers.
- Collect local host IPv4 addresses and MAC addresses using a clean cross-platform interface lookup (injected via a trait in tests so unit tests never inspect real network interfaces).
- Verify the host has at least one IPv4 address inside the router's LAN subnet (from fresh `0x4211` `lan_ip`); otherwise refuse (`WCT-021`).

### 4.2 Guard rules (checked on submission and again on fresh reads right before sending)

- **Protected set for Block Guard (`WCT-022`):** refuse if target MAC or IP matches any of:
  1. Unknown requester (could not resolve requester IP to loopback, local host, or a known online client in fresh `0x4012`).
  2. The requester's own device (IP or MAC).
  3. Any of the host machine's own IPv4 addresses or MAC addresses.
  4. Any mesh unit in fresh `0x400F` (`mac`, `ip`, `bssid_2g`, `bssid_5g`, `bssid_6g`, `bssid_sta_2g`, `bssid_sta_5g`, `bssid_sta_6g` when present).
  5. Unreadable gateway address (fresh `0x4211` / `0x4213` / `0x4004` missing router/gateway IP).
  6. The router's LAN address, DHCP gateway, or any WAN/upstream address from `0x4004` / `0x4211`.
- **Reservation Guard (`WCT-024`):**
  - Edits (`0x40C2`) and removals (`0x40C3`) are refused for the requester's device, the host machine, any mesh unit, and the router/gateway.
  - Adding (`0x40C1`) a reservation for the requester's device or the host machine is accepted **only** if the requested IP equals the IP that device currently holds in fresh `0x4012` / host interfaces.

MAC comparison everywhere MUST be case-insensitive and separator-insensitive (`AA-BB-CC-DD-EE-FF` == `aa:bb:cc:dd:ee:ff`), while outgoing wire MACs preserve the exact string returned by the router (or uppercase hyphenated if never listed, `WCT-018`).

---

## 5. Exhaustive per-change specifications

### 5.1 Already built (keep & extend where noted)

1. **Status light (`0x401B`, `Operation::Set`, read `0x401A`)**
   - *Built:* Night mode on/off while `enable == true` (proven on BE63 1.3.5 and X55Pro 1.7.5).
   - *Extension (planned):* Full LED on/off (`enable: bool`).
     - Schema: accept both the 4-key form (`enable`, `enable_night_mode`, `time_begin`, `time_end`) and the BE63 6-key form (`+ led_individual_control: false, schedule: []`). Accept `time_begin`/`time_end` as integer minutes `0..1440` or numeric strings (`RD-080`, `WCT-123`) and echo them in the exact JSON type received.
     - **BE85 quirk (`WCT-123`):** When setting `enable: false`, ALSO set `enable_night_mode: false` in the outgoing body so night mode does not remain stuck on.
     - Confirmation: `OnePress`. Patience: 15 s. Both router and AP mode.
2. **Fast roaming (`0x4209`, `Operation::Set`, read `0x4208`)** — Already built. `{enable}`. `Dialog`. Patience: 60 s. Both modes.
3. **Beamforming (`0x421C`, `Operation::Set`, read `0x421B`)** — Already built. `{enable}`. `Dialog`. Patience: 60 s. Both modes.
4. **Client isolation — network switch (`0x4303`, `Operation::Set`, reads `0x4302` + `0x4012`)** — Already built. `{enable}`. Router mode only. Turning on requires every client in fresh `0x4012` to report `enable_isolation == false` (`WCT-039`). `OnePress`. Patience: 15 s.
5. **UPnP (`0x424B`, `Operation::Set`, read `0x424A`)** — Already built. `{enable}`. Router mode only. `OnePress`. Patience: 180 s (`WCT-104`).
6. **SIP helper (`0x421E`, `Operation::Set`, read `0x421D`)** — Already built. `{enable}`. Router mode only. `OnePress`. Patience: 180 s (`WCT-104`).

---

### 5.2 Group 1A (remaining planned strictly-safe writes)

#### 7. Client rename (`0x4013`, `Operation::Set`, read `0x4012`)
- **Mode:** Router and AP mode.
- **Confirmation:** `OnePress`.
- **Preconditions:**
  - Target client exists in fresh `0x4012` with matching MAC and matches `seen` values (`WCT-013`).
  - Refuse if client currently has `enable_priority == true` or `remain_time > 0` (`WCT-037`).
  - New name: 1–64 bytes UTF-8, trimmed non-empty, no control characters; Base64-encoded on wire (`WCT-017`). Refuse if equal to existing name (`WCT-014`).
- **Exact body (`WCT-032`, `WCT-033`):**
  ```json
  {
    "client_list": [{
      "mac": "<as read>",
      "name": "<base64(new_name)>",
      "user_set_name_type": true,
      "client_type": "<as read>",
      "enable_priority": false,
      "remain_time": "<as read, must be <= 0>",
      "space_id": "<as read>"
    }]
  }
  ```
  - **NEVER** include `owner_id` in the Rename shape (`WCT-032`).
  - Refuse with `UnknownForm` if any required source field (`mac`, `name`, `client_type`, `enable_priority`, `remain_time`, `space_id`) is missing or wrong type.
- **Read-back (`WCT-038`):** Compare `name` matches new Base64 value AND unchanged fields (`client_type`, `enable_priority`, `enable_isolation`, `client_mesh`, `space_id`, `owner_id`, `interface`, `remain_time`) equal snapshot. Retry missing client up to 3 times, 5 s apart. Patience: 15 s.
- **Undo:** Same body with original `name`.

#### 8. Client mesh steering (`0x4013`, `Operation::Set`, read `0x4012`)
- **Mode:** Router and AP mode.
- **Confirmation:** `OnePress`.
- **Preconditions:**
  - Client MUST be `online == true` and report boolean `client_mesh`.
  - Refuse if `enable_priority == true` or `remain_time > 0` (`WCT-037`).
  - Refuse if `client_mesh` already equals target value (`WCT-014`).
- **Exact body (`WCT-032`):**
  ```json
  {
    "client_list": [{
      "client_mesh": "<new bool>",
      "client_type": "<as read>",
      "enable_priority": false,
      "mac": "<as read>",
      "name": "<as read b64>",
      "owner_id": "<as read>",
      "remain_time": "<as read>",
      "space_id": "<as read>",
      "user_set_name_type": false
    }]
  }
  ```
- **Read-back:** Verify `client_mesh` + unchanged fields (`WCT-038`). Patience: 15 s.
- **Undo:** Same body with previous `client_mesh`.

#### 9. Location of a Deco unit (`0x4003`, `Operation::Set`, read `0x400F`)
- **Mode:** Router and AP mode.
- **Confirmation:** `OnePress`.
- **Preconditions (`WCT-120`):**
  - Target `device_id` exists in fresh `0x400F`.
  - Current `nickname` MUST be one of the 10 verified presets (NOT `"custom"` — custom names have no verified undo and are refused):
    `bedroom`, `hallway`, `kitchen`, `living_room`, `master_bedroom`, `office`, `study`, `basement`, `family_room`, `study_room`.
  - Requested `nickname` MUST be one of those same 10 presets and differ from current.
- **Exact body:** `{"device_id": "<as read>", "nickname": "<preset>"}`.
- **Read-back:** Fresh `0x400F` shows `nickname == requested` for `device_id`. Patience: 15 s.
- **Undo:** Same body with previous preset `nickname`.

#### 10. Address reservations (`0x40C1` Add, `0x40C2` Edit, `0x40C3` Remove)
- **Mode:** Router mode only.
- **Confirmation:** `OnePress`.
- **Snapshot reads:** `0x40C0`, `0x4211` (`lan_ip`), `0x4213` (`dhcp_server`), `0x423D` (`dhcp_leases`), `0x400F` (`device_list`), `0x4012` (`client_list`). Refuse if pool or leases cannot be read (`WCT-045`).
- **Validation (`WCT-024`, `WCT-045`, `WCT-046`):**
  - Enforce Reservation Guard (`§4.2`).
  - Target IP MUST be a canonical IPv4 address strictly inside both the LAN subnet (`0x4211`) and the DHCP pool `[start_ip, end_ip]` (`0x4213`).
  - Target IP MUST NOT be: LAN network or broadcast address, router LAN IP, DHCP gateway, any mesh unit IP (`0x400F`), any IP reserved by another MAC (`0x40C0`), any IP currently held by another online client (`0x4012`), or any IP leased to another MAC (`0x423D`).
  - Add (`0x40C1`): refuse if MAC already reserved or list length >= `reservation_list_max_count` (default 64 if absent, `WCT-046`).
  - Edit (`0x40C2`): MAC does not change; original `(mac, ip)` MUST exist in fresh `0x40C0`; new IP differs from original IP.
  - Remove (`0x40C3`): MAC MUST exist in fresh `0x40C0`.
- **Exact bodies:**
  - `0x40C1` (`Operation::Add`): `{"reservation_list": [{"mac": "<MAC>", "ip": "<IP>"}]}`
  - `0x40C2` (`Operation::Edit`): `{"original_mac": "<MAC>", "original_ip": "<OLD_IP>", "mac": "<MAC>", "ip": "<NEW_IP>"}` (flat object, NOT a list)
  - `0x40C3` (`Operation::Remove`): `{"reservation_list": ["<MAC>"]}` (array of plain strings)
- **Read-back (`WCT-015`):** Fresh `0x40C0` shows count +/- 1 (or same for edit), target item present/updated/absent, and all other entries unchanged. Patience: 30 s.
- **Undo:** Remove <-> Add, Edit <-> Edit back.

---

### 5.3 Group 1B (new strictly-safe writes)

#### 11. App / DPI QoS (`0x4379`, `Operation::Set`, reads `0x4378`, `0x4219`)
- **Mode:** Router mode only.
- **Confirmation:** `OnePress`.
- **Two allowed forms (`WCT-132a`):**
  1. **Disable DPI QoS:** `{"enable": false}`
     - Precondition: fresh `0x4378` does not already report `enable == false` (or active modes exist).
     - Note to user in UI caption: turning off App QoS also disables QoS bandwidth limits (`0x4219`).
  2. **Select / reorder priority modes:** `{"dpi_qos_mode_info": [...]}`
     - Precondition: fresh `0x4378` MUST contain a non-empty `dpi_qos_mode_info` array of objects. If absent (e.g., `{"enable": false}`), refuse with `UnknownForm` / disabled state.
     - Body MUST echo every entry and every field of `dpi_qos_mode_info` from the fresh read verbatim, changing ONLY `selected` (boolean) and/or `priority` (integer/string matching read type). Refuse if the resulting array equals the fresh read (`WCT-014`).
- **Read-back:** Fresh `0x4378` matches requested `enable` or `dpi_qos_mode_info` (`selected`/`priority`). Patience: 15 s.
- **Undo:** Restore previous `dpi_qos_mode_info` (or `{"enable": false}`).

#### 12. Monthly report switch (`0x4223`, `Operation::Set`, read `0x4222`)
- **Mode:** Router and AP mode (hidden if `0x4222` returns status 12 / absent).
- **Confirmation:** `OnePress` when turning **on**; `Dialog` when turning **off** with warning: *"Turning off the monthly report may delete saved reports from earlier months."* (`WCT-133`, `Q-42`).
- **Exact body:** `{"enable": <bool>}` (strict `{enable}` match on fresh `0x4222`).
- **Read-back:** Fresh `0x4222` shows `enable == wanted`. Patience: 15 s.
- **Undo:** `{enable: !wanted}`.

#### 13. Client unblock (`0x4019`, `Operation::Unblock`, read `0x4018`)
- **Mode:** Router and AP mode.
- **Confirmation:** `OnePress`.
- **Preconditions:** Target MAC exists in fresh `0x4018` (`client_list[]`). Save `{mac, name, client_type}` in the snapshot for potential user-triggered re-block.
- **Exact body:** `{"client_list": ["<exact mac as read>"]}` (array of plain strings).
- **Read-back (`WCT-015`):** Fresh `0x4018` has count - 1, MAC is absent, and all other entries are unchanged. Patience: 15 s.
- **Undo:** Client block (`0x4017`) using the saved `{mac, name, client_type}`.

#### 14. Private-subnet static routes (`0x4299` Add, `0x4297` Edit, `0x4296` Remove)
- **Mode:** Router mode only.
- **Confirmation:** `OnePress` (ONLY private destinations are permitted; public destinations are unconditionally refused so traffic can never be hijacked away from the internet).
- **Snapshot reads:** `0x4294` (`static_routes`), `0x4298` (`system_routes`), `0x4211` (`lan_ip`), `0x4004` (`wan_lan_status`), `0x400F` (`device_list`).
- **Strict validation (`WCT-110` to `WCT-113`):**
  - `name`: 1–32 UTF-8 chars, trimmed non-empty, no control chars. On read-back, compare both plain text and Base64 (`WCT-110`).
  - `mask`: valid contiguous IPv4 subnet mask with prefix length `/8` to `/32`.
  - `ip` (or `network` key — inspect fresh `0x4294` schema and refuse if unknown! Note: `09-write-catalogue.md` §3.9 uses `ip`, while `fixtures/replies.json` on BE63 shows `network` without `id`. See **Schema note** below!).
  - Destination network MUST be a canonical unicast network address (`ip & mask == ip`) AND MUST lie **entirely inside** one of the private blocks of `WCT-113`: `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`, `100.64.0.0/10`, `169.254.0.0/16`. **Refuse any public destination.**
  - Destination MUST NOT overlap: the router's LAN subnet (`0x4211`), any non-default router-generated route in `0x4298` (ignoring `0.0.0.0/0` and mirrors of existing static routes in `0x4294`), or contain any WAN IP, WAN gateway, or WAN DNS server from `0x4004` (refuse if unreadable).
  - No duplicate route with the same `(network, mask)` or same `name`; list length < `max_count` (default 32).
  - `gateway`: canonical IPv4 strictly inside LAN subnet (`0x4211`), NOT LAN network/broadcast, NOT router LAN IP, NOT any mesh unit IP (`0x400F`), NOT any host IP (`WCT-112`).
  - `interface`: `"lan"` only (refuse `"internet"` / `"wan"`).
- **Schema note for `0x4294`/`0x4297`/`0x4296`:**
  - `09-write-catalogue.md` §3.9 verifies the `{id, enable, name, ip, mask, gateway, interface}` shape (M4R/X60):
    - `0x4299` (`Operation::Add`): `{"enable": true, "name": "<name>", "ip": "<net>", "mask": "<mask>", "gateway": "<gw>", "interface": "lan"}`
    - `0x4297` (`Operation::Edit`): full route object as read (preserving `id` and unknown keys) with changed fields.
    - `0x4296` (`Operation::Remove`): `{"route_static_id_list": ["<id>"]}`.
  - If a router's `0x4294` reply uses a different key set (such as BE63's `network` without `id`), `pydeco` MUST return `NoChange::UnknownForm` until that model's exact write shape is observed and added (`WSF-020`, `WSF-052`).
- **Read-back (`WCT-015`, `WCT-104`):** Fresh `0x4294` confirms count and route content (ignoring `id` on add/undo per `WCT-016`). Patience: **180 s**.
- **Undo:** Remove <-> Add, Edit <-> Edit back.

---

### 5.4 Group 2 (conditionally safe writes)

#### 15. Guest network (`0x4008`, `Operation::Set`, read `0x4009`)
- **Mode:** Router and AP mode.
- **Confirmation:** `Dialog` before every send: *"Wi-Fi drops for about 10 to 30 seconds for every wireless device, also this computer if it uses Wi-Fi. They connect again by themselves."*
- **Hard invariants (`WCT-050`–`WCT-056a`, `WSF-084`):**
  - Body contains ONLY `band*` keys, each containing ONLY `{"guest": {...}}`. **NEVER** include `host`, `iot`, `radio`, or `backhaul`.
  - **Tri-band / `is_separate` rule (`WCT-056a`, `Q-54`):**
    - Iterate over `band*` entries in fresh `0x4009` whose `guest` is a JSON object (skip missing or empty Lua array `[]`).
    - Check `guest.is_separate`:
      - If `is_separate` is `true`: **skip this band** (never toggle an independent 6 GHz guest network that may default to passwordless OWE).
      - If `is_separate` is present and not a boolean: refuse with `UnknownForm`.
      - **BE63 guard (`Q-54`):** If a `band6` entry has a `guest` object and `is_separate` is **absent**, refuse until confirmed on our BE63 (prevents guessing whether `band6` should be included or skipped).
    - Refuse if zero eligible bands remain.
  - Wait **10 seconds** before the first read-back (`WCT-055`). Patience after initial wait: 60 s.
  - **Post-write main-network check (`WSF-084`):** After read-back, verify `host.enable` on EVERY band in `0x4009` still equals its pre-write snapshot value. If any band differs, check once more after 10 s; if still different, mark the change `Unclear` (blocking all further changes) and alert the user. Never send `host` as a repair.
- **Four permitted sub-shapes:**
  1. **Guest on/off:** `{ "<band>": { "guest": { "enable": <bool> } }, ... }` (same boolean on every eligible band).
     - Turning on requires every eligible band in fresh `0x4009` to already have a non-empty `guest.ssid`.
  2. **Guest time limit:** `{ "<band>": { "guest": { "access_duration": <i64> } }, ... }`
     - Allowed numeric values ONLY: `3600`, `14400`, `86400`, or `-1` (no limit). Refuse `0` (`WCT-054`).
     - Read-back accepts integer or matching numeric string (`WSF-082`).
  3. **Guest LAN isolation:** `{ "<band>": { "guest": { "host_isolation": <bool> } }, ... }`
     - Precondition: guest MUST currently be disabled (`guest.enable == false`) on every eligible band (`09-write-catalogue.md` §3.3).
  4. **Guest bandwidth limit:**
     - Precondition: guest MUST currently be disabled (`guest.enable == false`) on every eligible band.
     - Limits when `enable == true`: both `downstream_bandwidth` and `upstream_bandwidth` MUST be integers in `1000..=1_000_000` Kbps (1 to 1000 Mbps, 1 Mbps = **1000** Kbps) or `-1` (not set); turning on requires both directions set (`>= 1000`).
     - All three `bandwidth_limit` values MUST be sent as JSON numbers (`bool` / `i64`), even if the fresh read returned strings (`UP, BE85`).
     - Build from `RawReply` (`§2.2`) so `ssid`, `password`, `enable`, `encryption_mode`, and optional `vlan_id` are echoed verbatim inside `pydeco` without ever exposing `password` outside `pydeco`.
     - Read-back compares `bandwidth_limit.{enable, downstream_bandwidth, upstream_bandwidth}` accepting number or numeric string (`WSF-082`).

#### 16. Multi-link (MLO) network (`0x43B1`, `Operation::Set`, reads `0x43B0`, `0x4009`)
- **Mode:** Router and AP mode (hidden if `0x43B0` is absent).
- **Confirmation:** `Dialog`: *"Multi-link (MLO) Wi-Fi drops briefly while the Deco applies this change. Devices reconnect by themselves."*
- **Allowed edits:**
  - Toggle `mlo.enable` (`bool`), and/or change `mlo.band` (non-empty subset of the router's reported `band_list`, e.g., `["band5", "band6"]`, at least 2 bands when MLO is enabled if `band_list` has >= 2 bands).
  - Do NOT edit `mlo.ssid` or `mlo.password` in this release (keeps passwords out of UI inputs).
- **Strict full-object rule (`WCT-056b`):**
  - Read `0x43B0` via `read_for_change(Read::Mlo)` (`§2.2`).
  - Copy EVERY key of `raw["mlo"]` verbatim **except** `band_list` (which is read-only), then update only `enable` and/or `band`.
  - **NEVER** send a partial `mlo` object — BE85 accepts partial bodies with `error_code: 0` while silently turning MLO off and wiping `band`.
  - Turning `mlo.enable` on requires a non-empty `ssid` and valid `band` list in the fresh read.
  - Refuse if `raw["mlo"]` is not an object or has unexpected non-JSON types.
- **Read-back:** Wait **10 s** before first read-back (`WCT-056b`), then compare stripped `mlo.enable` and `mlo.band` (plus unchanged non-secret fields) against fresh `0x43B0`. Also run the `WSF-084` main-network check on `0x4009`. Patience: 60 s.
- **Undo:** Restore previous full `mlo` object from `RawReply` (or user toggles back).

#### 17. Client block (`0x4017`, `Operation::Block`, reads `0x4012`, `0x4018`, `0x400F`, `0x4211`, `0x4213`, `0x4004`)
- **Mode:** Router and AP mode.
- **Confirmation:** `Dialog`: *"Block {name}? This device will immediately lose access to your network."*
- **Preconditions (`WCT-022`, `WCT-030`):**
  - Pass Block Guard (`§4.2`).
  - Client exists in fresh `0x4012` with non-empty `mac`, `name`, and `client_type`.
  - Client is NOT already in fresh `0x4018`, and `0x4018` list length < `max_count` (default 128).
- **Exact body:** `{"client_list": [{"mac": "<as read>", "name": "<as read b64>", "client_type": "<as read>"}]}`.
- **Read-back (`WCT-031`):** Fresh `0x4018` has count + 1 and contains `{mac, name, client_type}` (do not rely on `0x4012`, where a blocked device simply looks offline). Patience: 15 s.
- **Undo:** Client unblock (`0x4019`).

#### 18. Client settings extended (`0x4013`, `Operation::Set`, read `0x4012` + extras below)

Three additional verified shapes on `0x4013`:

1. **Per-client isolation (`enable_isolation`)**
   - *Mode:* Router mode only.
   - *Confirmation:* `Dialog` when turning **on**: *"Isolate {name}? After about 7 seconds this device will keep internet access but lose access to everything on your local network."* `OnePress` when turning **off**.
   - *Snapshot reads:* `0x4012`, `0x4302`, `0x400F`, `0x4211`, `0x4213`, `0x4004`.
   - *Preconditions (`WCT-022`, `WCT-034`, `WCT-037`):*
     - Network-wide isolation (`0x4302`) MUST be `enable == true` (otherwise router silently ignores the flag).
     - Client MUST be `online == true`.
     - Turning on MUST pass Block Guard (`§4.2`).
     - Refuse if `enable_priority == true` or `remain_time > 0` (`WCT-037`).
   - *Body (`WCT-032`):* `{client_list: [{enable_isolation, enable_priority, mac, remain_time, space_id, user_set_name_type: false}]}`.
   - *Read-back:* Wait 10 s, verify `enable_isolation` and unchanged fields (`WCT-038`). Patience: 15 s.

2. **Client high priority (`enable_priority`)**
   - *Mode:* Router mode only.
   - *Confirmation:* `OnePress`.
   - *Snapshot reads:* `0x4012`, `0x4219`.
   - *Preconditions (`WCT-036`):*
     - Turning on: `0x4219` MUST report `enable == true` and `has_set_bandwidth == true` (otherwise router rejects with `-3501`; surface clear message per `WSF-074`). Count of currently prioritized clients in fresh `0x4012` MUST be < `priority_count_max` (default 16).
     - Allowed verified values ONLY: **1 hour** (`enable_priority: true, remain_time: 3600`) or **Off** (`enable_priority: false, remain_time: -1`). Do not send inferred durations (`7200`, `14400`, `-1` on).
   - *Body (`WCT-032`):* `{client_list: [{client_type, enable_priority, mac, remain_time, space_id, user_set_name_type: false}]}`.
   - *Read-back (`WCT-036`, `WCT-038`):* For Off, `enable_priority == false` and `remain_time == 0` (or `-1`). For 1 hour, `enable_priority == true` and `1 <= remain_time <= 3600`. Also compare unchanged fields (`WCT-038`), including `name` (`Q-48`). Patience: 15 s.

3. **Client preferred unit and band (`link_priority`)**
   - *Mode:* Router and AP mode.
   - *Confirmation:* `Word("PIN")` when pinning to a unit/band; `Dialog` when resetting to automatic (`band_auto: true, device_auto: true`).
   - *Snapshot reads:* `0x4012`, `0x400F`, `0x4009`.
   - *Preconditions (`WCT-035`, `WCT-037`):*
     - Refuse if `enable_priority == true` or `remain_time > 0` (`WCT-037`).
     - Allowed **verified forms ONLY** (`WCT-035`):
       - **Automatic:** `{"band_auto": true, "device_auto": true}` (no `band` or `device_id` keys).
       - **Pin to current unit and band:** client MUST be `online == true` and wireless; `device_id` MUST equal the client's current `linked_device_info.device_id` (and that unit MUST be connected in fresh `0x400F`); `band` MUST be a 1-element list containing the client's current active band (`"band2_4"` or `"band5"` — only if that band's host radio is enabled in fresh `0x4009`). Refuse pins to any other unit/band (inferred only).
   - *Body (`WCT-032`):* Full client entry as read from fresh `0x4012`, replacing `link_priority` with the constructed object.
   - *Read-back:* Verify `link_priority` and unchanged fields (`WCT-038`). Patience: 15 s.

#### 19. ECO mode (`0x43C1`, `Operation::Set`, reads `0x43C0`, `0x43C2`, `0x4001`, `0x401A`, `0x4009`)
- **Mode:** Router and AP mode (hidden if `0x43C0` is absent).
- **Confirmation:** `Word("ECO")` with warning: *"ECO mode drops 2.4 GHz Wi-Fi for 15 to 30 seconds."*
- **Allowed **verified forms ONLY** (`WCT-057`):**
  - **Off:** `enable: false`, `has_set_eco_mode: true`, `power_mode` repeated verbatim from fresh `0x43C0`, `duration` repeated verbatim from fresh `0x43C0`.
  - **On all day:** `enable: true`, `has_set_eco_mode: true`, `power_mode: {"type": "low_power", "schedule_mode": "all_day", "time_begin": <as read>, "time_end": <as read>}`, `duration` repeated verbatim from fresh `0x43C0`.
  - **Refuse** `schedule_mode: "custom"` and any `type` other than `"low_power"` (inferred only).
  - Verify `time_begin` and `time_end` are integers `0..1440` and `time_begin != time_end`.
- **Read-back (`WCT-057`, `WSF-083`, `WSF-084`):**
  - Wait **10 s** before first read-back.
  - Compare `enable` and the four fields of `power_mode` ONLY — ignore `has_set_eco_mode` and `duration` counters (which increment autonomously).
  - Also run the `WSF-084` main-network check on fresh `0x4009`. Patience: 60 s.

#### 20. QoS total bandwidth (`0x421A`, `Operation::Set`, reads `0x4219`, `0x4012`)
- **Mode:** Router mode only.
- **Confirmation:** `Word("QOS")` with warning: *"Changing QoS bandwidth limits applies immediately to your internet connection. Entering a value that is too low can slow down the whole network."*
- **Allowed **verified form ONLY** (`WCT-130`–`WCT-132`):**
  - Rate change while QoS stays on: fresh `0x4219` MUST report `enable == true` (switching QoS on/off via `0x421A` is inferred and stays refused; disabling QoS on BE85-class firmware uses `0x4379`).
  - Units: Kbps with **1 Mbps = 1024 Kbps** (`WCT-130`).
  - Both `upstream_bandwidth` and `downstream_bandwidth` MUST satisfy `1024 <= rate <= *_bandwidth_max` (`WCT-131`). Refuse if maxima are missing or invalid.
  - `bandwidth_mode` MUST be `"custom"` (NEVER `"speedtest"`).
- **Exact body:**
  ```json
  {
    "enable": true,
    "has_set_bandwidth": true,
    "bandwidth_mode": "custom",
    "upstream_bandwidth": "<u64>",
    "downstream_bandwidth": "<u64>",
    "upstream_bandwidth_max": "<as read>",
    "downstream_bandwidth_max": "<as read>"
  }
  ```
- **Read-back (`WCT-132`):** Fresh `0x4219` shows `enable == true` and both new rates (ignore `has_set_bandwidth` changes). Patience: 30 s.
- **Undo:** Restore previous rates (user-triggered only; never automatic).

---

## 6. Write-gate & API surface architecture

### 6.1 Generalizing `crates/deco-session/src/session/changes.rs`

Keep existing `Setting` + `change_setting` working for backward compatibility, and introduce a typed `Action` enum (or expand `ChangeRequest`) for structured writes:

- `ChangeAction` enum (exported via `ts-rs` with `TS_RS_LARGE_INT=number`):
  - `ToggleSetting { setting: Setting, on: bool }` (covers `NightMode`, `FastRoaming`, `Beamforming`, `ClientIsolation`, `Upnp`, `SipAlg`, plus new simple switches `LedPower`, `MonthlyReport`)
  - `ClientRename { mac: String, name: String }`
  - `ClientMesh { mac: String, enabled: bool }`
  - `ClientIsolate { mac: String, enabled: bool }`
  - `ClientPriority { mac: String, enabled: bool }` (true = 1 hour, false = off)
  - `ClientLinkPriority { mac: String, pin_current: bool, confirm_word: Option<String> }`
  - `ClientBlock { mac: String }`
  - `ClientUnblock { mac: String }`
  - `UnitLocation { device_id: String, preset: String }`
  - `ReservationAdd { mac: String, ip: String }`
  - `ReservationEdit { mac: String, old_ip: String, new_ip: String }`
  - `ReservationRemove { mac: String }`
  - `StaticRouteAdd { name: String, network: String, mask: String, gateway: String }`
  - `StaticRouteEdit { id: String, name: String, network: String, mask: String, gateway: String, enable: bool }`
  - `StaticRouteRemove { id: String }`
  - `AppQosDisable`
  - `AppQosModes { modes: Vec<AppQosModeEdit> }`
  - `QosBandwidth { downstream_kbps: u64, upstream_kbps: u64, confirm_word: String }`
  - `GuestEnable { enabled: bool }`
  - `GuestDuration { seconds: i64 }`
  - `GuestIsolation { enabled: bool }`
  - `GuestBandwidth { enable: bool, downstream_kbps: i64, upstream_kbps: i64 }`
  - `MloUpdate { enabled: bool, bands: Vec<String> }`
  - `EcoMode { enabled: bool, confirm_word: String }`

Every request MUST also carry `seen: String` (the exact secret-stripped reply JSON the UI displayed, validated in `crates/deco-session/src/arguments.rs` with bounded size — raise `LONGEST_REPLY` safely for list replies like `client_list` if needed, or pass a SHA-256 fingerprint of the relevant entry/list so large client lists are never bounced round-trip as raw strings).

**Recommended fingerprint improvement for large lists (`0x4012`, `0x40C0`, `0x4294`, `0x4018`, `0x400F`):**
- Passing a 120 KB `client_list` from UI back to Rust wastes memory and hits size limits.
- Instead, for list/multi-item reads, `setting_state` / `Snapshot` can expose a per-read or per-entry deterministic SHA-256 fingerprint (`seen_hash`), and the gate recomputes the same hash on the fresh read (`WCT-013`). Single-object settings continue comparing the full stripped JSON or its hash.

### 6.2 `ChangeNote` persistence (`crates/deco-core/src/session.rs`)

- Persist `ChangeNote` with:
  - `since_ms`, `host_key`, `action_kind` (string tag), `verify_read` (read name), `before` (secret-stripped summary/object), `wanted` (secret-stripped expected matcher), `main_wifi_before` (optional map of `band -> host.enable` for `WSF-084`), `unclear: Option<Unclear>`.
- Must be backwards-compatible with existing `record.json` notes on disk.

### 6.3 Tauri commands (`src-tauri/`) & HTTP routes (`crates/deco-server/`)

- Keep existing `setting_state`, `change_setting`, `clear_change` commands/routes intact.
- Add ONE strongly-typed command `apply_change(request: ChangeRequest)` in `src-tauri` and `POST /api/change` in `crates/deco-server` (protected by the same `gate.rs` `Host`/`Origin`/`Sec-Fetch-Site` middleware, passing the TCP `SocketAddr` into `Requester::PeerIp`).
- Validate every field of `ChangeRequest` in `crates/deco-session/src/arguments.rs` before touching the session task:
  - Bounds on strings, MAC syntax, IPv4 syntax, integer ranges, allowed preset/duration enums, confirmation words, and rejection of control characters.

---

## 7. UI integration (`docs/specifications/ui/05-screens.md`)

Follow existing Solid UI / C-21 (dialog) / C-23 (switch) / C-24 (panel) patterns and `CLAUDE.md` Rule 1 & Rule 5 (strict CSP, no inline styles, no password fields):

- **Not live:** All write controls are hidden or read-only whenever the session is not live (paused, stale, disconnected), showing the existing line under Settings.
- **Unclear change banner:** While `change.stage == "unclear"`, disable all write controls and show the existing clear-change action.
- **Where each control lives:**
  - **Device panel (`src/panels/`):**
    - Rename inline edit (`0x4013`), Mesh steering switch (`0x4013`, online only), Client isolation switch (`0x4013`, router mode + network isolation on + online), High priority switch (`0x4013`, router mode + QoS on), Preferred Deco & band pin/auto (`0x4013`, typed `"PIN"` word to pin), Block device button (`0x4017`, `Dialog`).
  - **Deco panel (`src/panels/`):**
    - Location preset selector (`0x4003`, enabled only when current nickname is one of the 10 presets).
  - **Settings → Wi-Fi:**
    - Guest network switch (`0x4008`, `Dialog`) + Guest time limit selector, Guest LAN isolation switch (only when guest is off), Guest bandwidth limit editor (only when guest is off).
    - Multi-link (MLO) toggle & band selector (`0x43B1`, `Dialog`, hidden if not reported).
    - ECO mode switch (`0x43C1`, typed `"ECO"` word, hidden if not reported).
    - Fast roaming (`0x4209`) & Beamforming (`0x421C`) — already built.
  - **Settings → Internet (router mode only):**
    - QoS bandwidth rate editor (`0x421A`, typed `"QOS"` word, only when QoS is on).
    - DPI / AI-QoS mode selector & disable button (`0x4379`).
  - **Settings → Local network (router mode only):**
    - UPnP (`0x424B`) & SIP helper (`0x421E`) — already built.
    - Address reservations list page: Add / Edit / Remove controls (`0x40C1`–`0x40C3`).
    - Static routes list page: Add / Edit / Remove controls for private subnets only (`0x4299`/`0x4297`/`0x4296`), hidden/disabled if router reports an unsupported route schema (`UnknownForm`).
  - **Settings → Security:**
    - Client isolation switch (`0x4303`) — already built.
    - Blocked devices list page: Unblock button per row (`0x4019`).
  - **Settings → Decos:**
    - Status light power switch + Night mode switch (`0x401B`).
    - Monthly report switch (`0x4223`, hidden if not reported; `Dialog` when turning off).
  - **About Deco:** Update "Settings it can change" to list all active changes (omitting router-only changes in access point mode).

---

## 8. Recommended implementation phases

Build and ship in clean, reviewable increments, running the full verification suite after each phase:

1. **Phase 1 — Foundations:** `Operation` enum in `pydeco`, `RawReply` secret-preserving read + leak tests, 4 new `Read` opcodes, `Requester` + `WCT-020`–`WCT-024` device guard module, generalized `ChangeAction` + `Word` confirmation in `deco-session`, `POST /api/change` + Tauri `apply_change`, simulator handlers for all new opcodes.
2. **Phase 2 — Zero-disruption settings (1A + 1B):** LED power (`0x401B`), Monthly report (`0x4223`), Deco location (`0x4003`), Client rename & mesh steering (`0x4013`), Client unblock (`0x4019`), Address reservations (`0x40C1`–`0x40C3`), App/DPI QoS (`0x4379`), Private static routes (`0x4299`/`0x4297`/`0x4296`).
3. **Phase 3 — Conditionally safe writes (Group 2):** Client block (`0x4017`), Per-client isolation / priority / `link_priority` (`0x4013`), Guest network (`0x4008` with `is_separate` + `WSF-084`), MLO (`0x43B1` full-object echo), ECO mode (`0x43C1`), QoS total bandwidth (`0x421A`).

---

## 9. Required verification & test matrix

Before calling any phase done, run all commands in `CLAUDE.md` (`cargo fmt`, `cargo clippy`, `cargo test --workspace`, `cargo test --workspace --features deco/recorded-replies`, `npm test`, `npm run build`, and Playwright e2e + server e2e) and include tests covering:

1. **Opcode allowlist & refusal (`crates/pydeco`):** Every `WCT-160` never-send opcode, `WCT-150` guarded-refused opcode, port forwarding (`0x40B1`–`0x40B3`), IPv6 firewall (`0x4231`–`0x4233`), VPN (`0x4362`–`0x4375`), WPS (`0x4216`), and `WCT-162` probe-forbidden opcode is refused by both `Read::try_from` and every `Change` builder.
2. **Exact body & `UnknownForm` tests:** One unit test per `Change` constructor verifying exact wire `operation` + `params`, `Nothing` on no-op, and `UnknownForm` on missing/extra/wrong-typed keys (including BE85 `is_separate: true` skip, BE63 `band6` without `is_separate` refusal, MLO full-object echo minus `band_list`, LED off setting `enable_night_mode: false`, guest bandwidth numeric types, and public-IP static route refusal).
3. **Device guard tests (`WCT-020`–`WCT-024`):** Blocking/isolating requester, host IP/MAC, mesh unit MAC/BSSID/IP, gateway, or unknown requester MUST fail before any router write; editing/removing protected reservations MUST fail; adding a reservation for host/requester at a different IP MUST fail.
4. **Gate & persistence tests (`crates/deco-session`):**
   - `ChangeNote` written before send; disk failure aborts send.
   - Lost answer / error never triggers a retry.
   - Unclear outcome blocks all subsequent writes until `clear_change`.
   - Wrong or missing confirmation word (`"PIN"`, `"ECO"`, `"QOS"`) aborts before any router read/write.
   - Access-point mode refuses every router-only write.
   - `WSF-084` detects a changed main Wi-Fi band after `0x4008`/`0x43B1`/`0x43C1` and marks `Unclear`.
   - `WCT-038` detects mutated unintended client fields after `0x4013`.
5. **Secret-leak tests (`crates/pydeco/src/tests/leaks.rs`):** Prove `0x43B1` and `0x4008` echoed passwords never appear in `Debug`, logs, error strings, `ChangeNote`, or stripped replies.
6. **Fixtures check:** `fixtures/replies.json` still produces the expected snapshot in `fixtures/snapshot.json` (with any intentional additions explicitly listed).
7. **Web server security (`crates/deco-server`):** `POST /api/change` rejects missing/bad `Origin`, `Sec-Fetch-Site`, or `Host`, and uses socket peer IP rather than `X-Forwarded-For` for device guards.
