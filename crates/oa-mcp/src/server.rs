//! The MCP server: the `rmcp` handler over the project host (FR-MCP-001,
//! FR-MCP-008, FR-MCP-010 to FR-MCP-013, FR-MCP-100, FR-MCP-101).
//!
//! The handler is transport independent: the stdio entry point and the
//! Streamable HTTP host serve clones of the same [`OaServer`], which share
//! one project host thread.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, GetPromptRequestParams,
    GetPromptResponse, GetPromptResult, Implementation as McpImplementation, ListPromptsResult,
    ListResourceTemplatesResult, ListResourcesResult, ListToolsResult, PaginatedRequestParams,
    ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult, ServerCapabilities,
    ServerConfig, Tool, ToolAnnotations,
};
use rmcp::service::{ElicitationError, RequestContext};
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::Implementation;
use crate::activity::ActivityLog;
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

/// The MCP server. Cheap to clone; clones share the project host.
#[derive(Clone)]
pub struct OaServer {
    host: HostHandle,
    registry: Arc<Registry>,
    access: AccessLevel,
    activity: ActivityLog,
}

impl OaServer {
    /// Starts the project host for `config` and returns the server.
    ///
    /// # Errors
    ///
    /// Fails when the bound project cannot be opened.
    pub fn start(config: OaConfig, activity: ActivityLog) -> Result<Self, String> {
        let access = config.access;
        Ok(Self {
            host: HostHandle::start(config)?,
            registry: registry(),
            access,
            activity,
        })
    }

    /// The activity log.
    pub fn activity(&self) -> &ActivityLog {
        &self.activity
    }

    /// The project host.
    pub fn host(&self) -> &HostHandle {
        &self.host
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
        self.check(name, &args)?;
        if self.needs_confirmation(name, &args) && !confirmed(&args) {
            return Err(confirm_error());
        }
        self.run(name, args).await
    }

    fn check(&self, name: &str, args: &Value) -> ToolResult<&ToolDef> {
        let tool = self.registry.get(name).ok_or_else(|| {
            ToolError::new(format!(
                "there is no tool named {name}; list the tools to see the available ones"
            ))
        })?;
        if self.access.is_read_only() && tool.effect != Effect::Read {
            return Err(ToolError::new(format!(
                "{name} changes the model, but this server is read only (started with \
                 --read-only); only reading tools are available"
            )));
        }
        if !args.is_object() && !args.is_null() {
            return Err(ToolError::new("arguments must be a JSON object"));
        }
        Ok(tool)
    }

    fn needs_confirmation(&self, name: &str, args: &Value) -> bool {
        self.access == AccessLevel::ConfirmDestructive
            && self.registry.needs_confirmation(name, args)
    }

    async fn run(&self, name: &str, args: Value) -> ToolResult<Output> {
        let registry = self.registry.clone();
        let name = name.to_owned();
        self.host
            .run(move |host| registry.run(host, &name, args))
            .await?
    }

    /// Asks the user through the client, or requires `confirm: true` when
    /// the client cannot ask (FR-MCP-101).
    async fn confirm(
        &self,
        name: &str,
        args: &Value,
        context: &RequestContext<RoleServer>,
    ) -> ToolResult<()> {
        let message = format!(
            "Allow {name} to delete from the model? {}",
            crate::activity::summarize(args)
        );
        match context.peer.elicit::<Confirmation>(message).await {
            Ok(Some(Confirmation { confirm: true })) => Ok(()),
            Ok(_) | Err(ElicitationError::UserDeclined | ElicitationError::UserCancelled) => {
                Err(ToolError::new(
                    "the user declined the deletion; nothing was changed. Do not retry unless \
                     the user asks for it",
                ))
            }
            // The client cannot ask: the explicit argument decides.
            Err(_) if confirmed(args) => Ok(()),
            Err(_) => Err(confirm_error()),
        }
    }
}

fn confirmed(args: &Value) -> bool {
    args.get("confirm").and_then(Value::as_bool) == Some(true)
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
        .with_server_info(McpImplementation::new(me.name, me.version).with_title(me.title))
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
        let args = request.arguments.map_or(Value::Null, Value::Object);
        let outcome = async {
            self.check(&name, &args)?;
            if self.needs_confirmation(&name, &args) {
                self.confirm(&name, &args, &context).await?;
            }
            self.run(&name, args.clone()).await
        }
        .await;
        let error = outcome.as_ref().err().map(ToString::to_string);
        self.activity.record(
            &client_name(&context),
            &name,
            &args,
            started.0,
            started.1.elapsed(),
            error.as_deref(),
        );
        Ok(result(outcome).into())
    }

    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        let cursor = request.and_then(|r| r.cursor);
        let (resources, next) = self
            .host
            .run(move |host| resources::list(host, cursor.as_deref()))
            .await
            .and_then(|r| r)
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
        let contents = self
            .host
            .run(move |host| resources::read(host, &uri))
            .await
            .and_then(|r| r)
            .map_err(|e| McpError::resource_not_found(e.to_string(), None))?;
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
