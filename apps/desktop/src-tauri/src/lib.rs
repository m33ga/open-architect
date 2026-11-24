//! The Open Architect desktop shell.
//!
//! Decision D-01: a Tauri 2 application whose user interface is TypeScript and
//! React. The shell is a thin adapter: it exposes `oa-app` to the web view
//! through typed commands and holds no model state of its own. The
//! TypeScript types of every command payload are generated from the Rust
//! types in this crate with `ts-rs`, so the two sides cannot drift.
//!
//! Layering: the top layer. It is the only crate allowed to depend on the web
//! view (NFR-141).

use serde::Serialize;
use ts_rs::TS;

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

/// Starts the desktop application and blocks until it exits.
///
/// # Panics
///
/// Panics when the window system or the web view cannot be initialised.
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!())
        .expect("the Open Architect window starts");
}

#[cfg(test)]
mod tests {
    use ts_rs::TS;

    use super::{AppInfoDto, app_info};

    /// Path of the committed TypeScript bindings, relative to this crate.
    const BINDINGS: &str = "../src/bindings/AppInfo.ts";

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

    /// The committed bindings must match the Rust types. Regenerate them with
    /// `cargo test -p open-architect-desktop -- --ignored regenerate`.
    #[test]
    fn typescript_bindings_are_up_to_date() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(BINDINGS);
        let committed = std::fs::read_to_string(&path)
            .unwrap_or_default()
            .replace("\r\n", "\n");
        assert_eq!(
            committed,
            expected_bindings(),
            "{} is stale; run `cargo test -p open-architect-desktop -- --ignored regenerate`",
            path.display()
        );
    }

    #[test]
    #[ignore = "writes the TypeScript bindings; run explicitly"]
    fn regenerate_bindings() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(BINDINGS);
        std::fs::write(path, expected_bindings()).unwrap();
    }

    fn expected_bindings() -> String {
        let decl = AppInfoDto::decl(&ts_rs::Config::default());
        let body: Vec<&str> = decl.lines().map(str::trim_end).collect();
        format!(
            "// Generated from apps/desktop/src-tauri/src/lib.rs by ts-rs. Do not edit.\n\n\
             export {}\n",
            body.join("\n")
        )
    }
}
