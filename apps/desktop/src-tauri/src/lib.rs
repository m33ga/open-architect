//! The Open Architect desktop shell.
//!
//! Decision D-01: a Tauri 2 application whose user interface is TypeScript and
//! React. The shell is a thin adapter: it exposes `oa-app` and the renderer
//! to the web view through typed commands and holds no model state of its
//! own. The TypeScript types of every command payload are generated from the
//! Rust types in this crate with `ts-rs`, so the two sides cannot drift.
//!
//! Layering: the top layer. It is the only crate allowed to depend on the web
//! view (NFR-141).

mod diagram;
mod samples;
mod wire;

use serde::Serialize;
use ts_rs::TS;

pub use diagram::{
    DiagramError, DiagramErrorKind, DiagramRef, DiagramService, DiagramSummary, FontSelection,
    RenderOptions, VisualProfile,
};
pub use wire::{DisplayItem, DisplayList, GradientStop, LineCap, LineJoin, Paint, PlacedGlyph};

/// Product identity shown in the status bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(rename = "AppInfo")]
pub struct AppInfoDto {
    /// Human readable product name.
    pub name: String,
    /// Semantic version of the application.
    pub version: String,
}

impl From<oa_app::AppInfo> for AppInfoDto {
    fn from(info: oa_app::AppInfo) -> Self {
        Self {
            name: info.name.to_owned(),
            version: info.version.to_owned(),
        }
    }
}

/// Returns the product name and version.
#[tauri::command]
fn app_info() -> AppInfoDto {
    oa_app::AppInfo::current().into()
}

/// Lists the diagrams the shell can open.
#[tauri::command(async)]
fn list_diagrams() -> Result<Vec<DiagramSummary>, DiagramError> {
    DiagramService::list()
}

/// Renders a diagram into the display list of the canvas painter. Runs off
/// the main thread, so a large diagram never blocks the window.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands command arguments over by value"
)]
fn render_diagram(
    service: tauri::State<'_, DiagramService>,
    diagram: DiagramRef,
    options: RenderOptions,
) -> Result<DisplayList, DiagramError> {
    service.render(&diagram, &options)
}

/// Starts the desktop application and blocks until it exits.
///
/// # Panics
///
/// Panics when the window system or the web view cannot be initialised.
pub fn run() {
    tauri::Builder::default()
        .manage(DiagramService::new(FontSelection::Installed))
        .invoke_handler(tauri::generate_handler![
            app_info,
            list_diagrams,
            render_diagram
        ])
        .run(tauri::generate_context!())
        .expect("the Open Architect window starts");
}

#[cfg(test)]
mod tests {
    use ts_rs::TS;

    use super::{
        AppInfoDto, DiagramError, DiagramErrorKind, DiagramRef, DiagramSummary, DisplayItem,
        DisplayList, GradientStop, LineCap, LineJoin, Paint, PlacedGlyph, RenderOptions,
        VisualProfile, app_info,
    };

    /// The committed bindings, relative to this crate, and the Rust types
    /// each file declares. Regenerate them with
    /// `cargo test -p open-architect-desktop -- --ignored regenerate`.
    fn bindings() -> Vec<(&'static str, Vec<String>)> {
        let cfg = ts_rs::Config::default();
        vec![
            ("../src/bindings/AppInfo.ts", vec![AppInfoDto::decl(&cfg)]),
            (
                "../src/bindings/diagram.ts",
                vec![
                    DiagramRef::decl(&cfg),
                    VisualProfile::decl(&cfg),
                    DiagramSummary::decl(&cfg),
                    RenderOptions::decl(&cfg),
                    DiagramErrorKind::decl(&cfg),
                    DiagramError::decl(&cfg),
                    DisplayList::decl(&cfg),
                    DisplayItem::decl(&cfg),
                    PlacedGlyph::decl(&cfg),
                    Paint::decl(&cfg),
                    GradientStop::decl(&cfg),
                    LineCap::decl(&cfg),
                    LineJoin::decl(&cfg),
                ],
            ),
        ]
    }

    fn file_text(decls: &[String]) -> String {
        let mut out =
            String::from("// Generated from apps/desktop/src-tauri/src by ts-rs. Do not edit.\n");
        for decl in decls {
            let body: Vec<&str> = decl.lines().map(str::trim_end).collect();
            out.push_str("\nexport ");
            out.push_str(&body.join("\n"));
            out.push('\n');
        }
        out
    }

    fn path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    #[test]
    fn app_info_reports_the_application_identity() {
        let info = app_info();
        let expected = oa_app::AppInfo::current();
        assert_eq!(info.name, expected.name);
        assert_eq!(info.version, expected.version);
    }

    #[test]
    fn app_info_serializes_as_the_front_end_expects() {
        let json = serde_json::to_string(&app_info()).unwrap();
        assert!(json.contains("\"name\":\"Open Architect\""), "{json}");
        assert!(json.contains("\"version\":"), "{json}");
    }

    /// The committed bindings must match the Rust types.
    #[test]
    fn typescript_bindings_are_up_to_date() {
        for (file, decls) in bindings() {
            let committed = std::fs::read_to_string(path(file))
                .unwrap_or_default()
                .replace("\r\n", "\n");
            assert_eq!(
                committed,
                file_text(&decls),
                "{file} is stale; run `cargo test -p open-architect-desktop -- --ignored regenerate`"
            );
        }
    }

    #[test]
    #[ignore = "writes the TypeScript bindings; run explicitly"]
    fn regenerate_bindings() {
        for (file, decls) in bindings() {
            std::fs::write(path(file), file_text(&decls)).unwrap();
        }
    }
}
