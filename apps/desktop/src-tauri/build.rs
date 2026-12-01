//! Generates the Tauri context and the permissions of the application
//! commands. Every command must be listed here so that it gets an
//! `allow-<command>` permission that a capability can grant.

fn main() {
    // The window and executable icons are embedded at compile time, but the
    // Tauri build step does not watch the icon files, so a regenerated icon
    // set would otherwise leave a stale icon in the binary.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "app_info",
            "list_diagrams",
            "render_diagram",
            "project_open",
            "project_new",
            "project_close",
            "project_current",
            "project_startup",
            "pick_project_file",
            "browser_children",
            "browser_filter",
            "browser_ancestors",
            "inspect_item",
            "edit_model",
            "undo",
            "redo",
            "history",
            "hit_test",
            "element_at",
            "items_within",
            "selection_geometry",
            "toolbox",
            "diagram_types",
            "check_connection",
            "preview_edit",
            "neighbour",
            "find_in_diagram",
            "quick_links",
            "toolbox_pages",
            "open_window",
            "agents_status",
            "agents_set_enabled",
            "agents_set_access",
            "agents_activity",
            "agents_clear_activity",
            "agents_selection",
            "agents_confirm",
            "agents_revert",
            "agents_reset_token",
            "agents_connect_info",
            "agents_connect",
            "update_check",
            "update_install",
            "licence_texts",
        ]),
    ))
    .expect("the Tauri build step succeeds");
}
