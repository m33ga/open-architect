//! `open-architect export --scene`: render a scene file without a
//! repository.

use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};
use oa_notation::ProfileId;
use oa_render::{DiagramScene, Renderer, SvgOptions, SvgText, to_png, to_svg};
use oa_text::FontDb;

/// Output formats of the export command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    /// Scalable vector graphics.
    Svg,
    /// 24-bit PNG.
    Png,
    /// The display list as JSON, as the canvas painter receives it.
    DisplayList,
}

/// Which fonts the renderer may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum FontChoice {
    /// Installed fonts first, then the bundled substitutes (D-06).
    #[default]
    Installed,
    /// Only the bundled fonts: identical output on every machine.
    Bundled,
}

/// How SVG text is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum SvgTextChoice {
    /// `<text>` elements.
    #[default]
    Text,
    /// Glyph outlines.
    Outlines,
}

/// Arguments of `open-architect export`.
#[derive(Debug, Clone, PartialEq, Args)]
pub struct ExportArgs {
    /// Diagram scene file (JSON) to render.
    #[arg(long, value_name = "SCENE.json")]
    pub scene: Option<PathBuf>,
    /// Output format; inferred from the output file extension when absent.
    #[arg(long, value_enum)]
    pub format: Option<ExportFormat>,
    /// Bitmap scale; 1 is 100 percent. Defaults to 1.37, the baseline's
    /// "Scale Saved Bitmaps" default (FR-VIS-304). Ignored for SVG.
    #[arg(long)]
    pub scale: Option<f64>,
    /// Visual profile overriding the scene's: VP-A, VP-B, VP-C or VP-D.
    #[arg(long, value_name = "VP-x")]
    pub profile: Option<String>,
    /// Output file.
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<PathBuf>,
    /// Font source.
    #[arg(long, value_enum, default_value_t = FontChoice::Installed)]
    pub fonts: FontChoice,
    /// SVG text mode.
    #[arg(long, value_enum, default_value_t = SvgTextChoice::Text)]
    pub svg_text: SvgTextChoice,
}

/// Default bitmap scale (FR-VIS-304).
pub const DEFAULT_SCALE: f64 = 1.37;

fn infer_format(output: &Path) -> Option<ExportFormat> {
    match output.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "svg" => Some(ExportFormat::Svg),
        "png" => Some(ExportFormat::Png),
        "json" => Some(ExportFormat::DisplayList),
        _ => None,
    }
}

/// Renders the scene named in `args` and writes the output file.
///
/// # Errors
///
/// Returns a message when the scene cannot be read, parsed or rendered, or
/// the output cannot be written.
pub fn export_scene(args: &ExportArgs) -> Result<(), String> {
    let scene_path = args.scene.as_ref().ok_or("no --scene given")?;
    let output = args.output.as_ref().ok_or("no output file given (-o)")?;
    let format = args
        .format
        .or_else(|| infer_format(output))
        .ok_or("cannot infer the format from the output file; pass --format")?;
    let profile = args
        .profile
        .as_deref()
        .map(str::parse::<ProfileId>)
        .transpose()?;
    let text = std::fs::read_to_string(scene_path)
        .map_err(|e| format!("reading {}: {e}", scene_path.display()))?;
    let scene = DiagramScene::from_json(&text)
        .map_err(|e| format!("parsing {}: {e}", scene_path.display()))?;
    let fonts = match args.fonts {
        FontChoice::Installed => FontDb::with_installed_fonts(),
        FontChoice::Bundled => FontDb::bundled(),
    };
    let renderer = Renderer::new(fonts);
    let list = renderer
        .render(&scene, profile)
        .map_err(|e| e.to_string())?;
    let bytes = match format {
        ExportFormat::Svg => {
            let text = match args.svg_text {
                SvgTextChoice::Text => SvgText::Text,
                SvgTextChoice::Outlines => SvgText::Outlines,
            };
            to_svg(&list, &SvgOptions { text }).into_bytes()
        }
        ExportFormat::Png => {
            to_png(&list, args.scale.unwrap_or(DEFAULT_SCALE)).map_err(|e| e.to_string())?
        }
        ExportFormat::DisplayList => list.to_json().map_err(|e| e.to_string())?.into_bytes(),
    };
    std::fs::write(output, bytes).map_err(|e| format!("writing {}: {e}", output.display()))
}
