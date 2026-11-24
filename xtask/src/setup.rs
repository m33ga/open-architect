//! One time developer setup: git hooks and front end dependencies.

use std::process::Command;

use anyhow::{Context, Result, bail};

use crate::check::npm;
use crate::workspace_root;

/// Directory of the tracked git hooks, relative to the workspace root.
const HOOKS_DIR: &str = ".githooks";

/// Points `core.hooksPath` at the tracked hooks and installs the front end
/// dependencies.
pub(crate) fn run() -> Result<()> {
    let root = workspace_root();

    let status = Command::new("git")
        .current_dir(&root)
        .args(["config", "core.hooksPath", HOOKS_DIR])
        .status()
        .context("starting git; is it installed and on PATH?")?;
    if !status.success() {
        bail!("`git config core.hooksPath {HOOKS_DIR}` failed ({status})");
    }
    make_hooks_executable(&root.join(HOOKS_DIR))?;
    println!("git hooks installed from {HOOKS_DIR}/ (commit-msg, pre-push)");

    let desktop = root.join("apps").join("desktop");
    let status = npm(&desktop)
        .arg("ci")
        .status()
        .context("starting npm; is Node.js installed and on PATH?")?;
    if !status.success() {
        bail!("`npm ci` in apps/desktop failed ({status})");
    }
    println!("front end dependencies installed");
    println!("\nsetup complete; run `cargo xtask check` to run the quality gate");
    Ok(())
}

#[cfg(unix)]
fn make_hooks_executable(dir: &std::path::Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    for entry in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        if path.is_file() {
            let mut permissions = std::fs::metadata(&path)?.permissions();
            permissions.set_mode(permissions.mode() | 0o755);
            std::fs::set_permissions(&path, permissions)
                .with_context(|| format!("making {} executable", path.display()))?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
#[expect(
    clippy::unnecessary_wraps,
    reason = "same signature as the Unix version"
)]
fn make_hooks_executable(_dir: &std::path::Path) -> Result<()> {
    // Git for Windows runs hooks through its bundled shell and ignores the
    // executable bit.
    Ok(())
}
