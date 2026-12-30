//! `cargo xtask e2e`: drives the built desktop application end to end
//! (D-12) and checks what it stored.
//!
//! 1. Builds the application (`npm run tauri build -- --debug --no-bundle`)
//!    unless `--no-build` is given.
//! 2. Starts it with the web view's `DevTools` protocol on a free local port
//!    and a fresh web view profile under `target/e2e/`.
//! 3. Runs `apps/desktop/e2e/editing.e2e.mjs`, which creates a project,
//!    adds a package and a class diagram, drops two classes, connects
//!    them, renames one in place, adds an attribute in the Inspector, moves
//!    a class, undoes and redoes the move, closes and reopens the project,
//!    and captures the diagram's canvas pixels at 100 percent.
//!    Then `apps/desktop/e2e/features.e2e.mjs` drives the live drag
//!    preview, the Quick Linker, copy and paste, label dragging, autosize
//!    and arrow key selection on a second project, undoes all of it, and
//!    the integrity check must find that project clean.
//!    Last, `apps/desktop/e2e/agents.e2e.mjs` switches agents on, starts
//!    `open-architect-desktop mcp` as an MCP client would, and checks that
//!    the agent's calls change the open diagram live, that a deletion is
//!    confirmed in the window, and that undoing agent changes works.
//!    Finally `apps/desktop/e2e/screens.e2e.mjs` tours every major screen
//!    of the shell in the light and the dark theme (decision 0012), saves
//!    the screenshots to `target/e2e/screens/` and fails when a screen
//!    overflows the window at 1280 by 720 or at a small window size.
//! 4. Stops the application and checks the stored model with
//!    `open-architect show --json`, and the captured pixels against
//!    `open-architect export` of the same diagram at 100 percent.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

use crate::check::{cargo, ensure_node_modules, npm, step};
use crate::showcase::target_dir;
use crate::workspace_root;

/// Largest difference of a pixel's channels that still counts as equal on
/// an edge (decision 0002: the two rasterizers' anti-aliasing differs).
const EDGE_TOLERANCE: u8 = 96;
/// Share of pixels allowed beyond the edge tolerance.
const OUTLIERS: f64 = 0.002;
/// Largest mean channel difference over the region.
const MEAN_LIMIT: f64 = 1.5;

/// Kills the application when the check ends, whatever happens.
pub(crate) struct App(Child);

impl App {
    /// Starts the application.
    pub(crate) fn start(command: &mut Command) -> Result<Self> {
        Ok(Self(
            command
                .spawn()
                .context("starting the desktop application")?,
        ))
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(crate) fn free_port() -> Result<u16> {
    // An elevated process, as on the hosted Windows runners, makes WebView2
    // ignore WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS. There the port comes
    // from a machine policy written before the run, and is named here.
    if let Ok(port) = std::env::var("OA_E2E_DEBUG_PORT") {
        return port
            .parse()
            .with_context(|| format!("OA_E2E_DEBUG_PORT is not a port: {port}"));
    }
    let listener = TcpListener::bind("127.0.0.1:0").context("finding a free local port")?;
    Ok(listener.local_addr()?.port())
}

pub(crate) fn executable(target: &Path) -> PathBuf {
    let name = if cfg!(windows) {
        "open-architect-desktop.exe"
    } else {
        "open-architect-desktop"
    };
    target.join("debug").join(name)
}

/// Runs the command line front end and returns its standard output.
pub(crate) fn cli(root: &Path, args: &[&str]) -> Result<String> {
    let output = cargo(root)
        .args(["run", "--quiet", "--locked", "-p", "oa-cli", "--"])
        .args(args)
        .output()
        .context("running open-architect")?;
    ensure!(
        output.status.success(),
        "open-architect {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn show(root: &Path, project: &Path, item: &str) -> Result<Value> {
    let text = cli(root, &["show", &project.to_string_lossy(), item, "--json"])?;
    serde_json::from_str(&text).with_context(|| format!("reading `show {item}`"))
}

fn names(list: &Value) -> Vec<String> {
    list.as_array().map_or_else(Vec::new, |items| {
        items
            .iter()
            .filter_map(|i| i["name"].as_str().map(str::to_owned))
            .collect()
    })
}

/// Checks the stored model against what the test did.
fn check_model(root: &Path, project: &Path, result: &Value) -> Result<()> {
    let customer = show(root, project, "Model/Shop/Customer")?;
    let attributes = &customer["attributes"];
    ensure!(
        attributes[0]["name"] == "id" && attributes[0]["type"] == "String",
        "Customer should have the attribute id: String, has {attributes}"
    );
    let second = result["second"].as_str().unwrap_or_default();
    let links = &customer["connectors"];
    ensure!(
        links.as_array().is_some_and(|l| l.len() == 1)
            && links[0]["type"] == "Association"
            && links[0]["other"]["name"] == second,
        "Customer should have one association to {second}, has {links}"
    );
    let diagram = show(root, project, "Model/Shop/Orders")?;
    let objects = &diagram["objects"];
    let mut placed: Vec<String> = objects.as_array().map_or_else(Vec::new, |o| {
        o.iter()
            .filter_map(|o| o["element"]["name"].as_str().map(str::to_owned))
            .collect()
    });
    placed.sort();
    let mut expected = vec!["Customer".to_owned(), second.to_owned()];
    expected.sort();
    ensure!(
        placed == expected,
        "the diagram should show {expected:?}, shows {placed:?}"
    );
    ensure!(
        diagram["links"].as_array().is_some_and(|l| l.len() == 1),
        "the diagram should show one connector, shows {}",
        diagram["links"]
    );
    let moved = objects
        .as_array()
        .and_then(|o| o.iter().find(|o| o["element"]["name"] == second))
        .context("the moved class is not on the diagram")?;
    ensure!(
        moved["x"] == result["moved"]["x"] && moved["y"] == result["moved"]["y"],
        "the redone move should be stored at {}, is at ({}, {})",
        result["moved"],
        moved["x"],
        moved["y"]
    );
    let shop = show(root, project, "Model/Shop")?;
    ensure!(
        names(&shop["children"]).contains(&"Orders".to_owned()),
        "the package Shop should hold the diagram Orders: {shop}"
    );
    Ok(())
}

/// Compares the captured canvas pixels with the exported image of
/// `diagram` (a Browser path) at the display's scale. With `cropped`, the
/// capture may be smaller than the export (a diagram larger than the
/// view); the pixels both have are compared.
pub(crate) fn check_pixels(
    root: &Path,
    project: &Path,
    diagram: &str,
    out: &Path,
    result: &Value,
    cropped: bool,
) -> Result<()> {
    let png = out.join("export.png");
    let ratio = result["ratio"].as_f64().unwrap_or(1.0);
    cli(
        root,
        &[
            "export",
            &project.to_string_lossy(),
            "--diagram",
            diagram,
            "--scale",
            &ratio.to_string(),
            // The canvas shows the diagram without the frame.
            "--no-frame",
            // The canvas draws grey-scale text (decision 0007) and scales
            // the 100 percent text layout to the display.
            "--text-smoothing",
            "grayscale",
            "--text-layout",
            "scaled",
            "-o",
            &png.to_string_lossy(),
        ],
    )?;
    let decoder = png::Decoder::new(std::io::BufReader::new(
        std::fs::File::open(&png).context("opening the exported image")?,
    ));
    let mut reader = decoder.read_info().context("reading the exported image")?;
    let mut reference = vec![0; reader.output_buffer_size().unwrap_or(0)];
    let info = reader
        .next_frame(&mut reference)
        .context("decoding the exported image")?;
    let channels = info.color_type.samples();
    let (width, height) = (info.width as usize, info.height as usize);
    let canvas = std::fs::read(out.join("canvas.rgba")).context("reading the canvas pixels")?;
    let cw = usize::try_from(result["width"].as_u64().unwrap_or(0))?;
    let ch = usize::try_from(result["height"].as_u64().unwrap_or(0))?;
    // The export rounds its size up, the canvas capture down; compare the
    // pixels both have.
    ensure!(
        (cropped && cw <= width + 1 && ch <= height + 1)
            || (width.abs_diff(cw) <= 1 && height.abs_diff(ch) <= 1),
        "the canvas showed {cw} x {ch} pixels, the export has {width} x {height}"
    );
    let (stride, width, height) = (width, width.min(cw), height.min(ch));
    let mut outliers = 0_usize;
    let mut total = 0_u64;
    for y in 0..height {
        for x in 0..width {
            let r = (y * stride + x) * channels;
            let c = (y * cw + x) * 4;
            let diff = (0..3)
                .map(|k| reference[r + k].abs_diff(canvas[c + k]))
                .max()
                .unwrap_or(0);
            total += u64::from(diff);
            if diff > EDGE_TOLERANCE {
                outliers += 1;
            }
        }
    }
    let pixels = (width * height).max(1);
    #[expect(clippy::cast_precision_loss, reason = "pixel counts are small")]
    let (mean, share) = (
        total as f64 / pixels as f64,
        outliers as f64 / pixels as f64,
    );
    println!(
        "canvas against export: mean difference {mean:.3}, {outliers} pixels beyond {EDGE_TOLERANCE}"
    );
    ensure!(
        mean <= MEAN_LIMIT && share <= OUTLIERS,
        "the diagram on screen differs from its export: mean difference {mean:.3}, \
         {outliers} of {pixels} pixels beyond {EDGE_TOLERANCE}; see {}",
        out.display()
    );
    Ok(())
}

/// How the application is built before the test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Build {
    /// Use the last build.
    No,
    /// Build the front end and the application.
    Full,
    /// Build the application only: the gate built the front end already.
    AppOnly,
}

/// Builds the debug application as `build` asks.
pub(crate) fn build_app(root: &Path, build: Build) -> Result<()> {
    let desktop = root.join("apps").join("desktop");
    let tauri = ["run", "tauri", "build", "--", "--debug", "--no-bundle"];
    match build {
        Build::No => {}
        Build::Full => step(
            "desktop: npm run tauri build -- --debug --no-bundle",
            npm(&desktop).args(tauri),
        )?,
        Build::AppOnly => {
            // A configuration file rather than inline JSON: npm runs through
            // cmd.exe on Windows, which mangles quotes.
            let config = target_dir(root)?.join("tauri-no-frontend-build.json");
            std::fs::write(&config, r#"{"build":{"beforeBuildCommand":""}}"#)?;
            step(
                "desktop: debug build of the application (front end built above)",
                npm(&desktop).args(tauri).arg("--config").arg(&config),
            )?;
        }
    }
    Ok(())
}

/// Runs one browser script of `apps/desktop/e2e` against the application
/// listening on `port`, with its own project file. Every script gets the
/// shared output directory, the executable and the agents directory of the
/// run; a script uses what it needs.
fn browser_script(
    desktop: &Path,
    name: &str,
    port: u16,
    project: &Path,
    out: &Path,
    exe: &Path,
) -> Result<std::process::ExitStatus> {
    Command::new("node")
        .arg(desktop.join("e2e").join(name))
        .current_dir(desktop)
        .env("OA_E2E_PORT", port.to_string())
        .env("OA_E2E_PROJECT", project)
        .env("OA_E2E_OUT", out)
        .env("OA_E2E_EXE", exe)
        .env("OA_AGENTS_DIR", out.join("agents"))
        .stderr(Stdio::inherit())
        .status()
        .context("running node; is Node.js installed?")
}

/// Builds and starts the application, runs the browser scripts and checks
/// the results.
pub(crate) fn run(build: Build) -> Result<()> {
    let _lock = crate::heavy::acquire("e2e")?;
    let root = workspace_root();
    let desktop = root.join("apps").join("desktop");
    ensure_node_modules(&desktop)?;
    build_app(&root, build)?;
    let target = target_dir(&root)?;
    let exe = executable(&target);
    ensure!(
        exe.is_file(),
        "{} does not exist; run without --no-build first",
        exe.display()
    );
    let out = target.join("e2e");
    if out.exists() {
        std::fs::remove_dir_all(&out).with_context(|| format!("clearing {}", out.display()))?;
    }
    std::fs::create_dir_all(&out)?;
    let project = out.join("E2E.qea");
    let port = free_port()?;
    println!("\n==> desktop end to end test on port {port}");
    let app_log = std::fs::File::create(out.join("app.log")).context("creating app.log")?;
    let app = App(Command::new(&exe)
        .env(
            "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
            format!("--remote-debugging-port={port}"),
        )
        .env("WEBVIEW2_USER_DATA_FOLDER", out.join("webview"))
        // The agent settings, token and endpoint record of this run only.
        .env("OA_AGENTS_DIR", out.join("agents"))
        // What the application prints, kept as evidence when a run fails.
        .stdout(app_log.try_clone()?)
        .stderr(app_log)
        .spawn()
        .with_context(|| format!("starting {}", exe.display()))?);
    let script = desktop.join("e2e").join("editing.e2e.mjs");
    let output = Command::new("node")
        .arg(&script)
        .current_dir(&desktop)
        .env("OA_E2E_PORT", port.to_string())
        .env("OA_E2E_PROJECT", &project)
        .env("OA_E2E_OUT", &out)
        .stderr(Stdio::inherit())
        .output()
        .context("running node; is Node.js installed?")?;
    if !output.status.success() {
        bail!(
            "the end to end script failed ({}); screenshots are in {}",
            output.status,
            out.display()
        );
    }
    // The direct manipulation of decision 0008, on a project of its own.
    let features = out.join("Features.qea");
    let second = browser_script(&desktop, "features.e2e.mjs", port, &features, &out, &exe)?;
    // Agents in the application (decision 0010), on a third project.
    let agents = out.join("Agents.qea");
    let third = browser_script(&desktop, "agents.e2e.mjs", port, &agents, &out, &exe)?;
    // The screen tour of the shell (decision 0012), on a fourth project.
    let screens = out.join("Screens.qea");
    let fourth = browser_script(&desktop, "screens.e2e.mjs", port, &screens, &out, &exe)?;
    drop(app);
    if !third.success() {
        bail!(
            "the agents script failed ({third}); screenshots are in {}",
            out.display()
        );
    }
    if !second.success() {
        bail!(
            "the features script failed ({second}); screenshots are in {}",
            out.display()
        );
    }
    if !fourth.success() {
        bail!(
            "the screen tour failed ({fourth}); screenshots are in {}",
            out.join("screens").display()
        );
    }
    // Every edit and its undo left a consistent repository.
    cli(&root, &["check", &features.to_string_lossy()])?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout
        .lines()
        .rev()
        .find(|l| l.starts_with('{'))
        .context("the end to end script printed no result")?;
    let result: Value = serde_json::from_str(line).context("reading the script result")?;
    check_model(&root, &project, &result)?;
    check_pixels(&root, &project, "Model/Shop/Orders", &out, &result, false)?;
    println!(
        "desktop end to end test passed; screenshots in {}",
        out.display()
    );
    Ok(())
}
