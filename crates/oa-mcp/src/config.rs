//! Server configuration: the project, the access level and the directories
//! tools may write files to (FR-MCP-100, FR-MCP-102).

use std::path::PathBuf;

/// What MCP clients may do with the project (FR-MCP-100). "Off" is not a
/// level of the server: a host that is off does not start it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AccessLevel {
    /// Every write tool returns an error and the model stays unchanged.
    ReadOnly,
    /// Reads and writes, deletions without confirmation.
    ReadWrite,
    /// Reads and writes; deleting model items needs a confirmation by the
    /// user, through MCP elicitation when the client supports it and
    /// otherwise an explicit `confirm: true` argument (FR-MCP-101). The
    /// default.
    #[default]
    ConfirmDestructive,
}

impl AccessLevel {
    /// The name used on the command line.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ReadOnly => "read-only",
            Self::ReadWrite => "read-write",
            Self::ConfirmDestructive => "confirm-destructive",
        }
    }

    /// `true` when write tools are refused.
    pub const fn is_read_only(self) -> bool {
        matches!(self, Self::ReadOnly)
    }
}

/// Which fonts the renderer uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fonts {
    /// Installed fonts first, then the bundled substitutes (D-06).
    #[default]
    Installed,
    /// Only the bundled fonts: identical output on every machine (tests).
    Bundled,
}

/// The configuration of one server.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServerConfig {
    /// The project file the server is bound to. A bound server opens no
    /// other project file. Without one, `project_open` and `project_create`
    /// may open or create a project inside [`ServerConfig::allowed_dirs`].
    pub project: Option<PathBuf>,
    /// Create the bound project when it does not exist.
    pub create: bool,
    /// Access level.
    pub access: AccessLevel,
    /// Directories, besides the project's own directory, that file writing
    /// tools (`diagram_export`) and an unbound server's project tools may
    /// use (FR-MCP-102).
    pub allowed_dirs: Vec<PathBuf>,
    /// Fonts of the renderer.
    pub fonts: Fonts,
}
