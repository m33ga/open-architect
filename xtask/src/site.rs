//! `cargo xtask site`: builds the website in `site/` (the landing page and
//! the documentation read from `docs/`) and checks it: the content sync,
//! `astro check`, the static build with the documentation link validator,
//! and a check of every internal link of the built pages. The result is in
//! `site/dist/`; `npm run preview` in `site/` serves it.
//!
//! The gate runs it offline (`OA_SITE_OFFLINE=1`), so the download section
//! is built without asking GitHub for the latest release.

use std::time::Instant;

use anyhow::Result;

use crate::check::{npm, step};
use crate::workspace_root;

/// Installs the site's dependencies when they are missing, then builds and
/// checks the site.
pub(crate) fn run(offline: bool) -> Result<()> {
    let site = workspace_root().join("site");
    let started = Instant::now();
    if !site
        .join("node_modules")
        .join(".package-lock.json")
        .is_file()
    {
        step(
            "site: npm ci",
            npm(&site).args(["ci", "--no-audit", "--no-fund"]),
        )?;
    }
    let mut build = npm(&site);
    build.args(["run", "build"]);
    if offline {
        build.env("OA_SITE_OFFLINE", "1");
    }
    step("site: build, type check and link check", &mut build)?;
    println!(
        "site built in {:.0?}: {}",
        started.elapsed(),
        site.join("dist").display()
    );
    Ok(())
}
