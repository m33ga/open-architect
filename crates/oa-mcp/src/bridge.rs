//! The link between `open-architect mcp` and the running desktop
//! application (FR-MCP-004, decision 0010).
//!
//! While the user has agent connections switched on, the application
//! serves MCP on loopback and writes an endpoint record (port, process and
//! version) into the per-user agents directory, next to the installation's
//! bearer token. `open-architect mcp PROJECT` reads the record at start: when
//! the application has that project open, the stdio process does not open
//! the file (the application holds its lock) but forwards every tool call
//! and resource read to the application over a small private JSON protocol
//! on the same loopback port and token, so agent edits appear live in the
//! window and land in its undo history. `open-architect mcp --app` always
//! forwards, to whichever project the application has in front.
//!
//! The private protocol (all `POST`, JSON, `Authorization: Bearer`):
//!
//! - `/oa/v1/status`: [`Status`].
//! - `/oa/v1/call`: [`CallRequest`] to [`Reply`] of [`Output`].
//! - `/oa/v1/resources/list` and `/oa/v1/resources/read`: [`ResourceRequest`]
//!   to [`Reply`] of the MCP result.

use std::path::{Path, PathBuf};
use std::time::Duration;

use bytes::Bytes;
use http::{Request, StatusCode, header};
use http_body_util::{BodyExt, Full};
use hyper_util::rt::TokioIo;
use rmcp::model::{ContentBlock, Resource, ResourceContents};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{ToolError, ToolResult};
use crate::tools::Output;

/// Environment variable that moves the agents directory (tests, portable
/// installations).
pub const DIR_ENV: &str = "OA_AGENTS_DIR";

/// The per-user directory with the token and the endpoint record:
/// `%LOCALAPPDATA%\org.openarchitect.desktop\agents` on Windows (with the
/// application's other per-user data, which the uninstaller can remove,
/// and outside the default installation directory
/// `%LOCALAPPDATA%\Open Architect`; decision 0011),
/// `~/Library/Application Support/Open Architect/agents` on macOS and
/// `$XDG_STATE_HOME/open-architect/agents` (or `~/.local/state/...`)
/// elsewhere; `OA_AGENTS_DIR` overrides it.
pub fn agents_dir() -> Option<PathBuf> {
    let var = |n: &str| {
        std::env::var_os(n)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = var(DIR_ENV) {
        return Some(dir);
    }
    if cfg!(windows) {
        var("LOCALAPPDATA").map(|d| d.join("org.openarchitect.desktop").join("agents"))
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|h| h.join("Library/Application Support/Open Architect/agents"))
    } else {
        var("XDG_STATE_HOME")
            .or_else(|| var("HOME").map(|h| h.join(".local/state")))
            .map(|d| d.join("open-architect").join("agents"))
    }
}

/// Writes `text` to `path` readable by the user only (on Unix, mode 600;
/// on Windows the per-user profile directory already is).
///
/// # Errors
///
/// Fails when the directory or file cannot be written.
pub fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    let temporary = PathBuf::from(name);
    std::fs::write(&temporary, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o600))?;
    }
    std::fs::rename(&temporary, path)
}

/// The installation's bearer token: read from `<dir>/token`, created with
/// a new random value when missing (FR-MCP-006).
///
/// # Errors
///
/// Fails when the file cannot be read or written.
pub fn installation_token(dir: &Path) -> std::io::Result<String> {
    let path = dir.join("token");
    match std::fs::read_to_string(&path) {
        Ok(text) if text.trim().len() >= 32 => Ok(text.trim().to_owned()),
        Ok(_) => {
            let token = crate::http::new_token();
            write_private(&path, &token)?;
            Ok(token)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let token = crate::http::new_token();
            write_private(&path, &token)?;
            Ok(token)
        }
        Err(e) => Err(e),
    }
}

/// Replaces the token with a new one (the user's "reset token").
///
/// # Errors
///
/// Fails when the file cannot be written.
pub fn reset_token(dir: &Path) -> std::io::Result<String> {
    let token = crate::http::new_token();
    write_private(&dir.join("token"), &token)?;
    Ok(token)
}

/// The record the application writes while it serves agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Endpoint {
    /// Loopback port of `/mcp` and `/oa/v1/*`.
    pub port: u16,
    /// Process id of the application.
    pub pid: u32,
    /// Application version.
    pub version: String,
}

impl Endpoint {
    /// The record file in `dir`.
    pub fn file(dir: &Path) -> PathBuf {
        dir.join("endpoint.json")
    }

    /// Writes the record.
    ///
    /// # Errors
    ///
    /// Fails when the file cannot be written.
    pub fn write(&self, dir: &Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        write_private(&Self::file(dir), &text)
    }

    /// Reads the record, `None` when there is none.
    pub fn read(dir: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(Self::file(dir)).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// Removes the record when it is this one (another application
    /// instance may have replaced it).
    pub fn remove(&self, dir: &Path) {
        if Self::read(dir).as_ref() == Some(self) {
            let _ = std::fs::remove_file(Self::file(dir));
        }
    }
}

/// What the application reports about itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// Application version.
    pub version: String,
    /// The project files open in its windows.
    pub projects: Vec<String>,
    /// The project in the window the user used last.
    pub active: Option<String>,
}

impl Status {
    /// Whether `project` is open in the application.
    pub fn has(&self, project: &Path) -> bool {
        self.projects
            .iter()
            .any(|p| same_path(Path::new(p), project))
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// A forwarded tool call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallRequest {
    /// The project; the active one when absent.
    #[serde(default)]
    pub project: Option<PathBuf>,
    /// Name of the MCP client behind the stdio process.
    #[serde(default)]
    pub client: String,
    /// The tool.
    pub tool: String,
    /// Its arguments.
    #[serde(default)]
    pub arguments: Value,
}

/// A forwarded resource request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRequest {
    /// The project; the active one when absent.
    #[serde(default)]
    pub project: Option<PathBuf>,
    /// The resource (`read`) or the page cursor (`list`).
    #[serde(default)]
    pub uri: Option<String>,
}

/// A tool result on the wire.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireOutput {
    /// The structured result.
    pub structured: Value,
    /// Extra content blocks.
    #[serde(default)]
    pub content: Vec<ContentBlock>,
}

impl From<Output> for WireOutput {
    fn from(o: Output) -> Self {
        Self {
            structured: o.structured,
            content: o.extra,
        }
    }
}

impl From<WireOutput> for Output {
    fn from(o: WireOutput) -> Self {
        Self {
            structured: o.structured,
            extra: o.content,
            affected: Vec::new(),
        }
    }
}

/// A page of resources on the wire.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourcePage {
    /// The resources.
    pub resources: Vec<Resource>,
    /// The next page.
    #[serde(default)]
    pub next_cursor: Option<String>,
}

/// The answer to a private request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply<T> {
    /// It worked.
    Ok(T),
    /// A tool error, with the message for the agent.
    Error(String),
}

/// The application side of the private protocol.
pub trait Bridge: Send + Sync + 'static {
    /// The open projects.
    fn status(&self) -> Status;

    /// The server for `project` (the active project when `None`).
    ///
    /// # Errors
    ///
    /// Fails, with a message for the agent, when that project is not open.
    fn server(&self, project: Option<&Path>) -> Result<crate::OaServer, String>;
}

/// Answers a private request (`path` below `/oa/v1/`).
pub(crate) async fn answer(bridge: &dyn Bridge, path: &str, body: &[u8]) -> (StatusCode, String) {
    let json = |v: &dyn erased::Json| (StatusCode::OK, v.text());
    match path {
        "status" => json(&bridge.status()),
        "call" => {
            let Ok(request) = serde_json::from_slice::<CallRequest>(body) else {
                return (StatusCode::BAD_REQUEST, "malformed call".to_owned());
            };
            let reply = match bridge.server(request.project.as_deref()) {
                Err(e) => Reply::Error(e),
                Ok(server) => match server
                    .call_as(&request.client, &request.tool, request.arguments)
                    .await
                {
                    Ok(out) => Reply::Ok(WireOutput::from(out)),
                    Err(e) => Reply::Error(e.to_string()),
                },
            };
            json(&reply)
        }
        "resources/list" | "resources/read" => {
            let Ok(request) = serde_json::from_slice::<ResourceRequest>(body) else {
                return (StatusCode::BAD_REQUEST, "malformed request".to_owned());
            };
            let server = match bridge.server(request.project.as_deref()) {
                Ok(s) => s,
                Err(e) => return json(&Reply::<()>::Error(e)),
            };
            if path == "resources/list" {
                json(&match server.resources(request.uri).await {
                    Ok((resources, next_cursor)) => Reply::Ok(ResourcePage {
                        resources,
                        next_cursor,
                    }),
                    Err(e) => Reply::Error(e.to_string()),
                })
            } else {
                let uri = request.uri.unwrap_or_default();
                json(&match server.resource(uri).await {
                    Ok(contents) => Reply::Ok(contents),
                    Err(e) => Reply::Error(e.to_string()),
                })
            }
        }
        _ => (StatusCode::NOT_FOUND, "unknown request".to_owned()),
    }
}

mod erased {
    /// Serialisation without a generic parameter on [`super::answer`]'s
    /// closure.
    pub(super) trait Json {
        fn text(&self) -> String;
    }

    impl<T: serde::Serialize> Json for T {
        fn text(&self) -> String {
            serde_json::to_string(self).unwrap_or_else(|_| "null".to_owned())
        }
    }
}

/// The stdio side: forwards to the application.
#[derive(Debug, Clone)]
pub struct Remote {
    dir: PathBuf,
    project: Option<PathBuf>,
}

const NOT_RUNNING: &str = "Open Architect is not running with agent connections on. Ask the \
     user to start Open Architect, open the project and switch on Agents (the Agents panel), \
     then call again";

impl Remote {
    /// Forwards to the application whose record is in `dir`, for
    /// `project` (the active project when `None`).
    pub fn new(dir: PathBuf, project: Option<PathBuf>) -> Self {
        Self { dir, project }
    }

    /// The forwarded project.
    pub fn project(&self) -> Option<&Path> {
        self.project.as_deref()
    }

    async fn post<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
        limit: Duration,
    ) -> ToolResult<T> {
        let endpoint = Endpoint::read(&self.dir).ok_or_else(|| ToolError::new(NOT_RUNNING))?;
        let token = std::fs::read_to_string(self.dir.join("token"))
            .map_err(|_| ToolError::new(NOT_RUNNING))?;
        let body = serde_json::to_vec(body).map_err(|e| ToolError::new(e.to_string()))?;
        let exchange = async {
            let stream = tokio::net::TcpStream::connect(("127.0.0.1", endpoint.port))
                .await
                .map_err(|_| ToolError::new(NOT_RUNNING))?;
            let (mut sender, connection) =
                hyper::client::conn::http1::handshake(TokioIo::new(stream))
                    .await
                    .map_err(|e| ToolError::new(format!("cannot reach Open Architect: {e}")))?;
            tokio::spawn(connection);
            let request = Request::post(format!("/oa/v1/{path}"))
                .header(header::HOST, format!("127.0.0.1:{}", endpoint.port))
                .header(header::AUTHORIZATION, format!("Bearer {}", token.trim()))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Full::new(Bytes::from(body)))
                .map_err(|e| ToolError::new(e.to_string()))?;
            let response = sender
                .send_request(request)
                .await
                .map_err(|e| ToolError::new(format!("Open Architect stopped answering: {e}")))?;
            let status = response.status();
            let bytes = response
                .into_body()
                .collect()
                .await
                .map_err(|e| ToolError::new(format!("Open Architect stopped answering: {e}")))?
                .to_bytes();
            if status == StatusCode::UNAUTHORIZED {
                return Err(ToolError::new(
                    "Open Architect refused the token; its agent token was reset. Restart the \
                     agent's connection to Open Architect",
                ));
            }
            if !status.is_success() {
                return Err(ToolError::new(format!(
                    "Open Architect answered {status}: {}",
                    String::from_utf8_lossy(&bytes)
                )));
            }
            serde_json::from_slice::<T>(&bytes)
                .map_err(|e| ToolError::new(format!("unexpected answer from Open Architect: {e}")))
        };
        tokio::time::timeout(limit, exchange)
            .await
            .map_err(|_| ToolError::new("Open Architect did not answer in time"))?
    }

    fn reply<T>(reply: Reply<T>) -> ToolResult<T> {
        match reply {
            Reply::Ok(v) => Ok(v),
            Reply::Error(e) => Err(ToolError::new(e)),
        }
    }

    /// The application's status.
    ///
    /// # Errors
    ///
    /// Fails when the application is not reachable.
    pub async fn status(&self) -> ToolResult<Status> {
        self.post("status", &serde_json::json!({}), Duration::from_secs(3))
            .await
    }

    /// Calls a tool in the application.
    ///
    /// # Errors
    ///
    /// Returns the tool's error, or why the application is not reachable.
    pub async fn call(&self, client: &str, tool: &str, arguments: Value) -> ToolResult<Output> {
        let request = CallRequest {
            project: self.project.clone(),
            client: client.to_owned(),
            tool: tool.to_owned(),
            arguments,
        };
        let reply: Reply<WireOutput> = self
            .post("call", &request, Duration::from_secs(600))
            .await?;
        Self::reply(reply).map(Output::from)
    }

    /// Lists the application's resources.
    ///
    /// # Errors
    ///
    /// Fails when the application is not reachable.
    pub async fn resources(
        &self,
        cursor: Option<String>,
    ) -> ToolResult<(Vec<Resource>, Option<String>)> {
        let request = ResourceRequest {
            project: self.project.clone(),
            uri: cursor,
        };
        let reply: Reply<ResourcePage> = self
            .post("resources/list", &request, Duration::from_secs(30))
            .await?;
        Self::reply(reply).map(|p| (p.resources, p.next_cursor))
    }

    /// Reads a resource in the application.
    ///
    /// # Errors
    ///
    /// Fails when the application is not reachable or the resource does
    /// not exist.
    pub async fn resource(&self, uri: String) -> ToolResult<ResourceContents> {
        let request = ResourceRequest {
            project: self.project.clone(),
            uri: Some(uri),
        };
        let reply: Reply<ResourceContents> = self
            .post("resources/read", &request, Duration::from_secs(60))
            .await?;
        Self::reply(reply)
    }
}

#[cfg(test)]
mod tests {
    use super::{Endpoint, installation_token, reset_token};

    #[test]
    fn the_token_is_created_once_and_can_be_reset() {
        let dir = tempfile::tempdir().unwrap();
        let first = installation_token(dir.path()).unwrap();
        assert_eq!(first.len(), 64);
        assert_eq!(installation_token(dir.path()).unwrap(), first);
        let second = reset_token(dir.path()).unwrap();
        assert_ne!(first, second);
        assert_eq!(installation_token(dir.path()).unwrap(), second);
    }

    #[test]
    fn the_endpoint_record_is_removed_only_by_its_owner() {
        let dir = tempfile::tempdir().unwrap();
        let mine = Endpoint {
            port: 7421,
            pid: 1,
            version: "0.1.0".to_owned(),
        };
        mine.write(dir.path()).unwrap();
        assert_eq!(Endpoint::read(dir.path()), Some(mine.clone()));
        let other = Endpoint {
            pid: 2,
            ..mine.clone()
        };
        other.write(dir.path()).unwrap();
        mine.remove(dir.path());
        assert_eq!(Endpoint::read(dir.path()), Some(other.clone()));
        other.remove(dir.path());
        assert_eq!(Endpoint::read(dir.path()), None);
    }
}
