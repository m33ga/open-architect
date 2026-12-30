//! `cargo xtask fuzz`: a long, seeded random sequence of edits, undos and
//! redos on the debug desktop application (`apps/desktop/e2e/fuzz.e2e.mjs`),
//! after which the repository integrity check must find the project clean
//! and the diagram on screen must equal its export.

use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::check::ensure_node_modules;
use crate::e2e::{App, Build, check_pixels, cli, executable, free_port};
use crate::showcase::target_dir;
use crate::workspace_root;

/// Runs `steps` random actions from `seed`.
pub(crate) fn run(build: Build, steps: u32, seed: u32) -> Result<()> {
    let _lock = crate::heavy::acquire("fuzz")?;
    let root = workspace_root();
    let desktop = root.join("apps").join("desktop");
    ensure_node_modules(&desktop)?;
    crate::e2e::build_app(&root, build)?;
    let target = target_dir(&root)?;
    let exe = executable(&target);
    let out = target.join("fuzz");
    if out.exists() {
        std::fs::remove_dir_all(&out).with_context(|| format!("clearing {}", out.display()))?;
    }
    std::fs::create_dir_all(&out)?;
    let project = out.join("Fuzz.qea");
    let port = free_port()?;
    println!("\n==> random editing of {steps} steps from seed {seed} on port {port}");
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
    let output = Command::new("node")
        .arg(desktop.join("e2e").join("fuzz.e2e.mjs"))
        .current_dir(&desktop)
        .env("OA_E2E_PORT", port.to_string())
        .env("OA_E2E_PROJECT", &project)
        .env("OA_E2E_OUT", &out)
        .env("OA_FUZZ_STEPS", steps.to_string())
        .env("OA_FUZZ_SEED", seed.to_string())
        .stderr(Stdio::inherit())
        .output()
        .context("running node; is Node.js installed?")?;
    drop(app);
    if !output.status.success() {
        bail!(
            "the random editing failed ({}) with seed {seed}; see {}",
            output.status,
            out.display()
        );
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout
        .lines()
        .rev()
        .find(|l| l.starts_with('{'))
        .context("the random editing printed no result")?;
    let result: Value = serde_json::from_str(line).context("reading the result")?;
    cli(&root, &["check", &project.to_string_lossy()])
        .with_context(|| format!("the integrity check after seed {seed}"))?;
    check_pixels(&root, &project, "Model/Fuzz/Random", &out, &result, true)
        .with_context(|| format!("the picture after seed {seed}"))?;
    println!(
        "random editing passed: {} steps from seed {seed}, {}",
        steps, result["counts"]
    );
    Ok(())
}
