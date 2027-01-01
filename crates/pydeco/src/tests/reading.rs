//! Section 4.2: framing and exchange. Tests about waiting run on a virtual clock
//! and a pipe in memory; the others use the whole stack.

use std::sync::Arc;

use serde_json::{Value, json};
use tokio::io::duplex;
use tokio::time::Instant as Clock;

use super::*;
use crate::exchange::{self, ExchangeTimes, Reply, Requests};
use crate::simulator::{Behaviour, Fault, Shared, channel, lock};
use crate::{Link, LinkLost, Read, ReadError};

const TIMES: ExchangeTimes = ExchangeTimes {
    gap: Duration::from_millis(100),
    careful_gap: Duration::from_millis(400),
    limit: Duration::from_secs(15),
};

/// An exchange in memory, with a router that behaves like this.
async fn exchange(change: impl FnOnce(&mut Behaviour)) -> (Requests, Arc<Shared>) {
    let shared = Shared::new(0);
    change(&mut lock(&shared.behaviour));
    let (ours, theirs) = duplex(1 << 16);
    let router = shared.clone();
    tokio::spawn(async move { channel::serve(theirs, &router).await });
    let (requests, serve) = exchange::open(ours, TIMES, Arc::default())
        .await
        .expect("a session");
    tokio::spawn(serve);
    (requests, shared)
}

async fn ask(requests: &Requests, read: Read) -> Reply {
    requests.read(read).await.0
}

fn told(shared: &Shared, read: Read) -> Value {
    lock(&shared.replies)[&read].clone()
}

/// SIM-041, T-033: every read is answered, and nothing else than the session
/// request and the list of reads ever reaches the router.
#[tokio::test]
async fn every_read_is_answered_and_nothing_else_is_sent() {
    let router = simulator().await;
    let mut link = link(&router).await;
    for read in Read::ALL {
        let reply = link.read(*read).await;
        assert!(reply.is_ok(), "{read:?}: {reply:?}");
        let record = link.take_record().expect("a record");
        assert_eq!(record.read, *read);
        assert!(record.outcome.is_ok_and(|size| size > 0));
        assert_eq!(link.take_record(), None);
    }
    link.close().await;
    let requests = router.counts().requests;
    let sent: Vec<u16> = requests.iter().map(|request| request.opcode).collect();
    let list = Read::ALL.iter().map(|read| read.code());
    assert_eq!(sent, [1].into_iter().chain(list).collect::<Vec<_>>());
    assert_eq!(requests[0].body, "");
    for request in &requests[1..] {
        let body: Value = serde_json::from_str(&request.body).expect("JSON");
        let fields = body.as_object().expect("an object");
        assert_eq!(fields.len(), 1);
        assert!(fields["config_version"].as_u64() > Some(1_700_000_000_000));
    }
    all_closed(&router).await;
}

/// RD-007: what the router tells about keys and accounts stays in this crate.
#[tokio::test]
async fn secrets_are_removed_from_replies() {
    let router = simulator().await;
    let mut link = link(&router).await;
    let mut removed = 0;
    for read in Read::ALL {
        let told = router.reply(*read);
        let reply = link.read(*read).await.expect("a reply");
        assert!(!has_secret(&reply), "{read:?}: {reply}");
        if has_secret(&told) {
            removed += 1;
        } else {
            assert_eq!(reply, told, "{read:?}");
        }
    }
    assert_eq!(removed, 5);
}

fn has_secret(reply: &Value) -> bool {
    let text = reply.to_string();
    // The second one is the first in Base64.
    ["simulated-secret", "c2ltdWxhdGVkLXNlY3JldA=="]
        .iter()
        .any(|secret| text.contains(secret))
}

/// T-026, T-024: both forms of a reply, parts of any size, compressed or not.
#[tokio::test(start_paused = true)]
async fn the_form_of_a_reply_does_not_matter() {
    for direct_replies in [false, true] {
        for compressed in [false, true] {
            for part_size in [1, 7, 1000, usize::MAX] {
                let (requests, shared) = exchange(|now| {
                    now.direct_replies = direct_replies;
                    now.compressed = compressed;
                    now.part_size = part_size;
                })
                .await;
                let (reply, _) = ask(&requests, Read::ClientList).await.expect("a reply");
                assert_eq!(reply, told(&shared, Read::ClientList));
            }
        }
    }
}

/// T-022.
#[tokio::test(start_paused = true)]
async fn heartbeats_inside_a_reply_are_answered() {
    let (requests, shared) = exchange(|now| {
        now.heartbeats = true;
        now.part_size = 40;
    })
    .await;
    let (reply, size) = ask(&requests, Read::DeviceList).await.expect("a reply");
    assert_eq!(reply, told(&shared, Read::DeviceList));
    // One more came with the answer to the session request.
    let expected = size.div_ceil(40) + 1;
    eventually("all heartbeats are answered", || {
        lock(&shared.counts).heartbeats == expected
    })
    .await;
}

#[tokio::test]
async fn heartbeats_are_answered_while_nothing_is_read() {
    let router = simulator().await;
    let link = link(&router).await;
    router.send_heartbeat();
    router.send_heartbeat();
    eventually("both heartbeats are answered", || {
        router.counts().heartbeats == 2
    })
    .await;
    assert_eq!(link.lost(), None);
}

/// T-028.
#[tokio::test(start_paused = true)]
async fn events_and_late_replies_are_skipped() {
    let (requests, shared) = exchange(|now| {
        now.stray_packets = true;
        now.part_size = 100;
    })
    .await;
    for read in [Read::DeviceList, Read::LanIp, Read::LanIp] {
        let (reply, _) = ask(&requests, read).await.expect("a reply");
        assert_eq!(reply, told(&shared, read));
    }
}

/// T-029.
#[tokio::test(start_paused = true)]
async fn a_late_answer_does_not_disturb_the_next_request() {
    let (requests, shared) = exchange(|_| {}).await;
    lock(&shared.behaviour).delay = Duration::from_secs(20);
    let start = Clock::now();
    let reply = ask(&requests, Read::LanIp).await;
    assert_eq!(reply, Err(ReadError::TimedOut));
    let limit = TIMES.gap + TIMES.limit;
    assert!(start.elapsed() >= limit && start.elapsed() < limit + TIMES.gap);

    lock(&shared.behaviour).delay = Duration::ZERO;
    let (reply, _) = ask(&requests, Read::LanIp).await.expect("a reply");
    assert_eq!(reply, told(&shared, Read::LanIp));
    assert_eq!(requests.lost(), None);
}

/// T-030.
#[tokio::test(start_paused = true)]
async fn requests_take_turns_and_keep_their_distance() {
    let (requests, shared) = exchange(|now| {
        now.faults.insert(Read::Upnp, Fault::Status(5));
        now.delay = Duration::from_millis(250);
    })
    .await;
    let (failed, one, two) = tokio::join!(
        ask(&requests, Read::Upnp),
        ask(&requests, Read::LanIp),
        ask(&requests, Read::Ddns),
    );
    assert_eq!(failed, Err(ReadError::Status(5)));
    assert!(one.is_ok() && two.is_ok());
    let requests = lock(&shared.counts).requests.clone();
    // The refused one was asked once more.
    assert_eq!(requests.len(), 5);
    let apart: Vec<_> = requests
        .windows(2)
        .map(|pair| (pair[1].at - pair[0].at).as_millis())
        .collect();
    // Each answer took 250 ms, and the pause starts after it.
    for (apart, least) in apart.iter().zip([350, 650, 350, 350]) {
        assert!((least..least + 50).contains(apart), "{apart:?}");
    }
}

/// CLAUDE.md, rule 3: firmware that refuses quick requests loses no value and is asked
/// slowly from then on, also on the next link.
#[tokio::test]
async fn a_router_that_refuses_quick_requests_is_asked_slowly() {
    // Far apart, because timers on Windows are up to 16 ms late.
    let too_soon = Duration::from_millis(80);
    let mut times = short_times();
    times.between_requests_careful = Duration::from_millis(120);
    for refusal in [Fault::Refused, Fault::Status(5), Fault::ErrorCode(1)] {
        let router = simulator().await;
        router.change(|now| now.too_soon = Some((too_soon, refusal)));
        let app = router.connector(times);
        let mut link = sign_in(&router, &app).await.expect("signs in").link;
        assert!(link.read(Read::LanIp).await.is_ok());
        let timing = link.take_record().expect("a record").timing;
        assert!(timing.asked_twice && timing.pause >= too_soon);
        for _ in 0..2 {
            for read in [Read::Upnp, Read::Ddns] {
                assert!(link.read(read).await.is_ok());
                let timing = link.take_record().expect("a record").timing;
                assert!(!timing.asked_twice);
            }
            link.close().await;
            link = sign_in(&router, &app).await.expect("signs in").link;
        }
        assert_eq!(router.counts().requests.len(), 3 + 1 + 2 + 4 - 1);
    }
}

/// A refusal that stays is about the read and not about the pace.
#[tokio::test]
async fn a_refusal_that_stays_does_not_slow_the_app_down() {
    let (requests, shared) = exchange(|now| {
        now.faults.insert(Read::Upnp, Fault::ErrorCode(1));
        now.faults.insert(Read::Mlo, Fault::Status(12));
    })
    .await;
    let (reply, timing) = requests.read(Read::Upnp).await;
    assert!(matches!(reply, Err(ReadError::ErrorCode { code: 1, .. })));
    assert!(timing.asked_twice);
    let (_, timing) = requests.read(Read::LanIp).await;
    assert!(timing.pause < Duration::from_millis(300));
    // This firmware does not have it: a clear answer.
    let (_, timing) = requests.read(Read::Mlo).await;
    assert!(!timing.asked_twice);
    assert_eq!(lock(&shared.counts).requests.len(), 5);
}

/// A link that broke in the middle may have been asked too quickly.
#[tokio::test]
async fn after_a_broken_link_the_app_is_careful() {
    let router = simulator().await;
    router.change(|now| drop(now.faults.insert(Read::Upnp, Fault::CutAfter)));
    let app = router.connector(short_times());
    let mut link = sign_in(&router, &app).await.expect("signs in").link;
    assert!(link.read(Read::Upnp).await.is_err());
    let count = router.counts().requests.len();
    link = sign_in(&router, &app).await.expect("signs in").link;
    assert!(link.read(Read::LanIp).await.is_ok());
    let timing = link.take_record().expect("a record").timing;
    assert!(timing.pause >= Duration::from_millis(15));
    assert_eq!(router.counts().requests.len(), count + 2, "not repeated");
}

/// Where the time of a read went.
#[tokio::test(start_paused = true)]
async fn the_time_of_a_read_is_split() {
    let (requests, _) = exchange(|now| {
        now.delay = Duration::from_millis(700);
        now.part_size = 100;
    })
    .await;
    let (reply, timing) = requests.read(Read::DeviceList).await;
    let (_, size) = reply.expect("a reply");
    assert_eq!(timing.parts as usize, size.div_ceil(100));
    assert_eq!(timing.pause.as_millis() / 10, 10);
    assert_eq!(timing.first.expect("a first part").as_millis() / 10, 70);
    assert!(!timing.asked_twice);
}

type Expected = &'static dyn Fn(&ReadError) -> bool;

/// T-031, T-025, T-034: each failure has its own class, and the link works on.
#[tokio::test(start_paused = true)]
async fn failures_of_one_request_are_distinct() {
    let document = |text: &str| Fault::Document(text.as_bytes().to_vec());
    let malformed: Expected = &|error| matches!(error, ReadError::Malformed(_));
    let cases: [(Fault, Expected); 13] = [
        (Fault::Refused, &|error| *error == ReadError::Refused),
        (Fault::Status(12), &|error| *error == ReadError::NotPresent),
        (Fault::Status(1), &|error| *error == ReadError::Status(1)),
        (Fault::ErrorCode(-2103), &|error| {
            let ReadError::ErrorCode { code, message } = error else {
                return false;
            };
            *code == -2103 && message.as_str() == Some("simulated")
        }),
        (document(r#"{"error_code":"7"}"#), &|error| {
            matches!(error, ReadError::ErrorCode { code: 7, .. })
        }),
        (Fault::Silent, &|error| *error == ReadError::TimedOut),
        (Fault::NoPacket, malformed),
        (Fault::OutOfOrder, malformed),
        (Fault::TotalChanges, malformed),
        (document("{\"error_code\":0,"), malformed),
        (document("[]"), malformed),
        (document("null"), malformed),
        (document(""), malformed),
    ];
    let (requests, shared) = exchange(|now| now.part_size = 50).await;
    for (fault, expected) in cases {
        lock(&shared.behaviour)
            .faults
            .insert(Read::LanIp, fault.clone());
        let error = ask(&requests, Read::LanIp).await.expect_err("fails");
        assert!(expected(&error), "{fault:?}: {error:?}");
        assert_eq!(requests.lost(), None, "{fault:?}");
        let next = ask(&requests, Read::OperationMode).await;
        assert!(next.is_ok(), "after {fault:?}: {next:?}");
    }
}

/// FRM-013: nobody knows yet what this checksum covers, so it is only noted.
/// FRM-043: `error_code` and `result` may be missing.
#[tokio::test(start_paused = true)]
async fn tolerated_differences_are_no_failures() {
    let (requests, shared) = exchange(|now| {
        now.faults.insert(Read::LanIp, Fault::WrongBodyChecksum);
        let bare = Fault::Document(br#"{"enable":true,"password":"x"}"#.to_vec());
        now.faults.insert(Read::Upnp, bare);
    })
    .await;
    let (reply, _) = ask(&requests, Read::LanIp).await.expect("a reply");
    assert_eq!(reply, told(&shared, Read::LanIp));
    let (reply, _) = ask(&requests, Read::Upnp).await.expect("a reply");
    assert_eq!(reply, json!({"enable": true}));
}

/// T-023: the link is gone for good, and a new one works.
#[tokio::test]
async fn broken_framing_ends_the_link() {
    let router = simulator().await;
    let mut link = link(&router).await;
    router.change(|now| drop(now.faults.insert(Read::Upnp, Fault::BrokenFraming)));
    let error = link.read(Read::Upnp).await.expect_err("fails");
    assert!(matches!(error, ReadError::Lost(LinkLost::BadFrame(_))));
    assert_eq!(link.read(Read::LanIp).await, Err(error));
    all_closed(&router).await;
    router.heal();
    let mut link = super::link(&router).await;
    assert!(link.read(Read::Upnp).await.is_ok());
}

/// T-032.
#[tokio::test(start_paused = true)]
async fn a_reply_before_a_goodbye_is_delivered() {
    let (requests, shared) = exchange(|now| {
        now.faults.insert(Read::LanIp, Fault::ReplyThenGoodbye(4));
    })
    .await;
    let (reply, _) = ask(&requests, Read::LanIp).await.expect("a reply");
    assert_eq!(reply, told(&shared, Read::LanIp));
    let lost = LinkLost::Goodbye(4);
    let next = ask(&requests, Read::LanIp).await;
    assert_eq!(next, Err(ReadError::Lost(lost)));
    assert_eq!(requests.lost(), Some(lost));
}

#[tokio::test]
async fn a_lost_link_is_noticed_and_says_why() {
    let router = simulator().await;

    let mut one = link(&router).await;
    router.change(|now| now.goodbye_at_next_read = Some(6));
    let lost = ReadError::Lost(LinkLost::Goodbye(6));
    assert_eq!(one.read(Read::LanIp).await, Err(lost.clone()));
    assert_eq!(one.read(Read::LanIp).await, Err(lost));
    all_closed(&router).await;

    let mut two = link(&router).await;
    for fault in [Fault::CutBefore, Fault::CutAfter] {
        router.change(|now| drop(now.faults.insert(Read::LanIp, fault)));
        let error = two.read(Read::LanIp).await;
        assert_eq!(error, Err(ReadError::Lost(LinkLost::Closed)));
        two = link(&router).await;
    }
    router.cut();
    eventually("the end is noticed while idle", || {
        two.lost() == Some(LinkLost::Closed)
    })
    .await;
    all_closed(&router).await;
}

/// The vendor's app takes the only session, and gives it back.
#[tokio::test]
async fn a_taken_session_is_recognised() {
    let router = simulator().await;
    let app = router.connector(short_times());
    let link = sign_in(&router, &app).await.expect("signs in").link;
    router.take_session(Duration::from_secs(60));
    eventually("the goodbye is noticed while idle", || {
        link.lost() == Some(LinkLost::Goodbye(16))
    })
    .await;
    assert!(link.lost().is_some_and(|lost| lost.session_taken()));
    let error = sign_in(&router, &app).await.expect_err("taken");
    assert!(error.session_taken() && !error.password_may_have_failed());
    router.heal();
    sign_in(&router, &app).await.expect("given back");
}

/// A caller may leave at any time without putting the stream out of step.
#[tokio::test(start_paused = true)]
async fn an_abandoned_read_does_not_disturb_the_next() {
    let (requests, shared) = exchange(|now| now.delay = Duration::from_secs(1)).await;
    let given_up = tokio::time::timeout(
        TIMES.gap + Duration::from_millis(500),
        ask(&requests, Read::LanIp),
    );
    assert!(given_up.await.is_err());
    let (reply, _) = ask(&requests, Read::DeviceList).await.expect("a reply");
    assert_eq!(reply, told(&shared, Read::DeviceList));
    let count = lock(&shared.counts).requests.len();
    assert_eq!(count, 3, "the session, the abandoned read and this one");
}

/// The router has one session only: it must get it back at once.
#[tokio::test]
async fn closing_and_dropping_a_link_end_the_connection() {
    let router = simulator().await;
    let first = link(&router).await;
    assert_eq!(router.counts().open_channels, 1);
    first.close().await;
    all_closed(&router).await;

    drop(link(&router).await);
    all_closed(&router).await;

    // Also in the middle of a read that gets no answer.
    router.change(|now| drop(now.faults.insert(Read::LanIp, Fault::Silent)));
    let mut busy = link(&router).await;
    let short = Duration::from_millis(50);
    let waiting = tokio::time::timeout(short, busy.read(Read::LanIp)).await;
    assert!(waiting.is_err());
    drop(busy);
    all_closed(&router).await;
}

#[tokio::test]
async fn the_simulated_units_can_change() {
    let router = simulator().await;
    let mut link = link(&router).await;
    router.set_firmware(Some(1), "9.9.9 Build 20260101 Rel. 1");
    router.set_internet(Some("unplugged"));
    let reply = link.read(Read::DeviceList).await.expect("a reply");
    assert_ne!(
        reply["device_list"][0]["software_ver"],
        reply["device_list"][1]["software_ver"]
    );
    assert_eq!(reply["device_list"][2]["inet_status"], "offline");
    assert_eq!(reply["device_list"][2]["inet_error_msg"], "unplugged");
}
