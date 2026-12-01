//! The Streamable HTTP host (FR-MCP-003, FR-MCP-006, FR-MCP-007): loopback
//! only, bearer token, Origin validation, and a tool call over HTTP.

use std::net::SocketAddr;
use std::time::Duration;

use ::http::{Request, StatusCode};
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::net::TcpStream;

use oa_mcp::http as transport;
use oa_mcp::{ActivityLog, Fonts, OaServer, ServerConfig};

struct Reply {
    status: StatusCode,
    session: Option<String>,
    body: String,
}

async fn post(addr: SocketAddr, headers: &[(&str, &str)], body: &Value) -> Reply {
    let stream = TcpStream::connect(addr).await.unwrap();
    let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .unwrap();
    tokio::spawn(connection);
    let mut request = Request::post(format!("http://{addr}/mcp"))
        .header("host", addr.to_string())
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream");
    for (k, v) in headers {
        request = request.header(*k, *v);
    }
    let request = request
        .body(Full::new(Bytes::from(body.to_string())))
        .unwrap();
    let response = sender.send_request(request).await.unwrap();
    let status = response.status();
    let session = response
        .headers()
        .get("mcp-session-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    // Read until the JSON-RPC reply arrived; an event stream may stay open.
    let mut body = String::new();
    let mut stream = response.into_body();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while let Ok(Some(Ok(frame))) = tokio::time::timeout_at(deadline, stream.frame()).await {
        if let Some(data) = frame.data_ref() {
            body.push_str(&String::from_utf8_lossy(data));
        }
        if body.contains("\"result\"") || body.contains("\"error\"") || status != StatusCode::OK {
            break;
        }
    }
    Reply {
        status,
        session,
        body,
    }
}

fn initialize() -> Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": {"name": "http-test", "version": "1"}}})
}

/// FR-MCP-003, FR-MCP-006: the token is required, foreign origins are
/// refused, and an authorized client initializes and calls a tool.
#[tokio::test]
async fn fr_mcp_006_token_origin_and_a_tool_call_over_http() {
    let dir = tempfile::tempdir().unwrap();
    let config = ServerConfig {
        project: Some(dir.path().join("http.qea")),
        create: true,
        fonts: Fonts::Bundled,
        ..ServerConfig::default()
    };
    let server = OaServer::start(config, ActivityLog::new(false)).unwrap();
    let listener = transport::bind("127.0.0.1:0".parse().unwrap(), false)
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap();
    let token = transport::new_token();
    let (stop, stopped) = tokio::sync::watch::channel(false);
    let task = tokio::spawn(transport::serve(
        server,
        None,
        listener,
        token.clone(),
        stopped,
    ));
    let bearer = format!("Bearer {token}");

    let anonymous = post(addr, &[], &initialize()).await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
    let wrong = post(addr, &[("authorization", "Bearer nope")], &initialize()).await;
    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    let foreign = post(
        addr,
        &[
            ("authorization", &bearer),
            ("origin", "http://evil.example"),
        ],
        &initialize(),
    )
    .await;
    assert_eq!(foreign.status, StatusCode::FORBIDDEN, "{}", foreign.body);

    let init = post(
        addr,
        &[
            ("authorization", &bearer),
            ("origin", "http://127.0.0.1:7421"),
        ],
        &initialize(),
    )
    .await;
    assert_eq!(init.status, StatusCode::OK, "{}", init.body);
    assert!(init.body.contains("open-architect"), "{}", init.body);
    let session = init.session.expect("a session id");
    let headers = [
        ("authorization", bearer.as_str()),
        ("mcp-session-id", session.as_str()),
        ("mcp-protocol-version", "2025-06-18"),
    ];
    let initialized = post(
        addr,
        &headers,
        &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    )
    .await;
    assert!(initialized.status.is_success(), "{}", initialized.status);
    let call = post(
        addr,
        &headers,
        &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": {"name": "project_info", "arguments": {}}}),
    )
    .await;
    assert_eq!(call.status, StatusCode::OK);
    assert!(
        call.body.contains("\\\"roots\\\"") || call.body.contains("roots"),
        "{}",
        call.body
    );
    stop.send(true).unwrap();
    task.await.unwrap().unwrap();
}

/// FR-MCP-007: the host binds to loopback unless the user explicitly
/// allows another address.
#[tokio::test]
async fn fr_mcp_007_non_loopback_needs_permission() {
    let refused = transport::bind("0.0.0.0:0".parse().unwrap(), false).await;
    assert_eq!(
        refused.unwrap_err().kind(),
        std::io::ErrorKind::PermissionDenied
    );
    assert!(
        transport::bind("127.0.0.1:0".parse().unwrap(), false)
            .await
            .is_ok()
    );
    assert_eq!(transport::DEFAULT_PORT, 7421);
}
