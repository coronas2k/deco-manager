//! A server on loopback with the simulated router, and a browser made of bytes:
//! it sends exactly the headers a test names.

#![allow(dead_code, reason = "each test file uses a part")]

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use deco_server::{Config, Times, serve, set_password};
use pydeco::simulator::{Simulator, short_times};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::home::Home;

pub const ACCESS: &str = "synthetic access";
/// Everything the servers of one test program said.
pub static LOG: Mutex<String> = Mutex::new(String::new());

pub fn log(line: &str) {
    let mut log = LOG.lock().unwrap();
    log.push_str(line);
    log.push('\n');
}

/// Short, but long enough for a debug build that signs in to the router.
pub fn times() -> Times {
    Times {
        away_after: Duration::from_millis(700),
        stream: Duration::from_secs(60),
        ..Times::default()
    }
}

/// A folder of its own for one test, removed at the end.
pub struct Folder(pub PathBuf);

impl Folder {
    pub fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!(
            "deco-web-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, SeqCst)
        );
        let folder = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }

    pub fn write(&self, name: &str, text: &str) -> String {
        let path = self.0.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().into()
    }

    /// Every byte in the folder.
    pub fn content(&self) -> String {
        let mut all = String::new();
        for entry in std::fs::read_dir(self.0.join("data")).unwrap() {
            let bytes = std::fs::read(entry.unwrap().path()).unwrap();
            all.push_str(&String::from_utf8_lossy(&bytes));
        }
        all
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub struct Running {
    pub address: SocketAddr,
    pub router: Arc<Simulator>,
    pub folder: Arc<Folder>,
    stop: oneshot::Sender<()>,
    ended: JoinHandle<Result<(), String>>,
}

pub fn config(folder: &Folder, more: &[(&str, &str)]) -> Config {
    let data = folder.0.join("data");
    let all = [
        ("DECO_DATA", data.to_str().unwrap()),
        ("DECO_LISTEN", "127.0.0.1:0"),
    ];
    let all = all.iter().chain(more);
    Config::read(all.map(|(name, value)| (name.into(), value.into()))).unwrap()
}

pub async fn start_with(
    router: &Arc<Simulator>,
    folder: &Arc<Folder>,
    times: Times,
    settings: &[(&str, &str)],
) -> Result<Running, String> {
    let config = config(folder, settings);
    let (stop, stopped) = oneshot::channel();
    let (ready, is_ready) = oneshot::channel();
    let connector = Arc::new(Home(router.connector(short_times())));
    let ended = tokio::spawn(serve(
        config,
        times,
        log,
        connector,
        async { drop(stopped.await) },
        |address| ready.send(address).unwrap(),
    ));
    match is_ready.await {
        Ok(address) => Ok(Running {
            address,
            router: Arc::clone(router),
            folder: Arc::clone(folder),
            stop,
            ended,
        }),
        Err(_) => Err(ended.await.unwrap().unwrap_err()),
    }
}

impl Running {
    /// With an access password, a new router and nothing else.
    pub async fn new() -> Self {
        Self::with(times(), &[]).await
    }

    pub async fn with(times: Times, settings: &[(&str, &str)]) -> Self {
        let router = Arc::new(Simulator::start().await.unwrap());
        let folder = Arc::new(Folder::new());
        set_password(&folder.0.join("data"), ACCESS).unwrap();
        start_with(&router, &folder, times, settings).await.unwrap()
    }

    pub async fn stop(self) -> (Arc<Simulator>, Arc<Folder>) {
        self.stop.send(()).unwrap();
        self.ended.await.unwrap().unwrap();
        (self.router, self.folder)
    }

    pub async fn restart(self, times: Times, settings: &[(&str, &str)]) -> Self {
        let (router, folder) = self.stop().await;
        start_with(&router, &folder, times, settings).await.unwrap()
    }

    /// Password attempts at the router.
    pub fn attempts(&self) -> usize {
        self.router.counts().logins
    }

    pub async fn until(&self, what: &str, done: impl Fn(&Self) -> bool) {
        until(what, || done(self)).await;
    }

    /// A browser that signed in to the server.
    pub async fn browser(&self) -> Browser {
        let mut browser = Browser::new(self.address);
        let answer = browser.sign_in(ACCESS).await;
        assert_eq!(answer.status, 200, "{}", answer.body);
        browser
    }

    pub fn login(&self) -> Value {
        json!({
            "host": self.router.address(),
            "email": self.router.email(),
            "password": self.router.password(),
        })
    }

    pub fn wrong_login(&self) -> Value {
        json!({
            "host": self.router.address(),
            "email": self.router.email(),
            "password": "not the password",
        })
    }
}

pub async fn until(what: &str, done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "waited for: {what}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[derive(Debug)]
pub struct Answer {
    pub status: u16,
    pub headers: String,
    pub body: String,
}

impl Answer {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.lines().find_map(|line| {
            let (key, value) = line.split_once(": ")?;
            key.eq_ignore_ascii_case(name).then_some(value)
        })
    }

    pub fn json(&self) -> Value {
        serde_json::from_str(&self.body).unwrap_or_else(|_| panic!("{self:?}"))
    }
}

#[derive(Clone)]
pub struct Browser {
    pub address: SocketAddr,
    pub host: String,
    pub scheme: &'static str,
    pub cookie: String,
}

impl Browser {
    pub fn new(address: SocketAddr) -> Self {
        Self {
            address,
            host: address.to_string(),
            scheme: "http",
            cookie: String::new(),
        }
    }

    /// The headers of a page that this server sent.
    pub fn own_headers(&self) -> Vec<(String, String)> {
        let mut headers = vec![
            ("Host".into(), self.host.clone()),
            ("Origin".into(), format!("{}://{}", self.scheme, self.host)),
            ("Sec-Fetch-Site".into(), "same-origin".into()),
            ("Content-Type".into(), "application/json".into()),
        ];
        if !self.cookie.is_empty() {
            headers.push(("Cookie".into(), self.cookie.clone()));
        }
        headers
    }

    pub async fn sign_in(&mut self, password: &str) -> Answer {
        let answer = self.send("sign_in", &json!({ "password": password })).await;
        if let Some(cookie) = answer.header("set-cookie") {
            self.cookie = cookie.split(';').next().unwrap().into();
        }
        answer
    }

    pub async fn send(&self, command: &str, arguments: &Value) -> Answer {
        let path = format!("/api/{command}");
        self.request("POST", &path, &self.own_headers(), &arguments.to_string())
            .await
    }

    pub async fn get(&self, path: &str) -> Answer {
        self.request("GET", path, &self.own_headers(), "").await
    }

    pub async fn request(
        &self,
        method: &str,
        path: &str,
        headers: &[(String, String)],
        body: &str,
    ) -> Answer {
        let text = request_text(method, path, headers, body);
        let mut stream = TcpStream::connect(self.address).await.unwrap();
        stream.write_all(text.as_bytes()).await.unwrap();
        let mut answer = Vec::new();
        let read = stream.read_to_end(&mut answer);
        timeout(Duration::from_secs(30), read)
            .await
            .expect("an answer")
            .unwrap();
        parse(&String::from_utf8(answer).unwrap())
    }

    /// Opens the stream, as a visible page does.
    pub async fn page(&self) -> Page {
        let text = request_text("GET", "/api/snapshots", &self.own_headers(), "");
        let mut stream = TcpStream::connect(self.address).await.unwrap();
        stream.write_all(text.as_bytes()).await.unwrap();
        let mut page = Page {
            stream,
            received: String::new(),
        };
        page.more().await;
        assert!(
            page.received.starts_with("HTTP/1.1 200"),
            "{}",
            page.received
        );
        page
    }
}

pub fn request_text(method: &str, path: &str, headers: &[(String, String)], body: &str) -> String {
    let mut text = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
    for (name, value) in headers {
        text.push_str(&format!("{name}: {value}\r\n"));
    }
    if method == "POST" {
        text.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    text + "\r\n" + body
}

pub fn parse(text: &str) -> Answer {
    let (headers, body) = text.split_once("\r\n\r\n").unwrap_or((text, ""));
    let status = headers.split(' ').nth(1).and_then(|s| s.parse().ok());
    Answer {
        status: status.unwrap_or_default(),
        headers: headers.into(),
        body: body.into(),
    }
}

/// A visible page. It is closed when it is dropped.
pub struct Page {
    stream: TcpStream,
    received: String,
}

impl Page {
    /// False when the server ended the stream.
    async fn more(&mut self) -> bool {
        let mut part = vec![0; 64 * 1024];
        let read = timeout(Duration::from_secs(20), self.stream.read(&mut part));
        let length = read.await.expect("news in time").unwrap_or(0);
        self.received
            .push_str(&String::from_utf8_lossy(&part[..length]));
        length > 0
    }

    fn last(&self) -> Option<Value> {
        let end = self.received.rfind("\n\n")?;
        let start = self.received[..end].rfind("data: ")?;
        // The parts of the transfer (sizes in lines of their own) are not removed,
        // so a snapshot in two parts is not found. The next one will be.
        serde_json::from_str(self.received[start..end].strip_prefix("data: ")?).ok()
    }

    pub async fn until(&mut self, what: &str, found: impl Fn(&Value) -> bool) -> Value {
        loop {
            if let Some(snapshot) = self.last()
                && found(&snapshot)
            {
                return snapshot;
            }
            let last = self
                .last()
                .map(|s| (s["status"].clone(), s["error"].clone()));
            assert!(
                self.more().await,
                "the stream ended before {what}: {last:?}"
            );
        }
    }

    pub async fn until_status(&mut self, status: &str) -> Value {
        self.until(status, |snapshot| snapshot["status"] == status)
            .await
    }

    pub async fn until_state(&mut self, state: &str) -> Value {
        self.until(state, |s| s["connection"]["state"] == state)
            .await
    }

    pub async fn until_closed(&mut self) {
        while self.more().await {}
    }
}
