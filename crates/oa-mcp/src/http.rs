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

/// Serves `server` on `listener` until `shutdown` turns true. Every request
/// needs `Authorization: Bearer <token>` (401 otherwise); requests from a
/// browser `Origin` other than the loopback host are refused (403).
///
/// # Errors
///
/// Fails when accepting connections fails.
pub async fn serve(
    server: OaServer,
    listener: TcpListener,
    token: String,
    mut shutdown: watch::Receiver<bool>,
) -> std::io::Result<()> {
    let config = StreamableHttpServerConfig::default()
        .with_allowed_origins(["http://127.0.0.1:*", "http://localhost:*", "http://[::1]:*"])
        .enforce_origin_validation();
    let mcp = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        config,
    );
    let token = Arc::new(token);
    loop {
        let (stream, _) = tokio::select! {
            accepted = listener.accept() => accepted?,
            _ = shutdown.changed() => break,
        };
        let mcp = mcp.clone();
        let token = token.clone();
        let service = hyper::service::service_fn(move |request: Request<Incoming>| {
            let mut mcp = mcp.clone();
            let token = token.clone();
            async move {
                if request.uri().path() != PATH {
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
                mcp.call(request).await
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
