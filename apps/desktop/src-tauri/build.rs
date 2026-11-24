//! Generates the Tauri context and the permissions of the application
//! commands. Every command must be listed here so that it gets an
//! `allow-<command>` permission that a capability can grant.

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["app_info"])),
    )
    .expect("the Tauri build step succeeds");
}
