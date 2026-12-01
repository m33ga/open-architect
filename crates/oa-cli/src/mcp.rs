//! `open-architect mcp` (FR-MCP-002, FR-MCP-005) and `open-architect connect`
//! (FR-MCP-014).

use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};

use oa_mcp::connect::{self, Client, Launch, SERVER_NAME, Scope};
pub use oa_mcp::launch::{AccessChoice, McpArgs, absolute};

/// Runs the stdio server until the client disconnects; see
/// [`oa_mcp::launch`]. Standard output carries only MCP messages;
/// diagnostics go to standard error.
///
/// # Errors
///
/// Fails when the configuration is invalid, the project cannot be opened
/// or the transport fails.
pub fn run_mcp(args: &McpArgs) -> Result<(), String> {
    oa_mcp::launch::run(args)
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
    /// Codex CLI (`~/.codex/config.toml`, `.codex/config.toml`).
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
        let or = if how.command.is_some() {
            "Or add"
        } else {
            "Add"
        };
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
    let mut extra: Vec<String> = Vec::new();
    if args.read_only {
        extra.push("--read-only".to_owned());
    }
    // A project that does not exist yet is created by the agent's first
    // start, instead of the server failing to start.
    if args.project.as_ref().is_some_and(|p| !p.exists()) && !args.read_only {
        extra.push("--create".to_owned());
    }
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
