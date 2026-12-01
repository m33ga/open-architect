//! Connecting MCP clients (FR-MCP-014): the server entry each client
//! expects in its own configuration format, the command line that adds it,
//! and a careful merge into an existing configuration file.
//!
//! Supported clients and formats (sources in
//! `docs/research/mcp-standards.md`, section 7):
//!
//! | Client | User file | Project file | Format |
//! |--------|-----------|--------------|--------|
//! | Claude Code | (through `claude mcp add`) | `.mcp.json` | JSON `mcpServers` |
//! | Claude Desktop | `claude_desktop_config.json` | - | JSON `mcpServers` |
//! | Cursor | `~/.cursor/mcp.json` | `.cursor/mcp.json` | JSON `mcpServers` |
//! | VS Code | `<profile>/mcp.json` | `.vscode/mcp.json` | JSON `servers` |
//! | Codex CLI | `~/.codex/config.toml` | `.codex/config.toml` | TOML `mcp_servers` |
//! | Gemini CLI | `~/.gemini/settings.json` | `.gemini/settings.json` | JSON `mcpServers` |
//!
//! Every entry starts `open-architect mcp ...` over stdio. The stdio
//! process forwards to the desktop application when the application has the
//! project open, so no configuration ever contains a secret.
//!
//! The merge keeps every other entry and key (and, for TOML, comments and
//! formatting), refuses to touch a file it cannot parse, and copies the
//! previous file to a backup before replacing it. Nothing is written
//! unless the caller asks for it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

/// The server name used in client configurations.
pub const SERVER_NAME: &str = "open-architect";

/// An MCP client Open Architect can configure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Client {
    /// Claude Desktop.
    ClaudeDesktop,
    /// Claude Code.
    ClaudeCode,
    /// Cursor.
    Cursor,
    /// Visual Studio Code (GitHub Copilot agent mode).
    VsCode,
    /// Codex CLI (by `OpenAI`).
    Codex,
    /// Google Gemini CLI.
    Gemini,
}

/// Where a configuration applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scope {
    /// Every project of the user.
    #[default]
    User,
    /// One project directory (a file checked into the repository).
    Project,
}

impl Scope {
    /// The name on the command line.
    pub const fn name(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Project => "project",
        }
    }
}

/// The file format of a client configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// A JSON object with the servers under this key.
    Json {
        /// The key of the server map (`mcpServers` or `servers`).
        key: &'static str,
    },
    /// Codex's TOML with `[mcp_servers.<name>]` tables.
    Toml,
}

/// Reads an environment variable; injectable so tests never look at the
/// real configuration directories.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<OsString>;

/// The real environment.
pub fn process_env(name: &str) -> Option<OsString> {
    std::env::var_os(name)
}

fn home(env: Env<'_>) -> Option<PathBuf> {
    env("HOME")
        .or_else(|| env("USERPROFILE"))
        .filter(|h| !h.is_empty())
        .map(PathBuf::from)
}

impl Client {
    /// Every client, in the order they are listed.
    pub const ALL: [Self; 6] = [
        Self::ClaudeCode,
        Self::ClaudeDesktop,
        Self::Cursor,
        Self::VsCode,
        Self::Codex,
        Self::Gemini,
    ];

    /// The identifier on the command line (`claude-code`, ...).
    pub const fn id(self) -> &'static str {
        match self {
            Self::ClaudeDesktop => "claude-desktop",
            Self::ClaudeCode => "claude-code",
            Self::Cursor => "cursor",
            Self::VsCode => "vscode",
            Self::Codex => "codex",
            Self::Gemini => "gemini",
        }
    }

    /// The product name.
    pub const fn label(self) -> &'static str {
        match self {
            Self::ClaudeDesktop => "Claude Desktop",
            Self::ClaudeCode => "Claude Code",
            Self::Cursor => "Cursor",
            Self::VsCode => "VS Code",
            Self::Codex => "Codex CLI",
            Self::Gemini => "Gemini CLI",
        }
    }

    /// The client with this identifier.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.id() == id)
    }

    /// The configuration format.
    pub const fn format(self) -> Format {
        match self {
            Self::VsCode => Format::Json { key: "servers" },
            Self::Codex => Format::Toml,
            _ => Format::Json { key: "mcpServers" },
        }
    }

    /// Whether the client reads a configuration of this scope from a file
    /// Open Architect may edit. Claude Code keeps its user configuration
    /// in a file it owns, so its user scope goes through `claude mcp add`;
    /// Claude Desktop has no project configuration.
    pub const fn has_file(self, scope: Scope) -> bool {
        !matches!(
            (self, scope),
            (Self::ClaudeCode, Scope::User) | (Self::ClaudeDesktop, Scope::Project)
        )
    }

    /// The configuration file of `scope`. `project` is the project
    /// directory (the working directory of the agent); `env` reads the
    /// environment. `None` when the client has no file for the scope or the
    /// directory cannot be determined.
    pub fn config_path(self, scope: Scope, project: &Path, env: Env<'_>) -> Option<PathBuf> {
        if !self.has_file(scope) {
            return None;
        }
        if scope == Scope::Project {
            return match self {
                Self::ClaudeCode => Some(project.join(".mcp.json")),
                Self::Cursor => Some(project.join(".cursor").join("mcp.json")),
                Self::VsCode => Some(project.join(".vscode").join("mcp.json")),
                Self::Codex => Some(project.join(".codex").join("config.toml")),
                Self::Gemini => Some(project.join(".gemini").join("settings.json")),
                Self::ClaudeDesktop => None,
            };
        }
        match self {
            Self::ClaudeDesktop => {
                let file = "claude_desktop_config.json";
                if cfg!(windows) {
                    env("APPDATA").map(|d| PathBuf::from(d).join("Claude").join(file))
                } else if cfg!(target_os = "macos") {
                    home(env).map(|h| h.join("Library/Application Support/Claude").join(file))
                } else {
                    home(env).map(|h| h.join(".config/Claude").join(file))
                }
            }
            Self::Cursor => home(env).map(|h| h.join(".cursor").join("mcp.json")),
            Self::VsCode => {
                if cfg!(windows) {
                    env("APPDATA").map(|d| PathBuf::from(d).join("Code/User/mcp.json"))
                } else if cfg!(target_os = "macos") {
                    home(env).map(|h| h.join("Library/Application Support/Code/User/mcp.json"))
                } else {
                    home(env).map(|h| h.join(".config/Code/User/mcp.json"))
                }
            }
            Self::Codex => env("CODEX_HOME")
                .filter(|d| !d.is_empty())
                .map(PathBuf::from)
                .or_else(|| home(env).map(|h| h.join(".codex")))
                .map(|d| d.join("config.toml")),
            Self::Gemini => home(env).map(|h| h.join(".gemini").join("settings.json")),
            Self::ClaudeCode => None,
        }
    }

    /// How to load the change once the file is written.
    pub const fn reload_hint(self) -> &'static str {
        match self {
            Self::ClaudeDesktop => "Quit and restart Claude Desktop to load the server.",
            Self::ClaudeCode => {
                "Start Claude Code in that directory and approve the server when asked; /mcp lists it."
            }
            Self::Cursor => "Cursor picks the change up; enable the server under Settings, MCP.",
            Self::VsCode => {
                "VS Code picks the change up; start the server from the Start action in the file."
            }
            Self::Codex => "Start a new Codex session; `codex mcp list` shows the server.",
            Self::Gemini => "Start a new Gemini CLI session; /mcp lists the server.",
        }
    }
}

/// What the client starts: the executable and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    /// Absolute path of the executable that runs `mcp`.
    pub command: PathBuf,
    /// Arguments after the executable.
    pub args: Vec<String>,
}

impl Launch {
    /// `<command> mcp <project> [extra...]`.
    pub fn mcp(command: PathBuf, project: &Path, extra: &[String]) -> Self {
        let mut args = vec!["mcp".to_owned(), project.display().to_string()];
        args.extend(extra.iter().cloned());
        Self { command, args }
    }

    /// `<command> mcp --app [extra...]`: whichever project the desktop
    /// application has open.
    pub fn app(command: PathBuf, extra: &[String]) -> Self {
        let mut args = vec!["mcp".to_owned(), "--app".to_owned()];
        args.extend(extra.iter().cloned());
        Self { command, args }
    }

    fn command_text(&self) -> String {
        self.command.display().to_string()
    }

    /// The server entry of `client`'s configuration file, as JSON (the
    /// TOML entry of Codex has the same keys).
    pub fn entry(&self, client: Client) -> Value {
        match client {
            Client::ClaudeDesktop | Client::Gemini | Client::Codex => json!({
                "command": self.command_text(),
                "args": self.args,
            }),
            Client::ClaudeCode | Client::Cursor | Client::VsCode => json!({
                "type": "stdio",
                "command": self.command_text(),
                "args": self.args,
            }),
        }
    }

    /// A configuration file with only this server, in the client's format.
    pub fn file_text(&self, client: Client, name: &str) -> String {
        merge(client.format(), "", name, &self.entry(client))
            .map_or_else(|_| String::new(), |m| m.text)
    }

    /// The client's own command line that adds this server, quoted for
    /// the shell of this platform; `None` for a client without one.
    pub fn command_line(&self, client: Client, name: &str, scope: Scope) -> Option<String> {
        let mut words: Vec<String> = match (client, scope) {
            (Client::ClaudeCode, _) => {
                ["claude", "mcp", "add", "--scope", scope.name(), name, "--"]
                    .map(str::to_owned)
                    .to_vec()
            }
            (Client::Codex, Scope::User) => ["codex", "mcp", "add", name, "--"]
                .map(str::to_owned)
                .to_vec(),
            (Client::Gemini, _) => ["gemini", "mcp", "add", "--scope", scope.name(), name]
                .map(str::to_owned)
                .to_vec(),
            (Client::VsCode, Scope::User) => {
                let spec = json!({
                    "name": name,
                    "type": "stdio",
                    "command": self.command_text(),
                    "args": self.args,
                });
                return Some(format!("code --add-mcp {}", quote(&spec.to_string())));
            }
            _ => return None,
        };
        words.push(self.command_text());
        words.extend(self.args.iter().cloned());
        Some(words.iter().map(|w| quote(w)).collect::<Vec<_>>().join(" "))
    }
}

/// Quotes a word for the shell when it needs it.
pub fn quote(word: &str) -> String {
    let plain = !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./:\\=@+,".contains(c));
    if plain {
        return word.to_owned();
    }
    if cfg!(windows) {
        // Double quotes work in PowerShell and cmd; a literal double quote
        // is doubled.
        format!("\"{}\"", word.replace('"', "\"\""))
    } else {
        format!("'{}'", word.replace('\'', "'\\''"))
    }
}

/// The result of a merge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
    /// The new file content.
    pub text: String,
    /// `true` when an entry of the same name was replaced.
    pub replaced: bool,
    /// `true` when the content differs from the current file.
    pub changed: bool,
}

/// Merges `entry` into the server map of a configuration text in
/// `format` (empty text is an empty configuration).
///
/// # Errors
///
/// Fails when the text cannot be parsed or the server map has the wrong
/// type; the file is then left for the user to fix.
pub fn merge(format: Format, current: &str, name: &str, entry: &Value) -> Result<Merged, String> {
    match format {
        Format::Json { key } => merge_json(key, current, name, entry),
        Format::Toml => merge_toml(current, name, entry),
    }
}

fn merge_json(key: &str, current: &str, name: &str, entry: &Value) -> Result<Merged, String> {
    let mut root: Value = if current.trim().is_empty() {
        Value::Object(Map::new())
    } else {
        serde_json::from_str(current)
            .map_err(|e| format!("the configuration is not valid JSON ({e}); fix it first"))?
    };
    let object = root
        .as_object_mut()
        .ok_or("the configuration is not a JSON object; fix it first")?;
    let servers = object
        .entry(key)
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| format!("`{key}` in the configuration is not an object; fix it first"))?;
    let replaced = servers.contains_key(name);
    let unchanged = servers.get(name) == Some(entry);
    servers.insert(name.to_owned(), entry.clone());
    let mut text = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
    text.push('\n');
    Ok(Merged {
        text,
        replaced,
        changed: !unchanged,
    })
}

fn merge_toml(current: &str, name: &str, entry: &Value) -> Result<Merged, String> {
    use toml_edit::{Array, DocumentMut, Item, Table, value};
    let mut doc: DocumentMut = current
        .parse()
        .map_err(|e| format!("the configuration is not valid TOML ({e}); fix it first"))?;
    let servers = doc
        .entry("mcp_servers")
        .or_insert_with(|| {
            let mut t = Table::new();
            t.set_implicit(true);
            Item::Table(t)
        })
        .as_table_mut()
        .ok_or("`mcp_servers` in the configuration is not a table; fix it first")?;
    let mut table = Table::new();
    if let Some(command) = entry.get("command").and_then(Value::as_str) {
        table.insert("command", value(command));
    }
    let mut args = Array::new();
    for a in entry
        .get("args")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        args.push(a);
    }
    table.insert("args", value(args));
    let existing = servers.get(name).and_then(Item::as_table);
    let replaced = existing.is_some();
    let unchanged = existing.is_some_and(|t| same_table(t, &table));
    servers.insert(name, Item::Table(table));
    Ok(Merged {
        text: doc.to_string(),
        replaced,
        changed: !unchanged,
    })
}

/// Compares two TOML tables by value, ignoring formatting.
fn same_table(a: &toml_edit::Table, b: &toml_edit::Table) -> bool {
    let text = |t: &toml_edit::Table| {
        t.iter()
            .map(|(k, v)| format!("{k}={}", v.to_string().trim()))
            .collect::<Vec<_>>()
    };
    text(a) == text(b)
}

/// What [`install`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// The configuration file written.
    pub path: PathBuf,
    /// The backup of the previous file, when there was one.
    pub backup: Option<PathBuf>,
    /// `true` when an entry of the same name was replaced.
    pub replaced: bool,
    /// `false` when the file already had this exact entry.
    pub changed: bool,
}

/// Where each client keeps its configuration, in words for the
/// documentation.
const fn locations(client: Client) -> (&'static str, Option<&'static str>) {
    match client {
        Client::ClaudeCode => (
            "`~/.claude.json`, written by `claude mcp add --scope user`",
            Some("`.mcp.json` in the repository root"),
        ),
        Client::ClaudeDesktop => (
            "`%APPDATA%\\Claude\\claude_desktop_config.json` (Windows), \
             `~/Library/Application Support/Claude/claude_desktop_config.json` (macOS), \
             `~/.config/Claude/claude_desktop_config.json` (Linux)",
            None,
        ),
        Client::Cursor => ("`~/.cursor/mcp.json`", Some("`.cursor/mcp.json`")),
        Client::VsCode => (
            "`mcp.json` in the VS Code user profile (`%APPDATA%\\Code\\User`, \
             `~/Library/Application Support/Code/User`, `~/.config/Code/User`)",
            Some("`.vscode/mcp.json`"),
        ),
        Client::Codex => (
            "`~/.codex/config.toml` (or `$CODEX_HOME/config.toml`)",
            Some("`.codex/config.toml` (trusted projects)"),
        ),
        Client::Gemini => ("`~/.gemini/settings.json`", Some("`.gemini/settings.json`")),
    }
}

/// The per-client configuration reference of `docs/agents.md`, generated
/// from the same code that writes the files, for `launch`.
pub fn reference_markdown(launch: &Launch) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for client in Client::ALL {
        let (user, project) = locations(client);
        let _ = writeln!(out, "### {}\n", client.label());
        let _ = writeln!(out, "Your configuration: {user}.");
        match project {
            Some(p) => {
                let _ = writeln!(out, "Project configuration, to check in: {p}.\n");
            }
            None => out.push('\n'),
        }
        // VS Code's command quotes JSON differently in each shell; the
        // reference shows its file only, so it reads the same everywhere.
        if client != Client::VsCode
            && let Some(command) = launch.command_line(client, SERVER_NAME, Scope::User)
        {
            let _ = writeln!(out, "```sh\n{command}\n```\n");
        }
        let language = if client.format() == Format::Toml {
            "toml"
        } else {
            "json"
        };
        let _ = writeln!(
            out,
            "```{language}\n{}```\n",
            launch.file_text(client, SERVER_NAME)
        );
        let _ = writeln!(
            out,
            "Or: `open-architect connect {} --install`{}. {}\n",
            client.id(),
            if project.is_some() {
                " (add `--scope project` for the project file)"
            } else {
                ""
            },
            client.reload_hint()
        );
    }
    out
}

/// The change [`install`] would make, without writing anything: the
/// current text (`None` when the file does not exist) and the merge.
///
/// # Errors
///
/// Fails when the file cannot be read or parsed.
pub fn preview(
    path: &Path,
    format: Format,
    name: &str,
    entry: &Value,
) -> Result<(Option<String>, Merged), String> {
    let current = match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let merged = merge(format, current.as_deref().unwrap_or(""), name, entry)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((current, merged))
}

/// Merges the entry into the configuration file at `path`, creating the
/// file and its directory when missing. The previous file is copied to
/// `<file>.bak` (or `.bak.1`, `.bak.2`, ... when that exists) first, and
/// the new content goes to a temporary file that is then renamed, so a
/// crash never leaves half a configuration behind.
///
/// # Errors
///
/// Fails when the file cannot be read, parsed, backed up or written.
pub fn install(
    path: &Path,
    format: Format,
    name: &str,
    entry: &Value,
) -> Result<Installed, String> {
    let (current, merged) = preview(path, format, name, entry)?;
    if !merged.changed {
        return Ok(Installed {
            path: path.to_owned(),
            backup: None,
            replaced: merged.replaced,
            changed: false,
        });
    }
    let backup = if let Some(text) = &current {
        let backup = free_backup_path(path);
        std::fs::write(&backup, text)
            .map_err(|e| format!("cannot write the backup {}: {e}", backup.display()))?;
        Some(backup)
    } else {
        if let Some(dir) = path.parent()
            && !dir.as_os_str().is_empty()
        {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        None
    };
    let temporary = with_suffix(path, ".tmp");
    std::fs::write(&temporary, &merged.text)
        .map_err(|e| format!("cannot write {}: {e}", temporary.display()))?;
    std::fs::rename(&temporary, path)
        .map_err(|e| format!("cannot replace {}: {e}", path.display()))?;
    Ok(Installed {
        path: path.to_owned(),
        backup,
        replaced: merged.replaced,
        changed: true,
    })
}

/// Everything a user needs to connect one client in one scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instructions {
    /// The client.
    pub client: Client,
    /// The scope.
    pub scope: Scope,
    /// The configuration file to change, when the client has one for the
    /// scope.
    pub file: Option<PathBuf>,
    /// The file content with only this server, for copying by hand.
    pub snippet: Option<String>,
    /// The client's own command that adds the server, when it has one.
    pub command: Option<String>,
    /// How to load the change.
    pub hint: &'static str,
}

/// The instructions for `client` in `scope`.
pub fn instructions(
    client: Client,
    scope: Scope,
    launch: &Launch,
    name: &str,
    project: &Path,
    env: Env<'_>,
) -> Instructions {
    let file = client.config_path(scope, project, env);
    Instructions {
        client,
        scope,
        snippet: client
            .has_file(scope)
            .then(|| launch.file_text(client, name)),
        file,
        command: launch.command_line(client, name, scope),
        hint: client.reload_hint(),
    }
}

/// Adds the server to Claude Code's user configuration with its own
/// command, `claude mcp add-json --scope user NAME JSON`, because that file
/// belongs to Claude Code. `CLAUDE_CONFIG_DIR` in the environment selects
/// another configuration directory, as for Claude Code itself.
///
/// # Errors
///
/// Fails when `claude` is not installed or refuses the entry.
pub fn install_claude_code_user(launch: &Launch, name: &str) -> Result<String, String> {
    let entry = launch.entry(Client::ClaudeCode).to_string();
    let candidates: &[&str] = if cfg!(windows) {
        &["claude.exe", "claude.cmd", "claude"]
    } else {
        &["claude"]
    };
    let mut last = String::new();
    for program in candidates {
        match std::process::Command::new(program)
            .args(["mcp", "add-json", "--scope", "user", name, &entry])
            .stdin(std::process::Stdio::null())
            .output()
        {
            Ok(output) if output.status.success() => {
                return Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned());
            }
            Ok(output) => {
                return Err(format!(
                    "claude mcp add-json failed: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ));
            }
            Err(e) => last = e.to_string(),
        }
    }
    Err(format!(
        "cannot run Claude Code's `claude` command ({last}); install Claude Code or run the \
         printed command yourself"
    ))
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn free_backup_path(path: &Path) -> PathBuf {
    let mut candidate = with_suffix(path, ".bak");
    let mut n = 1;
    while candidate.exists() {
        candidate = with_suffix(path, &format!(".bak.{n}"));
        n += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::{Client, Format, Launch, Scope, install, merge, quote};

    fn launch() -> Launch {
        Launch::mcp(
            PathBuf::from("C:/Program Files/Open Architect/open-architect.exe"),
            &PathBuf::from("D:/models/my shop.qea"),
            &[],
        )
    }

    const JSON: Format = Format::Json { key: "mcpServers" };

    /// FR-MCP-014: the entry merges into an existing configuration
    /// without losing other servers or settings.
    #[test]
    fn fr_mcp_014_merge_keeps_other_entries() {
        let entry = launch().entry(Client::ClaudeDesktop);
        let current = r#"{"theme": "dark", "mcpServers": {"other": {"command": "x"}}}"#;
        let merged = merge(JSON, current, "open-architect", &entry).unwrap();
        let value: Value = serde_json::from_str(&merged.text).unwrap();
        assert_eq!(value["theme"], "dark");
        assert_eq!(value["mcpServers"]["other"]["command"], "x");
        assert_eq!(value["mcpServers"]["open-architect"]["args"][0], "mcp");
        assert!(!merged.replaced && merged.changed);
        let again = merge(JSON, &merged.text, "open-architect", &entry).unwrap();
        assert!(again.replaced && !again.changed);
        assert!(merge(JSON, "[1, 2]", "x", &json!({})).is_err());
        assert!(merge(JSON, "{\"mcpServers\": 3}", "x", &json!({})).is_err());
        assert!(merge(JSON, "{not json", "x", &json!({})).is_err());
        assert!(merge(JSON, "", "x", &json!({})).is_ok());
    }

    /// The user's file keeps its key order; the new entry reads command
    /// first.
    #[test]
    fn fr_mcp_014_merge_keeps_the_key_order() {
        let current =
            r#"{"zeta": 1, "mcpServers": {"b": {"command": "y", "args": []}}, "alpha": 2}"#;
        let entry = launch().entry(Client::ClaudeDesktop);
        let merged = merge(JSON, current, "open-architect", &entry).unwrap();
        let at = |key: &str| merged.text.find(key).unwrap();
        assert!(at("\"zeta\"") < at("\"mcpServers\"") && at("\"mcpServers\"") < at("\"alpha\""));
        assert!(
            at("\"b\"") < at("\"open-architect\""),
            "new entries go last"
        );
        let entry = &merged.text[at("\"open-architect\"")..];
        assert!(entry.find("\"command\"") < entry.find("\"args\""));
    }

    /// FR-MCP-014: Codex's TOML keeps comments, other tables and their
    /// formatting.
    #[test]
    fn fr_mcp_014_codex_toml_keeps_the_rest_of_the_file() {
        let current =
            "# my settings\nmodel = \"o5\"\n\n[mcp_servers.other]\ncommand = \"x\" # keep me\n";
        let entry = launch().entry(Client::Codex);
        let merged = merge(Format::Toml, current, "open-architect", &entry).unwrap();
        assert!(merged.text.starts_with("# my settings\nmodel = \"o5\""));
        assert!(merged.text.contains("command = \"x\" # keep me"));
        assert!(merged.text.contains("[mcp_servers.open-architect]"));
        let parsed: toml_edit::DocumentMut = merged.text.parse().unwrap();
        let args = parsed["mcp_servers"]["open-architect"]["args"]
            .as_array()
            .unwrap();
        assert_eq!(
            args.get(1).and_then(|v| v.as_str()),
            Some("D:/models/my shop.qea")
        );
        let again = merge(Format::Toml, &merged.text, "open-architect", &entry).unwrap();
        assert!(again.replaced && !again.changed);
        assert!(merge(Format::Toml, "mcp_servers = 3", "x", &entry).is_err());
        assert!(merge(Format::Toml, "[[[", "x", &entry).is_err());
    }

    #[test]
    fn fr_mcp_014_install_backs_up_and_merges() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Claude").join("claude_desktop_config.json");
        let entry = launch().entry(Client::ClaudeDesktop);
        let first = install(&path, JSON, "open-architect", &entry).unwrap();
        assert_eq!(first.backup, None, "nothing to back up");
        std::fs::write(&path, r#"{"mcpServers": {"keep": {"command": "k"}}}"#).unwrap();
        let second = install(&path, JSON, "open-architect", &entry).unwrap();
        let backup = second.backup.unwrap();
        assert!(backup.to_string_lossy().ends_with(".bak"));
        assert!(std::fs::read_to_string(&backup).unwrap().contains("keep"));
        let written: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written["mcpServers"]["keep"]["command"], "k");
        assert!(written["mcpServers"]["open-architect"].is_object());
        let third = install(&path, JSON, "open-architect", &entry).unwrap();
        assert!(
            !third.changed && third.backup.is_none(),
            "no change, no backup"
        );
        std::fs::write(&path, r#"{"mcpServers": {}}"#).unwrap();
        let fourth = install(&path, JSON, "open-architect", &entry).unwrap();
        assert!(fourth.backup.unwrap().to_string_lossy().ends_with(".bak.1"));
        // A broken file is left alone.
        std::fs::write(&path, "{broken").unwrap();
        assert!(install(&path, JSON, "open-architect", &entry).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{broken");
    }

    fn fake_env(home: &Path) -> impl Fn(&str) -> Option<OsString> {
        let home = home.to_owned();
        move |name: &str| match name {
            "HOME" | "USERPROFILE" => Some(home.clone().into_os_string()),
            "APPDATA" => Some(home.join("AppData").into_os_string()),
            _ => None,
        }
    }

    /// Every client's files are where its documentation says, under the
    /// (fake) home directory or the project directory.
    #[test]
    fn fr_mcp_014_config_paths() {
        let home = PathBuf::from("/home/u");
        let env = fake_env(&home);
        let project = PathBuf::from("/work/shop");
        let user = |c: Client| c.config_path(Scope::User, &project, &env);
        let proj = |c: Client| c.config_path(Scope::Project, &project, &env);
        assert_eq!(user(Client::Cursor), Some(home.join(".cursor/mcp.json")));
        assert_eq!(user(Client::Codex), Some(home.join(".codex/config.toml")));
        assert_eq!(
            user(Client::Gemini),
            Some(home.join(".gemini/settings.json"))
        );
        assert_eq!(user(Client::ClaudeCode), None, "through claude mcp add");
        assert!(
            user(Client::ClaudeDesktop)
                .unwrap()
                .ends_with("claude_desktop_config.json")
        );
        assert!(user(Client::VsCode).unwrap().ends_with("mcp.json"));
        assert_eq!(proj(Client::ClaudeCode), Some(project.join(".mcp.json")));
        assert_eq!(proj(Client::VsCode), Some(project.join(".vscode/mcp.json")));
        assert_eq!(proj(Client::Cursor), Some(project.join(".cursor/mcp.json")));
        assert_eq!(
            proj(Client::Codex),
            Some(project.join(".codex/config.toml"))
        );
        assert_eq!(
            proj(Client::Gemini),
            Some(project.join(".gemini/settings.json"))
        );
        assert_eq!(proj(Client::ClaudeDesktop), None);
        let codex_home = |name: &str| (name == "CODEX_HOME").then(|| OsString::from("/c"));
        assert_eq!(
            Client::Codex.config_path(Scope::User, &project, &codex_home),
            Some(PathBuf::from("/c/config.toml"))
        );
        for c in Client::ALL {
            assert_eq!(Client::from_id(c.id()), Some(c));
        }
    }

    /// Each client gets its own file shape: VS Code's `servers` key, the
    /// `type` field where the client documents it, TOML for Codex.
    #[test]
    fn fr_mcp_014_file_shapes() {
        let l = launch();
        let vscode: Value = serde_json::from_str(&l.file_text(Client::VsCode, "oa")).unwrap();
        assert_eq!(vscode["servers"]["oa"]["type"], "stdio");
        let code: Value = serde_json::from_str(&l.file_text(Client::ClaudeCode, "oa")).unwrap();
        assert_eq!(code["mcpServers"]["oa"]["type"], "stdio");
        let desktop: Value =
            serde_json::from_str(&l.file_text(Client::ClaudeDesktop, "oa")).unwrap();
        assert!(desktop["mcpServers"]["oa"].get("type").is_none());
        assert!(
            l.file_text(Client::Codex, "oa")
                .contains("[mcp_servers.oa]")
        );
    }

    #[test]
    fn command_lines_quote_paths_with_spaces() {
        let command = launch()
            .command_line(Client::ClaudeCode, "open-architect", Scope::User)
            .unwrap();
        assert!(command.starts_with("claude mcp add --scope user open-architect -- "));
        if cfg!(windows) {
            assert!(command.contains("\"C:/Program Files/Open Architect/open-architect.exe\""));
            assert!(command.ends_with("mcp \"D:/models/my shop.qea\""));
        } else {
            assert!(command.contains("'C:/Program Files/Open Architect/open-architect.exe'"));
        }
        assert_eq!(quote("plain-word"), "plain-word");
        let codex = launch()
            .command_line(Client::Codex, "open-architect", Scope::User)
            .unwrap();
        assert!(codex.starts_with("codex mcp add open-architect -- "));
        let gemini = launch()
            .command_line(Client::Gemini, "open-architect", Scope::Project)
            .unwrap();
        assert!(gemini.starts_with("gemini mcp add --scope project open-architect "));
        assert!(
            launch()
                .command_line(Client::VsCode, "oa", Scope::User)
                .unwrap()
                .starts_with("code --add-mcp ")
        );
        assert_eq!(
            launch().command_line(Client::Cursor, "oa", Scope::User),
            None
        );
        assert_eq!(
            launch().command_line(Client::ClaudeDesktop, "oa", Scope::User),
            None
        );
    }
}
