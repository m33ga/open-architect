//! `cargo xtask ea corpus`: builds the standard comparison corpus and
//! compares every diagram of it.
//!
//! The corpus, written to `<out>/projects/`:
//!
//! - `ea-example.qea`: Enterprise Architect's example model
//!   (`EAExample.qea` from its installation folder), with every diagram
//!   type Enterprise Architect offers.
//! - `ea-base.qea`: Enterprise Architect's base project for new models
//!   (`EABase.qea`).
//! - `showcase.qea`: the website's showcase model, built through Open
//!   Architect's MCP server (`site/scripts/showcase.mjs --model`).
//! - `mcp-diagrams.qea`: every diagram type the MCP golden tests build
//!   (`crates/oa-mcp/tests/mcp/diagrams.json`), built through the MCP
//!   server (`xtask/ea/mcp-diagrams.mjs`).
//!
//! Each project is compared into `<out>/compare/<name>/` (see
//! [`super::compare`]), and `<out>/compare/summary.json` and
//! `summary.html` sum up every project per diagram type. The copies of
//! Enterprise Architect's models and everything Enterprise Architect
//! exports stay under `target/`: they are third party material and never
//! committed (decision D-12).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::json;

use super::report::{self, escape, summary_table};
use super::{Ea, compare};
use crate::check::step;
use crate::workspace_root;

/// The projects of the corpus, in order.
pub(crate) const PROJECTS: &[&str] = &["ea-example", "ea-base", "showcase", "mcp-diagrams"];

/// Builds the corpus (only the projects named in `only`, when not empty)
/// and compares it.
pub(crate) fn run(
    ea: &Ea,
    out: &Path,
    only: &[String],
    select: &super::render::Selection,
    export: super::settings::ExportSettings,
    scale: Option<f64>,
    timeout: Duration,
) -> Result<()> {
    for name in only {
        if !PROJECTS.contains(&name.as_str()) {
            bail!(
                "unknown corpus project {name}; the corpus has {}",
                PROJECTS.join(", ")
            );
        }
    }
    let out = std::path::absolute(out)?;
    let projects = out.join("projects");
    std::fs::create_dir_all(&projects)
        .with_context(|| format!("creating {}", projects.display()))?;
    let session =
        compare::Session::start(ea, &out.join("watermark"), export, scale, timeout, false)?;
    let mut failed: Vec<&str> = Vec::new();
    let mut reports = Vec::new();
    for name in PROJECTS
        .iter()
        .filter(|n| only.is_empty() || only.iter().any(|o| o == *n))
    {
        let project = projects.join(format!("{name}.qea"));
        // One project that fails (to build, or in Enterprise Architect)
        // does not stop the others.
        let outcome = build(ea, name, &project, session.exe()).and_then(|()| {
            compare::run(
                ea,
                &session,
                &project,
                select,
                &out.join("compare").join(name),
                timeout,
            )
        });
        match outcome {
            Ok(report) => reports.push((*name, report)),
            Err(e) => {
                println!("corpus: {name} failed: {e:#}");
                failed.push(*name);
            }
        }
    }
    write_summary(&out.join("compare"), &reports)?;
    if !failed.is_empty() {
        bail!("corpus projects failed: {}", failed.join(", "));
    }
    Ok(())
}

/// Builds one corpus project at `project`.
fn build(ea: &Ea, name: &str, project: &Path, exe: &Path) -> Result<()> {
    let root = workspace_root();
    match name {
        "ea-example" | "ea-base" => {
            let source = ea.install_dir().join(if name == "ea-example" {
                "EAExample.qea"
            } else {
                "EABase.qea"
            });
            std::fs::copy(&source, project).with_context(|| {
                format!("copying {} to {}", source.display(), project.display())
            })?;
            Ok(())
        }
        "showcase" => step(
            "corpus: showcase model through MCP",
            node(&root.join("site"))
                .args(["scripts/showcase.mjs", "--model"])
                .arg(project)
                .env("OA_CLI", exe),
        ),
        "mcp-diagrams" => step(
            "corpus: MCP golden diagrams through MCP",
            node(&root)
                .arg("xtask/ea/mcp-diagrams.mjs")
                .arg(exe)
                .arg(project),
        ),
        _ => bail!("unknown corpus project {name}"),
    }
}

fn node(dir: &Path) -> Command {
    let mut command = Command::new("node");
    command.current_dir(dir);
    command
}

/// Writes `summary.json` and `summary.html` over every compared project.
fn write_summary(dir: &Path, reports: &[(&str, compare::ProjectReport)]) -> Result<()> {
    let all: Vec<report::Entry> = reports
        .iter()
        .flat_map(|(_, r)| r.entries.iter().cloned())
        .collect();
    let overall = report::summary(&all);
    let projects: Vec<_> = reports
        .iter()
        .map(|(name, r)| {
            json!({
                "name": name,
                "project": r.title,
                "report": format!("{name}/report.html"),
                "summary": report::summary(&r.entries),
            })
        })
        .collect();
    let summary = json!({ "overall": overall, "projects": projects });
    let json_file = dir.join("summary.json");
    std::fs::write(&json_file, serde_json::to_string_pretty(&summary)?)
        .with_context(|| format!("writing {}", json_file.display()))?;
    let mut html = String::from(
        "<!DOCTYPE html><html lang=en><meta charset=utf-8><title>Enterprise Architect \
         reference corpus</title><style>body{font:14px system-ui,sans-serif;margin:24px}\
         table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:4px 8px}\
         td.n{text-align:right}</style><h1>Enterprise Architect reference corpus</h1>\
         <h2>All projects</h2>",
    );
    html.push_str(&summary_table(&overall));
    for (name, r) in reports {
        let _ = write!(
            html,
            "<h2><a href=\"{n}/report.html\">{n}</a></h2>{}",
            summary_table(&report::summary(&r.entries)),
            n = escape(name)
        );
    }
    html.push_str("</html>\n");
    let html_file = dir.join("summary.html");
    std::fs::write(&html_file, html).with_context(|| format!("writing {}", html_file.display()))?;
    print_summary(&overall);
    println!("\nsummary: {}", html_file.display());
    Ok(())
}

/// Prints the overall summary table.
fn print_summary(summary: &serde_json::Value) {
    println!(
        "\n{:<24} {:>5} {:>6} {:>5} {:>7} {:>9} {:>8} {:>8} {:>8} {:>7} {:>7}",
        "type",
        "count",
        "failed",
        "size",
        "shifted",
        "identical",
        "exact",
        "toler.",
        "neighb.",
        "colour",
        "regions"
    );
    for row in summary.as_array().into_iter().flatten() {
        println!(
            "{:<24} {:>5} {:>6} {:>5} {:>7} {:>9} {:>8.4} {:>8.4} {:>8.4} {:>7.2} {:>7.1}",
            row["type"].as_str().unwrap_or_default(),
            row["diagrams"],
            row["failed"],
            row["sameSize"],
            row["shifted"],
            row["identical"],
            row["meanExact"].as_f64().unwrap_or(0.0),
            row["meanWithinTolerance"].as_f64().unwrap_or(0.0),
            row["meanNeighbourhood"].as_f64().unwrap_or(0.0),
            row["meanColourDelta"].as_f64().unwrap_or(0.0),
            row["meanShapeRegions"].as_f64().unwrap_or(0.0),
        );
    }
}

/// The default output directory, `target/ea`.
pub(crate) fn default_out() -> Result<PathBuf> {
    Ok(crate::showcase::target_dir(&workspace_root())?.join("ea"))
}
