//! `open-architect mcp` as Claude Desktop starts it: a child process
//! speaking JSON-RPC over stdio (FR-MCP-002, FR-MCP-005), and
//! `open-architect connect` (FR-MCP-014).

#![allow(
    clippy::unwrap_used,
    reason = "fixture helpers fail the test on any error"
)]

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

const EXE: &str = env!("CARGO_BIN_EXE_open-architect");

/// FR-MCP-002, FR-MCP-005: the headless server answers over stdio, writes
/// nothing but protocol messages to standard output, and builds and renders
/// a diagram in a new project without any window.
#[test]
fn fr_mcp_002_stdio_server_speaks_only_json_rpc() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("headless.qea");
    let mut child = Command::new(EXE)
        .args(["mcp", "--create", "--fonts", "bundled"])
        .arg(&project)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut send = |message: Value| {
        writeln!(stdin, "{message}").unwrap();
        stdin.flush().unwrap();
    };
    let mut receive = || -> Value {
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line)
            .unwrap_or_else(|e| panic!("non-protocol bytes on stdout ({e}): {line:?}"))
    };
    send(
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": {"name": "claude-desktop-like", "version": "1"}}}),
    );
    let init = receive();
    assert_eq!(init["result"]["serverInfo"]["name"], "open-architect");
    assert_eq!(init["result"]["protocolVersion"], "2025-06-18");
    send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
    send(json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}));
    let tools = receive();
    assert!(tools["result"]["tools"].as_array().unwrap().len() > 40);
    send(
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {
        "name": "diagram_build", "arguments": {
            "package": "Model", "name": "Headless",
            "elements": [{"name": "A"}, {"name": "B"}],
            "connectors": [{"type": "Generalization", "source": "B", "target": "A"}]}}}),
    );
    let built = receive();
    assert_eq!(built["result"]["isError"], false, "{built}");
    let content = built["result"]["content"].as_array().unwrap();
    assert!(content.iter().any(|c| c["type"] == "image"));
    send(
        json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": {
        "name": "diagram_export", "arguments": {
            "diagram": "Model/Headless", "path": dir.path().join("headless.png")}}}),
    );
    assert_eq!(receive()["result"]["isError"], false);
    assert!(dir.path().join("headless.png").exists());
    drop(send);
    drop(stdin);
    let status = child.wait().unwrap();
    assert!(
        status.success(),
        "the server ends when the client closes stdin"
    );
    let mut log = String::new();
    std::io::Read::read_to_string(&mut child.stderr.take().unwrap(), &mut log).unwrap();
    assert!(
        log.contains("diagram_build ok"),
        "the activity log goes to stderr: {log}"
    );
    // The project was written to disk and reopens.
    let session = oa_app::Session::open(&project, oa_app::OpenMode::ReadOnly).unwrap();
    assert_eq!(session.query().project_info().unwrap().stats.diagrams, 1);
}

#[test]
fn mcp_fails_clearly_for_a_missing_project() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(EXE)
        .arg("mcp")
        .arg(dir.path().join("missing.qea"))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert_eq!(output.stdout, Vec::<u8>::new(), "nothing on stdout");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("missing.qea"), "{message}");
}

/// A `connect` command whose home and configuration directories are a
/// temporary directory, so no test ever reads or writes the real client
/// configuration files.
fn connect(home: &std::path::Path) -> Command {
    let mut command = Command::new(EXE);
    command
        .arg("connect")
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("APPDATA", home.join("AppData"))
        .env_remove("CODEX_HOME")
        .env_remove("CLAUDE_CONFIG_DIR");
    command
}

fn read_json(path: &std::path::Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// FR-MCP-014: every client's instructions are printed with absolute,
/// quoted paths, and nothing is written without `--install`.
#[test]
fn fr_mcp_014_connect_prints_every_client() {
    let home = tempfile::tempdir().unwrap();
    let project = home.path().join("my models").join("shop.qea");
    let printed = connect(home.path())
        .arg("all")
        .arg(&project)
        .output()
        .unwrap();
    assert!(printed.status.success());
    let text = String::from_utf8_lossy(&printed.stdout);
    for label in [
        "Claude Code",
        "Claude Desktop",
        "Cursor",
        "VS Code",
        "Codex CLI",
        "Gemini CLI",
    ] {
        assert!(text.contains(&format!("== {label}")), "{label}: {text}");
    }
    assert!(
        text.contains("claude mcp add --scope user open-architect -- "),
        "{text}"
    );
    assert!(text.contains("codex mcp add open-architect -- "), "{text}");
    assert!(text.contains("\"mcpServers\""), "{text}");
    if cfg!(windows) {
        assert!(
            text.contains(&format!("\"{}\"", project.display())),
            "quoted: {text}"
        );
        assert!(!text.contains(r"\?\"), "no verbatim prefix: {text}");
    }
    let entries: Vec<_> = walk(home.path());
    assert!(entries.is_empty(), "nothing written: {entries:?}");
    let app = connect(home.path()).arg("cursor").output().unwrap();
    assert!(String::from_utf8_lossy(&app.stdout).contains("\"--app\""));
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(walk(&path));
        } else {
            files.push(path);
        }
    }
    files
}

/// FR-MCP-014: `--install` writes each client's own file format into its
/// own (temporary) location, keeps the other entries and a backup.
#[test]
fn fr_mcp_014_connect_installs_every_client_format() {
    let home = tempfile::tempdir().unwrap();
    let project = home.path().join("shop.qea");
    let install = |client: &str, scope: &str| {
        let output = connect(home.path())
            .arg(client)
            .arg(&project)
            .args(["--scope", scope, "--install", "--dir"])
            .arg(home.path().join("repo"))
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{client}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).into_owned()
    };
    // Claude Desktop, with an existing configuration to keep.
    let desktop = home
        .path()
        .join("AppData/Claude/claude_desktop_config.json");
    let desktop = if cfg!(windows) {
        desktop
    } else if cfg!(target_os = "macos") {
        home.path()
            .join("Library/Application Support/Claude/claude_desktop_config.json")
    } else {
        home.path()
            .join(".config/Claude/claude_desktop_config.json")
    };
    std::fs::create_dir_all(desktop.parent().unwrap()).unwrap();
    std::fs::write(
        &desktop,
        r#"{"mcpServers": {"filesystem": {"command": "npx", "args": ["fs"]}}, "other": 1}"#,
    )
    .unwrap();
    let said = install("claude-desktop", "user");
    assert!(said.contains("previous file kept as"), "{said}");
    let merged = read_json(&desktop);
    assert_eq!(merged["other"], 1);
    assert_eq!(merged["mcpServers"]["filesystem"]["command"], "npx");
    let entry = &merged["mcpServers"]["open-architect"];
    assert_eq!(entry["args"][0], "mcp");
    assert_eq!(entry["args"][1], project.display().to_string());
    assert!(std::path::Path::new(entry["command"].as_str().unwrap()).is_absolute());
    // Project files in the repository directory.
    install("claude-code", "project");
    let code = read_json(&home.path().join("repo/.mcp.json"));
    assert_eq!(code["mcpServers"]["open-architect"]["type"], "stdio");
    install("vscode", "project");
    let vscode = read_json(&home.path().join("repo/.vscode/mcp.json"));
    assert_eq!(vscode["servers"]["open-architect"]["type"], "stdio");
    install("cursor", "user");
    let cursor = read_json(&home.path().join(".cursor/mcp.json"));
    assert_eq!(cursor["mcpServers"]["open-architect"]["args"][0], "mcp");
    install("gemini", "user");
    let gemini = read_json(&home.path().join(".gemini/settings.json"));
    assert_eq!(gemini["mcpServers"]["open-architect"]["args"][0], "mcp");
    let codex_file = home.path().join(".codex/config.toml");
    std::fs::create_dir_all(codex_file.parent().unwrap()).unwrap();
    std::fs::write(&codex_file, "# mine\nmodel = \"x\"\n").unwrap();
    install("codex", "user");
    let codex = std::fs::read_to_string(&codex_file).unwrap();
    assert!(codex.starts_with("# mine\nmodel = \"x\""), "{codex}");
    assert!(codex.contains("[mcp_servers.open-architect]"), "{codex}");
    // Installing again changes nothing.
    let again = install("codex", "user");
    assert!(again.contains("nothing changed"), "{again}");
    // --install needs one client; a read only entry carries the flag.
    let refused = connect(home.path())
        .args(["all", "--install"])
        .output()
        .unwrap();
    assert!(!refused.status.success(), "--install needs a client");
    let config = home.path().join("custom.json");
    let read_only = connect(home.path())
        .arg("cursor")
        .arg(&project)
        .args(["--read-only", "--install", "--config"])
        .arg(&config)
        .output()
        .unwrap();
    assert!(read_only.status.success());
    assert_eq!(
        read_json(&config)["mcpServers"]["open-architect"]["args"][2],
        "--read-only"
    );
}
