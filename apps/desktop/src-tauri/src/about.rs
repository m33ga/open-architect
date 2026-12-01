//! The About dialog's licence texts (docs/decisions/0011).
//!
//! Installers place `LICENSE.txt` and the generated
//! `THIRD-PARTY-NOTICES.txt` (`cargo xtask notices`) among the application's
//! resources. A development build has neither and says so.

use serde::Serialize;
use tauri::{AppHandle, Manager, Runtime};
use ts_rs::TS;

/// The licence texts shipped with this installation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LicenceTexts {
    /// Open Architect's own licence, when installed.
    pub licence: Option<String>,
    /// The third party notices, when installed.
    pub third_party: Option<String>,
}

/// Reads the licence texts from the installation's resources.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
pub fn licence_texts<R: Runtime>(app: AppHandle<R>) -> LicenceTexts {
    let read = |name: &str| {
        app.path()
            .resource_dir()
            .ok()
            .and_then(|dir| std::fs::read_to_string(dir.join(name)).ok())
    };
    LicenceTexts {
        licence: read("LICENSE.txt"),
        third_party: read("THIRD-PARTY-NOTICES.txt"),
    }
}
