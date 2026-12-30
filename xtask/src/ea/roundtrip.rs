//! `cargo xtask ea roundtrip`: Enterprise Architect opens a project Open
//! Architect wrote, touches and saves every item, and adds one item of each
//! main kind (`xtask/ea/roundtrip.ps1`). Open Architect then reads the
//! saved file back with the commands a user runs (`check`, `show`,
//! `export --all`). The report lists every row Enterprise Architect
//! changed, everything Open Architect failed to read, and what the
//! automation interface says about the integrity check.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::reference::MODEL_TABLES;
use super::rows::{Difference, Snapshot};
use super::{Ea, work_copy, write_json};

/// One command Open Architect ran on the saved file, and its outcome.
#[derive(Debug)]
pub(crate) struct Step {
    pub(crate) command: String,
    pub(crate) ok: bool,
    pub(crate) output: String,
}

fn run_cli(cli: &Path, args: &[&str]) -> Result<Step> {
    let out = Command::new(cli)
        .args(args)
        .output()
        .with_context(|| format!("running {}", cli.display()))?;
    let mut output = String::from_utf8_lossy(&out.stdout).into_owned();
    output.push_str(&String::from_utf8_lossy(&out.stderr));
    Ok(Step {
        command: format!("open-architect {}", args.join(" ")),
        ok: out.status.success(),
        output,
    })
}

/// Runs Open Architect's read paths on `project`: the integrity check,
/// `show` of every diagram, and an SVG export of every diagram into
/// `out_dir`.
pub(crate) fn read_back(cli: &Path, project: &Path, out_dir: &Path) -> Result<Vec<Step>> {
    let p = project.to_string_lossy();
    let mut steps = vec![run_cli(cli, &["check", &p])?];
    let list = run_cli(cli, &["diagrams", &p, "--json"])?;
    let diagrams: Vec<String> = serde_json::from_str::<Value>(&list.output)
        .ok()
        .and_then(|v| {
            let items = v
                .get("diagrams")
                .and_then(Value::as_array)
                .or_else(|| v.as_array())?;
            Some(
                items
                    .iter()
                    .filter_map(|d| d.get("guid").and_then(Value::as_str).map(str::to_owned))
                    .collect(),
            )
        })
        .unwrap_or_default();
    steps.push(list);
    for guid in &diagrams {
        steps.push(run_cli(cli, &["show", &p, guid])?);
    }
    let dir = out_dir.join("export");
    std::fs::create_dir_all(&dir)?;
    steps.push(run_cli(
        cli,
        &["export", &p, "--all", "--out-dir", &dir.to_string_lossy()],
    )?);
    Ok(steps)
}

/// The round trip report: Enterprise Architect's log, the rows it changed
/// (`before` against `after`), and Open Architect's read back.
pub(crate) fn report(
    project: &str,
    ea_log: &Value,
    changes: &[Difference],
    steps: &[Step],
) -> (String, Value) {
    let mut md = String::new();
    let _ = writeln!(
        md,
        "# Round trip of {project} through Enterprise Architect\n"
    );
    let errors = ea_log
        .get("errors")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let _ = writeln!(
        md,
        "## Enterprise Architect\n\n- open error: {}\n- update failures: {}\n- integrity check: {}\n",
        ea_log
            .get("openError")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or("none"),
        errors.len(),
        ea_log
            .get("validation")
            .map_or_else(|| "not reported".to_owned(), Value::to_string),
    );
    for e in &errors {
        let _ = writeln!(
            md,
            "- {}: {}",
            e.get("item").and_then(Value::as_str).unwrap_or(""),
            e.get("error").and_then(Value::as_str).unwrap_or("")
        );
    }
    let _ = writeln!(md, "\n## Open Architect reading the saved file\n");
    let failed: Vec<&Step> = steps.iter().filter(|s| !s.ok).collect();
    let _ = writeln!(md, "{} commands, {} failed.\n", steps.len(), failed.len());
    for s in &failed {
        let _ = writeln!(md, "### `{}`\n\n```\n{}\n```\n", s.command, s.output.trim());
    }
    let _ = writeln!(
        md,
        "## Rows Enterprise Architect changed\n\n{} differences.\n",
        changes.len()
    );
    md.push_str(&super::rows::to_markdown(changes, "before", "after"));
    let json = json!({
        "project": project,
        "ea": ea_log,
        "steps": steps.iter().map(|s| json!({ "command": s.command, "ok": s.ok, "output": s.output })).collect::<Vec<_>>(),
        "changes": super::rows::to_json(changes, "before", "after"),
    });
    (md, json)
}

/// Snapshot helper: the model tables of `path`.
pub(crate) fn snapshot(path: &Path) -> Result<Snapshot> {
    Snapshot::read(path)
}

/// Runs `cargo xtask ea roundtrip`: Enterprise Architect opens a copy of
/// `project` (`saved/`), checks, touches and saves every item and adds one
/// item of each main kind; Open Architect then reads the saved copy back.
/// Writes `roundtrip.md`/`.json` and the SVG exports to `out`.
pub(crate) fn run(
    ea: &Ea,
    cli: &Path,
    project: &Path,
    out: &Path,
    timeout: Duration,
) -> Result<()> {
    let copy = work_copy(project, &out.join("saved"))?;
    let before = snapshot(project)?;
    let log = ea.run(
        "roundtrip",
        &["-Project".into(), copy.clone().into_os_string()],
        timeout,
    )?;
    let after = snapshot(&copy)?;
    let changes = before.diff(&after, &|t| MODEL_TABLES.contains(&t));
    let steps = read_back(cli, &copy, out)?;
    let (md, json) = report(&project.to_string_lossy(), &log, &changes, &steps);
    let report_path = out.join("roundtrip.md");
    std::fs::write(&report_path, md)
        .with_context(|| format!("writing {}", report_path.display()))?;
    write_json(&out.join("roundtrip.json"), &json)?;
    let errors = log
        .get("errors")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    println!(
        "ea roundtrip: Enterprise Architect reported {errors} errors and changed {} rows; Open \
         Architect failed {} of {} read commands on the saved file; see {}",
        changes.len(),
        steps.iter().filter(|s| !s.ok).count(),
        steps.len(),
        report_path.display()
    );
    Ok(())
}
