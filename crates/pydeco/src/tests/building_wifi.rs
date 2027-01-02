//! Like `building.rs`, for the changes that cut something for a moment: one device, the
//! guest network, multi-link, ECO mode and the rates of the line.

use serde_json::{Value, json};

use crate::{Change, GuestLimit, Kind, NoChange, RawReply, Read};

const MAC: &str = "02-00-5E-20-00-01";
const SECRET: &str = "c3ludGhldGljLXBhc3N3b3Jk";

type Made = Result<Change, NoChange>;

fn body(made: &Made) -> Value {
    let change = made.as_ref().expect("a change");
    serde_json::from_str(&change.body()).expect("JSON")
}

fn why(made: Made) -> NoChange {
    made.expect_err("no change")
}

fn with(object: &Value, key: &str, value: Value) -> Value {
    let mut object = object.clone();
    object[key] = value;
    object
}

fn without(object: &Value, key: &str) -> Value {
    let mut object = object.clone();
    object.as_object_mut().expect("an object").remove(key);
    object
}

// One device

fn device() -> Value {
    json!({
        "mac": MAC, "name": "VGFibGV0", "client_type": "tablet", "online": true,
        "ip": "192.0.2.101", "interface": "main", "wire_type": "wireless",
        "client_mesh": true, "enable_priority": false, "remain_time": 0,
        "enable_isolation": false, "space_id": "1", "owner_id": "",
        "link_priority": { "band_auto": true, "device_auto": true },
        "linked_device_info": { "device_id": "UNIT", "connection_type": ["band5"] },
        // A key that this app does not know goes back too.
        "access_host": "1",
    })
}

fn list(device: &Value) -> Value {
    json!({ "client_list": [device] })
}

fn units() -> Value {
    json!({ "device_list": [
        { "device_id": "UNIT", "group_status": "connected", "inet_status": "online" },
    ] })
}

fn radios(on: bool) -> Value {
    json!({ "band2_4": { "host": { "enable": true } }, "band5_1": { "host": { "enable": on } } })
}

#[test]
fn a_block_copies_what_the_client_list_says() {
    let blocked = json!({ "client_list": [], "max_count": 1 });
    let change = Change::client_block(&list(&device()), &blocked, "02:00:5e:20:00:01");
    let entry = json!({ "mac": MAC, "name": "VGFibGV0", "client_type": "tablet" });
    let params = json!({ "client_list": [entry] });
    assert_eq!(
        body(&change),
        json!({ "operation": "block", "params": params })
    );
    assert_eq!(change.expect("made").opcode(), 0x4017);

    let full = json!({ "client_list": [{ "mac": "02-00-5E-20-00-09", "name": "WA==", "client_type": "pc" }], "max_count": 1 });
    let make =
        |device: &Value, list_now: &Value| why(Change::client_block(&list(device), list_now, MAC));
    assert_eq!(make(&device(), &full), NoChange::Full);
    assert_eq!(make(&device(), &params), NoChange::Nothing);
    assert_eq!(
        make(&device(), &json!({ "client_list": {} })),
        NoChange::UnknownForm
    );
    for key in ["name", "client_type"] {
        for wrong in [
            without(&device(), key),
            with(&device(), key, json!("")),
            with(&device(), key, json!(1)),
        ] {
            assert_eq!(make(&wrong, &blocked), NoChange::UnknownForm, "{key}");
        }
    }
    let other = with(&device(), "mac", json!("02-00-5E-20-00-08"));
    assert_eq!(make(&other, &blocked), NoChange::Gone);
}

#[test]
fn isolation_needs_the_switch_of_the_network() {
    let network = json!({ "enable": true });
    let change = Change::client_isolated(&list(&device()), &network, MAC, true);
    let entry = json!({
        "enable_isolation": true, "enable_priority": false, "mac": MAC,
        "remain_time": 0, "space_id": "1", "user_set_name_type": false,
    });
    let params = json!({ "client_list": [entry] });
    assert_eq!(
        body(&change),
        json!({ "operation": "set", "params": params })
    );
    let make = |device: &Value, network: Value| {
        why(Change::client_isolated(&list(device), &network, MAC, true))
    };
    let on = || json!({ "enable": true });
    assert_eq!(
        make(&device(), json!({ "enable": false })),
        NoChange::NotIsolating
    );
    assert_eq!(make(&device(), json!({})), NoChange::UnknownForm);
    for (key, value, reason) in [
        ("online", json!(false), NoChange::Offline),
        ("enable_priority", json!(true), NoChange::HasPriority),
        ("remain_time", json!(5), NoChange::HasPriority),
        ("enable_isolation", json!(true), NoChange::Nothing),
        ("enable_isolation", json!("no"), NoChange::UnknownForm),
        ("space_id", json!(1), NoChange::UnknownForm),
    ] {
        assert_eq!(make(&with(&device(), key, value), on()), reason, "{key}");
    }
}

#[test]
fn priority_is_one_hour_or_none() {
    let qos = json!({ "enable": true, "has_set_bandwidth": true });
    let entry = |on: bool, left: i64| {
        json!({ "operation": "set", "params": { "client_list": [{
            "client_type": "tablet", "enable_priority": on, "mac": MAC,
            "remain_time": left, "space_id": "1", "user_set_name_type": false,
        }] } })
    };
    let on = Change::client_priority(&list(&device()), &qos, MAC, true);
    assert_eq!(body(&on), entry(true, 3600));
    let mut first = with(&device(), "enable_priority", json!(true));
    first["remain_time"] = 1200.into();
    // Off needs no rates.
    let off = Change::client_priority(&list(&first), &json!({}), MAC, false);
    assert_eq!(body(&off), entry(false, -1));

    // The time runs down, and off reads back as 0.
    let on = on.expect("made");
    for (left, shown) in [(3600, true), (1, true), (3601, false), (0, false)] {
        first["remain_time"] = left.into();
        let now = Kind::ClientPriority.view(&list(&first), MAC).expect("it");
        assert_eq!(on.kind().shows(&now, on.wanted()), shown, "{left}");
    }
    let off = off.expect("made");
    let now = Kind::ClientPriority
        .view(&list(&device()), MAC)
        .expect("it");
    assert!(off.kind().shows(&now, off.wanted()));

    for qos in [
        json!({ "enable": false, "has_set_bandwidth": true }),
        json!({ "enable": true, "has_set_bandwidth": false }),
        json!({ "enable": true }),
    ] {
        let made = Change::client_priority(&list(&device()), &qos, MAC, true);
        assert_eq!(why(made), NoChange::NoRates);
    }
    let mut full = json!({ "client_list": [device(), first], "priority_count_max": 1 });
    full["client_list"][1]["mac"] = "02-00-5E-20-00-02".into();
    let made = Change::client_priority(&full, &qos, MAC, true);
    assert_eq!(why(made), NoChange::Full);
}

#[test]
fn a_device_is_only_tied_to_where_it_is() {
    let change = Change::client_link(&list(&device()), &units(), &radios(true), MAC, true);
    let pin = json!({
        "band_auto": false, "device_auto": false, "band": ["band5"], "device_id": "UNIT",
    });
    let pinned = with(&device(), "link_priority", pin);
    assert_eq!(
        body(&change),
        json!({ "operation": "set", "params": { "client_list": [pinned] } })
    );
    let back = Change::client_link(&list(&pinned), &json!({}), &json!({}), MAC, false);
    assert_eq!(
        body(&back),
        json!({ "operation": "set", "params": { "client_list": [device()] } })
    );
    let make = |device: &Value, units: &Value, wifi: &Value| {
        why(Change::client_link(&list(device), units, wifi, MAC, true))
    };
    assert_eq!(make(&pinned, &units(), &radios(true)), NoChange::Nothing);
    assert_eq!(make(&device(), &units(), &radios(false)), NoChange::NoPlace);
    let mut offline = units();
    offline["device_list"][0]["inet_status"] = "offline".into();
    assert_eq!(make(&device(), &offline, &radios(true)), NoChange::NoPlace);
    let info = |bands: Value| json!({ "device_id": "UNIT", "connection_type": bands });
    for (key, value, reason) in [
        ("online", json!(false), NoChange::Offline),
        ("wire_type", json!("wired"), NoChange::NoPlace),
        (
            "linked_device_info",
            info(json!(["band6"])),
            NoChange::NoPlace,
        ),
        (
            "linked_device_info",
            info(json!(["band2_4", "band5"])),
            NoChange::NoPlace,
        ),
        ("linked_device_info", json!(null), NoChange::NoPlace),
        ("link_priority", json!({}), NoChange::UnknownForm),
        ("enable_priority", json!(true), NoChange::HasPriority),
    ] {
        let device = with(&device(), key, value);
        assert_eq!(make(&device, &units(), &radios(true)), reason, "{key}");
    }
    let unknown = without(&device(), "link_priority");
    let back = Change::client_link(&list(&unknown), &units(), &radios(true), MAC, false);
    assert_eq!(why(back), NoChange::UnknownForm);
}

// The guest network

fn guest() -> Value {
    json!({
        "enable": false, "ssid": "R3Vlc3Rz", "password": SECRET, "encryption_mode": "wpa2",
        "access_duration": "-1", "remain_time": "-1", "host_isolation": true,
        "bandwidth_limit": {
            "enable": false, "downstream_bandwidth": "-1", "upstream_bandwidth": "-1",
        },
    })
}

fn wifi(guest: &Value) -> Value {
    let band = json!({
        "host": { "enable": true, "ssid": "SG9tZQ==", "password": SECRET },
        "iot": { "enable": false }, "radio": { "channel": "0" }, "backhaul": { "channel": 44 },
        "guest": guest,
    });
    json!({ "band2_4": band, "band5_1": band, "band5_2": { "guest": [] } })
}

/// The body names both bands, and `guest` alone.
fn on_both(made: &Made, part: &Value) {
    let params = json!({ "band2_4": { "guest": part }, "band5_1": { "guest": part } });
    assert_eq!(body(made), json!({ "operation": "set", "params": params }));
    assert_eq!(made.as_ref().map(Change::opcode), Ok(0x4008));
}

#[test]
fn guests_get_only_the_part_that_changes() {
    let now = wifi(&guest());
    on_both(&Change::guest_power(&now, true), &json!({ "enable": true }));
    on_both(
        &Change::guest_time(&now, 3600),
        &json!({ "access_duration": 3600 }),
    );
    on_both(
        &Change::guest_isolation(&now, false),
        &json!({ "host_isolation": false }),
    );
    assert_eq!(why(Change::guest_power(&now, false)), NoChange::Nothing);
    assert_eq!(why(Change::guest_time(&now, -1)), NoChange::Nothing);
    assert_eq!(why(Change::guest_isolation(&now, true)), NoChange::Nothing);
    for seconds in [0, 1, 7200] {
        let made = Change::guest_time(&now, seconds);
        assert_eq!(why(made), NoChange::NotAllowed);
    }
    let nameless = wifi(&with(&guest(), "ssid", json!("")));
    assert_eq!(why(Change::guest_power(&nameless, true)), NoChange::NoName);
    let on = wifi(&with(&guest(), "enable", json!(true)));
    assert_eq!(why(Change::guest_isolation(&on, false)), NoChange::GuestOn);
    for wrong in [
        wifi(&without(&guest(), "enable")),
        wifi(&with(&guest(), "enable", json!("false"))),
        wifi(&json!("none")),
        wifi(&json!([])),
        json!([]),
    ] {
        let made = Change::guest_power(&wrong, true);
        assert_eq!(why(made), NoChange::UnknownForm, "{wrong}");
    }
    // The answer comes back as text.
    let change = Change::guest_time(&now, 3600).expect("made");
    let after = wifi(&with(&guest(), "access_duration", json!("3600")));
    let view = Kind::GuestTime.view(&after, "").expect("it");
    assert!(change.kind().shows(&view, change.wanted()));
}

/// WCT-056a and Q-54.
#[test]
fn a_separate_guest_network_is_left_alone() {
    let on_6 = |separate: Value| {
        let mut now = wifi(&guest());
        now["band6"] = json!({ "host": { "enable": true }, "guest": guest() });
        now["band6"]["guest"]["is_separate"] = separate;
        now
    };
    let change = Change::guest_power(&on_6(json!(true)), true);
    on_both(&change, &json!({ "enable": true }));
    // It has to stay as it is.
    assert_eq!(change.expect("made").wanted()["band6"], false);
    let together = Change::guest_power(&on_6(json!(false)), true);
    assert_eq!(
        body(&together)["params"]["band6"],
        json!({ "guest": { "enable": true } })
    );
    for wrong in [json!("true"), json!(1), json!(null)] {
        let made = Change::guest_power(&on_6(wrong), true);
        assert_eq!(why(made), NoChange::UnknownForm);
    }
    let mut unknown = on_6(json!(true));
    unknown["band6"]["guest"] = guest();
    let limit = GuestLimit {
        on: false,
        down: 5000,
        up: 5000,
    };
    for made in [
        Change::guest_power(&unknown, true),
        Change::guest_time(&unknown, 3600),
        Change::guest_isolation(&unknown, false),
        Change::guest_limit(&RawReply::new(unknown.clone()), limit),
    ] {
        assert_eq!(why(made), NoChange::SixGhz);
    }
    let only_separate = json!({ "band6": on_6(json!(true))["band6"] });
    assert_eq!(
        why(Change::guest_power(&only_separate, true)),
        NoChange::UnknownForm
    );
}

#[test]
fn a_guest_limit_repeats_the_password_and_sends_numbers() {
    let limit = |on: bool, down: i64, up: i64| GuestLimit { on, down, up };
    let raw = |guest: &Value| RawReply::new(wifi(guest));
    let change = Change::guest_limit(&raw(&guest()), limit(true, 20_000, 1000));
    let mut part = json!({
        "ssid": "R3Vlc3Rz", "password": SECRET, "enable": false, "encryption_mode": "wpa2",
        "bandwidth_limit": {
            "enable": true, "downstream_bandwidth": 20_000, "upstream_bandwidth": 1000,
        },
    });
    on_both(&change, &part);
    let with_vlan = with(&guest(), "vlan_id", json!(7));
    part["vlan_id"] = 7.into();
    on_both(
        &Change::guest_limit(&raw(&with_vlan), limit(true, 20_000, 1000)),
        &part,
    );
    let change = change.expect("made");
    let shown = format!("{change:?} {} {}", change.before(), change.wanted());
    assert!(!shown.contains(SECRET) && !shown.contains("password"));

    for wrong in [
        limit(true, -1, 1000),
        limit(true, 999, 1000),
        limit(true, 1000, 1_000_001),
        limit(false, 0, -1),
    ] {
        let made = Change::guest_limit(&raw(&guest()), wrong);
        assert_eq!(why(made), NoChange::NotAllowed, "{wrong:?}");
    }
    let same = Change::guest_limit(&raw(&guest()), limit(false, -1, -1));
    assert_eq!(why(same), NoChange::Nothing);
    let on = with(&guest(), "enable", json!(true));
    let made = Change::guest_limit(&raw(&on), limit(true, 1000, 1000));
    assert_eq!(why(made), NoChange::GuestOn);
    for key in ["ssid", "password", "encryption_mode", "bandwidth_limit"] {
        let made = Change::guest_limit(&raw(&without(&guest(), key)), limit(true, 1000, 1000));
        assert_eq!(why(made), NoChange::UnknownForm, "{key}");
    }
}

// Multi-link

fn mlo() -> Value {
    json!({
        "enable": false, "ssid": "TUxP", "password": SECRET, "encryption_mode": "wpa3",
        "band": ["band6", "band5"], "band_list": ["band2_4", "band5", "band6"],
    })
}

/// WCT-056b: a body that lacks a key switches it off.
#[test]
fn multi_link_goes_back_whole() {
    let raw = |mlo: &Value| RawReply::new(json!({ "mlo": mlo }));
    let bands = |all: &[&str]| all.iter().map(|&it| it.to_owned()).collect::<Vec<_>>();
    let change = Change::mlo(&raw(&mlo()), true, &bands(&["band6", "band5"]));
    let mut whole = without(&mlo(), "band_list");
    whole["enable"] = true.into();
    whole["band"] = json!(["band5", "band6"]);
    assert_eq!(
        body(&change),
        json!({ "operation": "set", "params": { "mlo": whole } })
    );
    let change = change.expect("made");
    assert_eq!(change.opcode(), 0x43B1);
    let shown = format!("{change:?} {} {}", change.before(), change.wanted());
    assert!(!shown.contains(SECRET) && !shown.contains("password"));
    // The order of the bands says nothing.
    let after = RawReply::new(json!({ "mlo": with(&mlo(), "enable", json!(true)) }));
    let view = Kind::Mlo.view(&after.without_secrets(), "").expect("it");
    assert!(change.kind().shows(&view, change.wanted()));
    // What the partial body of other apps does: off, and no bands.
    let wiped = json!({ "mlo": with(&mlo(), "band", json!([])) });
    let view = Kind::Mlo.view(&RawReply::new(wiped).without_secrets(), "");
    assert!(!change.kind().shows(&view.expect("it"), change.wanted()));

    for wrong in [
        &["band5"][..],
        &[],
        &["band5", "band9"],
        &["band5", "band5"],
    ] {
        let made = Change::mlo(&raw(&mlo()), true, &bands(wrong));
        assert_eq!(why(made), NoChange::NotAllowed, "{wrong:?}");
    }
    let both = bands(&["band5", "band6"]);
    let made = Change::mlo(&raw(&mlo()), false, &both);
    assert_eq!(why(made), NoChange::Nothing);
    let nameless = with(&mlo(), "ssid", json!(""));
    assert_eq!(
        why(Change::mlo(&raw(&nameless), true, &both)),
        NoChange::NoName
    );
    for wrong in [
        without(&mlo(), "enable"),
        without(&mlo(), "password"),
        without(&mlo(), "band"),
        with(&mlo(), "band", json!("band5")),
        json!([]),
    ] {
        let made = Change::mlo(&raw(&wrong), true, &both);
        assert_eq!(why(made), NoChange::UnknownForm, "{wrong}");
    }
}

// ECO mode

#[test]
fn eco_mode_is_off_or_on_all_day() {
    let power = json!({
        "type": "low_power", "schedule_mode": "custom", "time_begin": 1380, "time_end": 360,
    });
    let now = json!({
        "enable": false, "has_set_eco_mode": false, "power_mode": power,
        "duration": { "eco_mode_duration": 7 },
    });
    let mut on = now.clone();
    on["enable"] = true.into();
    on["has_set_eco_mode"] = true.into();
    on["power_mode"]["schedule_mode"] = "all_day".into();
    let change = Change::eco_mode(&now, true);
    assert_eq!(body(&change), json!({ "operation": "set", "params": on }));
    // The counters move, and only they.
    let change = change.expect("made");
    let mut after = on.clone();
    after["duration"]["eco_mode_duration"] = 9.into();
    let view = Kind::EcoMode.view(&after, "").expect("it");
    assert!(change.kind().shows(&view, change.wanted()));

    // Off repeats the hours that somebody else has set.
    let custom = with(&now, "enable", json!(true));
    let mut off = now.clone();
    off["has_set_eco_mode"] = true.into();
    let change = Change::eco_mode(&custom, false);
    assert_eq!(body(&change), json!({ "operation": "set", "params": off }));
    assert_eq!(why(Change::eco_mode(&now, false)), NoChange::Nothing);

    let power = |key: &str, value: Value| with(&now, "power_mode", with(&power, key, value));
    for wrong in [
        without(&now, "duration"),
        without(&now, "has_set_eco_mode"),
        with(&now, "more", json!(1)),
        with(&now, "duration", json!(1)),
        power("time_begin", json!("1380")),
        power("time_begin", json!(1440)),
        power("time_end", json!(1380)),
        power("more", json!(1)),
    ] {
        let made = Change::eco_mode(&wrong, true);
        assert_eq!(why(made), NoChange::UnknownForm, "{wrong}");
    }
}

// The rates of the line

#[test]
fn rates_change_only_while_qos_is_on() {
    let now = json!({
        "enable": true, "has_set_bandwidth": true,
        "upstream_bandwidth": 51_200, "downstream_bandwidth": 102_400,
        "upstream_bandwidth_max": 1_024_000, "downstream_bandwidth_max": 2_048_000,
    });
    let change = Change::qos_rates(&now, 204_800, 1024);
    let mut params = with(&now, "bandwidth_mode", json!("custom"));
    params["downstream_bandwidth"] = 204_800.into();
    params["upstream_bandwidth"] = 1024.into();
    assert_eq!(
        body(&change),
        json!({ "operation": "set", "params": params })
    );
    for (down, up, reason) in [
        (102_400, 51_200, NoChange::Nothing),
        (1023, 51_200, NoChange::NotAllowed),
        (102_400, 1023, NoChange::NotAllowed),
        (2_048_001, 51_200, NoChange::NotAllowed),
        (102_400, 1_024_001, NoChange::NotAllowed),
    ] {
        assert_eq!(why(Change::qos_rates(&now, down, up)), reason);
    }
    let off = with(&now, "enable", json!(false));
    let made = Change::qos_rates(&off, 2048, 2048);
    assert_eq!(why(made), NoChange::QosOff);
    for wrong in [
        without(&now, "upstream_bandwidth_max"),
        with(&now, "downstream_bandwidth_max", json!(0)),
        with(&now, "downstream_bandwidth_max", json!("2048000")),
        without(&now, "enable"),
    ] {
        let made = Change::qos_rates(&wrong, 2048, 2048);
        assert_eq!(why(made), NoChange::UnknownForm, "{wrong}");
    }
}

/// No change of Wi-Fi can name anything but guests, and all three are read back there.
#[test]
fn every_wifi_change_is_read_back() {
    for (kind, read) in [
        (Kind::GuestPower, Read::WifiBandsInfo),
        (Kind::GuestLimit, Read::WifiBandsInfo),
        (Kind::Mlo, Read::Mlo),
        (Kind::EcoMode, Read::EcoMode),
        (Kind::ClientBlock, Read::BlockedList),
        (Kind::QosRates, Read::QosBandwidth),
    ] {
        assert_eq!(kind.read(), read);
    }
    let known = crate::main_wifi(&wifi(&guest())).expect("it");
    assert_eq!(known, json!({ "band2_4": true, "band5_1": true }));
}
