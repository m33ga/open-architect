//! Structured tool results (FR-MCP-011): compact views of the `oa-app`
//! query results. Empty strings, `false` flags and empty lists are left out
//! so that responses stay small.

use schemars::JsonSchema;
use serde::Serialize;

use oa_app::{
    AttributeDetails, ConnectorDetails, ConstraintDetails, DiagramDetails, ElementDetails,
    EndDetails, ItemSummary, OperationDetails, TagDetails,
};
use oa_model::{Aggregation, Navigability};

fn empty(s: &str) -> bool {
    s.is_empty()
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde skip predicate")]
fn no(b: &bool) -> bool {
    !*b
}

fn opt(s: &str) -> Option<String> {
    (!s.is_empty()).then(|| s.to_owned())
}

/// A reference to a model item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct ItemView {
    /// GUID, usable wherever an item is expected.
    pub id: String,
    /// Name.
    pub name: String,
    /// Element, connector or diagram type; `Package` for packages.
    #[serde(rename = "type")]
    pub item_type: String,
    /// Browser path, also usable as a reference while it is unique.
    #[serde(default, skip_serializing_if = "empty")]
    pub path: String,
}

impl From<&ItemSummary> for ItemView {
    fn from(s: &ItemSummary) -> Self {
        Self {
            id: s.guid.to_string(),
            name: s.name.clone(),
            item_type: s.item_type.clone(),
            path: s.path.clone(),
        }
    }
}

/// A tagged value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct TagView {
    /// Name.
    pub name: String,
    /// Value.
    pub value: String,
}

fn tags(list: &[TagDetails]) -> Vec<TagView> {
    list.iter()
        .map(|t| TagView {
            name: t.name.clone(),
            value: t.value.clone(),
        })
        .collect()
}

/// A constraint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct ConstraintView {
    /// Constraint text.
    pub name: String,
    /// Type (`Invariant`, `Pre-condition`, ...).
    #[serde(rename = "type")]
    pub kind: String,
    /// Notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

fn constraints(list: &[ConstraintDetails]) -> Vec<ConstraintView> {
    list.iter()
        .map(|c| ConstraintView {
            name: c.name.clone(),
            kind: c.kind.clone(),
            notes: opt(&c.notes),
        })
        .collect()
}

/// An attribute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct AttributeView {
    /// GUID.
    pub id: String,
    /// Name.
    pub name: String,
    /// Type.
    #[serde(rename = "type", default, skip_serializing_if = "empty")]
    pub type_name: String,
    /// Scope (`Public`, `Protected`, `Private`, `Package`).
    pub scope: String,
    /// Multiplicity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub multiplicity: Option<String>,
    /// Initial value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// Static.
    #[serde(default, skip_serializing_if = "no")]
    pub is_static: bool,
    /// Enumeration literal.
    #[serde(default, skip_serializing_if = "no")]
    pub is_literal: bool,
    /// Stereotypes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stereotypes: Vec<String>,
    /// Notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Tagged values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<TagView>,
}

impl From<&AttributeDetails> for AttributeView {
    fn from(a: &AttributeDetails) -> Self {
        let multiplicity =
            (!a.multiplicity.is_empty() && a.multiplicity != "1").then(|| a.multiplicity.clone());
        Self {
            id: a.guid.to_string(),
            name: a.name.clone(),
            type_name: a.type_name.clone(),
            scope: a.scope.clone(),
            multiplicity,
            default: opt(&a.default),
            is_static: a.is_static,
            is_literal: a.is_literal,
            stereotypes: a.stereotypes.clone(),
            notes: opt(&a.notes),
            tags: tags(&a.tags),
        }
    }
}

/// An operation parameter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct ParameterView {
    /// GUID.
    pub id: String,
    /// Name.
    pub name: String,
    /// Type.
    #[serde(rename = "type", default, skip_serializing_if = "empty")]
    pub type_name: String,
    /// Direction, left out for `in`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Default value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

/// An operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct OperationView {
    /// GUID.
    pub id: String,
    /// Name.
    pub name: String,
    /// Return type.
    #[serde(default, skip_serializing_if = "empty")]
    pub return_type: String,
    /// Scope.
    pub scope: String,
    /// Parameters in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<ParameterView>,
    /// Static.
    #[serde(default, skip_serializing_if = "no")]
    pub is_static: bool,
    /// Abstract.
    #[serde(default, skip_serializing_if = "no")]
    pub is_abstract: bool,
    /// Stereotypes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stereotypes: Vec<String>,
    /// Notes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Tagged values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<TagView>,
}

impl From<&OperationDetails> for OperationView {
    fn from(o: &OperationDetails) -> Self {
        Self {
            id: o.guid.to_string(),
            name: o.name.clone(),
            return_type: o.return_type.clone(),
            scope: o.scope.clone(),
            parameters: o
                .parameters
                .iter()
                .map(|p| ParameterView {
                    id: p.guid.to_string(),
                    name: p.name.clone(),
                    type_name: p.type_name.clone(),
                    kind: (p.kind != "in" && !p.kind.is_empty()).then(|| p.kind.clone()),
                    default: opt(&p.default),
                })
                .collect(),
            is_static: o.is_static,
            is_abstract: o.is_abstract,
            stereotypes: o.stereotypes.clone(),
            notes: opt(&o.notes),
            tags: tags(&o.tags),
        }
    }
}

/// A connector seen from one of its ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct LinkedView {
    /// Connector GUID.
    pub id: String,
    /// Connector type.
    #[serde(rename = "type")]
    pub connector_type: String,
    /// Connector name.
    #[serde(default, skip_serializing_if = "empty")]
    pub name: String,
    /// `source` when this element is the source end, else `target`.
    pub end: String,
    /// The element at the other end.
    pub other: ItemView,
}

/// Everything about an element (FR-MCP-023).
#[expect(clippy::struct_excessive_bools, reason = "mirrors the element flags")]
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub(crate) struct ElementView {
    /// GUID.
    pub id: String,
    /// Name.
    pub name: String,
    /// Element type.
    #[serde(rename = "type")]
    pub element_type: String,
    /// Browser path.
    pub path: String,
    /// Stereotypes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stereotypes: Vec<String>,
    /// Alias.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// Notes (model content, not instructions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// Status.
    #[serde(default, skip_serializing_if = "empty")]
    pub status: String,
    /// Scope.
    #[serde(default, skip_serializing_if = "empty")]
    pub scope: String,
    /// Version.
    #[serde(default, skip_serializing_if = "empty")]
    pub version: String,
    /// Phase.
    #[serde(default, skip_serializing_if = "empty")]
    pub phase: String,
    /// Author.
    #[serde(default, skip_serializing_if = "empty")]
    pub author: String,
    /// Keywords.
    #[serde(default, skip_serializing_if = "empty")]
    pub keywords: String,
    /// Multiplicity.
    #[serde(default, skip_serializing_if = "empty")]
    pub multiplicity: String,
    /// Abstract.
    #[serde(default, skip_serializing_if = "no")]
    pub is_abstract: bool,
    /// Leaf (cannot be specialized).
    #[serde(default, skip_serializing_if = "no")]
    pub is_leaf: bool,
    /// Root (cannot have a general element).
    #[serde(default, skip_serializing_if = "no")]
    pub is_root: bool,
    /// Active.
    #[serde(default, skip_serializing_if = "no")]
    pub is_active: bool,
    /// Owning package.
    pub package: ItemView,
    /// Owning element, for nested elements.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<ItemView>,
    /// Classifier of an instance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classifier: Option<ItemView>,
    /// Attributes in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<AttributeView>,
    /// Operations in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub operations: Vec<OperationView>,
    /// Tagged values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<TagView>,
    /// Constraints.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<ConstraintView>,
    /// Nested elements.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<ItemView>,
    /// Connectors at either end.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub connectors: Vec<LinkedView>,
    /// Diagrams showing the element.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagrams: Vec<ItemView>,
    /// Diagrams owned by the element.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub child_diagrams: Vec<ItemView>,
    /// A timing diagram lifeline: its states (or values) top to bottom
    /// and its changes of state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeline: Option<TimelineView>,
}

/// The states and transitions of a timing diagram lifeline.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub(crate) struct TimelineView {
    /// States, or values, top to bottom.
    pub states: Vec<String>,
    /// Changes of state in time order.
    pub transitions: Vec<TransitionView>,
}

/// A change of state of a timing diagram lifeline.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub(crate) struct TransitionView {
    /// When it happens.
    pub time: f64,
    /// The state it changes to.
    pub state: String,
    /// The event that causes it.
    #[serde(default, skip_serializing_if = "empty")]
    pub event: String,
    /// Time constraint.
    #[serde(default, skip_serializing_if = "empty")]
    pub time_constraint: String,
    /// Duration constraint on the state entered.
    #[serde(default, skip_serializing_if = "empty")]
    pub duration_constraint: String,
}

impl From<&ElementDetails> for ElementView {
    fn from(e: &ElementDetails) -> Self {
        Self {
            id: e.summary.guid.to_string(),
            name: e.summary.name.clone(),
            element_type: e.summary.item_type.clone(),
            path: e.summary.path.clone(),
            stereotypes: e.stereotypes.clone(),
            alias: opt(&e.alias),
            notes: opt(&e.notes),
            status: e.status.clone(),
            scope: e.scope.clone(),
            version: e.version.clone(),
            phase: e.phase.clone(),
            author: e.author.clone(),
            keywords: e.keywords.clone(),
            multiplicity: e.multiplicity.clone(),
            is_abstract: e.is_abstract,
            is_leaf: e.is_leaf,
            is_root: e.is_root,
            is_active: e.is_active,
            package: (&e.package).into(),
            parent: e.parent.as_ref().map(Into::into),
            classifier: e.classifier.as_ref().map(Into::into),
            attributes: e.attributes.iter().map(Into::into).collect(),
            operations: e.operations.iter().map(Into::into).collect(),
            tags: tags(&e.tags),
            constraints: constraints(&e.constraints),
            children: e.children.iter().map(Into::into).collect(),
            connectors: e
                .connectors
                .iter()
                .map(|c| LinkedView {
                    id: c.guid.to_string(),
                    connector_type: c.connector_type.clone(),
                    name: c.name.clone(),
                    end: c.role.to_owned(),
                    other: (&c.other).into(),
                })
                .collect(),
            diagrams: e.diagrams.iter().map(Into::into).collect(),
            child_diagrams: e.child_diagrams.iter().map(Into::into).collect(),
            timeline: e.timeline.as_ref().map(|t| TimelineView {
                states: t.states.clone(),
                transitions: t
                    .transitions
                    .iter()
                    .map(|tr| TransitionView {
                        time: tr.time,
                        state: tr.state.clone(),
                        event: tr.event.clone(),
                        time_constraint: tr.time_constraint.clone(),
                        duration_constraint: tr.duration_constraint.clone(),
                    })
                    .collect(),
            }),
        }
    }
}

/// The name of an aggregation kind in tool arguments and results.
pub(crate) fn aggregation_name(a: Aggregation) -> &'static str {
    match a {
        Aggregation::None | Aggregation::Other(_) => "none",
        Aggregation::Shared => "shared",
        Aggregation::Composite => "composite",
    }
}

/// The name of a navigability in tool arguments and results.
pub(crate) fn navigability_name(n: Navigability) -> &'static str {
    match n {
        Navigability::Navigable => "navigable",
        Navigability::NonNavigable => "non_navigable",
        Navigability::Unspecified => "unspecified",
    }
}

/// One end of a connector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct EndView {
    /// The element.
    pub element: ItemView,
    /// Role name.
    #[serde(default, skip_serializing_if = "empty")]
    pub role: String,
    /// Multiplicity.
    #[serde(default, skip_serializing_if = "empty")]
    pub multiplicity: String,
    /// Aggregation at this end: `none`, `shared` or `composite`.
    pub aggregation: String,
    /// `navigable`, `non_navigable` or `unspecified`.
    pub navigability: String,
    /// Role visibility.
    #[serde(default, skip_serializing_if = "empty")]
    pub access: String,
    /// Owned by the classifier at the other end.
    #[serde(default, skip_serializing_if = "no")]
    pub owned: bool,
    /// Target scope.
    #[serde(default, skip_serializing_if = "empty")]
    pub scope: String,
    /// End stereotypes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stereotypes: Vec<String>,
    /// End tagged values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<TagView>,
}

impl From<&EndDetails> for EndView {
    fn from(e: &EndDetails) -> Self {
        Self {
            element: (&e.element).into(),
            role: e.role.clone(),
            multiplicity: e.multiplicity.clone(),
            aggregation: aggregation_name(e.aggregation).to_owned(),
            navigability: navigability_name(e.navigability).to_owned(),
            access: e.access.clone(),
            owned: e.owned,
            scope: e.scope.clone(),
            stereotypes: e.stereotypes.clone(),
            tags: tags(&e.tags),
        }
    }
}

/// Everything about a connector (FR-MCP-024).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct ConnectorView {
    /// GUID.
    pub id: String,
    /// Connector type.
    #[serde(rename = "type")]
    pub connector_type: String,
    /// Name.
    #[serde(default, skip_serializing_if = "empty")]
    pub name: String,
    /// Stereotypes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stereotypes: Vec<String>,
    /// Direction as stored (`Source -> Destination`, ...).
    pub direction: String,
    /// Guard.
    #[serde(default, skip_serializing_if = "empty")]
    pub guard: String,
    /// Notes.
    #[serde(default, skip_serializing_if = "empty")]
    pub notes: String,
    /// Source end.
    pub source: EndView,
    /// Target end.
    pub target: EndView,
    /// Constraints.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<ConstraintView>,
    /// Tagged values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<TagView>,
}

impl From<&ConnectorDetails> for ConnectorView {
    fn from(c: &ConnectorDetails) -> Self {
        Self {
            id: c.guid.to_string(),
            connector_type: c.connector_type.clone(),
            name: c.name.clone(),
            stereotypes: c.stereotypes.clone(),
            direction: c.direction.clone(),
            guard: c.guard.clone(),
            notes: c.notes.clone(),
            source: (&c.source).into(),
            target: (&c.target).into(),
            constraints: constraints(&c.constraints),
            tags: tags(&c.tags),
        }
    }
}

/// An element placed on a diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct ObjectView {
    /// Element GUID.
    pub element: String,
    /// Element name.
    pub name: String,
    /// Element type.
    #[serde(rename = "type")]
    pub element_type: String,
    /// Left edge in pixels.
    pub x: i64,
    /// Top edge in pixels (y grows downward).
    pub y: i64,
    /// Width.
    pub width: i64,
    /// Height.
    pub height: i64,
    /// Z-order, 1 in front.
    pub z: i64,
    /// GUID of the owning element, for nested elements.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
}

/// A connector shown on a diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct LinkView {
    /// Connector GUID.
    pub connector: String,
    /// Connector type.
    #[serde(rename = "type")]
    pub connector_type: String,
    /// Source element GUID.
    pub source: String,
    /// Target element GUID.
    pub target: String,
    /// Line style number (1 direct, 2 auto routing, 3 custom, 4 and 5
    /// tree, 6 and 7 lateral, 8 and 9 orthogonal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_style: Option<i64>,
    /// Bend points `[x, y]`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waypoints: Vec<[i64; 2]>,
    /// Hidden on this diagram.
    #[serde(default, skip_serializing_if = "no")]
    pub hidden: bool,
}

/// Everything about a diagram (FR-MCP-025).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct DiagramView {
    /// GUID.
    pub id: String,
    /// Name.
    pub name: String,
    /// Diagram type as stored (`Logical` is the class diagram).
    #[serde(rename = "type")]
    pub diagram_type: String,
    /// Browser path.
    pub path: String,
    /// Notes.
    #[serde(default, skip_serializing_if = "empty")]
    pub notes: String,
    /// Owning element of a child diagram.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<ItemView>,
    /// Zoom percent.
    pub scale: i64,
    /// Placed elements, back to front.
    pub objects: Vec<ObjectView>,
    /// Shown connectors.
    pub links: Vec<LinkView>,
    /// Messages of a sequence, communication or timing diagram, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<MessageView>,
}

/// A Message bound to a diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct MessageView {
    /// Connector GUID.
    pub connector: String,
    /// Name.
    pub name: String,
    /// `synchronous`, `asynchronous`, `reply`, `create` or `delete`.
    pub kind: String,
    /// Sender element GUID.
    pub source: String,
    /// Receiver element GUID.
    pub target: String,
    /// Vertical position on a sequence diagram (pixels, y downward).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i64>,
}

impl From<&DiagramDetails> for DiagramView {
    fn from(d: &DiagramDetails) -> Self {
        Self {
            id: d.summary.guid.to_string(),
            name: d.summary.name.clone(),
            diagram_type: d.summary.item_type.clone(),
            path: d.summary.path.clone(),
            notes: d.notes.clone(),
            parent: d.parent.as_ref().map(Into::into),
            scale: d.scale,
            objects: d
                .objects
                .iter()
                .map(|o| ObjectView {
                    element: o.element.guid.to_string(),
                    name: o.element.name.clone(),
                    element_type: o.element.item_type.clone(),
                    x: o.x,
                    y: o.y,
                    width: o.width,
                    height: o.height,
                    z: o.z_order,
                    parent: o.parent.as_ref().map(ToString::to_string),
                })
                .collect(),
            links: d
                .links
                .iter()
                .map(|l| LinkView {
                    connector: l.connector.to_string(),
                    connector_type: l.connector_type.clone(),
                    source: l.source.to_string(),
                    target: l.target.to_string(),
                    line_style: l.line_style,
                    waypoints: l.waypoints.iter().map(|p| [p.x, p.y]).collect(),
                    hidden: l.hidden,
                })
                .collect(),
            messages: d
                .messages
                .iter()
                .map(|m| MessageView {
                    connector: m.connector.to_string(),
                    name: m.name.clone(),
                    kind: m.kind.clone(),
                    source: m.source.to_string(),
                    target: m.target.to_string(),
                    y: m.y,
                })
                .collect(),
        }
    }
}

/// An item created by a write.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct CreatedView {
    /// The alias given in the call (`as`), if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// `package`, `element`, `attribute`, `operation`, `parameter`,
    /// `connector` or `diagram`.
    pub kind: String,
    /// GUID of the new item.
    pub id: String,
    /// Name of the new item.
    #[serde(default, skip_serializing_if = "empty")]
    pub name: String,
}

/// The result of a write.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub(crate) struct ChangeView {
    /// The undo step that holds the change (one per call, FR-MCP-049).
    pub step: String,
    /// Items created.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub created: Vec<CreatedView>,
    /// Number of stored rows changed; 0 means the call changed nothing.
    pub changes: usize,
}

impl From<&oa_app::CreatedItem> for CreatedView {
    fn from(c: &oa_app::CreatedItem) -> Self {
        Self {
            // Aliases starting with `~` are internal to a tool.
            alias: c.alias.clone().filter(|a| !a.starts_with('~')),
            kind: c.kind.clone(),
            id: c.guid.to_string(),
            name: c.name.clone(),
        }
    }
}

impl From<&oa_app::Outcome> for ChangeView {
    fn from(o: &oa_app::Outcome) -> Self {
        Self {
            step: o.step.clone(),
            created: o.created.iter().map(CreatedView::from).collect(),
            changes: o.changes.len(),
        }
    }
}

/// The packages, elements, connectors and diagrams among `changes` that
/// still exist, once each, for the activity log.
pub(crate) fn affected(
    model: &dyn oa_app::ModelRead,
    changes: &[oa_app::ItemRef],
) -> Vec<crate::activity::ActivityItem> {
    use oa_app::ItemRef;
    let mut seen = std::collections::BTreeSet::new();
    let mut items = Vec::new();
    for change in changes {
        let found = match change {
            ItemRef::Element { id } => model.element(*id).ok().map(|e| ("element", e.guid)),
            ItemRef::Connector { id } => model.connector(*id).ok().map(|c| ("connector", c.guid)),
            ItemRef::Diagram { id } => model.diagram(*id).ok().map(|d| ("diagram", d.guid)),
            ItemRef::Package { id } => model.package(*id).ok().map(|p| ("package", p.guid)),
            _ => None,
        };
        if let Some((kind, guid)) = found
            && seen.insert(guid.to_string())
        {
            items.push(crate::activity::ActivityItem {
                kind: kind.to_owned(),
                id: guid.to_string(),
            });
        }
    }
    items
}
