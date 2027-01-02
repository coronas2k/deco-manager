//! What every version of Deco does with the router: one task that owns the
//! connection, the checks of what a page sends, the file with the lock and the
//! trusted keys, and the rules for the login. The apps and the web server add a
//! screen and a place for the login.

use std::sync::{Mutex, MutexGuard};

use deco_core::{NetData, UiFoundDeco, UiSnapshot};
use pydeco::{Connector, SearchError};

mod action;
mod addresses;
pub mod arguments;
pub mod guard;
mod login;
pub mod record;
mod session;
mod setting;
#[cfg(test)]
mod simulator_tests;

pub use action::{AppQosModeEdit, ChangeAction, ChangeRequest, Confirm};
pub use guard::{OwnAddresses, Requester};
pub use login::{SavedLogin, SavedLoginView, connect_command};
pub use session::changes::{
    AppQosModeState, AppQosState, ChangeStage, ClientState, EcoState, GuestLimitState, GuestState,
    ListState, MloState, Offer, QosState, RouteState, RoutesState, SettingChange, SettingState,
    SettingsState, UnitState,
};
pub use session::{Command, Handle, Shell, Task, session, text};
pub use setting::Setting;

const NO_NETWORK: &str = "Deco is not connected to a home network.";
const SEARCH_BLOCKED: &str = "The system did not allow the search of the local network.";

/// What the screens show before the session says anything.
pub fn disconnected() -> UiSnapshot {
    UiSnapshot::from_net(&NetData::default(), "disconnected", "", None, Vec::new())
}

/// Searches the local network. Sends no password.
pub async fn discover(router: &impl Connector) -> Result<Vec<UiFoundDeco>, &'static str> {
    let found = router.search().await.map_err(|error| match error {
        SearchError::NoNetwork => NO_NETWORK,
        SearchError::Socket => SEARCH_BLOCKED,
    })?;
    let found = found.into_iter().map(|deco| UiFoundDeco {
        ip: deco.address.to_string(),
        model: deco.model.unwrap_or_default(),
    });
    Ok(found.collect())
}

/// For values that a panic cannot leave half changed.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_start_claims_nothing() {
        let snapshot = disconnected();
        assert_eq!(snapshot.status, "disconnected");
        assert_eq!(snapshot.internet, "unreported");
        assert!(!snapshot.units_reported && !snapshot.clients_reported);
    }

    /// A name in only one of the two lists would never be read.
    #[test]
    fn the_plan_and_the_router_know_the_same_reads() {
        let mut planned: Vec<_> = deco_core::reads::ReadCache::plan().collect();
        let mut known: Vec<_> = pydeco::Read::ALL.iter().map(|read| read.name()).collect();
        planned.sort_unstable();
        known.sort_unstable();
        assert_eq!(planned, known);
    }

    /// A read without a parser would be a request whose reply is thrown away.
    #[test]
    fn every_read_has_a_parser() {
        for read in pydeco::Read::ALL {
            let mut net = NetData::default();
            let empty = serde_json::json!({});
            assert!(
                deco_core::apply_reply(&mut net, read.name(), &empty),
                "{read:?}"
            );
        }
    }
}
