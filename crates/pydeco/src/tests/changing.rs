//! The changes this crate can send. Expected bodies come from
//! WCT-001, WCT-123 and the answer of a real BE63 with firmware 1.3.5.

use serde_json::{Value, json};

use super::*;
use crate::simulator::{ChangeAnswer, Fault};
use crate::{Change, Link, LinkLost, NoChange, Read, ReadError};

const LIGHT: u16 = 0x401B;

fn light(night_mode: bool) -> Value {
    json!({
        "enable": true,
        "enable_night_mode": night_mode,
        "led_individual_control": false,
        "schedule": [],
        "time_begin": 1320,
        "time_end": 420,
    })
}

fn sent(router: &Simulator) -> Vec<Value> {
    let requests = router.counts().requests;
    let changes = requests.iter().filter(|request| request.opcode == LIGHT);
    changes
        .map(|request| serde_json::from_str(&request.body).expect("JSON"))
        .collect()
}

#[test]
fn only_night_mode_differs_from_the_reply() {
    let off = Change::night_mode(&light(true), false).expect("known form");
    assert_eq!(*off.wanted(), light(false));
    let on = Change::night_mode(&light(false), true).expect("known form");
    assert_eq!(*on.wanted(), light(true));
}

/// T-171: an extra key, a missing key or another type is refused.
#[test]
fn every_other_form_is_refused() {
    let with = |key: &str, value: Value| {
        let mut reply = light(true);
        reply[key] = value;
        reply
    };
    let mut forms = vec![
        json!({}),
        json!([]),
        Value::Null,
        with("something_new", json!(1)),
        with("enable", json!(1)),
        with("enable_night_mode", json!("true")),
        with("led_individual_control", json!(true)),
        with("schedule", json!([{ "time_begin": 1 }])),
        with("schedule", json!({})),
        with("time_begin", json!("1320")),
        with("time_begin", json!(1440)),
        with("time_end", json!(-1)),
        with("time_end", json!(420.5)),
        with("time_end", json!(1320)),
    ];
    let whole = light(true);
    for key in whole.as_object().expect("an object").keys() {
        let mut reply = whole.clone();
        reply.as_object_mut().expect("an object").remove(key);
        forms.push(reply);
    }
    for form in forms {
        let refused = Change::night_mode(&form, false);
        assert_eq!(refused, Err(NoChange::UnknownForm), "{form}");
    }
    let off = Change::night_mode(&with("enable", json!(false)), false);
    assert_eq!(off, Err(NoChange::LightOff));
    let same = Change::night_mode(&light(true), true);
    assert_eq!(same, Err(NoChange::Nothing));
}

/// T-174, WCT-001: the exact body, once, and the next read shows it.
#[tokio::test]
async fn a_change_is_sent_once_and_read_back() {
    let router = simulator().await;
    router.set_reply(Read::LedSchedule, light(true));
    let mut link = link(&router).await;
    let reply = link.read(Read::LedSchedule).await.expect("a reply");
    let change = Change::night_mode(&reply, false).expect("known form");
    assert_eq!(link.change(&change).await, Ok(()));
    let body = json!({ "operation": "set", "params": light(false) });
    assert_eq!(sent(&router), [body]);
    assert_eq!(link.read(Read::LedSchedule).await, Ok(light(false)));
}

type Make = fn(&Value, bool) -> Result<Change, NoChange>;

/// The settings that are one switch: the read, the number of the change (section 4 of
/// the catalogue) and what makes it.
const SWITCHES: [(Read, u16, Make); 5] = [
    (Read::FastRoaming, 0x4209, Change::fast_roaming),
    (Read::Beamforming, 0x421C, Change::beamforming),
    (Read::ClientIsolation, 0x4303, Change::client_isolation),
    (Read::Upnp, 0x424B, Change::upnp),
    (Read::SipAlg, 0x421E, Change::sip_alg),
];

#[tokio::test]
async fn a_switch_is_sent_alone_and_read_back() {
    for (read, opcode, make) in SWITCHES {
        let router = simulator().await;
        router.set_reply(read, json!({ "enable": true }));
        let mut link = link(&router).await;
        let reply = link.read(read).await.expect("a reply");
        let change = make(&reply, false).expect("known form");
        assert_eq!(change.opcode(), opcode);
        assert_eq!(link.change(&change).await, Ok(()));
        let requests = router.counts().requests;
        let sent = requests.iter().filter(|it| it.opcode == opcode);
        let bodies: Vec<Value> = sent
            .map(|it| serde_json::from_str(&it.body).expect("JSON"))
            .collect();
        let body = json!({ "operation": "set", "params": { "enable": false } });
        assert_eq!(bodies, [body], "{read:?}");
        assert_eq!(link.read(read).await, Ok(json!({ "enable": false })));
        assert!(Read::try_from(opcode).is_err(), "no read");
    }
}

#[test]
fn a_switch_with_anything_else_is_refused() {
    for (_, _, make) in SWITCHES {
        for form in [
            json!({}),
            json!([]),
            Value::Null,
            json!({ "enable": 1 }),
            json!({ "enable": "true" }),
            json!({ "enable": true, "mode": "auto" }),
        ] {
            assert_eq!(make(&form, false), Err(NoChange::UnknownForm), "{form}");
        }
        let same = make(&json!({ "enable": true }), true);
        assert_eq!(same, Err(NoChange::Nothing));
    }
}

/// A failed change is never repeated, and tells whether the router said no.
#[tokio::test]
async fn a_failed_change_is_sent_once_too() {
    for (answer, lost) in [
        (ChangeAnswer::ErrorCode(1), false),
        (ChangeAnswer::Silent, false),
        (ChangeAnswer::CutAfterApplying, true),
        (ChangeAnswer::CutWithoutApplying, true),
    ] {
        let router = simulator().await;
        router.set_reply(Read::LedSchedule, light(true));
        router.change(|now| now.change = answer);
        let mut link = link(&router).await;
        let change = Change::night_mode(&light(true), false).expect("known form");
        let error = link.change(&change).await.expect_err("fails");
        match answer {
            ChangeAnswer::ErrorCode(code) => {
                assert!(matches!(error, ReadError::ErrorCode { code: it, .. } if it == code));
            }
            ChangeAnswer::Silent => assert_eq!(error, ReadError::TimedOut),
            _ => assert!(matches!(error, ReadError::Lost(LinkLost::Closed))),
        }
        assert_eq!(link.lost().is_some(), lost);
        assert_eq!(sent(&router).len(), 1, "{answer:?}");
    }
}

/// The number of the change is still no read.
#[tokio::test]
async fn the_list_of_reads_stays_closed() {
    assert!(Read::try_from(LIGHT).is_err());
    let router = simulator().await;
    let mut link = link(&router).await;
    router.change(|now| drop(now.faults.insert(Read::Upnp, Fault::Status(12))));
    assert_eq!(link.read(Read::Upnp).await, Err(ReadError::NotPresent));
    assert_eq!(sent(&router), [] as [Value; 0]);
}
