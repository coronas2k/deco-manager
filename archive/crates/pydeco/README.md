# pydeco

Rust port of [`pydeco`](https://github.com/mthsg/pydeco) v0.2.0 (MIT) — a local TP-Link Deco TMP-over-SSH protocol client, complete business-v2 opcode registry, and passive LAN port-`20001` discovery library.

In this repository, `crates/pydeco` centralizes all live router interactions. The crate supports both read queries and explicitly guarded writes (`WriteGuard`), while the Deco desktop application (`app/` + `desktop/`) consumes it strictly read-only and never invokes `DecoClient::set`.

## Prerequisites

- **Rust toolchain** supporting edition 2021 (`cargo`, `rustc`).
- **OpenSSH `ssh` binary** available on `PATH` for live router sessions (used to establish the `-L` port forward to `<host>:20001`).

## Modules

| Module | Purpose |
|---|---|
| `opcodes` | Complete `pydeco` v0.2.0 business-v2 opcode registry: `73` `READ` opcodes (`66` in `LIVE_CONFIRMED_READ`), `1` unsolicited `PUSH` (`client_notify` `0x4015`), and `45` `WRITE` opcodes (`19` capture-confirmed, `26` inferred). Includes `OP_ALLOC` (`0x0001`), `op::*` convenience constants, and lookup helpers (`read_by_name`, `write_by_name`, `push_by_name`, `name_by_code`, `is_live_confirmed_read`). |
| `transport` | Low-level `DecoTransport` over an OpenSSH `-L` tunnel (`<host>:20001` → `127.0.0.1:20002`). Enforces single-attempt password authentication (`NumberOfPasswordPrompts=1`, `PubkeyAuthentication=no`) with RAII cleanup of the temporary `0o700` ask-pass script and optional `0o600` pinned `known_hosts` file. Supports configurable `ConnectOptions` (`timeout` and optional `host_key_sha256` pinning via `ssh-keyscan`), TMP type-5 / business-v2 framing, CRC-32, keep-alive echo, fragment reassembly, `ALLOC` 32-hex session token validation, `DecoError`, and the `CallRecord` audit log. |
| `client` | High-level `DecoClient` wrapping `DecoTransport` with `connect`, `connect_with_options`, `get`, `get_op`, `raw`, `snapshot`, convenience shortcuts (`get_devices`, `get_clients`, `get_reservations`, `get_dhcp_leases`, `get_system_info`), and guarded writes via `set` + `WriteGuard { confirm, allow_unconfirmed }`. |
| `discover` | Passive `/24` LAN scanner (`discover_decos`, `FoundDeco`, `sort_found_decos`) that probes TCP port `20001` with numeric IPv4 sorting. Sends no SSH login attempts and no HTTP traffic. |

## Usage

Add `pydeco` as a path dependency in `Cargo.toml`:

```toml
[dependencies]
pydeco = { path = "../crates/pydeco" }
serde_json = "1"
```

### Discovery, reads, and guarded writes

```rust
use pydeco::{discover_decos, DecoClient, DecoError, WriteGuard};
use serde_json::json;

fn main() -> Result<(), DecoError> {
    // 1. Passive LAN discovery (TCP port 20001 probe only; no login attempts)
    let units = discover_decos();
    let host = units
        .first()
        .map(|u| u.ip.as_str())
        .unwrap_or("192.168.68.1");

    // 2. Open an SSH tunnel and allocate a TMP session token (single auth attempt)
    let mut client = DecoClient::connect(host, "you@example.com", "your-tp-link-password")?;

    // 3. Safe reads via shortcuts, registry names, or category snapshots
    let devices = client.get_devices()?;
    let clients = client.get("client_list", None)?;
    let wifi_snapshot = client.snapshot(Some(&["wifi"]));
    println!("devices={devices} clients={clients} wifi_ops={}", wifi_snapshot.len());

    // 4. Guarded writes require explicit confirmation via WriteGuard:
    //    - WriteGuard::confirmed() allows capture-confirmed writes (19 opcodes)
    //    - WriteGuard::allow_unconfirmed() also allows inferred writes (26 opcodes)
    let _resp = client.set("upnp_set", json!({ "enable": true }), WriteGuard::confirmed())?;

    // 5. Inspect audit log entries (passwords are never logged) and close the tunnel
    for entry in client.log() {
        println!("[{}] {} ok={}", entry.when, entry.endpoint, entry.ok);
    }
    client.close();
    Ok(())
}
```

> **Caution with writes:** Writes mutate live router state. Always verify target parameters against `opcodes::WRITE` (`params_hint` and `confirmed`). Never log payloads sent to sensitive opcodes such as `account_modify` (`0x4038`).

## Verification

Run the crate's 37 unit and wire-level E2E tests offline from the repository root:

```bash
cargo test --offline --manifest-path crates/pydeco/Cargo.toml
```

The test suite verifies opcode registry uniqueness and counts, TMP/business-v2 framing and CRC-32 checksums, shell ask-pass quoting, `WriteGuard` enforcement, and numeric IPv4 discovery sorting without requiring a live Deco unit.

## License and Attribution

Released under the MIT License. Ported from [`mthsg/pydeco`](https://github.com/mthsg/pydeco) v0.2.0 (MIT).
