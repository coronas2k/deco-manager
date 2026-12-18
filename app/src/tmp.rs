//! The Deco app's own control channel — "TMP", spoken locally.
//!
//! The official Deco app reaches the mesh over this binary protocol; it is
//! the channel every app setting travels on. The unit exposes it behind the
//! SSH daemon it runs (dropbear, port 20001): the app opens an SSH session
//! with the **TP-Link account** credentials and tunnels to the TMP daemon
//! at `127.0.0.1:20002` as seen from the unit.
//!
//! The protocol values here follow the open reverse engineering
//! **pydeco-tmp** (github.com/mthsg/pydeco-tmp, MIT — reverse-engineered
//! from the Deco app `com.tplink.tpm5` and verified against a captured
//! live session):
//!
//! * SSH user = `hex(SHA-1(account email))`, password = the account
//!   password. Exactly **one** authentication attempt (the unit counts
//!   failures, like the web login does).
//! * On the SSH transport there is **no application handshake**: opening
//!   the channel is the connection. (The app's raw-TCP transport sends a
//!   type-1 CONNECT `[1,1,1,0]` first — sending that here corrupts the
//!   session.)
//! * TMP type-5 framing, 16-byte big-endian header
//!   `[1][1][5][0][len u16][0][0][seq u32][crc u32]` + payload; the crc
//!   field holds `0x5A6B7C8D` while CRC-32 over the whole packet is
//!   computed, then the result is written back at offset 12. `seq`
//!   starts at 1.
//! * "business v2" header, 20 bytes:
//!   `[1][2][opcode u16][ptype][err][txid u16][crc u32][total u32][offset u32]`
//!   + JSON body. ptype: 2 = request, 5 = response, 4 = pull next
//!   fragment. crc = CRC-32 of the body (0 when empty). `txid` starts at
//!   0 and increments per request.
//! * First request is ALLOC (opcode `0x0001`, empty body) → 32-hex session
//!   token (kept, never sent again). Every read is
//!   `{"config_version": <ms>}` and answers
//!   `{"error_code": 0, "result": …}`.
//! * Type-4 packets are keep-alives: echo `[1,1,4,0]` back.
//!
//! The desktop app speaks only this channel, read-only: mesh units,
//! clients, WAN, Wi-Fi, CPU, speed test, messages, QoS and parental
//! profiles. Writes stay off it. pydeco gates them behind an explicit
//! confirm, and an immediate reboot opcode is not in the live-confirmed
//! set, so this app does not reboot a unit.
//!
//! The SSH layer uses the system `ssh` binary (OpenSSH) with a local
//! forward to the daemon, mirroring what the Deco app does with its own
//! SSH client. The account password is handed to ssh through a 0700
//! ask-pass helper in the per-user temp folder, deleted as soon as the
//! tunnel is up or refused; `NumberOfPasswordPrompts=1` and
//! `PubkeyAuthentication=no` keep the one-attempt rule. Dropbear on the
//! unit regenerates its host key on reboot, so this connection does not
//! consult or update `known_hosts`.

use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use sha1::{Digest, Sha1};

use crate::api::CallRecord;

/// dropbear SSH port on the unit.
pub const SSH_PORT: u16 = 20001;
/// the TMP daemon behind it, addressed from the unit itself.
pub const TMP_DAEMON: (&str, u16) = ("127.0.0.1", 20002);

const CRC_PLACEHOLDER: u32 = 0x5A6B7C8D;
const PT_PUSH: u8 = 2;
const PT_RESP: u8 = 5;
const PT_PULL: u8 = 4;

/// Business opcodes (pydeco `opcodes.READ`, live-confirmed set unless noted).
pub mod op {
    /// One-shot session allocation; answer is the raw 32-hex token.
    pub const ALLOC: u16 = 0x0001;
    /// Last speed-test results: down_speed / up_speed / ping_time /
    /// last_speed_test_time (mapped, not seen in the 25/10 emulator pass).
    pub const SPEEDTEST: u16 = 0x4010;
    /// Message center: message_list (live-confirmed).
    pub const MESSAGES: u16 = 0x4028;
    /// QoS bandwidth: upstream_bandwidth / downstream_bandwidth (live-confirmed).
    pub const QOS_BANDWIDTH: u16 = 0x4219;
    /// Parental controls: owner_list (live-confirmed).
    pub const PARENTAL: u16 = 0x4270;
    /// System info: group, mode, working status (live-confirmed).
    pub const SYSTEM_INFO: u16 = 0x4001;
    /// WAN/LAN status (live-confirmed).
    pub const WAN_LAN: u16 = 0x4004;
    /// Radio info for 2.4/5/6 GHz (live-confirmed).
    pub const WIFI_BANDS_INFO: u16 = 0x4009;
    /// Deco units in the mesh (live-confirmed).
    pub const DEVICE_LIST: u16 = 0x400F;
    /// Connected clients (live-confirmed).
    pub const CLIENT_LIST: u16 = 0x4012;
    /// Router/AP mode (live-confirmed).
    pub const OPERATION_MODE: u16 = 0x40A0;
    /// Per-device CPU and memory. Filtered: params.device_list.
    pub const DEVICE_RESOURCE: u16 = 0x4317;
    /// Wi-Fi band settings, including SSID (live-confirmed).
    pub const WIFI_BANDS: u16 = 0x42F0;
}

/// Errors of the app channel, surfaced honestly in the UI.
#[derive(Clone, Debug)]
pub enum TmpErr {
    /// SSH could not reach the unit at all (port closed, timeout).
    Tunnel(String),
    /// The unit refused the account (wrong email/password, or lockout).
    Auth(String),
    /// The channel broke mid-session (EOF, framing desync).
    Protocol(String),
    /// The Deco answered an application error (error_code != 0).
    App(i64),
}

impl TmpErr {
    pub fn message(&self) -> String {
        match self {
            Self::Tunnel(e) => format!("could not reach the unit's app channel: {e}"),
            Self::Auth(e) => format!("the unit refused the TP-Link account: {e}"),
            Self::Protocol(e) => format!("app-channel protocol error: {e}"),
            Self::App(code) => format!("the Deco answered error {code}"),
        }
    }
    /// True when the session itself is dead and must be re-opened.
    pub fn fatal(&self) -> bool {
        matches!(self, Self::Protocol(_) | Self::Tunnel(_))
    }
}

/// A live TMP session: an ssh child owning the tunnel, plus the framed
/// stream through it.
pub struct TmpClient {
    stream: TcpStream,
    child: Child,
    seq: u32,
    txid: u16,
    #[allow(dead_code)]
    token: String,
    pub log: Vec<CallRecord>,
    pub calls: u64,
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

impl TmpClient {
    /// Open the SSH tunnel with the TP-Link account and allocate the TMP
    /// session token. Makes exactly one SSH authentication attempt.
    pub fn connect(host: &str, email: &str, password: &str) -> Result<Self, TmpErr> {
        let user = sha1_hex(email.trim().as_bytes());
        let host = host
            .trim()
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .trim_end_matches('/')
            .to_string();

        // Reserve a local port for the forward, then hand it to ssh.
        let port = {
            let l = TcpListener::bind(SocketAddr::new(IpAddr::from([127, 0, 0, 1]), 0))
                .map_err(|e| TmpErr::Tunnel(format!("no local port: {e}")))?;
            l.local_addr()
                .map_err(|e| TmpErr::Tunnel(format!("no local port: {e}")))?
                .port()
        };

        // The ask-pass helper carries the account password to ssh exactly
        // once; it is deleted the moment the tunnel is up or refused.
        let askpass = std::env::temp_dir().join(format!("deco-askpass-{port}.sh"));
        if let Err(e) = std::fs::write(
            &askpass,
            format!(
                "#!/bin/sh\nprintf '%s\\n' {}\n",
                shell_single_quote(password)
            ),
        ) {
            return Err(TmpErr::Tunnel(format!("ask-pass helper: {e}")));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&askpass, std::fs::Permissions::from_mode(0o700));
        }

        let mut child = Command::new("ssh")
            .arg("-N") // forward only, no shell
            .arg("-q")
            .arg("-p")
            .arg(SSH_PORT.to_string())
            .arg("-o")
            .arg("NumberOfPasswordPrompts=1")
            .arg("-o")
            .arg("PubkeyAuthentication=no")
            .arg("-o")
            .arg("PreferredAuthentications=password")
            .arg("-o")
            .arg("KbdInteractiveAuthentication=no")
            .args(ssh_host_key_bypass())
            .arg("-o")
            .arg("ConnectTimeout=8")
            .arg("-o")
            .arg("ExitOnForwardFailure=yes")
            .arg("-o")
            .arg("ServerAliveInterval=15")
            .arg("-L")
            .arg(format!(
                "127.0.0.1:{port}:{}:{}",
                TMP_DAEMON.0, TMP_DAEMON.1
            ))
            .arg(format!("{user}@{host}"))
            .env("SSH_ASKPASS", &askpass)
            .env("SSH_ASKPASS_REQUIRE", "force")
            .env("DISPLAY", ":0")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                let _ = std::fs::remove_file(&askpass);
                TmpErr::Tunnel(format!("could not start ssh: {e}"))
            })?;

        // Wait for the forward to answer = authentication succeeded.
        let deadline = Instant::now() + Duration::from_secs(15);
        let stream = loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let _ = std::fs::remove_file(&askpass);
                    let stderr = child
                        .stderr
                        .take()
                        .and_then(|mut s| {
                            let mut buf = String::new();
                            s.read_to_string(&mut buf).ok().map(|_| buf)
                        })
                        .unwrap_or_default();
                    return Err(classify_exit(&status, &stderr));
                }
                Ok(None) => {}
                Err(e) => {
                    let _ = std::fs::remove_file(&askpass);
                    return Err(TmpErr::Tunnel(format!("ssh status: {e}")));
                }
            }
            let addr = SocketAddr::new(IpAddr::from([127, 0, 0, 1]), port);
            match TcpStream::connect_timeout(&addr, Duration::from_millis(400)) {
                Ok(s) => break s,
                Err(_) => {}
            }
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(&askpass);
                return Err(TmpErr::Tunnel(
                    "the unit did not answer on port 20001 (is this a Deco, and is the app channel enabled?)".into(),
                ));
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        let _ = std::fs::remove_file(&askpass);

        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .map_err(|e| TmpErr::Protocol(e.to_string()))?;
        stream
            .set_write_timeout(Some(Duration::from_secs(10)))
            .map_err(|e| TmpErr::Protocol(e.to_string()))?;

        let mut client = Self {
            stream,
            child,
            seq: 1,
            txid: 0,
            token: String::new(),
            log: Vec::new(),
            calls: 0,
        };

        // Opening the channel IS the connection; one ALLOC gives the token.
        let token = client.request_raw(op::ALLOC, None)?;
        let token = String::from_utf8_lossy(&token).trim().to_string();
        if token.len() != 32 || !token.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(TmpErr::Protocol(format!(
                "unexpected ALLOC answer ({token_len} bytes, not a 32-hex token)",
                token_len = token.len()
            )));
        }
        client.token = token.clone();
        client.log("tmp ALLOC 0x0001", "ok — session allocated", true);
        Ok(client)
    }

    fn log(&mut self, endpoint: &'static str, note: impl Into<String>, ok: bool) {
        self.calls += 1;
        self.log.push(CallRecord {
            when: crate::state::local_time_label(),
            endpoint,
            note: note.into(),
            ok,
        });
        if self.log.len() > 80 {
            let drop = self.log.len() - 80;
            self.log.drain(0..drop);
        }
    }

    /// One named read; logs the call for the Services page. `name` is a
    /// static label like `"messages 0x4028"` used as the log endpoint.
    pub fn get(&mut self, name: &'static str, opcode: u16) -> Result<Value, TmpErr> {
        self.get_params(name, opcode, None)
    }

    /// One named read with an optional params object.
    pub fn get_params(
        &mut self,
        name: &'static str,
        opcode: u16,
        params: Option<Value>,
    ) -> Result<Value, TmpErr> {
        match self.call(opcode, params) {
            Ok(v) => {
                self.log(name, "ok", true);
                Ok(v)
            }
            Err(e) => {
                self.log(name, e.message(), false);
                Err(e)
            }
        }
    }

    /// Read (params == None) or write-shaped request; unwraps
    /// `error_code` / `result` like pydeco's `call`.
    fn call(&mut self, opcode: u16, params: Option<Value>) -> Result<Value, TmpErr> {
        let raw = self.request_raw(opcode, params)?;
        if raw.is_empty() {
            return Ok(Value::Null);
        }
        let doc: Value = serde_json::from_slice(&raw)
            .map_err(|e| TmpErr::Protocol(format!("bad JSON answer: {e}")))?;
        let ec = doc.get("error_code").and_then(|c| c.as_i64()).unwrap_or(0);
        if ec != 0 {
            return Err(TmpErr::App(ec));
        }
        Ok(doc.get("result").cloned().unwrap_or(doc))
    }

    /// Send one request and collect its (possibly fragmented) answer body.
    fn request_raw(&mut self, opcode: u16, params: Option<Value>) -> Result<Vec<u8>, TmpErr> {
        let tx = self.txid;
        self.txid = (self.txid + 1) & 0xFFFF;

        let body: Vec<u8> = if opcode == op::ALLOC {
            Vec::new()
        } else {
            let mut payload = json!({ "config_version": now_ms() as u64 });
            if let Some(p) = params {
                payload["params"] = p;
            }
            serde_json::to_vec(&payload).map_err(|e| TmpErr::Protocol(format!("serialize: {e}")))?
        };

        let packet = tmp5(&biz(opcode, PT_PUSH, &body, tx, 0), self.seq);
        self.seq += 1;
        self.stream
            .write_all(&packet)
            .map_err(|e| TmpErr::Protocol(format!("send: {e}")))?;

        let mut data: Vec<u8> = Vec::new();
        loop {
            let payload = self.read_tmp5()?;
            let p = parse_biz(&payload)?;
            if p.txid != tx {
                // answer for another transaction (e.g. an async push): skip
                continue;
            }
            if p.err != 0 {
                return Err(TmpErr::App(p.err as i64));
            }
            if p.ptype != PT_RESP {
                return Err(TmpErr::Protocol(format!(
                    "unexpected ptype {} (opcode 0x{opcode:04x})",
                    p.ptype
                )));
            }
            data.extend_from_slice(&p.body);
            let total = p.total;
            if total == 0 || data.len() >= total {
                break;
            }
            let pull = tmp5(&biz(opcode, PT_PULL, &[], tx, data.len() as u32), self.seq);
            self.seq += 1;
            self.stream
                .write_all(&pull)
                .map_err(|e| TmpErr::Protocol(format!("send pull: {e}")))?;
        }
        Ok(data)
    }

    /// Read the next TMP packet; answers keep-alives, skips stray ACKs.
    fn read_tmp5(&mut self) -> Result<Vec<u8>, TmpErr> {
        loop {
            let head = self.read_n(4)?;
            match head[2] {
                4 => {
                    // keep-alive: echo it back, then wait for the real answer
                    let _ = self.stream.write_all(&[1, 1, 4, 0]);
                }
                5 => {
                    let rest = self.read_n(12)?;
                    let mut hdr = head;
                    hdr.extend_from_slice(&rest);
                    let len = u16::from_be_bytes([hdr[4], hdr[5]]) as usize;
                    return self.read_n(len);
                }
                2 => {
                    // stray connection ACK: skip the whole packet
                    let rest = self.read_n(12)?;
                    let mut hdr = head;
                    hdr.extend_from_slice(&rest);
                    let len = u16::from_be_bytes([hdr[4], hdr[5]]) as usize;
                    if len > 0 {
                        self.read_n(len)?;
                    }
                }
                t => return Err(TmpErr::Protocol(format!("unexpected TMP packet type {t}"))),
            }
        }
    }

    fn read_n(&mut self, n: usize) -> Result<Vec<u8>, TmpErr> {
        let mut buf = vec![0u8; n];
        let mut got = 0;
        while got < n {
            match self.stream.read(&mut buf[got..]) {
                Ok(0) => {
                    return Err(TmpErr::Protocol(format!(
                        "the app channel closed (received {got}/{n} bytes)"
                    )))
                }
                Ok(k) => got += k,
                Err(e) => return Err(TmpErr::Protocol(format!("read: {e}"))),
            }
        }
        Ok(buf)
    }

    pub fn close(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for TmpClient {
    fn drop(&mut self) {
        self.close();
    }
}

// ---- framing -----------------------------------------------------------

struct BizPacket {
    err: u8,
    ptype: u8,
    txid: u16,
    total: usize,
    body: Vec<u8>,
}

/// TMP type-5 packet: 16-byte header + payload, CRC-32 written back at
/// offset 12 after being computed with the placeholder in place.
fn tmp5(payload: &[u8], seq: u32) -> Vec<u8> {
    let mut pkt = Vec::with_capacity(16 + payload.len());
    pkt.extend_from_slice(&[1, 1, 5, 0]);
    pkt.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    pkt.extend_from_slice(&[0, 0]);
    pkt.extend_from_slice(&seq.to_be_bytes());
    pkt.extend_from_slice(&CRC_PLACEHOLDER.to_be_bytes());
    pkt.extend_from_slice(payload);
    let crc = crc32(&pkt);
    pkt[12..16].copy_from_slice(&crc.to_be_bytes());
    pkt
}

/// Business v2 header (20 bytes) + body.
fn biz(opcode: u16, ptype: u8, body: &[u8], txid: u16, offset: u32) -> Vec<u8> {
    let crc = if body.is_empty() { 0 } else { crc32(body) };
    let mut pkt = Vec::with_capacity(20 + body.len());
    pkt.extend_from_slice(&[1, 2]);
    pkt.extend_from_slice(&opcode.to_be_bytes());
    pkt.push(ptype);
    pkt.push(0); // err, always 0 on our side
    pkt.extend_from_slice(&txid.to_be_bytes());
    pkt.extend_from_slice(&crc.to_be_bytes());
    pkt.extend_from_slice(&(body.len() as u32).to_be_bytes());
    pkt.extend_from_slice(&offset.to_be_bytes());
    pkt.extend_from_slice(body);
    pkt
}

fn parse_biz(payload: &[u8]) -> Result<BizPacket, TmpErr> {
    if payload.len() < 20 {
        return Err(TmpErr::Protocol(format!(
            "business answer too short ({} bytes)",
            payload.len()
        )));
    }
    let be16 = |i: usize| u16::from_be_bytes([payload[i], payload[i + 1]]);
    let be32 =
        |i: usize| u32::from_be_bytes([payload[i], payload[i + 1], payload[i + 2], payload[i + 3]]);
    // business v2 header, 20 bytes:
    // [1][2][opcode u16][ptype][err][txid u16][crc u32][total u32][offset u32]
    Ok(BizPacket {
        ptype: payload[4],
        err: payload[5],
        txid: be16(6),
        total: be32(12) as usize,
        body: payload[20..].to_vec(),
    })
}

/// CRC-32 (zlib/IEEE, reflected) — the same function python's
/// `zlib.crc32` computes.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn sha1_hex(data: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(data);
    let out = h.finalize();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// `'…'` for /bin/sh, with embedded quotes escaped.
fn shell_single_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        if c == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

/// Dropbear regenerates its host key when the unit reboots. Ignore it for
/// this connection only, and do not write the rotating key into known_hosts.
fn ssh_host_key_bypass() -> [&'static str; 6] {
    [
        "-o",
        "StrictHostKeyChecking=no",
        "-o",
        "UserKnownHostsFile=/dev/null",
        "-o",
        "GlobalKnownHostsFile=/dev/null",
    ]
}

fn classify_exit(status: &std::process::ExitStatus, stderr: &str) -> TmpErr {
    let s = stderr.to_lowercase();
    if s.contains("permission denied") || s.contains("authentications that can continue") {
        TmpErr::Auth(
            "wrong TP-Link account email or password (the unit allows limited attempts)".into(),
        )
    } else if s.contains("connection refused") {
        TmpErr::Tunnel("the unit refused the SSH connection on port 20001".into())
    } else if s.contains("timed out") || s.contains("timeout") {
        TmpErr::Tunnel("the unit did not answer in time".into())
    } else if s.contains("host key verification failed") {
        TmpErr::Tunnel(
            "the unit's SSH key changed since the first connect (check known_hosts)".into(),
        )
    } else if s.contains("could not resolve hostname") {
        TmpErr::Tunnel(format!("bad address: {}", stderr.trim()))
    } else {
        TmpErr::Tunnel(format!("ssh exited {status}: {}", stderr.trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssh_ignores_a_regenerated_host_key() {
        let opts = ssh_host_key_bypass();
        assert!(opts.contains(&"StrictHostKeyChecking=no"));
        assert!(opts.contains(&"UserKnownHostsFile=/dev/null"));
        assert!(opts.contains(&"GlobalKnownHostsFile=/dev/null"));
        assert!(!opts.iter().any(|opt| opt.contains("accept-new")));
    }

    #[test]
    fn crc32_matches_zlib() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn tmp5_header_layout() {
        // 5 bytes payload: 16-byte header, len=5, seq=1, crc written back.
        let pkt = tmp5(b"hello", 1);
        assert_eq!(pkt.len(), 21);
        assert_eq!(&pkt[0..4], &[1, 1, 5, 0]);
        assert_eq!(u16::from_be_bytes([pkt[4], pkt[5]]), 5);
        assert_eq!(&pkt[8..12], &1u32.to_be_bytes());
        // crc field is no longer the placeholder
        assert_ne!(&pkt[12..16], &CRC_PLACEHOLDER.to_be_bytes());
        // recompute over the packet with the field zeroed placeholder-wise
        let mut copy = pkt.clone();
        copy[12..16].copy_from_slice(&CRC_PLACEHOLDER.to_be_bytes());
        assert_eq!(
            crc32(&copy),
            u32::from_be_bytes([pkt[12], pkt[13], pkt[14], pkt[15]])
        );
    }

    #[test]
    fn biz_header_layout() {
        // request for opcode 0x4028, ptype 2, body "{}", txid 7
        let pkt = biz(0x4028, PT_PUSH, b"{}", 7, 0);
        assert_eq!(pkt.len(), 22);
        assert_eq!(&pkt[0..2], &[1, 2]);
        assert_eq!(u16::from_be_bytes([pkt[2], pkt[3]]), 0x4028);
        assert_eq!(pkt[4], PT_PUSH); // ptype
        assert_eq!(pkt[5], 0); // err
        assert_eq!(u16::from_be_bytes([pkt[6], pkt[7]]), 7); // txid
        assert_eq!(
            u32::from_be_bytes([pkt[8], pkt[9], pkt[10], pkt[11]]),
            crc32(b"{}")
        );
        assert_eq!(u32::from_be_bytes([pkt[12], pkt[13], pkt[14], pkt[15]]), 2); // total
        assert_eq!(u32::from_be_bytes([pkt[16], pkt[17], pkt[18], pkt[19]]), 0); // offset
        assert_eq!(&pkt[20..], b"{}");
        // and the parser reads it back
        let p = parse_biz(&pkt).unwrap();
        assert_eq!((p.ptype, p.err, p.txid, p.total), (PT_PUSH, 0, 7, 2));
        assert_eq!(p.body, b"{}".to_vec());
    }

    #[test]
    fn alloc_username_is_sha1_of_email() {
        assert_eq!(
            sha1_hex(b"me@example.com"),
            // sha1("me@example.com"), per shasum
            "7197f75b9213873c4679bfcb982a00943fc0ffb3"
        );
    }

    #[test]
    fn dead_host_fails_as_tunnel_error_and_cleans_up() {
        // Nothing serves SSH on this loopback port, so the tunnel must be
        // refused quickly, reported as a Tunnel error (never an Auth one),
        // and the ask-pass helper must be removed again.
        // This never touches the real unit or any account.
        let before: Vec<_> = std::fs::read_dir(std::env::temp_dir())
            .map(|d| d.filter_map(|e| e.ok()).collect())
            .unwrap_or_default();
        match TmpClient::connect("127.0.0.1", "nobody@example.com", "not-a-real-password") {
            Err(TmpErr::Tunnel(_)) => {}
            Err(e) => panic!("expected a Tunnel error, got: {e:?}"),
            Ok(_) => panic!("unexpected success against a dead port"),
        }
        let after: Vec<_> = std::fs::read_dir(std::env::temp_dir())
            .map(|d| d.filter_map(|e| e.ok()).collect())
            .unwrap_or_default();
        let new_files: Vec<_> = after
            .iter()
            .filter(|e| {
                e.file_name().to_string_lossy().starts_with("deco-askpass-")
                    && !before.iter().any(|b| b.file_name() == e.file_name())
            })
            .collect();
        assert!(
            new_files.is_empty(),
            "ask-pass helper leaked: {:?}",
            new_files.iter().map(|e| e.file_name()).collect::<Vec<_>>()
        );
    }
}
