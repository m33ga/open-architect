//! The local quality gate (decision D-11, NFR-142, NFR-143, NFR-145).

use std::path::Path;
use std::process::Command;
use std::time::Instant;

use anyhow::{Context, Result, bail};

use crate::{agreement, e2e, workspace_root};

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
    agreement::check(&root)?;
    e2e::run(true)?;
    deny(&root, skip_deny)?;

    println!("\nquality gate passed in {:.0?}", started.elapsed());
    Ok(())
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
    let status = command
        .status()
        .with_context(|| format!("starting `{name}`; is the tool installed and on PATH?"))?;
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
