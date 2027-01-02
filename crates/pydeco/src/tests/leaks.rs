//! T-013: nothing about the account ever shows up in a log line, an error, a
//! `Debug` output or a call record.

use std::fmt::Write as _;
use std::sync::Mutex;

use super::*;
use crate::simulator::{Fault, PasswordAnswer, SessionAnswer, lock};
use crate::{Change, ChangeRead, GuestLimit, Link, Read};

/// Collects every log line of this process, the SSH library's included. All tests
/// run in it at the same time, which only gives it more to look at.
struct Lines(Mutex<String>);

static LINES: Lines = Lines(Mutex::new(String::new()));

impl log::Log for Lines {
    fn enabled(&self, _: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        // What the simulated router's own SSH server says does not count.
        if record.target().starts_with("russh::server") {
            return;
        }
        let mut lines = lock(&self.0);
        let _ = writeln!(lines, "{} {}", record.target(), record.args());
    }

    fn flush(&self) {}
}

#[tokio::test]
async fn nothing_about_the_account_is_ever_shown() {
    log::set_logger(&LINES).expect("the only logger");
    log::set_max_level(log::LevelFilter::Trace);

    let router = simulator().await;
    let app = router.connector(short_times());
    let mut shown = format!("{app:?} {:?}\n", router.login(None));

    let key = router.host_key();
    router.change_host_keys();
    let result = app.sign_in(router.login(Some(key)), async |_| Ok(()));
    let _ = writeln!(shown, "{:?}", result.await);
    for password in [
        PasswordAnswer::Refuse,
        PasswordAnswer::RefuseForGood,
        PasswordAnswer::Cut,
    ] {
        router.change(|now| now.password = password);
        let error = sign_in(&router, &app).await.expect_err("fails");
        let _ = writeln!(shown, "{error} {error:?}");
    }
    router.heal();
    router.change(|now| now.session = SessionAnswer::RefuseAssociation);
    let error = sign_in(&router, &app).await.expect_err("fails");
    let _ = writeln!(shown, "{error} {error:?}");
    router.heal();
    router.change(|now| now.channel_silent = true);
    let error = sign_in(&router, &app).await.expect_err("fails");
    let _ = writeln!(shown, "{error} {error:?}");
    router.heal();

    // An error text of the router may hold anything, so it is not shown.
    let email = router.email();
    let rude = format!(r#"{{"error_code":5,"msg":"no such user {email}"}}"#);
    router.change(|now| {
        now.faults = [
            (Read::LanIp, Fault::Document(rude.into_bytes())),
            (Read::Upnp, Fault::Document(b"simulated-secret".to_vec())),
            (Read::Ddns, Fault::WrongBodyChecksum),
            (Read::Doh, Fault::BrokenFraming),
        ]
        .into();
    });
    let signed_in = sign_in(&router, &app).await.expect("signs in");
    let _ = writeln!(shown, "{signed_in:?}");
    let mut link = signed_in.link;
    for read in [ChangeRead::Mlo, ChangeRead::WifiBandsInfo] {
        let raw = link.read_for_change(read).await.expect("a reply");
        let _ = writeln!(shown, "{raw:?} {}", raw.without_secrets());
        let _ = writeln!(shown, "{:?}", link.take_record());
        // Both bodies hold a password.
        let limit = GuestLimit {
            on: true,
            down: 5000,
            up: 5000,
        };
        let change = match read {
            ChangeRead::Mlo => Change::mlo(&raw, true, &["band5".into(), "band6".into()]),
            _ => Change::guest_limit(&raw, limit),
        };
        let change = change.expect("a change");
        assert!(change.body().contains("c2ltdWxhdGVkLXNlY3JldA=="));
        let result = link.change(&change).await;
        let _ = writeln!(shown, "{change:?} {result:?} {:?}", link.take_record());
        let _ = writeln!(shown, "{} {}", change.before(), change.wanted());
    }
    for read in [
        Read::WifiBandsInfo,
        Read::LanIp,
        Read::Upnp,
        Read::Ddns,
        Read::Doh,
        Read::Doh,
    ] {
        let reply = link.read(read).await;
        if let Err(error) = &reply {
            let _ = writeln!(shown, "{error}");
        }
        let _ = writeln!(shown, "{reply:?} {:?} {link:?}", link.take_record());
    }
    link.close().await;

    let mut text = lock(&LINES.0).clone();
    assert!(text.contains("russh"), "the SSH library's lines are seen");
    assert!(text.contains("negotiated with the router"));
    assert!(text.contains("body checksum differs"));
    text.push_str(&shown);
    let text = text.to_lowercase();

    let mut secrets = vec![
        router.email().to_owned(),
        router.password().trim().to_owned(),
        router.shared().user(),
        "simulated-secret".into(),
        "c2ltdWxhdGVkLXNlY3JldA==".into(),
    ];
    let tokens = lock(&router.shared().tokens).clone();
    assert!(!tokens.is_empty());
    secrets.extend(tokens);
    for secret in secrets {
        let bytes = secret.as_bytes();
        // As text, as hexadecimal, and as a list of numbers.
        let list = format!("{bytes:?}");
        let forms = [
            secret.to_lowercase(),
            hex::encode(bytes),
            list.trim_matches(['[', ']']).to_owned(),
        ];
        for form in forms {
            // Without the value itself in the message: it would be one more leak.
            assert!(!text.contains(&form), "a secret of {} bytes", bytes.len());
        }
    }
}
