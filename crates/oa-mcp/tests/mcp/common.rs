//! A real server and a real `rmcp` client connected over an in-process
//! stream, as an MCP client would connect over stdio.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rmcp::model::{
    CallToolRequestParams, CallToolResult, ClientCapabilities, ClientConfig, ElicitRequestParams,
    ElicitResult, ElicitationAction, ElicitationCapability, Implementation, ProtocolVersion,
};
use rmcp::service::{RequestContext, RunningService};
use rmcp::{ClientHandler, ErrorData, RoleClient, ServiceExt};
use serde_json::{Value, json};

use oa_mcp::{AccessLevel, ActivityLog, Fonts, OaServer, ServerConfig};

/// How the test client answers confirmation requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    /// The client does not support elicitation.
    Unsupported,
    /// The user accepts.
    Accept,
    /// The user declines.
    Decline,
}

#[derive(Clone)]
pub(crate) struct Client {
    answer: Answer,
    asked: Arc<Mutex<Vec<String>>>,
}

impl ClientHandler for Client {
    fn get_info(&self) -> ClientConfig {
        let mut capabilities = ClientCapabilities::default();
        let mut config = ClientConfig::new(
            ClientCapabilities::default(),
            Implementation::new("oa-test-client", "1.0.0"),
        );
        if self.answer != Answer::Unsupported {
            capabilities.elicitation = Some(ElicitationCapability::default());
            // Server to client requests exist up to 2025-11-25.
            config = config.with_protocol_version(ProtocolVersion::V_2025_11_25);
        }
        config.capabilities = capabilities;
        config
    }

    fn create_elicitation(
        &self,
        request: ElicitRequestParams,
        _context: RequestContext<RoleClient>,
    ) -> impl Future<Output = Result<ElicitResult, ErrorData>> + Send + '_ {
        if let ElicitRequestParams::FormElicitationParams { message, .. } = &request {
            self.asked.lock().unwrap().push(message.clone());
        }
        std::future::ready(Ok(match self.answer {
            Answer::Accept => {
                ElicitResult::new(ElicitationAction::Accept).with_content(json!({"confirm": true}))
            }
            _ => ElicitResult::new(ElicitationAction::Decline),
        }))
    }
}

/// Server options of a fixture.
#[derive(Debug, Clone)]
pub(crate) struct Options {
    pub access: AccessLevel,
    /// Start with a project (created in the temporary directory).
    pub bound: bool,
    /// Allow writing to `allowed` besides the project directory.
    pub allow_dir: bool,
    pub answer: Answer,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            access: AccessLevel::ConfirmDestructive,
            bound: true,
            allow_dir: false,
            answer: Answer::Unsupported,
        }
    }
}

pub(crate) struct Fixture {
    pub dir: tempfile::TempDir,
    pub project: PathBuf,
    pub allowed: PathBuf,
    pub client: RunningService<RoleClient, Client>,
    pub asked: Arc<Mutex<Vec<String>>>,
    pub called: Arc<Mutex<BTreeSet<String>>>,
}

pub(crate) async fn start(options: Options) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("project").join("shop.qea");
    std::fs::create_dir_all(project.parent().unwrap()).unwrap();
    let allowed = dir.path().join("allowed");
    std::fs::create_dir_all(&allowed).unwrap();
    let config = ServerConfig {
        project: options.bound.then(|| project.clone()),
        create: true,
        access: options.access,
        allowed_dirs: if options.allow_dir {
            vec![allowed.clone()]
        } else {
            Vec::new()
        },
        fonts: Fonts::Bundled,
    };
    if options.access.is_read_only() && options.bound {
        // A read only server cannot create its project.
        oa_app::Session::create(&project).unwrap();
    }
    let server = OaServer::start(config, ActivityLog::new(false)).unwrap();
    let (client_io, server_io) = tokio::io::duplex(1 << 22);
    tokio::spawn(async move {
        if let Ok(running) = server.serve(server_io).await {
            let _ = running.waiting().await;
        }
    });
    let asked = Arc::new(Mutex::new(Vec::new()));
    let client = Client {
        answer: options.answer,
        asked: asked.clone(),
    }
    .serve(client_io)
    .await
    .unwrap();
    Fixture {
        dir,
        project,
        allowed,
        client,
        asked,
        called: Arc::default(),
    }
}

impl Fixture {
    /// Calls a tool and returns the raw result.
    pub(crate) async fn call(&self, name: &str, args: Value) -> CallToolResult {
        self.called.lock().unwrap().insert(name.to_owned());
        let Value::Object(map) = args else {
            panic!("arguments must be an object");
        };
        self.client
            .call_tool(CallToolRequestParams::new(name.to_owned()).with_arguments(map))
            .await
            .unwrap_or_else(|e| panic!("{name}: protocol error {e}"))
    }

    /// Calls a tool that must succeed and returns its structured result.
    pub(crate) async fn ok(&self, name: &str, args: Value) -> Value {
        let result = self.call(name, args).await;
        assert_eq!(
            result.is_error,
            Some(false),
            "{name} failed: {}",
            text(&result)
        );
        result.structured_content.clone().unwrap_or(Value::Null)
    }

    /// Calls a tool that must fail and returns the error message.
    pub(crate) async fn err(&self, name: &str, args: Value) -> String {
        let result = self.call(name, args).await;
        assert_eq!(
            result.is_error,
            Some(true),
            "{name} succeeded: {}",
            text(&result)
        );
        text(&result)
    }

    /// The counts of `project_info`.
    pub(crate) async fn counts(&self) -> Value {
        self.ok("project_info", json!({})).await["counts"].clone()
    }
}

/// The text content of a result.
pub(crate) fn text(result: &CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|c| c.as_text().map(|t| t.text.clone()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The GUID of the created item with `name` in a change result.
pub(crate) fn created(change: &Value, name: &str) -> String {
    change["created"]
        .as_array()
        .and_then(|items| items.iter().find(|i| i["name"] == name))
        .and_then(|i| i["id"].as_str())
        .unwrap_or_else(|| panic!("{name} not created: {change}"))
        .to_owned()
}
