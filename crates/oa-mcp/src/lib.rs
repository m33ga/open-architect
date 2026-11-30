//! Model Context Protocol server of Open Architect (SRS chapter 12).
//!
//! Decision D-09: the server is built on the official `rmcp` SDK and maps
//! MCP tools one to one onto `oa-app` commands and queries (D-04); it holds
//! no model logic. See `docs/decisions/0004-mcp-server.md` and
//! `docs/mcp.md`.
//!
//! - [`OaServer`]: the transport independent server: tools, resources,
//!   prompts, instructions, access levels and confirmations. It runs every
//!   call on one project host thread ([`host`]), which serialises writes.
//! - [`launch`]: `open-architect mcp`, the stdio entry point (FR-MCP-002),
//!   headless or forwarding to the desktop application (FR-MCP-004,
//!   [`bridge`]). Only protocol messages go to standard output; the
//!   activity log goes to standard error.
//! - [`code`]: code mode, a sandboxed script API over the same tools
//!   (decision 0009).
//! - [`http`]: the Streamable HTTP transport the desktop application hosts
//!   on loopback (FR-MCP-003, FR-MCP-006, FR-MCP-007).
//! - [`connect`]: the configuration of Claude Code, Claude Desktop, Cursor,
//!   VS Code, Codex CLI and Gemini CLI (FR-MCP-014).
//! - [`eval`]: the evaluation suite tasks and scorer (FR-MCP-092).
//!
//! Layering: depends on `oa-app` and the crates below it. It is a front end
//! adapter and must not be a dependency of any core crate.

mod activity;
pub mod bridge;
pub mod code;
pub mod config;
pub mod connect;
mod error;
pub mod eval;
pub mod host;
pub mod http;
mod instructions;
pub mod launch;
mod paging;
mod prompts;
mod resources;
mod server;
pub mod tools;
mod views;

pub use activity::{Activity, ActivityLog};
pub use config::{AccessLevel, Fonts, ServerConfig};
pub use error::{ToolError, ToolResult};
pub use instructions::INSTRUCTIONS;
pub use paging::{DEFAULT_LIMIT, MAX_LIMIT};
pub use server::{AccessSource, Confirmation, Confirmer, OaServer};

/// Name and version announced to MCP clients (FR-MCP-010).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Implementation {
    /// Machine readable server name.
    pub name: &'static str,
    /// Human readable title.
    pub title: &'static str,
    /// Server version, equal to the application version.
    pub version: &'static str,
}

impl Implementation {
    /// Returns the identity of this server build.
    pub const fn current() -> Self {
        let app = oa_app::AppInfo::current();
        Self {
            name: "open-architect",
            title: app.name,
            version: app.version,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Implementation;

    #[test]
    fn identity_matches_the_application() {
        let server = Implementation::current();
        let app = oa_app::AppInfo::current();
        assert_eq!(server.name, "open-architect");
        assert_eq!(server.title, app.name);
        assert_eq!(server.version, app.version);
    }
}
