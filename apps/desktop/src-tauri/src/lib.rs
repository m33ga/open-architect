//! The Open Architect desktop shell.
//!
//! Decision D-01: a Tauri 2 application whose user interface is TypeScript and
//! React. The shell is a thin adapter: it exposes `oa-app` and the renderer
//! to the web view through typed commands and holds no model state of its
//! own. The TypeScript types of every command payload are generated from the
//! Rust types in this crate with `ts-rs`, so the two sides cannot drift.
//!
//! Each window has its own project session (`project`), edits run as
//! `oa-app` commands (`edit`), the diagram view hit tests against the
//! geometry the renderer reports (`canvas`), and the Browser and Inspector
//! read plain records (`inspect`). Decision record
//! `docs/decisions/0005-desktop-editing.md` explains the design.
//!
//! Layering: the top layer. It is the only crate allowed to depend on the web
//! view (NFR-141).

pub mod canvas;
mod diagram;
pub mod edit;
pub mod inspect;
pub mod project;
mod samples;
mod wire;

use std::path::PathBuf;
use std::sync::Arc;

use oa_app::Ref;
use oa_geom::{Point, Rect};
use oa_notation::ProfileId;
use serde::Serialize;
use tauri::{Emitter, Manager};
use ts_rs::TS;

pub use canvas::{
    Box2, CanvasHit, ConnectorEndName, ConnectorGeometry, ElementGeometry, Handle, HandleBox,
    Items, RenderedDiagram, SelectionGeometry, Tool, ToolKind, ToolPage, View, ViewCache,
};
pub use diagram::{
    DiagramError, DiagramErrorKind, DiagramRef, DiagramService, DiagramSummary, FontSelection,
    RenderOptions, VisualProfile,
};
pub use edit::{
    ArrangeChange, AttributeFields, ConnectorFields, Created, DiagramOptionFields, EditOp,
    EditResult, ElementFields, EndFields, LineStyle, ObjectBounds, OperationFields,
    ParameterFields, PlaceOn, ZOrderChange,
};
pub use inspect::{
    AttributeInfo, ConnectorInfo, DiagramInfo, DiagramOptionsInfo, ElementInfo, EndInfo,
    Inspection, ObjectAppearance, OperationInfo, PackageInfo, ParameterInfo, Tag, TreeItem,
    TreeMatch,
};
pub use project::{
    BridgeError, BridgeErrorKind, BridgeResult, History, Hosts, ProjectChanged, ProjectHost,
    ProjectInfo, SessionActor, Workspace,
};
pub use wire::{DisplayItem, DisplayList, GradientStop, LineCap, LineJoin, Paint, PlacedGlyph};

/// The event sent to a window after its project changed.
pub const PROJECT_CHANGED: &str = "project-changed";
/// The event sent to a window when a file is dropped on it.
pub const FILE_DROPPED: &str = "file-dropped";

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

/// A diagram type the user can create (FR-DGM-009).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiagramTypeInfo {
    /// Stored type name.
    pub name: String,
    /// Name shown to users.
    pub label: String,
    /// `true` when the Toolbox has pages of its own for the type, so its
    /// elements can be drawn.
    pub has_tools: bool,
}

/// Returns the product name and version.
#[tauri::command]
fn app_info() -> AppInfoDto {
    oa_app::AppInfo::current().into()
}

/// Lists the sample diagrams.
#[tauri::command(async)]
fn list_diagrams() -> Result<Vec<DiagramSummary>, DiagramError> {
    DiagramService::list()
}

type HostsState<'a> = tauri::State<'a, Hosts>;

fn host(window: &tauri::Window, hosts: &Hosts) -> Arc<ProjectHost> {
    hosts.of(window.label())
}

fn diagram_error(error: BridgeError) -> DiagramError {
    DiagramError {
        kind: match error.kind {
            BridgeErrorKind::NotFound => DiagramErrorKind::UnknownDiagram,
            _ => DiagramErrorKind::RenderFailed,
        },
        message: error.message,
    }
}

/// Renders a sample or project diagram for the canvas. Runs off the main
/// thread, so a large diagram never blocks the window.
#[tauri::command(async)]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri hands command arguments over by value"
)]
fn render_diagram(
    window: tauri::Window,
    service: tauri::State<'_, DiagramService>,
    hosts: HostsState<'_>,
    diagram: DiagramRef,
    options: RenderOptions,
) -> Result<RenderedDiagram, DiagramError> {
    match &diagram {
        DiagramRef::Sample { .. } => service.render_view(&diagram, &options),
        DiagramRef::Project { id } => {
            let host = host(&window, &hosts);
            let id = id.clone();
            let reference = Ref::parse(&id);
            let (projection, index, revision, diagram_type, owner, editable) = host
                .actor
                .call(move |ws| -> BridgeResult<_> {
                    let revision = ws.revision();
                    let project = ws.project()?;
                    let q = project.session.query();
                    let projection = q.diagram_scene(&reference)?;
                    let index = q.diagram_index(&reference, &projection)?;
                    let d = q.diagram(&reference)?;
                    let stored =
                        oa_app::Resolver::new(project.session.model(), None).diagram(&reference)?;
                    let owner = match stored.parent {
                        Some(element) => project.session.model().element(element)?.guid,
                        None => project.session.model().package(stored.package)?.guid,
                    };
                    Ok((
                        projection,
                        index,
                        revision,
                        d.summary.item_type,
                        owner.to_string(),
                        !project.info.read_only,
                    ))
                })
                .and_then(|r| r)
                .map_err(diagram_error)?;
            let profile = options.profile.map(ProfileId::from);
            let (list, layout) = service
                .renderer()
                .render_with_layout(&projection.scene, profile)
                .map_err(|error| DiagramError {
                    kind: DiagramErrorKind::RenderFailed,
                    message: format!(
                        "The diagram \"{}\" cannot be drawn: {error}. Undo the last change or report the problem.",
                        projection.scene.name
                    ),
                })?;
            let rendered = RenderedDiagram {
                list: DisplayList::from(&list),
                origin_x: layout.origin.x,
                origin_y: layout.origin.y,
                revision,
                editable,
                diagram_type: Some(diagram_type),
                owner: Some(owner),
                name: projection.scene.name.clone(),
                approximations: projection.approximations,
            };
            host.views.store(
                &id,
                View {
                    revision,
                    layout,
                    index,
                },
            );
            Ok(rendered)
        }
    }
}

fn notifier(app: &tauri::AppHandle, label: &str) -> project::Notify {
    let app = app.clone();
    let label = label.to_owned();
    Arc::new(move |event: ProjectChanged| {
        // A closed window cannot receive the event; nothing to do then.
        let _ = app.emit_to(label.as_str(), PROJECT_CHANGED, event);
    })
}

/// Opens a project file (FR-UI-002); `read_only` opens it without write
/// access.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn project_open(
    window: tauri::Window,
    app: tauri::AppHandle,
    hosts: HostsState<'_>,
    path: String,
    read_only: bool,
) -> BridgeResult<ProjectInfo> {
    let host = host(&window, &hosts);
    let notify = notifier(&app, window.label());
    host.views.clear();
    host.actor
        .call(move |ws| project::open(ws, &PathBuf::from(path), false, read_only, notify))?
}

/// Creates a project file and opens it (FR-UI-001).
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn project_new(
    window: tauri::Window,
    app: tauri::AppHandle,
    hosts: HostsState<'_>,
    path: String,
) -> BridgeResult<ProjectInfo> {
    let host = host(&window, &hosts);
    let notify = notifier(&app, window.label());
    host.views.clear();
    host.actor
        .call(move |ws| project::open(ws, &PathBuf::from(path), true, false, notify))?
}

/// Closes the open project (FR-UI-004).
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn project_close(window: tauri::Window, hosts: HostsState<'_>) -> BridgeResult<()> {
    let host = host(&window, &hosts);
    host.views.clear();
    host.actor.call(project::close)
}

/// The project open in this window, if any.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn project_current(
    window: tauri::Window,
    hosts: HostsState<'_>,
) -> BridgeResult<Option<ProjectInfo>> {
    host(&window, &hosts)
        .actor
        .call(|ws| ws.project().ok().map(|p| p.info.clone()))
}

/// The project file named on the command line, once.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn project_startup(hosts: HostsState<'_>) -> Option<String> {
    hosts.take_startup().map(|p| p.display().to_string())
}

/// Shows the system file dialog to choose a project file to open, or a new
/// file name when `create` is set; `null` when the user cancels.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn pick_project_file(window: tauri::Window, create: bool) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;
    let dialog = window
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("Project files", &["qea", "qeax"]);
    let picked = if create {
        dialog
            .set_title("New Project")
            .set_file_name("Model.qea")
            .blocking_save_file()
    } else {
        dialog.set_title("Open Project").blocking_pick_file()
    };
    picked
        .and_then(|p| p.into_path().ok())
        .map(|p| p.display().to_string())
}

/// The Browser nodes under a package or element, or the model roots.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn browser_children(
    window: tauri::Window,
    hosts: HostsState<'_>,
    parent: Option<String>,
) -> BridgeResult<Vec<TreeItem>> {
    host(&window, &hosts).actor.call(move |ws| {
        let q = ws.project()?.session.query();
        let parent = parent.as_deref().map(Ref::parse);
        Ok(q.browser_children(parent.as_ref())?
            .into_iter()
            .map(TreeItem::from)
            .collect())
    })?
}

/// Browser nodes whose name contains a text, with their ancestors.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn browser_filter(
    window: tauri::Window,
    hosts: HostsState<'_>,
    text: String,
) -> BridgeResult<Vec<TreeMatch>> {
    host(&window, &hosts).actor.call(move |ws| {
        let q = ws.project()?.session.query();
        Ok(q.browser_filter(&text, 500)?
            .into_iter()
            .map(|m| TreeMatch {
                item: m.node.into(),
                ancestors: m.ancestors.iter().map(ToString::to_string).collect(),
            })
            .collect())
    })?
}

/// The ancestors of an item, root first (FR-UI-1383).
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn browser_ancestors(
    window: tauri::Window,
    hosts: HostsState<'_>,
    item: String,
) -> BridgeResult<Vec<String>> {
    host(&window, &hosts).actor.call(move |ws| {
        let q = ws.project()?.session.query();
        Ok(q.browser_ancestors(&Ref::parse(&item))?
            .iter()
            .map(ToString::to_string)
            .collect())
    })?
}

/// What the Inspector shows for an item.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn inspect_item(
    window: tauri::Window,
    hosts: HostsState<'_>,
    item: String,
    diagram: Option<String>,
) -> BridgeResult<Inspection> {
    host(&window, &hosts)
        .actor
        .call(move |ws| inspect::inspect(&ws.project()?.session, &item, diagram.as_deref()))?
}

/// Runs an edit as one undo step.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn edit_model(
    window: tauri::Window,
    hosts: HostsState<'_>,
    op: EditOp,
) -> BridgeResult<EditResult> {
    let host = host(&window, &hosts);
    let views = Arc::clone(&host.views);
    host.actor.call(move |ws| edit::run(ws, &views, &op))?
}

/// Undoes the newest step; returns its name.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn undo(window: tauri::Window, hosts: HostsState<'_>) -> BridgeResult<Option<String>> {
    host(&window, &hosts)
        .actor
        .call(|ws| project::undo_redo(ws, false))?
}

/// Redoes the newest undone step; returns its name.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn redo(window: tauri::Window, hosts: HostsState<'_>) -> BridgeResult<Option<String>> {
    host(&window, &hosts)
        .actor
        .call(|ws| project::undo_redo(ws, true))?
}

/// The undo and redo history.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn history(window: tauri::Window, hosts: HostsState<'_>) -> BridgeResult<History> {
    host(&window, &hosts).actor.call(project::history)?
}

/// What lies under a diagram point; `selected` are the selected GUIDs,
/// whose handles are hit first.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn hit_test(
    window: tauri::Window,
    hosts: HostsState<'_>,
    diagram: String,
    x: f64,
    y: f64,
    zoom: f64,
    selected: Vec<String>,
) -> BridgeResult<Option<CanvasHit>> {
    host(&window, &hosts)
        .views
        .with(&diagram, |v| v.hit(Point::new(x, y), zoom, &selected))
}

/// The front most element under a point, ignoring `except`.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn element_at(
    window: tauri::Window,
    hosts: HostsState<'_>,
    diagram: String,
    x: f64,
    y: f64,
    except: Vec<String>,
) -> BridgeResult<Option<ElementGeometry>> {
    host(&window, &hosts)
        .views
        .with(&diagram, |v| v.element_at(Point::new(x, y), &except))
}

/// The elements and connectors wholly inside a rectangle, or all of them
/// without one.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn items_within(
    window: tauri::Window,
    hosts: HostsState<'_>,
    diagram: String,
    rect: Option<Box2>,
) -> BridgeResult<Items> {
    host(&window, &hosts).views.with(&diagram, |v| match rect {
        Some(r) => v.within(Rect::new(r.x, r.y, r.w, r.h)),
        None => v.all(),
    })
}

/// The geometry of the selected items, with handles for `zoom`.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn selection_geometry(
    window: tauri::Window,
    hosts: HostsState<'_>,
    diagram: String,
    selected: Vec<String>,
    zoom: f64,
) -> BridgeResult<SelectionGeometry> {
    host(&window, &hosts)
        .views
        .with(&diagram, |v| v.selection(&selected, zoom))
}

/// The Toolbox pages of a diagram type.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn toolbox(service: tauri::State<'_, DiagramService>, diagram_type: String) -> Vec<ToolPage> {
    canvas::toolbox(service.renderer().registry(), &diagram_type)
}

/// The diagram types the user can create.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn diagram_types(service: tauri::State<'_, DiagramService>) -> Vec<DiagramTypeInfo> {
    let registry = service.renderer().registry();
    let common = registry.toolboxes().for_diagram("").len();
    registry
        .metamodel()
        .diagram_types()
        .iter()
        .map(|t| DiagramTypeInfo {
            name: t.name.clone(),
            label: t.label.clone(),
            has_tools: registry.toolboxes().for_diagram(&t.name).len() > common,
        })
        .collect()
}

/// Why a connector may not join two elements, or `null` when it may.
#[tauri::command(async)]
#[expect(clippy::needless_pass_by_value, reason = "Tauri command arguments")]
fn check_connection(
    window: tauri::Window,
    hosts: HostsState<'_>,
    connector_type: String,
    stereotype: String,
    source: String,
    target: String,
) -> BridgeResult<Option<String>> {
    host(&window, &hosts).actor.call(move |ws| {
        let session = &ws.project()?.session;
        Ok(session
            .check_connection(
                &oa_model::ConnectorType::parse(&connector_type),
                &stereotype,
                &Ref::parse(&source),
                &Ref::parse(&target),
            )
            .err()
            .map(|e| BridgeError::from(e).message))
    })?
}

/// The project file named on the command line, if any.
fn startup_path() -> Option<PathBuf> {
    std::env::args_os().skip(1).map(PathBuf::from).find(|p| {
        p.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("qea") || e.eq_ignore_ascii_case("qeax"))
    })
}

/// Starts the desktop application and blocks until it exits.
///
/// # Panics
///
/// Panics when the window system or the web view cannot be initialised.
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(DiagramService::new(FontSelection::Installed))
        .manage(Hosts::with_startup(startup_path()))
        .setup(|app| {
            for window in app.webview_windows().values() {
                let target = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop {
                        paths, ..
                    }) = event
                        && let Some(path) = paths.first()
                    {
                        // A closed window cannot receive the event.
                        let _ = target.emit_to(
                            target.label(),
                            FILE_DROPPED,
                            path.display().to_string(),
                        );
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            list_diagrams,
            render_diagram,
            project_open,
            project_new,
            project_close,
            project_current,
            project_startup,
            pick_project_file,
            browser_children,
            browser_filter,
            browser_ancestors,
            inspect_item,
            edit_model,
            undo,
            redo,
            history,
            hit_test,
            element_at,
            items_within,
            selection_geometry,
            toolbox,
            diagram_types,
            check_connection,
        ])
        .run(tauri::generate_context!())
        .expect("the Open Architect window starts");
}

#[cfg(test)]
mod tests {
    use ts_rs::TS;

    use super::{
        AppInfoDto, ArrangeChange, AttributeFields, AttributeInfo, Box2, BridgeError,
        BridgeErrorKind, CanvasHit, ConnectorEndName, ConnectorFields, ConnectorGeometry,
        ConnectorInfo, Created, DiagramError, DiagramErrorKind, DiagramInfo, DiagramOptionFields,
        DiagramOptionsInfo, DiagramRef, DiagramSummary, DiagramTypeInfo, DisplayItem, DisplayList,
        EditOp, EditResult, ElementFields, ElementGeometry, ElementInfo, EndFields, EndInfo,
        GradientStop, Handle, HandleBox, History, Inspection, Items, LineCap, LineJoin, LineStyle,
        ObjectAppearance, ObjectBounds, OperationFields, OperationInfo, PackageInfo, Paint,
        ParameterFields, ParameterInfo, PlaceOn, PlacedGlyph, ProjectChanged, ProjectInfo,
        RenderOptions, RenderedDiagram, SelectionGeometry, Tag, Tool, ToolKind, ToolPage, TreeItem,
        TreeMatch, VisualProfile, ZOrderChange, app_info,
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
                    RenderedDiagram::decl(&cfg),
                ],
            ),
            (
                "../src/bindings/project.ts",
                vec![
                    BridgeErrorKind::decl(&cfg),
                    BridgeError::decl(&cfg),
                    ProjectInfo::decl(&cfg),
                    History::decl(&cfg),
                    ProjectChanged::decl(&cfg),
                    TreeItem::decl(&cfg),
                    TreeMatch::decl(&cfg),
                    DiagramTypeInfo::decl(&cfg),
                ],
            ),
            (
                "../src/bindings/canvas.ts",
                vec![
                    Handle::decl(&cfg),
                    ConnectorEndName::decl(&cfg),
                    CanvasHit::decl(&cfg),
                    Box2::decl(&cfg),
                    HandleBox::decl(&cfg),
                    ElementGeometry::decl(&cfg),
                    ConnectorGeometry::decl(&cfg),
                    Items::decl(&cfg),
                    SelectionGeometry::decl(&cfg),
                    ToolKind::decl(&cfg),
                    Tool::decl(&cfg),
                    ToolPage::decl(&cfg),
                ],
            ),
            (
                "../src/bindings/edit.ts",
                vec![
                    PlaceOn::decl(&cfg),
                    ObjectBounds::decl(&cfg),
                    LineStyle::decl(&cfg),
                    ZOrderChange::decl(&cfg),
                    ArrangeChange::decl(&cfg),
                    ElementFields::decl(&cfg),
                    AttributeFields::decl(&cfg),
                    OperationFields::decl(&cfg),
                    ParameterFields::decl(&cfg),
                    EndFields::decl(&cfg),
                    ConnectorFields::decl(&cfg),
                    DiagramOptionFields::decl(&cfg),
                    EditOp::decl(&cfg),
                    Created::decl(&cfg),
                    EditResult::decl(&cfg),
                ],
            ),
            (
                "../src/bindings/inspect.ts",
                vec![
                    Tag::decl(&cfg),
                    ParameterInfo::decl(&cfg),
                    AttributeInfo::decl(&cfg),
                    OperationInfo::decl(&cfg),
                    ObjectAppearance::decl(&cfg),
                    ElementInfo::decl(&cfg),
                    EndInfo::decl(&cfg),
                    ConnectorInfo::decl(&cfg),
                    DiagramOptionsInfo::decl(&cfg),
                    DiagramInfo::decl(&cfg),
                    PackageInfo::decl(&cfg),
                    Inspection::decl(&cfg),
                ],
            ),
        ]
    }

    /// The name a declaration declares (`type Name = ...`).
    fn declared(decl: &str) -> &str {
        decl.split_whitespace().nth(1).unwrap_or_default()
    }

    /// Whether `text` names `name` as a whole word.
    fn mentions(text: &str, name: &str) -> bool {
        text.match_indices(name).any(|(at, _)| {
            let before = text[..at].chars().next_back();
            let after = text[at + name.len()..].chars().next();
            let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            !word(before) && !word(after)
        })
    }

    /// The text of every bindings file, importing the types it uses from
    /// the other files.
    fn texts() -> Vec<(&'static str, String)> {
        let files = bindings();
        files
            .iter()
            .map(|(file, decls)| {
                // Type names in doc comments are not uses.
                let body: String = decls
                    .join("\n")
                    .split("/**")
                    .map(|part| part.split_once("*/").map_or(part, |(_, code)| code))
                    .collect();
                let mut imports = String::new();
                for (other, other_decls) in &files {
                    if other == file {
                        continue;
                    }
                    let used: Vec<&str> = other_decls
                        .iter()
                        .map(|d| declared(d))
                        .filter(|name| mentions(&body, name))
                        .collect();
                    if !used.is_empty() {
                        let module = other
                            .rsplit('/')
                            .next()
                            .unwrap_or_default()
                            .trim_end_matches(".ts");
                        imports.push_str("import type { ");
                        imports.push_str(&used.join(", "));
                        imports.push_str(" } from \"./");
                        imports.push_str(module);
                        imports.push_str("\";\n");
                    }
                }
                (*file, file_text(&imports, decls))
            })
            .collect()
    }

    fn file_text(imports: &str, decls: &[String]) -> String {
        let mut out =
            String::from("// Generated from apps/desktop/src-tauri/src by ts-rs. Do not edit.\n");
        if !imports.is_empty() {
            out.push('\n');
            out.push_str(imports);
        }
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
        for (file, text) in texts() {
            let committed = std::fs::read_to_string(path(file))
                .unwrap_or_default()
                .replace("\r\n", "\n");
            assert_eq!(
                committed, text,
                "{file} is stale; run `cargo test -p open-architect-desktop -- --ignored regenerate`"
            );
        }
    }

    #[test]
    #[ignore = "writes the TypeScript bindings; run explicitly"]
    fn regenerate_bindings() {
        for (file, text) in texts() {
            std::fs::write(path(file), text).unwrap();
        }
    }
}
