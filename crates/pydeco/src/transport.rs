//! TMP-over-SSH binary transport for local TP-Link Deco routers.
//!
//! Ported from `pydeco` v0.2.0 (`github.com/mthsg/pydeco`, MIT) and hardened
//! for single-attempt OpenSSH authentication:
//!
//! * SSH user = `hex(SHA-1(account email))`, password = TP-Link account
//!   password. Exactly **one** authentication attempt (`NumberOfPasswordPrompts=1`,
//!   `PubkeyAuthentication=no`) so failed auth never burns extra attempts
//!   against the unit's lockout counter.
//! * Opening the SSH local-forward channel (`<host>:20001` → `127.0.0.1:20002`)
//!   **is** the connection — no raw-TCP type-1 CONNECT handshake is sent.
//! * TMP type-5 framing: 16-byte big-endian header
//!   `[1][1][5][0][len u16][0][0][seq u32][crc u32]` + payload; CRC-32 is
//!   computed over the packet with `0x5A6B7C8D` in the CRC slot, then written
//!   back at bytes `12..16`. `seq` starts at 1.
//! * Business v2 framing: 20-byte big-endian header
//!   `[1][2][opcode u16][ptype][err][txid u16][crc u32][total u32][offset u32]`
//!   + JSON body (`ptype`: 2 = request/push, 5 = response, 4 = pull next
//!     fragment; `txid` starts at 0 and wraps at 16 bits).
//! * First request is `ALLOC` (`0x0001`, empty body) → 32-hex session token.
//! * Type-4 packets are keep-alives: echo `[1, 1, 4, 0]` back.

use std::fmt;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};
use sha1::{Digest, Sha1};

use crate::opcodes::{self, OP_ALLOC};

/// Dropbear SSH port on the Deco unit.
pub const SSH_PORT: u16 = 20001;

/// TMP daemon endpoint behind the SSH daemon, addressed from the unit itself.
pub const TMP_DAEMON: (&str, u16) = ("127.0.0.1", 20002);

const CRC_PLACEHOLDER: u32 = 0x5A6B7C8D;
const PT_PUSH: u8 = 2;
const PT_PULL: u8 = 4;
const PT_RESP: u8 = 5;
const MAX_LOG_ENTRIES: usize = 80;

/// One logged protocol call (never contains passwords or raw wire material).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct CallRecord {
    pub when: String,
    pub endpoint: &'static str,
    pub note: String,
    pub ok: bool,
}

/// Errors produced by the Deco TMP transport and client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecoError {
    /// SSH could not reach the unit at all (port closed, timeout, DNS failure).
    Tunnel(String),
    /// The unit refused the TP-Link account (wrong email/password or lockout).
    Auth(String),
    /// The channel closed mid-session (EOF or stream I/O failure).
    Closed(String),
    /// Framing, JSON, or protocol violation.
    Protocol(String),
    /// The Deco answered an application error (`error_code != 0` or biz `err != 0`).
    App { code: i64, message: String },
    /// Requested an opcode name not present in the registry.
    UnknownOpcode(String),
    /// Write refused by the confirmation guard.
    WriteRefused(String),
}

impl DecoError {
    /// Human-readable error message suitable for UI surfaces (never contains secrets).
    pub fn message(&self) -> String {
        self.to_string()
    }

    /// True when the underlying SSH/TMP session is dead and must be re-opened.
    pub fn is_dead(&self) -> bool {
        matches!(self, Self::Closed(_) | Self::Tunnel(_) | Self::Auth(_))
    }
}

impl fmt::Display for DecoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tunnel(e) => write!(f, "could not reach the unit's app channel: {e}"),
            Self::Auth(e) => write!(f, "the unit refused the TP-Link account: {e}"),
            Self::Closed(e) => write!(f, "app channel closed: {e}"),
            Self::Protocol(e) => write!(f, "app-channel protocol error: {e}"),
            Self::App { code, message } => {
                if message.is_empty() {
                    write!(f, "the Deco answered error {code}")
                } else {
                    write!(f, "the Deco answered error {code}: {message}")
                }
            }
            Self::UnknownOpcode(name) => write!(f, "unknown opcode: {name}"),
            Self::WriteRefused(reason) => write!(f, "{reason}"),
        }
    }
}

impl std::error::Error for DecoError {}

/// RAII guard that unconditionally removes the temporary `0o700` SSH ask-pass
/// helper script when dropped, guaranteeing cleanup on every exit/error path.
struct AskpassGuard(PathBuf);

impl Drop for AskpassGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Low-level live TMP session: an OpenSSH child owning the `-L` tunnel, plus
/// the framed TCP stream through it. Never stores the account password.
pub struct DecoTransport {
    host: String,
    token: String,
    stream: TcpStream,
    child: Option<Child>,
    seq: u32,
    txid: u16,
    pub log: Vec<CallRecord>,
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Compact log timestamp (`"Today H:MM"`) using `std::time` with no external crates.
pub fn local_time_label() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    let h = ((secs / 3600.0) % 24.0) as f32;
    format!("Today {:.0}:{:02}", h.floor(), (h.fract() * 60.0).floor())
}

impl DecoTransport {
    /// Open the SSH tunnel with the TP-Link account and allocate the TMP
    /// session token (`ALLOC` `0x0001`). Makes exactly one SSH auth attempt.
    pub fn connect(host: &str, email: &str, password: &str) -> Result<Self, DecoError> {
        let user = sha1_hex(email.trim().as_bytes());
        let host = host
            .trim()
            .trim_start_matches("http://")
            .trim_start_matches("https://")
            .trim_end_matches('/')
            .to_string();

        // Reserve a local loopback port for the SSH -L forward.
        let port = {
            let l = TcpListener::bind(SocketAddr::new(IpAddr::from([127, 0, 0, 1]), 0))
                .map_err(|e| DecoError::Tunnel(format!("no local port: {e}")))?;
            l.local_addr()
                .map_err(|e| DecoError::Tunnel(format!("no local port: {e}")))?
                .port()
        };

        // The 0o700 ask-pass helper hands the password to ssh exactly once;
        // AskpassGuard deletes it automatically on every exit/error path.
        let askpass =
            std::env::temp_dir().join(format!("deco-askpass-{}-{port}.sh", std::process::id()));
        let askpass_guard = AskpassGuard(askpass.clone());
        let askpass_script = format!(
            "#!/bin/sh\nprintf '%s\\n' {}\n",
            shell_single_quote(password)
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let mut f = std::fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o700)
                .open(&askpass)
                .map_err(|e| DecoError::Tunnel(format!("ask-pass helper: {e}")))?;
            f.write_all(askpass_script.as_bytes())
                .map_err(|e| DecoError::Tunnel(format!("ask-pass helper: {e}")))?;
        }
        #[cfg(not(unix))]
        {
            std::fs::write(&askpass, askpass_script)
                .map_err(|e| DecoError::Tunnel(format!("ask-pass helper: {e}")))?;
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
            .map_err(|e| DecoError::Tunnel(format!("could not start ssh: {e}")))?;

        // Wait for the local forward to accept TCP = authentication succeeded.
        let deadline = Instant::now() + Duration::from_secs(15);
        let stream = loop {
            match child.try_wait() {
                Ok(Some(status)) => {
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
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(DecoError::Tunnel(format!("ssh status: {e}")));
                }
            }
            let addr = SocketAddr::new(IpAddr::from([127, 0, 0, 1]), port);
            if let Ok(s) = TcpStream::connect_timeout(&addr, Duration::from_millis(400)) {
                break s;
            }
            if Instant::now() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err(DecoError::Tunnel(
                    "the unit did not answer on port 20001 (is this a Deco, and is the app channel enabled?)".into(),
                ));
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        // Delete ask-pass helper immediately now that the tunnel is established.
        drop(askpass_guard);

        Self::init_session(host, stream, Some(child))
    }

    fn init_session(
        host: String,
        stream: TcpStream,
        child: Option<Child>,
    ) -> Result<Self, DecoError> {
        let mut transport = Self {
            host,
            token: String::new(),
            stream,
            child,
            seq: 1,
            txid: 0,
            log: Vec::new(),
        };

        transport
            .stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .map_err(|e| DecoError::Protocol(e.to_string()))?;
        transport
            .stream
            .set_write_timeout(Some(Duration::from_secs(10)))
            .map_err(|e| DecoError::Protocol(e.to_string()))?;

        // Opening the channel IS the connection; one ALLOC returns the 32-hex token.
        let raw_token = transport.request(OP_ALLOC, None)?;
        let token = String::from_utf8_lossy(&raw_token).trim().to_string();
        if token.len() != 32 || !token.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(DecoError::Protocol(format!(
                "unexpected ALLOC answer ({} bytes, not a 32-hex token)",
                token.len()
            )));
        }
        transport.token = token;
        transport.record_log("tmp ALLOC 0x0001", "ok — session allocated", true);
        Ok(transport)
    }

    #[cfg(test)]
    pub(crate) fn connect_stream_for_test(
        host: impl Into<String>,
        stream: TcpStream,
    ) -> Result<Self, DecoError> {
        Self::init_session(host.into(), stream, None)
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn log(&self) -> &[CallRecord] {
        &self.log
    }

    pub fn take_log(&mut self) -> Vec<CallRecord> {
        std::mem::take(&mut self.log)
    }

    pub fn record_log(&mut self, endpoint: &'static str, note: impl Into<String>, ok: bool) {
        self.log.push(CallRecord {
            when: local_time_label(),
            endpoint,
            note: note.into(),
            ok,
        });
        if self.log.len() > MAX_LOG_ENTRIES {
            let drop_count = self.log.len() - MAX_LOG_ENTRIES;
            self.log.drain(0..drop_count);
        }
    }

    /// Execute one JSON request, unwrap `error_code` / `result`, and record it
    /// in `self.log` using the registry name (or `"raw"` if unknown).
    pub fn call(&mut self, opcode: u16, params: Option<Value>) -> Result<Value, DecoError> {
        let label = opcodes::name_by_code(opcode).unwrap_or("raw");
        self.call_with_label(opcode, label, params)
    }

    /// Execute one JSON request, unwrap `error_code` / `result`, and record it
    /// in `self.log` under the caller-supplied static label.
    pub fn call_with_label(
        &mut self,
        opcode: u16,
        label: &'static str,
        params: Option<Value>,
    ) -> Result<Value, DecoError> {
        match self.call_unlogged(opcode, params) {
            Ok(v) => {
                self.record_log(label, "ok", true);
                Ok(v)
            }
            Err(e) => {
                self.record_log(label, e.message(), false);
                Err(e)
            }
        }
    }

    fn call_unlogged(&mut self, opcode: u16, params: Option<Value>) -> Result<Value, DecoError> {
        let raw = self.request(opcode, params)?;
        if raw.is_empty() {
            return Ok(Value::Null);
        }
        let doc: Value = serde_json::from_slice(&raw)
            .map_err(|e| DecoError::Protocol(format!("bad JSON answer: {e}")))?;
        let ec = doc.get("error_code").and_then(Value::as_i64).unwrap_or(0);
        if ec != 0 {
            let message = doc
                .get("msg")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            return Err(DecoError::App { code: ec, message });
        }
        Ok(doc.get("result").cloned().unwrap_or(doc))
    }

    /// Send one TMP/business-v2 request and reassemble its (possibly fragmented)
    /// raw response body.
    pub fn request(&mut self, opcode: u16, params: Option<Value>) -> Result<Vec<u8>, DecoError> {
        let tx = self.txid;
        self.txid = self.txid.wrapping_add(1);

        let body: Vec<u8> = if opcode == OP_ALLOC {
            Vec::new()
        } else {
            let mut payload = json!({ "config_version": now_ms() as u64 });
            if let Some(p) = params {
                payload["params"] = p;
            }
            serde_json::to_vec(&payload)
                .map_err(|e| DecoError::Protocol(format!("serialize: {e}")))?
        };

        let packet = tmp5(&biz(opcode, PT_PUSH, &body, tx, 0), self.seq);
        self.seq = self.seq.wrapping_add(1);
        self.stream
            .write_all(&packet)
            .map_err(|e| DecoError::Closed(format!("send: {e}")))?;

        let mut data: Vec<u8> = Vec::new();
        loop {
            let payload = self.read_tmp5()?;
            let p = parse_biz(&payload)?;
            if p.txid != tx {
                // Response for another transaction (e.g. an unsolicited push): skip.
                continue;
            }
            if p.err != 0 {
                return Err(DecoError::App {
                    code: p.err as i64,
                    message: String::new(),
                });
            }
            if p.ptype != PT_RESP {
                return Err(DecoError::Protocol(format!(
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
            self.seq = self.seq.wrapping_add(1);
            self.stream
                .write_all(&pull)
                .map_err(|e| DecoError::Closed(format!("send pull: {e}")))?;
        }
        Ok(data)
    }

    /// Read the next TMP type-5 payload; echoes type-4 keep-alives and skips
    /// stray type-2 ACKs.
    fn read_tmp5(&mut self) -> Result<Vec<u8>, DecoError> {
        loop {
            let head = self.read_n(4)?;
            match head[2] {
                4 => {
                    // Keep-alive: echo back, then wait for the real answer.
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
                    // Stray 4-byte connection ACK ([1, 1, 2, 0]): ignore, matching pydeco.
                }
                t => {
                    return Err(DecoError::Protocol(format!(
                        "unexpected TMP packet type {t}"
                    )))
                }
            }
        }
    }

    fn read_n(&mut self, n: usize) -> Result<Vec<u8>, DecoError> {
        let mut buf = vec![0u8; n];
        let mut got = 0;
        while got < n {
            match self.stream.read(&mut buf[got..]) {
                Ok(0) => {
                    return Err(DecoError::Closed(format!(
                        "the app channel closed (received {got}/{n} bytes)"
                    )))
                }
                Ok(k) => got += k,
                Err(e) => return Err(DecoError::Closed(format!("read: {e}"))),
            }
        }
        Ok(buf)
    }

    /// Terminate and reap the underlying `ssh` child process.
    pub fn close(&mut self) {
        if let Some(child) = self.child.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for DecoTransport {
    fn drop(&mut self) {
        self.close();
    }
}

// ---- framing ---------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
struct BizPacket {
    opcode: u16,
    ptype: u8,
    err: u8,
    txid: u16,
    total: usize,
    body: Vec<u8>,
}

/// TMP type-5 packet: 16-byte big-endian header + payload, with IEEE CRC-32
/// computed over the placeholder (`0x5A6B7C8D`) and written back at `12..16`.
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

/// Business v2 header (20 bytes, big-endian) + body.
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

fn parse_biz(payload: &[u8]) -> Result<BizPacket, DecoError> {
    if payload.len() < 20 {
        return Err(DecoError::Protocol(format!(
            "business answer too short ({} bytes)",
            payload.len()
        )));
    }
    let be16 = |i: usize| u16::from_be_bytes([payload[i], payload[i + 1]]);
    let be32 =
        |i: usize| u32::from_be_bytes([payload[i], payload[i + 1], payload[i + 2], payload[i + 3]]);
    // Business v2 header, 20 bytes:
    // [1][2][opcode u16][ptype][err][txid u16][crc u32][total u32][offset u32]
    Ok(BizPacket {
        opcode: be16(2),
        ptype: payload[4],
        err: payload[5],
        txid: be16(6),
        total: be32(12) as usize,
        body: payload[20..].to_vec(),
    })
}

/// CRC-32 (zlib/IEEE, reflected) — identical to Python's `zlib.crc32`.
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

/// `'…'` quoting for `/bin/sh`, escaping embedded single quotes.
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

/// Dropbear regenerates its host key when the unit reboots. Ignore it for this
/// connection only, and never consult or write `known_hosts`.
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

fn classify_exit(status: &std::process::ExitStatus, stderr: &str) -> DecoError {
    let s = stderr.to_lowercase();
    if s.contains("permission denied") || s.contains("authentications that can continue") {
        DecoError::Auth(
            "wrong TP-Link account email or password (the unit allows limited attempts)".into(),
        )
    } else if s.contains("connection refused") {
        DecoError::Tunnel("the unit refused the SSH connection on port 20001".into())
    } else if s.contains("timed out") || s.contains("timeout") {
        DecoError::Tunnel("the unit did not answer in time".into())
    } else if s.contains("host key verification failed") {
        DecoError::Tunnel(
            "the unit's SSH key changed since the first connect (check known_hosts)".into(),
        )
    } else if s.contains("could not resolve hostname") {
        DecoError::Tunnel(format!("bad address: {}", stderr.trim()))
    } else {
        DecoError::Tunnel(format!("ssh exited {status}: {}", stderr.trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- pydeco/tests/test_framing.py (4 tests) ----------------------------

    #[test]
    fn alloc_byte_identical_to_app() {
        // Exact ALLOC packet captured from the official Deco app (CRC 0x50384E94).
        let b = biz(0x0001, PT_PUSH, b"", 0, 0);
        let pkt = tmp5(&b, 1);
        let captured: [u8; 36] = [
            1, 1, 5, 0, 0, 20, 0, 0, 0, 0, 0, 1, 0x50, 0x38, 0x4E, 0x94, 1, 2, 0, 1, 2, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        assert_eq!(pkt, captured);
    }

    #[test]
    fn biz_header_layout_matches_pydeco() {
        let body = br#"{"enable":false}"#;
        let b = biz(0x424B, PT_PUSH, body, 5, 0);
        assert_eq!(b[0], 1);
        assert_eq!(b[1], 2);
        assert_eq!(u16::from_be_bytes([b[2], b[3]]), 0x424B);
        assert_eq!(b[4], 2);
        assert_eq!(b[5], 0);
        assert_eq!(u16::from_be_bytes([b[6], b[7]]), 5);
        assert_eq!(
            u32::from_be_bytes([b[12], b[13], b[14], b[15]]),
            body.len() as u32
        );
        assert_eq!(u32::from_be_bytes([b[16], b[17], b[18], b[19]]), 0);
        assert_eq!(&b[20..], body);
    }

    #[test]
    fn parse_roundtrip() {
        let body = br#"{"result":{"enable":true},"error_code":0}"#;
        let b = biz(0x424A, PT_RESP, body, 7, 0);
        let p = parse_biz(&b).unwrap();
        assert_eq!(p.opcode, 0x424A);
        assert_eq!(p.ptype, 5);
        assert_eq!(p.txid, 7);
        assert_eq!(p.body, body);
    }

    #[test]
    fn tmp5_crc_depends_on_payload() {
        let a = tmp5(&[0x01, 0x02], 1);
        let b = tmp5(&[0x01, 0x03], 1);
        assert_ne!(&a[12..16], &b[12..16]);
    }

    // ---- existing app/src/tmp.rs tests (6 tests) ---------------------------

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
        let pkt = tmp5(b"hello", 1);
        assert_eq!(pkt.len(), 21);
        assert_eq!(&pkt[0..4], &[1, 1, 5, 0]);
        assert_eq!(u16::from_be_bytes([pkt[4], pkt[5]]), 5);
        assert_eq!(&pkt[8..12], &1u32.to_be_bytes());
        assert_ne!(&pkt[12..16], &CRC_PLACEHOLDER.to_be_bytes());
        let mut copy = pkt.clone();
        copy[12..16].copy_from_slice(&CRC_PLACEHOLDER.to_be_bytes());
        assert_eq!(
            crc32(&copy),
            u32::from_be_bytes([pkt[12], pkt[13], pkt[14], pkt[15]])
        );
    }

    #[test]
    fn biz_header_layout() {
        let pkt = biz(0x4028, PT_PUSH, b"{}", 7, 0);
        assert_eq!(pkt.len(), 22);
        assert_eq!(&pkt[0..2], &[1, 2]);
        assert_eq!(u16::from_be_bytes([pkt[2], pkt[3]]), 0x4028);
        assert_eq!(pkt[4], PT_PUSH);
        assert_eq!(pkt[5], 0);
        assert_eq!(u16::from_be_bytes([pkt[6], pkt[7]]), 7);
        assert_eq!(
            u32::from_be_bytes([pkt[8], pkt[9], pkt[10], pkt[11]]),
            crc32(b"{}")
        );
        assert_eq!(u32::from_be_bytes([pkt[12], pkt[13], pkt[14], pkt[15]]), 2);
        assert_eq!(u32::from_be_bytes([pkt[16], pkt[17], pkt[18], pkt[19]]), 0);
        assert_eq!(&pkt[20..], b"{}");
        let p = parse_biz(&pkt).unwrap();
        assert_eq!((p.ptype, p.err, p.txid, p.total), (PT_PUSH, 0, 7, 2));
        assert_eq!(p.body, b"{}".to_vec());
    }

    #[test]
    fn alloc_username_is_sha1_of_email() {
        assert_eq!(
            sha1_hex(b"me@example.com"),
            "7197f75b9213873c4679bfcb982a00943fc0ffb3"
        );
    }

    #[test]
    fn dead_host_fails_as_tunnel_error_and_cleans_up() {
        let before: Vec<_> = std::fs::read_dir(std::env::temp_dir())
            .map(|d| d.filter_map(|e| e.ok()).collect())
            .unwrap_or_default();
        match DecoTransport::connect("127.0.0.1", "nobody@example.com", "not-a-real-password") {
            Err(DecoError::Tunnel(_)) => {}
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

    #[test]
    fn error_is_dead_classifies_variants() {
        assert!(DecoError::Closed("eof".into()).is_dead());
        assert!(DecoError::Tunnel("refused".into()).is_dead());
        assert!(DecoError::Auth("denied".into()).is_dead());
        assert!(!DecoError::Protocol("bad json".into()).is_dead());
        assert!(!DecoError::App {
            code: -1,
            message: String::new()
        }
        .is_dead());
        assert!(!DecoError::UnknownOpcode("nope".into()).is_dead());
        assert!(!DecoError::WriteRefused("confirm".into()).is_dead());
    }

    #[test]
    fn shell_single_quote_escapes_metacharacters() {
        assert_eq!(shell_single_quote(""), "''");
        assert_eq!(shell_single_quote("plain123"), "'plain123'");
        assert_eq!(shell_single_quote("p'ass"), "'p'\\''ass'");
        assert_eq!(
            shell_single_quote("$HOME `id` \"a b\" \\n"),
            "'$HOME `id` \"a b\" \\n'"
        );
    }

    #[test]
    fn e2e_loopback_session_handles_alloc_keepalive_push_fragments_errors_and_eof() {
        use crate::client::DecoClient;

        fn read_exact_vec(stream: &mut TcpStream, n: usize) -> Vec<u8> {
            let mut buf = vec![0u8; n];
            stream.read_exact(&mut buf).expect("server read_exact");
            buf
        }

        fn read_client_tmp5(stream: &mut TcpStream) -> BizPacket {
            let hdr = read_exact_vec(stream, 16);
            assert_eq!(&hdr[0..4], &[1, 1, 5, 0]);
            let len = u16::from_be_bytes([hdr[4], hdr[5]]) as usize;
            let payload = read_exact_vec(stream, len);
            let mut for_crc = Vec::with_capacity(16 + len);
            for_crc.extend_from_slice(&hdr[0..12]);
            for_crc.extend_from_slice(&CRC_PLACEHOLDER.to_be_bytes());
            for_crc.extend_from_slice(&payload);
            let got_crc = u32::from_be_bytes([hdr[12], hdr[13], hdr[14], hdr[15]]);
            assert_eq!(got_crc, crc32(&for_crc), "client TMP5 CRC mismatch");
            parse_biz(&payload).expect("valid client biz packet")
        }

        fn biz_fragment(
            opcode: u16,
            ptype: u8,
            body: &[u8],
            txid: u16,
            total: usize,
            offset: usize,
        ) -> Vec<u8> {
            let crc = if body.is_empty() { 0 } else { crc32(body) };
            let mut pkt = Vec::with_capacity(20 + body.len());
            pkt.extend_from_slice(&[1, 2]);
            pkt.extend_from_slice(&opcode.to_be_bytes());
            pkt.push(ptype);
            pkt.push(0);
            pkt.extend_from_slice(&txid.to_be_bytes());
            pkt.extend_from_slice(&crc.to_be_bytes());
            pkt.extend_from_slice(&(total as u32).to_be_bytes());
            pkt.extend_from_slice(&(offset as u32).to_be_bytes());
            pkt.extend_from_slice(body);
            pkt
        }

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");

        let server = std::thread::spawn(move || {
            let (mut srv, _) = listener.accept().expect("accept");
            srv.set_read_timeout(Some(Duration::from_secs(5))).unwrap();

            // 1. ALLOC (0x0001) -> return 32-hex session token.
            let alloc = read_client_tmp5(&mut srv);
            assert_eq!(alloc.opcode, OP_ALLOC);
            assert_eq!(alloc.ptype, PT_PUSH);
            assert!(alloc.body.is_empty());
            let token = b"0123456789abcdef0123456789abcdef";
            srv.write_all(&tmp5(&biz(OP_ALLOC, PT_RESP, token, alloc.txid, 0), 1))
                .unwrap();

            // 2. device_list (0x400F): interleave keep-alive (type 4), stray ACK (type 2),
            //    unsolicited client_notify push (0x4015), then 2-fragment response.
            let req = read_client_tmp5(&mut srv);
            assert_eq!(req.opcode, opcodes::op::DEVICE_LIST);
            assert_eq!(req.ptype, PT_PUSH);

            // Send keep-alive and verify client echoes [1, 1, 4, 0] back.
            srv.write_all(&[1, 1, 4, 0]).unwrap();
            assert_eq!(read_exact_vec(&mut srv, 4), vec![1, 1, 4, 0]);

            // Send stray type-2 ACK + unsolicited async client_notify push (different txid).
            srv.write_all(&[1, 1, 2, 0]).unwrap();
            let push_body = br#"{"mac":"AA:BB:CC:DD:EE:FF"}"#;
            srv.write_all(&tmp5(&biz(0x4015, PT_RESP, push_body, 999, 0), 2))
                .unwrap();

            // Send fragmented JSON response in 2 chunks.
            let full =
                br#"{"error_code":0,"result":{"device_list":[{"mac":"AA:BB","role":"master"}]}}"#;
            let split = 28;
            srv.write_all(&tmp5(
                &biz_fragment(
                    opcodes::op::DEVICE_LIST,
                    PT_RESP,
                    &full[..split],
                    req.txid,
                    full.len(),
                    0,
                ),
                3,
            ))
            .unwrap();

            // Verify client sends PT_PULL for remaining bytes at exact offset.
            let pull = read_client_tmp5(&mut srv);
            assert_eq!(pull.opcode, opcodes::op::DEVICE_LIST);
            assert_eq!(pull.ptype, PT_PULL);
            assert_eq!(pull.txid, req.txid);
            srv.write_all(&tmp5(
                &biz_fragment(
                    opcodes::op::DEVICE_LIST,
                    PT_RESP,
                    &full[split..],
                    req.txid,
                    full.len(),
                    split,
                ),
                4,
            ))
            .unwrap();

            // 3. speedtest (0x4010) -> return non-zero application error_code.
            let req2 = read_client_tmp5(&mut srv);
            assert_eq!(req2.opcode, opcodes::op::SPEEDTEST);
            let err_body = br#"{"error_code":-1001,"msg":"busy"}"#;
            srv.write_all(&tmp5(
                &biz(opcodes::op::SPEEDTEST, PT_RESP, err_body, req2.txid, 0),
                5,
            ))
            .unwrap();

            // 4. Next call -> drop connection immediately to test EOF handling.
            let _req3 = read_client_tmp5(&mut srv);
            drop(srv);
        });

        let stream = TcpStream::connect(addr).expect("connect loopback");
        let transport = DecoTransport::connect_stream_for_test("127.0.0.1", stream)
            .expect("ALLOC over loopback");
        let mut client = DecoClient::from_transport_for_test(transport);
        assert_eq!(client.token(), "0123456789abcdef0123456789abcdef");

        let devices = client.get_devices().expect("reassembled device_list");
        assert_eq!(devices["device_list"][0]["mac"], "AA:BB");
        assert_eq!(devices["device_list"][0]["role"], "master");

        let app_err = client.get("speedtest", None).unwrap_err();
        assert!(!app_err.is_dead(), "app error must not kill session");
        assert_eq!(
            app_err,
            DecoError::App {
                code: -1001,
                message: "busy".into()
            }
        );

        let eof_err = client.get_clients(None).unwrap_err();
        assert!(eof_err.is_dead(), "EOF must mark session dead");
        assert!(matches!(eof_err, DecoError::Closed(_)));

        // Verify audit log captured ALLOC + 3 calls cleanly.
        assert_eq!(client.log().len(), 4);
        assert!(client.log()[0].ok);
        assert!(client.log()[1].ok);
        assert!(!client.log()[2].ok);
        assert!(!client.log()[3].ok);

        server.join().expect("server thread cleanly finished");
    }
}
