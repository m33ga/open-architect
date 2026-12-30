//! `cargo xtask ea compare`: Enterprise Architect's images of a project's
//! diagrams against Open Architect's.
//!
//! 1. Enterprise Architect exports every diagram (`ea render`), at its own
//!    export settings ([`ExportSettings`]).
//! 2. Enterprise Architect exports its trial watermark on its own; for
//!    each image the watermark's phase is found ([`watermark`]).
//! 3. Open Architect exports the same diagrams with the `open-architect`
//!    command line at the same scale and frame setting, once on white and
//!    once on black paper, and the watermark is painted under its content
//!    ([`watermark::composite`]).
//! 4. Each pair is compared ([`diff`]); the images, the difference and
//!    overlay images and the report go to the output directory.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use super::Ea;
use super::diff::{self, overlay_image};
use super::geometry::Geometry;
use super::image::Image;
use super::render::{self, Rendered};
use super::report::{self, Entry, Outcome};
use super::settings::ExportSettings;
use super::watermark::{self, Watermark, composite};
use crate::check::cargo;
use crate::showcase::target_dir;
use crate::workspace_root;

/// The paper colour of both programs' images.
pub(crate) const PAPER: [u8; 3] = [255, 255, 255];

/// How many diagrams Open Architect exports and compares at once.
const PARALLEL_EXPORTS: usize = 3;

/// The outcome of comparing one project.
pub(crate) struct ProjectReport {
    /// The project's title (its file name).
    pub(crate) title: String,
    /// The compared diagrams.
    pub(crate) entries: Vec<Entry>,
}

/// How Open Architect exports: the scale and whether it draws the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct OaExport {
    /// `--scale`.
    pub(crate) scale: f64,
    /// `--frame`, or `--no-frame` when off.
    pub(crate) frame: bool,
}

/// What every comparison of one run shares: the export settings, the
/// trial watermark and the command line front end.
pub(crate) struct Session {
    settings: ExportSettings,
    export: OaExport,
    watermark: Option<Watermark>,
    exe: PathBuf,
    /// Reuse the images and watermark of an earlier run.
    reuse: bool,
}

impl Session {
    /// Captures the watermark into `dir` with Enterprise Architect's
    /// export `settings` and builds the command line front end. Open Architect exports at
    /// `scale`, or at Enterprise Architect's "Scale Saved Bitmaps" factor.
    /// With `reuse`, the watermark an earlier run captured into `dir` is
    /// read instead, and [`run`] reuses that run's images.
    pub(crate) fn start(
        ea: &Ea,
        dir: &Path,
        settings: ExportSettings,
        scale: Option<f64>,
        timeout: Duration,
        reuse: bool,
    ) -> Result<Self> {
        let export = OaExport {
            scale: scale.unwrap_or_else(|| settings.scale()),
            frame: settings.frame,
        };
        println!(
            "Enterprise Architect's image export: scale {} percent, frame {} (set for each run)",
            settings.scale_percent,
            if settings.frame { "on" } else { "off" },
        );
        println!(
            "Open Architect exports at scale {}{}",
            export.scale,
            if export.frame { " with the frame" } else { "" }
        );
        let watermark = if reuse {
            watermark::read(dir)?
        } else {
            watermark::capture(ea, dir, settings, timeout)?
        };
        let exe = build_cli()?;
        Ok(Self {
            settings,
            export,
            watermark,
            exe,
            reuse,
        })
    }

    /// The command line front end.
    pub(crate) fn exe(&self) -> &Path {
        &self.exe
    }
}

/// Compares the diagrams of `project` that `select` picks and writes
/// everything into `out`.
pub(crate) fn run(
    ea: &Ea,
    session: &Session,
    project: &Path,
    select: &render::Selection,
    out: &Path,
    timeout: Duration,
) -> Result<ProjectReport> {
    let Session {
        settings,
        export,
        watermark,
        exe,
        reuse,
    } = session;
    let (settings, export) = (*settings, *export);
    clear(out, *reuse)?;
    let out = std::path::absolute(out)?;
    let rendering = if *reuse {
        render::read_index(&out.join("ea"), select, settings)?
    } else {
        render::run(ea, project, &out.join("ea"), select, settings, timeout)?
    };
    println!(
        "\n==> Open Architect: exporting and comparing {} diagrams",
        rendering.rendered.len()
    );
    let oa_dir = out.join("oa");
    std::fs::create_dir_all(&oa_dir)?;
    let mut entries = parallel_map(&rendering.rendered, PARALLEL_EXPORTS, |d| {
        let dir = format!("d{}", d.id);
        let outcome = match export_both(exe, project, d, &oa_dir, export) {
            Ok(files) => {
                match compare_one(d, &files, watermark.as_ref(), export, &out.join(&dir)) {
                    Ok((numbers, badness)) => {
                        println!(
                            "{:<12} {:<48} exact {:.4}  neighbourhood {:.4}  colour {:.2}  shape regions {}",
                            d.diagram_type,
                            d.path,
                            numbers["exact"].as_f64().unwrap_or(0.0),
                            numbers["neighbourhood"].as_f64().unwrap_or(0.0),
                            numbers["colour"]["meanDelta"].as_f64().unwrap_or(0.0),
                            numbers["shape"]["regions"],
                        );
                        Outcome::Compared(numbers, badness)
                    }
                    Err(e) => Outcome::Failed(format!("comparing: {e:#}")),
                }
            }
            Err(message) => {
                println!(
                    "{:<12} {:<48} Open Architect failed: {message}",
                    d.diagram_type, d.path
                );
                let dir = out.join(&dir);
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::copy(&d.file, dir.join("ea.png"));
                Outcome::Failed(format!("Open Architect failed: {message}"))
            }
        };
        Entry {
            id: d.id,
            guid: d.guid.clone(),
            path: d.path.clone(),
            diagram_type: d.diagram_type.clone(),
            dir,
            outcome,
        }
    });
    entries.extend(rendering.failed.iter().map(|f| Entry {
        id: f.id,
        guid: f.guid.clone(),
        path: f.path.clone(),
        diagram_type: f.diagram_type.clone(),
        dir: format!("d{}", f.id),
        outcome: Outcome::Failed(format!("Enterprise Architect failed: {}", f.error)),
    }));
    let title = project.file_name().map_or_else(
        || project.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let mut settings_json = settings.to_json();
    settings_json["openArchitectScale"] = export.scale.into();
    report::write(&out, &title, &settings_json, &mut entries)?;
    println!("\nreport: {}", out.join("report.html").display());
    Ok(ProjectReport { title, entries })
}

/// Empties `out` (creating it), apart from the watermark capture
/// (`watermark/`) a session may have written there and, with `reuse`,
/// Enterprise Architect's images (`ea/`).
fn clear(out: &Path, reuse: bool) -> Result<()> {
    std::fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    for entry in std::fs::read_dir(out)? {
        let path = entry?.path();
        if path
            .file_name()
            .is_some_and(|n| n == "watermark" || (reuse && n == "ea"))
        {
            continue;
        }
        if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        }
        .with_context(|| format!("clearing {}", path.display()))?;
    }
    Ok(())
}

/// Compares one diagram and writes its images into `dir`.
fn compare_one(
    d: &Rendered,
    files: &Exported,
    watermark: Option<&Watermark>,
    export: OaExport,
    dir: &Path,
) -> Result<(Value, f64)> {
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let ea = Image::read(&d.file)?;
    let on_white = Image::read(&files.on_white)?;
    let (oa, layer, fit) = match watermark {
        Some(w) => {
            let (layer, fit) = w.layer_for(&ea);
            let on_black = Image::read(&files.on_black)?;
            (
                composite(&on_white, &on_black, &layer),
                Some(layer),
                Some(fit),
            )
        }
        None => (on_white, None, None),
    };
    let comparison = diff::compare(&ea, &oa);
    let mut numbers = comparison.to_json();
    numbers["geometry"] = serde_json::json!({
        "extent": d.extent,
        "openArchitectScale": export.scale,
        "ea": Geometry::measure(&ea, layer.as_ref(), export.frame).to_json(d.extent),
        "oa": Geometry::measure(&oa, layer.as_ref(), export.frame).to_json(d.extent),
    });
    numbers["watermark"] = fit.map_or(Value::Null, |f| {
        serde_json::json!({
            "columns": f.columns,
            "rows": f.rows,
            "agreement": (f.agreement * 1e6).round() / 1e6,
        })
    });
    ea.write(&dir.join("ea.png"))?;
    oa.write(&dir.join("oa.png"))?;
    Image::side_by_side(&[&ea, &oa], 16, [200, 200, 200]).write(&dir.join("side.png"))?;
    comparison
        .difference_image(&ea)
        .write(&dir.join("diff.png"))?;
    overlay_image(&ea, &oa).write(&dir.join("overlay.png"))?;
    Ok((numbers, comparison.badness()))
}

/// Builds the command line front end and returns its path.
pub(crate) fn build_cli() -> Result<PathBuf> {
    let root = workspace_root();
    crate::check::step(
        "build open-architect",
        cargo(&root).args(["build", "--quiet", "--locked", "-p", "oa-cli"]),
    )?;
    let exe = target_dir(&root)?
        .join("debug")
        .join(format!("open-architect{}", std::env::consts::EXE_SUFFIX));
    if !exe.is_file() {
        bail!("{} was not built", exe.display());
    }
    Ok(exe)
}

/// Open Architect's images of one diagram, on white and on black paper.
#[derive(Debug, Clone)]
pub(crate) struct Exported {
    /// On white paper, as Enterprise Architect draws it.
    pub(crate) on_white: PathBuf,
    /// On black paper, to tell content from paper.
    pub(crate) on_black: PathBuf,
}

/// Maps `items` with `f` on `threads` threads, keeping their order.
fn parallel_map<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    f: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let results: Mutex<Vec<Option<R>>> = Mutex::new((0..items.len()).map(|_| None).collect());
    let next = Mutex::new(0_usize);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let i = {
                        let mut n = next
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        let i = *n;
                        *n += 1;
                        i
                    };
                    let Some(item) = items.get(i) else { break };
                    let result = f(item);
                    results
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)[i] = Some(result);
                }
            });
        }
    });
    results
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .into_iter()
        .flatten()
        .collect()
}

/// Exports diagram `d` with Open Architect on white and on black paper.
fn export_both(
    exe: &Path,
    project: &Path,
    d: &Rendered,
    dir: &Path,
    export: OaExport,
) -> Result<Exported, String> {
    let files = Exported {
        on_white: dir.join(format!("d{}.png", d.id)),
        on_black: dir.join(format!("d{}-black.png", d.id)),
    };
    export_one(exe, project, &d.guid, &files.on_white, export, None)?;
    export_one(
        exe,
        project,
        &d.guid,
        &files.on_black,
        export,
        Some("#000000"),
    )?;
    Ok(files)
}

/// The arguments of `open-architect export` that reproduce Enterprise
/// Architect's image export of one diagram.
pub(crate) fn export_args(
    project: &Path,
    guid: &str,
    file: &Path,
    export: OaExport,
    background: Option<&str>,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = vec![
        "export".into(),
        project.into(),
        "--diagram".into(),
        guid.into(),
        "--format".into(),
        "png".into(),
        "--scale".into(),
        export.scale.to_string().into(),
        "-o".into(),
        file.into(),
    ];
    args.push(
        if export.frame {
            "--frame"
        } else {
            "--no-frame"
        }
        .into(),
    );
    if let Some(colour) = background {
        args.push("--background".into());
        args.push(colour.into());
    }
    args
}

fn export_one(
    exe: &Path,
    project: &Path,
    guid: &str,
    file: &Path,
    export: OaExport,
    background: Option<&str>,
) -> Result<(), String> {
    let output = Process::new(exe)
        .args(export_args(project, guid, file, export, background))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("running {}: {e}", exe.display()))?;
    if output.status.success() && file.is_file() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}
