//! Who gets in: WEB-03, WEB-22, WEB-24, WEB-25, WEB-30 and WEB-32.

use std::time::Duration;

use serde_json::{Value, json};

use crate::common::*;

/// Every command with good arguments. The stream is a GET request.
fn commands() -> Vec<(&'static str, Value)> {
    vec![
        ("current_snapshot", json!({})),
        ("pull", json!({ "byUser": true })),
        (
            "connect",
            json!({ "host": "127.0.0.1", "email": "a@example.com", "password": "x" }),
        ),
        ("disconnect", json!({})),
        ("discover", json!({})),
        ("pause_session", json!({ "background": false })),
        ("resume_session", json!({})),
        ("trust_host_key", json!({ "fingerprint": "SHA256:abc" })),
        ("saved_login", json!({})),
        ("forget_login", json!({})),
        ("setting_state", json!({})),
        (
            "change_setting",
            json!({ "setting": "upnp", "on": false, "seen": "{}" }),
        ),
        (
            "change",
            json!({ "request": {
                "action": { "kind": "toggle_setting", "setting": "upnp", "on": false },
                "seen": "{}",
            } }),
        ),
        ("clear_change", json!({ "sinceMs": 1 })),
    ]
}

/// Sends everything with these headers and expects the same refusal each time.
async fn all_refused(browser: &Browser, headers: &[(String, String)], status: u16, why: &str) {
    for (command, arguments) in commands() {
        let path = format!("/api/{command}");
        let answer = browser
            .request("POST", &path, headers, &arguments.to_string())
            .await;
        assert_eq!(answer.status, status, "{command}: {why}");
    }
    let answer = browser.request("GET", "/api/snapshots", headers, "").await;
    assert_eq!(answer.status, status, "snapshots: {why}");
}

fn with(headers: &[(String, String)], name: &str, value: Option<&str>) -> Vec<(String, String)> {
    let mut headers = headers.to_vec();
    headers.retain(|(key, _)| key != name);
    if let Some(value) = value {
        headers.push((name.into(), value.into()));
    }
    headers
}

/// The arguments above are written as the page writes them (`src/lib/backend.ts`).
#[tokio::test]
async fn the_server_understands_every_command_of_the_page() {
    let server = Running::new().await;
    let browser = server.browser();
    for (command, arguments) in commands() {
        let status = browser.send(command, &arguments).await.status;
        assert_ne!(status, 400, "{command}");
    }
}

/// Rule 1: a change has a name and its own arguments. There is no way to send a number,
/// a body or anything else with it.
#[tokio::test]
async fn a_change_with_anything_unknown_is_refused() {
    let server = Running::new().await;
    let browser = server.browser();
    let switch = json!({ "kind": "toggle_setting", "setting": "upnp", "on": false });
    let with = |key: &str, value: Value| {
        let mut action = switch.clone();
        action[key] = value;
        json!({ "request": { "action": action, "seen": "{}" } })
    };
    for body in [
        with("opcode", json!(0x424B)),
        with("params", json!({ "enable": false })),
        with("kind", json!("raw")),
        with("setting", json!("reboot")),
        with("on", json!("yes")),
        json!({ "request": { "action": switch } }),
        json!({ "request": { "action": switch, "seen": "{}", "from": "192.0.2.7" } }),
        json!({ "request": { "action": switch, "seen": "{}" }, "opcode": 0x424B }),
        json!({ "action": switch, "seen": "{}" }),
    ] {
        let answer = browser.send("change", &body).await;
        assert_eq!(answer.status, 400, "{body}: {answer:?}");
    }
}

/// WEB-03: there is no sign-in, no other command, and no other file.
#[tokio::test]
async fn every_browser_gets_the_page_and_the_commands_at_once() {
    let server = Running::new().await;
    let browser = server.browser();
    let page = browser.get("/").await;
    assert_eq!(page.status, 200);
    assert!(page.body.contains("<html"));
    assert_eq!(browser.get("/index.html").await.status, 200);
    assert_eq!(browser.get("/../Cargo.toml").await.status, 404);
    for command in ["current_snapshot", "saved_login", "pull"] {
        let answer = browser.send(command, &json!({})).await;
        assert_eq!(answer.status, 200, "{command}");
        assert_eq!(answer.header("set-cookie"), None, "{command}");
    }
    browser.page().await;
    for command in ["nothing", "sign_in", "sign_out", "set"] {
        let answer = browser.send(command, &json!({})).await;
        assert_eq!(answer.status, 404, "{command}");
    }
}

/// WEB-24.
#[tokio::test]
async fn another_page_cannot_read_or_send_anything() {
    let server = Running::new().await;
    let browser = server.browser();
    let own = browser.own_headers();
    let port = server.address.port();
    for origin in [
        "http://evil.example".to_owned(),
        "null".to_owned(),
        // Another program on the same computer.
        "http://127.0.0.1:1".to_owned(),
        format!("https://127.0.0.1:{port}"),
        format!("http://127.0.0.1:{port}.evil.example"),
        format!("http://localhost:{port}"),
        String::new(),
    ] {
        let headers = with(&own, "Origin", Some(&origin));
        all_refused(&browser, &headers, 403, &origin).await;
    }
    for site in ["cross-site", "same-site", "none", ""] {
        let headers = with(&own, "Sec-Fetch-Site", Some(site));
        all_refused(&browser, &headers, 403, site).await;
    }
    // Without a word about where it comes from, nothing works, not even reading.
    let silent = with(&with(&own, "Origin", None), "Sec-Fetch-Site", None);
    all_refused(&browser, &silent, 403, "no origin at all").await;
    let without = with(&own, "Origin", None);
    for (command, arguments) in commands() {
        let path = format!("/api/{command}");
        let body = arguments.to_string();
        let answer = browser.request("POST", &path, &without, &body).await;
        assert_eq!(answer.status, 403, "{command} needs the origin");
        // A form of another page can send this kind without asking.
        let form = with(&own, "Content-Type", Some("text/plain"));
        let answer = browser.request("POST", &path, &form, &body).await;
        assert_eq!(answer.status, 400, "{command}");
        let answer = browser.request("GET", &path, &own, "").await;
        assert_eq!(answer.status, 405, "{command}");
    }
    assert_eq!(server.router.counts().connections, 0);

    // Browsers send no origin when a page reads from its own server.
    browser.page_with(&without).await;
    assert_eq!(browser.send("pull", &json!({})).await.status, 200);
}

/// WEB-24, and the usual first mistake behind a published container port.
#[tokio::test]
async fn only_known_host_names_are_answered() {
    let server = Running::new().await;
    let mut browser = server.browser();
    let port = server.address.port();
    for host in [
        "evil.example".to_owned(),
        format!("evil.example:{port}"),
        format!("192.0.2.10:{port}"),
        format!("127.0.0.1.evil.example:{port}"),
        "a@127.0.0.1".to_owned(),
        "<script>evil</script>".to_owned(),
        String::new(),
    ] {
        browser.host.clone_from(&host);
        all_refused(&browser, &browser.own_headers(), 421, &host).await;
        let answer = browser.get("/").await;
        assert_eq!(answer.status, 421, "{host}: not even the page");
        assert!(
            answer.body.starts_with("This server does not know"),
            "{}",
            answer.body
        );
        assert_eq!(
            answer.header("content-type"),
            Some("text/plain; charset=utf-8")
        );
        assert!(answer.body.contains("DECO_HOSTS"), "{}", answer.body);
        assert!(!format!("{answer:?}").contains("evil"), "{answer:?}");
        assert!(!answer.body.contains("192.0.2.10"), "{answer:?}");
    }
    let two = [
        ("Host".to_owned(), format!("127.0.0.1:{port}")),
        ("Host".to_owned(), "evil.example".to_owned()),
    ];
    let answer = browser.request("GET", "/", &two, "").await;
    assert!(matches!(answer.status, 400 | 421), "{answer:?}");
    let log = LOG.lock().unwrap().clone();
    assert!(log.contains("DECO_HOSTS") && !log.contains("evil"), "{log}");

    for host in [format!("localhost:{port}"), format!("LOCALHOST:{port}")] {
        browser.host.clone_from(&host);
        assert_eq!(browser.get("/").await.status, 200, "{host}");
        let answer = browser.send("saved_login", &json!({})).await;
        assert_eq!(answer.status, 200, "{host}");
    }

    let hosts = [("DECO_HOSTS", "deco.lan, 192.0.2.10")];
    let server = server.restart(times(), &hosts).await;
    for name in ["deco.lan", "192.0.2.10"] {
        let mut browser = Browser::new(server.address);
        browser.host = format!("{name}:{port}");
        let answer = browser.send("saved_login", &json!({})).await;
        assert_eq!(answer.status, 200, "{name}");
        browser.page().await;
    }
    let mut browser = Browser::new(server.address);
    browser.host = "evil.example".into();
    all_refused(&browser, &browser.own_headers(), 421, "still unknown").await;
}

/// WEB-22: only the named proxy may speak for others.
#[tokio::test]
async fn a_proxy_has_to_be_named_and_to_use_https() {
    let server = Running::new().await;
    let mut browser = server.browser();
    for (name, value) in [
        ("X-Forwarded-For", "192.0.2.7"),
        ("X-Forwarded-Proto", "https"),
        ("Forwarded", "for=192.0.2.7"),
    ] {
        let headers = with(&browser.own_headers(), name, Some(value));
        all_refused(&browser, &headers, 403, "a proxy without a name").await;
    }

    let hosts = ("DECO_HOSTS", "deco.lan");
    let server = server
        .restart(times(), &[hosts, ("DECO_PROXY", "192.0.2.1")])
        .await;
    browser.address = server.address;
    browser.host = "deco.lan".into();
    all_refused(&browser, &browser.own_headers(), 403, "not the proxy").await;
    // The check of the container still works.
    assert_eq!(browser.get("/health").await.status, 204);

    let server = server
        .restart(times(), &[hosts, ("DECO_PROXY", "127.0.0.1")])
        .await;
    browser.address = server.address;
    browser.scheme = "https";
    let through = |proto| with(&browser.own_headers(), "X-Forwarded-Proto", Some(proto));
    all_refused(&browser, &through("http"), 403, "http").await;
    // What the browser itself claims comes first and does not count.
    all_refused(&browser, &through("https, http"), 403, "http last").await;
    all_refused(&browser, &browser.own_headers(), 403, "no word of https").await;

    let headers = through("http, https");
    let answer = browser
        .request("POST", "/api/saved_login", &headers, "{}")
        .await;
    assert_eq!(answer.status, 200, "{}", answer.body);
    browser.page_with(&headers).await;
    let foreign = with(&headers, "Origin", Some("https://evil.example"));
    all_refused(&browser, &foreign, 403, "another page").await;
}

/// WEB-25.
#[tokio::test]
async fn every_answer_carries_the_policy() {
    let server = Running::new().await;
    let browser = server.browser();
    let mut stranger = Browser::new(server.address);
    stranger.host = "evil.example".into();
    let answers = [
        browser.get("/").await,
        browser.get("/nothing").await,
        browser.get("/health").await,
        browser.send("saved_login", &json!({})).await,
        browser.send("nothing", &json!({})).await,
        browser
            .request("PUT", "/api/pull", &browser.own_headers(), "")
            .await,
        stranger.get("/").await,
    ];
    for answer in &answers {
        let policy = answer.header("content-security-policy").expect("a policy");
        for rule in [
            "default-src 'self'",
            "connect-src 'self'",
            "object-src 'none'",
            "base-uri 'none'",
            "form-action 'none'",
            "frame-ancestors 'none'",
        ] {
            assert!(policy.contains(rule), "{policy}");
        }
        assert!(!policy.contains("unsafe"), "{policy}");
        assert_eq!(answer.header("x-content-type-options"), Some("nosniff"));
        assert_eq!(answer.header("referrer-policy"), Some("no-referrer"));
        assert_eq!(answer.header("access-control-allow-origin"), None);
        assert_eq!(answer.header("server"), None);
    }
    assert_eq!(answers[2].body, "", "the health tells nothing");
    assert_eq!(answers[3].header("cache-control"), Some("no-store"));
    let page = &answers[0].body;
    let start = page.find("/assets/").expect("a script");
    let path = page[start..].split('"').next().unwrap();
    let cache = browser.get(path).await;
    assert!(cache.header("cache-control").unwrap().contains("immutable"));
}

/// WEB-30 and WEB-32.
#[tokio::test]
async fn no_secret_comes_back_or_reaches_the_log_or_the_disk() {
    let server = Running::new().await;
    let browser = server.browser();
    let mut said = String::new();
    let mut add = |answer: Answer| {
        said.push_str(&answer.headers);
        said.push_str(&answer.body);
    };
    add(browser.send("connect", &server.wrong_login()).await);
    let mut page = browser.page().await;
    page.until_state("locked").await;
    // The mistake is in the password itself.
    let mut wrong = server.login();
    wrong["password"] = json!([server.router.password()]);
    add(browser.send("connect", &wrong).await);
    wrong["password"] = json!("x".repeat(9000));
    let answer = browser.send("connect", &wrong).await;
    assert_eq!(answer.status, 400, "too long");
    add(answer);
    tokio::time::sleep(Duration::from_secs(5)).await;
    add(browser.send("connect", &server.login()).await);
    let snapshot = page.until_status("connected").await;
    said.push_str(&snapshot.to_string());
    for command in ["saved_login", "current_snapshot", "discover"] {
        said.push_str(&browser.send(command, &json!({})).await.body);
    }
    let saved = browser.send("saved_login", &json!({})).await.json();
    let login = server.login();
    let known = json!({ "host": login["host"], "email": login["email"] });
    assert_eq!(saved, known, "address and email only");

    let disk = server.folder.content();
    assert!(disk.contains("trusted_keys"), "{disk}");
    let log = LOG.lock().unwrap().clone();
    let secrets = ["not the password", server.router.password().trim()];
    for secret in secrets {
        for (place, text) in [("answer", &said), ("log", &log), ("disk", &disk)] {
            assert!(!text.contains(secret), "a secret in the {place}");
        }
    }
    assert!(!disk.contains(server.router.email()));
    assert!(!log.contains(server.router.email()));
}
