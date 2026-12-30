//! A minimal MCP client over stdio for the reference harness: starts
//! `open-architect mcp <project> --create`, initializes and calls tools one
//! at a time, the way an agent does.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

/// A running MCP server bound to one project.
pub(crate) struct McpClient {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

impl McpClient {
    /// Starts the server of `cli` for `project` (created when missing) with
    /// write access and the bundled fonts.
    pub(crate) fn start(cli: &Path, project: &Path) -> Result<Self> {
        let mut child = Command::new(cli)
            .arg("mcp")
            .arg(project)
            .args(["--create", "--access", "read-write", "--fonts", "bundled"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .with_context(|| format!("start {} mcp", cli.display()))?;
        let stdin = child.stdin.take().context("MCP server stdin")?;
        let stdout = BufReader::new(child.stdout.take().context("MCP server stdout")?);
        let mut client = Self {
            child,
            stdin,
            stdout,
            next: 1,
        };
        client.request(
            "initialize",
            &json!({
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "xtask-ea-reference", "version": "1" }
            }),
        )?;
        client.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))?;
        Ok(client)
    }

    fn send(&mut self, message: &Value) -> Result<()> {
        writeln!(self.stdin, "{message}")?;
        self.stdin.flush()?;
        Ok(())
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value> {
        let id = self.next;
        self.next += 1;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        loop {
            let mut line = String::new();
            if self.stdout.read_line(&mut line)? == 0 {
                bail!("the MCP server closed its output during `{method}`");
            }
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            if message.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(error) = message.get("error") {
                bail!("{method}: {error}");
            }
            return Ok(message.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    /// Calls a tool and returns its structured result; a tool error is an
    /// error.
    pub(crate) fn call(&mut self, tool: &str, args: &Value) -> Result<Value> {
        let result = self.request("tools/call", &json!({ "name": tool, "arguments": args }))?;
        if result.get("isError").and_then(Value::as_bool) == Some(true) {
            let text: Vec<&str> = result
                .get("content")
                .and_then(Value::as_array)
                .map_or_default(|c| c.iter().filter_map(|i| i.get("text")?.as_str()).collect());
            bail!("{tool}: {}", text.join(" "));
        }
        Ok(result.get("structuredContent").cloned().unwrap_or(result))
    }

    /// Ends the server and waits for it.
    pub(crate) fn close(mut self) -> Result<()> {
        drop(self.stdin);
        let status = self.child.wait()?;
        if !status.success() {
            bail!("the MCP server exited with {status}");
        }
        Ok(())
    }
}
