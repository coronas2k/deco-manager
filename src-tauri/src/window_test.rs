//! The real app in its real window, with the simulated router instead of a Deco,
//! for a person or a script that uses it. This is test code: no build of the app
//! contains it or the simulator. The login store is replaced as in every test.
//!
//! Run it where only loopback exists, because the Connection screen searches the
//! network: in a container with `--network none` and a virtual display.
//!
//! ```text
//! DECO_WINDOW_TEST=/an/empty/folder cargo test --locked -p deco \
//!     --features tauri/custom-protocol --lib -- --ignored window_test
//! ```
//!
//! The folder gets the state of the app (`session.json`), the login that the
//! simulated router accepts (`login.json`, new for each run), and a line in
//! `router.txt` whenever a login or a session begins or ends. With
//! `DECO_WINDOW_TEST_SAVED=1` that login is already in the login store.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use deco_session::SavedLogin;
use deco_session::record::RecordFile;
use pydeco::simulator::{Simulator, Timings};
use tauri::async_runtime::block_on;

use crate::{Logins, app, on_event};

#[test]
#[ignore = "opens a window and waits until it is closed"]
fn the_window_with_a_simulated_router() {
    let folder = std::env::var_os("DECO_WINDOW_TEST").expect("DECO_WINDOW_TEST: a folder");
    let folder = PathBuf::from(folder);
    let routes = std::fs::read_to_string("/proc/net/route").expect("routes");
    assert!(routes.lines().count() <= 1, "run this without a network");
    assert!(!tauri::is_dev(), "add --features tauri/custom-protocol");

    let router = Arc::new(block_on(Simulator::start()).expect("a simulated router"));
    #[cfg(feature = "safe-writes")]
    be_a_known_mesh(&router);
    let login = SavedLogin {
        host: router.address().into(),
        email: router.email().into(),
        password: router.password().into(),
    };
    let text = serde_json::to_string(&login).expect("serialises");
    std::fs::write(folder.join("login.json"), text).expect("login.json");
    let logins = Logins::default();
    if std::env::var_os("DECO_WINDOW_TEST_SAVED").is_some() {
        logins.save(login, logins.ticket()).expect("saved");
    }
    let log = std::fs::File::create(folder.join("router.txt")).expect("router.txt");
    let watched = Arc::clone(&router);
    std::thread::spawn(move || write_changes(&watched, log));

    // Tests run beside the main thread.
    let builder = tauri::Builder::default().any_thread();
    let connector = router.connector(Timings::default());
    let app = app(builder, connector, logins, |_| {
        RecordFile::new(Some(folder))
    });
    assert_eq!(app.run_return(on_event), 0);

    let closed = Instant::now();
    while router.counts().open_channels > 0 {
        assert!(closed.elapsed() < Duration::from_secs(1), "session is free");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Units and a light that the trial build may change.
#[cfg(feature = "safe-writes")]
fn be_a_known_mesh(router: &Simulator) {
    use pydeco::Read;
    let mut units = router.reply(Read::DeviceList);
    for unit in units["device_list"].as_array_mut().expect("units") {
        unit["device_model"] = "BE63".into();
    }
    router.set_reply(Read::DeviceList, units);
    router.set_firmware(None, "1.3.5 Build 26071712 Rel. 18941");
    let mut light = router.reply(Read::LedSchedule);
    light["led_individual_control"] = false.into();
    light["schedule"] = Vec::<bool>::new().into();
    router.set_reply(Read::LedSchedule, light);
}

fn write_changes(router: &Simulator, mut log: std::fs::File) {
    let mut last = None;
    loop {
        let counts = router.counts();
        let now = (counts.logins, counts.other_logins, counts.open_channels);
        if last != Some(now) {
            let (logins, other, open) = now;
            writeln!(log, "logins {logins}, other logins {other}, open {open}").expect("written");
            last = Some(now);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
