//! `cargo xtask mcp-conformance`: checks the MCP server against the
//! official tools of the protocol.
//!
//! 1. Builds `open-architect` and the `conformance_server` example (the
//!    production server over Streamable HTTP without the bearer token, which
//!    the suite cannot send).
//! 2. Runs the official conformance suite
//!    (`@modelcontextprotocol/conformance`, pinned) against it for the
//!    2026-07-28 and the 2025-11-25 requirement sets. Scenarios that call
//!    the suite's own fixture tools (`test_simple_text`, ...) or optional
//!    features the server does not offer are listed with a reason in
//!    `xtask/mcp-conformance-baseline.yml`; every other check must pass,
//!    and a baseline entry that starts passing fails the run so the list
//!    stays honest.
//! 3. Runs the MCP Inspector CLI (pinned) against `open-architect mcp` over
//!    stdio: lists tools (with `--strict` schema portability checks),
//!    resources and prompts, and calls a tool.
//!
//! Needs Node.js and, on the first run, network access to fetch the two
//! packages into `target/mcp-tools`; later runs reuse them. Results go to
//! `target/mcp-conformance/`.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

use crate::check::{cargo, npm, step};
use crate::e2e::free_port;
use crate::showcase::target_dir;
use crate::workspace_root;

/// The conformance suite version: the 0.2 alpha line is the one that knows
/// the 2026-07-28 wire (docs/research/mcp-standards.md, section 2).
const CONFORMANCE: &str = "@modelcontextprotocol/conformance@0.2.0-alpha.12";
/// The Inspector version.
const INSPECTOR: &str = "@modelcontextprotocol/inspector@2.17.0";
/// The requirement sets checked.
const REVISIONS: [&str; 2] = ["2026-07-28", "2025-11-25"];

/// Installs the pinned tools into `target/mcp-tools` once (`npx` is avoided:
/// its cache lock fails on some Windows machines).
fn install_tools(dir: &Path) -> Result<()> {
    let ready = [CONFORMANCE, INSPECTOR].iter().all(|spec| {
        let (name, version) = spec.rsplit_once('@').unwrap_or((spec, ""));
        std::fs::read_to_string(dir.join("node_modules").join(name).join("package.json"))
            .is_ok_and(|text| text.contains(&format!("\"version\": \"{version}\"")))
    });
    if ready {
        return Ok(());
    }
    std::fs::create_dir_all(dir)?;
    step(
        "install the MCP conformance suite and Inspector",
        npm(dir)
            .args([
                "install",
                "--no-audit",
                "--no-fund",
                "--no-save",
                "--prefix",
                ".",
            ])
            .args([CONFORMANCE, INSPECTOR]),
    )
}

/// `node <the package's command>`.
fn tool(dir: &Path, spec: &str) -> Result<Command> {
    let name = spec.rsplit_once('@').map_or(spec, |(n, _)| n);
    let package = dir.join("node_modules").join(name);
    let manifest: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(package.join("package.json"))?)?;
    let bin = match &manifest["bin"] {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Object(map) => map
            .values()
            .find_map(|v| v.as_str().map(str::to_owned))
            .context("the package names no command")?,
        _ => bail!("{name} names no command"),
    };
    let mut command = Command::new("node");
    command.arg(package.join(bin));
    Ok(command)
}

/// Kills the server when the check ends.
struct Server(std::process::Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn exe(target: &Path, name: &str) -> PathBuf {
    let file = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_owned()
    };
    target.join("debug").join(file)
}

#[expect(
    clippy::too_many_lines,
    reason = "the steps of the run, read top to bottom"
)]
pub(crate) fn run() -> Result<()> {
    let root = workspace_root();
    let target = target_dir(&root)?;
    step(
        "build the server",
        cargo(&root).args(["build", "--locked", "-p", "oa-cli"]),
    )?;
    step(
        "build the conformance host",
        cargo(&root).args([
            "build",
            "--locked",
            "-p",
            "oa-mcp",
            "--example",
            "conformance_server",
        ]),
    )?;
    let out = target.join("mcp-conformance");
    if out.exists() {
        std::fs::remove_dir_all(&out).context("clearing target/mcp-conformance")?;
    }
    std::fs::create_dir_all(&out)?;
    let project = out.join("conformance.qea");
    let port = free_port()?;
    let mut child = Command::new(
        target
            .join("debug")
            .join("examples")
            .join(if cfg!(windows) {
                "conformance_server.exe"
            } else {
                "conformance_server"
            }),
    )
    .arg(port.to_string())
    .arg(&project)
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::inherit())
    .spawn()
    .context("starting the conformance server")?;
    let stdout = child.stdout.take().context("the server's output")?;
    let server = Server(child);
    let mut ready = String::new();
    BufReader::new(stdout)
        .read_line(&mut ready)
        .context("waiting for the server")?;
    if !ready.starts_with("listening on ") {
        bail!("the conformance server did not start: {ready}");
    }
    let url = ready.trim_start_matches("listening on ").trim().to_owned();
    let tools = target.join("mcp-tools");
    install_tools(&tools)?;
    let baseline = root.join("xtask").join("mcp-conformance-baseline.yml");
    let mut failures = Vec::new();
    for revision in REVISIONS {
        let name = format!("conformance suite, {revision} requirements");
        let result = step(
            &name,
            tool(&tools, CONFORMANCE)?
                .current_dir(&out)
                .args(["server", "--url", &url])
                .args(["--requirements", revision, "--output-dir"])
                .arg(out.join(revision))
                .arg("--expected-failures")
                .arg(&baseline),
        );
        if let Err(e) = result {
            failures.push(format!("{name}: {e:#}"));
        }
    }
    drop(server);
    let cli = exe(&target, "open-architect");
    let inspector = |what: &str, args: &[&str]| -> Result<()> {
        let mut command = tool(&tools, INSPECTOR)?;
        command
            .current_dir(&out)
            .arg("--cli")
            .args(args)
            .arg("--")
            .arg(&cli)
            .args(["mcp", "--fonts", "bundled"])
            .arg(&project);
        step(&format!("inspector: {what}"), &mut command)
    };
    for (what, args) in [
        ("initialize", &["--method", "initialize"][..]),
        (
            "tools/list --strict",
            &["--method", "tools/list", "--strict"][..],
        ),
        ("resources/list", &["--method", "resources/list"][..]),
        (
            "resources/templates/list",
            &["--method", "resources/templates/list"][..],
        ),
        ("prompts/list", &["--method", "prompts/list"][..]),
        (
            "tools/call project_info",
            &["--method", "tools/call", "--tool-name", "project_info"][..],
        ),
        (
            "tools/call code_run",
            &[
                "--method",
                "tools/call",
                "--tool-name",
                "code_run",
                "--tool-args-json",
                r#"{"code": "return oa.package_list({}).items.length;"}"#,
            ][..],
        ),
    ] {
        if let Err(e) = inspector(what, args) {
            failures.push(format!("inspector {what}: {e:#}"));
        }
    }
    println!("\nresults: {}", out.display());
    if failures.is_empty() {
        println!("MCP conformance: every check passed (see the baseline for the excluded ones)");
        Ok(())
    } else {
        bail!("MCP conformance failed:\n  {}", failures.join("\n  "))
    }
}
