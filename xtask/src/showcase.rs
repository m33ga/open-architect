//! `cargo xtask showcase`: renders every scene under
//! `tests/fidelity/scenes/` and `tests/fidelity/uml/` to
//! `target/showcase/<name>.png` and `.svg` with the `open-architect export`
//! command, for visual review against the baseline screenshots.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use cargo_metadata::MetadataCommand;

use crate::workspace_root;

/// Renders the showcase. `bundled` restricts the renderer to the bundled
/// fonts; otherwise installed original fonts are preferred (D-06).
pub(crate) fn run(scale: f64, bundled: bool) -> Result<()> {
    let root = workspace_root();
    let target = target_dir(&root)?;
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(&root)
        .args(["build", "-p", "oa-cli"])
        .status()
        .context("building oa-cli")?;
    if !status.success() {
        bail!("building oa-cli failed ({status})");
    }
    let exe = target
        .join("debug")
        .join(format!("open-architect{}", std::env::consts::EXE_SUFFIX));
    let out = target.join("showcase");
    std::fs::create_dir_all(&out).with_context(|| format!("creating {}", out.display()))?;
    let fidelity = root.join("tests").join("fidelity");
    let mut scenes = scene_files(&fidelity.join("scenes"))?;
    scenes.extend(scene_files(&fidelity.join("uml"))?);
    for scene in &scenes {
        let stem = scene
            .file_stem()
            .and_then(|s| s.to_str())
            .context("scene file name")?;
        for ext in ["png", "svg"] {
            let file = out.join(format!("{stem}.{ext}"));
            let mut command = Command::new(&exe);
            command
                .arg("export")
                .arg("--scene")
                .arg(scene)
                .arg("--scale")
                .arg(scale.to_string())
                .arg("-o")
                .arg(&file);
            if bundled {
                command.args(["--fonts", "bundled"]);
            }
            let status = command
                .status()
                .with_context(|| format!("running {}", exe.display()))?;
            if !status.success() {
                bail!("exporting {} failed ({status})", scene.display());
            }
            println!("{}", file.display());
        }
    }
    println!("rendered {} scenes into {}", scenes.len(), out.display());
    Ok(())
}

/// The cargo target directory of the workspace.
pub(crate) fn target_dir(root: &Path) -> Result<PathBuf> {
    let metadata = MetadataCommand::new()
        .manifest_path(root.join("Cargo.toml"))
        .no_deps()
        .exec()
        .context("reading the workspace metadata")?;
    Ok(metadata.target_directory.into_std_path_buf())
}

fn scene_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    Ok(files)
}
