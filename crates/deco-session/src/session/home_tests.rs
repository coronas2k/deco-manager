//! Every change of a list, a device or a Deco, against the simulated home. What the
//! router does with a body is written down in the simulator, apart from the code that
//! makes the body.

use std::collections::HashMap;

use pydeco::Kind;

use super::super::changes::{ChangeStage, SettingsState, text};
use super::*;
use crate::guard;
use crate::{addresses, arguments};

/// The tablet has high priority, and the plug is offline.
const TABLET: &str = "02-00-5E-20-00-01";
const DESK: &str = "02-00-5E-20-00-02";
const PHONE: &str = "02-00-5E-20-00-03";
const PLUG: &str = "02-00-5E-20-00-04";
const BLOCKED: &str = "02-00-5E-20-00-05";

pub(super) struct HomeApp {
    pub world: Arc<World>,
    pub app: App,
    pub from: Requester,
}

impl HomeApp {
    pub async fn new() -> Self {
        Self::with(|_, _| ()).await
    }

    /// `change` adapts the home before the app connects.
    pub async fn with(change: impl FnOnce(&mut Value, &mut HashMap<Read, Value>)) -> Self {
        let world = world();
        let mut home = pydeco::simulator::replies();
        home.remove(&Read::Ddns);
        let mut clients = home[&Read::ClientList].clone();
        change(&mut clients["client_list"], &mut home);
        home.insert(Read::ClientList, clients);
        *lock(&world.changes.home) = Some(home);
        let app = App::connected(&world).await;
        // The page of a phone in the home network.
        let from = Requester::Address([192, 0, 2, 103].into());
        Self { world, app, from }
    }

    pub fn edit(&self, read: Read, change: impl FnOnce(&mut Value)) {
        let mut home = lock(&self.world.changes.home);
        change(home.as_mut().and_then(|it| it.get_mut(&read)).expect("it"));
    }

    pub fn now(&self, read: Read) -> Value {
        lock(&self.world.changes.home).as_ref().expect("a home")[&read].clone()
    }

    pub async fn press(&self, action: ChangeAction, seen: &str) -> Answer {
        let request = ChangeRequest {
            action,
            seen: seen.to_owned(),
        };
        let request = arguments::change_request(request)?;
        let from = self.from;
        self.app.send(Command::Apply { request, from }).await
    }

    /// With what the page shows at this moment.
    pub async fn act(&self, action: ChangeAction) -> Answer {
        let seen = seen_for(&action, &self.app.settings().await);
        self.press(action, &seen).await
    }

    /// The press works, the router gets one change, and its result is read.
    pub async fn works(&self, action: ChangeAction, kind: Kind) {
        let before = self.app.sent().len();
        assert_eq!(self.act(action.clone()).await, Ok(()), "{action:?}");
        let change = self.app.settings().await.change.expect("a change");
        assert_eq!(change.stage, ChangeStage::Done, "{action:?}: {change:?}");
        assert_eq!(change.kind, kind.name());
        assert_eq!(self.app.sent().len(), before + 1);
    }

    pub async fn refused(&self, action: ChangeAction, why: &str) {
        let before = self.app.sent().len();
        assert_eq!(self.act(action.clone()).await, Err(why), "{action:?}");
        assert_eq!(self.app.sent().len(), before, "{action:?}");
    }
}

pub(super) fn seen_for(action: &ChangeAction, state: &SettingsState) -> String {
    let client = |mac: &String| {
        let mut all = state.clients.iter();
        all.find(|it| it.mac == *mac).map(|it| it.seen.clone())
    };
    let list = |list: &Option<crate::ListState>| list.as_ref().map(|it| it.seen.clone());
    let seen = match action {
        ChangeAction::ClientRename { mac, .. }
        | ChangeAction::ClientMesh { mac, .. }
        | ChangeAction::ClientIsolate { mac, .. }
        | ChangeAction::ClientPriority { mac, .. }
        | ChangeAction::ClientLinkPriority { mac, .. }
        | ChangeAction::ClientBlock { mac } => client(mac),
        ChangeAction::QosBandwidth { .. } => state.qos.as_ref().map(|it| it.seen.clone()),
        ChangeAction::GuestEnable { .. }
        | ChangeAction::GuestDuration { .. }
        | ChangeAction::GuestIsolation { .. }
        | ChangeAction::GuestBandwidth { .. } => state.guest.as_ref().map(|it| it.seen.clone()),
        ChangeAction::MloUpdate { .. } => state.mlo.as_ref().map(|it| it.seen.clone()),
        ChangeAction::EcoMode { .. } => state.eco.as_ref().map(|it| it.seen.clone()),
        ChangeAction::ClientUnblock { .. } => list(&state.blocked),
        ChangeAction::UnitLocation { device_id, .. } => {
            let mut all = state.units.iter();
            all.find(|it| it.device_id == *device_id)
                .map(|it| it.seen.clone())
        }
        ChangeAction::ReservationAdd { .. }
        | ChangeAction::ReservationEdit { .. }
        | ChangeAction::ReservationRemove { .. } => list(&state.reservations),
        ChangeAction::StaticRouteAdd { .. }
        | ChangeAction::StaticRouteEdit { .. }
        | ChangeAction::StaticRouteRemove { .. } => state.routes.as_ref().map(|it| it.seen.clone()),
        ChangeAction::AppQosDisable | ChangeAction::AppQosModes { .. } => {
            state.app_qos.as_ref().map(|it| it.seen.clone())
        }
        ChangeAction::ToggleSetting { .. } => None,
    };
    seen.unwrap_or_else(|| "0".repeat(64))
}

fn rename(mac: &str, name: &str) -> ChangeAction {
    ChangeAction::ClientRename {
        mac: mac.into(),
        name: name.into(),
    }
}

fn mesh(mac: &str, enabled: bool) -> ChangeAction {
    let mac = mac.into();
    ChangeAction::ClientMesh { mac, enabled }
}

fn reserve(mac: &str, last: u8) -> ChangeAction {
    ChangeAction::ReservationAdd {
        mac: mac.into(),
        ip: format!("192.0.2.{last}"),
    }
}

fn move_to(mac: &str, old: u8, new: u8) -> ChangeAction {
    ChangeAction::ReservationEdit {
        mac: mac.into(),
        old_ip: format!("192.0.2.{old}"),
        new_ip: format!("192.0.2.{new}"),
    }
}

fn unreserve(mac: &str) -> ChangeAction {
    ChangeAction::ReservationRemove { mac: mac.into() }
}

fn place(device_id: &str, preset: &str) -> ChangeAction {
    ChangeAction::UnitLocation {
        device_id: device_id.into(),
        preset: preset.into(),
    }
}

fn add_route(network: &str, gateway: &str) -> ChangeAction {
    ChangeAction::StaticRouteAdd {
        name: "Lab".into(),
        network: network.into(),
        mask: "255.255.0.0".into(),
        gateway: gateway.into(),
    }
}

#[tokio::test(start_paused = true)]
async fn a_device_gets_a_name_and_gives_it_back() {
    let home = HomeApp::new().await;
    home.works(rename(PHONE, " K\u{fc}che "), Kind::ClientName)
        .await;
    let phone = &home.now(Read::ClientList)["client_list"][2];
    assert_eq!(phone["name"], "S8O8Y2hl");
    home.works(rename(PHONE, "Compass Phone"), Kind::ClientName)
        .await;
    home.refused(rename(PHONE, "Compass Phone"), text::ALREADY)
        .await;
    // Also one that is offline, and a name that the router ignores is noticed.
    home.works(rename(PLUG, "Plug"), Kind::ClientName).await;
    home.refused(rename(TABLET, "New"), text::HAS_PRIORITY)
        .await;
    for bad in ["", "  ", "a\nb", &"a".repeat(65)] {
        home.refused(rename(PHONE, bad), arguments::BAD_NAME).await;
    }
    let gone = rename("02-00-5E-20-00-99", "New");
    home.refused(gone, text::GONE).await;
    home.refused(rename("02-00", "New"), arguments::BAD_DEVICE)
        .await;
}

#[tokio::test(start_paused = true)]
async fn a_device_may_be_kept_from_moving() {
    let home = HomeApp::new().await;
    home.works(mesh(PHONE, false), Kind::ClientMesh).await;
    home.works(mesh(PHONE, true), Kind::ClientMesh).await;
    home.refused(mesh(PHONE, true), text::ALREADY).await;
    home.refused(mesh(PLUG, false), text::OFFLINE).await;
    home.refused(mesh(TABLET, false), text::HAS_PRIORITY).await;
    let state = home.app.settings().await;
    let offers: Vec<_> = state.clients.iter().map(|it| it.mesh.on).collect();
    assert_eq!(offers, [None, Some(true), Some(true), None]);
    let why = |index: usize| state.clients[index].mesh.refusal.as_deref();
    assert!(why(0).is_some_and(|why| !why.contains("sent")));
    assert_eq!(why(3), None, "an offline device does not tell it");
}

/// WCT-038: the change worked, and something else about the device is different.
#[tokio::test(start_paused = true)]
async fn a_change_of_anything_else_is_unclear() {
    let home = HomeApp::new().await;
    let seen = seen_for(&rename(PHONE, "New"), &home.app.settings().await);
    // Another app isolates the phone at the same moment.
    *lock(&home.world.changes.meanwhile) = Some(|home| {
        let list = home.get_mut(&Read::ClientList).expect("a list");
        list["client_list"][2]["enable_isolation"] = true.into();
    });
    assert_eq!(home.press(rename(PHONE, "New"), &seen).await, Ok(()));
    home.app.wait(25).await;
    let change = home.app.settings().await.change.expect("a change");
    assert_eq!(
        (change.stage, &*change.text),
        (ChangeStage::Unclear, text::DIFFERENT)
    );
    assert_eq!(change.target, PHONE);
    home.refused(mesh(PHONE, false), text::WAITS).await;
    let clear = Command::ForgiveChange(change.since_ms);
    assert_eq!(home.app.send(clear).await, Ok(()));
    home.works(mesh(PHONE, false), Kind::ClientMesh).await;
}

/// WCT-013: each part has its own fingerprint, and it has to be the newest.
#[tokio::test(start_paused = true)]
async fn what_changed_since_is_not_changed_again() {
    let home = HomeApp::new().await;
    let old = home.app.settings().await;
    home.edit(Read::ClientList, |list| {
        list["client_list"][2]["client_type"] = "tablet".into();
        // This one moves by itself.
        list["client_list"][1]["ip"] = "192.0.2.150".into();
    });
    let press = |action: ChangeAction| {
        let seen = seen_for(&action, &old);
        let home = &home;
        async move { home.press(action, &seen).await }
    };
    assert_eq!(press(rename(PHONE, "New")).await, Err(text::CHANGED_SINCE));
    assert_eq!(press(rename(DESK, "New")).await, Ok(()));
    let nonsense = home.press(rename(DESK, "Newer"), "{}").await;
    assert!(nonsense.is_err_and(|why| why != text::CHANGED_SINCE));
    assert_eq!(home.app.sent().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_deco_gets_another_place() {
    let home = HomeApp::new().await;
    let state = home.app.settings().await;
    let places: Vec<_> = state.units.iter().map(|it| it.place.as_deref()).collect();
    assert_eq!(places, [None, Some("office"), None]);
    home.works(place("SIMULATED-UNIT-2", "kitchen"), Kind::UnitLocation)
        .await;
    home.works(place("SIMULATED-UNIT-2", "office"), Kind::UnitLocation)
        .await;
    home.refused(place("SIMULATED-UNIT-1", "kitchen"), text::OWN_NAME)
        .await;
    home.refused(place("NOBODY", "kitchen"), text::GONE).await;
}

#[tokio::test(start_paused = true)]
async fn a_blocked_device_may_come_back() {
    let home = HomeApp::new().await;
    let unblock = |mac: &str| ChangeAction::ClientUnblock { mac: mac.into() };
    home.refused(unblock(PHONE), text::GONE).await;
    home.works(unblock(BLOCKED), Kind::ClientUnblock).await;
    let left = &home.now(Read::BlockedList)["client_list"];
    assert_eq!(*left, json!([]));
}

#[tokio::test(start_paused = true)]
async fn addresses_are_reserved_within_the_rules() {
    let home = HomeApp::new().await;
    home.works(reserve(PLUG, 120), Kind::ReservationAdd).await;
    home.works(move_to(PLUG, 120, 121), Kind::ReservationEdit)
        .await;
    for (last, why) in [
        (102, addresses::text::RESERVED),
        (101, addresses::text::IN_USE),
        (99, addresses::text::NOT_IN_POOL),
        (1, guard::text::UNIT),
        (2, guard::text::UNIT),
    ] {
        home.refused(move_to(PLUG, 121, last), why).await;
    }
    home.works(unreserve(PLUG), Kind::ReservationRemove).await;
    home.refused(unreserve(PLUG), text::GONE).await;
    home.refused(reserve(DESK, 102), text::ALREADY).await;
}

/// WCT-024: who asks and this computer keep the address that they have, and no Deco
/// gets a reservation.
#[tokio::test(start_paused = true)]
async fn a_reservation_cuts_nobody_off() {
    let mut home = HomeApp::new().await;
    // The desk is this computer, and has a reservation.
    home.refused(move_to(DESK, 102, 130), guard::text::HOST)
        .await;
    home.refused(unreserve(DESK), guard::text::HOST).await;
    // The phone is the page.
    home.refused(reserve(PHONE, 130), guard::text::OTHER_ADDRESS)
        .await;
    home.works(reserve(PHONE, 103), Kind::ReservationAdd).await;
    home.refused(unreserve(PHONE), guard::text::YOURSELF).await;
    let unit = "02-00-5E-10-00-02";
    home.refused(reserve(unit, 130), guard::text::UNIT).await;
    for from in [
        Requester::Unknown,
        Requester::Address([192, 0, 2, 77].into()),
    ] {
        home.from = from;
        home.refused(reserve(PLUG, 130), guard::text::UNKNOWN_REQUESTER)
            .await;
    }
    home.from = Requester::ThisComputer;
    home.works(reserve(PLUG, 130), Kind::ReservationAdd).await;
}

#[tokio::test(start_paused = true)]
async fn routes_lead_to_private_networks_only() {
    let home = HomeApp::new().await;
    let id = |network: &str| {
        let routes = home.now(Read::StaticRoutes);
        let mut all = routes["route_static_list"]
            .as_array()
            .expect("routes")
            .iter();
        let route = all.find(|it| it["ip"] == network).expect("the route");
        route["id"].as_str().expect("a number").to_owned()
    };
    home.works(add_route("10.30.0.0", "192.0.2.9"), Kind::RouteAdd)
        .await;
    let edit = ChangeAction::StaticRouteEdit {
        id: id("10.30.0.0"),
        name: "Workshop".into(),
        network: "10.31.0.0".into(),
        mask: "255.255.0.0".into(),
        gateway: "192.0.2.10".into(),
        enable: false,
    };
    home.works(edit, Kind::RouteEdit).await;
    let remove = ChangeAction::StaticRouteRemove {
        id: id("10.31.0.0"),
    };
    home.works(remove.clone(), Kind::RouteRemove).await;
    home.refused(remove, text::GONE).await;
    home.edit(Read::SystemRoutes, |table| {
        let all = table["route_system_list"].as_array_mut();
        all.expect("a list").push(json!({
            "ip": "10.40.7.0", "mask": "255.255.255.0", "gateway": "192.0.2.1", "interface": "lan",
        }));
    });
    for (network, gateway, why) in [
        ("203.0.0.0", "192.0.2.9", text::PUBLIC),
        ("10.30.0.0", "192.0.2.2", addresses::text::GATEWAY),
        ("10.30.0.0", "192.0.2.102", addresses::text::GATEWAY),
        ("10.30.0.0", "198.51.100.1", addresses::text::GATEWAY),
        ("10.40.0.0", "192.0.2.9", addresses::text::OVERLAPS),
        ("10.30.0.1", "192.0.2.9", arguments::BAD_NETWORK),
    ] {
        home.refused(add_route(network, gateway), why).await;
    }
    // What a BE63 answers.
    home.edit(Read::StaticRoutes, |routes| {
        *routes = json!({ "route_static_list": [{
            "name": "Lab", "network": "10.20.0.0", "mask": "255.255.255.0",
            "gateway": "192.0.2.254", "interface": "LAN", "enable": true,
        }] });
    });
    home.refused(add_route("10.30.0.0", "192.0.2.9"), text::UNKNOWN_FORM)
        .await;
    let state = home.app.settings().await.routes.expect("the routes");
    assert!(state.refusal.is_some() && state.routes.is_empty());
}

/// WCT-104.
#[tokio::test(start_paused = true)]
async fn a_route_may_take_three_minutes() {
    let home = HomeApp::new().await;
    let old = home.now(Read::StaticRoutes);
    let add = add_route("10.30.0.0", "192.0.2.9");
    let seen = seen_for(&add, &home.app.settings().await);
    *lock(&home.world.changes.meanwhile) = Some(|home| {
        let routes = home.get_mut(&Read::StaticRoutes).expect("routes");
        let all = routes["route_static_list"].as_array_mut();
        all.expect("a list").pop();
    });
    assert_eq!(home.press(add, &seen).await, Ok(()));
    assert_eq!(home.now(Read::StaticRoutes), old);
    home.app.wait(170).await;
    assert_eq!(home.app.stage().await, Some(ChangeStage::Checking));
    home.edit(Read::StaticRoutes, |routes| {
        let all = routes["route_static_list"].as_array_mut();
        all.expect("a list").push(json!({
            "id": "7", "enable": true, "name": "TGFi", "ip": "10.30.0.0",
            "mask": "255.255.0.0", "gateway": "192.0.2.9", "interface": "lan",
        }));
    });
    home.app.wait(8).await;
    assert_eq!(home.app.stage().await, Some(ChangeStage::Done));
    assert_eq!(home.app.sent().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn apps_change_places_and_go_off() {
    let home = HomeApp::with(|_, home| {
        home.insert(
            Read::DpiQos,
            json!({ "enable": true, "dpi_qos_mode_info": [
                { "mode": "online_gaming", "selected": true, "priority": 1 },
                { "mode": "streaming", "selected": false, "priority": 2 },
            ] }),
        );
    })
    .await;
    let modes = |one: (bool, &str), two: (bool, &str)| ChangeAction::AppQosModes {
        modes: [one, two]
            .map(|(selected, priority)| crate::AppQosModeEdit {
                selected,
                priority: priority.into(),
            })
            .into(),
    };
    let state = home.app.settings().await.app_qos.expect("the apps");
    assert_eq!(state.modes[0].name, "Online gaming");
    home.works(modes((true, "2"), (true, "1")), Kind::AppQosModes)
        .await;
    home.refused(modes((true, "3"), (true, "1")), text::NOT_ALLOWED)
        .await;
    home.works(ChangeAction::AppQosDisable, Kind::AppQosOff)
        .await;
    home.refused(modes((true, "1"), (true, "2")), text::UNKNOWN_FORM)
        .await;
    home.refused(ChangeAction::AppQosDisable, text::ALREADY)
        .await;
    let state = home.app.settings().await.app_qos.expect("the apps");
    assert!(!state.on && state.modes.is_empty());
}

/// As an access point, what only a router does is not even read.
#[tokio::test(start_paused = true)]
async fn an_access_point_refuses_what_a_router_does() {
    let home = HomeApp::with(|_, home| {
        home.insert(Read::OperationMode, json!({ "mode": "AP" }));
    })
    .await;
    let state = home.app.settings().await;
    assert_eq!(
        (state.reservations, state.routes, state.app_qos),
        (None, None, None)
    );
    assert!(state.blocked.is_some());
    let reads = lock(&home.world.reads).len();
    for action in [
        reserve(PLUG, 130),
        move_to(DESK, 102, 130),
        unreserve(DESK),
        add_route("10.30.0.0", "192.0.2.9"),
        ChangeAction::StaticRouteRemove { id: "1".into() },
        ChangeAction::AppQosDisable,
    ] {
        home.refused(action, text::ACCESS_POINT).await;
    }
    assert_eq!(lock(&home.world.reads).len(), reads);
    home.works(rename(PHONE, "New"), Kind::ClientName).await;
    home.works(place("SIMULATED-UNIT-2", "study"), Kind::UnitLocation)
        .await;
}

/// The light itself, and the report that not every Deco has.
#[tokio::test(start_paused = true)]
async fn two_more_switches() {
    let home = HomeApp::new().await;
    for (setting, on) in [
        (Setting::LedPower, false),
        (Setting::LedPower, true),
        (Setting::MonthlyReport, false),
        (Setting::MonthlyReport, true),
    ] {
        let seen = home.now(setting.read());
        let change = Command::Change { setting, on, seen };
        assert_eq!(home.app.send(change).await, Ok(()));
        let change = home.app.settings().await.change.expect("a change");
        assert_eq!((change.setting, change.on), (Some(setting), on));
        assert_eq!(change.stage, ChangeStage::Done);
    }
    // Off has ended night mode (WCT-123).
    let light = home.now(Read::LedSchedule);
    assert_eq!(
        (&light["enable"], &light["enable_night_mode"]),
        (&json!(true), &json!(false))
    );
}

/// A note of this change survives a restart, and its result is read then.
#[tokio::test(start_paused = true)]
async fn a_restart_finds_the_result_of_any_change() {
    let home = HomeApp::new().await;
    let add = reserve(PLUG, 130);
    let seen = seen_for(&add, &home.app.settings().await);
    *lock(&home.world.changes.answer) = Err(LinkLost::Closed.into());
    assert_eq!(home.press(add, &seen).await, Ok(()));
    assert_eq!(home.app.stage().await, Some(ChangeStage::Checking));
    home.app.send(Command::Stop).await.expect("stopped");
    let text = serde_json::to_string(&*lock(&home.world.record)).expect("JSON");
    assert!(text.contains("reservation_add"), "{text}");
    let app = App::connected(&home.world).await;
    app.wait(10).await;
    assert_eq!(app.stage().await, Some(ChangeStage::Done));
    assert_eq!(app.sent().len(), 1);
}
