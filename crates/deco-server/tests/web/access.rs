//! Who gets in: WEB-21 to WEB-25, WEB-30 and WEB-32.

use std::time::Duration;

use deco_server::Times;
use serde_json::{Value, json};

use crate::common::*;

/// Every command with good arguments. The stream is a GET request.
fn commands() -> Vec<(&'static str, Value)> {
    vec![
        ("current_snapshot", json!({})),
        ("pull", json!({})),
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
        ("sign_out", json!({})),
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

/// WEB-23.
#[tokio::test]
async fn nothing_works_without_a_valid_sign_in() {
    let server = Running::new().await;
    let stranger = Browser::new(server.address);
    all_refused(&stranger, &stranger.own_headers(), 401, "no cookie").await;
    for cookie in ["deco=", "deco=wrong", "__Host-deco=x", "other=1", "deco"] {
        let headers = with(&stranger.own_headers(), "Cookie", Some(cookie));
        all_refused(&stranger, &headers, 401, cookie).await;
    }
    let browser = server.browser().await;
    // A name that does not exist tells nothing to a stranger.
    assert_eq!(stranger.send("nothing", &json!({})).await.status, 401);
    assert_eq!(browser.send("nothing", &json!({})).await.status, 404);

    assert_eq!(browser.send("sign_out", &json!({})).await.status, 200);
    all_refused(&browser, &browser.own_headers(), 401, "signed out").await;
    assert_eq!(server.router.counts().connections, 0);

    // The page itself has to load, or nobody could sign in.
    let page = stranger.get("/").await;
    assert_eq!(page.status, 200);
    assert!(page.body.contains("<html"));
    assert_eq!(stranger.get("/index.html").await.status, 200);
    assert_eq!(stranger.get("/../Cargo.toml").await.status, 404);
}

#[tokio::test]
async fn an_expired_sign_in_is_refused() {
    let times = Times {
        sign_in_unused: Duration::from_millis(300),
        ..times()
    };
    let server = Running::with(times, &[]).await;
    let browser = server.browser().await;
    assert_eq!(browser.send("saved_login", &json!({})).await.status, 200);
    tokio::time::sleep(Duration::from_millis(400)).await;
    all_refused(&browser, &browser.own_headers(), 401, "expired").await;
}

/// WEB-24.
#[tokio::test]
async fn another_page_cannot_send_commands() {
    let server = Running::new().await;
    let browser = server.browser().await;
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
    let without = with(&own, "Origin", None);
    let answer = browser.request("POST", "/api/pull", &without, "{}").await;
    assert_eq!(answer.status, 403, "a command needs the origin");
    let foreign = with(&own, "Origin", Some("http://evil.example"));
    let body = json!({ "password": ACCESS }).to_string();
    let answer = browser
        .request("POST", "/api/sign_in", &foreign, &body)
        .await;
    assert_eq!((answer.status, answer.header("set-cookie")), (403, None));

    // A form of another page can send this kind without asking.
    let form = with(&own, "Content-Type", Some("text/plain"));
    let answer = browser.request("POST", "/api/pull", &form, "{}").await;
    assert_eq!(answer.status, 400);
    assert_eq!(browser.send("pull", &json!({})).await.status, 200);
}

/// WEB-24, and the usual first mistake behind a published container port.
#[tokio::test]
async fn only_known_host_names_are_answered() {
    let server = Running::new().await;
    let mut browser = server.browser().await;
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
        assert_eq!(browser.sign_in(ACCESS).await.status, 200, "{name}");
        browser.page().await;
    }
    let mut browser = Browser::new(server.address);
    browser.host = "evil.example".into();
    assert_eq!(browser.get("/").await.status, 421);
}

/// WEB-24.
#[tokio::test]
async fn the_cookie_is_out_of_reach() {
    let server = Running::new().await;
    let mut browser = Browser::new(server.address);
    let answer = browser.sign_in(ACCESS).await;
    let cookie = answer.header("set-cookie").expect("a cookie").to_owned();
    assert!(cookie.starts_with("deco="), "{cookie}");
    for part in ["; HttpOnly", "; SameSite=Strict", "; Path=/"] {
        assert!(cookie.contains(part), "{cookie}");
    }
    assert!(!cookie.contains("Secure"), "plain HTTP on this computer");
    let first = browser.cookie.clone();
    browser.sign_in(ACCESS).await;
    assert_ne!(browser.cookie, first);
    let again = browser.cookie.clone();
    browser.cookie = first;
    let answer = browser.send("saved_login", &json!({})).await;
    assert_eq!(answer.status, 401, "replaced by the new sign-in");
    // Another program on this host can add a cookie of the same name.
    browser.cookie = format!("deco=planted; {again}; x=1");
    let answer = browser.send("saved_login", &json!({})).await;
    assert_eq!(answer.status, 200);
}

/// WEB-21. Behind a container network every browser can have the same address.
#[tokio::test]
async fn wrong_guesses_wait_and_do_not_disturb_a_valid_sign_in() {
    let server = Running::new().await;
    let browser = server.browser().await;
    let mut page = browser.page().await;
    let mut guesser = Browser::new(server.address);
    for _ in 0..5 {
        let answer = guesser.sign_in("a wrong guess").await;
        assert_eq!((answer.status, answer.header("set-cookie")), (403, None));
    }
    let answer = guesser.sign_in(ACCESS).await;
    assert_eq!(answer.status, 429, "also with the right password");
    assert_eq!(answer.header("retry-after"), Some("2"));
    assert!(answer.json().as_str().unwrap().contains("2 seconds"));

    assert_eq!(browser.send("pull", &json!({})).await.status, 200);
    let answer = browser.send("connect", &server.login()).await;
    assert_eq!(answer.status, 200, "{}", answer.body);
    page.until_status("connected").await;
    browser.page().await;

    tokio::time::sleep(Duration::from_millis(2100)).await;
    assert_eq!(guesser.sign_in(ACCESS).await.status, 200);
}

#[tokio::test]
async fn guesses_at_the_same_moment_count_one_after_the_other() {
    let server = Running::new().await;
    let guesser = Browser::new(server.address);
    let guesses = (0..12).map(|_| {
        let mut guesser = guesser.clone();
        tokio::spawn(async move { guesser.sign_in("a wrong guess").await.status })
    });
    let mut wrong = 0;
    for guess in guesses.collect::<Vec<_>>() {
        wrong += usize::from(guess.await.unwrap() == 403);
    }
    assert_eq!(wrong, 5);
}

#[tokio::test]
async fn signing_out_ends_the_stream_of_this_browser_only() {
    let server = Running::new().await;
    let (one, other) = (server.browser().await, server.browser().await);
    let mut page = one.page().await;
    let mut other_page = other.page().await;
    assert_eq!(one.send("sign_out", &json!({})).await.status, 200);
    page.until_closed().await;
    other.send("pull", &json!({})).await;
    other_page.until_status("disconnected").await;
    assert_eq!(other.send("saved_login", &json!({})).await.status, 200);
}

/// WEB-22: only the named proxy may speak for others.
#[tokio::test]
async fn a_proxy_has_to_be_named_and_to_use_https() {
    let server = Running::new().await;
    let mut browser = server.browser().await;
    let mut headers = browser.own_headers();
    headers.push(("X-Forwarded-For".into(), "192.0.2.7".into()));
    all_refused(&browser, &headers, 403, "a proxy without a name").await;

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
    let through = |browser: &Browser, client: &str, proto: &str| {
        let mut headers = browser.own_headers();
        headers.push(("X-Forwarded-For".into(), client.into()));
        headers.push(("X-Forwarded-Proto".into(), proto.into()));
        headers
    };
    all_refused(
        &browser,
        &through(&browser, "192.0.2.7", "http"),
        403,
        "http",
    )
    .await;
    all_refused(&browser, &browser.own_headers(), 403, "no word of https").await;

    let sign_in = async |client: &str, password: &str| {
        let headers = through(&browser, client, "https");
        let body = json!({ "password": password }).to_string();
        browser
            .request("POST", "/api/sign_in", &headers, &body)
            .await
    };
    for _ in 0..5 {
        // What the browser itself claims comes first and does not count.
        let answer = sign_in("192.0.2.99, 192.0.2.7", "a wrong guess").await;
        assert_eq!(answer.status, 403, "{answer:?}");
    }
    assert_eq!(sign_in("192.0.2.98, 192.0.2.7", ACCESS).await.status, 429);
    let answer = sign_in("192.0.2.8", ACCESS).await;
    assert_eq!(answer.status, 200);
    let cookie = answer.header("set-cookie").expect("a cookie");
    assert!(cookie.starts_with("__Host-deco="), "{cookie}");
    assert!(cookie.contains("; Secure"), "{cookie}");
}

/// WEB-25.
#[tokio::test]
async fn every_answer_carries_the_policy() {
    let server = Running::new().await;
    let browser = server.browser().await;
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
    let mut browser = Browser::new(server.address);
    let mut said = String::new();
    let mut add = |answer: Answer| {
        let shown = answer.headers.lines();
        let shown = shown.filter(|line| !line.to_lowercase().starts_with("set-cookie"));
        said.extend(shown);
        said.push_str(&answer.body);
    };
    add(browser.sign_in("guess-of-the-access").await);
    add(browser.sign_in(ACCESS).await);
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
    assert!(disk.contains("$argon2id$"));
    let log = LOG.lock().unwrap().clone();
    assert!(log.contains("wrong access password"), "{log}");
    let cookie = browser.cookie.strip_prefix("deco=").unwrap();
    let secrets = [
        ACCESS,
        "guess-of-the-access",
        "not the password",
        server.router.password().trim(),
        cookie,
    ];
    for secret in secrets {
        for (place, text) in [("answer", &said), ("log", &log), ("disk", &disk)] {
            assert!(!text.contains(secret), "a secret in the {place}");
        }
    }
    assert!(!disk.contains(server.router.email()));
    assert!(!log.contains(server.router.email()));
}

/// People have two passwords here, and password managers mix them up.
#[tokio::test]
async fn the_access_password_never_goes_to_the_router() {
    let server = Running::new().await;
    let browser = server.browser().await;
    let mut login = server.login();
    login["password"] = json!(ACCESS);
    let answer = browser.send("connect", &login).await;
    assert_eq!(answer.status, 409);
    assert!(answer.json().as_str().unwrap().contains("access password"));
    assert_eq!(server.router.counts().connections, 0);
}

#[tokio::test]
async fn without_an_access_password_nobody_gets_in() {
    let router = pydeco::simulator::Simulator::start().await.unwrap().into();
    let folder = Folder::new().into();
    let server = start_with(&router, &folder, times(), &[]).await.unwrap();
    let mut browser = Browser::new(server.address);
    for guess in ["", ACCESS] {
        let answer = browser.sign_in(guess).await;
        assert_eq!((answer.status, answer.header("set-cookie")), (503, None));
        assert!(answer.body.contains("set-password"), "{}", answer.body);
    }
    all_refused(&browser, &browser.own_headers(), 401, "no password").await;
}
