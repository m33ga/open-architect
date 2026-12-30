//! `cargo xtask perf`: measures the release build of the desktop
//! application on small, large and 50,000 element projects
//! (`docs/research/desktop-performance.md`).
//!
//! 1. Builds the release application (`npm run tauri build -- --no-bundle`)
//!    unless `--no-build` is given.
//! 2. Writes the measurement projects with `oa-app`'s `perf_model` example
//!    into `target/perf/models`, unless they are there already (delete the
//!    folder to write them again).
//!    `OA_PERF_EXE` names another build to measure, for example a copy of
//!    an earlier one for a before and after comparison.
//! 3. Starts the application with the web view's `DevTools` protocol and
//!    runs `apps/desktop/e2e/perf.mjs`, which drives it like a user and
//!    reads the latency probes of `src/canvas/perf.ts`.
//! 4. Prints a table and leaves `target/perf/perf.json` and screenshots.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

use crate::check::{cargo, ensure_node_modules, npm, step};
use crate::e2e::{App, free_port};
use crate::showcase::target_dir;
use crate::workspace_root;

fn cell(value: &Value) -> String {
    if value.is_null() {
        return "-".to_owned();
    }
    if let Some(n) = value.as_f64() {
        return format!("{n:.0}");
    }
    format!(
        "{} / {} / {}",
        value["median"]
            .as_f64()
            .map_or("-".into(), |v| format!("{v:.1}")),
        value["p95"]
            .as_f64()
            .map_or("-".into(), |v| format!("{v:.1}")),
        value["max"]
            .as_f64()
            .map_or("-".into(), |v| format!("{v:.1}")),
    )
}

fn print_table(results: &Value) {
    let rows: [(&str, &[&str]); 12] = [
        ("project open, session (ms)", &["projectOpenRust"]),
        ("project open, window (ms)", &["projectOpenWindow"]),
        ("tree expand (ms)", &["treeExpand"]),
        ("diagram open (ms)", &["diagramOpen"]),
        ("drag, input to paint", &["drag", "input"]),
        ("drag, frame interval", &["drag", "frames"]),
        ("drag commit round trip", &["drag", "command"]),
        ("resize, input to paint", &["resize", "input"]),
        ("rubber band, input to paint", &["rubberBand", "input"]),
        ("zoom, input to paint", &["zoom", "input"]),
        ("pan, input to paint", &["pan", "input"]),
        ("undo and redo round trip", &["undoRedo", "command"]),
    ];
    let extra: [(&str, &[&str]); 3] = [
        (
            "inspector typing, frame interval",
            &["inspectorTyping", "frames"],
        ),
        ("50,000 package expand (ms)", &["bulkExpand"]),
        ("50,000 Browser filter (ms)", &["bulkFilter"]),
    ];
    let Some(list) = results.as_array() else {
        return;
    };
    print!("\n| measurement (median / p95 / max ms) |");
    for r in list {
        print!(" {} |", r["fixture"].as_str().unwrap_or("?"));
    }
    println!();
    print!("|---|");
    for _ in list {
        print!("---|");
    }
    println!();
    for (label, keys) in rows.iter().chain(extra.iter()) {
        print!("| {label} |");
        for r in list {
            let mut v = r;
            for k in *keys {
                v = &v[*k];
            }
            print!(" {} |", cell(v));
        }
        println!();
    }
}

/// Writes the measurement projects unless they exist, and copies them to
/// the folder the measurement runs on; returns that folder.
fn projects(root: &Path, out: &Path) -> Result<PathBuf> {
    let models = out.join("models");
    std::fs::create_dir_all(&models)?;
    let written = ["small.qea", "large.qea", "model50k.qea"]
        .iter()
        .all(|f| models.join(f).is_file());
    if written {
        println!("\n==> measurement projects: reusing {}", models.display());
    } else {
        step(
            "measurement projects",
            cargo(root)
                .args([
                    "run",
                    "--quiet",
                    "--release",
                    "--locked",
                    "-p",
                    "oa-app",
                    "--example",
                    "perf_model",
                    "--",
                ])
                .arg(&models),
        )?;
    }
    // The measurement edits the projects; it works on fresh copies.
    // `OA_PERF_RUN` puts them on another disk: a commit waits for the disk
    // (SQLite's synchronous writes), so round trips depend on it.
    let run = std::env::var_os("OA_PERF_RUN").map_or_else(|| out.join("run"), PathBuf::from);
    std::fs::create_dir_all(&run)?;
    for file in ["small.qea", "large.qea", "model50k.qea"] {
        std::fs::copy(models.join(file), run.join(file))
            .with_context(|| format!("copying {file}"))?;
    }
    Ok(run)
}

/// Builds, starts and measures the application.
pub(crate) fn run(build: bool, only: Option<&str>) -> Result<()> {
    let _lock = crate::heavy::acquire("perf")?;
    let root = workspace_root();
    let desktop = root.join("apps").join("desktop");
    ensure_node_modules(&desktop)?;
    if build {
        step(
            "desktop: npm run tauri build -- --no-bundle",
            npm(&desktop).args(["run", "tauri", "build", "--", "--no-bundle"]),
        )?;
    }
    let target = target_dir(&root)?;
    let out = target.join("perf");
    let run = projects(&root, &out)?;
    let exe = std::env::var_os("OA_PERF_EXE").map_or_else(
        || {
            target.join("release").join(if cfg!(windows) {
                "open-architect-desktop.exe"
            } else {
                "open-architect-desktop"
            })
        },
        PathBuf::from,
    );
    ensure!(
        exe.is_file(),
        "{} does not exist; run without --no-build first",
        exe.display()
    );
    let port = free_port()?;
    println!("\n==> desktop performance measurement on port {port}");
    let app = App::start(
        Command::new(&exe)
            .env(
                "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
                format!("--remote-debugging-port={port}"),
            )
            .env("WEBVIEW2_USER_DATA_FOLDER", out.join("webview"))
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )?;
    let mut script = Command::new("node");
    script
        .arg(desktop.join("e2e").join("perf.mjs"))
        .current_dir(&desktop)
        .env("OA_PERF_PORT", port.to_string())
        .env("OA_PERF_DIR", &run)
        .env("OA_PERF_OUT", &out)
        .stderr(Stdio::inherit());
    if let Some(only) = only {
        script.env("OA_PERF_ONLY", only);
    }
    let output = script
        .output()
        .context("running node; is Node.js installed?")?;
    drop(app);
    if !output.status.success() {
        bail!(
            "the measurement script failed ({}); see {}",
            output.status,
            out.display()
        );
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout
        .lines()
        .rev()
        .find(|l| l.starts_with('['))
        .context("the measurement script printed no result")?;
    let results: Value = serde_json::from_str(line).context("reading the measurements")?;
    print_table(&results);
    println!("\nmeasurements in {}", out.join("perf.json").display());
    Ok(())
}
