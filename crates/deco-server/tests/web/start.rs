//! When the server starts, on which address, and how it is reached: WEB-20 to
//! WEB-22, and the program itself.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use deco_server::{is_healthy, set_password};
use pydeco::simulator::Simulator;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use tokio_rustls::rustls::pki_types::pem::PemObject;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{ClientConfig, RootCertStore};

use crate::common::*;

async fn refused(folder: &Arc<Folder>, settings: &[(&str, &str)]) -> String {
    let router = Arc::new(Simulator::start().await.unwrap());
    match start_with(&router, folder, times(), settings).await {
        Ok(_) => panic!("the server started with {settings:?}"),
        Err(text) => {
            assert_eq!(router.counts().connections, 0);
            text
        }
    }
}

/// WEB-21. The address does not exist here: the refusal comes before it is used.
#[tokio::test]
async fn other_devices_need_an_access_password() {
    let folder = Arc::new(Folder::new());
    for listen in ["192.0.2.10:8470", "0.0.0.0:0", "[::]:0"] {
        let error = refused(&folder, &[("DECO_LISTEN", listen)]).await;
        assert!(error.contains("set-password"), "{error}");
    }
    let short = folder.write("short", "elevenchars\n");
    let error = refused(&folder, &[("DECO_ACCESS_PASSWORD_FILE", &short)]).await;
    assert!(error.contains("12") && !error.contains("eleven"), "{error}");
    let error = refused(&folder, &[("DECO_ACCESS_PASSWORD_FILE", "/nowhere")]).await;
    assert!(error.contains("DECO_ACCESS_PASSWORD_FILE"), "{error}");
}

#[tokio::test]
async fn mistakes_in_files_stop_the_start_and_tell_no_content() {
    let folder = Arc::new(Folder::new());
    set_password(&folder.0.join("data"), ACCESS).unwrap();
    for text in [
        "synthetic-secret",
        r#"{"host":"127.0.0.1","email":"synthetic-secret","password":"synthetic-secret"}"#,
        r#"{"host":"127.0.0.1","email":"a@example.com","password":["synthetic-secret"]}"#,
    ] {
        let file = folder.write("login.json", text);
        let error = refused(&folder, &[("DECO_LOGIN_FILE", &file)]).await;
        assert!(error.contains("DECO_LOGIN_FILE"), "{error}");
        assert!(!error.contains("synthetic"), "{error}");
    }
    let login = json!({ "host": "127.0.0.1", "email": "a@example.com", "password": ACCESS });
    let file = folder.write("login.json", &login.to_string());
    let error = refused(&folder, &[("DECO_LOGIN_FILE", &file)]).await;
    assert!(error.contains("must not be"), "{error}");
    let bad = folder.write("bad.pem", "synthetic-secret");
    let own = [("DECO_TLS_CERT", bad.as_str()), ("DECO_TLS_KEY", &bad)];
    let error = refused(&folder, &own).await;
    assert!(error.contains("DECO_TLS_CERT") && !error.contains("synthetic"));
}

/// WEB-13. Also root cannot make a folder inside a file.
#[tokio::test]
async fn without_a_writable_folder_the_server_does_not_start() {
    let folder = Arc::new(Folder::new());
    let file = folder.write("file", "");
    let error = refused(&folder, &[("DECO_DATA", &format!("{file}/data"))]).await;
    assert!(error.contains("DECO_DATA"), "{error}");
}

#[tokio::test]
async fn a_data_folder_belongs_to_one_server() {
    let server = Running::new().await;
    let error = refused(&server.folder, &[]).await;
    assert!(error.contains("another server"), "{error}");
    server.restart(times(), &[]).await;
}

/// WEB-22. A browser that knows the certificate, by the name it opened.
async fn https(server: &Running, name: &'static str, request: &str) -> Answer {
    let text = std::fs::read(server.folder.0.join("data/certificate.json")).unwrap();
    let own: serde_json::Value = serde_json::from_slice(&text).unwrap();
    let pem = own["certificate"].as_str().unwrap().as_bytes();
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_pem_slice(pem).unwrap())
        .unwrap();
    #[allow(deprecated)]
    let provider = tokio_rustls::rustls::crypto::ring::default_provider();
    let settings = ClientConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let port = server.address.port();
    let stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let connector = TlsConnector::from(Arc::new(settings));
    let name = ServerName::try_from(name).unwrap();
    let mut stream = connector.connect(name, stream).await.expect("trusted");
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut answer = String::new();
    // Closing without a TLS goodbye is an error here, after the answer came.
    let read = stream.read_to_string(&mut answer);
    let _ = timeout(Duration::from_secs(10), read)
        .await
        .expect("an answer");
    parse(&answer)
}

/// WEB-20 to WEB-22 on an address that other devices can reach.
#[tokio::test]
async fn other_addresses_get_https_only() {
    let settings = [
        ("DECO_LISTEN", "0.0.0.0:0"),
        ("DECO_HOSTS", "deco.lan,192.0.2.20"),
    ];
    let server = Running::with(times(), &settings).await;
    let port = server.address.port();
    let mut browser = Browser::new(([127, 0, 0, 1], port).into());

    // Without TLS there is no page and no form.
    for path in ["/", "/api/snapshots"] {
        let answer = browser.get(path).await;
        assert_eq!(answer.status, 400);
        assert!(answer.body.ends_with("https:// there."), "{answer:?}");
        assert!(!answer.body.contains('<'));
        assert_eq!(answer.header("content-length"), Some("62"));
        assert_eq!(answer.body.len(), 62);
    }
    let answer = browser.sign_in(ACCESS).await;
    assert_eq!((answer.status, answer.header("set-cookie")), (400, None));
    let health = browser.get("/health").await;
    assert_eq!((health.status, health.body.as_str()), (204, ""));
    assert!(is_healthy(server.address).await);

    browser.scheme = "https";
    let body = json!({ "password": ACCESS }).to_string();
    for name in ["deco.lan", "192.0.2.20", "localhost", "127.0.0.1"] {
        browser.host = format!("{name}:{port}");
        let headers = browser.own_headers();
        let request = request_text("POST", "/api/sign_in", &headers, &body);
        let answer = https(&server, name, &request).await;
        assert_eq!(answer.status, 200, "{name}");
        let cookie = answer.header("set-cookie").expect("a cookie");
        assert!(cookie.starts_with("__Host-deco=") && cookie.contains("; Secure"));
    }
    // The certificate stays the same after a restart.
    let before = std::fs::read(server.folder.0.join("data/certificate.json")).unwrap();
    let folder = Arc::clone(&server.folder);
    let server = server.restart(times(), &settings).await;
    let after = std::fs::read(folder.0.join("data/certificate.json")).unwrap();
    assert!(before == after);
    assert!(LOG.lock().unwrap().contains("fingerprint"));
    let settings = [("DECO_LISTEN", "0.0.0.0:0"), ("DECO_PROXY", "192.0.2.1")];
    let server = server.restart(times(), &settings).await;
    let browser = Browser::new(([127, 0, 0, 1], server.address.port()).into());
    assert_eq!(browser.get("/").await.status, 400, "also behind a proxy");
}

/// The program as the owner runs it. It never connects to a router here.
#[test]
fn the_program() {
    let folder = Folder::new();
    let data = folder.0.join("data");
    let program = |arguments: &[&str], listen: &str| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_deco-server"));
        command
            .args(arguments)
            .env_clear()
            .env("DECO_DATA", &data)
            .env("DECO_LISTEN", listen)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    };
    let set = |password: &str| {
        let mut child = program(&["set-password"], "127.0.0.1:0").spawn().unwrap();
        let mut input = child.stdin.take().unwrap();
        writeln!(input, "{password}").unwrap();
        drop(input);
        let output = child.wait_with_output().unwrap();
        let said = String::from_utf8(output.stderr).unwrap();
        assert!(!said.contains(password), "{said}");
        output.status.success()
    };
    assert!(!set("short"));
    assert!(set(ACCESS));
    let output = program(&["a-secret"], "127.0.0.1:0").output().unwrap();
    let said = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success() && !said.contains("a-secret"));

    let mut server = program(&[], "127.0.0.1:0").spawn().unwrap();
    let mut lines = BufReader::new(server.stderr.take().unwrap()).lines();
    let line = lines.next().unwrap().unwrap();
    let address = line.strip_prefix("deco-server: listening on http://");
    let address = address.unwrap_or_else(|| panic!("{line}")).to_owned();
    assert!(program(&["health"], &address).status().unwrap().success());

    #[cfg(unix)]
    {
        let started = std::time::Instant::now();
        let id = server.id().to_string();
        let told = Command::new("sh")
            .args(["-c", &format!("kill -TERM {id}")])
            .status();
        assert!(told.unwrap().success());
        assert!(server.wait().unwrap().success(), "a stop is no failure");
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(lines.next().unwrap().unwrap(), "deco-server: stopped");
        assert!(!program(&["health"], &address).status().unwrap().success());
    }
    #[cfg(not(unix))]
    {
        server.kill().unwrap();
        server.wait().unwrap();
    }
}
