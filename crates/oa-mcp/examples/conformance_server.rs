//! The production MCP server over Streamable HTTP without the bearer token,
//! for the official MCP conformance suite, which cannot send one
//! (`cargo xtask mcp-conformance`). Development only: it is not part of
//! any executable that ships.
//!
//! ```text
//! cargo run -p oa-mcp --example conformance_server -- <port> <project.qea>
//! ```
//!
//! It listens on 127.0.0.1 only, keeps the `Origin` and `Host` checks of the
//! real host, prints `listening on http://127.0.0.1:<port>/mcp` when ready,
//! and stops when standard input closes.

use std::convert::Infallible;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::process::ExitCode;

use http::{Request, Response, StatusCode};
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use hyper_util::rt::TokioIo;
use oa_mcp::{AccessLevel, ActivityLog, Fonts, OaServer, ServerConfig};
use tower_service::Service as _;

async fn run(port: u16, project: PathBuf) -> Result<(), String> {
    let server = OaServer::start(
        ServerConfig {
            project: Some(project),
            create: true,
            access: AccessLevel::ReadWrite,
            allowed_dirs: Vec::new(),
            fonts: Fonts::Bundled,
        },
        ActivityLog::new(false),
    )?;
    let listener = oa_mcp::http::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)), false)
        .await
        .map_err(|e| format!("cannot listen on port {port}: {e}"))?;
    println!("listening on http://127.0.0.1:{port}{}", oa_mcp::http::PATH);
    let mcp = oa_mcp::http::service(server);
    let stdin_closed = tokio::task::spawn_blocking(|| {
        let mut sink = String::new();
        while std::io::stdin().read_line(&mut sink).is_ok_and(|n| n > 0) {
            sink.clear();
        }
    });
    tokio::pin!(stdin_closed);
    loop {
        let (stream, _) = tokio::select! {
            accepted = listener.accept() => accepted.map_err(|e| e.to_string())?,
            _ = &mut stdin_closed => return Ok(()),
        };
        let mcp = mcp.clone();
        let service = hyper::service::service_fn(move |request: Request<Incoming>| {
            let mut mcp = mcp.clone();
            async move {
                if request.uri().path() != oa_mcp::http::PATH {
                    let mut response =
                        Response::new(Full::new(bytes::Bytes::from_static(b"not found")).boxed());
                    *response.status_mut() = StatusCode::NOT_FOUND;
                    return Ok::<_, Infallible>(response);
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
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(port), Some(project)) = (
        args.first().and_then(|p| p.parse::<u16>().ok()),
        args.get(1),
    ) else {
        eprintln!("usage: conformance_server <port> <project.qea>");
        return ExitCode::FAILURE;
    };
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(port, PathBuf::from(project))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
