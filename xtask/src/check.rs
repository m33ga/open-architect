//! The local quality gate (decision D-11, NFR-142, NFR-143, NFR-145).

use std::cell::RefCell;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

use crate::{agreement, e2e, heavy, site, workspace_root};

/// Runs every check in order and stops at the first failure.
///
/// The front end is built before the Rust checks because the desktop crate
/// embeds the built front end at compile time.
pub(crate) fn run(skip_deny: bool) -> Result<()> {
    let root = workspace_root();
    let desktop = root.join("apps").join("desktop");
    let started = Instant::now();

    ensure_node_modules(&desktop)?;
    for script in ["typecheck", "lint", "format:check", "test", "build"] {
        step(
            &format!("front end: npm run {script}"),
            npm(&desktop).args(["run", script]),
        )?;
    }

    // The website: documentation sync, type check, build and link check
    // (under a minute; offline, so the gate needs no network).
    site::run(true)?;

    step("rustfmt", cargo(&root).args(["fmt", "--all", "--check"]))?;
    step(
        "clippy",
        cargo(&root).args([
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ]),
    )?;
    step(
        "tests",
        cargo(&root).args(["test", "--workspace", "--locked"]),
    )?;
    // The agreement and end to end steps drive a browser and a window:
    // one at a time on the machine (the heavy work lock).
    let lock = heavy::acquire("check")?;
    agreement::check(&root)?;
    if cfg!(windows) {
        let started_e2e = Instant::now();
        e2e::run(e2e::Build::AppOnly)?;
        record(
            "desktop end to end test (build included above)",
            started_e2e.elapsed(),
        );
    } else {
        // The scripts drive the application through the DevTools protocol
        // of WebView2, which only the Windows web view offers; WebKitGTK and
        // WKWebView have no equivalent (docs/decisions/0011).
        println!(
            "\n==> desktop end to end test: skipped, it drives the WebView2 web view, which only \
             Windows has"
        );
    }
    drop(lock);
    deny(&root, skip_deny)?;

    println!("\nquality gate passed in {:.0?}", started.elapsed());
    print_timings();
    Ok(())
}

thread_local! {
    /// How long each step of this run took, in order.
    static TIMINGS: RefCell<Vec<(String, Duration)>> = const { RefCell::new(Vec::new()) };
}

/// Remembers how long a step took.
fn record(name: &str, took: Duration) {
    TIMINGS.with(|t| t.borrow_mut().push((name.to_owned(), took)));
}

/// Prints how long each step took, slowest marked, so a slow gate shows
/// where its time goes.
fn print_timings() {
    TIMINGS.with(|t| {
        let t = t.borrow();
        let slowest = t.iter().map(|(_, d)| *d).max().unwrap_or_default();
        println!("\nstep timings:");
        for (name, took) in t.iter() {
            let mark = if *took == slowest { "  <- slowest" } else { "" };
            println!("  {took:>8.1?}  {name}{mark}");
        }
    });
}

fn deny(root: &Path, skip_deny: bool) -> Result<()> {
    let installed = cargo(root)
        .args(["deny", "--version"])
        .output()
        .is_ok_and(|output| output.status.success());
    if installed {
        return step("cargo deny", cargo(root).args(["deny", "check"]));
    }
    if skip_deny {
        println!("\n==> cargo deny: skipped (--skip-deny); the dependency audit did not run");
        return Ok(());
    }
    bail!(
        "cargo-deny is not installed, so the dependency audit cannot run.\n\
         Install it with `cargo install cargo-deny --locked`, or pass --skip-deny to \
         run the rest of the gate without it."
    )
}

pub(crate) fn ensure_node_modules(desktop: &Path) -> Result<()> {
    if desktop
        .join("node_modules")
        .join(".package-lock.json")
        .is_file()
    {
        return Ok(());
    }
    step("front end: npm ci", npm(desktop).arg("ci"))
}

pub(crate) fn step(name: &str, command: &mut Command) -> Result<()> {
    println!("\n==> {name}");
    let started = Instant::now();
    let status = command
        .status()
        .with_context(|| format!("starting `{name}`; is the tool installed and on PATH?"))?;
    let took = started.elapsed();
    record(name, took);
    println!("--- {name}: {took:.1?}");
    if !status.success() {
        bail!("`{name}` failed ({status})");
    }
    Ok(())
}

pub(crate) fn cargo(dir: &Path) -> Command {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut command = Command::new(cargo);
    command.current_dir(dir);
    command
}

/// `npm` is a batch file on Windows, which `Command` only finds by its full
/// name.
pub(crate) fn npm(dir: &Path) -> Command {
    let mut command = Command::new(if cfg!(windows) { "npm.cmd" } else { "npm" });
    command.current_dir(dir);
    command
}
