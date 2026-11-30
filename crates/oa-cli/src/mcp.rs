//! `open-architect mcp` (FR-MCP-002, FR-MCP-005) and `open-architect connect`
//! (FR-MCP-014).

use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};

use oa_mcp::connect::{self, Client, Launch, SERVER_NAME, Scope};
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

/// Which client `connect` configures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ClientChoice {
    /// Claude Code (`claude mcp add`, `.mcp.json`).
    ClaudeCode,
    /// Claude Desktop (`claude_desktop_config.json`).
    ClaudeDesktop,
    /// Cursor (`~/.cursor/mcp.json`, `.cursor/mcp.json`).
    Cursor,
    /// VS Code (`mcp.json` in the user profile, `.vscode/mcp.json`).
    Vscode,
    /// OpenAI Codex CLI (`~/.codex/config.toml`, `.codex/config.toml`).
    Codex,
    /// Google Gemini CLI (`~/.gemini/settings.json`, `.gemini/settings.json`).
    Gemini,
    /// Every client (print only).
    All,
}

impl ClientChoice {
    fn clients(self) -> Vec<Client> {
        let one = match self {
            Self::ClaudeCode => Client::ClaudeCode,
            Self::ClaudeDesktop => Client::ClaudeDesktop,
            Self::Cursor => Client::Cursor,
            Self::Vscode => Client::VsCode,
            Self::Codex => Client::Codex,
            Self::Gemini => Client::Gemini,
            Self::All => return Client::ALL.to_vec(),
        };
        vec![one]
    }
}

/// Configuration scopes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum ScopeChoice {
    /// You, in every project (the client's user configuration).
    #[default]
    User,
    /// Everyone working in the project directory (a file in it, such as
    /// `.mcp.json`, that can be checked in).
    Project,
}

impl ScopeChoice {
    const fn scope(self) -> Scope {
        match self {
            Self::User => Scope::User,
            Self::Project => Scope::Project,
        }
    }
}

/// Arguments of `open-architect connect`.
#[derive(Debug, Clone, PartialEq, Eq, Args)]
pub struct ConnectArgs {
    /// The client to configure.
    #[arg(value_enum, value_name = "CLIENT")]
    pub client: ClientChoice,
    /// The project file the agent works on. Without it, the agent works on
    /// whichever project the desktop application has open (`mcp --app`).
    #[arg(value_name = "PROJECT")]
    pub project: Option<PathBuf>,
    /// Where the configuration applies.
    #[arg(long, value_enum, default_value_t)]
    pub scope: ScopeChoice,
    /// Write the entry into the client's configuration after backing the
    /// file up (Claude Code's user scope runs `claude mcp add-json`).
    /// Without this flag nothing is written.
    #[arg(long)]
    pub install: bool,
    /// The configuration file to merge into instead of the client's own.
    #[arg(long, value_name = "FILE")]
    pub config: Option<PathBuf>,
    /// The project directory of `--scope project`; the current directory
    /// by default.
    #[arg(long, value_name = "DIR")]
    pub dir: Option<PathBuf>,
    /// Server name in the configuration.
    #[arg(long, default_value = SERVER_NAME)]
    pub name: String,
    /// Configure the server read only.
    #[arg(long)]
    pub read_only: bool,
    /// The executable to start; this executable by default.
    #[arg(long, value_name = "FILE")]
    pub executable: Option<PathBuf>,
}

/// Writes the entry into one client's configuration.
fn install(
    args: &ConnectArgs,
    client: Client,
    launch: &Launch,
    project_dir: &Path,
) -> Result<String, String> {
    let scope = args.scope.scope();
    let mut text = String::new();
    let path = match &args.config {
        Some(file) => absolute(file),
        None if client == Client::ClaudeCode && scope == Scope::User => {
            let said = connect::install_claude_code_user(launch, &args.name)?;
            let _ = writeln!(text, "{said}");
            let _ = writeln!(text, "{}", client.reload_hint());
            return Ok(text);
        }
        None => client
            .config_path(scope, project_dir, &connect::process_env)
            .ok_or_else(|| {
                format!(
                    "{} has no {} configuration file Open Architect can find; pass --config \
                     FILE or follow the printed instructions",
                    client.label(),
                    scope.name()
                )
            })?,
    };
    let done = connect::install(&path, client.format(), &args.name, &launch.entry(client))?;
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
    } else {
        let _ = writeln!(
            text,
            "{} already has this {} entry; nothing changed",
            done.path.display(),
            args.name
        );
    }
    let _ = writeln!(text, "{}", client.reload_hint());
    Ok(text)
}

fn describe(text: &mut String, args: &ConnectArgs, client: Client, launch: &Launch, dir: &Path) {
    let scope = args.scope.scope();
    let how = connect::instructions(
        client,
        scope,
        launch,
        &args.name,
        dir,
        &connect::process_env,
    );
    let _ = writeln!(text, "== {} ({} scope)", client.label(), scope.name());
    if how.command.is_none() && how.snippet.is_none() {
        let other = match scope {
            Scope::User => "project",
            Scope::Project => "user",
        };
        let _ = writeln!(
            text,
            "{} has no {} configuration; use --scope {other}\n",
            client.label(),
            scope.name()
        );
        return;
    }
    if let Some(command) = &how.command {
        let _ = writeln!(text, "Run:\n  {command}\n");
    }
    if let Some(snippet) = &how.snippet {
        let target = args.config.clone().or(how.file).map_or_else(
            || "the client's configuration file".to_owned(),
            |f| f.display().to_string(),
        );
        let or = if how.command.is_some() { "Or add" } else { "Add" };
        let _ = writeln!(text, "{or} to {target}:\n{snippet}");
    }
    let project = args.project.as_ref().map_or_else(String::new, |p| {
        format!(" {}", connect::quote(&absolute(p).display().to_string()))
    });
    let _ = writeln!(
        text,
        "Or let Open Architect do it: open-architect connect {}{project} --scope {} --install\n",
        client.id(),
        scope.name()
    );
}

/// Prints, and with `--install` writes, the client configuration
/// (FR-MCP-014).
///
/// # Errors
///
/// Fails when `--install` is used with `all`, or the configuration cannot
/// be read, backed up or written.
pub fn run_connect(args: &ConnectArgs, out: &mut dyn Write) -> Result<(), String> {
    let executable = match &args.executable {
        Some(e) => absolute(e),
        None => std::env::current_exe()
            .map(|e| absolute(&e))
            .map_err(|e| format!("cannot find this executable: {e}"))?,
    };
    let extra: Vec<String> = if args.read_only {
        vec!["--read-only".to_owned()]
    } else {
        Vec::new()
    };
    let launch = match &args.project {
        Some(project) => Launch::mcp(executable, &absolute(project), &extra),
        None => Launch::app(executable, &extra),
    };
    let dir = absolute(args.dir.as_deref().unwrap_or_else(|| Path::new(".")));
    let clients = args.client.clients();
    let text = if args.install {
        let [client] = clients.as_slice() else {
            return Err("--install needs one client: say which configuration to change".to_owned());
        };
        install(args, *client, &launch, &dir)?
    } else {
        let mut text = String::new();
        for client in clients {
            describe(&mut text, args, client, &launch, &dir);
        }
        text
    };
    out.write_all(text.as_bytes())
        .map_err(|e| format!("cannot write the output: {e}"))
}
