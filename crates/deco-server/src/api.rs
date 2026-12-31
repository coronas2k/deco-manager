//! The commands of the apps over HTTP, with the same names, arguments and texts,
//! plus the sign-in to this server (WEB-03).

use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::{Extension, Path, State};
use axum::http::header::{CONTENT_TYPE, RETRY_AFTER, SET_COOKIE};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use deco_session::{Command, SavedLoginView, arguments, connect_command};
use futures_util::stream;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};

use crate::Server;
use crate::access::{Refused, SIGN_IN_LIFE, Signed};
use crate::gate::{Arrival, Client, cookies};

/// Far more than any command needs.
const LONGEST_BODY: usize = 8 * 1024;
const BODY_TIME: Duration = Duration::from_secs(10);

const BAD_REQUEST: &str = "This server did not understand the request.";
const NO_COMMAND: &str = "This server does not have this command.";
const WRONG: &str = "This is not the access password of this server.";
const NO_PASSWORD_SET: &str = "This server has no access password yet. On the server, run \
    deco-server set-password and start the server again.";
const SAME_PASSWORD: &str = "This is the access password of this server. Type the password of \
    the TP-Link account. The two must not be the same.";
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
pub struct AccessPassword {
    password: String,
}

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

pub async fn sign_in(
    State(server): State<Arc<Server>>,
    Extension(arrival): Extension<Arrival>,
    Extension(Client(client)): Extension<Client>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let AccessPassword { password } = match parse(&headers, body).await {
        Ok(arguments) => arguments,
        Err(response) => return response,
    };
    let secret = match server.access.sign_in(password, client).await {
        Ok(secret) => secret,
        Err(Refused::NoPasswordSet) => {
            return refusal(StatusCode::SERVICE_UNAVAILABLE, NO_PASSWORD_SET);
        }
        Err(Refused::Wrong) => {
            (server.log)(&format!("wrong access password from {client}"));
            return refusal(StatusCode::FORBIDDEN, WRONG);
        }
        Err(Refused::Wait(time)) => {
            let seconds = time.as_secs() + u64::from(time.subsec_nanos() > 0);
            let text = format!("Too many wrong passwords. Try again in {seconds} seconds.");
            let mut response = refusal(StatusCode::TOO_MANY_REQUESTS, &text);
            response
                .headers_mut()
                .insert(RETRY_AFTER, HeaderValue::from(seconds));
            return response;
        }
    };
    let name = server.cookie_name(&arrival);
    for old in cookies(&headers, name) {
        server.access.sign_out(old);
    }
    let age = SIGN_IN_LIFE.as_secs();
    with_cookie(&server, &arrival, &format!("{secret}; Max-Age={age}"))
}

fn with_cookie(server: &Server, arrival: &Arrival, value: &str) -> Response {
    let name = server.cookie_name(arrival);
    let secure = if server.is_https(arrival) {
        "; Secure"
    } else {
        ""
    };
    let cookie = format!("{name}={value}; Path=/; HttpOnly; SameSite=Strict{secure}");
    let mut response = json(&());
    if let Ok(cookie) = HeaderValue::from_str(&cookie) {
        response.headers_mut().insert(SET_COOKIE, cookie);
    }
    response
}

pub async fn sign_out(
    State(server): State<Arc<Server>>,
    Extension(arrival): Extension<Arrival>,
    Extension(_): Extension<Signed>,
    headers: HeaderMap,
) -> Response {
    for secret in cookies(&headers, server.cookie_name(&arrival)) {
        server.access.sign_out(secret);
    }
    with_cookie(&server, &arrival, "; Max-Age=0")
}

/// `Extension<Signed>` is there only for a valid sign-in. Without it the request
/// fails, also if the check before this one had a mistake.
pub async fn command(
    State(server): State<Arc<Server>>,
    Extension(_): Extension<Signed>,
    Path(name): Path<String>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let result = run(&server, &name, &headers, body).await;
    result.unwrap_or_else(|response| response)
}

async fn run(
    server: &Server,
    name: &str,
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
            if let Some(password) = &password
                && server.access.is_access_password(password).await
            {
                return Err(refused(SAME_PASSWORD));
            }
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
            let Nothing {} = parse(headers, body).await?;
            Command::Pull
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
        _ => return Err(refusal(StatusCode::NOT_FOUND, NO_COMMAND)),
    };
    // Whoever sends a command is there. The session is back before it arrives.
    let _page = server.pages.enter();
    server.session.send(command).await.map_err(refused)?;
    Ok(json(&()))
}

/// Sends the current snapshot and every new one. The page counts as visible until
/// the stream ends: when the page closes it, when the sign-in ends, and after a
/// while in any case, because a phone can vanish without closing anything. A page
/// that is still there opens the next one.
pub async fn snapshots(
    State(server): State<Arc<Server>>,
    Extension(mut signed): Extension<Signed>,
) -> Response {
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
            () = signed.ended() => {}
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
