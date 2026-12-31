//! What every request has to pass, before anything looks at what it wants.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_SECURITY_POLICY, COOKIE, HOST, ORIGIN, REFERRER_POLICY,
    X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use tokio::time::Instant;

use crate::Server;
use crate::api::refusal;
use crate::config::host_name;

/// The policy of the apps, with the server in the place of their own commands.
const POLICY: &str = "default-src 'self'; connect-src 'self'; object-src 'none'; \
    base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// Unknown host names are logged this often at most.
const LOG_EVERY: Duration = Duration::from_secs(60);

const UNKNOWN_HOST: &str = "This server does not know the name or address in your browser's \
    address bar. If it is yours, set DECO_HOSTS to it, without the port, and restart the server.";
const PROXY_NOT_NAMED: &str =
    "This request came through a proxy. Set DECO_PROXY to the address of the proxy.";
const PROXY_ONLY: &str = "This server answers only to its proxy.";
const PROXY_WITHOUT_HTTPS: &str =
    "The proxy has to serve HTTPS and say so with \"X-Forwarded-Proto: https\".";
const OTHER_ORIGIN: &str = "This request came from another page.";
pub const NOT_SIGNED_IN: &str = "Sign in to this server first.";

/// How a request reached the server.
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    pub peer: IpAddr,
    /// The address of this computer that the browser connected to.
    pub local: IpAddr,
    pub tls: bool,
}

/// The device that asks, also behind a proxy.
#[derive(Clone, Copy)]
pub struct Client(pub IpAddr);

pub async fn check(
    State(server): State<Arc<Server>>,
    mut request: Request,
    next: Next,
) -> Response {
    // Says only that the program runs (WEB-04).
    let health = request.uri().path() == "/health";
    let api = request.uri().path().starts_with("/api/");
    let result = if health {
        Ok(())
    } else {
        admit(&server, &mut request)
    };
    let mut response = match result {
        Ok(()) => next.run(request).await,
        Err((status, text)) if api => refusal(status, text),
        // A person reads this one, in the browser's window.
        Err((status, text)) => (status, text).into_response(),
    };
    for (name, value) in [
        (CONTENT_SECURITY_POLICY, POLICY),
        (X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (REFERRER_POLICY, "no-referrer"),
        (
            HeaderName::from_static("cross-origin-opener-policy"),
            "same-origin",
        ),
        (
            HeaderName::from_static("cross-origin-resource-policy"),
            "same-origin",
        ),
    ] {
        let value = HeaderValue::from_static(value);
        response.headers_mut().insert(name, value);
    }
    let headers = response.headers_mut();
    headers
        .entry(CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    response
}

type Refusal = (StatusCode, &'static str);

fn admit(server: &Server, request: &mut Request) -> Result<(), Refusal> {
    let arrival = *request
        .extensions()
        .get::<Arrival>()
        .ok_or((StatusCode::INTERNAL_SERVER_ERROR, PROXY_ONLY))?;
    let headers = request.headers();
    let client = through_proxy(&server.config.proxy, arrival.peer, headers)?;
    let host = one(headers, &HOST).unwrap_or_default();
    if !knows(server, host, arrival.local) {
        server.log_unknown_host();
        return Err((StatusCode::MISDIRECTED_REQUEST, UNKNOWN_HOST));
    }
    let api = request.uri().path().starts_with("/api/");
    if api {
        let https = server.is_https(&arrival);
        check_origin(request.method(), headers, https, host)?;
    }
    if api && request.uri().path() != "/api/sign_in" {
        let signed = cookies(headers, server.cookie_name(&arrival))
            .find_map(|secret| server.access.signed(secret))
            .ok_or((StatusCode::UNAUTHORIZED, NOT_SIGNED_IN))?;
        request.extensions_mut().insert(signed);
    }
    request.extensions_mut().insert(Client(client));
    Ok(())
}

/// The value of a header that may be there once.
fn one<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    let mut all = headers.get_all(name).iter();
    match (all.next(), all.next()) {
        (Some(value), None) => value.to_str().ok(),
        _ => None,
    }
}

/// The device behind the proxy (WEB-22).
fn through_proxy(proxies: &[IpAddr], peer: IpAddr, headers: &HeaderMap) -> Result<IpAddr, Refusal> {
    let forwarded = |name: &'static str| headers.get_all(name).iter().next_back();
    if proxies.is_empty() {
        let names = ["forwarded", "x-forwarded-for", "x-forwarded-proto"];
        return if names.into_iter().any(|name| forwarded(name).is_some()) {
            Err((StatusCode::FORBIDDEN, PROXY_NOT_NAMED))
        } else {
            Ok(peer)
        };
    }
    if !proxies.contains(&peer) {
        return Err((StatusCode::FORBIDDEN, PROXY_ONLY));
    }
    // The proxy adds the last entry. What comes before it was sent by the browser.
    let last = |name| {
        let value = forwarded(name)?.to_str().ok()?;
        value.rsplit(',').next().map(str::trim)
    };
    if last("x-forwarded-proto") != Some("https") {
        return Err((StatusCode::FORBIDDEN, PROXY_WITHOUT_HTTPS));
    }
    let client = last("x-forwarded-for").and_then(|text| text.parse::<IpAddr>().ok());
    Ok(client.map_or(peer, |ip| ip.to_canonical()))
}

/// Only names that lead here: a page of somebody else can point its own name at
/// this server, and then the browser takes both for one (WEB-24).
fn knows(server: &Server, host: &str, local: IpAddr) -> bool {
    let Some(host) = host_name(host, true) else {
        return false;
    };
    let ip = host.parse::<IpAddr>().ok();
    host == "localhost"
        || ip.is_some_and(|ip| ip.is_loopback() || ip == local)
        || server.config.hosts.contains(&host)
}

/// Another page in the same browser must not send commands (WEB-24).
fn check_origin(
    method: &Method,
    headers: &HeaderMap,
    https: bool,
    host: &str,
) -> Result<(), Refusal> {
    let scheme = if https { "https" } else { "http" };
    let own = format!("{scheme}://{host}");
    let origin_fits = match one(headers, &ORIGIN) {
        Some(origin) => origin.eq_ignore_ascii_case(&own),
        // Browsers leave it out when they only read from the same origin.
        None => method == Method::GET && !headers.contains_key(ORIGIN),
    };
    let site = HeaderName::from_static("sec-fetch-site");
    let site_fits = match one(headers, &site) {
        Some(site) => site == "same-origin",
        None => !headers.contains_key(site),
    };
    if origin_fits && site_fits {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, OTHER_ORIGIN))
    }
}

/// Every cookie of this name: another program on the same host can add one.
pub fn cookies<'a>(headers: &'a HeaderMap, name: &'a str) -> impl Iterator<Item = &'a str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(move |cookie| cookie.trim().strip_prefix(name)?.strip_prefix('='))
        .take(8)
}

impl Server {
    pub fn is_https(&self, arrival: &Arrival) -> bool {
        arrival.tls || !self.config.proxy.is_empty()
    }

    /// With this prefix a browser takes the cookie only from this very host and
    /// only over HTTPS.
    pub fn cookie_name(&self, arrival: &Arrival) -> &'static str {
        if self.is_https(arrival) {
            "__Host-deco"
        } else {
            "deco"
        }
    }

    fn log_unknown_host(&self) {
        let mut last = deco_session::lock(&self.unknown_host_logged);
        if last.is_none_or(|at| at.elapsed() >= LOG_EVERY) {
            *last = Some(Instant::now());
            (self.log)(
                "refused a request for a host name this server does not know. \
                 If the name or address in the browser is yours, set DECO_HOSTS to it",
            );
        }
    }
}
