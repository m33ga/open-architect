//! In-app updates from GitHub Releases (NFR-125, docs/decisions/0011).
//!
//! The Tauri updater plugin reads the release's `latest.json`, downloads the
//! installer of this installation's kind (NSIS, MSI, app bundle, `AppImage`,
//! deb or rpm), checks its minisign signature against the public key
//! compiled into the application and installs it. The web view gets no
//! updater permission of its own: it calls the two commands below, which
//! run only when the user asks (NFR-080).
//!
//! A build without an update key (every local and every unsigned build) and
//! a development build that no installer made report that updates come from
//! elsewhere instead of offering one.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_updater::UpdaterExt;
use ts_rs::TS;

use crate::project::{BridgeError, BridgeErrorKind, BridgeResult};

/// The event sent to the window that installs an update, as the download
/// proceeds.
pub const UPDATE_PROGRESS: &str = "update-progress";

/// Where new versions are announced, for builds that cannot update
/// themselves.
pub const RELEASES_URL: &str = "https://github.com/m33ga/open-architect/releases";

/// The outcome of looking for a new version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum UpdateCheck {
    /// This build cannot update itself; `reason` says why and where new
    /// versions come from instead.
    Unavailable {
        /// What the user should do instead.
        reason: String,
    },
    /// The running version is the newest one.
    UpToDate {
        /// The running version.
        current: String,
    },
    /// A newer version can be installed.
    Available {
        /// The running version.
        current: String,
        /// The new version.
        version: String,
        /// Release notes, Markdown.
        notes: String,
        /// Publication date, RFC 3339, when the release states one.
        date: Option<String>,
    },
}

/// Download progress of an update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
pub struct UpdateProgress {
    /// Bytes downloaded so far.
    #[ts(type = "number")]
    pub downloaded: u64,
    /// Size of the download, when the server states it.
    #[ts(type = "number | null")]
    pub total: Option<u64>,
}

/// The update found by the last check, kept until it is installed.
#[derive(Default)]
pub struct Updates {
    pending: Mutex<Option<tauri_plugin_updater::Update>>,
}

/// Why this build cannot update itself, if it cannot.
fn unavailable<R: Runtime>(app: &AppHandle<R>) -> Option<String> {
    let pubkey = app
        .config()
        .plugins
        .0
        .get("updater")
        .and_then(|updater| updater.get("pubkey"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if pubkey.trim().is_empty() {
        return Some(format!(
            "This build of Open Architect was made without an update key, so it cannot update \
             itself. Download new versions from {RELEASES_URL}."
        ));
    }
    if tauri::utils::platform::bundle_type().is_none() {
        return Some(format!(
            "This copy of Open Architect was not installed by an installer, so it cannot update \
             itself. Download new versions from {RELEASES_URL}."
        ));
    }
    None
}

fn failed(what: &str, error: &tauri_plugin_updater::Error) -> BridgeError {
    BridgeError::new(
        BridgeErrorKind::Internal,
        format!(
            "{what} failed: {error}. Check the internet connection and try again, or download the \
             new version from {RELEASES_URL}."
        ),
    )
}

/// Looks for a newer version (Help > Check for Updates).
///
/// # Errors
///
/// Fails when the release server cannot be reached or answers wrongly.
#[tauri::command]
pub async fn update_check<R: Runtime>(app: AppHandle<R>) -> BridgeResult<UpdateCheck> {
    let current = app.package_info().version.to_string();
    if let Some(reason) = unavailable(&app) {
        return Ok(UpdateCheck::Unavailable { reason });
    }
    let updater = app
        .updater()
        .map_err(|e| failed("Looking for updates", &e))?;
    let found = updater
        .check()
        .await
        .map_err(|e| failed("Looking for updates", &e))?;
    let check = match &found {
        None => UpdateCheck::UpToDate { current },
        Some(update) => UpdateCheck::Available {
            current,
            version: update.version.clone(),
            notes: update.body.clone().unwrap_or_default(),
            date: update.date.map(|d| d.to_string()),
        },
    };
    *app.state::<Updates>()
        .pending
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = found;
    Ok(check)
}

/// Downloads, verifies and installs the update the last check found, then
/// restarts the application. On Windows the installer closes the
/// application itself and starts the new version when it is done.
///
/// # Errors
///
/// Fails when no update was found, or the download, the signature check or
/// the installation fails.
#[tauri::command]
pub async fn update_install<R: Runtime>(
    app: AppHandle<R>,
    window: tauri::Window<R>,
) -> BridgeResult<()> {
    let update = app
        .state::<Updates>()
        .pending
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .ok_or_else(|| {
            BridgeError::new(
                BridgeErrorKind::NotFound,
                "There is no update to install. Check for updates first.",
            )
        })?;
    let mut downloaded = 0u64;
    update
        .download_and_install(
            |chunk, total| {
                downloaded += chunk as u64;
                // A closed window cannot receive the event.
                let _ = window.emit_to(
                    window.label(),
                    UPDATE_PROGRESS,
                    UpdateProgress { downloaded, total },
                );
            },
            || {},
        )
        .await
        .map_err(|e| failed("Installing the update", &e))?;
    app.restart()
}
