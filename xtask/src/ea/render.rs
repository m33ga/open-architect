//! `cargo xtask ea render`: every diagram of a project exported by
//! Enterprise Architect as a PNG, with an index.
//!
//! Enterprise Architect's own image export (`Project.PutDiagramImageToFile`)
//! draws at its "Scale Saved Bitmaps" setting with its diagram frame and
//! margins, exactly as the user's File > Save Image does; the trial edition
//! paints its watermark under the diagram content.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

use super::settings::ExportSettings;
use super::{Ea, png_size, work_copy};

/// One diagram Enterprise Architect exported.
#[derive(Debug, Clone)]
pub(crate) struct Rendered {
    /// `Diagram_ID` in the project.
    pub(crate) id: i64,
    /// GUID, `{...}`.
    pub(crate) guid: String,
    /// Name.
    pub(crate) name: String,
    /// Enterprise Architect's diagram type (`Logical`, `Sequence`, ...).
    pub(crate) diagram_type: String,
    /// Browser path, as Open Architect writes it.
    pub(crate) path: String,
    /// The image.
    pub(crate) file: PathBuf,
    /// Image width in pixels.
    pub(crate) width: u32,
    /// Image height in pixels.
    pub(crate) height: u32,
    /// Left, top, right and bottom of the diagram's objects in the
    /// project (y grows downwards); `None` without objects.
    pub(crate) extent: Option<[i64; 4]>,
}

impl Rendered {
    /// The index entry, with the image named relative to `out`.
    fn to_json(&self, out: &Path) -> Value {
        let file = self
            .file
            .strip_prefix(out)
            .unwrap_or(&self.file)
            .to_string_lossy()
            .replace('\\', "/");
        json!({
            "id": self.id,
            "guid": self.guid,
            "path": self.path,
            "name": self.name,
            "type": self.diagram_type,
            "file": file,
            "width": self.width,
            "height": self.height,
            "extent": self.extent,
        })
    }
}

/// Which diagrams of a project to export.
#[derive(Debug, Clone, Default, clap::Args)]
pub(crate) struct Selection {
    /// Only these diagrams (GUIDs).
    #[arg(long = "diagram", value_name = "GUID")]
    pub(crate) diagrams: Vec<String>,
    /// Only diagrams of these types (comma separated, as Enterprise
    /// Architect names them: Logical, Sequence, Activity, ...).
    #[arg(long, value_delimiter = ',', value_name = "TYPE")]
    pub(crate) types: Vec<String>,
    /// At most this many diagrams of each type, spread evenly over the
    /// type's diagrams (Enterprise Architect's example model has more than
    /// a thousand diagrams).
    #[arg(long, value_name = "N")]
    pub(crate) sample: Option<usize>,
}

impl Selection {
    /// The render script's arguments for this selection.
    fn script_args(&self) -> Vec<OsString> {
        let mut args: Vec<OsString> = Vec::new();
        if !self.diagrams.is_empty() {
            args.push("-Diagram".into());
            args.push(self.diagrams.join(",").into());
        }
        if !self.types.is_empty() {
            args.push("-Types".into());
            args.push(self.types.join(",").into());
        }
        if let Some(n) = self.sample.filter(|n| *n > 0) {
            args.push("-Sample".into());
            args.push(n.to_string().into());
        }
        args
    }
}

/// A diagram Enterprise Architect could not export.
#[derive(Debug, Clone)]
pub(crate) struct Failed {
    /// `Diagram_ID` in the project.
    pub(crate) id: i64,
    /// GUID, `{...}`.
    pub(crate) guid: String,
    /// Enterprise Architect's diagram type.
    pub(crate) diagram_type: String,
    /// Browser path, as Open Architect writes it.
    pub(crate) path: String,
    /// What went wrong.
    pub(crate) error: String,
}

/// What one render produced.
#[derive(Debug, Clone, Default)]
pub(crate) struct Rendering {
    /// The exported diagrams, in diagram order.
    pub(crate) rendered: Vec<Rendered>,
    /// The diagrams Enterprise Architect could not export.
    pub(crate) failed: Vec<Failed>,
}

/// How often a render is resumed after Enterprise Architect broke off.
const MAX_RESUMES: usize = 50;

/// Exports the diagrams of `project` that `select` picks into `out` and writes `out/index.json`. A diagram Enterprise
/// Architect fails on is listed as failed; when it breaks off the whole run
/// (it can stop answering on some diagrams), the diagram it was on is
/// listed as failed and the run resumes in a new Enterprise Architect.
pub(crate) fn run(
    ea: &Ea,
    project: &Path,
    out: &Path,
    select: &Selection,
    settings: ExportSettings,
    timeout: Duration,
) -> Result<Rendering> {
    ensure!(
        project.is_file(),
        "project {} does not exist",
        project.display()
    );
    std::fs::create_dir_all(out).with_context(|| format!("creating {}", out.display()))?;
    // Not `canonicalize`: PowerShell cannot use the `\\?\` paths it
    // returns on Windows.
    let out = std::path::absolute(out).with_context(|| format!("resolving {}", out.display()))?;
    let project =
        std::path::absolute(project).with_context(|| format!("resolving {}", project.display()))?;
    let work = out.join(".work");
    let _ = std::fs::remove_dir_all(&work);
    let copy = work_copy(&project, &work)?;
    let progress = work.join("progress.jsonl");
    println!(
        "\n==> Enterprise Architect: exporting the diagrams of {}",
        project.display()
    );
    let mut args: Vec<OsString> = vec![
        "-Project".into(),
        copy.into(),
        "-Out".into(),
        out.clone().into(),
        "-Progress".into(),
        progress.clone().into(),
    ];
    args.extend(select.script_args());
    args.extend(settings.script_args());
    let mut resumes = 0;
    let rendering = loop {
        let before = read_progress(&progress)?.len();
        let outcome = ea.run("render", &args, timeout);
        let lines = read_progress(&progress)?;
        let Err(error) = outcome else {
            break parse(&lines)?;
        };
        // The script records the diagram an export threw on before it
        // gives up; when it could not (Enterprise Architect died or hung),
        // the diagram after the last one recorded is the culprit.
        if lines.len() > before
            && lines.last().is_some_and(|l| l["error"].is_string())
            && resumes < MAX_RESUMES
        {
            resumes += 1;
            println!("resuming in a new Enterprise Architect");
            continue;
        }
        let culprit = lines.first().and_then(|plan| {
            plan["plan"].as_array().and_then(|plan| {
                plan.iter()
                    .find(|p| !lines.iter().skip(1).any(|l| l["guid"] == p["guid"]))
                    .cloned()
            })
        });
        let Some(mut line) = culprit else {
            // Nothing left to blame: the run failed before exporting.
            let _ = std::fs::remove_dir_all(&work);
            return Err(error);
        };
        if resumes >= MAX_RESUMES {
            println!(
                "Enterprise Architect broke off {MAX_RESUMES} times; the diagrams not exported \
                 yet are reported as failed"
            );
            break give_up(&lines)?;
        }
        resumes += 1;
        println!(
            "Enterprise Architect broke off on {}; resuming without it",
            line["path"].as_str().unwrap_or_default()
        );
        line["error"] = "Enterprise Architect broke off on this diagram".into();
        let mut text = std::fs::read_to_string(&progress)?;
        text.push_str(&line.to_string());
        text.push('\n');
        std::fs::write(&progress, text)?;
    };
    let _ = std::fs::remove_dir_all(&work);
    let mut index: Vec<Value> = rendering.rendered.iter().map(|d| d.to_json(&out)).collect();
    index.extend(rendering.failed.iter().map(|f| {
        json!({ "id": f.id, "guid": f.guid, "type": f.diagram_type, "path": f.path, "error": f.error })
    }));
    let index = json!({ "exportSettings": settings.to_json(), "diagrams": index });
    let index_file = out.join("index.json");
    std::fs::write(&index_file, serde_json::to_string_pretty(&index)?)
        .with_context(|| format!("writing {}", index_file.display()))?;
    println!(
        "Enterprise Architect exported {} diagrams{}; index: {}",
        rendering.rendered.len(),
        if rendering.failed.is_empty() {
            String::new()
        } else {
            format!(" and failed on {}", rendering.failed.len())
        },
        index_file.display()
    );
    Ok(rendering)
}

/// The progress `lines` parsed, with every planned diagram they do not
/// list reported as failed.
fn give_up(lines: &[Value]) -> Result<Rendering> {
    let mut all = lines.to_vec();
    if let Some(plan) = lines.first().and_then(|l| l["plan"].as_array()) {
        for p in plan {
            if !lines.iter().skip(1).any(|l| l["guid"] == p["guid"]) {
                let mut line = p.clone();
                line["error"] = "not exported: Enterprise Architect broke off too often".into();
                all.push(line);
            }
        }
    }
    parse(&all)
}

/// The diagrams an earlier [`run`] exported into `out`, as its
/// `index.json` lists them, limited to those `select` picks by GUID and
/// type (`--sample` is not applied again). Fails when the earlier run used
/// other export `settings`.
pub(crate) fn read_index(
    out: &Path,
    select: &Selection,
    settings: ExportSettings,
) -> Result<Rendering> {
    let file = out.join("index.json");
    let text = std::fs::read_to_string(&file).with_context(|| {
        format!(
            "reading {}; run once without --reuse-ea first",
            file.display()
        )
    })?;
    let index: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .with_context(|| format!("parsing {}", file.display()))?;
    ensure!(
        index["exportSettings"] == settings.to_json(),
        "the images in {} were exported with other settings ({}); run without --reuse-ea",
        out.display(),
        index["exportSettings"]
    );
    let picked = |d: &Value| {
        let guid = d["guid"].as_str().unwrap_or_default();
        let kind = d["type"].as_str().unwrap_or_default();
        (select.diagrams.is_empty() || select.diagrams.iter().any(|g| g.eq_ignore_ascii_case(guid)))
            && (select.types.is_empty()
                || select.types.iter().any(|t| t.eq_ignore_ascii_case(kind)))
    };
    // The progress format, with the image named by its full path.
    let mut lines = vec![json!({})];
    for d in index["diagrams"].as_array().into_iter().flatten() {
        if !picked(d) {
            continue;
        }
        let mut line = d.clone();
        if let Some(image) = d["file"].as_str() {
            line["file"] = out.join(image).to_string_lossy().into_owned().into();
        }
        lines.push(line);
    }
    println!(
        "\n==> Enterprise Architect: reusing {} images from {}",
        lines.len() - 1,
        file.display()
    );
    parse(&lines)
}

/// The lines of the progress file (none when it does not exist).
fn read_progress(file: &Path) -> Result<Vec<Value>> {
    let Ok(text) = std::fs::read_to_string(file) else {
        return Ok(Vec::new());
    };
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            serde_json::from_str(l.trim_start_matches('\u{feff}'))
                .with_context(|| format!("parsing {}", file.display()))
        })
        .collect()
}

/// An extent from the render script: four integers, or anything else for
/// none.
fn extent(value: &Value) -> Option<[i64; 4]> {
    let list = value.as_array()?;
    let mut out = [0_i64; 4];
    if list.len() != 4 {
        return None;
    }
    for (slot, v) in out.iter_mut().zip(list) {
        *slot = v.as_i64()?;
    }
    Some(out)
}

/// The exported and failed diagrams of the progress lines, in the plan's
/// order.
fn parse(lines: &[Value]) -> Result<Rendering> {
    let order: Vec<&str> = lines
        .first()
        .and_then(|l| l["plan"].as_array())
        .map_or_else(Vec::new, |plan| {
            plan.iter().filter_map(|p| p["guid"].as_str()).collect()
        });
    let position = |guid: &str| order.iter().position(|g| *g == guid).unwrap_or(usize::MAX);
    let mut entries: Vec<&Value> = lines
        .iter()
        .skip(1)
        .filter(|l| l["guid"].is_string())
        .collect();
    entries.sort_by_key(|l| position(l["guid"].as_str().unwrap_or_default()));
    let mut rendering = Rendering::default();
    for entry in entries {
        let text = |key: &str| entry[key].as_str().unwrap_or_default().to_owned();
        let id = entry["id"].as_i64().unwrap_or_default();
        if entry["error"].is_string() {
            rendering.failed.push(Failed {
                id,
                guid: text("guid"),
                diagram_type: text("type"),
                path: text("path"),
                error: text("error"),
            });
            continue;
        }
        let file = PathBuf::from(text("file"));
        let (width, height) = png_size(&file)?;
        rendering.rendered.push(Rendered {
            id,
            guid: text("guid"),
            name: text("name"),
            diagram_type: text("type"),
            path: text("path"),
            file,
            width,
            height,
            extent: extent(&entry["extent"]),
        });
    }
    Ok(rendering)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Selection, read_index};
    use crate::ea::image::Image;
    use crate::ea::settings::ExportSettings;

    /// An index as `run` writes it, with two images.
    fn earlier_run(dir: &std::path::Path, settings: ExportSettings) {
        Image::filled(30, 20, [255; 3])
            .write(&dir.join("d1.png"))
            .unwrap();
        Image::filled(40, 10, [255; 3])
            .write(&dir.join("d2.png"))
            .unwrap();
        let index = json!({
            "exportSettings": settings.to_json(),
            "diagrams": [
                { "id": 1, "guid": "{A}", "path": "M/One", "name": "One", "type": "Logical",
                  "file": "d1.png", "width": 30, "height": 20, "extent": [0, 0, 10, 10] },
                { "id": 2, "guid": "{B}", "path": "M/Two", "name": "Two", "type": "Component",
                  "file": "d2.png", "width": 40, "height": 10, "extent": null },
                { "id": 3, "guid": "{C}", "type": "Sequence", "path": "M/Three", "error": "broke off" },
            ],
        });
        std::fs::write(dir.join("index.json"), index.to_string()).unwrap();
    }

    #[test]
    fn an_earlier_render_is_read_back_from_its_index() {
        let dir = tempfile::tempdir().unwrap();
        let settings = ExportSettings::default();
        earlier_run(dir.path(), settings);
        let all = read_index(dir.path(), &Selection::default(), settings).unwrap();
        assert_eq!(all.rendered.len(), 2);
        assert_eq!(all.failed.len(), 1);
        let one = &all.rendered[0];
        assert_eq!(
            (one.id, one.guid.as_str(), one.width, one.height),
            (1, "{A}", 30, 20)
        );
        assert_eq!(one.file, dir.path().join("d1.png"));
        assert_eq!(one.extent, Some([0, 0, 10, 10]));
        assert_eq!(all.rendered[1].extent, None);

        let picked = Selection {
            types: vec!["component".to_owned()],
            ..Selection::default()
        };
        let some = read_index(dir.path(), &picked, settings).unwrap();
        assert_eq!(some.rendered.len(), 1);
        assert_eq!(some.rendered[0].guid, "{B}");
        assert!(some.failed.is_empty());
    }

    #[test]
    fn images_exported_with_other_settings_are_not_reused() {
        let dir = tempfile::tempdir().unwrap();
        earlier_run(dir.path(), ExportSettings::default());
        let other = ExportSettings {
            scale_percent: 100,
            frame: true,
        };
        let error = read_index(dir.path(), &Selection::default(), other).unwrap_err();
        assert!(error.to_string().contains("other settings"), "{error}");
    }
}
