//! Everything that happens between a press and the change that fits it: the word, the
//! guards, and fresh reads. The read that the change is made from comes last.

use std::net::Ipv4Addr;

use pydeco::{AppMode, ChangeRead, GuestLimit, Kind, RawReply, Route};
use serde_json::Value;

use super::offers::seen;
use super::*;
use crate::addresses;
use crate::guard::{Guard, Home, Mac};

type Prepared = Result<Change, &'static str>;

/// Fresh answers about the home, for the guards.
struct HomeReplies {
    clients: Value,
    units: Value,
    lan: Value,
    dhcp: Value,
    wan: Value,
    access_point: bool,
}

impl HomeReplies {
    fn home(&self) -> Home<'_> {
        Home {
            clients: &self.clients,
            units: &self.units,
            lan: &self.lan,
            dhcp: &self.dhcp,
            wan: &self.wan,
            access_point: self.access_point,
        }
    }
}

impl<C: Connector, S: RecordStore + Send + 'static, U: Shell> Task<C, S, U> {
    /// One press of a button, checked by `arguments.rs`. Like [`Task::change`].
    pub(in crate::session) async fn apply(
        &mut self,
        request: ChangeRequest,
        from: Requester,
    ) -> Answer {
        let (level, typed) = request.action.confirmation();
        level.check(typed)?;
        if let ChangeAction::ToggleSetting { setting, on } = request.action {
            let seen = crate::arguments::setting_reply(&request.seen)?;
            return self.change(setting, on, &seen).await;
        }
        self.may_change()?;
        let change = self.prepare(&request.action, &request.seen, from).await;
        self.send_change(change).await
    }

    async fn prepare(&mut self, action: &ChangeAction, seen: &str, from: Requester) -> Prepared {
        match action {
            // `apply` has sent it another way.
            ChangeAction::ToggleSetting { .. } => Err(text::NOT_ALLOWED),
            ChangeAction::ClientRename { mac, name } => {
                let list = self.fresh(Kind::ClientName, mac, seen).await?;
                Change::client_name(&list, mac, name).map_err(no_change)
            }
            ChangeAction::ClientMesh { mac, enabled } => {
                let list = self.fresh(Kind::ClientMesh, mac, seen).await?;
                Change::client_mesh(&list, mac, *enabled).map_err(no_change)
            }
            ChangeAction::ClientIsolate { mac, enabled } => {
                self.client_isolate(mac, *enabled, seen, from).await
            }
            ChangeAction::ClientPriority { mac, enabled } => {
                self.router_only(Kind::ClientPriority)?;
                let qos = self.reply(Read::QosBandwidth).await?;
                let list = self.fresh(Kind::ClientPriority, mac, seen).await?;
                Change::client_priority(&list, &qos, mac, *enabled).map_err(no_change)
            }
            ChangeAction::ClientLinkPriority {
                mac, pin_current, ..
            } => {
                let units = self.reply(Read::DeviceList).await?;
                let wifi = self.reply(Read::WifiBandsInfo).await?;
                let list = self.fresh(Kind::ClientLink, mac, seen).await?;
                Change::client_link(&list, &units, &wifi, mac, *pin_current).map_err(no_change)
            }
            ChangeAction::ClientBlock { mac } => {
                let home = self.guarded(mac, from).await?;
                unchanged(Kind::ClientName, &home.clients, mac, seen)?;
                let list = self.reply(Read::BlockedList).await?;
                Change::client_block(&home.clients, &list, mac).map_err(no_change)
            }
            ChangeAction::ClientUnblock { mac } => {
                let list = self.fresh(Kind::ClientUnblock, "", seen).await?;
                Change::client_unblock(&list, mac).map_err(no_change)
            }
            ChangeAction::UnitLocation { device_id, preset } => {
                let units = self.fresh(Kind::UnitLocation, device_id, seen).await?;
                Change::unit_location(&units, device_id, preset).map_err(no_change)
            }
            ChangeAction::ReservationAdd { mac, ip } => {
                self.reservation_add(mac, address(ip)?, seen, from).await
            }
            ChangeAction::ReservationEdit {
                mac,
                old_ip,
                new_ip,
            } => {
                let (old, new) = (address(old_ip)?, address(new_ip)?);
                self.reservation_edit(mac, old, new, seen, from).await
            }
            ChangeAction::ReservationRemove { mac } => {
                self.reservation_remove(mac, seen, from).await
            }
            ChangeAction::StaticRouteAdd {
                name,
                network,
                mask,
                gateway,
            } => {
                let new = route(name, network, mask, gateway)?;
                let list = self.route_fits(Kind::RouteAdd, &new, seen).await?;
                Change::route_add(&list, &new).map_err(no_change)
            }
            ChangeAction::StaticRouteEdit {
                id,
                name,
                network,
                mask,
                gateway,
                enable,
            } => {
                let new = route(name, network, mask, gateway)?;
                let list = self.route_fits(Kind::RouteEdit, &new, seen).await?;
                Change::route_edit(&list, id, &new, *enable).map_err(no_change)
            }
            ChangeAction::StaticRouteRemove { id } => {
                let list = self.fresh(Kind::RouteRemove, "", seen).await?;
                Change::route_remove(&list, id).map_err(no_change)
            }
            ChangeAction::AppQosDisable => {
                let reply = self.fresh(Kind::AppQosOff, "", seen).await?;
                Change::app_qos_off(&reply).map_err(no_change)
            }
            ChangeAction::AppQosModes { modes } => {
                let reply = self.fresh(Kind::AppQosModes, "", seen).await?;
                let modes: Vec<_> = modes
                    .iter()
                    .map(|mode| AppMode {
                        selected: mode.selected,
                        priority: mode.priority.clone(),
                    })
                    .collect();
                Change::app_qos_modes(&reply, &modes).map_err(no_change)
            }
            ChangeAction::QosBandwidth {
                downstream_kbps,
                upstream_kbps,
                ..
            } => {
                let reply = self.fresh(Kind::QosRates, "", seen).await?;
                Change::qos_rates(&reply, *downstream_kbps, *upstream_kbps).map_err(no_change)
            }
            ChangeAction::GuestEnable { enabled } => {
                let wifi = self.fresh(Kind::GuestPower, "", seen).await?;
                Change::guest_power(&wifi, *enabled).map_err(no_change)
            }
            ChangeAction::GuestDuration { seconds } => {
                let wifi = self.fresh(Kind::GuestTime, "", seen).await?;
                Change::guest_time(&wifi, *seconds).map_err(no_change)
            }
            ChangeAction::GuestIsolation { enabled } => {
                let wifi = self.fresh(Kind::GuestIsolation, "", seen).await?;
                Change::guest_isolation(&wifi, *enabled).map_err(no_change)
            }
            ChangeAction::GuestBandwidth {
                enable,
                downstream_kbps,
                upstream_kbps,
            } => {
                let limit = GuestLimit {
                    on: *enable,
                    down: *downstream_kbps,
                    up: *upstream_kbps,
                };
                let raw = self.raw(ChangeRead::WifiBandsInfo, Kind::GuestLimit, seen);
                Change::guest_limit(&raw.await?, limit).map_err(no_change)
            }
            ChangeAction::MloUpdate { enabled, bands } => {
                self.reply(Read::WifiBandsInfo).await?;
                let raw = self.raw(ChangeRead::Mlo, Kind::Mlo, seen).await?;
                Change::mlo(&raw, *enabled, bands).map_err(no_change)
            }
            ChangeAction::EcoMode { enabled, .. } => {
                self.reply(Read::WifiBandsInfo).await?;
                let reply = self.fresh(Kind::EcoMode, "", seen).await?;
                Change::eco_mode(&reply, *enabled).map_err(no_change)
            }
        }
    }

    /// WCT-034.
    async fn client_isolate(
        &mut self,
        mac: &str,
        on: bool,
        seen: &str,
        from: Requester,
    ) -> Prepared {
        self.router_only(Kind::ClientIsolated)?;
        let network = self.reply(Read::ClientIsolation).await?;
        let clients = if on {
            let home = self.guarded(mac, from).await?;
            unchanged(Kind::ClientIsolated, &home.clients, mac, seen)?;
            home.clients
        } else {
            self.fresh(Kind::ClientIsolated, mac, seen).await?
        };
        Change::client_isolated(&clients, &network, mac, on).map_err(no_change)
    }

    /// The block guard with fresh answers (WCT-022). The client list comes last.
    async fn guarded(&mut self, mac: &str, from: Requester) -> Result<HomeReplies, &'static str> {
        let mac = Mac::parse(mac).ok_or(text::NOT_ALLOWED)?;
        let home = self.home_replies().await?;
        let guard = Guard::new(from, &self.shell.own_addresses(), &home.home())?;
        guard.may_block(mac)?;
        Ok(home)
    }

    /// WCT-024, WCT-045, WCT-046.
    async fn reservation_add(
        &mut self,
        device: &str,
        new: Ipv4Addr,
        seen: &str,
        from: Requester,
    ) -> Prepared {
        let mac = Mac::parse(device).ok_or(text::NOT_ALLOWED)?;
        let (home, leases) = self.home_with_leases(Kind::ReservationAdd).await?;
        let guard = Guard::new(from, &self.shell.own_addresses(), &home.home())?;
        guard.may_reserve(mac, new)?;
        let list = self.fresh(Kind::ReservationAdd, "", seen).await?;
        addresses::reservation(&home.home(), &leases, &list, mac, new)?;
        let written = as_the_router_writes(&home.clients, device);
        Change::reservation_add(&list, &written, new).map_err(no_change)
    }

    async fn reservation_edit(
        &mut self,
        device: &str,
        old: Ipv4Addr,
        new: Ipv4Addr,
        seen: &str,
        from: Requester,
    ) -> Prepared {
        let mac = Mac::parse(device).ok_or(text::NOT_ALLOWED)?;
        let (home, leases) = self.home_with_leases(Kind::ReservationEdit).await?;
        let guard = Guard::new(from, &self.shell.own_addresses(), &home.home())?;
        guard.may_change_reservation(mac, Some(old))?;
        guard.may_reserve(mac, new)?;
        let list = self.fresh(Kind::ReservationEdit, "", seen).await?;
        addresses::reservation(&home.home(), &leases, &list, mac, new)?;
        Change::reservation_edit(&list, device, old, new).map_err(no_change)
    }

    async fn reservation_remove(&mut self, device: &str, seen: &str, from: Requester) -> Prepared {
        let mac = Mac::parse(device).ok_or(text::NOT_ALLOWED)?;
        self.router_only(Kind::ReservationRemove)?;
        let home = self.home_replies().await?;
        let guard = Guard::new(from, &self.shell.own_addresses(), &home.home())?;
        let list = self.fresh(Kind::ReservationRemove, "", seen).await?;
        guard.may_change_reservation(mac, reserved_for(&list, mac))?;
        Change::reservation_remove(&list, device).map_err(no_change)
    }

    /// WCT-111, WCT-112. Gives the fresh list of routes.
    async fn route_fits(
        &mut self,
        kind: Kind,
        new: &Route,
        seen: &str,
    ) -> Result<Value, &'static str> {
        self.router_only(kind)?;
        let table = self.reply(Read::SystemRoutes).await?;
        let home = self.home_replies().await?;
        let list = self.fresh(kind, "", seen).await?;
        // A form that is not known says so, and not that something overlaps.
        if kind.view(&list, "").is_none() {
            return Err(text::UNKNOWN_FORM);
        }
        let host = self.shell.own_addresses().ips;
        addresses::route(&home.home(), &list, &table, &host, new)?;
        Ok(list)
    }

    fn router_only(&self, kind: Kind) -> Answer {
        if needs_router_mode(kind) && self.is_access_point() {
            return Err(text::ACCESS_POINT);
        }
        Ok(())
    }

    /// Reads what the change is made from, and compares it with what the user saw
    /// (WCT-013).
    async fn fresh(
        &mut self,
        kind: Kind,
        target: &str,
        seen_by_user: &str,
    ) -> Result<Value, &'static str> {
        self.router_only(kind)?;
        let reply = self.reply(kind.read()).await?;
        unchanged(kind, &reply, target, seen_by_user)?;
        Ok(reply)
    }

    /// Like [`Self::fresh`], with the passwords that the body has to repeat.
    async fn raw(
        &mut self,
        read: ChangeRead,
        kind: Kind,
        seen_by_user: &str,
    ) -> Result<RawReply, &'static str> {
        let raw = self.fetch_raw(read).await.ok_or(text::NOT_READ)?;
        unchanged(kind, &raw.without_secrets(), "", seen_by_user)?;
        Ok(raw)
    }

    async fn reply(&mut self, read: Read) -> Result<Value, &'static str> {
        if !self.fetch(read).await {
            return Err(text::NOT_READ);
        }
        let reply = self.cache.reply(read.name()).cloned();
        reply.ok_or(text::NOT_READ)
    }

    async fn home_with_leases(&mut self, kind: Kind) -> Result<(HomeReplies, Value), &'static str> {
        self.router_only(kind)?;
        let leases = self.reply(Read::DhcpLeases).await?;
        Ok((self.home_replies().await?, leases))
    }

    async fn home_replies(&mut self) -> Result<HomeReplies, &'static str> {
        Ok(HomeReplies {
            lan: self.reply(Read::LanIp).await?,
            dhcp: self.reply(Read::DhcpServer).await?,
            wan: self.reply(Read::WanLanStatus).await?,
            units: self.reply(Read::DeviceList).await?,
            clients: self.reply(Read::ClientList).await?,
            access_point: self.is_access_point(),
        })
    }
}

/// WCT-013. Without a view the change itself finds out why.
fn unchanged(kind: Kind, reply: &Value, target: &str, seen_by_user: &str) -> Answer {
    if seen(kind, reply, target).is_some_and(|now| now != seen_by_user) {
        return Err(text::CHANGED_SINCE);
    }
    Ok(())
}

fn address(text: &str) -> Result<Ipv4Addr, &'static str> {
    text.parse().map_err(|_| text::NOT_ALLOWED)
}

fn route(name: &str, network: &str, mask: &str, gateway: &str) -> Result<Route, &'static str> {
    let route = Route {
        name: name.to_owned(),
        network: address(network)?,
        mask: address(mask)?,
        gateway: address(gateway)?,
    };
    route.check().map_err(no_change)?;
    Ok(route)
}

/// WCT-018: as in the client list, otherwise in upper case with hyphens.
fn as_the_router_writes(clients: &Value, device: &str) -> String {
    let all = clients["client_list"].as_array().into_iter().flatten();
    let mut macs = all.filter_map(|client| client["mac"].as_str());
    if let Some(known) = macs.find(|mac| pydeco::same_mac(mac, device)) {
        return known.to_owned();
    }
    let digits = device.chars().filter(char::is_ascii_hexdigit);
    let digits: Vec<char> = digits.map(|c| c.to_ascii_uppercase()).collect();
    let pairs = digits.chunks(2).map(|pair| pair.iter().collect::<String>());
    pairs.collect::<Vec<_>>().join("-")
}

fn reserved_for(list: &Value, mac: Mac) -> Option<Ipv4Addr> {
    let mut all = list["reservation_list"].as_array()?.iter();
    let entry = all.find(|it| it["mac"].as_str().and_then(Mac::parse) == Some(mac))?;
    crate::guard::ip(&entry["ip"])
}
