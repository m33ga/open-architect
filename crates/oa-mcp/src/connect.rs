//! "Connect Claude" (FR-MCP-014): the server entries for Claude Desktop
//! (`claude_desktop_config.json`, `mcpServers`) and Claude Code (`claude
//! mcp add`, `.mcp.json`), and a careful merge into an existing
//! configuration file.
//!
//! The merge keeps every other entry and key, refuses to touch a file that
//! is not a JSON object, and writes a backup of the previous file before
//! replacing it. Nothing is written unless the caller asks for it.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

/// The server name used in client configurations.
pub const SERVER_NAME: &str = "open-architect";

/// What the client starts: the executable and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    /// Absolute path of the `open-architect` executable.
    pub command: PathBuf,
    /// Arguments after the executable.
    pub args: Vec<String>,
}

impl Launch {
    /// `open-architect mcp <project> [extra...]`.
    pub fn mcp(command: PathBuf, project: &Path, extra: &[String]) -> Self {
        let mut args = vec!["mcp".to_owned(), project.display().to_string()];
        args.extend(extra.iter().cloned());
        Self { command, args }
    }

    /// The `mcpServers` entry: `{"command": ..., "args": [...]}`.
    pub fn entry(&self) -> Value {
        json!({
            "command": self.command.display().to_string(),
            "args": self.args,
        })
    }

    /// The `.mcp.json` file of a Claude Code project with this server.
    pub fn claude_code_project_file(&self, name: &str) -> Value {
        let mut entry = self.entry();
        if let Some(o) = entry.as_object_mut() {
            o.insert("type".to_owned(), json!("stdio"));
        }
        json!({ "mcpServers": { name: entry } })
    }

    /// The `claude mcp add` command line for Claude Code, quoted for the
    /// shell of this platform (PowerShell and cmd on Windows, POSIX shells
    /// elsewhere).
    pub fn claude_code_command(&self, name: &str, scope: &str) -> String {
        let mut words = vec![
            "claude".to_owned(),
            "mcp".to_owned(),
            "add".to_owned(),
            "--scope".to_owned(),
            scope.to_owned(),
            name.to_owned(),
            "--".to_owned(),
            self.command.display().to_string(),
        ];
        words.extend(self.args.iter().cloned());
        words.iter().map(|w| quote(w)).collect::<Vec<_>>().join(" ")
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

/// Where Claude Desktop keeps its configuration on this platform, from the
/// environment (`APPDATA` on Windows, `HOME` elsewhere).
pub fn claude_desktop_config_path() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(|d| {
            PathBuf::from(d)
                .join("Claude")
                .join("claude_desktop_config.json")
        })
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join("Library/Application Support/Claude")
                .join("claude_desktop_config.json")
        })
    } else {
        std::env::var_os("HOME").map(|h| {
            PathBuf::from(h)
                .join(".config/Claude")
                .join("claude_desktop_config.json")
        })
    }
}

/// The result of a merge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Merged {
    /// The new file content, pretty printed.
    pub text: String,
    /// `true` when an entry of the same name was replaced.
    pub replaced: bool,
    /// `true` when the content differs from the current file.
    pub changed: bool,
}

/// Merges `entry` into the `mcpServers` object of a configuration text
/// (empty text is an empty configuration).
///
/// # Errors
///
/// Fails when the text is not a JSON object or `mcpServers` is not an
/// object; the file is then left for the user to fix.
pub fn merge(current: &str, name: &str, entry: &Value) -> Result<Merged, String> {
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
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or("`mcpServers` in the configuration is not an object; fix it first")?;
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

/// Merges the entry into the configuration file at `path`, creating the
/// file and its directory when missing. The previous file is copied to
/// `<name>.bak` (or `.bak.1`, `.bak.2`, ... when that exists) first.
///
/// # Errors
///
/// Fails when the file cannot be read, parsed, backed up or written.
pub fn install(path: &Path, name: &str, entry: &Value) -> Result<Installed, String> {
    let current = match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let merged = merge(current.as_deref().unwrap_or(""), name, entry)
        .map_err(|e| format!("{}: {e}", path.display()))?;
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
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        None
    };
    // Write next to the file, then rename, so a crash never leaves half a
    // configuration behind.
    let temporary = path.with_extension("json.tmp");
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

fn free_backup_path(path: &Path) -> PathBuf {
    let base = path.as_os_str().to_owned();
    let mut candidate = PathBuf::from({
        let mut b = base.clone();
        b.push(".bak");
        b
    });
    let mut n = 1;
    while candidate.exists() {
        let mut b = base.clone();
        b.push(format!(".bak.{n}"));
        candidate = PathBuf::from(b);
        n += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::{Value, json};

    use super::{Launch, install, merge, quote};

    fn launch() -> Launch {
        Launch::mcp(
            PathBuf::from("C:/Program Files/Open Architect/open-architect.exe"),
            &PathBuf::from("D:/models/my shop.qea"),
            &[],
        )
    }

    /// FR-MCP-014: the entry merges into an existing configuration
    /// without losing other servers or settings.
    #[test]
    fn fr_mcp_014_merge_keeps_other_entries() {
        let current = r#"{"theme": "dark", "mcpServers": {"other": {"command": "x"}}}"#;
        let merged = merge(current, "open-architect", &launch().entry()).unwrap();
        let value: Value = serde_json::from_str(&merged.text).unwrap();
        assert_eq!(value["theme"], "dark");
        assert_eq!(value["mcpServers"]["other"]["command"], "x");
        assert_eq!(value["mcpServers"]["open-architect"]["args"][0], "mcp");
        assert!(!merged.replaced && merged.changed);
        let again = merge(&merged.text, "open-architect", &launch().entry()).unwrap();
        assert!(again.replaced && !again.changed);
        assert!(merge("[1, 2]", "x", &json!({})).is_err());
        assert!(merge("{\"mcpServers\": 3}", "x", &json!({})).is_err());
        assert!(merge("{not json", "x", &json!({})).is_err());
        assert!(merge("", "x", &json!({})).is_ok());
    }

    /// The user's file keeps its key order; the new entry reads command
    /// first.
    #[test]
    fn fr_mcp_014_merge_keeps_the_key_order() {
        let current =
            r#"{"zeta": 1, "mcpServers": {"b": {"command": "y", "args": []}}, "alpha": 2}"#;
        let merged = merge(current, "open-architect", &launch().entry()).unwrap();
        let at = |key: &str| merged.text.find(key).unwrap();
        assert!(at("\"zeta\"") < at("\"mcpServers\"") && at("\"mcpServers\"") < at("\"alpha\""));
        assert!(
            at("\"b\"") < at("\"open-architect\""),
            "new entries go last"
        );
        let entry = &merged.text[at("\"open-architect\"")..];
        assert!(entry.find("\"command\"") < entry.find("\"args\""));
    }

    #[test]
    fn fr_mcp_014_install_backs_up_and_merges() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Claude").join("claude_desktop_config.json");
        let first = install(&path, "open-architect", &launch().entry()).unwrap();
        assert_eq!(first.backup, None, "nothing to back up");
        std::fs::write(&path, r#"{"mcpServers": {"keep": {"command": "k"}}}"#).unwrap();
        let second = install(&path, "open-architect", &launch().entry()).unwrap();
        let backup = second.backup.unwrap();
        assert!(backup.to_string_lossy().ends_with(".bak"));
        assert!(std::fs::read_to_string(&backup).unwrap().contains("keep"));
        let written: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written["mcpServers"]["keep"]["command"], "k");
        assert!(written["mcpServers"]["open-architect"].is_object());
        let third = install(&path, "open-architect", &launch().entry()).unwrap();
        assert!(
            !third.changed && third.backup.is_none(),
            "no change, no backup"
        );
        std::fs::write(&path, r#"{"mcpServers": {}}"#).unwrap();
        let fourth = install(&path, "open-architect", &launch().entry()).unwrap();
        assert!(fourth.backup.unwrap().to_string_lossy().ends_with(".bak.1"));
    }

    #[test]
    fn claude_code_command_quotes_paths_with_spaces() {
        let command = launch().claude_code_command("open-architect", "user");
        assert!(command.starts_with("claude mcp add --scope user open-architect -- "));
        if cfg!(windows) {
            assert!(command.contains("\"C:/Program Files/Open Architect/open-architect.exe\""));
            assert!(command.ends_with("mcp \"D:/models/my shop.qea\""));
        } else {
            assert!(command.contains("'C:/Program Files/Open Architect/open-architect.exe'"));
        }
        assert_eq!(quote("plain-word"), "plain-word");
        let file = launch().claude_code_project_file("open-architect");
        assert_eq!(file["mcpServers"]["open-architect"]["type"], "stdio");
    }
}
