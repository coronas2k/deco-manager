//! The real local API of the Deco unit — one of the two channels the
//! desktop app speaks, with no stand-in data.
//!
//! The iPhone app talks to the unit over its private TMP stream; that
//! channel is now reimplemented too (see `tmp.rs`, following the
//! open-source pydeco-tmp mapping, reached through the unit's SSH
//! daemon with the TP-Link account). This module is the unit's other
//! interface: the **local web-management API** over plain HTTP — the
//! same API its built-in web page (`/webpages/index.html`) uses, which
//! serves the unit list, clients, internet/WAN state, radios and
//! reboot. It was reverse-engineered from the unit's own front-end
//! (`js/libs/encrypt.js`, `js/libs/tpEncrypt.js`,
//! `modules/login/localLogin/controllers.js`) and verified against the
//! live unit:
//!
//! 1. `POST /cgi-bin/luci/;stok=/login?form=keys` `{"operation":"read"}` →
//!    `result.password = [RSA modulus, exponent]` (password key).
//! 2. `POST /cgi-bin/luci/;stok=/login?form=auth` `{"operation":"read"}` →
//!    `result.key = [modulus, exponent]`, `result.seq` (sign key + counter).
//! 3. The admin password is RSA-encrypted (PKCS#1 v1.5, hex, lowercase) with
//!    the *password* key; the app generates a random 16-digit AES key+iv,
//!    hashes `MD5("admin" + password)`, and posts
//!    `POST /cgi-bin/luci/;stok=/login?form=login`
//!    `{"sign":…,"data":…}` where `data` is AES-128-CBC-PKCS7 of
//!    `{"params":{"password":<rsa>},"operation":"login"}` and `sign` is
//!    RSA of `k=<key>&i=<iv>&h=<hash>&s=<seq+len(data)>` (split at 53 chars)
//!    with the *sign* key. The response decrypts to `{stok: "…"}`.
//! 4. Every further call is `POST /cgi-bin/luci/;stok=<stok>/<path>?form=<f>`
//!    with `{"sign","data"}` over `{"operation":…,"params":…}`, response
//!    `{"data":…}` decrypting to `{result:…, error_code: 0}`.
//!
//! Wrong password: `-5002` with `failureCount`/`attemptsAllowed`; too many
//! failures: `-5003` (lockout), from the unit's localLogin controller.

use base64::Engine;
use rsa::pkcs1v15::Pkcs1v15Encrypt;
use rsa::traits::PublicKeyParts;
use rsa::BigUint;
use serde_json::{json, Value};

/// One logged API call for the Services page.
#[derive(Clone, Debug)]
pub struct CallRecord {
    pub when: String,
    pub endpoint: &'static str,
    pub note: String,
    pub ok: bool,
}

/// Login/session failures surfaced to the UI, mirroring the unit's
/// error codes (`localLogin/controllers.js` loginFailDealer).
#[derive(Clone, Debug)]
pub enum ApiErr {
    /// Could not reach the unit at all.
    Network(String),
    /// The unit answered but the request failed (error_code != 0).
    /// (code, human explanation).
    Server(i64, String),
    /// The answer could not be parsed / decrypted.
    Protocol(String),
}

impl ApiErr {
    pub fn message(&self) -> String {
        match self {
            Self::Network(e) => format!("network error: {e}"),
            Self::Server(code, msg) => {
                if msg.is_empty() {
                    format!("server error {code}")
                } else {
                    msg.clone()
                }
            }
            Self::Protocol(e) => format!("protocol error: {e}"),
        }
    }
}

/// Result of the login handshake.
#[derive(Clone, Debug)]
pub enum LoginOutcome {
    /// Login succeeded; the session token arrived.
    Ok { stok: String },
    /// Wrong password (-5002). Attempts left before the lockout.
    WrongPassword {
        failure_count: i64,
        attempts_allowed: i64,
    },
    /// Too many failed attempts (-5003); the web login is locked.
    Locked,
    /// Rejected for another reason (e.g. -5007).
    Rejected(i64, String),
}

pub struct DecoClient {
    /// Base URL, e.g. `http://192.168.15.165`.
    pub base: String,
    pub http: ureq::Agent,
    /// Live session after a successful login.
    pub session: Option<Session>,
    /// `Set-Cookie` pairs retained for LuCI (when the unit sends them).
    cookie_jar: Option<String>,
    /// Call log (bounded).
    pub log: Vec<CallRecord>,
    pub calls: u64,
}

/// Everything needed to sign and decrypt session requests, exactly what the
/// unit's web app keeps in its `encryptor` (tpEncrypt.js).
pub struct Session {
    pub stok: String,
    /// Sign RSA key from /login?form=auth.
    sign_key: (BigUint, BigUint),
    /// AES key/iv: 16-character digit strings.
    key: [u8; 16],
    iv: [u8; 16],
    /// MD5("admin" + password), hex.
    hash: String,
    /// Sequence counter from /login?form=auth; every signature uses
    /// Auth `result.seq`; each successful POST adds that request's base64 `data` length.
    seq: u64,
}

/// Seq stored after login: auth counter (login `data` length is not added — live 192.168.15.165).
fn session_seq_after_login(auth_seq: u64) -> u64 {
    auth_seq
}

impl DecoClient {
    pub fn new(host: &str) -> Self {
        let base = if host.starts_with("http") {
            host.trim_end_matches('/').to_string()
        } else {
            format!(
                "http://{}",
                host.trim_start_matches("http://").trim_end_matches('/')
            )
        };
        Self {
            base,
            http: ureq::AgentBuilder::new()
                .timeout_connect(std::time::Duration::from_secs(8))
                .timeout(std::time::Duration::from_secs(12))
                .build(),
            session: None,
            cookie_jar: None,
            log: Vec::new(),
            calls: 0,
        }
    }

    fn absorb_set_cookie(&mut self, resp: &ureq::Response) {
        for name in resp.headers_names() {
            if !name.eq_ignore_ascii_case("set-cookie") {
                continue;
            }
            let Some(v) = resp.header(&name) else {
                continue;
            };
            let pair = v.split(';').next().unwrap_or(v).trim().to_string();
            if pair.is_empty() {
                continue;
            }
            self.cookie_jar = Some(match self.cookie_jar.take() {
                Some(prev) => format!("{prev}; {pair}"),
                None => pair,
            });
        }
    }

    fn with_web_headers(&self, req: ureq::Request) -> ureq::Request {
        let referer = format!("{}/webpages/index.html", self.base);
        let req = req
            .set("Referer", referer.as_str())
            .set("X-Requested-With", "XMLHttpRequest");
        if let Some(ref c) = self.cookie_jar {
            req.set("Cookie", c.as_str())
        } else {
            req
        }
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

    pub fn connected(&self) -> bool {
        self.session.is_some()
    }

    /// POST a plain (unencrypted) request — used by the three login forms.
    fn post_plain(&mut self, path: &str, body: &Value) -> Result<Value, ApiErr> {
        let url = format!("{}/cgi-bin/luci/;stok=/{}", self.base, path);
        let resp = self
            .with_web_headers(self.http.post(&url).set("Content-Type", "application/json"))
            .send_json(body.clone())
            .map_err(|e| ApiErr::Network(err_text(&e)))?;
        self.absorb_set_cookie(&resp);
        let val: Value = resp
            .into_json()
            .map_err(|e| ApiErr::Protocol(format!("bad JSON: {e}")))?;
        Ok(val)
    }

    /// POST an encrypted session request (stok URL + sign/data body),
    /// and decrypt the encrypted answer. The body is form-urlencoded
    /// `sign=…&data=…` — jQuery serializes the {sign,data} object that way,
    /// verified against the live unit (browser walkthrough evidence
    /// ev_169ab4a13f21…).
    fn post_encrypted(&mut self, path: &str, body: &Value) -> Result<Value, ApiErr> {
        let plain =
            serde_json::to_string(body).map_err(|e| ApiErr::Protocol(format!("serialize: {e}")))?;
        let (sign, data, data_len, stok, key, iv) = {
            let session = self
                .session
                .as_ref()
                .ok_or_else(|| ApiErr::Protocol("no session; connect first".into()))?;
            let data = aes_encrypt_b64(plain.as_bytes(), &session.key, &session.iv);
            let data_len = data.len() as u64;
            let sign = session.sign(&data);
            (
                sign,
                data,
                data_len,
                session.stok.clone(),
                session.key,
                session.iv,
            )
        };
        let url = format!("{}/cgi-bin/luci/;stok={}/{}", self.base, stok, path);
        let form = format!("sign={}&data={}", sign, urlencode(&data));
        let resp = self
            .with_web_headers(self.http.post(&url).set("Content-Type", "application/json"))
            .send_string(form.as_str())
            .map_err(|e| ApiErr::Network(err_text(&e)))?;
        self.absorb_set_cookie(&resp);
        let val: Value = resp
            .into_json()
            .map_err(|e| ApiErr::Protocol(format!("bad JSON: {e}")))?;
        let enc = val
            .get("data")
            .and_then(|d| d.as_str())
            .ok_or_else(|| ApiErr::Protocol("answer JSON had no data field".into()))?;
        if enc.is_empty() {
            return Err(ApiErr::Server(
                -2,
                "rejected session (empty data field)".into(),
            ));
        }
        let bytes = aes_decrypt_b64(enc, &key, &iv)
            .map_err(|e| ApiErr::Protocol(format!("decrypt: {e}")))?;
        let inner: Value = serde_json::from_slice(&bytes)
            .map_err(|e| ApiErr::Protocol(format!("decrypted JSON: {e}")))?;
        if let Some(session) = self.session.as_mut() {
            session.bump_after_ciphertext(data_len);
        }
        Ok(inner)
    }

    /// Run one session call: check error_code, return `result` when 0.
    fn call(&mut self, endpoint: &'static str, path: &str, body: Value) -> Result<Value, ApiErr> {
        let inner = match self.post_encrypted(path, &body) {
            Ok(v) => v,
            Err(e) => {
                self.log(endpoint, api_err_log_note(&e), false);
                return Err(e);
            }
        };
        let code = inner
            .get("error_code")
            .and_then(|c| c.as_i64())
            .or_else(|| inner.get("errorcode").and_then(|c| c.as_i64()))
            .unwrap_or(0);
        if code != 0 {
            let msg = explain(code);
            self.log(endpoint, format!("error {code}: {msg}"), false);
            return Err(ApiErr::Server(code, msg));
        }
        self.log(endpoint, "ok", true);
        Ok(inner.get("result").cloned().unwrap_or(Value::Null))
    }

    // ---- login handshake -------------------------------------------------

    /// Step 1: fetch the RSA key the password is encrypted with.
    fn fetch_keys(&mut self) -> Result<(BigUint, BigUint), ApiErr> {
        let v = self.post_plain("login?form=keys", &json!({ "operation": "read" }))?;
        let code = v.get("error_code").and_then(|c| c.as_i64()).unwrap_or(-1);
        if code != 0 {
            self.log("login?form=keys", format!("error {code}"), false);
            return Err(ApiErr::Server(code, explain(code)));
        }
        let pair = v
            .pointer("/result/password")
            .and_then(|p| p.as_array())
            .cloned()
            .ok_or_else(|| ApiErr::Protocol("keys answer missing result.password".into()))?;
        let n = biguint_from_hex(pair[0].as_str().unwrap_or("")).map_err(ApiErr::Protocol)?;
        let e = biguint_from_hex(pair[1].as_str().unwrap_or("")).map_err(ApiErr::Protocol)?;
        self.log("login?form=keys", "ok", true);
        Ok((n, e))
    }

    /// Step 2: fetch the sign key + sequence counter for the AES layer.
    fn fetch_auth(&mut self) -> Result<((BigUint, BigUint), u64), ApiErr> {
        let v = self.post_plain("login?form=auth", &json!({ "operation": "read" }))?;
        let code = v.get("error_code").and_then(|c| c.as_i64()).unwrap_or(-1);
        if code != 0 {
            self.log("login?form=auth", format!("error {code}"), false);
            return Err(ApiErr::Server(code, explain(code)));
        }
        let key = v
            .pointer("/result/key")
            .and_then(|p| p.as_array())
            .cloned()
            .ok_or_else(|| ApiErr::Protocol("auth answer missing result.key".into()))?;
        let n = biguint_from_hex(key[0].as_str().unwrap_or("")).map_err(ApiErr::Protocol)?;
        let e = biguint_from_hex(key[1].as_str().unwrap_or("")).map_err(ApiErr::Protocol)?;
        let seq = v
            .pointer("/result/seq")
            .and_then(|s| s.as_u64())
            .unwrap_or(0);
        self.log("login?form=auth", format!("ok (seq {seq})"), true);
        Ok(((n, e), seq))
    }

    /// Full login: keys → auth → encrypted login → stok session.
    pub fn login(&mut self, password: &str) -> Result<LoginOutcome, ApiErr> {
        let (pwd_n, pwd_e) = self.fetch_keys()?;
        let ((sign_n, sign_e), seq) = self.fetch_auth()?;

        // RSA-encrypt the password with the password key (hex, lowercase —
        // encrypt.js BigInteger.toString(16)).
        let enc_pwd = rsa_encrypt(password.as_bytes(), &pwd_n, &pwd_e).map_err(ApiErr::Protocol)?;

        // Random 16-digit AES key/iv (tpEncrypt.js genKey).
        let key = digit_string();
        let iv = digit_string();
        let hash = md5_hex(format!("admin{password}").as_bytes());

        // Login body: {"params":{"password":<rsa>},"operation":"login"},
        // encrypted with isLogin=true (the signature carries k=/i= too).
        let body = json!({ "params": { "password": enc_pwd }, "operation": "login" });
        let plain = serde_json::to_string(&body).map_err(|e| ApiErr::Protocol(e.to_string()))?;
        let data = aes_encrypt_b64(plain.as_bytes(), &key, &iv);
        let sign = sign_hex(
            &format!(
                "k={}&i={}&h={}&s={}",
                as_str(&key),
                as_str(&iv),
                hash,
                seq + data.len() as u64
            ),
            &sign_n,
            &sign_e,
        );

        let resp = self
            .with_web_headers(
                self.http
                    .post(&format!(
                        "{}/cgi-bin/luci/;stok=/login?form=login",
                        self.base
                    ))
                    .set("Content-Type", "application/json"),
            )
            .send_string(&format!("sign={}&data={}", sign, urlencode(&data)))
            .map_err(|e| ApiErr::Network(err_text(&e)))?;
        self.absorb_set_cookie(&resp);
        let val: Value = resp
            .into_json()
            .map_err(|e| ApiErr::Protocol(format!("bad JSON: {e}")))?;

        let enc = val.get("data").and_then(|d| d.as_str()).unwrap_or("");
        if enc.is_empty() {
            // The unit answers {"data":""} when it cannot process the
            // request at all (same shape as an expired stok).
            self.log(
                "login?form=login",
                "empty answer — handshake rejected",
                false,
            );
            return Err(ApiErr::Protocol(
                "the unit returned an empty answer to the login request".into(),
            ));
        }
        let bytes = aes_decrypt_b64(enc, &key, &iv)
            .map_err(|e| ApiErr::Protocol(format!("decrypt: {e}")))?;
        let inner: Value = serde_json::from_slice(&bytes)
            .map_err(|e| ApiErr::Protocol(format!("decrypted JSON: {e}")))?;
        let code = inner
            .get("error_code")
            .and_then(|c| c.as_i64())
            .or_else(|| inner.get("errorcode").and_then(|c| c.as_i64()))
            .unwrap_or(0);
        let result = inner.get("result").cloned().unwrap_or(Value::Null);
        match code {
            0 => {
                let stok = result
                    .get("stok")
                    .and_then(|s| s.as_str())
                    .or_else(|| inner.get("stok").and_then(|s| s.as_str()))
                    .ok_or_else(|| ApiErr::Protocol("login ok but no stok in the answer".into()))?
                    .to_string();
                self.log("login?form=login", "ok — session opened", true);
                let session_seq = result
                    .get("seq")
                    .and_then(|s| s.as_u64())
                    .or_else(|| inner.get("seq").and_then(|s| s.as_u64()))
                    .unwrap_or_else(|| session_seq_after_login(seq));
                self.session = Some(Session {
                    stok: stok.clone(),
                    sign_key: (sign_n, sign_e),
                    key,
                    iv,
                    hash,
                    seq: session_seq,
                });
                Ok(LoginOutcome::Ok { stok })
            }
            -5002 => {
                let fc = result
                    .get("failureCount")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                let aa = result
                    .get("attemptsAllowed")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                self.log("login?form=login", "wrong password", false);
                Ok(LoginOutcome::WrongPassword {
                    failure_count: fc,
                    attempts_allowed: aa,
                })
            }
            -5003 | -5007 => {
                self.log("login?form=login", format!("locked ({code})"), false);
                Ok(LoginOutcome::Locked)
            }
            other => {
                self.log("login?form=login", format!("rejected ({other})"), false);
                Ok(LoginOutcome::Rejected(other, explain(other)))
            }
        }
    }

    pub fn disconnect(&mut self) {
        self.session = None;
        self.cookie_jar = None;
    }

    // ---- data endpoints (the unit's own web-UI proxies) ------------------

    /// Deco units + mesh topology: /admin/device?form=device_list.
    pub fn device_list(&mut self) -> Result<Value, ApiErr> {
        self.call(
            "admin/device?form=device_list",
            "admin/device?form=device_list",
            json!({ "operation": "read" }),
        )
    }

    /// Connected clients: /admin/client?form=client_list,
    /// params.device_mac "default" or one unit's MAC.
    pub fn client_list(&mut self, device_mac: &str) -> Result<Value, ApiErr> {
        self.call(
            "admin/client?form=client_list",
            "admin/client?form=client_list",
            json!({ "operation": "read", "params": { "device_mac": device_mac } }),
        )
    }

    /// Internet status: /admin/network?form=internet.
    pub fn internet(&mut self) -> Result<Value, ApiErr> {
        self.call(
            "admin/network?form=internet",
            "admin/network?form=internet",
            json!({ "operation": "read" }),
        )
    }

    /// WAN details: /admin/network?form=wan_ipv4.
    pub fn wan_ipv4(&mut self) -> Result<Value, ApiErr> {
        self.call(
            "admin/network?form=wan_ipv4",
            "admin/network?form=wan_ipv4",
            json!({ "operation": "read" }),
        )
    }

    /// CPU / memory: /admin/network?form=performance.
    pub fn performance(&mut self) -> Result<Value, ApiErr> {
        self.call(
            "admin/network?form=performance",
            "admin/network?form=performance",
            json!({ "operation": "read" }),
        )
    }

    /// Wi-Fi radios: /admin/wireless?form=wlan.
    pub fn wlan(&mut self) -> Result<Value, ApiErr> {
        self.call(
            "admin/wireless?form=wlan",
            "admin/wireless?form=wlan",
            json!({ "operation": "read" }),
        )
    }

    /// Router / AP mode: /admin/device?form=mode.
    pub fn mode(&mut self) -> Result<Value, ApiErr> {
        self.call(
            "admin/device?form=mode",
            "admin/device?form=mode",
            json!({ "operation": "read" }),
        )
    }

    /// Network name: /admin/cloud_account?form=get_deviceInfo.
    pub fn device_info(&mut self) -> Result<Value, ApiErr> {
        self.call(
            "admin/cloud_account?form=get_deviceInfo",
            "admin/cloud_account?form=get_deviceInfo",
            json!({ "operation": "read" }),
        )
    }

    /// Reboot one or more units: /admin/device?form=system.
    pub fn reboot(&mut self, mac_list: &[String]) -> Result<Value, ApiErr> {
        let macs: Vec<Value> = mac_list.iter().map(|m| json!({ "mac": m })).collect();
        self.call(
            "admin/device?form=system",
            "admin/device?form=system",
            json!({ "operation": "reboot", "params": { "mac_list": macs } }),
        )
    }
}

/// One Deco unit found on the local network.
///
/// A unit whose app-channel SSH port answered. `ssid` stays empty:
/// the name is only available after the TMP session is open.
#[derive(Clone, Debug)]
pub struct FoundDeco {
    pub ip: String,
    pub ssid: String,
}

/// Scan the local /24 for Deco units by connecting to the app-channel
/// SSH port (20001). No login is attempted and no HTTP request is sent.
pub fn discover_decos() -> Vec<FoundDeco> {
    let sock = match std::net::UdpSocket::bind("0.0.0.0:0") {
        Ok(s) => s,
        Err(_) => return Vec::new(),
    };
    if sock.connect("8.8.8.8:80").is_err() {
        return Vec::new();
    }
    let octets = match sock.local_addr().map(|a| a.ip()) {
        Ok(std::net::IpAddr::V4(v4)) => v4.octets(),
        _ => return Vec::new(),
    };
    let [a, b, c, _] = octets;

    let results: std::sync::Mutex<Vec<FoundDeco>> = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for d in 1u8..=254 {
            let host = format!("{}.{}.{}.{}", a, b, c, d);
            let results = &results;
            scope.spawn(move || {
                let addr = match format!("{host}:{}", crate::tmp::SSH_PORT).parse() {
                    Ok(a) => a,
                    Err(_) => return,
                };
                if std::net::TcpStream::connect_timeout(
                    &addr,
                    std::time::Duration::from_millis(250),
                )
                .is_err()
                {
                    return;
                }
                results.lock().expect("discovery results").push(FoundDeco {
                    ip: host,
                    ssid: String::new(),
                });
            });
        }
    });
    let mut found = results.into_inner().unwrap_or_default();
    sort_found_decos(&mut found);
    found
}

fn sort_found_decos(found: &mut [FoundDeco]) {
    found.sort_by(|x, y| compare_ip_str(&x.ip, &y.ip));
}

fn compare_ip_str(a: &str, b: &str) -> std::cmp::Ordering {
    match (
        a.parse::<std::net::Ipv4Addr>(),
        b.parse::<std::net::Ipv4Addr>(),
    ) {
        (Ok(ip_a), Ok(ip_b)) => ip_a.cmp(&ip_b),
        (Ok(_), Err(_)) => std::cmp::Ordering::Less,
        (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
        (Err(_), Err(_)) => a.cmp(b),
    }
}

impl Session {
    /// Advance the sign counter by the base64 ciphertext length (tpEncrypt.js).
    fn bump_after_ciphertext(&mut self, data_b64_len: u64) {
        self.seq += data_b64_len;
    }

    /// Signature for a session request: RSA("h=<hash>&s=<seq+len>", sign key).
    fn sign(&self, data_b64: &str) -> String {
        let s = format!("h={}&s={}", self.hash, self.seq + data_b64.len() as u64);
        sign_hex(&s, &self.sign_key.0, &self.sign_key.1)
    }

    #[cfg(test)]
    fn sign_plaintext(&self, data_b64: &str) -> String {
        format!("h={}&s={}", self.hash, self.seq + data_b64.len() as u64)
    }

    #[cfg(test)]
    fn for_test(seq: u64) -> Self {
        Self {
            stok: String::new(),
            sign_key: (BigUint::from(1u32), BigUint::from(65537u32)),
            key: *b"0123456789012345",
            iv: *b"9876543210987654",
            hash: "abc".into(),
            seq,
        }
    }
}

/// True when the unit answered `{"data":""}` (rejected signature/session, not idle expiry).
#[allow(dead_code)]
pub(crate) fn is_rejected_empty_data(err: &ApiErr) -> bool {
    matches!(err, ApiErr::Server(-2, _))
}

/// Safe one-line text for the Services request log (no secrets or wire material).
pub(crate) fn api_err_log_note(err: &ApiErr) -> String {
    let raw = err.message();
    sanitize_log_note(&raw)
}

fn sanitize_log_note(s: &str) -> String {
    if s.contains("sign=") || s.contains("data=") {
        return "protocol error".into();
    }
    const MAX: usize = 120;
    if s.len() > MAX {
        format!("{}…", &s[..MAX])
    } else {
        s.to_string()
    }
}

// ---- crypto helpers ------------------------------------------------------

/// Hex string → BigUint (the unit sends the modulus/exponent as hex).
fn biguint_from_hex(hex: &str) -> Result<BigUint, String> {
    let clean: String = hex.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = (0..clean.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&clean[i..(i + 2).min(clean.len())], 16))
        .collect::<Result<Vec<u8>, _>>()
        .map_err(|e| format!("bad hex: {e}"))?;
    Ok(BigUint::from_bytes_be(&bytes))
}

/// RSA PKCS#1 v1.5 (type 2) encryption, output lowercase hex — exactly the
/// unit's `$.su.encrypt` (encrypt.js, b.encrypt → toString(16)).
pub fn rsa_encrypt(msg: &[u8], n: &BigUint, e: &BigUint) -> Result<String, String> {
    let key = rsa::RsaPublicKey::new(n.clone(), e.clone())
        .map_err(|err| format!("bad public key: {err}"))?;
    if msg.len() + 11 > key.size() {
        return Err(format!(
            "message too long for this key ({} > {} bytes)",
            msg.len(),
            key.size() - 11
        ));
    }
    let mut rng = rand_core::OsRng;
    let ct = key
        .encrypt(&mut rng, Pkcs1v15Encrypt, msg)
        .map_err(|err| format!("rsa: {err}"))?;
    Ok(ct.iter().map(|b| format!("{:02x}", b)).collect())
}

/// Sign a string with RSA the way tpEncrypt.js getSignature does: strings
/// longer than 53 chars are split at 53 and each half encrypted separately
/// (the concatenated hex is the signature).
pub fn sign_hex(s: &str, n: &BigUint, e: &BigUint) -> String {
    let chunks: Vec<&str> = if s.len() > 53 {
        vec![&s[..53], &s[53..]]
    } else {
        vec![s]
    };
    let mut out = String::new();
    for c in chunks {
        match rsa_encrypt(c.as_bytes(), n, e) {
            Ok(hex) => out.push_str(&hex),
            Err(_) => return String::new(),
        }
    }
    out
}

/// AES-128-CBC + PKCS#7, output base64 — the unit's
/// `CryptoJS.AES.encrypt(text, key, {mode CBC, iv, padding Pkcs7}).toString()`.
pub fn aes_encrypt_b64(plain: &[u8], key: &[u8; 16], iv: &[u8; 16]) -> String {
    use aes::cipher::{BlockEncrypt, KeyInit};
    let cipher = aes::Aes128::new_from_slice(key).expect("aes key");
    let mut buf: Vec<u8> = plain.to_vec();
    let pad = 16 - buf.len() % 16;
    buf.extend(std::iter::repeat_n(pad as u8, pad));
    let mut prev = *iv;
    let mut ct = Vec::with_capacity(buf.len());
    for chunk in buf.chunks_exact(16) {
        let mut block: [u8; 16] = chunk.try_into().expect("16 bytes");
        for (b, p) in block.iter_mut().zip(prev) {
            *b ^= p;
        }
        let mut g = aes::cipher::generic_array::GenericArray::from(block);
        cipher.encrypt_block(&mut g);
        prev = g.into();
        ct.extend_from_slice(&g);
    }
    base64::engine::general_purpose::STANDARD.encode(ct)
}

pub fn aes_decrypt_b64(b64: &str, key: &[u8; 16], iv: &[u8; 16]) -> Result<Vec<u8>, String> {
    use aes::cipher::{BlockDecrypt, KeyInit};
    let ct = base64::engine::general_purpose::STANDARD
        .decode(b64)
        .map_err(|e| format!("base64: {e}"))?;
    if ct.is_empty() || ct.len() % 16 != 0 {
        return Err("ciphertext is not a multiple of 16 bytes".into());
    }
    let cipher = aes::Aes128::new_from_slice(key).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(ct.len());
    let mut prev = *iv;
    for chunk in ct.chunks_exact(16) {
        let raw: [u8; 16] = chunk.try_into().expect("16 bytes");
        let mut g = aes::cipher::generic_array::GenericArray::from(raw);
        cipher.decrypt_block(&mut g);
        for (b, p) in g.iter_mut().zip(prev) {
            *b ^= p;
        }
        out.extend_from_slice(&g);
        prev = raw;
    }
    // strip PKCS#7 padding
    if let Some(&p) = out.last() {
        if p >= 1 && p <= 16 && out.len() >= p as usize {
            let start = out.len() - p as usize;
            if out[start..].iter().all(|&b| b == p) {
                out.truncate(start);
            }
        }
    }
    Ok(out)
}

/// MD5 hex (lowercase) — `$.encrypt.MD5(username + password)` (tpEncrypt.js).
pub fn md5_hex(data: &[u8]) -> String {
    use md5::Digest;
    let d = md5::Md5::digest(data);
    d.iter().map(|b| format!("{:02x}", b)).collect()
}

/// 16 random ASCII digits — tpEncrypt.js genKey.
fn digit_string() -> [u8; 16] {
    let mut buf = [0u8; 16];
    let mut rng = rand_core::OsRng;
    use rand_core::RngCore;
    rng.fill_bytes(&mut buf);
    for b in buf.iter_mut() {
        *b = b'0' + (*b % 10);
    }
    buf
}

fn as_str(bytes: &[u8; 16]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// Percent-encode like jQuery.param does for the sign/data form body.
fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'.' | b'-' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn err_text(e: &ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("HTTP {code}"),
        ureq::Error::Transport(t) => t.to_string(),
    }
}

/// Human text for the unit's error codes (localLogin/loginFailDealer).
fn explain(code: i64) -> String {
    match code {
        -5002 => "wrong password".into(),
        -5003 => "too many failed attempts — the web login is locked for a while".into(),
        -5007 => "login locked".into(),
        -5001 => "another session is active (user conflict)".into(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_seq_after_login_stays_at_auth() {
        assert_eq!(session_seq_after_login(42), 42);
        assert_eq!(session_seq_after_login(99), 99);
    }

    #[test]
    fn session_seq_bumps_only_after_successful_post() {
        let auth_seq = 42u64;
        let mut s = Session::for_test(session_seq_after_login(auth_seq));
        assert_eq!(s.seq, 42);
        let ciphertext = "YWFh"; // len 4 → s=46
        assert_eq!(s.sign_plaintext(ciphertext), "h=abc&s=46");
        assert!(!s.sign_plaintext(ciphertext).contains("k="));
        s.bump_after_ciphertext(ciphertext.len() as u64);
        assert_eq!(s.seq, 46);
        assert_eq!(s.sign_plaintext("bb"), "h=abc&s=48");
    }

    #[test]
    fn protocol_log_note_omits_sign_payload() {
        let err = ApiErr::Protocol("decrypt failed sign=DEADBEEF&data=YmFk".into());
        let note = api_err_log_note(&err);
        assert!(!note.contains("sign="));
        assert!(!note.contains("data="));
        assert_eq!(note, "protocol error");
    }

    #[test]
    fn rejected_empty_data_matches_only_server_minus_two() {
        assert!(is_rejected_empty_data(&ApiErr::Server(
            -2,
            "rejected session (empty data field)".into(),
        )));
        assert!(!is_rejected_empty_data(&ApiErr::Server(
            -5002,
            "wrong password".into(),
        )));
        assert!(!is_rejected_empty_data(&ApiErr::Network("timeout".into())));
        assert!(!is_rejected_empty_data(&ApiErr::Protocol(
            "bad JSON".into()
        )));
    }

    #[test]
    fn sort_found_decos_orders_ipv4_numerically_with_string_fallback() {
        let mut found = vec![
            FoundDeco {
                ip: "192.168.15.100".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "deco-b.local".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "192.168.15.20".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "192.168.15.2".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "192.168.2.5".into(),
                ssid: String::new(),
            },
            FoundDeco {
                ip: "deco-a.local".into(),
                ssid: String::new(),
            },
        ];

        sort_found_decos(&mut found);

        let ips: Vec<&str> = found.iter().map(|d| d.ip.as_str()).collect();
        assert_eq!(
            ips,
            vec![
                "192.168.2.5",
                "192.168.15.2",
                "192.168.15.20",
                "192.168.15.100",
                "deco-a.local",
                "deco-b.local",
            ]
        );
    }
}
