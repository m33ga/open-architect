//! Project tools (FR-MCP-020, FR-MCP-021).

#![allow(
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    reason = "tool handlers share one signature: owned arguments in, a result out"
)]
use std::path::PathBuf;

use rmcp::model::ContentBlock;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Effect, ToolDef, call};
use crate::error::ToolResult;
use crate::host::Host;
use crate::views::ItemView;

/// No arguments.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct NoArgs {}

/// Counts of the model.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct Counts {
    /// Packages, including model roots.
    pub packages: i64,
    /// Elements, without package twins.
    pub elements: i64,
    /// Connectors.
    pub connectors: i64,
    /// Diagrams.
    pub diagrams: i64,
    /// Attributes.
    pub attributes: i64,
    /// Operations.
    pub operations: i64,
}

/// Project information.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct ProjectView {
    /// Project file.
    pub path: String,
    /// File format (`qea`, `qeax`).
    pub format: String,
    /// Name of the first model root.
    pub name: String,
    /// Model roots: start paths here (`Model/...`).
    pub roots: Vec<ItemView>,
    /// Counts.
    pub counts: Counts,
    /// Enabled technologies.
    pub technologies: Vec<String>,
    /// `true` when changes are not yet in the file. Every change is
    /// committed when its call returns, so this is always `false`.
    pub unsaved_changes: bool,
    /// Opened read only.
    pub read_only: bool,
    /// The access level of this server: `read-only`, `read-write` or
    /// `confirm-destructive`.
    pub access: String,
    /// Undo steps available.
    pub undo_steps: usize,
}

fn info(host: &mut Host<'_>, _: NoArgs) -> ToolResult<(ProjectView, Vec<ContentBlock>)> {
    let access = host.config().access.name().to_owned();
    let session = host.session()?;
    let info = session.query().project_info()?;
    let s = &info.stats;
    Ok((
        ProjectView {
            path: info.path.display().to_string(),
            format: info.format,
            name: info.name,
            roots: info.roots.iter().map(Into::into).collect(),
            counts: Counts {
                packages: s.packages,
                elements: s.elements,
                connectors: s.connectors,
                diagrams: s.diagrams,
                attributes: s.attributes,
                operations: s.operations,
            },
            technologies: vec!["UML".to_owned()],
            unsaved_changes: false,
            read_only: info.read_only,
            access,
            undo_steps: session.undo_names().len(),
        },
        Vec::new(),
    ))
}

/// A project file.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PathArgs {
    /// Absolute path of a `.qea` or `.qeax` project file.
    pub path: PathBuf,
}

fn open(host: &mut Host<'_>, args: PathArgs) -> ToolResult<(ProjectView, Vec<ContentBlock>)> {
    host.open(&args.path, false)?;
    info(host, NoArgs {})
}

fn create(host: &mut Host<'_>, args: PathArgs) -> ToolResult<(ProjectView, Vec<ContentBlock>)> {
    host.open(&args.path, true)?;
    info(host, NoArgs {})
}

/// The saved state.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct SavedView {
    /// Project file.
    pub path: String,
    /// Always `true`: changes are committed when each call returns.
    pub saved: bool,
}

fn save(host: &mut Host<'_>, _: NoArgs) -> ToolResult<(SavedView, Vec<ContentBlock>)> {
    let path = host
        .session()?
        .repository()
        .location()
        .display()
        .to_string();
    Ok((SavedView { path, saved: true }, Vec::new()))
}

pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        call(
            "project_info",
            "Project information",
            Effect::Read,
            true,
            "Describes the open project: file, model roots (start every path with a root \
             name, usually `Model`), counts of packages, elements, connectors and diagrams, \
             and the access level. Call it first.",
            info,
        ),
        call(
            "project_open",
            "Open project",
            Effect::Write,
            true,
            "Opens a project file. A server started with a project is bound to it and opens \
             no other file; a server started without one opens files inside the directories \
             the user allowed.",
            open,
        ),
        call(
            "project_create",
            "Create project",
            Effect::Write,
            false,
            "Creates a new, empty project file with a `Model` root and opens it. Only for a \
             server started without a project; the file must be inside an allowed directory.",
            create,
        ),
        call(
            "project_save",
            "Save project",
            Effect::Write,
            true,
            "Every change is written to the project file when its call returns, so saving is \
             never needed; this confirms where the project is stored.",
            save,
        ),
    ]
}
