//! What every request has to pass, before anything looks at what it wants.

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_SECURITY_POLICY, HOST, ORIGIN, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use deco_session::Requester;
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

/// How a request reached the server.
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    pub peer: IpAddr,
    /// The address of this computer that the browser connected to.
    pub local: IpAddr,
    pub tls: bool,
}

pub async fn check(State(server): State<Arc<Server>>, request: Request, next: Next) -> Response {
    // Says only that the program runs (WEB-04).
    let health = request.uri().path() == "/health";
    let api = request.uri().path().starts_with("/api/");
    let result = if health {
        Ok(())
    } else {
        admit(&server, &request)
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

/// There is no sign-in. These checks are all that keeps a page of somebody else away
/// from the data and the commands.
fn admit(server: &Server, request: &Request) -> Result<(), Refusal> {
    let arrival = *request
        .extensions()
        .get::<Arrival>()
        .ok_or((StatusCode::INTERNAL_SERVER_ERROR, PROXY_ONLY))?;
    let headers = request.headers();
    through_proxy(&server.config.proxy, arrival.peer, headers)?;
    let host = one(headers, &HOST).unwrap_or_default();
    if !knows(server, host, arrival.local) {
        server.log_unknown_host();
        return Err((StatusCode::MISDIRECTED_REQUEST, UNKNOWN_HOST));
    }
    if request.uri().path().starts_with("/api/") {
        let https = server.is_https(&arrival);
        check_origin(request.method(), headers, https, host)?;
    }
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

/// Only the named proxy may connect, and only it may speak for others (WEB-22).
fn through_proxy(proxies: &[IpAddr], peer: IpAddr, headers: &HeaderMap) -> Result<(), Refusal> {
    if proxies.is_empty() {
        let names = ["forwarded", "x-forwarded-for", "x-forwarded-proto"];
        return if names.into_iter().any(|name| headers.contains_key(name)) {
            Err((StatusCode::FORBIDDEN, PROXY_NOT_NAMED))
        } else {
            Ok(())
        };
    }
    if !proxies.contains(&peer) {
        return Err((StatusCode::FORBIDDEN, PROXY_ONLY));
    }
    // The proxy adds the last entry. What comes before it was sent by the browser.
    let scheme = headers.get_all("x-forwarded-proto").iter().next_back();
    let scheme = scheme.and_then(|value| value.to_str().ok()?.rsplit(',').next());
    if scheme.map(str::trim) == Some("https") {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, PROXY_WITHOUT_HTTPS))
    }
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

/// Another page in the same browser must not read or send anything (WEB-24). The
/// browser has to say where a request comes from: no word about it is a refusal.
fn check_origin(
    method: &Method,
    headers: &HeaderMap,
    https: bool,
    host: &str,
) -> Result<(), Refusal> {
    let scheme = if https { "https" } else { "http" };
    let own = format!("{scheme}://{host}");
    let site = HeaderName::from_static("sec-fetch-site");
    let same_site = one(headers, &site) == Some("same-origin");
    let site_fits = same_site || !headers.contains_key(site);
    let origin_fits = match one(headers, &ORIGIN) {
        Some(origin) => origin.eq_ignore_ascii_case(&own),
        // Browsers leave it out when they only read from the same origin.
        None => same_site && method == Method::GET && !headers.contains_key(ORIGIN),
    };
    if origin_fits && site_fits {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, OTHER_ORIGIN))
    }
}

impl Server {
    pub fn is_https(&self, arrival: &Arrival) -> bool {
        arrival.tls || !self.config.proxy.is_empty()
    }

    /// Who sent a request, for the changes that must not hit their own device. Behind
    /// a proxy nobody knows: what it says about the browser is only a header.
    pub fn requester(&self, arrival: &Arrival) -> Requester {
        requester(!self.config.proxy.is_empty(), arrival.peer)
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

fn requester(behind_a_proxy: bool, peer: IpAddr) -> Requester {
    if behind_a_proxy {
        Requester::Unknown
    } else {
        Requester::Address(peer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The address comes from the connection alone. `admit` refuses every header that
    /// names another one, unless the owner named a proxy.
    #[test]
    fn only_the_connection_says_who_asks() {
        let peer = IpAddr::from([192, 0, 2, 7]);
        assert_eq!(requester(false, peer), Requester::Address(peer));
        assert_eq!(requester(true, peer), Requester::Unknown);
    }
}
