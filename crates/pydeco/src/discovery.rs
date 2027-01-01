//! Asking one address over UDP whether it is a Deco and how to reach it
//! (`docs/specifications/protocol/02-discovery-and-ssh.md`, section 1).

use std::hash::{BuildHasher, Hasher};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;

use serde_json::Value;
use sha1::{Digest, Sha1};
use tokio::net::UdpSocket;
use tokio::time::{Instant, sleep_until, timeout_at};

use crate::api::Access;
use crate::frame::{be16, be32, checksum};
use crate::{AddressError, DiscoverError, Unit};

/// UDP port of the discovery service, on every known unit.
pub(crate) const DISCOVERY_PORT: u16 = 20002;

const HEADER: usize = 16;

/// How every question starts.
pub(crate) const QUESTION: [u8; 8] = [2, 0, 0, 1, 0, 0, 0x21, 0];

/// A number nobody can predict, but not for keys: the standard library's hasher
/// is seeded by the operating system.
pub(crate) fn random() -> u64 {
    std::hash::RandomState::new().build_hasher().finish()
}

/// A discovery question. The serial ties replies to it.
pub(crate) struct Question {
    serial: u32,
}

impl Question {
    pub fn new() -> Self {
        Self {
            serial: random() as u32 & 0x0FFF_FFFF,
        }
    }

    pub fn datagram(&self) -> [u8; HEADER] {
        let mut bytes = [0; HEADER];
        bytes[..8].copy_from_slice(&QUESTION);
        bytes[8..12].copy_from_slice(&self.serial.to_be_bytes());
        let sum = checksum(&bytes, 12);
        bytes[12..].copy_from_slice(&sum.to_be_bytes());
        bytes
    }

    /// The unit that sent this datagram, or `None` when it is no valid answer to
    /// this question (DSC-005).
    pub fn answer(&self, datagram: &[u8], from: Ipv4Addr) -> Option<Unit> {
        if datagram.len() < HEADER
            || datagram[0] != 2
            || be32(datagram, 8) != self.serial
            || checksum(datagram, 12) != be32(datagram, 12)
        {
            return None;
        }
        let end = HEADER + usize::from(be16(datagram, 4));
        let body: Value = serde_json::from_slice(datagram.get(HEADER..end)?).ok()?;
        unit(body.as_object()?, from)
    }
}

/// A field that may be missing or null. `Err` when it has another type.
fn optional<'a, T>(
    object: &'a serde_json::Map<String, Value>,
    key: &str,
    convert: impl Fn(&'a Value) -> Option<T>,
) -> Result<Option<T>, ()> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => convert(value).map(Some).ok_or(()),
    }
}

fn unit(body: &serde_json::Map<String, Value>, address: Ipv4Addr) -> Option<Unit> {
    if optional(body, "error_code", Value::as_i64).ok()? != Some(0)
        && body.contains_key("error_code")
    {
        return None;
    }
    let result = body.get("result")?.as_object()?;
    let text = |key| optional(result, key, Value::as_str).ok();
    let banner = |key| optional(result, key, Value::as_f64).ok();

    let model = text("device_model")?.map(str::to_owned);
    let role = text("role")?;
    let digest = optional(result, "need_account_digest", Value::as_bool).ok()?;
    let banners = [banner("banner_type")?, banner("ssh_banner_type")?];
    let control_ports = optional(result, "tmp_port", Value::as_array).ok()?;
    let control_ports = control_ports.map_or(&[][..], Vec::as_slice);
    if !control_ports.iter().all(Value::is_number) {
        return None;
    }
    let tls = optional(result, "tpap", Value::as_object).ok()?;
    let tls_port = match tls {
        Some(tls) => optional(tls, "port", |port| port.is_number().then_some(port)).ok()?,
        None => None,
    };
    let tls_only = tls.is_some_and(|tls| {
        ["pake", "noc"]
            .iter()
            .any(|key| tls.get(*key).is_some_and(|value| !value.is_null()))
    });
    // Zero, and a number that is no port, count as not usable.
    let port = [tls_port, control_ports.first()]
        .into_iter()
        .flatten()
        .filter_map(|port| u16::try_from(port.as_u64()?).ok())
        .find(|port| *port != 0);

    Some(Unit {
        address,
        model,
        is_main: role.map(|role| role == "master"),
        access: Access {
            ssh_allowed: !tls_only,
            port: port.unwrap_or(22),
            hash_user: digest == Some(true),
            other_version_line: banners.contains(&Some(1.0)),
        },
    })
}

/// The SSH user name for an account (DSC-012).
pub(crate) fn user_name(email: &str, hashed: bool) -> String {
    let email = email.trim().to_lowercase();
    if hashed {
        hex::encode(Sha1::digest(email.as_bytes()))
    } else {
        email
    }
}

/// Turns what the user typed into an address in the home network.
pub(crate) async fn resolve(typed: &str) -> Result<Ipv4Addr, AddressError> {
    let typed = typed.trim();
    let allowed = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_');
    if typed.is_empty() || typed.len() > 253 || !typed.chars().all(allowed) {
        return Err(AddressError::Invalid);
    }
    if let Ok(address) = typed.parse() {
        return is_local(address)
            .then_some(address)
            .ok_or(AddressError::NotLocal);
    }
    // Digits and dots that are no address, such as "192.168.1", are a typing
    // mistake. Some systems would expand them to another address.
    if typed.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return Err(AddressError::Invalid);
    }
    let found = tokio::net::lookup_host((typed, DISCOVERY_PORT))
        .await
        .map_err(|_| AddressError::NotFound)?;
    let mut addresses = found.filter_map(|address| match address.ip() {
        IpAddr::V4(address) => Some(address),
        IpAddr::V6(_) => None,
    });
    let first = addresses.next().ok_or(AddressError::NotFound)?;
    std::iter::once(first)
        .chain(addresses)
        .find(|address| is_local(*address))
        .ok_or(AddressError::NotLocal)
}

fn is_local(address: Ipv4Addr) -> bool {
    address.is_private() || address.is_link_local() || address.is_loopback()
}

#[derive(Clone, Copy)]
pub(crate) struct DiscoveryTimes {
    pub repeat: Duration,
    pub total: Duration,
}

/// Asks one address, once and once more (DSC-006, DSC-007).
pub(crate) async fn discover(
    address: Ipv4Addr,
    port: u16,
    times: DiscoveryTimes,
) -> Result<Unit, DiscoverError> {
    ask(address, port, times)
        .await
        .ok_or(DiscoverError::NoAnswer)
}

async fn ask(address: Ipv4Addr, port: u16, times: DiscoveryTimes) -> Option<Unit> {
    let start = Instant::now();
    let target = SocketAddrV4::new(address, port);
    let question = Question::new();
    let datagram = question.datagram();
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).await.ok()?;
    socket.send_to(&datagram, target).await.ok()?;

    let answer = async {
        let mut buffer = vec![0; 65536];
        loop {
            let (length, from) = socket.recv_from(&mut buffer).await.ok()?;
            if from.ip() == IpAddr::V4(address)
                && let Some(unit) = question.answer(&buffer[..length], address)
            {
                return Some(unit);
            }
        }
    };
    tokio::pin!(answer);
    if let Ok(answer) = timeout_at(start + times.repeat, &mut answer).await {
        return answer;
    }
    // An error on the repeat does not matter: the first question may be answered.
    let _ = socket.send_to(&datagram, target).await;
    timeout_at(start + times.total, answer).await.ok()?
}

/// Asks many addresses at a calm pace and collects who answers. Unlike
/// [`discover`], a socket error is not the end: with many targets it only says
/// that one of them has no such service.
pub(crate) async fn sweep(
    socket: &UdpSocket,
    addresses: &[Ipv4Addr],
    port: u16,
    batch: usize,
    pause: Duration,
    wait: Duration,
) -> Vec<Unit> {
    let question = Question::new();
    let datagram = question.datagram();
    let mut units: Vec<Unit> = Vec::new();
    let mut buffer = vec![0; 65536];
    let mut batches = addresses.chunks(batch).peekable();
    while let Some(batch) = batches.next() {
        for address in batch {
            // No route, or a full queue: this address counts as silent.
            let _ = socket.send_to(&datagram, (*address, port)).await;
        }
        let until = Instant::now()
            + if batches.peek().is_some() {
                pause
            } else {
                wait
            };
        while let Ok(received) = timeout_at(until, socket.recv_from(&mut buffer)).await {
            let Ok((length, SocketAddr::V4(from))) = received else {
                // Do not spin on a socket that keeps failing.
                sleep_until(until.min(Instant::now() + Duration::from_millis(5))).await;
                continue;
            };
            let from = *from.ip();
            if addresses.contains(&from)
                && units.iter().all(|unit| unit.address != from)
                && let Some(unit) = question.answer(&buffer[..length], from)
            {
                units.push(unit);
            }
        }
    }
    units
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const HERE: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 1);

    /// T-001, V1.
    #[test]
    fn published_question_is_reproduced() {
        let question = Question {
            serial: 0x0A1B_2C3D,
        };
        assert_eq!(
            hex::encode(question.datagram()),
            "02000001000021000a1b2c3d3b65b0bb"
        );
    }

    #[test]
    fn serials_are_small_and_differ() {
        let serials: Vec<_> = (0..64).map(|_| Question::new().serial).collect();
        assert!(serials.iter().all(|serial| *serial < 1 << 28));
        assert!(serials.windows(2).any(|pair| pair[0].abs_diff(pair[1]) > 1));
    }

    /// V1b.
    #[test]
    fn published_answer_is_understood() {
        let datagram = "02000001006e00000a1b2c3dfe4db496\
            7b226572726f725f636f6465223a302c22726573756c74223a7b22646576696365\
            5f6d6f64656c223a22583030222c22726f6c65223a226d6173746572222c22746d\
            705f706f7274223a5b32303030315d2c226e6565645f6163636f756e745f646967\
            657374223a747275657d7d";
        let datagram = hex::decode(datagram).expect("hex");
        let unit = Question {
            serial: 0x0A1B_2C3D,
        }
        .answer(&datagram, HERE);
        assert_eq!(
            unit,
            Some(Unit {
                address: HERE,
                model: Some("X00".into()),
                is_main: Some(true),
                access: Access {
                    ssh_allowed: true,
                    port: 20001,
                    hash_user: true,
                    other_version_line: false,
                },
            })
        );
    }

    fn access(result: Value) -> Option<Access> {
        let body = json!({ "error_code": 0, "result": result });
        unit(body.as_object().expect("object"), HERE).map(|unit| unit.access)
    }

    /// T-004.
    #[test]
    fn port_comes_from_the_first_usable_field() {
        for (result, port) in [
            (json!({"tpap": {"port": 4433}, "tmp_port": [20001]}), 4433),
            (json!({"tpap": {"port": 0}, "tmp_port": [20001, 5]}), 20001),
            (json!({"tpap": null, "tmp_port": [20001]}), 20001),
            (json!({"tmp_port": [0, 20001]}), 22),
            (json!({"tmp_port": [70000]}), 22),
            (json!({"tmp_port": []}), 22),
            (json!({}), 22),
        ] {
            assert_eq!(
                access(result.clone()).expect("valid").port,
                port,
                "{result}"
            );
        }
    }

    #[test]
    fn decisions_follow_the_table() {
        let allowed = |result| access(result).expect("valid").ssh_allowed;
        assert!(allowed(json!({})));
        assert!(allowed(json!({"tpap": {}})));
        assert!(allowed(json!({"tpap": {"pake": null, "noc": null}})));
        assert!(!allowed(json!({"tpap": {"pake": [2]}})));
        assert!(!allowed(json!({"tpap": {"noc": {}}})));
        assert!(!allowed(json!({"tpap": {"noc": false}})));

        let other = |result| access(result).expect("valid").other_version_line;
        assert!(!other(json!({"banner_type": 0, "ssh_banner_type": 2})));
        assert!(other(json!({"banner_type": 1})));
        assert!(other(json!({"ssh_banner_type": 1})));

        assert!(!access(json!({})).expect("valid").hash_user);
        assert!(
            !access(json!({"need_account_digest": false}))
                .expect("valid")
                .hash_user
        );
    }

    /// DSC-005: a known field with a wrong type makes the answer invalid.
    #[test]
    fn answers_with_wrong_types_or_errors_are_ignored() {
        for result in [
            json!({"device_model": 5}),
            json!({"role": ["master"]}),
            json!({"tmp_port": 20001}),
            json!({"tmp_port": ["20001"]}),
            json!({"need_account_digest": "true"}),
            json!({"banner_type": "1"}),
            json!({"tpap": "yes"}),
            json!({"tpap": {"port": "4433"}}),
        ] {
            assert_eq!(access(result.clone()), None, "{result}");
        }
        for body in [
            json!({"error_code": 1, "result": {}}),
            json!({"error_code": "0", "result": {}}),
            json!({"error_code": 0}),
            json!({"error_code": 0, "result": []}),
        ] {
            assert_eq!(
                unit(body.as_object().expect("object"), HERE),
                None,
                "{body}"
            );
        }
        let without_code = json!({"result": {"unknown": {"a": 1}}});
        assert!(unit(without_code.as_object().expect("object"), HERE).is_some());
    }

    /// T-007, V8.
    #[test]
    fn published_user_names_are_reproduced() {
        let email = "  User@Example.com ";
        assert_eq!(
            user_name(email, true),
            "63a710569261a24b3766275b7000ce8d7b32e2f7"
        );
        assert_eq!(user_name(email, false), "user@example.com");
    }

    #[tokio::test]
    async fn only_home_network_addresses_are_accepted() {
        for good in ["192.168.68.1", " 10.0.0.1 ", "172.31.0.1", "169.254.1.1"] {
            assert!(resolve(good).await.is_ok(), "{good}");
        }
        for (bad, error) in [
            ("8.8.8.8", AddressError::NotLocal),
            ("172.32.0.1", AddressError::NotLocal),
            ("0.0.0.0", AddressError::NotLocal),
            ("255.255.255.255", AddressError::NotLocal),
            ("", AddressError::Invalid),
            ("192.168.1", AddressError::Invalid),
            ("192.168.1.1:22", AddressError::Invalid),
            ("http://192.168.1.1", AddressError::Invalid),
            ("fe80::1", AddressError::Invalid),
            ("a b", AddressError::Invalid),
            ("-oProxyCommand=x", AddressError::Invalid),
        ] {
            assert_eq!(resolve(bad).await, Err(error), "{bad}");
        }
        assert_eq!(resolve("localhost").await, Ok(Ipv4Addr::LOCALHOST));
    }
}
