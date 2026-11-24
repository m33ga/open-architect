//! Generates the Tauri context and the permissions of the application
//! commands. Every command must be listed here so that it gets an
//! `allow-<command>` permission that a capability can grant.

fn main() {
    // The window and executable icons are embedded at compile time, but the
    // Tauri build step does not watch the icon files, so a regenerated icon
    // set would otherwise leave a stale icon in the binary.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&["app_info", "list_diagrams", "render_diagram"]),
    ))
    .expect("the Tauri build step succeeds");
}
