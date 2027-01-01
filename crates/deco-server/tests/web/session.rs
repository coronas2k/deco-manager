//! One router session for all pages: WEB-10 to WEB-14 and WEB-31. Password
//! attempts are counted at the simulated router.

use std::sync::Arc;
use std::time::{Duration, Instant};

use deco_server::Times;
use pydeco::simulator::Simulator;
use serde_json::{Value, json};
use tokio::time::sleep;

use crate::common::*;

/// Longer than the server waits after the last page.
const AWAY: Duration = Duration::from_millis(1200);
/// The least time between two attempts at the router.
const SPACING: Duration = Duration::from_secs(5);

fn is_free(server: &Running) -> bool {
    server.router.counts().open_channels == 0
}

async fn connected(server: &Running, browser: &Browser) -> Page {
    let mut page = browser.page().await;
    let answer = browser.send("connect", &server.login()).await;
    assert_eq!(answer.status, 200, "{}", answer.body);
    page.until_status("connected").await;
    page
}

/// WEB-10 and WEB-11.
#[tokio::test]
async fn all_pages_show_one_session() {
    let server = Running::new().await;
    let one = server.browser();
    let mut page = connected(&server, &one).await;
    let mut first = page.until("units", |s| s["units"] != json!([])).await;

    // A second browser, a second tab, reloads and lost connections.
    let two = server.browser();
    for _ in 0..5 {
        drop(two.page().await);
        drop(one.page().await);
    }
    let mut other = two.page().await;
    let mut second = other.until("units", |s| s["units"] != json!([])).await;
    // The slow values may still arrive between the two looks.
    for snapshot in [&mut first, &mut second] {
        assert_eq!(snapshot["status"], "connected");
        assert_eq!(snapshot["units"].as_array().map(Vec::len), Some(3));
    }
    assert_eq!(first["units"][0]["mac"], second["units"][0]["mac"]);
    assert_eq!(
        one.send("current_snapshot", &json!({})).await.json(),
        two.send("current_snapshot", &json!({})).await.json()
    );

    // Connect on a page that did not notice, with the right and a wrong password.
    assert_eq!(two.send("connect", &server.login()).await.status, 200);
    assert_eq!(two.send("connect", &server.wrong_login()).await.status, 200);
    for command in ["pull", "resume_session"] {
        assert_eq!(two.send(command, &json!({})).await.status, 200);
    }
    sleep(Duration::from_millis(300)).await;
    let counts = server.router.counts();
    assert_eq!((counts.logins, counts.open_channels), (1, 1));

    // What one does, everybody sees.
    assert_eq!(two.send("disconnect", &json!({})).await.status, 200);
    page.until_status("disconnected").await;
    other.until_status("disconnected").await;
    server.until("the session is free", is_free).await;
}

#[tokio::test]
async fn a_page_can_search_the_network_of_the_server() {
    let server = Running::new().await;
    let browser = server.browser();
    let found = browser.send("discover", &json!({})).await;
    assert_eq!(found.status, 200);
    assert_eq!(found.json(), json!([{ "ip": "127.0.0.1", "model": "X00" }]));
}

/// WEB-11.
#[tokio::test]
async fn two_presses_at_once_make_one_attempt() {
    let server = Running::new().await;
    let (one, two) = (server.browser(), server.browser());
    let (mut page, mut other) = (one.page().await, two.page().await);
    let login = server.login();
    let (a, b) = tokio::join!(one.send("connect", &login), two.send("connect", &login));
    let mut answers = [a.status, b.status];
    answers.sort_unstable();
    assert_eq!(answers, [200, 409]);
    page.until_status("connected").await;
    other.until_status("connected").await;
    assert_eq!(server.attempts(), 1);
}

/// WEB-11 and WEB-13.
#[tokio::test]
async fn a_wrong_password_locks_every_page_and_survives_a_restart() {
    let server = Running::new().await;
    let (one, two) = (server.browser(), server.browser());
    let (mut page, mut other) = (one.page().await, two.page().await);
    one.send("connect", &server.wrong_login()).await;
    page.until_state("locked").await;
    other.until_state("locked").await;
    drop((page, other));

    let server = server.restart(times(), &[]).await;
    let (one, two) = (server.browser(), server.browser());
    for browser in [&one, &two] {
        browser.page().await.until_state("locked").await;
        let mut saved = server.login();
        saved["password"] = Value::Null;
        assert_eq!(browser.send("connect", &saved).await.status, 409);
        browser.send("resume_session", &json!({})).await;
        browser.send("pull", &json!({})).await;
    }
    sleep(AWAY).await;
    let mut page = two.page().await;
    page.until_state("locked").await;
    assert_eq!(server.attempts(), 1, "nothing retried");

    // Only a typed password goes on, with one attempt.
    assert_eq!(two.send("connect", &server.login()).await.status, 200);
    page.until_status("connected").await;
    assert_eq!(server.attempts(), 2);
}

/// WEB-12.
#[tokio::test]
async fn the_session_ends_after_the_last_page_and_comes_back_once() {
    let server = Running::new().await;
    let (one, two) = (server.browser(), server.browser());
    let page = connected(&server, &one).await;
    let other = two.page().await;
    drop(page);
    sleep(AWAY).await;
    assert!(!is_free(&server), "one page is still visible");

    // Hidden for a moment, as in a reload.
    drop(other);
    sleep(Duration::from_millis(100)).await;
    let other = two.page().await;
    sleep(AWAY).await;
    assert!(!is_free(&server));

    drop(other);
    server.until("the session is free", is_free).await;
    assert_eq!(server.attempts(), 1);
    sleep(SPACING).await;
    assert_eq!(server.attempts(), 1, "nobody is there");

    // Both come back at the same moment.
    let (mut page, mut other) = tokio::join!(one.page(), two.page());
    server.until("connected again", |s| s.attempts() == 2).await;
    page.until_status("connected").await;
    other.until_status("connected").await;
    sleep(AWAY).await;
    assert_eq!(server.attempts(), 2);
    assert!(!is_free(&server));
}

/// WEB-12: a phone that leaves the home network closes nothing.
#[tokio::test]
async fn a_page_that_vanished_stops_counting() {
    let times = Times {
        stream: Duration::from_millis(800),
        ..times()
    };
    let server = Running::with(times, &[]).await;
    let browser = server.browser();
    // Nobody reads from this one, and nobody closes it.
    let _vanished = connected(&server, &browser).await;
    server.until("the session is free", is_free).await;
    assert_eq!(server.attempts(), 1);
}

/// WEB-12: a return is no reason to try where the rules forbid it.
#[tokio::test]
async fn a_return_changes_nothing_while_paused_or_waiting() {
    let server = Running::new().await;
    let browser = server.browser();
    let mut page = connected(&server, &browser).await;
    let pause = json!({ "background": false });
    assert_eq!(browser.send("pause_session", &pause).await.status, 200);
    page.until_state("paused").await;
    drop(page);
    sleep(SPACING).await;
    let mut page = browser.page().await;
    page.until_state("paused").await;
    sleep(AWAY).await;
    assert_eq!(server.attempts(), 1);
    let answer = browser.send("resume_session", &json!({})).await;
    assert_eq!(answer.status, 200, "the user ends it");
    page.until_status("connected").await;
    assert_eq!(server.attempts(), 2);

    // The TP-Link app takes the session.
    server.router.take_session(Duration::from_secs(60));
    sleep(SPACING).await;
    browser.send("pull", &json!({})).await;
    page.until_state("waiting").await;
    let attempts = server.attempts();
    drop(page);
    sleep(AWAY).await;
    browser.page().await.until_state("waiting").await;
    sleep(AWAY).await;
    assert_eq!(server.attempts(), attempts);
}

/// A page that is still there must not end the session for the others.
#[tokio::test]
async fn a_page_cannot_say_that_nobody_is_there() {
    let server = Running::new().await;
    let browser = server.browser();
    let _page = connected(&server, &browser).await;
    let away = json!({ "background": true });
    assert_eq!(browser.send("pause_session", &away).await.status, 409);
    sleep(Duration::from_millis(200)).await;
    assert!(!is_free(&server));
}

/// WEB-13. The first look at the folder is fine, then the disk is full.
#[tokio::test]
async fn no_password_goes_out_when_the_lock_cannot_be_saved() {
    let server = Running::new().await;
    // A folder in the place of the file stops every write, also for root.
    std::fs::create_dir(server.folder.0.join("data/session.json.new")).unwrap();
    let browser = server.browser();
    let mut page = browser.page().await;
    browser.send("connect", &server.login()).await;
    let snapshot = page.until_status("failed").await;
    assert!(snapshot["error"].as_str().unwrap().contains("save"));
    assert_eq!(server.attempts(), 0);
}

/// WEB-03: any page can change the light, and the others see the result.
#[tokio::test]
async fn a_page_switches_night_mode_once_for_everybody() {
    let server = Running::new().await;
    let one = server.browser();
    let two = server.browser();
    // Without a session nothing is sent, and nobody signs in for it.
    let early = json!({ "setting": "night_mode", "on": false, "seen": "{}" });
    let refused = one.send("change_setting", &early).await;
    assert_eq!(refused.status, 409);
    assert_eq!(server.attempts(), 0);

    let mut page = connected(&server, &one).await;
    page.until("the light", |s| s["led_schedule"] != "").await;
    let mut other = two.page().await;
    let light = one.send("setting_state", &json!({})).await.json();
    let light = &light["settings"][0];
    assert_eq!(
        (&light["setting"], &light["on"]),
        (&json!("night_mode"), &json!(true))
    );
    let press = json!({ "setting": "night_mode", "on": false, "seen": light["reply"] });
    let answer = one.send("change_setting", &press).await;
    assert_eq!(answer.status, 200, "{}", answer.body);
    other
        .until("the change", |s| s["led_schedule"] == "On · Night mode off")
        .await;
    let light = two.send("setting_state", &json!({})).await.json();
    assert_eq!(light["settings"][0]["on"], false);
    assert_eq!(light["change"]["stage"], "done");
    let unknown = json!({ "setting": "firmware", "on": true, "seen": "{}" });
    assert_eq!(two.send("change_setting", &unknown).await.status, 400);
    // The same press again was for a value that is gone.
    assert_eq!(two.send("change_setting", &press).await.status, 409);

    let requests = server.router.counts().requests;
    let changes = requests.iter().filter(|it| it.opcode == 0x401B);
    assert_eq!((changes.count(), server.attempts()), (1, 1));
}

/// WEB-14.
#[tokio::test]
async fn a_stop_frees_the_router_at_once() {
    let server = Running::new().await;
    let browser = server.browser();
    let _page = connected(&server, &browser).await;
    assert!(!is_free(&server));
    let started = Instant::now();
    let (router, _) = server.stop().await;
    assert!(started.elapsed() < Duration::from_secs(5));
    let free = || router.counts().open_channels == 0;
    until("the session is free", free).await;
}

fn write_login(folder: &Folder, router: &Simulator, password: &str) -> String {
    let login = json!({
        "host": router.address(), "email": router.email(), "password": password,
    });
    folder.write("login.json", &login.to_string())
}

/// WEB-31 with WEB-12.
#[tokio::test]
async fn a_login_file_connects_once_and_lets_go_without_a_page() {
    let server = Running::new().await;
    let file = write_login(&server.folder, &server.router, server.router.password());
    let server = server.restart(times(), &[("DECO_LOGIN_FILE", &file)]).await;
    server.until("signed in", |s| s.attempts() == 1).await;
    server.until("connected", |s| !is_free(s)).await;
    server
        .until("free although nobody ever came", is_free)
        .await;
    sleep(SPACING).await;
    assert_eq!(server.attempts(), 1);

    let browser = server.browser();
    let mut page = browser.page().await;
    page.until_status("connected").await;
    assert_eq!(server.attempts(), 2);
    let saved = browser.send("saved_login", &json!({})).await.json();
    assert_eq!(saved["email"], server.router.email());
    let answer = browser.send("forget_login", &json!({})).await;
    assert_eq!(answer.status, 200);
    let saved = browser.send("saved_login", &json!({})).await.json();
    assert_eq!(saved, Value::Null);
    assert!(!is_free(&server), "forgetting does not disconnect");
}

/// WEB-31: `restart: unless-stopped` must not use up the attempts of the router.
#[tokio::test]
async fn a_wrong_login_file_costs_one_attempt_however_often_the_server_starts() {
    let mut server = Running::new().await;
    let file = write_login(&server.folder, &server.router, "not the password");
    let settings = [("DECO_LOGIN_FILE", file.as_str())];
    server = server.restart(times(), &settings).await;
    server.until("signed in", |s| s.attempts() == 1).await;
    for _ in 0..4 {
        server = server.restart(times(), &settings).await;
        let browser = server.browser();
        browser.page().await.until_state("locked").await;
        sleep(Duration::from_millis(300)).await;
    }
    assert_eq!(server.attempts(), 1);
}

/// The server crashed between the password and the answer.
#[tokio::test]
async fn a_start_after_a_crash_is_locked() {
    let router = Arc::new(Simulator::start().await.unwrap());
    let folder = Arc::new(Folder::new());
    std::fs::create_dir(folder.0.join("data")).unwrap();
    let marker = json!({ "lock": null, "login_started_ms": 5, "trusted_keys": {} });
    std::fs::write(folder.0.join("data/session.json"), marker.to_string()).unwrap();
    let file = write_login(&folder, &router, router.password());
    let settings = [("DECO_LOGIN_FILE", file.as_str())];
    let server = start_with(&router, &folder, times(), &settings)
        .await
        .unwrap();
    let browser = server.browser();
    browser.page().await.until_state("locked").await;
    sleep(Duration::from_millis(300)).await;
    assert_eq!(server.attempts(), 0);
}
