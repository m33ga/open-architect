//! Developer tasks for Open Architect, run as `cargo xtask <task>`.
//!
//! - `check` runs the complete local quality gate (decision D-11, NFR-145).
//! - `setup` installs the git hooks and the front end dependencies.
//! - `commit-msg` validates a commit message file; the `commit-msg` hook
//!   calls it (NFR-146).
//! - `showcase` renders the fidelity showcase scenes to `target/showcase`.
//! - `agreement` checks that the canvas painter and the raster back end
//!   agree on the fidelity scenes.
//! - `e2e` drives the built desktop application end to end; `check` runs
//!   it after the agreement test.
//! - `perf` measures the release build of the desktop application.
//! - `fuzz` edits at random in the debug desktop application and checks
//!   the project's integrity and the picture.
//! - `mcp-conformance` runs the official MCP conformance suite and the MCP
//!   Inspector CLI against the MCP server.
//! - `mcp-eval` runs the MCP evaluation suite against a live model through
//!   Claude Code, when it is installed.
//! - `dist` builds the installers of one platform as a release does;
//!   `smoke` installs and checks them; `release-assets` writes the updater
//!   manifest, registry entry and checksums of a release; `notices`
//!   generates the third party notices; `version` prints or sets the one
//!   version (docs/decisions/0011).
//! - `site` builds and checks the website in `site/`; `check` runs it
//!   offline.
//! - `ea` is the Enterprise Architect reference harness (Windows with
//!   Enterprise Architect only; see CONTRIBUTING.md).
//!
//! Tasks that drive a window, a browser or Enterprise Architect hold the
//! machine wide heavy work lock (`heavy`).

mod agreement;
mod check;
mod commit_msg;
mod dist;
mod e2e;
mod ea;
mod fuzz;
mod heavy;
mod layering;
mod mcp_conformance;
mod mcp_eval;
mod notices;
mod perf;
mod release;
mod setup;
mod showcase;
mod site;
mod smoke;
mod version;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "cargo xtask", about = "Open Architect developer tasks")]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

#[derive(Debug, Subcommand)]
enum Task {
    /// Run the complete quality gate: formatting, lints, tests and the
    /// dependency audit for Rust, and type check, lint, format check, unit
    /// tests and build for the front end.
    Check {
        /// Skip `cargo deny` instead of failing when it is not installed.
        #[arg(long)]
        skip_deny: bool,
    },
    /// Point git at the tracked hooks in `.githooks/` and install the front
    /// end dependencies.
    Setup,
    /// Validate a commit message file against Conventional Commits.
    CommitMsg {
        /// Path of the file holding the message, as passed to the hook.
        file: PathBuf,
    },
    /// Check the crate dependency direction only.
    Layering,
    /// Render every scene in `tests/fidelity/scenes/` to
    /// `target/showcase/<name>.png` and `.svg`.
    Showcase {
        /// Bitmap scale (1 is 100 percent).
        #[arg(long, default_value_t = 1.0)]
        scale: f64,
        /// Use only the bundled fonts instead of preferring installed ones.
        #[arg(long)]
        bundled_fonts: bool,
    },
    /// Check that the canvas painter of the desktop application and the
    /// raster back end agree on every scene in `tests/fidelity/scenes/`, in
    /// a real Chromium engine (`OA_AGREEMENT_CHANNEL`, default `msedge`).
    Agreement,
    /// Drive the built desktop application end to end: create a project,
    /// edit a class diagram, undo, redo, reopen, and check the stored model
    /// and the diagram's pixels.
    E2e {
        /// Use the existing debug build instead of building it first.
        #[arg(long)]
        no_build: bool,
    },
    /// Drive the debug application through a long, seeded random sequence
    /// of edits, undos and redos, then check the integrity of the project
    /// and that the diagram on screen equals its export.
    Fuzz {
        /// Use the existing debug build instead of building it first.
        #[arg(long)]
        no_build: bool,
        /// Number of random actions.
        #[arg(long, default_value_t = 200)]
        steps: u32,
        /// Seed of the random sequence, to replay a failure.
        #[arg(long, default_value_t = 1)]
        seed: u32,
    },
    /// Measure input to paint latency, command round trips and open times
    /// of the release build on small, large and 50,000 element projects.
    Perf {
        /// Use the existing release build instead of building it first.
        #[arg(long)]
        no_build: bool,
        /// Comma separated fixtures to measure: small, large, model50k.
        #[arg(long)]
        only: Option<String>,
    },
    /// Run the official MCP conformance suite (2026-07-28 and 2025-11-25
    /// requirements) and the MCP Inspector CLI against the MCP server.
    /// Needs Node.js; fetches the pinned packages with npx on first use.
    McpConformance,
    /// Run the MCP evaluation suite against a live model through Claude
    /// Code (`claude -p`), with Claude Code's own credentials; skips when
    /// `claude` is not installed.
    McpEval {
        /// Comma separated task identifiers; every task when omitted.
        #[arg(long)]
        tasks: Option<String>,
        /// The model, as `claude --model` takes it.
        #[arg(long)]
        model: Option<String>,
        /// Most agent turns per task.
        #[arg(long, default_value_t = 40)]
        max_turns: u32,
    },
    /// Build the installers of one platform as a release does, into
    /// `target/dist/out/` with release names, the MCP Bundle and
    /// `SHA256SUMS.txt`. Signs only when the signing variables are set
    /// (docs/releasing.md).
    Dist {
        /// Rust target triple, or `universal-apple-darwin`; this machine's
        /// when omitted.
        #[arg(long)]
        target: Option<String>,
        /// Comma separated Tauri bundle types; all of the platform's when
        /// omitted (Windows `nsis,msi`, macOS `app,dmg`, Linux
        /// `appimage,deb,rpm`).
        #[arg(long)]
        bundles: Option<String>,
    },
    /// Install the bundles `dist` built and check the installed program:
    /// `--version`, an MCP handshake with both executables and, on Windows,
    /// a clean uninstall.
    Smoke {
        /// Directory holding the bundles; `target/dist/out` when omitted.
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    /// Write `latest.json`, `server.json` and `SHA256SUMS.txt` for the
    /// installers of every platform collected in DIR.
    ReleaseAssets {
        /// Directory holding every platform's `dist` output.
        dir: PathBuf,
        /// Release notes for the updater manifest.
        #[arg(long)]
        notes: Option<PathBuf>,
        /// Also render the package manager manifests of `packaging/` here.
        #[arg(long)]
        manifests: Option<PathBuf>,
    },
    /// Write the third party notices (fonts, JavaScript packages, Rust
    /// crates); needs cargo-about.
    Notices {
        /// Output file; `target/THIRD-PARTY-NOTICES.txt` when omitted.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Build the website in `site/` (landing page and documentation) and
    /// check it: content sync, type check, static build and every internal
    /// link. Output in `site/dist/`.
    Site {
        /// Do not ask GitHub for the latest release; the download section
        /// then says that no release is available.
        #[arg(long)]
        offline: bool,
    },
    /// Print the version, after checking that every file repeating it
    /// agrees, or set a new version everywhere.
    Version {
        /// The new version, such as 1.2.0 or 1.2.0-beta.1.
        new: Option<String>,
    },
    /// The Enterprise Architect reference harness: drive a local
    /// Enterprise Architect to measure Open Architect against it. Windows
    /// only; needs Enterprise Architect.
    Ea {
        #[command(subcommand)]
        command: ea::Command,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.task {
        Task::Check { skip_deny } => check::run(skip_deny),
        Task::Setup => setup::run(),
        Task::CommitMsg { file } => commit_msg_hook(&file),
        Task::Layering => layering::check_workspace(),
        Task::Showcase {
            scale,
            bundled_fonts,
        } => showcase::run(scale, bundled_fonts),
        Task::Agreement => agreement::run(),
        Task::E2e { no_build } => e2e::run(if no_build {
            e2e::Build::No
        } else {
            e2e::Build::Full
        }),
        Task::Perf { no_build, only } => perf::run(!no_build, only.as_deref()),
        Task::McpConformance => mcp_conformance::run(),
        Task::McpEval {
            tasks,
            model,
            max_turns,
        } => mcp_eval::run(tasks.as_deref(), model.as_deref(), max_turns),
        Task::Fuzz {
            no_build,
            steps,
            seed,
        } => fuzz::run(
            if no_build {
                e2e::Build::No
            } else {
                e2e::Build::Full
            },
            steps,
            seed,
        ),
        Task::Dist { target, bundles } => dist::run(target.as_deref(), bundles.as_deref()),
        Task::Smoke { dir } => smoke::run(dir),
        Task::ReleaseAssets {
            dir,
            notes,
            manifests,
        } => release::run(&dir, notes.as_deref(), manifests.as_deref()),
        Task::Notices { out } => notices::run(out),
        Task::Site { offline } => site::run(offline),
        Task::Version { new } => version::run(new.as_deref()),
        Task::Ea { command } => ea::run(command),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn commit_msg_hook(file: &Path) -> Result<()> {
    let message = std::fs::read_to_string(file)
        .with_context(|| format!("reading commit message from {}", file.display()))?;
    commit_msg::validate(&message).map_err(|violation| {
        anyhow::anyhow!(
            "commit message rejected: {violation}\n\n\
             Use Conventional Commits: `type(scope)!: description`,\n\
             for example `feat(oa-geom): add rectangle union`.\n\
             Allowed types: {}.\n\
             The scope and `!` are optional; the header is at most {} characters.",
            commit_msg::TYPES.join(", "),
            commit_msg::MAX_HEADER_LEN
        )
    })
}

/// Root directory of the workspace.
pub(crate) fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one level below the workspace root")
        .to_path_buf()
}
