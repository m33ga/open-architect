//! `open-architect export`: render a scene file, or the diagrams of a
//! project file, to SVG, PNG or a display list.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Args, ValueEnum};
use oa_app::{OpenMode, Ref, Session};
use oa_notation::{Color, ProfileId};
use oa_render::{
    DiagramScene, RasterOptions, Renderer, SvgOptions, SvgText, TextSmoothing, to_png_hinted,
    to_svg,
};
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

impl ExportFormat {
    /// The file extension of the format.
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Png => "png",
            Self::DisplayList => "json",
        }
    }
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

/// How PNG text is smoothed (FR-VIS-008).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum TextSmoothingChoice {
    /// Sub-pixel ClearType smoothing with hinted glyphs, as in Enterprise
    /// Architect's images.
    #[default]
    Cleartype,
    /// Grey-scale anti-aliasing, as the desktop canvas draws.
    Grayscale,
}

/// How PNG text follows the scale (FR-VIS-304).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum TextLayoutChoice {
    /// Laid out again at the scaled font size, as the baseline's saved
    /// images are.
    #[default]
    Device,
    /// The 100 percent layout scaled with the image, as the desktop canvas
    /// draws at a display scale.
    Scaled,
}

/// Arguments of `open-architect export`.
#[derive(Debug, Clone, PartialEq, Args)]
pub struct ExportArgs {
    /// Project file to export diagrams from; it is opened read only.
    #[arg(value_name = "PROJECT", conflicts_with = "scene")]
    pub project: Option<PathBuf>,
    /// Diagram to export from the project: GUID (`{...}`) or path
    /// (`Model/Package/Diagram`).
    #[arg(
        long,
        value_name = "GUID|PATH",
        requires = "project",
        conflicts_with = "all"
    )]
    pub diagram: Option<String>,
    /// Export every diagram of the project into `--out-dir`.
    #[arg(long, requires = "project", requires = "out_dir")]
    pub all: bool,
    /// Directory for `--all`; file names follow the diagram paths.
    #[arg(long, value_name = "DIR", requires = "all")]
    pub out_dir: Option<PathBuf>,
    /// Diagram scene file (JSON) to render instead of a project diagram.
    #[arg(long, value_name = "SCENE.json")]
    pub scene: Option<PathBuf>,
    /// Output format; inferred from the output file extension when absent,
    /// SVG for `--all`.
    #[arg(long, value_enum)]
    pub format: Option<ExportFormat>,
    /// Bitmap scale; 1 is 100 percent. Defaults to 1.37, the baseline's
    /// "Scale Saved Bitmaps" default (FR-VIS-304); the image, its margins
    /// and frame are the baseline's at that scale. Ignored for SVG.
    #[arg(long)]
    pub scale: Option<f64>,
    /// Visual profile overriding the scene's: EA (Enterprise Architect's
    /// own look, the default), VP-A, VP-B, VP-C or VP-D.
    #[arg(long, value_name = "VP-x")]
    pub profile: Option<String>,
    /// Draw the diagram frame with its title tab (FR-VIS-295). Project
    /// diagrams have it by default, as the baseline's "Frame saved images"
    /// option; a scene file says itself.
    #[arg(long, conflicts_with = "no_frame")]
    pub frame: bool,
    /// Leave the diagram frame out.
    #[arg(long)]
    pub no_frame: bool,
    /// Paper colour as `#RRGGBB`, instead of the visual profile's.
    #[arg(long, value_name = "#RRGGBB")]
    pub background: Option<Color>,
    /// Output file.
    #[arg(short, long, value_name = "FILE", conflicts_with = "all")]
    pub output: Option<PathBuf>,
    /// Font source.
    #[arg(long, value_enum, default_value_t = FontChoice::Installed)]
    pub fonts: FontChoice,
    /// SVG text mode.
    #[arg(long, value_enum, default_value_t = SvgTextChoice::Text)]
    pub svg_text: SvgTextChoice,
    /// PNG text smoothing.
    #[arg(long, value_enum, default_value_t = TextSmoothingChoice::Cleartype)]
    pub text_smoothing: TextSmoothingChoice,
    /// How PNG text follows the scale.
    #[arg(long, value_enum, default_value_t = TextLayoutChoice::Device)]
    pub text_layout: TextLayoutChoice,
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

fn output_format(args: &ExportArgs, output: &Path) -> Result<ExportFormat, String> {
    args.format
        .or_else(|| infer_format(output))
        .ok_or_else(|| "cannot infer the format from the output file; pass --format".to_owned())
}

/// Renders scenes with the options of one export command.
struct Exporter<'a> {
    args: &'a ExportArgs,
    renderer: Renderer,
    profile: Option<ProfileId>,
}

impl<'a> Exporter<'a> {
    fn new(args: &'a ExportArgs) -> Result<Self, String> {
        let profile = args
            .profile
            .as_deref()
            .map(str::parse::<ProfileId>)
            .transpose()?;
        let fonts = match args.fonts {
            FontChoice::Installed => FontDb::with_installed_fonts(),
            FontChoice::Bundled => FontDb::bundled(),
        };
        Ok(Self {
            args,
            renderer: Renderer::new(fonts),
            profile,
        })
    }

    fn bytes(&self, scene: &DiagramScene, format: ExportFormat) -> Result<Vec<u8>, String> {
        let scale = match format {
            ExportFormat::Png => self.args.scale.unwrap_or(DEFAULT_SCALE),
            ExportFormat::Svg | ExportFormat::DisplayList => 1.0,
        };
        let list = if self.args.text_layout == TextLayoutChoice::Scaled {
            self.renderer.render_scaled(scene, self.profile, scale)
        } else {
            self.renderer.render_at(scene, self.profile, scale)
        }
        .map_err(|e| e.to_string())?;
        Ok(match format {
            ExportFormat::Svg => {
                let text = match self.args.svg_text {
                    SvgTextChoice::Text => SvgText::Text,
                    SvgTextChoice::Outlines => SvgText::Outlines,
                };
                to_svg(&list, &SvgOptions { text }).into_bytes()
            }
            ExportFormat::Png => to_png_hinted(
                &list,
                1.0,
                &RasterOptions {
                    text: match self.args.text_smoothing {
                        TextSmoothingChoice::Cleartype => TextSmoothing::ClearType,
                        TextSmoothingChoice::Grayscale => TextSmoothing::Grayscale,
                    },
                },
                self.renderer.fonts(),
            )
            .map_err(|e| e.to_string())?,
            ExportFormat::DisplayList => list.to_json().map_err(|e| e.to_string())?.into_bytes(),
        })
    }

    fn write(&self, scene: &DiagramScene, format: ExportFormat, to: &Path) -> Result<(), String> {
        let bytes = self.bytes(scene, format)?;
        std::fs::write(to, bytes).map_err(|e| format!("writing {}: {e}", to.display()))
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
    let format = output_format(args, output)?;
    let exporter = Exporter::new(args)?;
    let text = std::fs::read_to_string(scene_path)
        .map_err(|e| format!("reading {}: {e}", scene_path.display()))?;
    let mut scene = DiagramScene::from_json(&text)
        .map_err(|e| format!("parsing {}: {e}", scene_path.display()))?;
    if args.background.is_some() {
        scene.options.background = args.background;
    }
    if args.frame || args.no_frame {
        scene.options.frame = args.frame;
    }
    exporter.write(&scene, format, output)
}

/// One diagram to export.
struct Job {
    diagram: Ref,
    label: String,
    file: PathBuf,
    format: ExportFormat,
}

/// Exports one diagram (`--diagram`) or every diagram (`--all`) of the
/// project named in `args`, reporting each written file and every
/// approximation of the projection on `out`. The project is opened read
/// only and never written (NFR-024).
///
/// # Errors
///
/// Returns a message when the project cannot be opened, a diagram cannot be
/// found or rendered, or an output cannot be written.
pub fn export_project(args: &ExportArgs, out: &mut dyn Write) -> Result<(), String> {
    let project = args.project.as_ref().ok_or("no project file given")?;
    let session = Session::open(project, OpenMode::ReadOnly).map_err(|e| e.to_string())?;
    let queries = session.query();
    let exporter = Exporter::new(args)?;
    let mut jobs = Vec::new();
    if args.all {
        let dir = args
            .out_dir
            .as_ref()
            .ok_or("no output directory given (--out-dir)")?;
        let format = args.format.unwrap_or(ExportFormat::Svg);
        std::fs::create_dir_all(dir).map_err(|e| format!("creating {}: {e}", dir.display()))?;
        let mut taken = BTreeSet::new();
        for d in queries.diagrams().map_err(|e| e.to_string())? {
            let name = unique_name(&file_stem(&d.path), &mut taken);
            jobs.push(Job {
                diagram: Ref::Guid(d.guid),
                label: d.path,
                file: dir.join(format!("{name}.{}", format.extension())),
                format,
            });
        }
    } else {
        let diagram = args
            .diagram
            .as_ref()
            .ok_or("name a diagram with --diagram or pass --all")?;
        let output = args.output.as_ref().ok_or("no output file given (-o)")?;
        jobs.push(Job {
            diagram: Ref::parse(diagram),
            label: diagram.clone(),
            file: output.clone(),
            format: output_format(args, output)?,
        });
    }
    let io = |e: std::io::Error| format!("writing the report: {e}");
    for job in jobs {
        let mut projection = queries
            .diagram_scene(&job.diagram)
            .map_err(|e| format!("{}: {e}", job.label))?;
        projection.scene.options.frame = !args.no_frame;
        if args.background.is_some() {
            projection.scene.options.background = args.background;
        }
        exporter
            .write(&projection.scene, job.format, &job.file)
            .map_err(|e| format!("{}: {e}", job.label))?;
        writeln!(out, "{} -> {}", job.label, job.file.display()).map_err(io)?;
        for note in &projection.approximations {
            writeln!(out, "  note: {note}").map_err(io)?;
        }
    }
    Ok(())
}

/// Windows device names that cannot be file names.
const RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Longest file stem written, well inside every platform's limit.
const MAX_STEM: usize = 120;

fn clean_end(text: &str) -> &str {
    text.trim_matches(|c: char| c == ' ' || c == '.')
}

/// A file stem from a diagram path: each path segment keeps letters,
/// digits, spaces, `-`, `_` and `.`, other characters become `_`, and the
/// segments are joined with `__`. Safe on Windows, macOS and Linux.
pub fn file_stem(path: &str) -> String {
    let segments: Vec<String> = path
        .split('/')
        .map(|segment| {
            let cleaned: String = segment
                .chars()
                .map(|c| {
                    if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            let trimmed = clean_end(&cleaned);
            if trimmed.is_empty() {
                "_".to_owned()
            } else if RESERVED.iter().any(|r| {
                trimmed
                    .split('.')
                    .next()
                    .is_some_and(|base| r.eq_ignore_ascii_case(base))
            }) {
                format!("{trimmed}_")
            } else {
                trimmed.to_owned()
            }
        })
        .collect();
    let joined = segments.join("__");
    let short: String = joined.chars().take(MAX_STEM).collect();
    match clean_end(&short) {
        "" => "_".to_owned(),
        stem => stem.to_owned(),
    }
}

/// `stem`, or `stem-2`, `stem-3`, ... when an earlier diagram took it.
/// Comparison ignores case, because Windows and macOS file systems do.
pub fn unique_name(stem: &str, taken: &mut BTreeSet<String>) -> String {
    let mut candidate = stem.to_owned();
    let mut n = 1;
    while !taken.insert(candidate.to_lowercase()) {
        n += 1;
        candidate = format!("{stem}-{n}");
    }
    candidate
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use proptest::prelude::*;

    use super::{MAX_STEM, file_stem, unique_name};

    #[test]
    fn stems_follow_the_diagram_path() {
        assert_eq!(file_stem("Model/Sales/Overview"), "Model__Sales__Overview");
        assert_eq!(file_stem("Model/A: B?/C*"), "Model__A_ B___C_");
        assert_eq!(file_stem("Model/con/..."), "Model__con____");
        assert_eq!(file_stem("Model/ Spaced. "), "Model__Spaced");
        assert_eq!(file_stem("aux.x"), "aux.x_");
    }

    #[test]
    fn collisions_get_a_number() {
        let mut taken = BTreeSet::new();
        assert_eq!(unique_name("A", &mut taken), "A");
        assert_eq!(unique_name("a", &mut taken), "a-2");
        assert_eq!(unique_name("A", &mut taken), "A-3");
    }

    proptest! {
        /// Every stem is a valid, non-empty file name on every platform.
        #[test]
        fn stems_are_portable_file_names(path in "\\PC{0,200}") {
            let stem = file_stem(&path);
            prop_assert!(!stem.is_empty());
            prop_assert!(stem.chars().count() <= MAX_STEM);
            prop_assert!(!stem.chars().any(|c| "<>:\"/\\|?*".contains(c) || c.is_control()));
            prop_assert!(!stem.ends_with(' ') && !stem.ends_with('.'));
            prop_assert!(!stem.starts_with(' ') && !stem.starts_with('.'));
        }
    }
}
