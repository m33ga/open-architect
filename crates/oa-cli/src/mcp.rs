//! `open-architect mcp` (FR-MCP-002, FR-MCP-005) and `open-architect
//! connect-claude` (FR-MCP-014).

use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};

use oa_mcp::connect::{self, Launch, SERVER_NAME};
use oa_mcp::{AccessLevel, Fonts, ServerConfig};

use crate::export::FontChoice;

/// Access levels on the command line (FR-MCP-100).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum AccessChoice {
    /// Every write tool returns an error.
    ReadOnly,
    /// Reads and writes, deletions without confirmation.
    ReadWrite,
    /// Reads and writes; deletions need the user's confirmation (default).
    ConfirmDestructive,
}

/// Arguments of `open-architect mcp`.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub struct McpArgs {
    /// Project file to serve (`.qea` or `.qeax`). The server is bound to it
    /// and opens no other project. Without a project, `project_open` and
    /// `project_create` work inside the `--allow-dir` directories.
    #[arg(value_name = "PROJECT")]
    pub project: Option<PathBuf>,
    /// The project file, as an option (same as the positional argument).
    #[arg(long = "project", value_name = "PROJECT", conflicts_with = "project")]
    pub project_option: Option<PathBuf>,
    /// Create the project file when it does not exist.
    #[arg(long)]
    pub create: bool,
    /// Refuse every change; the same as `--access read-only`.
    #[arg(long, conflicts_with = "access")]
    pub read_only: bool,
    /// What clients may do.
    #[arg(long, value_enum)]
    pub access: Option<AccessChoice>,
    /// A directory, besides the project's own, that tools may write files
    /// to (diagram exports) and, without a project, open projects in.
    /// Repeatable.
    #[arg(long = "allow-dir", value_name = "DIR")]
    pub allow_dirs: Vec<PathBuf>,
    /// Fonts for rendering.
    #[arg(long, value_enum, default_value_t)]
    pub fonts: FontChoice,
}

impl McpArgs {
    /// The server configuration.
    ///
    /// # Errors
    ///
    /// Fails for an allowed directory that does not exist.
    pub fn config(&self) -> Result<ServerConfig, String> {
        let access = match (self.read_only, self.access) {
            (true, _) | (_, Some(AccessChoice::ReadOnly)) => AccessLevel::ReadOnly,
            (_, Some(AccessChoice::ReadWrite)) => AccessLevel::ReadWrite,
            (_, Some(AccessChoice::ConfirmDestructive) | None) => AccessLevel::ConfirmDestructive,
        };
        let project = self
            .project
            .clone()
            .or_else(|| self.project_option.clone())
            .map(|p| absolute(&p));
        if self.create && project.is_none() {
            return Err("--create needs a project file".to_owned());
        }
        let mut allowed_dirs = Vec::new();
        for dir in &self.allow_dirs {
            if !dir.is_dir() {
                return Err(format!(
                    "--allow-dir {}: not an existing directory",
                    dir.display()
                ));
            }
            allowed_dirs.push(absolute(dir));
        }
        Ok(ServerConfig {
            project,
            create: self.create,
            access,
            allowed_dirs,
            fonts: match self.fonts {
                FontChoice::Installed => Fonts::Installed,
                FontChoice::Bundled => Fonts::Bundled,
            },
        })
    }
}

/// An absolute path without resolving links, and without the `\\?\`
/// prefix Windows adds to canonical paths, which other programs reject.
pub fn absolute(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
    let text = absolute.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => absolute,
    }
}

/// Runs the stdio server until the client disconnects. Standard output
/// carries only MCP messages; diagnostics go to standard error.
///
/// # Errors
///
/// Fails when the configuration is invalid, the project cannot be opened
/// or the transport fails.
pub fn run_mcp(args: &McpArgs) -> Result<(), String> {
    let config = args.config()?;
    match &config.project {
        Some(p) => eprintln!(
            "open-architect: MCP server for {} ({} access)",
            p.display(),
            config.access.name()
        ),
        None => eprintln!(
            "open-architect: MCP server without a project ({} access)",
            config.access.name()
        ),
    }
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("cannot start the async runtime: {e}"))?;
    runtime.block_on(oa_mcp::serve_stdio(config))
}

/// Which Claude client to configure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum ClientChoice {
    /// Claude Desktop (`claude_desktop_config.json`).
    Desktop,
    /// Claude Code (`claude mcp add`, `.mcp.json`).
    Code,
    /// Both (print only).
    #[default]
    All,
}

/// Claude Code configuration scopes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum ScopeChoice {
    /// Only you, in the current project.
    Local,
    /// You, in every project.
    #[default]
    User,
    /// Everyone working on the current project (`.mcp.json`).
    Project,
}

impl ScopeChoice {
    const fn name(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::User => "user",
            Self::Project => "project",
        }
    }
}

/// Arguments of `open-architect connect-claude`.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub struct ConnectArgs {
    /// The project file Claude will work on.
    #[arg(value_name = "PROJECT")]
    pub project: PathBuf,
    /// The client to configure.
    #[arg(long, value_enum, default_value_t)]
    pub client: ClientChoice,
    /// Merge the entry into the configuration file (Claude Desktop's, or
    /// `.mcp.json` for Claude Code) after backing it up. Without this flag
    /// nothing is written.
    #[arg(long)]
    pub install: bool,
    /// The configuration file to merge into; Claude Desktop's own file, or
    /// `./.mcp.json` for Claude Code, by default.
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,
    /// Claude Code scope of the printed `claude mcp add` command.
    #[arg(long, value_enum, default_value_t)]
    pub scope: ScopeChoice,
    /// Server name in the configuration.
    #[arg(long, default_value = SERVER_NAME)]
    pub name: String,
    /// Configure the server read only.
    #[arg(long)]
    pub read_only: bool,
    /// The `open-architect` executable to start; this executable by
    /// default.
    #[arg(long, value_name = "FILE")]
    pub executable: Option<PathBuf>,
}

/// Merges the entry into the chosen client's configuration file.
fn install(args: &ConnectArgs, launch: &Launch, out: &mut dyn Write) -> Result<(), String> {
    let io = |e: std::io::Error| format!("cannot write the output: {e}");
    let (path, entry, label) = match args.client {
        ClientChoice::All => {
            return Err(
                "--install needs --client desktop or --client code: say which file to \
                 change"
                    .to_owned(),
            );
        }
        ClientChoice::Desktop => (
            args.config
                .clone()
                .or_else(connect::claude_desktop_config_path)
                .ok_or("cannot locate the Claude Desktop configuration; pass --config")?,
            launch.entry(),
            "Claude Desktop",
        ),
        ClientChoice::Code => (
            args.config
                .clone()
                .unwrap_or_else(|| PathBuf::from(".mcp.json")),
            launch.claude_code_project_file(&args.name)["mcpServers"][&args.name].clone(),
            "Claude Code",
        ),
    };
    let done = connect::install(&path, &args.name, &entry)?;
    let mut text = String::new();
    if done.changed {
        let _ = writeln!(
            text,
            "{} {} in {}",
            if done.replaced { "updated" } else { "added" },
            args.name,
            done.path.display()
        );
        if let Some(backup) = &done.backup {
            let _ = writeln!(text, "previous file kept as {}", backup.display());
        }
        let _ = writeln!(text, "restart {label} to load the server");
    } else {
        let _ = writeln!(
            text,
            "{} already has this {} entry; nothing changed",
            done.path.display(),
            args.name
        );
    }
    out.write_all(text.as_bytes()).map_err(io)
}

/// Prints, and with `--install` writes, the client configuration.
///
/// # Errors
///
/// Fails when `--install` is used with `--client all`, or the
/// configuration file cannot be read, backed up or written.
pub fn run_connect(args: &ConnectArgs, out: &mut dyn Write) -> Result<(), String> {
    let executable = match &args.executable {
        Some(e) => absolute(e),
        None => std::env::current_exe()
            .map(|e| absolute(&e))
            .map_err(|e| format!("cannot find this executable: {e}"))?,
    };
    let project = absolute(&args.project);
    let extra: Vec<String> = if args.read_only {
        vec!["--read-only".to_owned()]
    } else {
        Vec::new()
    };
    let launch = Launch::mcp(executable, &project, &extra);
    let io = |e: std::io::Error| format!("cannot write the output: {e}");
    if args.install {
        return install(args, &launch, out);
    }
    let mut text = String::new();
    let pretty = |v: &serde_json::Value| serde_json::to_string_pretty(v).unwrap_or_default();
    if matches!(args.client, ClientChoice::Desktop | ClientChoice::All) {
        let file = args
            .config
            .clone()
            .or_else(connect::claude_desktop_config_path)
            .map_or_else(
                || "claude_desktop_config.json".to_owned(),
                |p| p.display().to_string(),
            );
        let mut servers = serde_json::Map::new();
        servers.insert(args.name.clone(), launch.entry());
        let _ = writeln!(text, "Claude Desktop: add to \"mcpServers\" in {file}");
        let _ = writeln!(
            text,
            "{}\n",
            pretty(&serde_json::json!({ "mcpServers": servers }))
        );
        let _ = writeln!(
            text,
            "  or run: open-architect connect-claude {} --client desktop --install\n",
            connect::quote(&project.display().to_string())
        );
    }
    if matches!(args.client, ClientChoice::Code | ClientChoice::All) {
        let _ = writeln!(text, "Claude Code: run");
        let _ = writeln!(
            text,
            "{}\n",
            launch.claude_code_command(&args.name, args.scope.name())
        );
        let _ = writeln!(
            text,
            "  or put this in .mcp.json at the root of your project:"
        );
        let _ = writeln!(
            text,
            "{}",
            pretty(&launch.claude_code_project_file(&args.name))
        );
    }
    out.write_all(text.as_bytes()).map_err(io)
}
