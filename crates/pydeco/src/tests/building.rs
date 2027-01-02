//! The exact body of every change that is more than a switch, and every form that is
//! refused. Expected bodies come from section 5 of `safe-writes-implementation.md`.

use std::net::Ipv4Addr;

use serde_json::{Value, json};

use crate::{AppMode, Change, Kind, NoChange, Read, Route};

const MAC: &str = "02-00-5E-20-00-01";
const OTHER: &str = "02-00-5E-20-00-02";

type Made = Result<Change, NoChange>;

fn body(made: &Made) -> Value {
    let change = made.as_ref().expect("a change");
    serde_json::from_str(&change.body()).expect("JSON")
}

fn why(made: Made) -> NoChange {
    made.expect_err("no change")
}

/// The form with `key` left out, with another type, and with a key more.
fn spoiled(entry: &Value, keys: &[&str]) -> Vec<Value> {
    let mut all = Vec::new();
    for key in keys {
        let mut without = entry.clone();
        without.as_object_mut().expect("an object").remove(*key);
        all.push(without);
        let mut other = entry.clone();
        other[*key] = json!([1]);
        all.push(other);
    }
    all
}

// The status light

#[test]
fn the_light_goes_off_with_its_night_mode() {
    let minutes = [json!(1320), json!("1320")];
    for begin in minutes {
        for newer in [false, true] {
            let mut now = json!({
                "enable": true,
                "enable_night_mode": true,
                "time_begin": begin,
                "time_end": 420,
            });
            if newer {
                now["led_individual_control"] = false.into();
                now["schedule"] = json!([]);
            }
            let mut off = now.clone();
            off["enable"] = false.into();
            off["enable_night_mode"] = false.into();
            let change = Change::led_power(&now, false);
            assert_eq!(body(&change), json!({ "operation": "set", "params": off }));
            assert_eq!(change.expect("made").opcode(), 0x401B);
            let mut on = off.clone();
            on["enable"] = true.into();
            let change = Change::led_power(&off, true);
            assert_eq!(body(&change), json!({ "operation": "set", "params": on }));
            assert_eq!(why(Change::led_power(&now, true)), NoChange::Nothing);
            // The older form is enough for night mode too.
            assert!(Change::night_mode(&now, false).is_ok());
        }
    }
    let now = json!({
        "enable": true, "enable_night_mode": false, "time_begin": 1, "time_end": 2,
    });
    for form in spoiled(
        &now,
        &["enable", "enable_night_mode", "time_begin", "time_end"],
    ) {
        assert_eq!(why(Change::led_power(&form, false)), NoChange::UnknownForm);
    }
}

// The place of a Deco

#[test]
fn a_deco_moves_from_one_known_place_to_another() {
    let units = json!({ "device_list": [
        { "device_id": "A", "nickname": "office", "mac": MAC },
        { "device_id": "B", "nickname": "custom", "custom_nickname": "TG9mdA==" },
        { "device_id": "C", "nickname": "garden" },
        { "device_id": "D" },
    ] });
    let change = Change::unit_location(&units, "A", "kitchen");
    let expected = json!({ "device_id": "A", "nickname": "kitchen" });
    assert_eq!(
        body(&change),
        json!({ "operation": "set", "params": expected })
    );
    let change = change.expect("made");
    assert_eq!((change.opcode(), change.target()), (0x4003, "A"));
    assert_eq!(change.wanted(), &expected);
    for (id, place, reason) in [
        ("A", "office", NoChange::Nothing),
        ("A", "garden", NoChange::NotAllowed),
        ("A", "custom", NoChange::NotAllowed),
        ("B", "kitchen", NoChange::OwnName),
        ("C", "kitchen", NoChange::OwnName),
        ("D", "kitchen", NoChange::UnknownForm),
        ("E", "kitchen", NoChange::Gone),
        ("", "kitchen", NoChange::Gone),
    ] {
        assert_eq!(why(Change::unit_location(&units, id, place)), reason);
    }
}

// One device

fn device() -> Value {
    json!({
        "mac": MAC,
        "name": "VGFibGV0",
        "client_type": "tablet",
        "online": true,
        "ip": "192.0.2.101",
        "interface": "main",
        "client_mesh": true,
        "enable_priority": false,
        "remain_time": 0,
        "enable_isolation": false,
        "space_id": "1",
        "owner_id": "",
    })
}

fn devices(one: &Value) -> Value {
    let other = json!({ "mac": OTHER, "name": "WA==" });
    json!({ "client_list": [other, one] })
}

fn changed(key: &str, value: Value) -> Value {
    let mut device = device();
    device[key] = value;
    devices(&device)
}

#[test]
fn a_rename_says_that_the_user_did_it() {
    let list = devices(&device());
    // The page may write the address in another way. The router gets its own.
    let change = Change::client_name(&list, "02:00:5e:20:00:01", "Küche");
    let entry = json!({
        "mac": MAC,
        "name": "S8O8Y2hl",
        "user_set_name_type": true,
        "client_type": "tablet",
        "enable_priority": false,
        "remain_time": 0,
        "space_id": "1",
    });
    let params = json!({ "client_list": [entry] });
    assert_eq!(
        body(&change),
        json!({ "operation": "set", "params": params })
    );
    assert_eq!(change.as_ref().map(Change::opcode), Ok(0x4013));
    assert_eq!(change.expect("made").wanted()["name"], "S8O8Y2hl");

    for bad in ["", " ", " a", "a ", "a\nb", "a\0", &"a".repeat(65)] {
        let refused = why(Change::client_name(&list, MAC, bad));
        assert_eq!(refused, NoChange::NotAllowed, "{bad:?}");
    }
    assert!(Change::client_name(&list, MAC, &"a".repeat(64)).is_ok());
    let same = why(Change::client_name(&list, MAC, "Tablet"));
    assert_eq!(same, NoChange::Nothing);
    let keys = [
        "name",
        "client_type",
        "enable_priority",
        "remain_time",
        "space_id",
    ];
    for form in spoiled(&device(), &keys) {
        let refused = why(Change::client_name(&devices(&form), MAC, "New"));
        assert_eq!(refused, NoChange::UnknownForm, "{form}");
    }
}

#[test]
fn mesh_steering_needs_a_device_that_is_online() {
    let change = Change::client_mesh(&devices(&device()), MAC, false);
    let entry = json!({
        "client_mesh": false,
        "client_type": "tablet",
        "enable_priority": false,
        "mac": MAC,
        "name": "VGFibGV0",
        "owner_id": "",
        "remain_time": 0,
        "space_id": "1",
        "user_set_name_type": false,
    });
    let params = json!({ "client_list": [entry] });
    assert_eq!(
        body(&change),
        json!({ "operation": "set", "params": params })
    );
    let refused = |list: &Value, on| why(Change::client_mesh(list, MAC, on));
    assert_eq!(refused(&devices(&device()), true), NoChange::Nothing);
    let offline = changed("online", false.into());
    assert_eq!(refused(&offline, false), NoChange::Offline);
    for key in ["client_mesh", "owner_id", "space_id", "name", "remain_time"] {
        let odd = changed(key, json!([1]));
        assert_eq!(refused(&odd, false), NoChange::UnknownForm, "{key}");
    }
}

/// WCT-037.
#[test]
fn a_device_with_priority_is_left_alone() {
    for list in [
        changed("enable_priority", true.into()),
        changed("remain_time", 1200.into()),
    ] {
        let name = why(Change::client_name(&list, MAC, "New"));
        let mesh = why(Change::client_mesh(&list, MAC, false));
        assert_eq!((name, mesh), (NoChange::HasPriority, NoChange::HasPriority));
    }
}

#[test]
fn a_device_has_to_be_in_the_list_once() {
    let gone = json!({ "client_list": [] });
    assert_eq!(why(Change::client_name(&gone, MAC, "New")), NoChange::Gone);
    let twice = json!({ "client_list": [device(), device()] });
    let twice = why(Change::client_name(&twice, MAC, "New"));
    assert_eq!(twice, NoChange::UnknownForm);
    for list in [json!({}), json!([]), json!({ "client_list": {} })] {
        let none = why(Change::client_name(&list, MAC, "New"));
        assert_eq!(none, NoChange::UnknownForm);
    }
}

/// WCT-038: nothing else about the device may have changed. What moves by itself, or
/// is only told while it is online, does not count.
#[test]
fn a_read_back_looks_at_the_whole_device() {
    let change = Change::client_name(&devices(&device()), MAC, "New").expect("made");
    let kind = change.kind();
    let shows = |list: &Value| {
        let now = kind.view(list, change.target()).expect("the device");
        kind.shows(&now, change.wanted())
    };
    let mut done = device();
    done["name"] = "TmV3".into();
    assert!(shows(&devices(&done)));
    done["online"] = false.into();
    done["ip"] = "".into();
    done["remain_time"] = (-1).into();
    done.as_object_mut()
        .expect("an object")
        .remove("client_mesh");
    assert!(shows(&devices(&done)));
    for (key, value) in [
        ("name", json!("T2xk")),
        ("client_type", json!("phone")),
        ("enable_priority", json!(true)),
        ("remain_time", json!(60)),
        ("enable_isolation", json!(true)),
        ("client_mesh", json!(false)),
        ("space_id", json!("2")),
        ("owner_id", json!("7")),
        ("interface", json!("guest")),
    ] {
        let mut odd = done.clone();
        odd[key] = value;
        assert!(!shows(&devices(&odd)), "{key}");
    }
    assert_eq!(kind.view(&json!({ "client_list": [] }), MAC), None);
    // A mesh change has to be visible.
    let mesh = Change::client_mesh(&devices(&device()), MAC, false).expect("made");
    let hidden = mesh.kind().view(&devices(&done), MAC).expect("the device");
    assert!(!mesh.kind().shows(&hidden, mesh.wanted()));
}

// Blocked devices

#[test]
fn an_unblock_names_the_device_as_the_router_does() {
    let entry = |mac: &str| json!({ "mac": mac, "name": "WA==", "client_type": "pc" });
    let list = json!({ "max_count": 128, "client_list": [entry(MAC), entry(OTHER)] });
    let change = Change::client_unblock(&list, MAC);
    let expected = json!({ "operation": "unblock", "params": { "client_list": [MAC] } });
    assert_eq!(body(&change), expected);
    let change = change.expect("made");
    assert_eq!(change.opcode(), 0x4019);
    let view = |list: &Value| change.kind().view(list, "");
    let left = json!({ "client_list": [entry(OTHER)] });
    assert_eq!(view(&left).as_ref(), Some(change.wanted()));
    assert_ne!(view(&list).as_ref(), Some(change.wanted()));
    assert_eq!(view(&json!({})), Some(json!([])), "nobody is blocked");
    assert_eq!(why(Change::client_unblock(&left, MAC)), NoChange::Gone);
    assert_eq!(why(Change::client_unblock(&json!({}), MAC)), NoChange::Gone);
    for form in spoiled(&entry(MAC), &["name", "client_type"]) {
        let list = json!({ "client_list": [form] });
        let refused = why(Change::client_unblock(&list, MAC));
        assert_eq!(refused, NoChange::UnknownForm);
    }
}

// Reserved addresses

const fn ip(last: u8) -> Ipv4Addr {
    Ipv4Addr::new(192, 0, 2, last)
}

#[test]
fn a_reservation_is_added_changed_and_removed() {
    let list = json!({ "reservation_list_max_count": 2, "reservation_list": [
        { "mac": MAC, "ip": "192.0.2.50", "name": "Desk" },
    ] });
    let add = Change::reservation_add(&list, OTHER, ip(51));
    let entry = json!({ "mac": OTHER, "ip": "192.0.2.51" });
    let expected = json!({ "operation": "add", "params": { "reservation_list": [entry] } });
    assert_eq!(body(&add), expected);
    let edit = Change::reservation_edit(&list, MAC, ip(50), ip(60));
    let expected = json!({ "operation": "edit", "params": {
        "original_mac": MAC, "original_ip": "192.0.2.50", "mac": MAC, "ip": "192.0.2.60",
    } });
    assert_eq!(body(&edit), expected);
    let remove = Change::reservation_remove(&list, MAC);
    let expected = json!({ "operation": "remove", "params": { "reservation_list": [MAC] } });
    assert_eq!(body(&remove), expected);
    let numbers = [&add, &edit, &remove].map(|it| it.as_ref().expect("made").opcode());
    assert_eq!(numbers, [0x40C1, 0x40C2, 0x40C3]);

    // The order and the way a MAC is written do not matter on the way back.
    let now = json!({ "reservation_list": [
        { "mac": OTHER.to_lowercase(), "ip": "192.0.2.51" },
        { "mac": MAC, "ip": "192.0.2.50" },
    ] });
    let add = add.expect("made");
    assert_eq!(add.kind().view(&now, "").as_ref(), Some(add.wanted()));

    for (made, reason) in [
        (
            Change::reservation_add(&list, MAC, ip(70)),
            NoChange::Nothing,
        ),
        (
            Change::reservation_add(&now, "02-00", ip(70)),
            NoChange::NotAllowed,
        ),
        (
            Change::reservation_edit(&list, MAC, ip(50), ip(50)),
            NoChange::Nothing,
        ),
        (
            Change::reservation_edit(&list, MAC, ip(49), ip(60)),
            NoChange::Gone,
        ),
        (
            Change::reservation_edit(&list, OTHER, ip(50), ip(60)),
            NoChange::Gone,
        ),
        (Change::reservation_remove(&list, OTHER), NoChange::Gone),
    ] {
        assert_eq!(why(made), reason);
    }
    let mut full = list;
    full["reservation_list_max_count"] = 1.into();
    let refused = why(Change::reservation_add(&full, OTHER, ip(51)));
    assert_eq!(refused, NoChange::Full);
    for odd in [
        json!({}),
        json!({ "reservation_list": [{ "mac": MAC }] }),
        json!({ "reservation_list": [{ "mac": MAC, "ip": "192.0.2.50", "id": 1 }] }),
        json!({ "reservation_list": [], "reservation_list_max_count": "64" }),
    ] {
        let refused = why(Change::reservation_add(&odd, OTHER, ip(51)));
        assert_eq!(refused, NoChange::UnknownForm, "{odd}");
    }
}

// Static routes

fn route(network: [u8; 4], mask: [u8; 4]) -> Route {
    Route {
        name: "Lab".into(),
        network: network.into(),
        mask: mask.into(),
        gateway: ip(9),
    }
}

fn old_route() -> Value {
    json!({
        "id": "3", "enable": true, "name": "Old", "ip": "10.1.0.0",
        "mask": "255.255.0.0", "gateway": "192.0.2.9", "interface": "lan",
    })
}

fn routes(all: &[Value]) -> Value {
    json!({ "max_count": 32, "interface": ["lan", "internet"], "route_static_list": all })
}

#[test]
fn a_route_is_added_changed_and_removed() {
    let list = routes(&[old_route()]);
    let new = route([10, 2, 0, 0], [255, 255, 0, 0]);
    let add = Change::route_add(&list, &new);
    let params = json!({
        "enable": true, "name": "Lab", "ip": "10.2.0.0", "mask": "255.255.0.0",
        "gateway": "192.0.2.9", "interface": "lan",
    });
    assert_eq!(body(&add), json!({ "operation": "add", "params": params }));
    let edit = Change::route_edit(&list, "3", &new, false);
    let mut params = params;
    params["id"] = "3".into();
    params["enable"] = false.into();
    assert_eq!(
        body(&edit),
        json!({ "operation": "edit", "params": params })
    );
    let remove = Change::route_remove(&list, "3");
    let params = json!({ "route_static_id_list": ["3"] });
    assert_eq!(
        body(&remove),
        json!({ "operation": "remove", "params": params })
    );
    let numbers = [&add, &edit, &remove].map(|it| it.as_ref().expect("made").opcode());
    assert_eq!(numbers, [0x4299, 0x4297, 0x4296]);

    // WCT-016, WCT-110: a new number, and a name in Base64.
    let add = add.expect("made");
    let mut came = old_route();
    came["id"] = "8".into();
    came["name"] = "TGFi".into();
    came["ip"] = "10.2.0.0".into();
    let now = routes(&[came, old_route()]);
    let view = add.kind().view(&now, "").expect("known");
    assert!(add.kind().shows(&view, add.wanted()));
    let before = add.kind().view(&list, "").expect("known");
    assert!(!add.kind().shows(&before, add.wanted()));
}

/// WCT-113: whoever asks, no traffic to the internet is led away.
#[test]
fn only_private_destinations_are_sent() {
    let list = routes(&[old_route()]);
    for (network, mask, reason) in [
        (
            [203, 0, 113, 0],
            [255, 255, 255, 0],
            NoChange::PublicDestination,
        ),
        (
            [8, 8, 8, 8],
            [255, 255, 255, 255],
            NoChange::PublicDestination,
        ),
        // Larger than the private block that it starts in.
        ([172, 0, 0, 0], [255, 0, 0, 0], NoChange::PublicDestination),
        (
            [192, 168, 0, 0],
            [255, 254, 0, 0],
            NoChange::PublicDestination,
        ),
        ([0, 0, 0, 0], [0, 0, 0, 0], NoChange::NotAllowed),
        ([10, 0, 0, 0], [254, 0, 0, 0], NoChange::NotAllowed),
        ([10, 0, 0, 1], [255, 255, 255, 0], NoChange::NotAllowed),
        ([10, 2, 0, 0], [255, 0, 255, 0], NoChange::NotAllowed),
    ] {
        let refused = why(Change::route_add(&list, &route(network, mask)));
        assert_eq!(refused, reason, "{network:?}");
        let refused = why(Change::route_edit(&list, "3", &route(network, mask), true));
        assert_eq!(refused, reason, "{network:?}");
    }
    for (network, mask) in [
        ([10, 0, 0, 0], [255, 0, 0, 0]),
        ([172, 31, 0, 0], [255, 255, 0, 0]),
        ([192, 168, 9, 0], [255, 255, 255, 0]),
        ([100, 127, 0, 0], [255, 255, 0, 0]),
        ([169, 254, 7, 7], [255, 255, 255, 255]),
    ] {
        assert!(Change::route_add(&list, &route(network, mask)).is_ok());
    }
    // One that is there already stays as it is too, because an undo is impossible.
    let mut public = old_route();
    public["ip"] = "203.0.0.0".into();
    let mut outside = old_route();
    outside["interface"] = "internet".into();
    for there in [public, outside] {
        let list = routes(&[there]);
        let new = route([10, 2, 0, 0], [255, 255, 0, 0]);
        let edit = why(Change::route_edit(&list, "3", &new, true));
        let remove = why(Change::route_remove(&list, "3"));
        let reason = NoChange::PublicDestination;
        assert_eq!((edit, remove), (reason, reason));
    }
}

#[test]
fn a_route_in_another_form_is_refused() {
    let new = route([10, 2, 0, 0], [255, 255, 0, 0]);
    // As the BE63 answers.
    let be63 = json!({ "route_static_list": [{
        "name": "Lab Subnet", "network": "10.20.0.0", "mask": "255.255.255.0",
        "gateway": "192.0.2.254", "interface": "LAN", "enable": true,
    }] });
    let mut forms = vec![
        be63,
        json!({ "route_static_list": [] }),
        json!({ "interface": ["internet"], "route_static_list": [] }),
        json!({ "interface": ["lan"] }),
    ];
    for form in spoiled(&old_route(), &ROUTE_KEYS) {
        forms.push(routes(&[form]));
    }
    let mut more = old_route();
    more["metric"] = 1.into();
    forms.push(routes(&[more]));
    for form in forms {
        let refused = why(Change::route_add(&form, &new));
        assert_eq!(refused, NoChange::UnknownForm, "{form}");
    }
    assert!(Change::route_add(&routes(&[]), &new).is_ok());

    let list = routes(&[old_route()]);
    let mut same_name = new.clone();
    same_name.name = "Old".into();
    let same_network = route([10, 1, 0, 0], [255, 255, 0, 0]);
    let mut long = new.clone();
    long.name = "a".repeat(33);
    for (bad, reason) in [
        (same_name, NoChange::Taken),
        (same_network.clone(), NoChange::Taken),
        (long, NoChange::NotAllowed),
    ] {
        assert_eq!(why(Change::route_add(&list, &bad)), reason);
    }
    // Its own network is no second one.
    assert!(Change::route_edit(&list, "3", &same_network, true).is_ok());
    let mut same = same_network;
    same.name = "Old".into();
    let nothing = why(Change::route_edit(&list, "3", &same, true));
    assert_eq!(nothing, NoChange::Nothing);
    let gone = why(Change::route_remove(&list, "4"));
    assert_eq!(gone, NoChange::Gone);
    let mut full = list;
    full["max_count"] = 1.into();
    assert_eq!(why(Change::route_add(&full, &new)), NoChange::Full);
}

const ROUTE_KEYS: [&str; 7] = ["enable", "gateway", "id", "interface", "ip", "mask", "name"];

// Apps that come first

fn apps() -> Value {
    json!({ "enable": true, "dpi_qos_mode_info": [
        { "mode": "gaming", "selected": true, "priority": 1, "apps": ["a", 2] },
        { "mode": "streaming", "selected": false, "priority": 2 },
    ] })
}

fn mode(selected: bool, priority: &str) -> AppMode {
    AppMode {
        selected,
        priority: priority.into(),
    }
}

#[test]
fn app_priorities_go_back_whole() {
    let change = Change::app_qos_modes(&apps(), &[mode(true, "2"), mode(true, "1")]);
    let modes = json!([
        { "mode": "gaming", "selected": true, "priority": 2, "apps": ["a", 2] },
        { "mode": "streaming", "selected": true, "priority": 1 },
    ]);
    let expected = json!({ "operation": "set", "params": { "dpi_qos_mode_info": modes } });
    assert_eq!(body(&change), expected);
    assert_eq!(change.expect("made").opcode(), 0x4379);
    for (wish, reason) in [
        (vec![mode(true, "1"), mode(false, "2")], NoChange::Nothing),
        (
            vec![mode(true, "3"), mode(false, "2")],
            NoChange::NotAllowed,
        ),
        (
            vec![mode(true, "1"), mode(false, "1")],
            NoChange::NotAllowed,
        ),
        (
            vec![mode(false, "1"), mode(false, "2")],
            NoChange::NotAllowed,
        ),
        (vec![mode(true, "1")], NoChange::UnknownForm),
    ] {
        assert_eq!(why(Change::app_qos_modes(&apps(), &wish)), reason);
    }
    let wish = [mode(true, "2")];
    for odd in [
        json!({ "enable": false }),
        json!({ "enable": true, "dpi_qos_mode_info": [] }),
        json!({ "enable": true, "dpi_qos_mode_info": [{ "selected": 1, "priority": 1 }] }),
        json!({ "enable": true, "dpi_qos_mode_info": [{ "selected": true }] }),
        json!({ "enable": false, "dpi_qos_mode_info": [{ "selected": true, "priority": 2 }] }),
    ] {
        let refused = why(Change::app_qos_modes(&odd, &wish));
        assert_eq!(refused, NoChange::UnknownForm, "{odd}");
    }
}

#[test]
fn app_priorities_can_be_ended() {
    let expected = json!({ "operation": "set", "params": { "enable": false } });
    let mut without_switch = apps();
    without_switch
        .as_object_mut()
        .expect("an object")
        .remove("enable");
    for now in [apps(), without_switch] {
        let change = Change::app_qos_off(&now);
        assert_eq!(body(&change), expected);
        let change = change.expect("made");
        let view = |reply: &Value| change.kind().view(reply, "");
        assert_eq!(view(&now).as_ref(), Some(change.before()));
        let done = json!({ "enable": false });
        assert_eq!(view(&done).as_ref(), Some(change.wanted()));
    }
    let off = why(Change::app_qos_off(&json!({ "enable": false })));
    assert_eq!(off, NoChange::Nothing);
    for odd in [json!({}), json!([]), json!({ "enable": 0 })] {
        assert_eq!(why(Change::app_qos_off(&odd)), NoChange::UnknownForm);
    }
}

/// A note on the disk names its change, and no number of a change is a read.
#[test]
fn every_change_has_its_own_name() {
    for kind in Kind::ALL {
        assert_eq!(Kind::of_name(kind.name()), Some(*kind));
        assert!(Read::try_from(kind.opcode()).is_err(), "{kind:?}");
    }
    assert_eq!(Kind::of_name("reboot"), None);
    // The whole list of rule 1. A new number needs a new line there.
    let mut numbers: Vec<u16> = Kind::ALL.iter().map(|kind| kind.opcode()).collect();
    numbers.sort_unstable();
    numbers.dedup();
    assert_eq!(
        numbers,
        [
            0x4003, 0x4008, 0x4013, 0x4017, 0x4019, 0x401B, 0x40C1, 0x40C2, 0x40C3, 0x4209, 0x421A,
            0x421C, 0x421E, 0x4223, 0x424B, 0x4296, 0x4297, 0x4299, 0x4303, 0x4379, 0x43B1, 0x43C1,
        ]
    );
}
