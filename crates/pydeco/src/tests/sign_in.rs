//! Section 4.1: discovery and SSH.

use std::net::Ipv4Addr;
use std::sync::Mutex;

use secrecy::SecretString;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, UdpSocket};

use super::*;
use crate::simulator::{PasswordAnswer, SessionAnswer, Timings};
use crate::{ConnectFailure, DiscoverError, LinkLost, PortCheckError, ReadError, Stop};

fn milliseconds(count: u64) -> Duration {
    Duration::from_millis(count)
}

fn discovery_field(router: &Simulator, key: &str, value: Value) {
    router.change(|now| drop(now.discovery_result.insert(key.into(), value)));
}

/// The waiting times of the specification.
#[test]
fn times_are_the_specified_ones() {
    let Timings {
        discovery_repeat,
        discovery,
        between_connections,
        port_check,
        sign_in,
        channel,
        between_requests,
        between_requests_careful,
        request,
    } = Timings::default();
    assert_eq!(discovery_repeat, milliseconds(3_000)); // DSC-007
    assert_eq!(discovery, milliseconds(6_000));
    assert_eq!(between_connections, milliseconds(5_000)); // TRN-013
    assert_eq!(port_check, milliseconds(3_000)); // TRN-012
    assert_eq!(sign_in, milliseconds(15_000)); // TRN-006
    assert_eq!(channel, milliseconds(15_000)); // TRN-008
    assert_eq!(between_requests, milliseconds(100)); // CLAUDE.md, rule 3
    assert_eq!(between_requests_careful, milliseconds(400)); // FRM-022
    assert_eq!(request, milliseconds(15_000)); // FRM-024
}

/// T-002.
#[tokio::test]
async fn a_silent_address_is_asked_twice_and_never_connected_to() {
    let router = simulator().await;
    router.change(|now| now.discovery_silent = true);
    let app = router.connector(short_times());
    let start = Instant::now();
    let result = sign_in(&router, &app).await;
    let took = start.elapsed();
    assert_eq!(
        result.err(),
        Some(SignInError::Discover(DiscoverError::NoAnswer))
    );
    assert!(took >= milliseconds(300) && took < milliseconds(2_000));
    assert_eq!(router.counts().discoveries, 2);
    assert_eq!(router.counts().connections, 0);
}

/// T-002: the repeat is the same datagram, sent when it is due.
#[tokio::test]
async fn the_repeat_is_identical() {
    let silent = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await.expect("up");
    let port = silent.local_addr().expect("address").port();
    let app = Router::with(port, short_times());
    let asking = tokio::spawn(async move { app.discover("127.0.0.1").await });
    let (mut first, mut second) = ([0; 64], [0; 64]);
    let length = silent.recv(&mut first).await.expect("a question");
    let start = Instant::now();
    assert_eq!(silent.recv(&mut second).await.expect("again"), length);
    assert!(start.elapsed() >= milliseconds(80));
    assert_eq!((length, first), (16, second));
    assert_eq!(asking.await.expect("ends"), Err(DiscoverError::NoAnswer));
}

/// An address without the service answers with an ICMP error on some systems.
#[tokio::test]
async fn a_closed_discovery_port_is_no_answer() {
    let closed = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).await.expect("up");
    let port = closed.local_addr().expect("address").port();
    drop(closed);
    let app = Router::with(port, short_times());
    let result = app.discover("127.0.0.1").await;
    assert_eq!(result, Err(DiscoverError::NoAnswer));
}

/// T-003.
#[tokio::test]
async fn stray_datagrams_are_ignored() {
    let router = simulator().await;
    router.change(|now| now.stray_datagrams = true);
    let app = router.connector(short_times());
    let unit = app.discover(router.address()).await.expect("the answer");
    assert_eq!(unit.model.as_deref(), Some("X00"));
    sign_in(&router, &app).await.expect("uses the right port");
}

#[tokio::test]
async fn an_error_as_discovery_answer_is_no_answer() {
    let router = simulator().await;
    router.change(|now| now.discovery_error = 1);
    let result = router.connector(short_times()).discover("127.0.0.1").await;
    assert_eq!(result, Err(DiscoverError::NoAnswer));
}

/// T-005, T-006.
#[tokio::test]
async fn units_with_another_access_are_never_connected_to() {
    for (key, value, error) in [
        ("tpap", json!({"pake": [2]}), SignInError::TlsOnly),
        ("tpap", json!({"noc": {}}), SignInError::TlsOnly),
        ("banner_type", json!(1), SignInError::OtherVersionLine),
        ("ssh_banner_type", json!(1), SignInError::OtherVersionLine),
    ] {
        let router = simulator().await;
        discovery_field(&router, key, value);
        let app = router.connector(short_times());
        let unit = app.discover(router.address()).await.expect("answers");
        assert!(!unit.supported());
        assert_eq!(sign_in(&router, &app).await.err(), Some(error.clone()));
        if error == SignInError::TlsOnly {
            let check = app.check_port(router.address()).await;
            assert_eq!(check, Err(PortCheckError::TlsOnly));
        }
        assert_eq!(router.counts().connections, 0);
    }
}

/// T-007, T-008: the simulated password has spaces at both ends and a letter
/// outside ASCII, the address has capitals. The user name is hashed only if the
/// unit asks for that.
#[tokio::test]
async fn login_data_arrives_as_specified() {
    let router = simulator().await;
    assert_ne!(router.password(), router.password().trim());
    sign_in(&router, &router.connector(short_times()))
        .await
        .expect("hashed user name");
    discovery_field(&router, "need_account_digest", json!(false));
    let mut login = router.login(None);
    login.email = SecretString::from(format!("  {}\t", router.email().to_uppercase()));
    router
        .connector(short_times())
        .sign_in(login, async |_| Ok(()))
        .await
        .expect("plain user name");

    let mut login = router.login(None);
    login.password = SecretString::from(router.password().trim());
    let app = router.connector(short_times());
    let result = app.sign_in(login, async |_| Ok(())).await;
    assert_eq!(result.err(), Some(SignInError::Rejected));
}

/// T-010.
#[tokio::test]
async fn a_refused_password_is_tried_once() {
    for answer in [PasswordAnswer::Refuse, PasswordAnswer::RefuseForGood] {
        let router = simulator().await;
        router.change(|now| now.password = answer);
        let app = router.connector(short_times());
        let error = sign_in(&router, &app).await.expect_err("refused");
        assert_eq!(error, SignInError::Rejected);
        assert!(error.password_may_have_failed());
        all_closed(&router).await;
        let counts = router.counts();
        assert_eq!(
            (counts.logins, counts.other_logins, counts.connections),
            (1, 0, 1)
        );
    }
}

/// T-011: what failed can be told apart, and only two failures lock the login.
#[tokio::test]
async fn failures_are_distinct() {
    let router = simulator().await;
    let app = router.connector(short_times());

    router.close_port().await;
    let error = sign_in(&router, &app).await.expect_err("closed");
    assert_eq!(error, SignInError::Connect(ConnectFailure::Refused));
    assert!(!error.password_may_have_failed() && !error.login_accepted());
    router.open_port().await.expect("open again");

    let trusted = router.host_key();
    router.change_host_keys();
    let login = router.login(Some(trusted.clone()));
    let hook = async |_| panic!("the password must not be near");
    let error = app.sign_in(login, hook).await.expect_err("another key");
    let seen = router.host_key();
    assert_eq!(error, SignInError::HostKeyChanged { trusted, seen });
    assert!(!error.password_may_have_failed());
    assert_eq!(router.counts().logins, 0);

    router.change(|now| now.password = PasswordAnswer::Refuse);
    let error = sign_in(&router, &app).await.expect_err("refused");
    assert_eq!(error, SignInError::Rejected);
    assert!(error.password_may_have_failed() && !error.login_accepted());

    router.change(|now| now.password = PasswordAnswer::Cut);
    let error = sign_in(&router, &app).await.expect_err("cut");
    assert_eq!(error, SignInError::LostAfterPassword);
    assert!(error.password_may_have_failed() && !error.login_accepted());

    router.heal();
    router.change(|now| now.channel_silent = true);
    let error = sign_in(&router, &app).await.expect_err("no channel");
    assert_eq!(error, SignInError::Channel);
    assert!(!error.password_may_have_failed() && error.login_accepted());

    all_closed(&router).await;
    assert_eq!(router.counts().logins, 3);
}

#[tokio::test]
async fn silence_ends_with_the_time_limit() {
    let router = simulator().await;
    let times = Timings {
        sign_in: milliseconds(1_500),
        ..short_times()
    };
    let app = router.connector(times);
    router.change(|now| now.silent_port = true);
    let error = sign_in(&router, &app).await.expect_err("silent port");
    assert_eq!(error, SignInError::Connect(ConnectFailure::TimedOut));
    all_closed(&router).await;
    assert_eq!(router.counts().logins, 0);

    router.heal();
    router.change(|now| now.password = PasswordAnswer::Silent);
    let error = sign_in(&router, &app).await.expect_err("silent login");
    assert_eq!(error, SignInError::LostAfterPassword);
    assert_eq!(router.counts().logins, 1);
}

#[tokio::test]
async fn a_router_without_a_session_to_give_is_no_failed_login() {
    let router = simulator().await;
    let app = router.connector(short_times());
    for (answer, lost) in [
        (
            SessionAnswer::RefuseAssociation,
            LinkLost::AssociationRefused,
        ),
        (SessionAnswer::Goodbye(3), LinkLost::Goodbye(3)),
        (SessionAnswer::Goodbye(16), LinkLost::Goodbye(16)),
    ] {
        router.change(|now| now.session = answer);
        let error = sign_in(&router, &app).await.expect_err("no session");
        assert_eq!(error, SignInError::Session(ReadError::Lost(lost)));
        assert!(error.session_taken() && error.login_accepted());
        assert!(!error.password_may_have_failed());
    }
    router.change(|now| now.session = SessionAnswer::Goodbye(8));
    let error = sign_in(&router, &app).await.expect_err("no session");
    assert!(!error.session_taken() && error.login_accepted());
    router.change(|now| now.session = SessionAnswer::EmptyToken);
    let error = sign_in(&router, &app).await.expect_err("no session");
    assert!(!error.session_taken() && error.login_accepted());
    all_closed(&router).await;
}

/// The login marker can be saved at the right moment, and stops the login if
/// that fails.
#[tokio::test]
async fn the_hook_runs_once_directly_before_the_password() {
    let router = simulator().await;
    let app = router.connector(short_times());
    let calls = Mutex::new(Vec::new());
    let hook = async |key| {
        calls.lock().expect("no panic").push(key);
        assert_eq!(router.counts().open_connections, 1);
        assert_eq!(router.counts().logins, 0);
        Ok(())
    };
    let trusted = Some(router.host_key());
    let signed_in = app.sign_in(router.login(trusted), hook).await;
    assert_eq!(signed_in.expect("signs in").host_key, router.host_key());
    assert_eq!(*calls.lock().expect("no panic"), [router.host_key()]);
    assert_eq!(router.counts().logins, 1);

    let hook = async |_| Err(Stop);
    let error = app.sign_in(router.login(None), hook).await.err();
    assert_eq!(error, Some(SignInError::Stopped));
    all_closed(&router).await;
    assert_eq!(router.counts().logins, 1);
}

/// Dropping the future, at any stage, gives the router its session back.
#[tokio::test]
async fn an_abandoned_sign_in_closes_the_connection() {
    let router = simulator().await;
    let times = Timings {
        channel: milliseconds(60_000),
        ..short_times()
    };
    let app = router.connector(times);

    router.change(|now| now.silent_port = true);
    let waiting = tokio::time::timeout(milliseconds(300), sign_in(&router, &app)).await;
    assert!(waiting.is_err());
    assert_eq!(router.counts().connections, 1);
    all_closed(&router).await;

    router.heal();
    router.change(|now| now.channel_silent = true);
    tokio::select! {
        _ = sign_in(&router, &app) => panic!("there is no channel"),
        () = eventually("the login", || router.counts().logins == 1) => {}
    }
    all_closed(&router).await;
}

/// T-012.
#[tokio::test]
async fn the_port_check_only_listens() {
    let router = simulator().await;
    let times = Timings {
        between_connections: milliseconds(400),
        ..short_times()
    };
    let app = router.connector(times);
    let start = Instant::now();
    assert_eq!(app.check_port(router.address()).await, Ok(()));
    assert!(
        start.elapsed() < milliseconds(400),
        "the first need not wait"
    );
    assert_eq!(router.counts().discoveries, 1);
    all_closed(&router).await;

    router.change(|now| now.silent_port = true);
    let check = app.check_port(router.address()).await;
    assert_eq!(check, Err(PortCheckError::Closed));
    assert!(start.elapsed() >= milliseconds(400), "keeps the distance");

    router.close_port().await;
    let check = app.check_port(router.address()).await;
    assert_eq!(check, Err(PortCheckError::Closed));
    router.open_port().await.expect("open again");
    router.heal();
    // A sign-in keeps the distance too.
    let last = Instant::now();
    sign_in(&router, &app).await.expect("signs in");
    assert!(last.elapsed() >= milliseconds(390));

    router.change(|now| now.discovery_silent = true);
    let connections = router.counts().connections;
    let check = app.check_port(router.address()).await;
    assert_eq!(
        check,
        Err(PortCheckError::Discover(DiscoverError::NoAnswer))
    );
    let counts = router.counts();
    assert_eq!((counts.logins, counts.connections), (1, connections));
}

/// TRN-015: SHA-1, CBC and `ssh-rsa` still work, with the key checked.
#[tokio::test]
async fn old_units_are_supported() {
    let router = simulator().await;
    router.change(|now| now.legacy_ssh = true);
    let app = router.connector(short_times());
    let login = router.login(Some(router.host_key()));
    let signed_in = app.sign_in(login, async |_| Ok(())).await;
    assert!(signed_in.is_ok(), "{signed_in:?}");
}

/// T-009: the client's first bytes and its algorithm offer, read from the wire.
#[tokio::test]
async fn the_offer_is_the_specified_one() {
    let discovery = simulator().await;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await;
    let listener = listener.expect("up");
    let port = listener.local_addr().expect("address").port();
    discovery_field(&discovery, "tmp_port", json!([port]));
    let app = discovery.connector(short_times());
    let login = discovery.login(None);
    tokio::spawn(async move { drop(app.sign_in(login, async |_| Ok(())).await) });

    let (stream, _) = listener.accept().await.expect("a connection");
    let mut stream = BufReader::new(stream);
    let greeting = b"SSH-2.0-dropbear_2020.81\r\n";
    stream.write_all(greeting).await.expect("written");
    let mut name = String::new();
    stream.read_line(&mut name).await.expect("a line");
    assert_eq!(name, "SSH-2.0-JSCH-0.1.54\r\n");

    // Packet length, padding length, message number 20, 16 random bytes.
    let length = stream.read_u32().await.expect("length") as usize;
    let mut packet = vec![0; length];
    stream.read_exact(&mut packet).await.expect("the offer");
    assert_eq!(packet[1], 20);
    let mut rest = &packet[18..];
    let mut lists = Vec::new();
    for _ in 0..10 {
        let (length, after) = rest.split_at(4);
        let length = u32::from_be_bytes(length.try_into().expect("4 bytes")) as usize;
        let (list, after) = after.split_at(length);
        lists.push(std::str::from_utf8(list).expect("text"));
        rest = after;
    }
    let ciphers = "aes128-ctr,aes192-ctr,aes256-ctr,aes128-gcm@openssh.com,\
        aes256-gcm@openssh.com,aes128-cbc,aes192-cbc,aes256-cbc,3des-cbc";
    let integrity = "hmac-sha2-256,hmac-sha2-512,hmac-sha1";
    assert_eq!(
        lists,
        [
            "curve25519-sha256,ecdh-sha2-nistp256,ecdh-sha2-nistp384,ecdh-sha2-nistp521,\
             diffie-hellman-group14-sha256,diffie-hellman-group14-sha1,\
             diffie-hellman-group1-sha1",
            "ssh-ed25519,ecdsa-sha2-nistp521,ecdsa-sha2-nistp384,ecdsa-sha2-nistp256,\
             rsa-sha2-512,rsa-sha2-256,ssh-rsa",
            ciphers,
            ciphers,
            integrity,
            integrity,
            "none",
            "none",
            "",
            "",
        ]
    );
}
