use serde_json::json;

use super::*;

fn seconds(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// A cache in which every read was answered at `now` with an empty object.
fn full(now: Instant) -> ReadCache {
    let mut cache = ReadCache::default();
    for name in ReadCache::plan() {
        cache.store(name, json!({}), now, 1_000);
    }
    cache
}

/// How many reads come back by themselves.
fn repeated() -> usize {
    PLAN.iter().filter(|read| read.window != ON_DEMAND).count()
}

/// The gate for changes asks for these two, and nobody else.
#[test]
fn some_reads_are_never_due() {
    let start = Instant::now();
    let mut cache = ReadCache::default();
    for name in ["system_routes", "wifi_schedule"] {
        assert!(!cache.due(start, true).contains(&name));
        cache.fail(name, Failure::Failed, start);
        assert!(!cache.due(start + SLOW * 10, true).contains(&name));
    }
    assert_eq!(cache.net().sync_summary, None);
}

#[test]
fn every_planned_read_has_a_parser_and_is_planned_once() {
    let mut names: Vec<_> = ReadCache::plan().collect();
    for name in &names {
        assert!(
            apply_reply(&mut NetData::default(), name, &json!({})),
            "{name}"
        );
    }
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), PLAN.len());
}

#[test]
fn fast_reads_come_first() {
    let due = ReadCache::default().due(Instant::now(), false);
    assert_eq!(due.len(), repeated());
    assert_eq!(
        due[..5],
        [
            "device_list",
            "client_list_speed",
            "device_list_speed",
            "client_list",
            "wan_lan_status"
        ]
    );
}

#[test]
fn no_read_is_repeated_within_its_window() {
    let start = Instant::now();
    let cache = full(start);
    assert!(cache.due(start + FAST - seconds(1), false).is_empty());
    let fast = cache.due(start + FAST, false);
    assert_eq!(fast.len(), 3);
    assert!(fast.iter().all(|name| ReadCache::is_fast(name)));
    assert_eq!(cache.due(start + LIST - seconds(1), false).len(), 3);
    let with_list = cache.due(start + LIST, false);
    assert_eq!((with_list.len(), with_list[3]), (4, "client_list"));
    assert_eq!(cache.due(start + SLOW - seconds(1), false).len(), 4);
    assert_eq!(cache.due(start + SLOW, false).len(), repeated());
}

/// The user's own refresh does not wait two minutes, but keeps the 30 seconds.
#[test]
fn a_press_on_refresh_reads_the_client_list_too() {
    let start = Instant::now();
    let cache = full(start);
    assert!(cache.due(start + FAST - seconds(1), true).is_empty());
    let due = cache.due(start + FAST, true);
    assert_eq!((due.len(), due.contains(&"client_list")), (4, true));
}

#[test]
fn an_absent_read_is_silent_and_not_asked_again() {
    let start = Instant::now();
    for failure in [Failure::Absent, Failure::NotForUs] {
        let mut cache = full(start);
        cache.fail("mlo", failure, start);
        assert!(!cache.due(start + SLOW * 10, false).contains(&"mlo"));
        assert_eq!(cache.net().sync_summary, None);
    }
}

#[test]
fn the_two_main_lists_are_always_tried_again_and_named() {
    let start = Instant::now();
    let mut cache = ReadCache::default();
    cache.fail("client_list", Failure::NotForUs, start);
    cache.fail("device_list", Failure::Absent, start);
    assert!(!cache.due(start, false).contains(&"client_list"));
    assert_eq!(cache.due(start + FAST, false)[0], "device_list");
    assert!(cache.due(start + LIST, false).contains(&"client_list"));
    assert_eq!(
        cache.net().sync_summary.as_deref(),
        Some("Could not read: Deco units, clients.")
    );
    assert!(!cache.net().clients_reported);
}

#[test]
fn a_failed_read_keeps_its_value_and_does_not_stop_the_others() {
    let start = Instant::now();
    let mut cache = full(start);
    cache.store("upnp", json!({ "enable": true }), start, 1_000);
    let later = start + SLOW;
    cache.fail("upnp", Failure::Failed, later);
    let due = cache.due(later, false);
    assert!(!due.contains(&"upnp") && due.contains(&"doh"));
    let net = cache.net();
    assert_eq!(net.tmp.detail.upnp, Some(true));
    assert_eq!(net.sync_summary.as_deref(), Some("Could not read: UPnP."));

    cache.store("upnp", json!({ "enable": false }), later + SLOW, 2_000);
    let net = cache.net();
    assert_eq!(net.tmp.detail.upnp, Some(false));
    assert_eq!(net.sync_summary, None);
}

#[test]
fn a_read_without_an_answer_waits_before_the_next_try() {
    let start = Instant::now();
    let mut cache = ReadCache::default();
    cache.fail("client_list", Failure::NoAnswer, start);
    assert!(
        !cache
            .due(start + seconds(9), false)
            .contains(&"client_list")
    );
    assert!(
        cache
            .due(start + seconds(10), false)
            .contains(&"client_list")
    );

    let mut cache = full(start);
    let later = start + LIST;
    cache.fail("client_list", Failure::NoAnswer, later);
    assert!(
        !cache
            .due(later + seconds(19), false)
            .contains(&"client_list")
    );
    assert!(
        cache
            .due(later + seconds(20), false)
            .contains(&"client_list")
    );
}

#[test]
fn a_long_list_of_missing_reads_is_counted() {
    let mut cache = ReadCache::default();
    for name in ["mlo", "upnp", "doh", "ddns", "ipv6", "timezone"] {
        cache.fail(name, Failure::Failed, Instant::now());
    }
    assert_eq!(
        cache.net().sync_summary.as_deref(),
        Some("Could not read: MLO network, UPnP, IPv6, encrypted DNS and 2 more.")
    );
}

#[test]
fn the_read_time_is_the_oldest_of_the_fast_reads() {
    let now = Instant::now();
    let mut cache = ReadCache::default();
    assert_eq!(cache.net().pulled_at_unix, None);
    cache.store("upnp", json!({}), now, 5);
    assert_eq!(cache.net().pulled_at_unix, None);
    cache.store("device_list", json!({}), now, 200);
    cache.store("device_list_speed", json!({}), now, 100);
    assert_eq!(cache.net().pulled_at_unix, Some(100));
    // It may be two minutes older.
    cache.store("client_list", json!({}), now, 50);
    assert_eq!(cache.net().pulled_at_unix, Some(100));
}

/// The replies may arrive in any order.
#[test]
fn replies_are_joined_whatever_order_they_arrive_in() {
    let now = Instant::now();
    let mut cache = ReadCache::default();
    let mac = "02-00-5E-10-00-01";
    cache.store(
        "client_list_speed",
        json!({ "client_list_speed": [{ "mac": mac, "down_speed": 7 }] }),
        now,
        1,
    );
    cache.store(
        "client_list",
        json!({ "client_list": [{ "mac": mac, "online": true }] }),
        now,
        1,
    );
    cache.store(
        "device_list",
        json!({ "device_list": [{ "role": "master", "inet_status": "offline" }] }),
        now,
        1,
    );
    cache.store(
        "wan_lan_status",
        json!({ "wan": { "inet_status": "online" } }),
        now,
        1,
    );
    let net = cache.net();
    assert_eq!(net.clients[0].down_kbps, 7.0);
    assert_eq!(net.internet.raw, "offline", "the fast read is newer");
}
