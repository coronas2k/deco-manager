//! The server with a simulated router, for the browser tests (`e2e/server.e2e.ts`)
//! and for looking at it by hand. Loopback only: it never looks for a real Deco.
//!
//! It prints one line of JSON at the start, one for each line it reads (`counts`
//! or `restart`), and one after a stop signal.

use std::io::{Write, stdin, stdout};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use deco_server::{Config, Times, serve, set_password, stop_signal};
use pydeco::simulator::{Simulator, short_times};
use serde_json::{Value, json};
use tokio::sync::{mpsc, oneshot};

#[path = "../tests/web/home.rs"]
mod home;

const ACCESS: &str = "synthetic access";

struct Folder(PathBuf);

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn say(value: &Value) {
    let mut out = stdout().lock();
    writeln!(out, "{value}").unwrap();
    out.flush().unwrap();
}

fn counts(router: &Simulator) -> Value {
    let counts = router.counts();
    json!({
        "attempts": counts.logins,
        "sessions": counts.open_channels,
        "requests": counts.requests.len(),
    })
}

/// The argument is the time in milliseconds from the last page to the end of the
/// router session.
#[tokio::main]
async fn main() -> Result<(), String> {
    let away = std::env::args().nth(1).and_then(|text| text.parse().ok());
    let times = Times {
        away_after: Duration::from_millis(away.unwrap_or(60_000)),
        ..Times::default()
    };
    let folder =
        Folder(std::env::temp_dir().join(format!("deco-simulated-{}", std::process::id())));
    set_password(&folder.0, ACCESS)?;
    let router = Simulator::start()
        .await
        .map_err(|error| error.to_string())?;

    let (send, mut lines) = mpsc::unbounded_channel();
    std::thread::spawn(move || {
        for line in stdin().lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });

    let mut signal = Box::pin(stop_signal()?);
    let mut listen = "127.0.0.1:0".to_owned();
    loop {
        let settings = [
            ("DECO_DATA".into(), folder.0.clone().into_os_string()),
            ("DECO_LISTEN".into(), listen.clone().into()),
        ];
        let (stop, stopped) = oneshot::channel::<()>();
        let (ready, is_ready) = oneshot::channel();
        let mut server = tokio::spawn(serve(
            Config::read(settings)?,
            times,
            |line| eprintln!("{line}"),
            Arc::new(home::Home(router.connector(short_times()))),
            async { drop(stopped.await) },
            |address| ready.send(address).unwrap(),
        ));
        let Ok(address) = is_ready.await else {
            return server.await.map_err(|error| error.to_string())?;
        };
        listen = address.to_string();
        say(&json!({
            "url": format!("http://{address}"),
            "access": ACCESS,
            "host": router.address(),
            "email": router.email(),
            "password": router.password(),
        }));
        let again = loop {
            tokio::select! {
                () = &mut signal => break false,
                line = lines.recv() => match line.as_deref() {
                    Some("counts") => say(&counts(&router)),
                    Some("restart") => break true,
                    // Whoever started this program is gone.
                    _ => break false,
                },
            }
        };
        let _ = stop.send(());
        (&mut server).await.map_err(|error| error.to_string())??;
        if !again {
            // The server has closed its side. The router needs a moment to see it.
            for _ in 0..100 {
                if router.counts().open_channels == 0 {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            say(&counts(&router));
            return Ok(());
        }
    }
}
