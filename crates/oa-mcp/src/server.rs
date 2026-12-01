//! The MCP server: the `rmcp` handler over the project host (FR-MCP-001,
//! FR-MCP-008, FR-MCP-010 to FR-MCP-013, FR-MCP-100, FR-MCP-101).
//!
//! The handler is transport independent: the stdio entry point and the
//! Streamable HTTP host serve clones of the same [`OaServer`]. Its backend
//! is either a project host (headless, or the desktop application's
//! session thread) or the running application reached over loopback
//! ([`crate::bridge::Remote`], FR-MCP-004).

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Instant, SystemTime};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, GetPromptRequestParams,
    GetPromptResponse, GetPromptResult, Implementation as McpImplementation, ListPromptsResult,
    ListResourceTemplatesResult, ListResourcesResult, ListToolsResult, PaginatedRequestParams,
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, Resource,
    ResourceContents, ServerCapabilities, ServerConfig, Tool, ToolAnnotations,
};
use rmcp::service::{ElicitationError, RequestContext};
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::Implementation;
use crate::activity::ActivityLog;
use crate::bridge::Remote;
use crate::config::{AccessLevel, ServerConfig as OaConfig};
use crate::error::{ToolError, ToolResult};
use crate::host::HostHandle;
use crate::instructions::INSTRUCTIONS;
use crate::tools::{Effect, Output, Registry, ToolDef, registry};
use crate::{prompts, resources};

/// The user's answer to a deletion confirmation.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct Confirmation {
    /// Delete the items.
    pub confirm: bool,
}

rmcp::elicit_safe!(Confirmation);

/// Asks the user to confirm a destructive call in the application
/// (FR-MCP-101, live mode). Resolves to `true` when the user agreed.
pub trait Confirmer: Send + Sync + 'static {
    /// Shows `message` with the client's name and waits for the answer.
    fn confirm(&self, client: &str, message: &str) -> Pin<Box<dyn Future<Output = bool> + Send>>;
}

/// The access level of a hosted server: fixed, or read at every call (the
/// desktop application, whose level is a per-project setting).
pub type AccessSource = Arc<dyn Fn() -> AccessLevel + Send + Sync>;

#[derive(Clone)]
enum Backend {
    /// A project host: headless, or the application's session thread.
    Local {
        host: HostHandle,
        access: AccessSource,
        confirmer: Option<Arc<dyn Confirmer>>,
    },
    /// The running application, reached over loopback.
    Remote(Remote),
}

/// The MCP server. Cheap to clone; clones share the backend.
#[derive(Clone)]
pub struct OaServer {
    backend: Backend,
    registry: Arc<Registry>,
    activity: ActivityLog,
}

impl OaServer {
    /// Starts a headless project host for `config` and returns the server.
    ///
    /// # Errors
    ///
    /// Fails when the bound project cannot be opened.
    pub fn start(config: OaConfig, activity: ActivityLog) -> Result<Self, String> {
        let access = config.access;
        Ok(Self::hosted(
            HostHandle::start(config)?,
            Arc::new(move || access),
            activity,
            None,
        ))
    }

    /// A server over an existing host, such as the desktop application's
    /// session thread, with an optional in-application confirmation of
    /// destructive calls.
    pub fn hosted(
        host: HostHandle,
        access: AccessSource,
        activity: ActivityLog,
        confirmer: Option<Arc<dyn Confirmer>>,
    ) -> Self {
        Self {
            backend: Backend::Local {
                host,
                access,
                confirmer,
            },
            registry: registry(),
            activity,
        }
    }

    /// A server that forwards every call to the running application.
    pub fn remote(remote: Remote, activity: ActivityLog) -> Self {
        Self {
            backend: Backend::Remote(remote),
            registry: registry(),
            activity,
        }
    }

    /// The activity log.
    pub fn activity(&self) -> &ActivityLog {
        &self.activity
    }

    /// The project host, unless the server forwards to the application.
    pub fn host(&self) -> Option<&HostHandle> {
        match &self.backend {
            Backend::Local { host, .. } => Some(host),
            Backend::Remote(_) => None,
        }
    }

    /// The tool definitions as MCP tools.
    pub fn tool_list(&self) -> Vec<Tool> {
        self.registry.tools().iter().map(tool).collect()
    }

    /// Calls a tool without a client connection: no elicitation, so
    /// deletions need `confirm: true` under the confirming access level.
    /// Used by in-process hosts and tests.
    ///
    /// # Errors
    ///
    /// Returns the tool error.
    pub async fn call(&self, name: &str, args: Value) -> ToolResult<Output> {
        self.call_as("", name, args).await
    }

    /// Calls a tool for a client known by name (a forwarded call): checks
    /// access, asks the application's confirmer or requires `confirm:
    /// true` for deletions, runs the tool and records the activity.
    ///
    /// # Errors
    ///
    /// Returns the tool error.
    pub async fn call_as(&self, client: &str, name: &str, args: Value) -> ToolResult<Output> {
        let started = (SystemTime::now(), Instant::now());
        let outcome = async {
            if let Backend::Remote(remote) = &self.backend {
                return remote.call(client, name, args.clone()).await;
            }
            self.check(name, &args)?;
            if self.needs_confirmation(name, &args) {
                match self.confirmer() {
                    Some(confirmer) => self.ask(confirmer, client, name, &args).await?,
                    None if confirmed(&args) => {}
                    None => return Err(confirm_error()),
                }
            }
            self.run(name, args.clone(), None).await
        }
        .await;
        self.record(client, name, &args, started, &outcome);
        outcome
    }

    fn record(
        &self,
        client: &str,
        name: &str,
        args: &Value,
        started: (SystemTime, Instant),
        outcome: &ToolResult<Output>,
    ) {
        let (error, affected) = match outcome {
            Ok(out) => (None, out.affected.clone()),
            Err(e) => (Some(e.to_string()), Vec::new()),
        };
        self.activity.record(crate::activity::Call {
            client,
            tool: name,
            arguments: args,
            started: started.0,
            elapsed: started.1.elapsed(),
            error: error.as_deref(),
            affected,
        });
    }

    fn access(&self) -> AccessLevel {
        match &self.backend {
            Backend::Local { access, .. } => access(),
            Backend::Remote(_) => AccessLevel::ReadWrite,
        }
    }

    fn confirmer(&self) -> Option<&Arc<dyn Confirmer>> {
        match &self.backend {
            Backend::Local { confirmer, .. } => confirmer.as_ref(),
            Backend::Remote(_) => None,
        }
    }

    fn check(&self, name: &str, args: &Value) -> ToolResult<&ToolDef> {
        let tool = self.registry.get(name).ok_or_else(|| {
            ToolError::new(format!(
                "there is no tool named {name}; list the tools to see the available ones"
            ))
        })?;
        // A script may run read only: its writes are refused inside.
        if self.access().is_read_only() && tool.effect != Effect::Read && name != crate::code::RUN {
            return Err(ToolError::new(format!(
                "{name} changes the model, but agents may only read this project (read only \
                 access); only reading tools are available"
            )));
        }
        if !args.is_object() && !args.is_null() {
            return Err(ToolError::new("arguments must be a JSON object"));
        }
        Ok(tool)
    }

    fn needs_confirmation(&self, name: &str, args: &Value) -> bool {
        if self.access() != AccessLevel::ConfirmDestructive {
            return false;
        }
        // A script declares its deletions with `confirm: true`; the user
        // is asked before it runs.
        if name == crate::code::RUN {
            return confirmed(args);
        }
        self.registry.needs_confirmation(name, args)
    }

    async fn run(
        &self,
        name: &str,
        args: Value,
        cancel: Option<Arc<AtomicBool>>,
    ) -> ToolResult<Output> {
        let Backend::Local { host, .. } = &self.backend else {
            return Err(ToolError::new("no local project host"));
        };
        let registry = self.registry.clone();
        let name = name.to_owned();
        host.run(move |host| crate::code::with_cancel(cancel, || registry.run(host, &name, args)))
            .await?
    }

    async fn ask(
        &self,
        confirmer: &Arc<dyn Confirmer>,
        client: &str,
        name: &str,
        args: &Value,
    ) -> ToolResult<()> {
        let message = question(name, args);
        if confirmer.confirm(client, &message).await {
            Ok(())
        } else {
            Err(declined())
        }
    }

    /// Asks the user through the application, else through the client,
    /// else requires `confirm: true` (FR-MCP-101).
    async fn confirm(
        &self,
        name: &str,
        args: &Value,
        context: &RequestContext<RoleServer>,
    ) -> ToolResult<()> {
        if let Some(confirmer) = self.confirmer() {
            return self.ask(confirmer, &client_name(context), name, args).await;
        }
        match context
            .peer
            .elicit::<Confirmation>(question(name, args))
            .await
        {
            Ok(Some(Confirmation { confirm: true })) => Ok(()),
            Ok(_) | Err(ElicitationError::UserDeclined | ElicitationError::UserCancelled) => {
                Err(declined())
            }
            // The client cannot ask: the explicit argument decides.
            Err(_) if confirmed(args) => Ok(()),
            Err(_) => Err(confirm_error()),
        }
    }

    /// The resources, paginated.
    ///
    /// # Errors
    ///
    /// Fails for a bad cursor or an unreachable application.
    pub async fn resources(
        &self,
        cursor: Option<String>,
    ) -> ToolResult<(Vec<Resource>, Option<String>)> {
        match &self.backend {
            Backend::Remote(remote) => remote.resources(cursor).await,
            Backend::Local { host, .. } => {
                host.run(move |host| resources::list(host, cursor.as_deref()))
                    .await?
            }
        }
    }

    /// Reads a resource.
    ///
    /// # Errors
    ///
    /// Fails for an unknown resource or an unreachable application.
    pub async fn resource(&self, uri: String) -> ToolResult<ResourceContents> {
        match &self.backend {
            Backend::Remote(remote) => remote.resource(uri).await,
            Backend::Local { host, .. } => {
                host.run(move |host| resources::read(host, &uri)).await?
            }
        }
    }
}

fn question(name: &str, args: &Value) -> String {
    if name == crate::code::RUN {
        return "Allow the agent's script to delete from the model? Everything it does is one \
                undo step."
            .to_owned();
    }
    let what = match (
        args.get("item").and_then(Value::as_str),
        args.get("features").and_then(Value::as_array),
        args.get("operations").and_then(Value::as_array),
    ) {
        (Some(item), _, _) => item.to_owned(),
        (_, Some(features), _) => {
            format!("{} attributes, operations or parameters", features.len())
        }
        (_, _, Some(ops)) => format!("items in a batch of {} changes", ops.len()),
        _ => "items".to_owned(),
    };
    let kind = match name {
        "package_delete" => "the package ",
        "element_delete" => "the element ",
        "connector_delete" => "the connector ",
        "diagram_delete" => "the diagram ",
        _ => "",
    };
    format!(
        "Allow the agent to delete {kind}{what}? ({})",
        name.replace('_', " ")
    )
}

fn confirmed(args: &Value) -> bool {
    args.get("confirm").and_then(Value::as_bool) == Some(true)
}

fn declined() -> ToolError {
    ToolError::new(
        "the user declined the deletion; nothing was changed. Do not retry unless the user \
         asks for it",
    )
}

fn confirm_error() -> ToolError {
    ToolError::new(
        "this call deletes model items and needs the user's confirmation. Ask the user, and \
         only if they agree call again with \"confirm\": true",
    )
}

fn tool(def: &ToolDef) -> Tool {
    let annotations = ToolAnnotations::with_title(def.title)
        .read_only(def.effect == Effect::Read)
        .destructive(def.effect == Effect::Destructive)
        .idempotent(def.idempotent)
        .open_world(false);
    let mut t = Tool::new(def.name, def.description.clone(), def.input_schema.clone());
    t.title = Some(def.title.to_owned());
    t.output_schema = Some(Arc::new(def.output_schema.clone()));
    t.annotations = Some(annotations);
    t
}

fn result(output: ToolResult<Output>) -> CallToolResult {
    match output {
        Ok(out) => {
            let mut r = CallToolResult::structured(out.structured);
            r.content.extend(out.extra);
            r
        }
        Err(e) => CallToolResult::error(vec![ContentBlock::text(e.to_string())]),
    }
}

fn client_name(context: &RequestContext<RoleServer>) -> String {
    context
        .peer
        .peer_info()
        .map_or_else(String::new, |i| i.client_info.name.clone())
}

impl ServerHandler for OaServer {
    fn get_info(&self) -> ServerConfig {
        let me = Implementation::current();
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_prompts()
                .enable_resources()
                .enable_tools()
                .build(),
        )
        .with_server_info(
            McpImplementation::new(me.name, me.version)
                .with_title(me.title)
                .with_description(
                    "Build and inspect UML models and diagrams in Open Architect projects.",
                ),
        )
        .with_instructions(INSTRUCTIONS)
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, McpError>> + Send + '_ {
        std::future::ready(Ok(ListToolsResult::with_all_items(self.tool_list())))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let started = (SystemTime::now(), Instant::now());
        let name = request.name.to_string();
        // An unknown tool is a protocol error (-32602), not a tool result.
        if self.registry.get(&name).is_none() {
            return Err(McpError::invalid_params(
                format!("there is no tool named {name}; list the tools to see the available ones"),
                Some(serde_json::json!({ "tool": name })),
            ));
        }
        let args = request.arguments.map_or(Value::Null, Value::Object);
        let client = client_name(&context);
        let outcome = async {
            if let Backend::Remote(remote) = &self.backend {
                return remote.call(&client, &name, args.clone()).await;
            }
            self.check(&name, &args)?;
            if self.needs_confirmation(&name, &args) {
                self.confirm(&name, &args, &context).await?;
            }
            let flag = Arc::new(AtomicBool::new(false));
            let watch = {
                let (flag, ct) = (flag.clone(), context.ct.clone());
                tokio::spawn(async move {
                    ct.cancelled().await;
                    flag.store(true, Ordering::Relaxed);
                })
            };
            let result = self.run(&name, args.clone(), Some(flag)).await;
            watch.abort();
            result
        }
        .await;
        self.record(&client, &name, &args, started, &outcome);
        Ok(result(outcome).into())
    }

    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        let cursor = request.and_then(|r| r.cursor);
        let (resources, next) = self
            .resources(cursor)
            .await
            .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
        let mut list = ListResourcesResult::with_all_items(resources);
        list.next_cursor = next;
        Ok(list)
    }

    fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListResourceTemplatesResult, McpError>> + Send + '_ {
        std::future::ready(Ok(ListResourceTemplatesResult::with_all_items(
            resources::templates(),
        )))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        let uri = request.uri;
        let contents = self.resource(uri.clone()).await.map_err(|e| {
            McpError::resource_not_found(e.to_string(), Some(serde_json::json!({ "uri": uri })))
        })?;
        Ok(ReadResourceResult::new(vec![contents]).into())
    }

    fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListPromptsResult, McpError>> + Send + '_ {
        std::future::ready(Ok(ListPromptsResult::with_all_items(prompts::list())))
    }

    fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<GetPromptResponse, McpError>> + Send + '_ {
        let arguments: BTreeMap<String, String> = request
            .arguments
            .unwrap_or_default()
            .into_iter()
            .map(|(k, v)| {
                let text = v.as_str().map_or_else(|| v.to_string(), str::to_owned);
                (k, text)
            })
            .collect();
        std::future::ready(
            prompts::get(&request.name, &arguments)
                .map(|(description, messages)| {
                    GetPromptResult::new(messages)
                        .with_description(description)
                        .into()
                })
                .map_err(|e| McpError::invalid_params(e.to_string(), None)),
        )
    }
}
