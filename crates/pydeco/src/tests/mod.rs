//! The client against the simulated router. The numbers (T-002 and so on) are
//! those of `docs/specifications/protocol/14-test-and-simulator.md`.

mod building;
mod building_wifi;
mod changing;
mod leaks;
mod reading;
mod sign_in;

use std::time::{Duration, Instant};

use crate::simulator::{Simulator, short_times};
use crate::{Connector, Router, RouterLink, SignInError, SignedIn};

async fn simulator() -> Simulator {
    Simulator::start().await.expect("the simulator starts")
}

/// Signs in with the right login.
async fn sign_in(router: &Simulator, app: &Router) -> Result<SignedIn<RouterLink>, SignInError> {
    app.sign_in(router.login(None), async |_| Ok(())).await
}

async fn link(router: &Simulator) -> RouterLink {
    let signed_in = sign_in(router, &router.connector(short_times())).await;
    signed_in.expect("signs in").link
}

/// Waits for something that happens in another task.
async fn eventually(what: &str, happened: impl Fn() -> bool) {
    let start = Instant::now();
    while !happened() {
        assert!(start.elapsed() < Duration::from_secs(5), "never: {what}");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

async fn all_closed(router: &Simulator) {
    eventually("every connection is closed", || {
        router.counts().open_connections == 0
    })
    .await;
}
