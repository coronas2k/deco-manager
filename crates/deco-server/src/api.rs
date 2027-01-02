//! The commands of the apps over HTTP, with the same names, arguments and texts
//! (WEB-03). `gate.rs` has checked every request before it gets here.

use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::{Extension, Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use deco_session::{ChangeRequest, Command, SavedLoginView, Setting, arguments};
use deco_session::{connect_command, text};
use futures_util::stream;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot};
use tokio::time::{sleep, timeout};

use crate::Server;
use crate::gate::Arrival;

/// Far more than any command needs.
const LONGEST_BODY: usize = 8 * 1024;
const BODY_TIME: Duration = Duration::from_secs(10);

const BAD_REQUEST: &str = "This server did not understand the request.";
const NO_COMMAND: &str = "This server does not have this command.";
const NOT_FOR_PAGES: &str = "A page cannot end the session for the others.";

/// An answer that is not what was asked for: a text, as in the apps.
pub fn refusal(status: StatusCode, text: &str) -> Response {
    (status, json(&text)).into_response()
}

fn json<T: Serialize>(value: &T) -> Response {
    match serde_json::to_vec(value) {
        Ok(body) => ([(CONTENT_TYPE, "application/json")], body).into_response(),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

/// Reads the arguments. The answer to a mistake never repeats what was sent.
async fn parse<T: DeserializeOwned>(headers: &HeaderMap, body: Body) -> Result<T, Response> {
    let bad = || refusal(StatusCode::BAD_REQUEST, BAD_REQUEST);
    let kind = headers.get(CONTENT_TYPE).ok_or_else(bad)?;
    if kind != "application/json" {
        return Err(bad());
    }
    let body = timeout(BODY_TIME, to_bytes(body, LONGEST_BODY)).await;
    let body = body.map_err(|_| bad())?.map_err(|_| bad())?;
    serde_json::from_slice(&body).map_err(|_| bad())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nothing {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Connect {
    host: String,
    email: String,
    password: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pause {
    background: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Trust {
    fingerprint: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Pull {
    /// Missing on a page that is older than this server.
    #[serde(default)]
    by_user: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChangeSetting {
    setting: Setting,
    on: bool,
    seen: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    request: ChangeRequest,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ClearChange {
    since_ms: u64,
}

pub async fn command(
    State(server): State<Arc<Server>>,
    Path(name): Path<String>,
    Extension(arrival): Extension<Arrival>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let result = run(&server, &name, &arrival, &headers, body).await;
    result.unwrap_or_else(|response| response)
}

async fn run(
    server: &Server,
    name: &str,
    arrival: &Arrival,
    headers: &HeaderMap,
    body: Body,
) -> Result<Response, Response> {
    let refused = |text: &str| refusal(StatusCode::CONFLICT, text);
    let command = match name {
        "current_snapshot" => {
            let Nothing {} = parse(headers, body).await?;
            let snapshot = server.shown.borrow().to_string();
            return Ok(([(CONTENT_TYPE, "application/json")], snapshot).into_response());
        }
        "saved_login" => {
            let Nothing {} = parse(headers, body).await?;
            return Ok(json(&server.logins.load().map(SavedLoginView::from)));
        }
        "forget_login" => {
            let Nothing {} = parse(headers, body).await?;
            server.logins.forget();
            return Ok(json(&()));
        }
        "discover" => {
            let Nothing {} = parse(headers, body).await?;
            let found = (server.search)().await;
            return found.map(|found| json(&found)).map_err(refused);
        }
        "connect" => {
            let Connect {
                host,
                email,
                password,
            } = parse(headers, body).await?;
            let saved = std::future::ready(server.logins.load());
            let ticket = server.logins.ticket();
            connect_command(&host, &email, password, ticket, saved)
                .await
                .map_err(refused)?
        }
        "disconnect" => {
            let Nothing {} = parse(headers, body).await?;
            Command::Disconnect
        }
        "pull" => {
            let Pull { by_user } = parse(headers, body).await?;
            if by_user {
                Command::Refresh
            } else {
                Command::Pull
            }
        }
        "pause_session" => {
            let Pause { background } = parse(headers, body).await?;
            if background {
                return Err(refused(NOT_FOR_PAGES));
            }
            Command::Pause
        }
        "resume_session" => {
            let Nothing {} = parse(headers, body).await?;
            Command::Resume
        }
        "trust_host_key" => {
            let Trust { fingerprint } = parse(headers, body).await?;
            Command::Trust(arguments::fingerprint(fingerprint).map_err(refused)?)
        }
        "setting_state" => {
            let Nothing {} = parse(headers, body).await?;
            let (sender, settings) = oneshot::channel();
            let sent = server.session.send(Command::Settings(sender)).await;
            sent.map_err(refused)?;
            let settings = settings.await.map_err(|_| refused(text::CLOSING))?;
            return Ok(json(&settings));
        }
        "change_setting" => {
            let ChangeSetting { setting, on, seen } = parse(headers, body).await?;
            let seen = arguments::setting_reply(&seen).map_err(refused)?;
            Command::Change { setting, on, seen }
        }
        // `apply_change` in the apps.
        "change" => {
            let Change { request } = parse(headers, body).await?;
            let request = arguments::change_request(request).map_err(refused)?;
            let from = server.requester(arrival);
            Command::Apply { request, from }
        }
        "clear_change" => {
            let ClearChange { since_ms } = parse(headers, body).await?;
            Command::ForgiveChange(since_ms)
        }
        _ => return Err(refusal(StatusCode::NOT_FOUND, NO_COMMAND)),
    };
    // Whoever sends a command is there. The session is back before it arrives.
    let _page = server.pages.enter();
    server.session.send(command).await.map_err(refused)?;
    Ok(json(&()))
}

/// Sends the current snapshot and every new one. The page counts as visible until
/// the stream ends: when the page closes it, and after a while in any case, because
/// a phone can vanish without closing anything. A page that is still there opens the
/// next one.
pub async fn snapshots(State(server): State<Arc<Server>>) -> Response {
    let (sender, receiver) = mpsc::channel::<Arc<str>>(1);
    let mut shown = server.shown.clone();
    let life = server.times.stream;
    let page = server.pages.enter();
    // A task of its own: nobody may ask for the next part of a stalled stream.
    tokio::spawn(async move {
        let _page = page;
        let send = async {
            loop {
                let snapshot = Arc::clone(&shown.borrow_and_update());
                if sender.send(snapshot).await.is_err() || shown.changed().await.is_err() {
                    return;
                }
            }
        };
        tokio::select! {
            () = send => {}
            () = sender.closed() => {}
            () = sleep(life) => {}
        }
    });
    let events = stream::unfold(receiver, async |mut receiver| {
        let snapshot = receiver.recv().await?;
        let event = Event::default().data(snapshot);
        Some((Ok::<_, Infallible>(event), receiver))
    });
    let alive = KeepAlive::new().interval(server.times.keep_alive);
    // Asks nginx not to collect the events before it passes them on.
    let headers = [(
        HeaderName::from_static("x-accel-buffering"),
        HeaderValue::from_static("no"),
    )];
    (headers, Sse::new(events).keep_alive(alive)).into_response()
}
