//! `cargo xtask mcp-eval`: runs the evaluation suite (FR-MCP-092,
//! `crates/oa-mcp/eval/tasks.json`) end to end against a live model.
//!
//! Each task gets a new project and its own MCP configuration file in
//! `target/mcp-eval/`; Claude Code runs the task's prompt headless
//! (`claude -p ... --mcp-config FILE --strict-mcp-config`), so the user's
//! own Claude Code configuration is neither read for servers nor changed.
//! The scorer then rates each project from 0 to 1.
//!
//! Credentials are Claude Code's own: a logged-in `claude`, or
//! `ANTHROPIC_API_KEY` in the environment. Nothing is printed of them. When
//! `claude` is not installed the task skips with a message and succeeds.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use crate::check::{cargo, step};
use crate::showcase::target_dir;
use crate::workspace_root;

fn claude() -> Command {
    Command::new("claude")
}

fn claude_available() -> bool {
    claude()
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The tasks to run: all, or the comma separated identifiers.
fn tasks(root: &Path, only: Option<&str>) -> Result<Vec<(String, String)>> {
    let text = std::fs::read_to_string(root.join("crates/oa-mcp/eval/tasks.json"))
        .context("reading the evaluation tasks")?;
    let all: Vec<Value> = serde_json::from_str(&text).context("parsing the tasks")?;
    let wanted: Option<Vec<&str>> = only.map(|o| o.split(',').map(str::trim).collect());
    let mut out = Vec::new();
    for task in &all {
        let id = task["id"].as_str().unwrap_or_default().to_owned();
        if wanted.as_ref().is_none_or(|w| w.contains(&id.as_str())) {
            out.push((id, task["prompt"].as_str().unwrap_or_default().to_owned()));
        }
    }
    if let Some(w) = &wanted {
        for id in w {
            anyhow::ensure!(
                out.iter().any(|(t, _)| t == id),
                "there is no task named {id}"
            );
        }
    }
    Ok(out)
}

#[expect(
    clippy::too_many_lines,
    reason = "one task after another, read top to bottom"
)]
pub(crate) fn run(only: Option<&str>, model: Option<&str>, max_turns: u32) -> Result<()> {
    if !claude_available() {
        println!(
            "mcp-eval: skipped, the `claude` command (Claude Code) is not installed. Install it \
             and log in, or set ANTHROPIC_API_KEY, to run the evaluation."
        );
        return Ok(());
    }
    let root = workspace_root();
    let target = target_dir(&root)?;
    let tasks = tasks(&root, only)?;
    step(
        "build the server",
        cargo(&root).args(["build", "--locked", "-p", "oa-cli"]),
    )?;
    step(
        "build the scorer",
        cargo(&root).args(["build", "--locked", "-p", "oa-mcp", "--example", "mcp_eval"]),
    )?;
    let cli = target.join("debug").join(if cfg!(windows) {
        "open-architect.exe"
    } else {
        "open-architect"
    });
    let scorer = target
        .join("debug")
        .join("examples")
        .join(if cfg!(windows) {
            "mcp_eval.exe"
        } else {
            "mcp_eval"
        });
    let out = target.join("mcp-eval");
    if out.exists() {
        std::fs::remove_dir_all(&out).context("clearing target/mcp-eval")?;
    }
    std::fs::create_dir_all(&out)?;
    let mut rows = Vec::new();
    for (id, prompt) in &tasks {
        let project = out.join(format!("{id}.qea"));
        let config = out.join(format!("{id}.mcp.json"));
        let entry = json!({"mcpServers": {"open-architect": {
            "type": "stdio",
            "command": cli,
            "args": ["mcp", project, "--create", "--access", "read-write", "--fonts", "bundled"],
        }}});
        std::fs::write(&config, serde_json::to_string_pretty(&entry)?)?;
        println!("\n==> {id}");
        let mut command = claude();
        command
            .current_dir(&out)
            .arg("-p")
            .arg(format!(
                "{prompt}\n\nWork in the Open Architect project through the open-architect MCP \
                 tools only. When you are done, say so in one sentence."
            ))
            .arg("--mcp-config")
            .arg(&config)
            .args([
                "--strict-mcp-config",
                "--allowedTools",
                "mcp__open-architect",
            ])
            .args([
                "--output-format",
                "json",
                "--max-turns",
                &max_turns.to_string(),
            ]);
        if let Some(model) = model {
            command.args(["--model", model]);
        }
        let started = std::time::Instant::now();
        let output = command.output().context("running claude")?;
        let seconds = started.elapsed().as_secs_f64();
        let report: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
        std::fs::write(
            out.join(format!("{id}.transcript.json")),
            serde_json::to_string_pretty(&report)?,
        )?;
        let scoring = Command::new(&scorer)
            .args(["score", id])
            .arg(&project)
            .output()
            .context("scoring")?;
        let score_text = String::from_utf8_lossy(&scoring.stdout).into_owned();
        let scored_json: Value = serde_json::from_str(&score_text).unwrap_or(Value::Null);
        let score = scored_json["score"].as_f64().unwrap_or(0.0);
        println!(
            "{id}: score {score:.2}, {} turns, {seconds:.0} s{}",
            report["num_turns"],
            if output.status.success() {
                String::new()
            } else {
                format!(" (claude exited with {})", output.status)
            }
        );
        rows.push(json!({
            "task": id, "score": score, "turns": report["num_turns"],
            "seconds": seconds, "cost_usd": report["total_cost_usd"],
            "checks": scored_json["checks"],
        }));
    }
    #[expect(clippy::cast_precision_loss, reason = "a handful of tasks")]
    let mean = rows
        .iter()
        .map(|r| r["score"].as_f64().unwrap_or(0.0))
        .sum::<f64>()
        / rows.len().max(1) as f64;
    std::fs::write(
        out.join("report.json"),
        serde_json::to_string_pretty(&json!({"tasks": rows, "mean": mean}))?,
    )?;
    println!(
        "\nmean score {mean:.2} over {} tasks; details in {}",
        rows.len(),
        out.display()
    );
    Ok(())
}
