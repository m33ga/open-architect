//! Diagram tools (SRS 12.4): creating and editing diagrams, placement,
//! layout, appearance, notes, the declarative `diagram_build`, rendering
//! and export.

#![allow(
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    reason = "tool handlers share one signature: owned arguments in, a result out"
)]
use std::collections::HashMap;
use std::path::PathBuf;

use rmcp::model::ContentBlock;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use oa_app::{Command, DiagramPatch, ElementSpec, LayoutSpec, Placement, Queries, Ref};
use oa_layout::{CycleRemoval, Layering, LayoutDirection};
use oa_model::ElementType;
use oa_model::codec::{Appearance, Colorref, DiagramPoint, LineStyle};
use oa_notation::ProfileId;
use oa_render::{
    DiagramScene, RasterOptions, Renderer, SvgOptions, SvgText, base64_encode, to_png_with, to_svg,
};

use super::args::{AttributeArg, DiagramTypeName, ElementTypeName, OperationArg, TagArg};
use super::model::{ConnectorCreateArgs, DeleteArgs, connector_command, internal_alias};
use super::{Ctx, Effect, Plan, ToolDef, call, write};
use crate::error::{ToolError, ToolResult};
use crate::host::Host;
use crate::views::{ChangeView, ItemView};

/// Longest side of a rendered PNG in pixels (FR-MCP-066).
pub(super) const MAX_IMAGE_SIDE: f64 = 4096.0;

fn r(text: &str) -> Ref {
    Ref::parse(text)
}

fn plan(step: impl Into<String>, commands: Vec<Command>) -> ToolResult<Plan> {
    Ok(Plan {
        step: step.into(),
        commands,
    })
}

/// Arguments of `diagram_create`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DiagramCreateArgs {
    /// Owning package, or an element for a child diagram.
    pub owner: String,
    /// Diagram type.
    #[serde(rename = "type")]
    pub diagram_type: DiagramTypeName,
    /// Name.
    pub name: String,
    /// Notes.
    #[serde(default)]
    pub notes: String,
    /// Alias for later references in the same batch (`$alias`).
    #[serde(default, rename = "as")]
    pub local: Option<String>,
}

fn diagram_create(cx: &Ctx<'_>, a: DiagramCreateArgs) -> ToolResult<Plan> {
    let diagram_type = a.diagram_type.resolve(cx.notation())?;
    plan(
        format!("Create diagram {}", a.name),
        vec![Command::CreateDiagram {
            owner: r(&a.owner),
            diagram_type,
            name: a.name,
            notes: a.notes,
            local: a.local,
        }],
    )
}

/// Per diagram display options (FR-MCP-067); omitted options keep their
/// value.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DisplayOptions {
    /// Show attribute compartments.
    #[serde(default)]
    pub show_attributes: Option<bool>,
    /// Show operation compartments.
    #[serde(default)]
    pub show_operations: Option<bool>,
    /// Show element stereotypes.
    #[serde(default)]
    pub show_element_stereotypes: Option<bool>,
    /// Show feature stereotypes.
    #[serde(default)]
    pub show_feature_stereotypes: Option<bool>,
    /// Show a tagged values compartment.
    #[serde(default)]
    pub show_tags: Option<bool>,
    /// Show a constraints compartment.
    #[serde(default)]
    pub show_constraints: Option<bool>,
    /// Show element notes in a compartment.
    #[serde(default)]
    pub show_notes: Option<bool>,
    /// Show `(from Package)` on elements owned by other packages.
    #[serde(default)]
    pub show_foreign: Option<bool>,
    /// Show aliases instead of names.
    #[serde(default)]
    pub use_alias: Option<bool>,
    /// Operation parameters: 0 none, 1 types only, 2 full, 3 names only.
    #[serde(default)]
    pub parameter_detail: Option<i64>,
    /// Hide all connector labels.
    #[serde(default)]
    pub suppress_connector_labels: Option<bool>,
}

impl DisplayOptions {
    fn patch(self, base: DiagramPatch) -> DiagramPatch {
        DiagramPatch {
            show_attributes: self.show_attributes,
            show_operations: self.show_operations,
            show_element_stereotypes: self.show_element_stereotypes,
            show_feature_stereotypes: self.show_feature_stereotypes,
            show_tags: self.show_tags,
            show_constraints: self.show_constraints,
            show_notes: self.show_notes,
            show_foreign: self.show_foreign,
            use_alias: self.use_alias,
            parameter_detail: self.parameter_detail,
            suppress_connector_labels: self.suppress_connector_labels,
            ..base
        }
    }

    fn is_empty(&self) -> bool {
        self.show_attributes.is_none()
            && self.show_operations.is_none()
            && self.show_element_stereotypes.is_none()
            && self.show_feature_stereotypes.is_none()
            && self.show_tags.is_none()
            && self.show_constraints.is_none()
            && self.show_notes.is_none()
            && self.show_foreign.is_none()
            && self.use_alias.is_none()
            && self.parameter_detail.is_none()
            && self.suppress_connector_labels.is_none()
    }
}

/// Arguments of `diagram_update`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DiagramUpdateArgs {
    /// The diagram.
    pub diagram: String,
    /// Name.
    #[serde(default)]
    pub name: Option<String>,
    /// Notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// Zoom percent, 10 to 400.
    #[serde(default)]
    pub scale: Option<i64>,
    /// Display options.
    #[serde(default, flatten)]
    pub options: DisplayOptions,
}

fn diagram_update(_: &Ctx<'_>, a: DiagramUpdateArgs) -> ToolResult<Plan> {
    let patch = a.options.patch(DiagramPatch {
        name: a.name,
        notes: a.notes,
        scale: a.scale,
        ..DiagramPatch::default()
    });
    plan(
        "Update diagram",
        vec![Command::UpdateDiagram {
            diagram: r(&a.diagram),
            patch,
        }],
    )
}

fn diagram_delete(_: &Ctx<'_>, a: DeleteArgs) -> ToolResult<Plan> {
    plan(
        "Delete diagram",
        vec![Command::DeleteDiagram {
            diagram: r(&a.item),
        }],
    )
}

/// Arguments of `diagram_copy`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DiagramCopyArgs {
    /// The diagram to copy.
    pub diagram: String,
    /// Owner of the copy; the original's owner when omitted.
    #[serde(default)]
    pub owner: Option<String>,
    /// Name of the copy; the original name when omitted.
    #[serde(default)]
    pub name: Option<String>,
    /// `true`: copy the elements and connectors too (a new, independent
    /// model fragment). `false` (default): the copy shows the same
    /// elements.
    #[serde(default)]
    pub deep: bool,
    /// Alias for later references in the same batch (`$alias`).
    #[serde(default, rename = "as")]
    pub local: Option<String>,
}

fn diagram_copy(_: &Ctx<'_>, a: DiagramCopyArgs) -> ToolResult<Plan> {
    plan(
        if a.deep {
            "Deep copy diagram"
        } else {
            "Copy diagram"
        },
        vec![Command::CopyDiagram {
            diagram: r(&a.diagram),
            owner: a.owner.as_deref().map(r),
            name: a.name,
            deep: a.deep,
            local: a.local,
        }],
    )
}

/// An element to place, with optional bounds.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PlacementArg {
    /// The element.
    pub element: String,
    /// Left edge in pixels; a free position when omitted.
    #[serde(default)]
    pub x: Option<i64>,
    /// Top edge in pixels (y grows downward); a free position when
    /// omitted.
    #[serde(default)]
    pub y: Option<i64>,
    /// Width; the type's default enlarged to fit the content when omitted.
    #[serde(default)]
    pub width: Option<i64>,
    /// Height; the type's default enlarged to fit the content when
    /// omitted.
    #[serde(default)]
    pub height: Option<i64>,
}

/// Arguments of `diagram_add_elements`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AddElementsArgs {
    /// The diagram.
    pub diagram: String,
    /// Elements to place. Connectors between elements on the diagram
    /// appear automatically.
    pub elements: Vec<PlacementArg>,
    /// Lay the whole diagram out afterwards (default false).
    #[serde(default)]
    pub layout: bool,
}

fn diagram_add_elements(_: &Ctx<'_>, a: AddElementsArgs) -> ToolResult<Plan> {
    let diagram = r(&a.diagram);
    let mut commands = vec![Command::AddToDiagram {
        diagram: diagram.clone(),
        elements: a
            .elements
            .iter()
            .map(|p| Placement {
                element: r(&p.element),
                x: p.x,
                y: p.y,
                width: p.width,
                height: p.height,
            })
            .collect(),
    }];
    if a.layout {
        commands.push(Command::LayoutDiagram {
            diagram,
            elements: Vec::new(),
            options: LayoutSpec::default(),
        });
    }
    plan("Add to diagram", commands)
}

/// New bounds of a placed element.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct MoveArg {
    /// The placed element.
    pub element: String,
    /// Left edge.
    #[serde(default)]
    pub x: Option<i64>,
    /// Top edge (y grows downward).
    #[serde(default)]
    pub y: Option<i64>,
    /// Width.
    #[serde(default)]
    pub width: Option<i64>,
    /// Height.
    #[serde(default)]
    pub height: Option<i64>,
    /// Z-order, 1 in front.
    #[serde(default)]
    pub z: Option<i64>,
}

/// Arguments of `diagram_move_objects`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct MoveObjectsArgs {
    /// The diagram.
    pub diagram: String,
    /// New bounds; omitted values stay.
    pub objects: Vec<MoveArg>,
}

fn diagram_move_objects(_: &Ctx<'_>, a: MoveObjectsArgs) -> ToolResult<Plan> {
    let diagram = r(&a.diagram);
    plan(
        "Move diagram objects",
        a.objects
            .iter()
            .map(|o| Command::MoveDiagramObject {
                diagram: diagram.clone(),
                element: r(&o.element),
                x: o.x,
                y: o.y,
                width: o.width,
                height: o.height,
                z_order: o.z,
            })
            .collect(),
    )
}

/// Arguments of `diagram_remove_objects`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RemoveObjectsArgs {
    /// The diagram.
    pub diagram: String,
    /// Elements to take off the diagram; they stay in the model.
    pub elements: Vec<String>,
}

fn diagram_remove_objects(_: &Ctx<'_>, a: RemoveObjectsArgs) -> ToolResult<Plan> {
    plan(
        "Remove from diagram",
        vec![Command::RemoveFromDiagram {
            diagram: r(&a.diagram),
            elements: a.elements.iter().map(|e| r(e)).collect(),
        }],
    )
}

/// Connector line styles (FR-VIS-220).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum LineStyleArg {
    /// Straight line.
    Direct,
    /// Automatic orthogonal routing.
    AutoRouting,
    /// Through the given waypoints.
    Custom,
    /// Vertical tree (shared bus near the target).
    TreeVertical,
    /// Horizontal tree.
    TreeHorizontal,
    /// One bend, leaving vertically.
    LateralVertical,
    /// One bend, leaving horizontally.
    LateralHorizontal,
    /// Orthogonal, square corners.
    OrthogonalSquare,
    /// Orthogonal, rounded corners.
    OrthogonalRounded,
}

impl LineStyleArg {
    const fn stored(self) -> LineStyle {
        match self {
            Self::Direct => LineStyle::Direct,
            Self::AutoRouting => LineStyle::AutoRouting,
            Self::Custom => LineStyle::Custom,
            Self::TreeVertical => LineStyle::TreeVertical,
            Self::TreeHorizontal => LineStyle::TreeHorizontal,
            Self::LateralVertical => LineStyle::LateralVertical,
            Self::LateralHorizontal => LineStyle::LateralHorizontal,
            Self::OrthogonalSquare => LineStyle::OrthogonalSquare,
            Self::OrthogonalRounded => LineStyle::OrthogonalRounded,
        }
    }
}

/// Arguments of `diagram_set_link`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetLinkArgs {
    /// The diagram.
    pub diagram: String,
    /// The connector.
    pub connector: String,
    /// Hide (true) or show (false) the connector on this diagram.
    #[serde(default)]
    pub hidden: Option<bool>,
    /// Line style.
    #[serde(default)]
    pub line_style: Option<LineStyleArg>,
    /// Bend points `[x, y]`, from source to target.
    #[serde(default)]
    pub waypoints: Option<Vec<[i64; 2]>>,
    /// Hide (true) or show (false) the connector's labels.
    #[serde(default)]
    pub labels_hidden: Option<bool>,
}

fn diagram_set_link(_: &Ctx<'_>, a: SetLinkArgs) -> ToolResult<Plan> {
    plan(
        "Set diagram link",
        vec![Command::SetDiagramLink {
            diagram: r(&a.diagram),
            connector: r(&a.connector),
            hidden: a.hidden,
            line_style: a.line_style.map(LineStyleArg::stored),
            waypoints: a
                .waypoints
                .map(|points| points.iter().map(|&[x, y]| DiagramPoint { x, y }).collect()),
            labels_hidden: a.labels_hidden,
        }],
    )
}

/// Appearance of one placed element; omitted properties take the
/// default.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ObjectAppearance {
    /// The placed element.
    pub element: String,
    /// Fill colour `#RRGGBB`.
    #[serde(default)]
    pub fill: Option<String>,
    /// Border colour `#RRGGBB`.
    #[serde(default)]
    pub line_color: Option<String>,
    /// Border width in pixels, 1 to 5.
    #[serde(default)]
    pub line_width: Option<i64>,
    /// Text colour `#RRGGBB`.
    #[serde(default)]
    pub font_color: Option<String>,
    /// Font family.
    #[serde(default)]
    pub font: Option<String>,
    /// Bold text.
    #[serde(default)]
    pub bold: Option<bool>,
    /// Italic text.
    #[serde(default)]
    pub italic: Option<bool>,
}

fn color(field: &str, value: Option<&String>) -> ToolResult<Option<Colorref>> {
    value
        .map(|v| {
            Colorref::from_hex(v.trim()).ok_or_else(|| {
                ToolError::new(format!("{field} must be a colour like #1E90FF, not `{v}`"))
            })
        })
        .transpose()
}

/// Arguments of `diagram_set_appearance`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SetAppearanceArgs {
    /// The diagram.
    pub diagram: String,
    /// Per object appearance.
    #[serde(default)]
    pub objects: Vec<ObjectAppearance>,
    /// Per diagram display options.
    #[serde(default)]
    pub options: DisplayOptions,
}

fn diagram_set_appearance(_: &Ctx<'_>, a: SetAppearanceArgs) -> ToolResult<Plan> {
    let diagram = r(&a.diagram);
    let mut commands = Vec::new();
    for o in &a.objects {
        if let Some(w) = o.line_width
            && !(1..=5).contains(&w)
        {
            return Err(ToolError::new("line_width must be between 1 and 5"));
        }
        commands.push(Command::SetAppearance {
            diagram: diagram.clone(),
            element: r(&o.element),
            appearance: Appearance {
                fill: color("fill", o.fill.as_ref())?,
                font_color: color("font_color", o.font_color.as_ref())?,
                line_color: color("line_color", o.line_color.as_ref())?,
                line_width: o.line_width,
                font: o.font.clone(),
                font_size: None,
                bold: o.bold,
                italic: o.italic,
                underline: None,
                hide_icon: None,
            },
        });
    }
    if !a.options.is_empty() {
        commands.push(Command::UpdateDiagram {
            diagram,
            patch: a.options.patch(DiagramPatch::default()),
        });
    }
    if commands.is_empty() {
        return Err(ToolError::new("nothing to change: pass objects or options"));
    }
    plan("Set appearance", commands)
}

/// Options of the automatic layout.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct LayoutArgs {
    /// Where hierarchy arrows point: `up` (default) puts general elements
    /// and interfaces above their specializations.
    #[serde(default)]
    pub direction: Option<DirectionName>,
    /// Space between layers in pixels (default 70).
    #[serde(default)]
    pub layer_spacing: Option<i64>,
    /// Space between neighbours in a layer in pixels (default 50).
    #[serde(default)]
    pub column_spacing: Option<i64>,
    /// Crossing reduction sweeps, 1 to 100 (default 8).
    #[serde(default)]
    pub iterations: Option<usize>,
    /// Cycle removal method.
    #[serde(default)]
    pub cycle_removal: Option<CycleRemovalName>,
    /// Layer assignment method.
    #[serde(default)]
    pub layering: Option<LayeringName>,
}

/// Layout direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum DirectionName {
    /// Hierarchy arrows point up.
    Up,
    /// Hierarchy arrows point down.
    Down,
    /// Hierarchy arrows point left.
    Left,
    /// Hierarchy arrows point right.
    Right,
}

/// Cycle removal method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum CycleRemovalName {
    /// Depth first search (default).
    DepthFirst,
    /// Greedy heuristic.
    Greedy,
}

/// Layer assignment method.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum LayeringName {
    /// Longest path from the sinks.
    LongestPathSink,
    /// Longest path from the sources.
    LongestPathSource,
    /// Shortest edges (default).
    OptimalLinkLength,
}

impl LayoutArgs {
    fn spec(&self) -> LayoutSpec {
        LayoutSpec {
            direction: self.direction.map(|d| match d {
                DirectionName::Up => LayoutDirection::Up,
                DirectionName::Down => LayoutDirection::Down,
                DirectionName::Left => LayoutDirection::Left,
                DirectionName::Right => LayoutDirection::Right,
            }),
            layer_spacing: self.layer_spacing,
            column_spacing: self.column_spacing,
            iterations: self.iterations,
            cycle_removal: self.cycle_removal.map(|c| match c {
                CycleRemovalName::DepthFirst => CycleRemoval::DepthFirst,
                CycleRemovalName::Greedy => CycleRemoval::Greedy,
            }),
            layering: self.layering.map(|l| match l {
                LayeringName::LongestPathSink => Layering::LongestPathSink,
                LayeringName::LongestPathSource => Layering::LongestPathSource,
                LayeringName::OptimalLinkLength => Layering::OptimalLinkLength,
            }),
            fit_to_content: None,
        }
    }
}

/// Arguments of `diagram_layout`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DiagramLayoutArgs {
    /// The diagram.
    pub diagram: String,
    /// Only these elements; the whole diagram when omitted.
    #[serde(default)]
    pub elements: Vec<String>,
    /// Layout options.
    #[serde(default, flatten)]
    pub layout: LayoutArgs,
}

fn diagram_layout(_: &Ctx<'_>, a: DiagramLayoutArgs) -> ToolResult<Plan> {
    plan(
        "Layout diagram",
        vec![Command::LayoutDiagram {
            diagram: r(&a.diagram),
            elements: a.elements.iter().map(|e| r(e)).collect(),
            options: a.layout.spec(),
        }],
    )
}

/// Kinds of annotation `diagram_add_note` creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum NoteKind {
    /// A note with a folded corner (default).
    #[default]
    Note,
    /// Free text.
    Text,
    /// A system boundary rectangle.
    Boundary,
}

/// Arguments of `diagram_add_note`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct AddNoteArgs {
    /// The diagram.
    pub diagram: String,
    /// The text (for a boundary, its name).
    pub text: String,
    /// What to create.
    #[serde(default)]
    pub kind: NoteKind,
    /// Elements or connectors to attach a note to with dashed note links.
    #[serde(default)]
    pub attach_to: Vec<String>,
    /// Package to create the annotation in; the diagram's package when
    /// omitted (required when the diagram is created in the same batch).
    #[serde(default)]
    pub owner: Option<String>,
    /// Left edge; a free position when omitted.
    #[serde(default)]
    pub x: Option<i64>,
    /// Top edge; a free position when omitted.
    #[serde(default)]
    pub y: Option<i64>,
    /// Width.
    #[serde(default)]
    pub width: Option<i64>,
    /// Height.
    #[serde(default)]
    pub height: Option<i64>,
    /// Alias for later references in the same batch (`$alias`).
    #[serde(default, rename = "as")]
    pub local: Option<String>,
}

/// The package of a diagram, as a reference.
fn diagram_package(cx: &Ctx<'_>, diagram: &str) -> ToolResult<Ref> {
    let session = cx.q()?;
    let resolver = session.resolver();
    let d = resolver.diagram(&r(diagram)).map_err(|e| {
        ToolError::from(e).context(
            "cannot find the diagram's package; pass `owner` when the diagram is created in \
             the same batch",
        )
    })?;
    Ok(Ref::Guid(session.package_guid(d.package)?))
}

fn note_commands(owner: Ref, diagram: &Ref, a: &AddNoteArgs, local: String) -> Vec<Command> {
    let (element_type, name, notes) = match a.kind {
        NoteKind::Note => (ElementType::Note, String::new(), a.text.clone()),
        NoteKind::Text => (ElementType::Text, a.text.clone(), a.text.clone()),
        NoteKind::Boundary => (ElementType::Boundary, a.text.clone(), String::new()),
    };
    let mut spec = ElementSpec::new(element_type, name);
    spec.notes = notes;
    let mut commands = vec![
        Command::CreateElement {
            owner,
            spec,
            local: Some(local.clone()),
        },
        Command::AddToDiagram {
            diagram: diagram.clone(),
            elements: vec![Placement {
                element: Ref::Alias(local.clone()),
                x: a.x,
                y: a.y,
                width: a.width,
                height: a.height,
            }],
        },
    ];
    for target in &a.attach_to {
        commands.push(Command::CreateConnector {
            connector_type: oa_model::ConnectorType::NoteLink,
            source: Ref::Alias(local.clone()),
            target: r(target),
            name: String::new(),
            stereotypes: Vec::new(),
            direction: None,
            source_end: oa_app::EndSpec::default(),
            target_end: oa_app::EndSpec::default(),
            guard: String::new(),
            notes: String::new(),
            local: None,
        });
    }
    commands
}

fn diagram_add_note(cx: &Ctx<'_>, a: AddNoteArgs) -> ToolResult<Plan> {
    if a.kind != NoteKind::Note && !a.attach_to.is_empty() {
        return Err(ToolError::new(
            "only notes are attached to elements; use kind `note` or leave attach_to empty",
        ));
    }
    let owner = match &a.owner {
        Some(o) => r(o),
        None => diagram_package(cx, &a.diagram)?,
    };
    let local = a.local.clone().unwrap_or_else(internal_alias);
    let commands = note_commands(owner, &r(&a.diagram), &a, local);
    plan("Add note", commands)
}

/// Output formats of rendering and export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum ImageFormat {
    /// 24-bit PNG (default).
    #[default]
    Png,
    /// SVG text.
    Svg,
}

/// A region of a diagram.
#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Region {
    /// Left edge.
    pub x: i64,
    /// Top edge.
    pub y: i64,
    /// Width.
    pub width: i64,
    /// Height.
    pub height: i64,
}

/// Arguments of `diagram_render`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RenderArgs {
    /// The diagram.
    pub diagram: String,
    /// `png` (default) returns an image; `svg` returns SVG text.
    #[serde(default)]
    pub format: ImageFormat,
    /// Scale of a PNG, 0.1 to 4 (default 1); reduced so that the longer
    /// side stays within 4096 pixels.
    #[serde(default)]
    pub scale: Option<f64>,
    /// Render only the elements intersecting this region (diagram
    /// pixels) and the connectors between them.
    #[serde(default)]
    pub region: Option<Region>,
    /// Visual profile: `VP-A` classic, `VP-B` group style, `VP-C` grey
    /// line, `VP-D` flat (default).
    #[serde(default)]
    pub profile: Option<String>,
}

/// What was rendered.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct RenderView {
    /// The diagram.
    pub diagram: ItemView,
    /// `png` or `svg`.
    pub format: String,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Scale used.
    pub scale: f64,
    /// What the image cannot show faithfully yet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub approximations: Vec<String>,
}

/// A rendered diagram.
pub(crate) struct Rendered {
    pub view: RenderView,
    pub bytes: Vec<u8>,
}

fn region_scene(scene: &mut DiagramScene, region: Region) {
    #[expect(clippy::cast_precision_loss, reason = "diagram coordinates are small")]
    let (rx, ry, rw, rh) = (
        region.x as f64,
        region.y as f64,
        region.width as f64,
        region.height as f64,
    );
    scene.elements.retain(|e| {
        let (w, h) = (e.width.unwrap_or(1.0), e.height.unwrap_or(1.0));
        e.x < rx + rw && rx < e.x + w && e.y < ry + rh && ry < e.y + h
    });
    let kept: std::collections::HashSet<String> =
        scene.elements.iter().map(|e| e.id.clone()).collect();
    scene
        .connectors
        .retain(|c| kept.contains(&c.source) && kept.contains(&c.target));
}

/// Renders a diagram with the same renderer as image export (FR-MCP-066).
pub(crate) fn render(
    session: &Queries<'_>,
    renderer: &Renderer,
    diagram: &str,
    format: ImageFormat,
    scale: Option<f64>,
    region: Option<Region>,
    profile: Option<&str>,
) -> ToolResult<Rendered> {
    let reference = r(diagram);
    let details = session.diagram(&reference)?;
    let mut projection = session.diagram_scene(&reference)?;
    if let Some(region) = region {
        if region.width <= 0 || region.height <= 0 {
            return Err(ToolError::new("region width and height must be positive"));
        }
        region_scene(&mut projection.scene, region);
    }
    let profile = profile
        .map(|p| {
            p.parse::<ProfileId>().map_err(|_| {
                ToolError::new(format!(
                    "unknown profile `{p}`; use VP-A, VP-B, VP-C or VP-D"
                ))
            })
        })
        .transpose()?;
    let list = renderer
        .render(&projection.scene, profile)
        .map_err(|e| ToolError::new(format!("rendering failed: {e}")))?;
    let mut scale = scale.unwrap_or(1.0);
    if !(0.1..=4.0).contains(&scale) {
        return Err(ToolError::new("scale must be between 0.1 and 4"));
    }
    let (bytes, width, height) = match format {
        ImageFormat::Png => {
            let longer = list.width.max(list.height);
            if longer * scale > MAX_IMAGE_SIDE {
                scale = MAX_IMAGE_SIDE / longer;
            }
            let bytes = to_png_with(&list, scale, &RasterOptions::default())
                .map_err(|e| ToolError::new(format!("rendering failed: {e}")))?;
            let (w, h) = png_size(&bytes);
            (bytes, w, h)
        }
        ImageFormat::Svg => {
            scale = 1.0;
            let svg = to_svg(
                &list,
                &SvgOptions {
                    text: SvgText::Text,
                },
            );
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "display list sizes are small and positive"
            )]
            let (w, h) = (list.width.ceil() as u32, list.height.ceil() as u32);
            (svg.into_bytes(), w, h)
        }
    };
    Ok(Rendered {
        view: RenderView {
            diagram: (&details.summary).into(),
            format: match format {
                ImageFormat::Png => "png",
                ImageFormat::Svg => "svg",
            }
            .to_owned(),
            width,
            height,
            scale,
            approximations: projection.approximations,
        },
        bytes,
    })
}

/// Width and height from a PNG header.
fn png_size(bytes: &[u8]) -> (u32, u32) {
    let read = |at: usize| {
        bytes
            .get(at..at + 4)
            .and_then(|b| <[u8; 4]>::try_from(b).ok())
            .map_or(0, u32::from_be_bytes)
    };
    (read(16), read(20))
}

/// The content block of a rendered diagram.
pub(crate) fn content(rendered: &Rendered) -> ContentBlock {
    match rendered.view.format.as_str() {
        "png" => ContentBlock::image(base64_encode(&rendered.bytes), "image/png"),
        _ => ContentBlock::text(String::from_utf8_lossy(&rendered.bytes).into_owned()),
    }
}

fn diagram_render(
    host: &mut Host<'_>,
    a: RenderArgs,
) -> ToolResult<(RenderView, Vec<ContentBlock>)> {
    let rendered = render(
        &host.query()?,
        host.renderer(),
        &a.diagram,
        a.format,
        a.scale,
        a.region,
        a.profile.as_deref(),
    )?;
    let block = content(&rendered);
    Ok((rendered.view, vec![block]))
}

/// Arguments of `diagram_export`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ExportArgs {
    /// The diagram.
    pub diagram: String,
    /// File to write, inside the project's directory or a directory the
    /// user allowed. The format follows the extension (`.png`, `.svg`).
    pub path: PathBuf,
    /// Scale of a PNG (default 1).
    #[serde(default)]
    pub scale: Option<f64>,
    /// Visual profile.
    #[serde(default)]
    pub profile: Option<String>,
}

/// An exported file.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct ExportView {
    /// The file written.
    pub path: String,
    /// Size in bytes.
    pub bytes: usize,
    /// What was rendered.
    pub image: RenderView,
}

fn diagram_export(
    host: &mut Host<'_>,
    a: ExportArgs,
) -> ToolResult<(ExportView, Vec<ContentBlock>)> {
    let format = match a
        .path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => ImageFormat::Png,
        Some("svg") => ImageFormat::Svg,
        _ => {
            return Err(ToolError::new(
                "the file name must end in .png or .svg; those are the formats available",
            ));
        }
    };
    let path = host.confined(&a.path, &host.output_dirs())?;
    let rendered = render(
        &host.query()?,
        host.renderer(),
        &a.diagram,
        format,
        a.scale,
        None,
        a.profile.as_deref(),
    )?;
    std::fs::write(&path, &rendered.bytes)
        .map_err(|e| ToolError::new(format!("cannot write {}: {e}", path.display())))?;
    Ok((
        ExportView {
            path: path.display().to_string(),
            bytes: rendered.bytes.len(),
            image: rendered.view,
        },
        Vec::new(),
    ))
}

/// An element of a `diagram_build` description.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct BuildElement {
    /// Name. Connectors and notes of the description refer to the element
    /// by this name (or by `as`).
    #[serde(default)]
    pub name: String,
    /// Element type (default Class).
    #[serde(default, rename = "type")]
    pub element_type: Option<ElementTypeName>,
    /// Place this existing element (GUID or path) instead of creating one.
    #[serde(default)]
    pub existing: Option<String>,
    /// Stereotypes.
    #[serde(default)]
    pub stereotypes: Vec<String>,
    /// Abstract (italic name).
    #[serde(default)]
    pub is_abstract: bool,
    /// Attributes. For an Enumeration, its literals with `is_literal`.
    #[serde(default)]
    pub attributes: Vec<AttributeArg>,
    /// Operations.
    #[serde(default)]
    pub operations: Vec<OperationArg>,
    /// Notes (for a Note element, its text).
    #[serde(default)]
    pub notes: String,
    /// Tagged values.
    #[serde(default)]
    pub tags: Vec<TagArg>,
    /// Another name to refer to the element by in this description.
    #[serde(default, rename = "as")]
    pub local: Option<String>,
}

/// A note of a `diagram_build` description.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct BuildNote {
    /// The text.
    pub text: String,
    /// Names of the elements of the description (or references to
    /// existing elements) to attach the note to.
    #[serde(default)]
    pub attach_to: Vec<String>,
}

/// What `diagram_build` returns as an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum BuildImage {
    /// A PNG (default).
    #[default]
    Png,
    /// SVG text.
    Svg,
    /// No image.
    None,
}

/// Arguments of `diagram_build`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct BuildArgs {
    /// Package that owns the new diagram and the new elements, for example
    /// `Model` or `Model/Shop`.
    pub package: String,
    /// Diagram name. When `diagram` is given, ignored.
    #[serde(default)]
    pub name: String,
    /// Diagram type (default Class).
    #[serde(default, rename = "type")]
    pub diagram_type: Option<DiagramTypeName>,
    /// Add to this existing diagram instead of creating one.
    #[serde(default)]
    pub diagram: Option<String>,
    /// Elements to create (or existing ones to place).
    #[serde(default)]
    pub elements: Vec<BuildElement>,
    /// Relationships. `source` and `target` are names (or `as`) of the
    /// elements above, or references to existing elements.
    #[serde(default)]
    pub connectors: Vec<ConnectorCreateArgs>,
    /// Notes attached to elements.
    #[serde(default)]
    pub notes: Vec<BuildNote>,
    /// Layout options; `{"skip": true}` keeps positions as placed.
    #[serde(default)]
    pub layout: BuildLayout,
    /// Image of the result (default png).
    #[serde(default)]
    pub image: BuildImage,
}

/// Layout of a built diagram.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct BuildLayout {
    /// Do not lay the diagram out.
    #[serde(default)]
    pub skip: bool,
    /// Layout options.
    #[serde(default, flatten)]
    pub options: LayoutArgs,
}

/// The result of `diagram_build`.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct BuildView {
    /// The diagram.
    pub diagram: ItemView,
    /// The change step with the items created.
    pub change: ChangeView,
    /// The image returned with this result, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<RenderView>,
}

/// Translates a description into commands; returns them with the alias of
/// the diagram.
#[expect(clippy::too_many_lines, reason = "one pass over the description")]
fn build_commands(cx: &Ctx<'_>, a: &BuildArgs) -> ToolResult<(Vec<Command>, Ref, String)> {
    let session = cx.q()?;
    let package = r(&a.package);
    let mut commands = Vec::new();
    let (diagram, name) = if let Some(existing) = &a.diagram {
        let d = session.diagram(&r(existing))?;
        (Ref::Guid(d.summary.guid.clone()), d.summary.name)
    } else {
        if a.name.trim().is_empty() {
            return Err(ToolError::new(
                "name the new diagram (`name`), or pass an existing `diagram`",
            ));
        }
        let diagram_type = match &a.diagram_type {
            Some(t) => t.resolve(session.notation())?,
            None => oa_model::DiagramType::Logical,
        };
        let local = internal_alias();
        commands.push(Command::CreateDiagram {
            owner: package.clone(),
            diagram_type,
            name: a.name.clone(),
            notes: String::new(),
            local: Some(local.clone()),
        });
        (Ref::Alias(local), a.name.clone())
    };
    // Names of the description and the alias each stands for.
    let mut names: HashMap<String, String> = HashMap::new();
    let mut placements = Vec::new();
    for (i, e) in a.elements.iter().enumerate() {
        let local = internal_alias();
        let key = e.local.clone().unwrap_or_else(|| e.name.clone());
        if let Some(existing) = &e.existing {
            let found = session
                .resolver()
                .element(&r(existing))
                .map_err(|err| ToolError::from(err).context(format!("elements[{i}]")))?;
            let key = if key.is_empty() {
                found.name.clone()
            } else {
                key
            };
            names.insert(key, found.guid.to_string());
            placements.push(Ref::Guid(found.guid));
            continue;
        }
        if e.name.trim().is_empty() {
            return Err(ToolError::new(format!(
                "elements[{i}] needs a name (or `existing` to place an existing element)"
            )));
        }
        if names.contains_key(&key) {
            return Err(ToolError::new(format!(
                "elements[{i}]: the name `{key}` is used twice in this description; give one \
                 of them `as` to tell them apart"
            )));
        }
        let element_type = match &e.element_type {
            Some(t) => t.resolve()?,
            None => ElementType::Class,
        };
        let mut spec = ElementSpec::new(element_type, e.name.clone());
        spec.stereotypes.clone_from(&e.stereotypes);
        spec.is_abstract = e.is_abstract;
        spec.attributes = e.attributes.iter().map(AttributeArg::spec).collect();
        spec.operations = e.operations.iter().map(OperationArg::spec).collect();
        spec.notes.clone_from(&e.notes);
        spec.tags = e.tags.iter().map(Into::into).collect();
        commands.push(Command::CreateElement {
            owner: package.clone(),
            spec,
            local: Some(local.clone()),
        });
        names.insert(key, format!("${local}"));
        placements.push(Ref::Alias(local));
    }
    if !placements.is_empty() {
        commands.push(Command::AddToDiagram {
            diagram: diagram.clone(),
            elements: placements
                .into_iter()
                .map(|element| Placement {
                    element,
                    x: None,
                    y: None,
                    width: None,
                    height: None,
                })
                .collect(),
        });
    }
    let resolve = |text: &str| names.get(text).cloned().unwrap_or_else(|| text.to_owned());
    for (i, c) in a.connectors.iter().enumerate() {
        let c = ConnectorCreateArgs {
            source: resolve(&c.source),
            target: resolve(&c.target),
            ..c.clone()
        };
        commands.push(connector_command(&c).map_err(|e| e.context(format!("connectors[{i}]")))?);
    }
    for note in &a.notes {
        let note_args = AddNoteArgs {
            diagram: String::new(),
            text: note.text.clone(),
            kind: NoteKind::Note,
            attach_to: note.attach_to.iter().map(|t| resolve(t)).collect(),
            owner: None,
            x: None,
            y: None,
            width: None,
            height: None,
            local: None,
        };
        commands.extend(note_commands(
            package.clone(),
            &diagram,
            &note_args,
            internal_alias(),
        ));
    }
    if !a.layout.skip {
        commands.push(Command::LayoutDiagram {
            diagram: diagram.clone(),
            elements: Vec::new(),
            options: a.layout.options.spec(),
        });
    }
    Ok((commands, diagram, name))
}

fn diagram_build(host: &mut Host<'_>, a: BuildArgs) -> ToolResult<(BuildView, Vec<ContentBlock>)> {
    let (commands, diagram, name) = build_commands(&Ctx::of(host), &a)?;
    let outcome = host.execute(&format!("Build diagram {name}"), &commands)?;
    let change = ChangeView::from(&outcome);
    let diagram_ref = match diagram {
        Ref::Alias(_) => outcome
            .created
            .iter()
            .find(|c| c.kind == "diagram")
            .map(|c| c.guid.to_string())
            .ok_or_else(|| ToolError::new("the diagram was not created"))?,
        other => other.to_string(),
    };
    let details = host.session()?.query().diagram(&r(&diagram_ref))?;
    let format = match a.image {
        BuildImage::Png => Some(ImageFormat::Png),
        BuildImage::Svg => Some(ImageFormat::Svg),
        BuildImage::None => None,
    };
    let (image, extra) = match format {
        Some(format) => {
            let rendered = render(
                &host.query()?,
                host.renderer(),
                &diagram_ref,
                format,
                None,
                None,
                None,
            )?;
            let block = content(&rendered);
            (Some(rendered.view), vec![block])
        }
        None => (None, Vec::new()),
    };
    Ok((
        BuildView {
            diagram: (&details.summary).into(),
            change,
            image,
        },
        extra,
    ))
}

#[expect(clippy::too_many_lines, reason = "one entry per tool")]
pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        call(
            "diagram_build",
            "Build diagram",
            Effect::Write,
            false,
            "Builds a complete diagram in one call from a description: it creates the \
             elements with their attributes and operations, places them, creates the \
             relationships and notes, lays the diagram out (layered, generalizations \
             pointing up) and returns the diagram with an image to check. Connectors refer \
             to elements by their names in the description. Everything is one undo step. \
             This is the recommended way to draw a new diagram; refine afterwards with the \
             other tools.",
            diagram_build,
        ),
        write(
            "diagram_create",
            "Create diagram",
            Effect::Write,
            "Creates an empty diagram of a type under a package (or an element). Add \
             elements with diagram_add_elements, or use diagram_build instead.",
            diagram_create,
        ),
        write(
            "diagram_update",
            "Update diagram",
            Effect::Write,
            "Changes the name, notes, zoom or display options of a diagram.",
            diagram_update,
        ),
        write(
            "diagram_delete",
            "Delete diagram",
            Effect::Destructive,
            "Deletes a diagram; the elements it shows stay in the model.",
            diagram_delete,
        )
        .confirming(),
        write(
            "diagram_copy",
            "Copy diagram",
            Effect::Write,
            "Copies a diagram with its layout: shallow (shows the same elements) or deep \
             (copies the elements and connectors too).",
            diagram_copy,
        ),
        write(
            "diagram_add_elements",
            "Add elements to diagram",
            Effect::Write,
            "Places existing elements on a diagram. Positions default to free places, sizes \
             to the type's default enlarged to fit the content; connectors between shown \
             elements appear automatically. `layout: true` lays the diagram out afterwards.",
            diagram_add_elements,
        ),
        write(
            "diagram_move_objects",
            "Move diagram objects",
            Effect::Write,
            "Sets position, size or z-order of placed elements (pixels, y downward).",
            diagram_move_objects,
        ),
        write(
            "diagram_remove_objects",
            "Remove from diagram",
            Effect::Destructive,
            "Takes elements off a diagram without deleting them from the model.",
            diagram_remove_objects,
        ),
        write(
            "diagram_set_link",
            "Set diagram link",
            Effect::Write,
            "Hides or shows a connector on a diagram, or sets its line style, bend points or \
             label visibility.",
            diagram_set_link,
        ),
        write(
            "diagram_set_appearance",
            "Set appearance",
            Effect::Write,
            "Sets fill colour, border colour and width, font, bold and italic of placed \
             elements, and the diagram's display options (compartments, stereotypes, \
             parameter detail, connector labels).",
            diagram_set_appearance,
        ),
        write(
            "diagram_layout",
            "Lay out diagram",
            Effect::Write,
            "Lays a diagram (or some of its elements) out automatically with the layered \
             layout: no overlaps, generalizations and realizations pointing up, notes beside \
             their elements, connectors re-routed. One undo step.",
            diagram_layout,
        ),
        write(
            "diagram_add_note",
            "Add note",
            Effect::Write,
            "Adds a note (optionally attached to elements with dashed note links), a text or \
             a boundary to a diagram.",
            diagram_add_note,
        ),
        call(
            "diagram_render",
            "Render diagram",
            Effect::Read,
            true,
            "Renders a diagram as a PNG image (default) or SVG text with the same renderer \
             as image export, so the result can be checked visually. Use it after changes.",
            diagram_render,
        ),
        call(
            "diagram_export",
            "Export diagram",
            Effect::Write,
            true,
            "Writes a diagram image file (.png or .svg) into the project's directory or a \
             directory the user allowed.",
            diagram_export,
        ),
    ]
}
