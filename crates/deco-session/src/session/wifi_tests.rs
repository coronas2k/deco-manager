//! The changes that cut something for a moment, against the simulated home: a device
//! that is blocked, kept apart or tied, the guest network, multi-link, ECO and QoS.

use std::collections::HashMap;

use pydeco::Kind;

use super::super::changes::{ChangeStage, Offer, text};
use super::home_tests::{HomeApp, seen_for};
use super::*;
use crate::action::WRONG_WORD;
use crate::{arguments, guard};

const TABLET: &str = "02-00-5E-20-00-01";
const DESK: &str = "02-00-5E-20-00-02";
const PHONE: &str = "02-00-5E-20-00-03";
const PLUG: &str = "02-00-5E-20-00-04";
const UNIT: &str = "02-00-5E-10-00-02";

fn block(mac: &str) -> ChangeAction {
    ChangeAction::ClientBlock { mac: mac.into() }
}

fn isolate(mac: &str, enabled: bool) -> ChangeAction {
    let mac = mac.into();
    ChangeAction::ClientIsolate { mac, enabled }
}

fn first(mac: &str, enabled: bool) -> ChangeAction {
    let mac = mac.into();
    ChangeAction::ClientPriority { mac, enabled }
}

fn pin(mac: &str, pin_current: bool, word: Option<&str>) -> ChangeAction {
    ChangeAction::ClientLinkPriority {
        mac: mac.into(),
        pin_current,
        confirm_word: word.map(str::to_owned),
    }
}

fn guest(enabled: bool) -> ChangeAction {
    ChangeAction::GuestEnable { enabled }
}

fn limit(enable: bool, downstream_kbps: i64, upstream_kbps: i64) -> ChangeAction {
    ChangeAction::GuestBandwidth {
        enable,
        downstream_kbps,
        upstream_kbps,
    }
}

fn mlo(enabled: bool, bands: &[&str]) -> ChangeAction {
    let bands = bands.iter().map(|&band| band.to_owned()).collect();
    ChangeAction::MloUpdate { enabled, bands }
}

fn eco(enabled: bool, word: &str) -> ChangeAction {
    let confirm_word = word.into();
    ChangeAction::EcoMode {
        enabled,
        confirm_word,
    }
}

fn rates(downstream_kbps: u64, upstream_kbps: u64, word: &str) -> ChangeAction {
    ChangeAction::QosBandwidth {
        downstream_kbps,
        upstream_kbps,
        confirm_word: word.into(),
    }
}

impl HomeApp {
    /// Like `works`, for a change whose result nobody asks for in the first 10 seconds.
    async fn works_after_a_while(&self, action: ChangeAction, kind: Kind) {
        let sent = self.app.sent().len();
        assert_eq!(self.act(action.clone()).await, Ok(()), "{action:?}");
        let reads = lock(&self.world.reads).len();
        self.app.wait(9).await;
        assert_eq!(self.app.stage().await, Some(ChangeStage::Checking));
        assert_eq!(
            lock(&self.world.reads).len(),
            reads,
            "too early: {action:?}"
        );
        self.app.wait(3).await;
        let change = self.app.settings().await.change.expect("a change");
        assert_eq!(change.stage, ChangeStage::Done, "{action:?}: {change:?}");
        assert_eq!(
            (&*change.kind, self.app.sent().len()),
            (kind.name(), sent + 1)
        );
    }

    async fn says(&self, stage: ChangeStage, text: &str) {
        let change = self.app.settings().await.change.expect("a change");
        assert_eq!((change.stage, &*change.text), (stage, text));
    }
}

/// What can be changed is offered: a press alone would not show that a control is missing.
#[tokio::test(start_paused = true)]
async fn everything_that_works_is_offered() {
    let home = HomeApp::with(|_, home| {
        home.insert(Read::ClientIsolation, json!({ "enable": true }));
        home.get_mut(&Read::QosBandwidth).expect("rates")["enable"] = true.into();
    })
    .await;
    let state = home.app.settings().await;
    let ready = |offer: &Offer, on: bool| offer.on == Some(on) && offer.refusal.is_none();
    let guest = state.guest.as_ref().expect("guests");
    assert!(ready(&guest.power, false) && guest.only_while_off.is_none());
    assert!(guest.time.is_some() && guest.isolated.is_some() && guest.limit.is_some());
    let mlo = state.mlo.as_ref().expect("multi-link");
    assert!(ready(&mlo.power, false), "{mlo:?}");
    assert_eq!((mlo.bands.len(), mlo.choices.len()), (2, 3));
    assert!(ready(&state.eco.as_ref().expect("ECO").power, false));
    let qos = state.qos.as_ref().expect("QoS");
    assert!(qos.refusal.is_none() && qos.down_most >= qos.down && qos.down > 0);
    let phone = state.clients.iter().find(|it| it.mac == PHONE);
    let phone = phone.expect("the phone");
    for offer in [&phone.isolated, &phone.priority, &phone.pinned] {
        assert!(ready(offer, false), "{phone:?}");
    }
    assert_eq!(phone.block_refusal, None);

    home.works_after_a_while(mlo_on(), Kind::Mlo).await;
    let mlo = home.app.settings().await.mlo.expect("multi-link");
    assert!(ready(&mlo.power, true), "{mlo:?}");
}

fn mlo_on() -> ChangeAction {
    mlo(true, &["band5", "band6"])
}

#[tokio::test(start_paused = true)]
async fn a_device_is_blocked_and_let_in_again() {
    let home = HomeApp::new().await;
    home.works(block(PLUG), Kind::ClientBlock).await;
    let list = home.now(Read::BlockedList);
    assert_eq!(
        list["client_list"][1],
        json!({ "mac": PLUG, "name": "S2V0dGxlIFBsdWc=", "client_type": "iot_device" })
    );
    home.refused(block(PLUG), text::ALREADY).await;
    let unblock = ChangeAction::ClientUnblock { mac: PLUG.into() };
    home.works(unblock, Kind::ClientUnblock).await;
    home.edit(Read::BlockedList, |list| list["max_count"] = 1.into());
    home.refused(block(PLUG), text::FULL).await;
}

/// WCT-020 to WCT-022: nothing goes out that could lock somebody out.
#[tokio::test(start_paused = true)]
async fn nobody_blocks_or_isolates_what_has_to_stay() {
    let mut home = HomeApp::with(|clients, home| {
        home.insert(Read::ClientIsolation, json!({ "enable": true }));
        // A Deco and the router as devices of the list, by address or by MAC only.
        let device = |mac: &str, ip: &str| {
            let mut device = json!({
                "name": "QQ==", "client_type": "pc", "mac": mac, "ip": ip, "online": true,
                "interface": "main", "wire_type": "wired", "enable_priority": false,
                "remain_time": 0, "enable_isolation": false, "space_id": "1", "owner_id": "",
            });
            device["enable_internet"] = true.into();
            device
        };
        let all = clients.as_array_mut().expect("clients");
        all.push(device("02:00:5e:10:00:02", "192.0.2.140"));
        all.push(device("02-00-5E-20-00-77", "192.0.2.3"));
        all.push(device("02-00-5E-20-00-78", "192.0.2.1"));
    })
    .await;
    for (mac, why) in [
        (PHONE, guard::text::YOURSELF),
        (DESK, guard::text::HOST),
        (UNIT, guard::text::UNIT),
        ("02-00-5E-20-00-77", guard::text::UNIT),
    ] {
        home.refused(block(mac), why).await;
        home.refused(isolate(mac, true), why).await;
    }
    let router = home.act(block("02-00-5E-20-00-78")).await;
    assert!(router.is_err(), "the router is the main Deco too");
    for from in [
        Requester::Unknown,
        Requester::Address([192, 0, 2, 77].into()),
    ] {
        home.from = from;
        home.refused(block(PLUG), guard::text::UNKNOWN_REQUESTER)
            .await;
    }
    assert!(home.app.sent().is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_device_is_kept_apart_while_the_network_does_that() {
    let mut home = HomeApp::new().await;
    home.from = Requester::ThisComputer;
    home.refused(isolate(PHONE, true), text::NOT_ISOLATING)
        .await;
    home.edit(Read::ClientIsolation, |it| it["enable"] = true.into());
    home.works_after_a_while(isolate(PHONE, true), Kind::ClientIsolated)
        .await;
    home.refused(isolate(PHONE, true), text::ALREADY).await;
    home.refused(isolate(PLUG, true), text::OFFLINE).await;
    home.refused(isolate(TABLET, true), text::HAS_PRIORITY)
        .await;
    // Off needs no guard: it only gives something back.
    home.from = Requester::Unknown;
    home.works_after_a_while(isolate(PHONE, false), Kind::ClientIsolated)
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_device_comes_first_for_one_hour() {
    let home = HomeApp::new().await;
    home.refused(first(PHONE, true), text::NO_RATES).await;
    home.edit(Read::QosBandwidth, |qos| qos["enable"] = true.into());
    home.works(first(PHONE, true), Kind::ClientPriority).await;
    let phone = &home.now(Read::ClientList)["client_list"][2];
    assert_eq!(phone["remain_time"], 3600);
    home.refused(first(PHONE, true), text::ALREADY).await;
    home.works(first(PHONE, false), Kind::ClientPriority).await;
    home.edit(Read::ClientList, |list| {
        list["priority_count_max"] = 1.into();
    });
    home.refused(first(PHONE, true), text::FULL).await;
}

/// WSF-074: the router knows better than the last read.
#[tokio::test(start_paused = true)]
async fn a_priority_without_rates_says_what_is_missing() {
    let home = HomeApp::new().await;
    home.edit(Read::QosBandwidth, |qos| qos["enable"] = true.into());
    let message = pydeco::RouterText::default();
    *lock(&home.world.changes.answer) = Err(ReadError::ErrorCode {
        code: -3501,
        message,
    });
    assert_eq!(home.act(first(PHONE, true)).await, Ok(()));
    let why = text::NO_RATES.replace(" Nothing was sent.", "");
    home.says(ChangeStage::Refused, &why).await;
}

#[tokio::test(start_paused = true)]
async fn a_device_is_tied_to_where_it_is() {
    let home = HomeApp::new().await;
    home.refused(pin(PHONE, true, None), WRONG_WORD).await;
    home.refused(pin(PHONE, true, Some("ECO")), WRONG_WORD)
        .await;
    home.works(pin(PHONE, true, Some("pin")), Kind::ClientLink)
        .await;
    assert_eq!(
        home.now(Read::ClientList)["client_list"][2]["link_priority"],
        json!({
            "band_auto": false, "device_auto": false,
            "band": ["band2_4"], "device_id": "SIMULATED-UNIT-3",
        })
    );
    home.refused(pin(PHONE, true, Some("PIN")), text::ALREADY)
        .await;
    home.works(pin(PHONE, false, None), Kind::ClientLink).await;
    home.refused(pin(DESK, true, Some("PIN")), text::NO_PLACE)
        .await;
    home.refused(pin(PLUG, true, Some("PIN")), text::OFFLINE)
        .await;
    home.edit(Read::DeviceList, |units| {
        units["device_list"][2]["inet_status"] = "offline".into();
    });
    home.refused(pin(PHONE, true, Some("PIN")), text::NO_PLACE)
        .await;
}

#[tokio::test(start_paused = true)]
async fn guests_come_and_go() {
    let home = HomeApp::new().await;
    let only_guests = |old: &Value| {
        let mut now = home.now(Read::WifiBandsInfo);
        for (band, parts) in now.as_object_mut().expect("bands") {
            parts["guest"] = old[band]["guest"].clone();
        }
        assert_eq!(now, *old, "nothing but the guest network");
    };
    let old = home.now(Read::WifiBandsInfo);
    for (action, kind) in [
        (
            ChangeAction::GuestDuration { seconds: 14400 },
            Kind::GuestTime,
        ),
        (
            ChangeAction::GuestIsolation { enabled: false },
            Kind::GuestIsolation,
        ),
        (limit(true, 20_000, 5_000), Kind::GuestLimit),
        (guest(true), Kind::GuestPower),
    ] {
        home.works_after_a_while(action.clone(), kind).await;
        home.refused(action, text::ALREADY).await;
        only_guests(&old);
    }
    let state = home.app.settings().await.guest.expect("guests");
    assert_eq!((state.power.on, state.time), (Some(true), Some(14400)));
    assert!(state.only_while_off.is_some());
    home.refused(limit(false, -1, -1), text::GUEST_ON).await;
    let isolation = ChangeAction::GuestIsolation { enabled: true };
    home.refused(isolation, text::GUEST_ON).await;
    let never = ChangeAction::GuestDuration { seconds: 0 };
    assert!(home.act(never).await.is_err());
    for wrong in [limit(true, -1, 5_000), limit(true, 999, 5_000)] {
        home.refused(wrong, arguments::BAD_GUEST_RATE).await;
    }
    home.works_after_a_while(guest(false), Kind::GuestPower)
        .await;
}

/// WSF-084: the guest network came on, and the main one went off. Nothing repairs it.
#[tokio::test(start_paused = true)]
async fn a_main_network_that_changed_stops_everything() {
    let bands: fn(&mut HashMap<Read, Value>) = |home| {
        let wifi = home.get_mut(&Read::WifiBandsInfo).expect("networks");
        wifi["band5_1"]["host"]["enable"] = false.into();
    };
    for action in [
        guest(true),
        mlo(true, &["band5", "band6"]),
        eco(true, "ECO"),
    ] {
        let home = HomeApp::new().await;
        *lock(&home.world.changes.meanwhile) = Some(bands);
        assert_eq!(home.act(action.clone()).await, Ok(()));
        home.app.wait(12).await;
        home.says(ChangeStage::Checking, text::CHECKING).await;
        home.app.wait(10).await;
        home.says(ChangeStage::Unclear, text::MAIN_WIFI).await;
        home.refused(guest(false), text::WAITS).await;
        assert_eq!(home.app.sent().len(), 1, "{action:?}");
    }
}

/// It may need a moment to come back.
#[tokio::test(start_paused = true)]
async fn a_main_network_that_comes_back_is_fine() {
    let home = HomeApp::new().await;
    *lock(&home.world.changes.meanwhile) = Some(|home| {
        let wifi = home.get_mut(&Read::WifiBandsInfo).expect("networks");
        wifi["band5_1"]["host"]["enable"] = false.into();
    });
    assert_eq!(home.act(guest(true)).await, Ok(()));
    home.app.wait(12).await;
    home.edit(Read::WifiBandsInfo, |wifi| {
        wifi["band5_1"]["host"]["enable"] = true.into();
    });
    home.app.wait(10).await;
    home.says(ChangeStage::Done, text::DONE).await;
}

/// Q-54: what a BE63 answers.
#[tokio::test(start_paused = true)]
async fn guests_on_6_ghz_must_be_clear() {
    let home = HomeApp::new().await;
    home.edit(Read::WifiBandsInfo, |wifi| {
        wifi["band6"] = wifi["band5_1"].clone();
    });
    home.refused(guest(true), text::CHANGED_SINCE).await;
    home.refused(guest(true), text::SIX_GHZ).await;
    let state = home.app.settings().await.guest.expect("guests");
    assert!(state.power.refusal.is_some() && state.time.is_none());
    home.edit(Read::WifiBandsInfo, |wifi| {
        wifi["band6"]["guest"]["is_separate"] = true.into();
    });
    home.refused(guest(true), text::CHANGED_SINCE).await;
    home.works_after_a_while(guest(true), Kind::GuestPower)
        .await;
    let wifi = home.now(Read::WifiBandsInfo);
    assert_eq!(wifi["band6"]["guest"]["enable"], false);
    assert_eq!(wifi["band5_1"]["guest"]["enable"], true);
}

#[tokio::test(start_paused = true)]
async fn the_multi_link_network_keeps_its_password() {
    let home = HomeApp::new().await;
    let password = |home: &HomeApp| home.now(Read::Mlo)["mlo"]["password"].clone();
    let old = password(&home);
    assert!(old.as_str().is_some_and(|it| !it.is_empty()));
    home.works_after_a_while(mlo(true, &["band5", "band6"]), Kind::Mlo)
        .await;
    home.works_after_a_while(mlo(true, &["band6", "band2_4"]), Kind::Mlo)
        .await;
    let now = home.now(Read::Mlo);
    assert_eq!(now["mlo"]["band"], json!(["band2_4", "band6"]));
    for wrong in [
        mlo(true, &["band5"]),
        mlo(true, &["band5", "band7"]),
        mlo(true, &["band5", "band5"]),
    ] {
        home.refused(wrong, text::NOT_ALLOWED).await;
    }
    home.works_after_a_while(mlo(false, &["band2_4", "band6"]), Kind::Mlo)
        .await;
    assert_eq!(password(&home), old);
    // Neither on the disk nor on the page.
    let record = serde_json::to_string(&*lock(&home.world.record)).expect("JSON");
    let state = serde_json::to_string(&home.app.settings().await).expect("JSON");
    for text in [record, state] {
        assert!(!text.contains(old.as_str().expect("text")) && !text.contains("password"));
    }
}

#[tokio::test(start_paused = true)]
async fn eco_mode_needs_its_word() {
    let home = HomeApp::new().await;
    let reads = lock(&home.world.reads).len();
    for word in ["", "on", "QOS"] {
        home.refused(eco(true, word), WRONG_WORD).await;
    }
    assert_eq!(lock(&home.world.reads).len(), reads, "before any read");
    home.works_after_a_while(eco(true, " eco "), Kind::EcoMode)
        .await;
    home.works_after_a_while(eco(false, "ECO"), Kind::EcoMode)
        .await;
    home.edit(Read::EcoMode, |eco| {
        eco["power_mode"]["schedule_mode"] = "custom".into();
    });
    home.refused(eco(true, "ECO"), text::CHANGED_SINCE).await;
    home.works_after_a_while(eco(true, "ECO"), Kind::EcoMode)
        .await;
    let now = home.now(Read::EcoMode);
    assert_eq!(now["power_mode"]["schedule_mode"], "all_day");
}

#[tokio::test(start_paused = true)]
async fn the_line_gets_other_rates() {
    let home = HomeApp::new().await;
    home.refused(rates(102_400, 51_200, "QOS"), text::QOS_OFF)
        .await;
    home.edit(Read::QosBandwidth, |qos| qos["enable"] = true.into());
    home.refused(rates(102_400, 51_200, "qo"), WRONG_WORD).await;
    home.refused(rates(102_400, 51_200, "QOS"), text::CHANGED_SINCE)
        .await;
    home.works(rates(102_400, 51_200, "qos"), Kind::QosRates)
        .await;
    home.refused(rates(102_400, 51_200, "QOS"), text::ALREADY)
        .await;
    home.refused(rates(1_023, 51_200, "QOS"), arguments::BAD_RATE)
        .await;
    home.refused(rates(2_048_000, 51_200, "QOS"), text::NOT_ALLOWED)
        .await;
}

/// As an access point there are fewer changes, and the others still work.
#[tokio::test(start_paused = true)]
async fn an_access_point_has_fewer_of_them() {
    let home = HomeApp::with(|_, home| {
        home.insert(Read::OperationMode, json!({ "mode": "AP" }));
    })
    .await;
    let state = home.app.settings().await;
    assert_eq!(state.qos, None);
    let phone = &state.clients[2];
    assert_eq!((phone.isolated.on, phone.priority.on), (None, None));
    assert_eq!(
        (&phone.isolated.refusal, &phone.priority.refusal),
        (&None, &None)
    );
    let reads = lock(&home.world.reads).len();
    for action in [
        isolate(PHONE, true),
        first(PHONE, true),
        rates(102_400, 51_200, "QOS"),
    ] {
        home.refused(action, text::ACCESS_POINT).await;
    }
    assert_eq!(lock(&home.world.reads).len(), reads);
    home.works(pin(PHONE, true, Some("PIN")), Kind::ClientLink)
        .await;
    home.works_after_a_while(guest(true), Kind::GuestPower)
        .await;
}

/// The Wi-Fi of this computer went away with the change. One sign-in reads the result.
#[tokio::test(start_paused = true)]
async fn a_lost_link_after_a_wifi_change_is_read_once() {
    let home = HomeApp::new().await;
    *lock(&home.world.changes.answer) = Err(LinkLost::Closed.into());
    let action = guest(true);
    let seen = seen_for(&action, &home.app.settings().await);
    assert_eq!(home.press(action, &seen).await, Ok(()));
    home.app.wait(45).await;
    home.says(ChangeStage::Done, text::DONE).await;
    assert_eq!((home.app.sent().len(), home.app.passwords()), (1, 2));
}
