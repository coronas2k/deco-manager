//! The replies recorded for the first version, shown as if a router had sent them.

use deco_core::{NetData, UiSnapshot, apply_reply};
use serde_json::{Map, Value};

const REPLIES: &str = include_str!("../../archive/desktop/e2e/fixtures/tmp-raw-payloads.json");

/// These come first: later replies add to what they hold.
const FIRST: [&str; 3] = ["device_list", "client_list", "wifi_bands_info"];

pub fn snapshot() -> UiSnapshot {
    let replies: Map<String, Value> = serde_json::from_str(REPLIES).expect("valid recording");
    let mut net = NetData::default();
    let rest = replies.keys().map(String::as_str);
    let rest = rest.filter(|name| !FIRST.contains(name));
    for name in FIRST.into_iter().chain(rest) {
        apply_reply(&mut net, name, &replies[name]);
    }
    net.pulled_at_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|now| i64::try_from(now.as_secs()).ok());
    let host = replies["meta"]["host"].as_str().unwrap_or_default();
    UiSnapshot::from_net(&net, "connected", host, None, Vec::new())
}

#[cfg(test)]
mod tests {
    #[test]
    fn recording_fills_the_overview() {
        let snapshot = super::snapshot();
        assert_eq!(snapshot.internet, "online");
        assert_eq!(snapshot.units.len(), 3);
        assert!(snapshot.clients_reported);
        assert!(snapshot.units.iter().any(|unit| unit.cpu.is_some()));
    }
}
