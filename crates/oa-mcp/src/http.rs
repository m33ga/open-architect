//! The Streamable HTTP transport (FR-MCP-003, FR-MCP-006, FR-MCP-007).
//!
//! The desktop application hosts the server at `http://127.0.0.1:7421/mcp`
//! while the user has enabled it in the settings. This module is that host
//! as a library: [`bind`] refuses non-loopback addresses unless the caller
//! passes the user's explicit confirmation, and [`serve`] answers only
//! requests to `/mcp` that carry the per-installation bearer token, with
//! `Host` and `Origin` validation against DNS rebinding.

use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;

use bytes::Bytes;
use http::{Request, Response, StatusCode, header};
use http_body_util::{BodyExt, Full, combinators::BoxBody};
use hyper::body::Incoming;
use hyper_util::rt::TokioIo;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tower_service::Service;

use crate::bridge::Bridge;
use crate::server::OaServer;

/// Default port of the desktop host (FR-MCP-003).
pub const DEFAULT_PORT: u16 = 7421;

/// The path the server answers on.
pub const PATH: &str = "/mcp";

/// A new random bearer token (FR-MCP-006): 256 bits from two version 4
/// UUIDs, as hexadecimal text.
pub fn new_token() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

/// Binds the listener (FR-MCP-007): a loopback address, or any address
/// when the user explicitly allowed it after a warning.
///
/// # Errors
///
/// Fails for a non-loopback address without permission, or when the port
/// cannot be bound.
pub async fn bind(addr: SocketAddr, allow_non_loopback: bool) -> std::io::Result<TcpListener> {
    if !addr.ip().is_loopback() && !allow_non_loopback {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            format!(
                "{addr} is not a loopback address; the MCP server binds to 127.0.0.1 unless the \
                 user explicitly allows another address"
            ),
        ));
    }
    TcpListener::bind(addr).await
}

type Body = BoxBody<Bytes, Infallible>;

fn plain(status: StatusCode, text: &str) -> Response<Body> {
    let mut response = Response::new(Full::new(Bytes::from(text.to_owned())).boxed());
    *response.status_mut() = status;
    if status == StatusCode::UNAUTHORIZED {
        response.headers_mut().insert(
            header::WWW_AUTHENTICATE,
            header::HeaderValue::from_static("Bearer"),
        );
    }
    response
}

/// Compares in time independent of where the texts differ.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn authorized(request: &Request<Incoming>, token: &str) -> bool {
    request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .is_some_and(|given| same(given.trim().as_bytes(), token.as_bytes()))
}

/// The MCP service of `/mcp`: Streamable HTTP with `Origin` validation
/// against loopback (403 otherwise) and the `Host` check of `rmcp`, serving
/// the 2026-07-28 revision statelessly and earlier revisions in sessions.
/// [`serve`] puts the bearer token in front of it.
pub fn service(server: OaServer) -> StreamableHttpService<OaServer, LocalSessionManager> {
    let config = StreamableHttpServerConfig::default()
        .with_allowed_origins(["http://127.0.0.1:*", "http://localhost:*", "http://[::1]:*"])
        .enforce_origin_validation();
    StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    )
}

/// The prefix of the application's private forwarding protocol
/// ([`crate::bridge`]).
pub const PRIVATE: &str = "/oa/v1/";

/// Largest private request body.
const MAX_BODY: usize = 16 * 1024 * 1024;

/// Answers a request of the private protocol: never from a browser (no
/// `Origin`), only to a loopback `Host`, `POST` with a bounded body.
async fn private_request(
    bridge: &dyn Bridge,
    route: &str,
    request: Request<Incoming>,
) -> Response<Body> {
    if request.headers().contains_key(header::ORIGIN) {
        return plain(StatusCode::FORBIDDEN, "browsers may not use this endpoint");
    }
    let loopback_host = request
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .is_some_and(|h| {
            let host = h.rsplit_once(':').map_or(h, |(name, _)| name);
            matches!(host, "127.0.0.1" | "localhost" | "[::1]")
        });
    if !loopback_host {
        return plain(StatusCode::FORBIDDEN, "the Host must be a loopback address");
    }
    if request.method() != http::Method::POST {
        return plain(StatusCode::METHOD_NOT_ALLOWED, "use POST");
    }
    let body = match http_body_util::Limited::new(request.into_body(), MAX_BODY)
        .collect()
        .await
    {
        Ok(collected) => collected.to_bytes(),
        Err(_) => return plain(StatusCode::PAYLOAD_TOO_LARGE, "the request is too large"),
    };
    let (status, text) = crate::bridge::answer(bridge, route, &body).await;
    let mut response = plain(status, &text);
    if status == StatusCode::OK {
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            header::HeaderValue::from_static("application/json"),
        );
    }
    response
}

/// Serves `server` on `listener` until `shutdown` turns true. Every request
/// needs `Authorization: Bearer <token>` (401 otherwise); requests from a
/// browser `Origin` other than the loopback host are refused (403). With a
/// `bridge` (the desktop application), the private forwarding protocol of
/// `open-architect mcp` is served under `/oa/v1/` too.
///
/// # Errors
///
/// Fails when accepting connections fails.
pub async fn serve(
    server: OaServer,
    bridge: Option<Arc<dyn Bridge>>,
    listener: TcpListener,
    token: String,
    mut shutdown: watch::Receiver<bool>,
) -> std::io::Result<()> {
    let mcp = service(server);
    let token = Arc::new(token);
    loop {
        let (stream, _) = tokio::select! {
            accepted = listener.accept() => accepted?,
            _ = shutdown.changed() => break,
        };
        let mcp = mcp.clone();
        let token = token.clone();
        let bridge = bridge.clone();
        let service = hyper::service::service_fn(move |request: Request<Incoming>| {
            let mut mcp = mcp.clone();
            let token = token.clone();
            let bridge = bridge.clone();
            async move {
                let path = request.uri().path().to_owned();
                let private = path.strip_prefix(PRIVATE).map(str::to_owned);
                if path != PATH && private.is_none() {
                    return Ok::<_, Infallible>(plain(
                        StatusCode::NOT_FOUND,
                        "the MCP endpoint is /mcp",
                    ));
                }
                if !authorized(&request, &token) {
                    return Ok(plain(
                        StatusCode::UNAUTHORIZED,
                        "missing or wrong bearer token",
                    ));
                }
                match (private, bridge) {
                    (None, _) => mcp.call(request).await,
                    (Some(_), None) => Ok(plain(StatusCode::NOT_FOUND, "not the application")),
                    (Some(route), Some(bridge)) => {
                        Ok(private_request(&*bridge, &route, request).await)
                    }
                }
            }
        });
        tokio::spawn(async move {
            let _ = hyper::server::conn::http1::Builder::new()
                .serve_connection(TokioIo::new(stream), service)
                .await;
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{new_token, same};

    #[test]
    fn tokens_are_long_and_unique() {
        let (a, b) = (new_token(), new_token());
        assert_eq!(a.len(), 64);
        assert_ne!(a, b);
        assert!(same(a.as_bytes(), a.as_bytes()));
        assert!(!same(a.as_bytes(), b.as_bytes()));
        assert!(!same(b"short", b"longer"));
    }
}
