//! Tools that change the model (SRS 12.3): packages, elements, features,
//! connectors, tagged values and stereotypes, batches, undo and redo.

#![allow(
    clippy::needless_pass_by_value,
    clippy::unnecessary_wraps,
    reason = "tool handlers share one signature: owned arguments in, a result out"
)]
use std::sync::atomic::{AtomicU64, Ordering};

use rmcp::model::ContentBlock;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use oa_app::{
    AttributePatch, Command, ConnectorPatch, ElementPatch, ElementSpec, End, Item, OperationPatch,
    PackagePatch, ParameterPatch, Ref,
};

use super::args::{
    AttributeArg, ConnectorKindName, DirectionArg, ElementTypeName, EndArg, OperationArg,
    ParameterArg, ParameterDirection, Scope, TagArg,
};
use super::project::NoArgs;
use super::{Ctx, Effect, Plan, ToolDef, call, write};
use crate::error::{ToolError, ToolResult};
use crate::host::Host;
use crate::views::ChangeView;

/// An alias for an item a tool creates for its own later commands. Aliases
/// starting with `~` are left out of results.
pub(crate) fn internal_alias() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!("~{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn plan(step: impl Into<String>, commands: Vec<Command>) -> ToolResult<Plan> {
    Ok(Plan {
        step: step.into(),
        commands,
    })
}

fn r(text: &str) -> Ref {
    Ref::parse(text)
}

/// Arguments of `package_create`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PackageCreateArgs {
    /// Parent package, for example the model root `Model`.
    pub parent: String,
    /// Name.
    pub name: String,
    /// Notes.
    #[serde(default)]
    pub notes: String,
    /// Alias for later references in the same batch (`$alias`).
    #[serde(default, rename = "as")]
    pub alias: Option<String>,
}

fn package_create(_: &Ctx<'_>, a: PackageCreateArgs) -> ToolResult<Plan> {
    plan(
        format!("Create package {}", a.name),
        vec![Command::CreatePackage {
            parent: r(&a.parent),
            name: a.name,
            notes: a.notes,
            local: a.alias,
        }],
    )
}

/// Arguments of `package_update`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PackageUpdateArgs {
    /// The package.
    pub package: String,
    /// New name.
    #[serde(default)]
    pub name: Option<String>,
    /// New notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// New version.
    #[serde(default)]
    pub version: Option<String>,
}

fn package_update(_: &Ctx<'_>, a: PackageUpdateArgs) -> ToolResult<Plan> {
    plan(
        "Update package",
        vec![Command::UpdatePackage {
            package: r(&a.package),
            patch: PackagePatch {
                name: a.name,
                notes: a.notes,
                version: a.version,
            },
        }],
    )
}

/// Arguments of `package_move`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PackageMoveArgs {
    /// The package.
    pub package: String,
    /// New parent package.
    pub parent: String,
}

fn package_move(_: &Ctx<'_>, a: PackageMoveArgs) -> ToolResult<Plan> {
    plan(
        "Move package",
        vec![Command::MovePackage {
            package: r(&a.package),
            parent: r(&a.parent),
        }],
    )
}

/// Arguments of a deletion.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DeleteArgs {
    /// The item to delete with everything it owns.
    pub item: String,
    /// Set to true only after the user agreed to the deletion; needed when
    /// the client cannot ask the user itself.
    #[serde(default)]
    #[expect(dead_code, reason = "the server reads it from the raw arguments")]
    pub confirm: Option<bool>,
}

fn package_delete(_: &Ctx<'_>, a: DeleteArgs) -> ToolResult<Plan> {
    plan(
        "Delete package",
        vec![Command::DeletePackage {
            package: r(&a.item),
        }],
    )
}

/// Arguments of `element_create`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ElementCreateArgs {
    /// Owning package, or an element to nest the new one in.
    pub owner: String,
    /// Element type.
    #[serde(rename = "type")]
    pub element_type: ElementTypeName,
    /// Name.
    pub name: String,
    /// Alias property (an alternative display name).
    #[serde(default)]
    pub alias: String,
    /// Notes. For a Note element, the text it shows.
    #[serde(default)]
    pub notes: String,
    /// Stereotypes, such as `entity` or `interface`.
    #[serde(default)]
    pub stereotypes: Vec<String>,
    /// Status (default `Proposed`).
    #[serde(default)]
    pub status: Option<String>,
    /// Visibility (default public).
    #[serde(default)]
    pub scope: Option<Scope>,
    /// Abstract classifier (name shown in italics).
    #[serde(default)]
    pub is_abstract: bool,
    /// Attributes in order. Enumeration values are attributes with
    /// `is_literal: true`.
    #[serde(default)]
    pub attributes: Vec<AttributeArg>,
    /// Operations in order.
    #[serde(default)]
    pub operations: Vec<OperationArg>,
    /// Tagged values.
    #[serde(default)]
    pub tags: Vec<TagArg>,
    /// Classifier of an instance: the class of an Object, Part or
    /// Lifeline (shown as `name : Classifier`), the behaviour a call
    /// Action calls.
    #[serde(default)]
    pub classifier: Option<String>,
    /// Operator of a `CombinedFragment`: alt, opt, break, par, loop,
    /// critical, neg, assert, strict, seq, ignore or consider.
    #[serde(default)]
    pub operator: Option<String>,
    /// Operand guards of a `CombinedFragment` in order (`["x > 0", "else"]`),
    /// or the region names of a State.
    #[serde(default)]
    pub operands: Vec<String>,
    /// `StateLifeline` and `ValueLifeline` (timing diagrams): the states, or
    /// values, top to bottom; `Default` when none is given.
    #[serde(default)]
    pub states: Vec<String>,
    /// `StateLifeline` and `ValueLifeline`: the changes of state in time
    /// order; one at time 0 sets the starting state, which is otherwise the
    /// first state.
    #[serde(default)]
    pub transitions: Vec<TransitionArg>,
    /// Also place the element on this diagram, at a free position and
    /// sized to its content.
    #[serde(default)]
    pub diagram: Option<String>,
    /// With `diagram`: a placed container to put the element inside (a
    /// System Boundary, Partition or `CombinedFragment`).
    #[serde(default)]
    pub inside: Option<String>,
    /// Alias for later references in the same batch (`$alias`).
    #[serde(default, rename = "as")]
    pub local: Option<String>,
}

/// The stored subtype of a `CombinedFragment` operator.
pub(crate) fn operator_subtype(operator: Option<&str>) -> ToolResult<Option<i64>> {
    operator
        .map(|o| {
            oa_notation::fragment_operator(o).ok_or_else(|| {
                ToolError::new(format!(
                    "unknown interaction operator `{o}`; use one of {}",
                    oa_notation::FRAGMENT_OPERATORS.join(", ")
                ))
            })
        })
        .transpose()
}

/// Operand guards (or region names) as partitions.
pub(crate) fn partitions(operands: &[String]) -> Vec<oa_app::PartitionSpec> {
    operands
        .iter()
        .map(|g| oa_app::PartitionSpec {
            name: g
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim()
                .to_owned(),
            size: None,
        })
        .collect()
}

/// A change of state of a timing diagram lifeline.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TransitionArg {
    /// When it happens, in the diagram's time units (0 and up).
    pub time: f64,
    /// The state (or value) it changes to; one of `states`.
    pub state: String,
    /// The event that causes it, written beside the change.
    #[serde(default)]
    pub event: String,
    /// Time constraint written in braces after the event, `t..t+3`.
    #[serde(default)]
    pub time_constraint: String,
    /// Duration constraint on the state entered, drawn above the lifeline
    /// until the next change, `d..d*3`.
    #[serde(default)]
    pub duration_constraint: String,
}

/// The timeline of a `TimeLine` element: `states` (or, when omitted, the
/// states its transitions name, in order) and the transitions.
pub(crate) fn timeline_spec(
    element_type: &oa_model::ElementType,
    states: &[String],
    transitions: &[TransitionArg],
) -> ToolResult<Option<oa_app::TimelineSpec>> {
    if element_type.as_str() != "TimeLine" {
        if states.is_empty() && transitions.is_empty() {
            return Ok(None);
        }
        return Err(ToolError::new(format!(
            "`states` and `transitions` are for timing diagram lifelines (StateLifeline, \
             ValueLifeline), not a {element_type}"
        )));
    }
    let mut all: Vec<String> = states.iter().map(|s| s.trim().to_owned()).collect();
    for tr in transitions {
        if !tr.time.is_finite() || tr.time < 0.0 {
            return Err(ToolError::new(format!(
                "transition to `{}`: time must be a number of 0 or more",
                tr.state
            )));
        }
        let state = tr.state.trim();
        if !all.iter().any(|s| s == state) {
            if states.is_empty() {
                all.push(state.to_owned());
            } else {
                return Err(ToolError::new(format!(
                    "transition to `{state}`: not one of the states {}",
                    states.join(", ")
                )));
            }
        }
    }
    let mut ordered: Vec<&TransitionArg> = transitions.iter().collect();
    ordered.sort_by(|a, b| a.time.total_cmp(&b.time));
    let mut out: Vec<oa_app::TransitionSpec> = ordered
        .into_iter()
        .map(|tr| oa_app::TransitionSpec {
            time: tr.time,
            state: tr.state.trim().to_owned(),
            event: tr.event.clone(),
            time_constraint: tr.time_constraint.clone(),
            duration_constraint: tr.duration_constraint.clone(),
        })
        .collect();
    // A new lifeline in Enterprise Architect has one state, `Default`.
    if all.is_empty() {
        all.push("Default".to_owned());
    }
    // Enterprise Architect starts a lifeline in the state of its first
    // transition and draws no line without one: a lifeline that does not
    // say how it starts starts in its first state at time 0.
    if let Some(first) = all.first()
        && out.first().is_none_or(|tr| tr.time > 0.0)
    {
        out.insert(
            0,
            oa_app::TransitionSpec {
                time: 0.0,
                state: first.clone(),
                ..oa_app::TransitionSpec::default()
            },
        );
    }
    Ok(Some(oa_app::TimelineSpec {
        states: all,
        transitions: out,
    }))
}

pub(crate) fn element_spec(
    a: &ElementCreateArgs,
    diagram_type: Option<&str>,
) -> ToolResult<ElementSpec> {
    let t = a.element_type.resolve_on(diagram_type)?;
    let mut spec = ElementSpec::new(t.element_type, a.name.clone());
    spec.timeline = timeline_spec(&spec.element_type, &a.states, &a.transitions)?;
    spec.subtype = t.subtype;
    if let Some(s) = operator_subtype(a.operator.as_deref())? {
        spec.subtype = Some(s);
    }
    spec.classifier = a.classifier.as_deref().map(Ref::parse);
    spec.partitions = partitions(&a.operands);
    spec.alias.clone_from(&a.alias);
    spec.notes.clone_from(&a.notes);
    spec.stereotypes.clone_from(&a.stereotypes);
    if let Some(s) = t.stereotype
        && !spec.stereotypes.iter().any(|x| x.eq_ignore_ascii_case(s))
    {
        spec.stereotypes.insert(0, s.to_owned());
    }
    spec.status.clone_from(&a.status);
    spec.scope = a.scope.map(|s| s.stored().to_owned());
    spec.is_abstract = a.is_abstract;
    spec.attributes = a.attributes.iter().map(AttributeArg::spec).collect();
    spec.operations = a.operations.iter().map(OperationArg::spec).collect();
    spec.tags = a.tags.iter().map(Into::into).collect();
    Ok(spec)
}

fn element_create(cx: &Ctx<'_>, a: ElementCreateArgs) -> ToolResult<Plan> {
    let diagram_type = match &a.diagram {
        Some(d) => Some(cx.q()?.diagram(&Ref::parse(d))?.summary.item_type),
        None => None,
    };
    let spec = element_spec(&a, diagram_type.as_deref())?;
    let step = format!("Create {} {}", spec.element_type, spec.name);
    let local = match (&a.local, &a.diagram) {
        (Some(l), _) => Some(l.clone()),
        (None, Some(_)) => Some(internal_alias()),
        (None, None) => None,
    };
    let mut commands = vec![Command::CreateElement {
        owner: r(&a.owner),
        spec,
        local: local.clone(),
    }];
    if let (Some(diagram), Some(local)) = (&a.diagram, local) {
        commands.push(Command::AddToDiagram {
            diagram: r(diagram),
            elements: vec![oa_app::Placement {
                inside: a.inside.as_deref().map(Ref::parse),
                ..oa_app::Placement::new(Ref::Alias(local))
            }],
        });
    }
    plan(step, commands)
}

/// Arguments of `element_update`; absent fields keep their value.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ElementUpdateArgs {
    /// The element.
    pub element: String,
    /// Name.
    #[serde(default)]
    pub name: Option<String>,
    /// Alias property.
    #[serde(default)]
    pub alias: Option<String>,
    /// Notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// Stereotypes, replacing the current list.
    #[serde(default)]
    pub stereotypes: Option<Vec<String>>,
    /// Status.
    #[serde(default)]
    pub status: Option<String>,
    /// Version.
    #[serde(default)]
    pub version: Option<String>,
    /// Phase.
    #[serde(default)]
    pub phase: Option<String>,
    /// Author.
    #[serde(default)]
    pub author: Option<String>,
    /// Visibility.
    #[serde(default)]
    pub scope: Option<Scope>,
    /// Keywords.
    #[serde(default)]
    pub keywords: Option<String>,
    /// Multiplicity.
    #[serde(default)]
    pub multiplicity: Option<String>,
    /// Abstract.
    #[serde(default)]
    pub is_abstract: Option<bool>,
    /// Leaf (cannot be specialized).
    #[serde(default)]
    pub is_leaf: Option<bool>,
    /// Root (has no general element).
    #[serde(default)]
    pub is_root: Option<bool>,
    /// Active class.
    #[serde(default)]
    pub is_active: Option<bool>,
    /// Classifier of an instance (an Object's class).
    #[serde(default)]
    pub classifier: Option<String>,
}

fn element_update(_: &Ctx<'_>, a: ElementUpdateArgs) -> ToolResult<Plan> {
    let element = r(&a.element);
    let mut commands = vec![Command::UpdateElement {
        element: element.clone(),
        patch: ElementPatch {
            name: a.name,
            alias: a.alias,
            notes: a.notes,
            status: a.status,
            version: a.version,
            phase: a.phase,
            author: a.author,
            scope: a.scope.map(|s| s.stored().to_owned()),
            keywords: a.keywords,
            multiplicity: a.multiplicity,
            complexity: None,
            is_abstract: a.is_abstract,
            is_leaf: a.is_leaf,
            is_root: a.is_root,
            is_active: a.is_active,
            is_spec: None,
            classifier: a.classifier.as_deref().map(r),
        },
    }];
    if let Some(stereotypes) = a.stereotypes {
        commands.push(Command::SetStereotypes {
            owner: element,
            end: None,
            stereotypes,
        });
    }
    plan("Update element", commands)
}

/// Arguments of `element_move`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ElementMoveArgs {
    /// The element.
    pub element: String,
    /// New owning package or element.
    pub owner: String,
}

fn element_move(_: &Ctx<'_>, a: ElementMoveArgs) -> ToolResult<Plan> {
    plan(
        "Move element",
        vec![Command::MoveElement {
            element: r(&a.element),
            owner: r(&a.owner),
        }],
    )
}

fn element_delete(_: &Ctx<'_>, a: DeleteArgs) -> ToolResult<Plan> {
    plan(
        "Delete element",
        vec![Command::DeleteElement {
            element: r(&a.item),
        }],
    )
}

/// Arguments of `element_change_type`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeTypeArgs {
    /// The element.
    pub element: String,
    /// New type.
    #[serde(rename = "type")]
    pub element_type: ElementTypeName,
}

fn element_change_type(_: &Ctx<'_>, a: ChangeTypeArgs) -> ToolResult<Plan> {
    let element_type = a.element_type.resolve()?;
    plan(
        format!("Change element type to {element_type}"),
        vec![Command::ChangeElementType {
            element: r(&a.element),
            element_type,
        }],
    )
}

/// Arguments of `feature_add`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct FeatureAddArgs {
    /// The element that gets the attributes and operations, or the
    /// operation that gets the parameters.
    pub owner: String,
    /// Attributes to add.
    #[serde(default)]
    pub attributes: Vec<AttributeArg>,
    /// Operations to add.
    #[serde(default)]
    pub operations: Vec<OperationArg>,
    /// Parameters to add (`owner` is then an operation).
    #[serde(default)]
    pub parameters: Vec<ParameterArg>,
    /// Position of the first new feature in its list (0 is first); the
    /// end when omitted.
    #[serde(default)]
    pub position: Option<i64>,
}

fn feature_add(_: &Ctx<'_>, a: FeatureAddArgs) -> ToolResult<Plan> {
    if a.attributes.is_empty() && a.operations.is_empty() && a.parameters.is_empty() {
        return Err(ToolError::new(
            "nothing to add: pass attributes, operations or parameters",
        ));
    }
    let owner = r(&a.owner);
    let at = |i: usize| a.position.map(|p| p + i64::try_from(i).unwrap_or(0));
    let mut commands = Vec::new();
    for (i, attribute) in a.attributes.iter().enumerate() {
        commands.push(Command::AddAttribute {
            owner: owner.clone(),
            spec: attribute.spec(),
            position: at(i),
        });
    }
    for (i, operation) in a.operations.iter().enumerate() {
        commands.push(Command::AddOperation {
            owner: owner.clone(),
            spec: operation.spec(),
            position: at(i),
        });
    }
    for (i, parameter) in a.parameters.iter().enumerate() {
        commands.push(Command::AddParameter {
            operation: owner.clone(),
            spec: parameter.spec(),
            position: at(i),
        });
    }
    plan("Add features", commands)
}

/// Arguments of `feature_update`; absent fields keep their value. Fields
/// that do not apply to the feature's kind are refused.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct FeatureUpdateArgs {
    /// The attribute, operation or parameter (GUID).
    pub feature: String,
    /// Name.
    #[serde(default)]
    pub name: Option<String>,
    /// Type (attributes and parameters).
    #[serde(default, rename = "type")]
    pub type_name: Option<String>,
    /// Return type (operations).
    #[serde(default)]
    pub return_type: Option<String>,
    /// Visibility (attributes and operations).
    #[serde(default)]
    pub scope: Option<Scope>,
    /// Initial or default value (attributes and parameters).
    #[serde(default)]
    pub default: Option<String>,
    /// Multiplicity (attributes).
    #[serde(default)]
    pub multiplicity: Option<String>,
    /// Static (attributes and operations).
    #[serde(default)]
    pub is_static: Option<bool>,
    /// Read only constant (attributes).
    #[serde(default)]
    pub is_const: Option<bool>,
    /// Derived (attributes).
    #[serde(default)]
    pub is_derived: Option<bool>,
    /// Enumeration literal (attributes).
    #[serde(default)]
    pub is_literal: Option<bool>,
    /// Abstract (operations).
    #[serde(default)]
    pub is_abstract: Option<bool>,
    /// Query, does not change state (operations).
    #[serde(default)]
    pub is_query: Option<bool>,
    /// Direction (parameters).
    #[serde(default)]
    pub direction: Option<ParameterDirection>,
    /// Stereotypes, replacing the current list (attributes and operations).
    #[serde(default)]
    pub stereotypes: Option<Vec<String>>,
    /// Notes.
    #[serde(default)]
    pub notes: Option<String>,
}

fn refuse(field: &str, kind: &str) -> ToolError {
    ToolError::new(format!(
        "`{field}` does not apply to an {kind}; leave it out"
    ))
}

#[expect(clippy::too_many_lines, reason = "one arm per feature kind")]
fn feature_update(cx: &Ctx<'_>, a: FeatureUpdateArgs) -> ToolResult<Plan> {
    let feature = r(&a.feature);
    let item = cx.q()?.resolver().item(&feature)?;
    let scope = a.scope.map(|s| s.stored().to_owned());
    let mut commands = Vec::new();
    match item {
        Item::Attribute(_) => {
            for (set, field) in [
                (a.return_type.is_some(), "return_type"),
                (a.is_abstract.is_some(), "is_abstract"),
                (a.is_query.is_some(), "is_query"),
                (a.direction.is_some(), "direction"),
            ] {
                if set {
                    return Err(refuse(field, "attribute"));
                }
            }
            commands.push(Command::UpdateAttribute {
                attribute: feature.clone(),
                patch: AttributePatch {
                    name: a.name,
                    type_name: a.type_name,
                    scope,
                    default: a.default,
                    is_static: a.is_static,
                    is_const: a.is_const,
                    is_derived: a.is_derived,
                    is_literal: a.is_literal,
                    multiplicity: a.multiplicity,
                    containment: None,
                    notes: a.notes,
                },
            });
        }
        Item::Operation(_) => {
            for (set, field) in [
                (a.type_name.is_some(), "type"),
                (a.default.is_some(), "default"),
                (a.multiplicity.is_some(), "multiplicity"),
                (a.is_const.is_some(), "is_const"),
                (a.is_derived.is_some(), "is_derived"),
                (a.is_literal.is_some(), "is_literal"),
                (a.direction.is_some(), "direction"),
            ] {
                if set {
                    return Err(refuse(field, "operation"));
                }
            }
            commands.push(Command::UpdateOperation {
                operation: feature.clone(),
                patch: OperationPatch {
                    name: a.name,
                    return_type: a.return_type,
                    scope,
                    concurrency: None,
                    is_static: a.is_static,
                    is_abstract: a.is_abstract,
                    is_query: a.is_query,
                    notes: a.notes,
                },
            });
        }
        Item::Parameter(_) => {
            for (set, field) in [
                (a.return_type.is_some(), "return_type"),
                (scope.is_some(), "scope"),
                (a.multiplicity.is_some(), "multiplicity"),
                (a.is_static.is_some(), "is_static"),
                (a.is_const.is_some(), "is_const"),
                (a.is_derived.is_some(), "is_derived"),
                (a.is_literal.is_some(), "is_literal"),
                (a.is_abstract.is_some(), "is_abstract"),
                (a.is_query.is_some(), "is_query"),
                (a.stereotypes.is_some(), "stereotypes"),
            ] {
                if set {
                    return Err(refuse(field, "parameter"));
                }
            }
            commands.push(Command::UpdateParameter {
                parameter: feature.clone(),
                patch: ParameterPatch {
                    name: a.name,
                    type_name: a.type_name,
                    kind: a.direction.map(|d| d.stored().to_owned()),
                    default: a.default,
                    notes: a.notes,
                },
            });
        }
        other => {
            return Err(ToolError::new(format!(
                "{} is a {}, not an attribute, operation or parameter; use the {} tools",
                a.feature,
                other.kind_name(),
                other.kind_name()
            )));
        }
    }
    if let Some(stereotypes) = a.stereotypes {
        commands.push(Command::SetStereotypes {
            owner: feature,
            end: None,
            stereotypes,
        });
    }
    plan("Update feature", commands)
}

/// Arguments of `feature_remove`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct FeatureRemoveArgs {
    /// Attributes, operations or parameters to remove (GUIDs).
    pub features: Vec<String>,
    /// Set to true only after the user agreed to the deletion; needed when
    /// the client cannot ask the user itself.
    #[serde(default)]
    #[expect(dead_code, reason = "the server reads it from the raw arguments")]
    pub confirm: Option<bool>,
}

fn feature_remove(_: &Ctx<'_>, a: FeatureRemoveArgs) -> ToolResult<Plan> {
    plan(
        "Remove features",
        a.features
            .iter()
            .map(|f| Command::RemoveFeature { feature: r(f) })
            .collect(),
    )
}

/// Arguments of `feature_reorder`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct FeatureReorderArgs {
    /// The attribute, operation or parameter.
    pub feature: String,
    /// New position in its list, 0 first.
    pub position: i64,
}

fn feature_reorder(_: &Ctx<'_>, a: FeatureReorderArgs) -> ToolResult<Plan> {
    plan(
        "Reorder feature",
        vec![Command::ReorderFeature {
            feature: r(&a.feature),
            position: a.position,
        }],
    )
}

/// Arguments of `connector_create`.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ConnectorCreateArgs {
    /// Relationship kind.
    #[serde(rename = "type")]
    pub connector_type: ConnectorKindName,
    /// Source element (the specific element of a Generalization, the part
    /// of an Aggregation or Composition).
    pub source: String,
    /// Target element (the general element, the realized interface, the
    /// whole).
    pub target: String,
    /// Name, shown at the middle of the line.
    #[serde(default)]
    pub name: String,
    /// Stereotypes.
    #[serde(default)]
    pub stereotypes: Vec<String>,
    /// Direction; the kind's default when omitted (navigable to the target
    /// for directed kinds).
    #[serde(default)]
    pub direction: Option<DirectionArg>,
    /// Role, multiplicity and navigability at the source end.
    #[serde(default)]
    pub source_end: EndArg,
    /// Role, multiplicity and navigability at the target end.
    #[serde(default)]
    pub target_end: EndArg,
    /// Guard condition (flows and transitions).
    #[serde(default)]
    pub guard: String,
    /// Notes.
    #[serde(default)]
    pub notes: String,
    /// Message (type Message): what it does. `synchronous` (a call, the
    /// default), `asynchronous`, `reply` (the return to the caller),
    /// `create` (creates the target lifeline) or `delete` (destroys it).
    #[serde(default)]
    pub kind: Option<MessageKindArg>,
    /// Message: the arguments shown in brackets, `total, card`.
    #[serde(default)]
    pub arguments: Option<String>,
    /// Message: the return value of a reply.
    #[serde(default)]
    pub return_value: Option<String>,
    /// Message: the sequence, communication or timing diagram it belongs
    /// to; the one showing both ends when omitted.
    #[serde(default)]
    pub diagram: Option<String>,
    /// Message: the `CombinedFragment` that contains it.
    #[serde(default)]
    pub fragment: Option<String>,
    /// Message: the operand of `fragment` it is in (0 first; default 0).
    #[serde(default)]
    pub operand: Option<usize>,
    /// Message on a sequence diagram: the Message it goes in front of,
    /// taking its place; that Message and everything below move down to
    /// make room, as in Enterprise Architect.
    #[serde(default)]
    pub before: Option<String>,
    /// Message on a sequence diagram: the Message it goes right after;
    /// everything below moves down to make room.
    #[serde(default)]
    pub after: Option<String>,
    /// Message on a timing diagram: when it is sent (it leaves the
    /// sender's line there).
    #[serde(default)]
    pub send_time: Option<f64>,
    /// Message on a timing diagram: when it is received (it reaches the
    /// receiver's line there, usually at one of its transitions); the
    /// send time when omitted.
    #[serde(default)]
    pub receive_time: Option<f64>,
    /// Alias for later references in the same batch (`$alias`).
    #[serde(default, rename = "as")]
    pub local: Option<String>,
}

/// What a message does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum MessageKindArg {
    /// A synchronous call (filled arrowhead).
    Synchronous,
    /// An asynchronous call or signal (open arrowhead).
    Asynchronous,
    /// A reply to an earlier call (dashed).
    Reply,
    /// Creates the target lifeline.
    Create,
    /// Destroys the target lifeline.
    Delete,
}

impl MessageKindArg {
    const fn stored(self) -> oa_app::MessageKind {
        match self {
            Self::Synchronous => oa_app::MessageKind::Synchronous,
            Self::Asynchronous => oa_app::MessageKind::Asynchronous,
            Self::Reply => oa_app::MessageKind::Reply,
            Self::Create => oa_app::MessageKind::Create,
            Self::Delete => oa_app::MessageKind::Delete,
        }
    }
}

pub(crate) fn connector_command(a: &ConnectorCreateArgs) -> ToolResult<Command> {
    let kind = a.connector_type.resolve()?;
    if matches!(
        kind.connector_type,
        oa_model::ConnectorType::Sequence | oa_model::ConnectorType::Collaboration
    ) {
        return Ok(Command::CreateMessage {
            connector_type: kind.connector_type,
            source: r(&a.source),
            target: r(&a.target),
            name: a.name.clone(),
            stereotypes: a.stereotypes.clone(),
            notes: a.notes.clone(),
            spec: oa_app::MessageSpec {
                diagram: a.diagram.as_deref().map(Ref::parse),
                kind: a.kind.map_or_else(Default::default, MessageKindArg::stored),
                arguments: a.arguments.clone().unwrap_or_default(),
                return_value: a.return_value.clone().unwrap_or_default(),
                fragment: a.fragment.as_deref().map(Ref::parse),
                operand: a.operand,
                y: None,
                before: a.before.as_deref().map(Ref::parse),
                after: a.after.as_deref().map(Ref::parse),
                send_time: a.send_time,
                receive_time: a.receive_time,
            },
            local: a.local.clone(),
        });
    }
    let message_only = [
        ("kind", a.kind.is_some()),
        ("arguments", a.arguments.is_some()),
        ("return_value", a.return_value.is_some()),
        ("diagram", a.diagram.is_some()),
        ("fragment", a.fragment.is_some()),
        ("operand", a.operand.is_some()),
        ("before", a.before.is_some()),
        ("after", a.after.is_some()),
        ("send_time", a.send_time.is_some()),
        ("receive_time", a.receive_time.is_some()),
    ];
    if let Some((field, _)) = message_only.iter().find(|(_, set)| *set) {
        return Err(ToolError::new(format!(
            "`{field}` is only for messages (type Message); a {} has none",
            kind.connector_type
        )));
    }
    let mut stereotypes = a.stereotypes.clone();
    if let Some(s) = kind.stereotype
        && !stereotypes.iter().any(|x| x.eq_ignore_ascii_case(s))
    {
        stereotypes.insert(0, s.to_owned());
    }
    let mut target_end = a.target_end.spec();
    if target_end.aggregation.is_none() {
        target_end.aggregation = kind.target_aggregation;
    }
    Ok(Command::CreateConnector {
        connector_type: kind.connector_type,
        source: r(&a.source),
        target: r(&a.target),
        name: a.name.clone(),
        stereotypes,
        direction: a.direction.map(DirectionArg::stored),
        source_end: a.source_end.spec(),
        target_end,
        guard: a.guard.clone(),
        notes: a.notes.clone(),
        local: a.local.clone(),
    })
}

fn connector_create(_: &Ctx<'_>, a: ConnectorCreateArgs) -> ToolResult<Plan> {
    let command = connector_command(&a)?;
    plan(command.label(), vec![command])
}

/// Arguments of `connector_update`; absent fields keep their value.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ConnectorUpdateArgs {
    /// The connector.
    pub connector: String,
    /// Name.
    #[serde(default)]
    pub name: Option<String>,
    /// Notes.
    #[serde(default)]
    pub notes: Option<String>,
    /// Direction.
    #[serde(default)]
    pub direction: Option<DirectionArg>,
    /// Guard.
    #[serde(default)]
    pub guard: Option<String>,
    /// Source end properties to change.
    #[serde(default)]
    pub source_end: Option<EndArg>,
    /// Target end properties to change.
    #[serde(default)]
    pub target_end: Option<EndArg>,
    /// Stereotypes, replacing the current list.
    #[serde(default)]
    pub stereotypes: Option<Vec<String>>,
    /// Message on a sequence diagram: moves it in front of this Message.
    /// What followed it moves up into the room it leaves and what follows
    /// its new place moves down, as dragging it does in Enterprise
    /// Architect.
    #[serde(default)]
    pub before: Option<String>,
    /// Message on a sequence diagram: moves it right after this Message.
    #[serde(default)]
    pub after: Option<String>,
}

fn connector_update(_: &Ctx<'_>, a: ConnectorUpdateArgs) -> ToolResult<Plan> {
    let connector = r(&a.connector);
    let mut commands = vec![Command::UpdateConnector {
        connector: connector.clone(),
        patch: ConnectorPatch {
            name: a.name,
            notes: a.notes,
            direction: a.direction.map(DirectionArg::stored),
            guard: a.guard,
            source: a.source_end.as_ref().map(EndArg::spec),
            target: a.target_end.as_ref().map(EndArg::spec),
        },
    }];
    if let Some(stereotypes) = a.stereotypes {
        commands.push(Command::SetStereotypes {
            owner: connector.clone(),
            end: None,
            stereotypes,
        });
    }
    if a.before.is_some() || a.after.is_some() {
        commands.push(Command::MoveMessage {
            connector,
            y: None,
            reorder: true,
            before: a.before.as_deref().map(Ref::parse),
            after: a.after.as_deref().map(Ref::parse),
        });
    }
    plan("Update connector", commands)
}

/// A connector.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ConnectorArgs {
    /// The connector (GUID).
    pub connector: String,
}

fn connector_reverse(_: &Ctx<'_>, a: ConnectorArgs) -> ToolResult<Plan> {
    plan(
        "Reverse connector",
        vec![Command::ReverseConnector {
            connector: r(&a.connector),
        }],
    )
}

fn connector_delete(_: &Ctx<'_>, a: DeleteArgs) -> ToolResult<Plan> {
    plan(
        "Delete connector",
        vec![Command::DeleteConnector {
            connector: r(&a.item),
        }],
    )
}

/// A connector end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum EndName {
    /// The source end.
    Source,
    /// The target end.
    Target,
}

fn end(e: Option<EndName>) -> Option<End> {
    e.map(|e| match e {
        EndName::Source => End::Source,
        EndName::Target => End::Target,
    })
}

/// Arguments of `tagged_value_set`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct TagSetArgs {
    /// Element, package, attribute, operation, parameter or connector.
    pub owner: String,
    /// For a connector: the end that carries the tag; the connector itself
    /// when omitted.
    #[serde(default)]
    pub end: Option<EndName>,
    /// Tag name.
    pub name: String,
    /// Tag value.
    pub value: String,
}

fn tagged_value_set(_: &Ctx<'_>, a: TagSetArgs) -> ToolResult<Plan> {
    plan(
        format!("Set tagged value {}", a.name),
        vec![Command::SetTaggedValue {
            owner: r(&a.owner),
            end: end(a.end),
            name: a.name,
            value: a.value,
        }],
    )
}

/// Arguments of `tagged_value_remove`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct TagRemoveArgs {
    /// The owner.
    pub owner: String,
    /// For a connector: the end that carries the tag.
    #[serde(default)]
    pub end: Option<EndName>,
    /// Tag name.
    pub name: String,
}

fn tagged_value_remove(_: &Ctx<'_>, a: TagRemoveArgs) -> ToolResult<Plan> {
    plan(
        format!("Remove tagged value {}", a.name),
        vec![Command::RemoveTaggedValue {
            owner: r(&a.owner),
            end: end(a.end),
            name: a.name,
        }],
    )
}

/// Arguments of `stereotype_apply` and `stereotype_remove`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct StereotypeArgs {
    /// Element, package, feature, diagram or connector.
    pub owner: String,
    /// For a connector: the end that carries the stereotype.
    #[serde(default)]
    pub end: Option<EndName>,
    /// Stereotype, `name` or `Profile::name`.
    pub stereotype: String,
}

fn stereotype_apply(_: &Ctx<'_>, a: StereotypeArgs) -> ToolResult<Plan> {
    plan(
        format!("Apply stereotype {}", a.stereotype),
        vec![Command::ApplyStereotype {
            owner: r(&a.owner),
            end: end(a.end),
            stereotype: a.stereotype,
        }],
    )
}

fn stereotype_remove(_: &Ctx<'_>, a: StereotypeArgs) -> ToolResult<Plan> {
    plan(
        format!("Remove stereotype {}", a.stereotype),
        vec![Command::RemoveStereotype {
            owner: r(&a.owner),
            end: end(a.end),
            stereotype: a.stereotype,
        }],
    )
}

/// The tools a batch may contain.
pub const BATCH_TOOLS: &[&str] = &[
    "package_create",
    "package_update",
    "package_move",
    "package_delete",
    "element_create",
    "element_update",
    "element_move",
    "element_delete",
    "element_change_type",
    "feature_add",
    "feature_update",
    "feature_remove",
    "feature_reorder",
    "connector_create",
    "connector_update",
    "connector_reverse",
    "connector_delete",
    "tagged_value_set",
    "tagged_value_remove",
    "stereotype_apply",
    "stereotype_remove",
    "diagram_create",
    "diagram_update",
    "diagram_delete",
    "diagram_copy",
    "diagram_add_elements",
    "diagram_move_objects",
    "diagram_remove_objects",
    "diagram_set_link",
    "diagram_set_appearance",
    "diagram_layout",
    "diagram_add_note",
];

/// The name of a tool usable in a batch.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub(super) struct BatchToolName(pub String);

impl JsonSchema for BatchToolName {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> std::borrow::Cow<'static, str> {
        "BatchTool".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        schemars::json_schema!({ "type": "string", "enum": BATCH_TOOLS })
    }
}

/// One operation of a batch.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct BatchOperation {
    /// The tool to run.
    pub tool: BatchToolName,
    /// Its arguments, exactly as for the tool on its own. Items created
    /// earlier in the batch are referenced as `$alias` when created with
    /// `"as": "alias"`.
    pub args: serde_json::Map<String, Value>,
}

/// Arguments of `model_apply`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ApplyArgs {
    /// Operations, run in order.
    pub operations: Vec<BatchOperation>,
    /// Name of the undo step; `Batch` when omitted.
    #[serde(default)]
    pub name: Option<String>,
    /// Set to true only after the user agreed to the deletions in the
    /// batch; needed when the client cannot ask the user itself.
    #[serde(default)]
    #[expect(dead_code, reason = "the server reads it from the raw arguments")]
    pub confirm: Option<bool>,
}

fn model_apply(host: &mut Host<'_>, a: ApplyArgs) -> ToolResult<(ChangeView, Vec<ContentBlock>)> {
    if a.operations.is_empty() {
        return Err(ToolError::new("operations is empty; pass at least one"));
    }
    let registry = super::registry();
    let mut commands = Vec::new();
    let cx = Ctx::of(host);
    for (i, op) in a.operations.into_iter().enumerate() {
        if !BATCH_TOOLS.contains(&op.tool.0.as_str()) {
            return Err(ToolError::new(format!(
                "operation {i}: {} cannot be used in a batch",
                op.tool.0
            )));
        }
        let plan = registry
            .plan(&cx, &op.tool.0, Value::Object(op.args))
            .map_err(|e| e.context(format!("operation {i} ({})", op.tool.0)))?;
        commands.extend(plan.commands);
    }

    let step = a.name.unwrap_or_else(|| "Batch".to_owned());
    let outcome = host.execute(&step, &commands)?;
    Ok((ChangeView::from(&outcome), Vec::new()))
}

/// The result of undo or redo.
#[derive(Debug, Serialize, JsonSchema)]
pub(super) struct UndoView {
    /// The step undone or redone; absent when there was nothing to do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    /// Steps left to undo, newest first.
    pub undo: Vec<String>,
    /// Steps left to redo, newest first.
    pub redo: Vec<String>,
}

fn undo(host: &mut Host<'_>, _: NoArgs) -> ToolResult<(UndoView, Vec<ContentBlock>)> {
    let s = host.session_mut()?;
    let step = s.undo()?;
    Ok((
        UndoView {
            step,
            undo: s.undo_names(),
            redo: s.redo_names(),
        },
        Vec::new(),
    ))
}

fn redo(host: &mut Host<'_>, _: NoArgs) -> ToolResult<(UndoView, Vec<ContentBlock>)> {
    let s = host.session_mut()?;
    let step = s.redo()?;
    Ok((
        UndoView {
            step,
            undo: s.undo_names(),
            redo: s.redo_names(),
        },
        Vec::new(),
    ))
}

#[expect(clippy::too_many_lines, reason = "one entry per tool")]
pub(super) fn tools() -> Vec<ToolDef> {
    vec![
        write(
            "package_create",
            "Create package",
            Effect::Write,
            "Creates a package under a parent package (`Model` is the usual root).",
            package_create,
        ),
        write(
            "package_update",
            "Update package",
            Effect::Write,
            "Changes the name, notes or version of a package.",
            package_update,
        ),
        write(
            "package_move",
            "Move package",
            Effect::Write,
            "Moves a package with its contents under another package.",
            package_move,
        ),
        write(
            "package_delete",
            "Delete package",
            Effect::Destructive,
            "Deletes a package with everything in it. Undoable with undo.",
            package_delete,
        )
        .confirming(),
        write(
            "element_create",
            "Create element",
            Effect::Write,
            "Creates an element (Class, Interface, Enumeration, Component, Actor, UseCase, \
             Note, ...) with its attributes, operations, stereotypes and tagged values in one \
             call; `diagram` also places it there. For several elements and relationships \
             at once prefer diagram_build or model_apply.",
            element_create,
        ),
        write(
            "element_update",
            "Update element",
            Effect::Write,
            "Changes the given properties of an element; omitted properties stay as they are.",
            element_update,
        ),
        write(
            "element_move",
            "Move element",
            Effect::Write,
            "Moves an element to another package, or nests it in another element.",
            element_move,
        ),
        write(
            "element_delete",
            "Delete element",
            Effect::Destructive,
            "Deletes an element with its features, nested elements, connectors and diagram \
             placements. To only take it off a diagram use diagram_remove_objects.",
            element_delete,
        )
        .confirming(),
        write(
            "element_change_type",
            "Change element type",
            Effect::Write,
            "Changes the type of an element, keeping its features and connectors.",
            element_change_type,
        ),
        write(
            "feature_add",
            "Add features",
            Effect::Write,
            "Adds attributes and operations to an element, or parameters to an operation.",
            feature_add,
        ),
        write(
            "feature_update",
            "Update feature",
            Effect::Write,
            "Changes the given properties of an attribute, operation or parameter.",
            feature_update,
        ),
        write(
            "feature_remove",
            "Remove features",
            Effect::Destructive,
            "Removes attributes, operations or parameters.",
            feature_remove,
        )
        .confirming(),
        write(
            "feature_reorder",
            "Reorder feature",
            Effect::Write,
            "Moves an attribute, operation or parameter to a position in its list.",
            feature_reorder,
        ),
        write(
            "connector_create",
            "Create connector",
            Effect::Write,
            "Creates a relationship between two elements: Association (with roles and \
             multiplicities in source_end and target_end), Aggregation or Composition \
             (source = part, target = whole), Generalization (source = specific, target = \
             general), Realization (source implements target), Dependency, Usage, NoteLink \
             and the others of the schema. It appears on every diagram that shows both ends. \
             A Message (type Message) instead belongs to one sequence, communication or timing \
             diagram and goes below the messages already there: create messages in time \
             order with `kind`, `arguments` and `fragment`, then call diagram_layout once to \
             space the lifelines for their labels. `before` or `after` inserts a Message \
             between others of a sequence diagram; what follows moves down to make room. On a \
             communication diagram a Message is \
             drawn along the link between its ends; an Association is made when there is \
             none. Rules of the metamodel are checked; the error says why a pair is not \
             allowed.",
            connector_create,
        ),
        write(
            "connector_update",
            "Update connector",
            Effect::Write,
            "Changes the name, direction, guard, stereotypes or end properties of a \
             connector; omitted properties stay as they are. `before` or `after` moves a \
             Message of a sequence diagram in front of or after another; what followed it \
             moves up and what follows its new place moves down.",
            connector_update,
        ),
        write(
            "connector_reverse",
            "Reverse connector",
            Effect::Write,
            "Swaps the source and target of a connector with their end properties.",
            connector_reverse,
        ),
        write(
            "connector_delete",
            "Delete connector",
            Effect::Destructive,
            "Deletes a connector from the model and from every diagram.",
            connector_delete,
        )
        .confirming(),
        write(
            "tagged_value_set",
            "Set tagged value",
            Effect::Write,
            "Sets a tagged value on an element, package, feature or connector (or one of its \
             ends), adding it when missing.",
            tagged_value_set,
        ),
        write(
            "tagged_value_remove",
            "Remove tagged value",
            Effect::Write,
            "Removes a tagged value from an element, package, feature or connector (or one of its ends).",
            tagged_value_remove,
        ),
        write(
            "stereotype_apply",
            "Apply stereotype",
            Effect::Write,
            "Adds a stereotype (`name` or `Profile::name`) to an element, package, feature, diagram or connector.",
            stereotype_apply,
        ),
        write(
            "stereotype_remove",
            "Remove stereotype",
            Effect::Write,
            "Removes a stereotype from an element, package, feature, diagram or connector.",
            stereotype_remove,
        ),
        call(
            "model_apply",
            "Apply batch",
            Effect::Destructive,
            false,
            "Runs several changing tools as one atomic batch and one undo step: either all \
             operations apply or none does (FR-MCP-048). Give created items an alias with \
             `\"as\": \"name\"` and refer to them later as `$name`. Example operations: \
             [{\"tool\": \"element_create\", \"args\": {\"owner\": \"Model\", \"type\": \
             \"Class\", \"name\": \"Order\", \"as\": \"order\"}}, {\"tool\": \
             \"connector_create\", \"args\": {\"type\": \"Association\", \"source\": \
             \"$order\", \"target\": \"Model/Customer\"}}].",
            model_apply,
        ),
        call(
            "undo",
            "Undo",
            Effect::Destructive,
            false,
            "Reverts the most recent change step (one tool call or one batch).",
            undo,
        ),
        call(
            "redo",
            "Redo",
            Effect::Write,
            false,
            "Applies the most recently undone step again.",
            redo,
        ),
    ]
}
