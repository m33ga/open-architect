//! Writes the fixtures of the canvas agreement test (D-05): for every sample
//! diagram, the display list exactly as the desktop bridge sends it to the
//! canvas painter, and the raster back end's PNG of the same display list at
//! each display scale. Run by `cargo xtask agreement`.
//!
//! Usage: `agreement_fixtures <output directory>`.

use std::path::PathBuf;
use std::process::ExitCode;

use open_architect_desktop::{
    DiagramRef, DiagramService, DisplayList, FontSelection, RenderOptions,
};
use serde_json::json;

/// Display scales: 100 percent and the common Windows scaling factors.
const SCALES: [f64; 4] = [1.0, 1.25, 1.5, 2.0];

fn main() -> ExitCode {
    let Some(out) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: agreement_fixtures <output directory>");
        return ExitCode::FAILURE;
    };
    match write_fixtures(&out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn write_fixtures(out: &std::path::Path) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("creating {}: {e}", out.display()))?;
    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(out.join(name), bytes).map_err(|e| format!("writing {name}: {e}"))
    };
    // Bundled fonts only, so the fixtures are identical on every machine.
    let service = DiagramService::new(FontSelection::Bundled);
    let mut scenes = Vec::new();
    for summary in DiagramService::list().map_err(|e| e.message)? {
        let (DiagramRef::Sample { id } | DiagramRef::Project { id }) = &summary.reference;
        let list = service
            .display_list(&summary.reference, &RenderOptions::default())
            .map_err(|e| e.message)?;
        let wire = serde_json::to_vec(&DisplayList::from(&list)).map_err(|e| e.to_string())?;
        let list_file = format!("{id}.json");
        write(&list_file, &wire)?;
        let mut rasters = Vec::new();
        for scale in SCALES {
            let png = oa_render::to_png(&list, scale).map_err(|e| e.to_string())?;
            let png_file = format!("{id}@{scale}.png");
            write(&png_file, &png)?;
            rasters.push(json!({ "scale": scale, "png": png_file }));
        }
        scenes.push(json!({ "id": id, "displayList": list_file, "rasters": rasters }));
    }
    let manifest =
        serde_json::to_vec_pretty(&json!({ "scenes": scenes })).map_err(|e| e.to_string())?;
    write("manifest.json", &manifest)
}
