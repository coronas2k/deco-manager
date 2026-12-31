//! Takes connections in, with or without TLS.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};
use tokio_rustls::TlsAcceptor;

use crate::gate::Arrival;

const MOST_CONNECTIONS: usize = 256;
const HANDSHAKE_TIME: Duration = Duration::from_secs(10);
const HEADER_TIME: Duration = Duration::from_secs(30);
/// The first byte of every TLS connection.
const TLS_HANDSHAKE: u8 = 0x16;

const HEALTHY: &[u8] = b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n";
const USE_HTTPS: &[u8] = b"HTTP/1.1 400 Bad Request\r\nContent-Type: text/plain\r\n\
    Connection: close\r\nContent-Length: 62\r\n\r\n\
    This server uses HTTPS. Start the address with https:// there.";

/// Serves until it is dropped, which also ends every connection.
pub async fn serve(listener: TcpListener, tls: Option<TlsAcceptor>, routes: Router) {
    let places = Arc::new(Semaphore::new(MOST_CONNECTIONS));
    let mut open = JoinSet::new();
    loop {
        let accepted = tokio::select! {
            accepted = listener.accept() => accepted,
            Some(_) = open.join_next() => continue,
        };
        let Ok((stream, peer)) = accepted else {
            // Too many open files, for example. That passes.
            sleep(Duration::from_millis(100)).await;
            continue;
        };
        let Ok(place) = Arc::clone(&places).try_acquire_owned() else {
            continue;
        };
        let (tls, routes) = (tls.clone(), routes.clone());
        open.spawn(async move {
            let _place = place;
            connection(stream, peer, tls, routes).await;
        });
    }
}

async fn connection(stream: TcpStream, peer: SocketAddr, tls: Option<TlsAcceptor>, routes: Router) {
    let Ok(local) = stream.local_addr() else {
        return;
    };
    let _ = stream.set_nodelay(true);
    let arrival = Arrival {
        peer: peer.ip().to_canonical(),
        local: local.ip().to_canonical(),
        tls: tls.is_some(),
    };
    let Some(tls) = tls else {
        return requests(stream, arrival, routes).await;
    };
    let mut first = [0];
    match timeout(HANDSHAKE_TIME, stream.peek(&mut first)).await {
        Ok(Ok(1)) if first[0] == TLS_HANDSHAKE => {}
        Ok(Ok(1)) => return without_tls(stream).await,
        _ => return,
    }
    if let Ok(Ok(stream)) = timeout(HANDSHAKE_TIME, tls.accept(stream)).await {
        requests(stream, arrival, routes).await;
    }
}

async fn requests(
    stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
    arrival: Arrival,
    routes: Router,
) {
    let answer = service_fn(move |request: Request<Incoming>| {
        let mut request = request.map(Body::new);
        request.extensions_mut().insert(arrival);
        let routes = routes.clone();
        async move {
            use hyper_util::service::TowerToHyperService;
            hyper::service::Service::call(&TowerToHyperService::new(routes), request).await
        }
    });
    // An error here is a browser that went away.
    let _ = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_TIME)
        .serve_connection(TokioIo::new(stream), answer)
        .await;
}

/// Somebody forgot the `s`, or the container asks for the health. Nothing that
/// was sent is used, and there is no page: a password must not be typed here.
async fn without_tls(mut stream: TcpStream) {
    const HEALTH: &[u8] = b"GET /health ";
    let mut start = [0; 1024];
    let mut length = 0;
    let read = async {
        while length < HEALTH.len() {
            match stream.read(&mut start[length..]).await {
                Ok(0) | Err(_) => return,
                Ok(more) => length += more,
            }
        }
    };
    let _ = timeout(HANDSHAKE_TIME, read).await;
    let answer = if start.starts_with(HEALTH) {
        HEALTHY
    } else {
        USE_HTTPS
    };
    let _ = timeout(HANDSHAKE_TIME, async {
        stream.write_all(answer).await?;
        stream.shutdown().await
    })
    .await;
}

/// Asks a running server whether it answers. For the health check of the
/// container, which has no other program for that.
pub async fn is_healthy(mut address: SocketAddr) -> bool {
    if address.ip().is_unspecified() {
        address.set_ip(match address {
            SocketAddr::V4(_) => std::net::Ipv4Addr::LOCALHOST.into(),
            SocketAddr::V6(_) => std::net::Ipv6Addr::LOCALHOST.into(),
        });
    }
    let ask = async {
        let mut stream = TcpStream::connect(address).await?;
        let request = b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
        stream.write_all(request).await?;
        let mut answer = [0; 12];
        stream.read_exact(&mut answer).await?;
        std::io::Result::Ok(&answer == b"HTTP/1.1 204")
    };
    matches!(timeout(Duration::from_secs(3), ask).await, Ok(Ok(true)))
}
