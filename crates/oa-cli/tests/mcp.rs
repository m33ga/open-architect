//! `open-architect mcp` as Claude Desktop starts it: a child process
//! speaking JSON-RPC over stdio (FR-MCP-002, FR-MCP-005), and
//! `open-architect connect-claude` (FR-MCP-014).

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

/// FR-MCP-014: the configuration is printed with absolute, quoted paths;
/// `--install` merges into a copy of the file and keeps a backup.
#[test]
fn fr_mcp_014_connect_claude_prints_and_installs() {
    let dir = tempfile::tempdir().unwrap();
    let project = dir.path().join("my models").join("shop.qea");
    let printed = Command::new(EXE)
        .arg("connect-claude")
        .arg(&project)
        .output()
        .unwrap();
    assert!(printed.status.success());
    let text = String::from_utf8_lossy(&printed.stdout);
    assert!(text.contains("\"mcpServers\""), "{text}");
    assert!(
        text.contains("claude mcp add --scope user open-architect -- "),
        "{text}"
    );
    if cfg!(windows) {
        assert!(
            text.contains(&format!("\"{}\"", project.display())),
            "quoted: {text}"
        );
        assert!(!text.contains(r"\\?\"), "no verbatim prefix: {text}");
    }
    let config = dir.path().join("claude_desktop_config.json");
    std::fs::write(
        &config,
        r#"{"mcpServers": {"filesystem": {"command": "npx", "args": ["fs"]}}, "other": 1}"#,
    )
    .unwrap();
    let refused = Command::new(EXE)
        .args(["connect-claude", "x.qea", "--install"])
        .output()
        .unwrap();
    assert!(!refused.status.success(), "--install needs a client");
    let installed = Command::new(EXE)
        .arg("connect-claude")
        .arg(&project)
        .args([
            "--client",
            "desktop",
            "--install",
            "--read-only",
            "--config",
        ])
        .arg(&config)
        .output()
        .unwrap();
    assert!(
        installed.status.success(),
        "{}",
        String::from_utf8_lossy(&installed.stderr)
    );
    let merged: Value = serde_json::from_str(&std::fs::read_to_string(&config).unwrap()).unwrap();
    assert_eq!(merged["other"], 1);
    assert_eq!(merged["mcpServers"]["filesystem"]["command"], "npx");
    let entry = &merged["mcpServers"]["open-architect"];
    assert_eq!(entry["args"][0], "mcp");
    assert_eq!(entry["args"][1], project.display().to_string());
    assert_eq!(entry["args"][2], "--read-only");
    assert!(std::path::Path::new(entry["command"].as_str().unwrap()).is_absolute());
    let backup = dir.path().join("claude_desktop_config.json.bak");
    assert!(
        std::fs::read_to_string(backup)
            .unwrap()
            .contains("filesystem")
    );
    let code = dir.path().join(".mcp.json");
    let installed = Command::new(EXE)
        .arg("connect-claude")
        .arg(&project)
        .args(["--client", "code", "--install", "--config"])
        .arg(&code)
        .output()
        .unwrap();
    assert!(installed.status.success());
    let file: Value = serde_json::from_str(&std::fs::read_to_string(&code).unwrap()).unwrap();
    assert_eq!(file["mcpServers"]["open-architect"]["type"], "stdio");
}
