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
        })
    }
}

/// Exports the diagrams of `project` (only `diagrams`, GUIDs, when not
/// empty) into `out`, writes `out/index.json` and returns the list.
pub(crate) fn run(
    ea: &Ea,
    project: &Path,
    out: &Path,
    diagrams: &[String],
    timeout: Duration,
) -> Result<Vec<Rendered>> {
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
    let copy = work_copy(&project, &work)?;
    println!(
        "\n==> Enterprise Architect: exporting the diagrams of {}",
        project.display()
    );
    let mut args: Vec<OsString> = vec![
        "-Project".into(),
        copy.clone().into(),
        "-Out".into(),
        out.clone().into(),
    ];
    if !diagrams.is_empty() {
        args.push("-Diagram".into());
        args.push(diagrams.join(",").into());
    }
    let result = ea.run("render", &args, timeout);
    let _ = std::fs::remove_dir_all(&work);
    let rendered = parse(&result?)?;
    let index: Vec<Value> = rendered.iter().map(|d| d.to_json(&out)).collect();
    let index_file = out.join("index.json");
    std::fs::write(&index_file, serde_json::to_string_pretty(&index)?)
        .with_context(|| format!("writing {}", index_file.display()))?;
    println!(
        "Enterprise Architect exported {} diagrams; index: {}",
        rendered.len(),
        index_file.display()
    );
    Ok(rendered)
}

fn parse(result: &Value) -> Result<Vec<Rendered>> {
    let entries = result
        .as_array()
        .context("the render script did not return a list")?;
    entries
        .iter()
        .map(|entry| {
            let text = |key: &str| entry[key].as_str().unwrap_or_default().to_owned();
            let file = PathBuf::from(text("file"));
            let (width, height) = png_size(&file)?;
            Ok(Rendered {
                id: entry["id"].as_i64().unwrap_or_default(),
                guid: text("guid"),
                name: text("name"),
                diagram_type: text("type"),
                path: text("path"),
                file,
                width,
                height,
            })
        })
        .collect()
}
