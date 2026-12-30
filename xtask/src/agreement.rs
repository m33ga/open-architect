//! `cargo xtask agreement`: checks that the canvas painter of the desktop
//! application and the raster back end agree (D-05, NFR-041 to NFR-045).
//!
//! The desktop crate's `agreement_fixtures` example writes, for every sample
//! diagram (the scenes of `tests/fidelity/scenes/`), the display list exactly
//! as the bridge sends it to the web view and the raster back end's PNG of
//! the same list at 100, 125, 150 and 200 percent, into `target/agreement/`.
//! The front end test `apps/desktop/src/canvas/agreement.browser.ts` then
//! paints each display list in a real Chromium engine and compares it with
//! the PNGs.

use std::path::Path;

use anyhow::{Context, Result};

use crate::check::{cargo, ensure_node_modules, npm, step};
use crate::showcase::target_dir;
use crate::workspace_root;

/// Builds the front end, then writes the fixtures and runs the browser test.
pub(crate) fn run() -> Result<()> {
    let root = workspace_root();
    let desktop = root.join("apps").join("desktop");
    ensure_node_modules(&desktop)?;
    // The desktop crate embeds the built front end, so it must exist.
    step(
        "front end: npm run build",
        npm(&desktop).args(["run", "build"]),
    )?;
    check(&root)
}

/// Writes the fixtures and runs the browser test. The front end must be
/// built.
pub(crate) fn check(root: &Path) -> Result<()> {
    let _lock = crate::heavy::acquire("agreement")?;
    let desktop = root.join("apps").join("desktop");
    let out = target_dir(root)?.join("agreement");
    if out.exists() {
        std::fs::remove_dir_all(&out).with_context(|| format!("clearing {}", out.display()))?;
    }
    step(
        "agreement fixtures",
        cargo(root)
            .args([
                "run",
                "--quiet",
                "--locked",
                "-p",
                "open-architect-desktop",
                "--example",
                "agreement_fixtures",
                "--",
            ])
            .arg(&out),
    )?;
    step(
        "front end: npm run test:agreement",
        npm(&desktop)
            .args(["run", "test:agreement"])
            .env("OA_AGREEMENT_DIR", &out),
    )
    .with_context(|| report_hint(&out))?;
    println!("\n{}", report_hint(&out));
    Ok(())
}

fn report_hint(out: &Path) -> String {
    format!(
        "agreement measurements: {}",
        out.join("report.json").display()
    )
}
