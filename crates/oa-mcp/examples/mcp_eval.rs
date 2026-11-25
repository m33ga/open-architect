//! The MCP evaluation suite runner (FR-MCP-092), without any model call.
//!
//! ```text
//! cargo run -p oa-mcp --example mcp_eval -- list
//! cargo run -p oa-mcp --example mcp_eval -- prompt <task>
//! cargo run -p oa-mcp --example mcp_eval -- score <task> <project.qea>
//! cargo run -p oa-mcp --example mcp_eval -- score-all <directory>
//! ```
//!
//! A run starts `open-architect mcp <directory>/<task>.qea --create` for
//! each task, gives the model the task's prompt (`prompt`), and scores the
//! project files afterwards (`score-all` reads `<task>.qea` for every task
//! and prints one line per task and the mean).

use std::path::Path;
use std::process::ExitCode;

use oa_app::{OpenMode, Session};
use oa_mcp::eval::{Task, score, tasks};

fn find<'a>(all: &'a [Task], id: &str) -> Result<&'a Task, String> {
    all.iter()
        .find(|t| t.id == id)
        .ok_or_else(|| format!("no task named {id}; see `list`"))
}

fn run(args: &[String]) -> Result<(), String> {
    let all = tasks().map_err(|e| format!("the task file is malformed: {e}"))?;
    match args {
        [command] if command == "list" => {
            for t in &all {
                println!("{:<20} {}", t.id, t.prompt);
            }
        }
        [command, id] if command == "prompt" => println!("{}", find(&all, id)?.prompt),
        [command, id, project] if command == "score" => {
            let task = find(&all, id)?;
            let session = Session::open(Path::new(project), OpenMode::ReadOnly)
                .map_err(|e| format!("{project}: {e}"))?;
            let result = score(&session, task);
            println!(
                "{}",
                serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
            );
        }
        [command, dir] if command == "score-all" => {
            let mut total = 0.0;
            for task in &all {
                let file = Path::new(dir).join(format!("{}.qea", task.id));
                let value = match Session::open(&file, OpenMode::ReadOnly) {
                    Ok(session) => score(&session, task).score,
                    Err(_) => 0.0,
                };
                total += value;
                println!("{:<20} {value:.2}", task.id);
            }
            #[expect(clippy::cast_precision_loss, reason = "task counts are small")]
            let mean = total / all.len() as f64;
            println!("mean                 {mean:.3}");
        }
        _ => {
            return Err(
                "usage: mcp_eval list | prompt <task> | score <task> <project.qea> | score-all <dir>"
                    .to_owned(),
            );
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
