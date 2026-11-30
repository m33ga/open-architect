//! What the Inspector and the Browser show: model items as plain records
//! for the user interface (FR-UI-1415 to FR-UI-1419, FR-UI-1377).

use oa_app::{
    BrowserNode, Details, DiagramDisplayOptions, ElementDetails, EndDetails, Item, NodeKind,
    ParameterDisplay, Ref, Resolver, Session,
};
use oa_model::Aggregation;
use serde::Serialize;
use ts_rs::TS;

use crate::project::BridgeResult;

/// A node of the Browser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TreeItem {
    /// `package`, `element`, `diagram`, `attribute` or `operation`.
    pub kind: String,
    /// GUID.
    pub guid: String,
    /// Name.
    pub name: String,
    /// Element or diagram type, `Package`, or the feature type.
    pub type_name: String,
    /// First stereotype.
    pub stereotype: String,
    /// Scope of an element or feature.
    pub scope: String,
    /// Number of children.
    pub child_count: u32,
}

impl From<BrowserNode> for TreeItem {
    fn from(n: BrowserNode) -> Self {
        Self {
            kind: match n.kind {
                NodeKind::Package => "package",
                NodeKind::Element => "element",
                NodeKind::Diagram => "diagram",
                NodeKind::Attribute => "attribute",
                NodeKind::Operation => "operation",
            }
            .to_owned(),
            guid: n.guid.to_string(),
            name: n.name,
            type_name: n.item_type,
            stereotype: n.stereotype,
            scope: n.scope,
            child_count: u32::try_from(n.child_count).unwrap_or(u32::MAX),
        }
    }
}

/// A Browser filter hit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct TreeMatch {
    /// The node.
    pub item: TreeItem,
    /// Ancestor GUIDs, root first.
    pub ancestors: Vec<String>,
}

/// A tagged value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct Tag {
    /// Name.
    pub name: String,
    /// Value.
    pub value: String,
}

/// A parameter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ParameterInfo {
    /// GUID.
    pub guid: String,
    /// Name.
    pub name: String,
    /// Type.
    pub type_name: String,
    /// Direction.
    pub kind: String,
    /// Default value.
    pub default: String,
}

/// An attribute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AttributeInfo {
    /// GUID.
    pub guid: String,
    /// Name.
    pub name: String,
    /// Type.
    pub type_name: String,
    /// Scope.
    pub scope: String,
    /// Initial value.
    pub default: String,
    /// Multiplicity.
    pub multiplicity: String,
    /// Static flag.
    pub is_static: bool,
    /// Notes.
    pub notes: String,
    /// Stereotypes.
    pub stereotypes: Vec<String>,
}

/// An operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OperationInfo {
    /// GUID.
    pub guid: String,
    /// Name.
    pub name: String,
    /// Return type.
    pub return_type: String,
    /// Scope.
    pub scope: String,
    /// Static flag.
    pub is_static: bool,
    /// Abstract flag.
    pub is_abstract: bool,
    /// Notes.
    pub notes: String,
    /// Stereotypes.
    pub stereotypes: Vec<String>,
    /// Parameters in order.
    pub parameters: Vec<ParameterInfo>,
}

/// Appearance overrides of a placed element (FR-DGM-417).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ObjectAppearance {
    /// Fill colour `#RRGGBB`, empty for the default.
    pub fill: String,
    /// Border colour.
    pub line: String,
    /// Font colour.
    pub font: String,
    /// Border width, 0 for the default.
    #[ts(type = "number")]
    pub line_width: i64,
}

/// An element in the Inspector (FR-UI-1416).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[expect(clippy::struct_excessive_bools, reason = "mirrors the element flags")]
pub struct ElementInfo {
    /// GUID.
    pub guid: String,
    /// Stored type.
    pub type_name: String,
    /// Name.
    pub name: String,
    /// Alias.
    pub alias: String,
    /// Stereotypes.
    pub stereotypes: Vec<String>,
    /// Scope.
    pub scope: String,
    /// Status.
    pub status: String,
    /// Version.
    pub version: String,
    /// Phase.
    pub phase: String,
    /// Author.
    pub author: String,
    /// Keywords.
    pub keywords: String,
    /// Notes.
    pub notes: String,
    /// Abstract flag.
    pub is_abstract: bool,
    /// Leaf flag.
    pub is_leaf: bool,
    /// Root flag.
    pub is_root: bool,
    /// Active flag.
    pub is_active: bool,
    /// Browser path.
    pub path: String,
    /// Attributes.
    pub attributes: Vec<AttributeInfo>,
    /// Operations.
    pub operations: Vec<OperationInfo>,
    /// Tagged values.
    pub tags: Vec<Tag>,
    /// Creation time as stored.
    pub created: String,
    /// Modification time as stored.
    pub modified: String,
    /// Appearance on the diagram the selection was made in.
    pub appearance: Option<ObjectAppearance>,
    /// The attribute or operation the user selected, when the selection was
    /// a feature.
    pub focus: Option<String>,
}

/// A connector end in the Inspector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EndInfo {
    /// Element name.
    pub element: String,
    /// Role.
    pub role: String,
    /// Multiplicity.
    pub multiplicity: String,
    /// `none`, `shared` or `composite`.
    pub aggregation: String,
    /// `Navigable`, `Non-Navigable` or `Unspecified`.
    pub navigability: String,
    /// Access.
    pub access: String,
}

/// A connector in the Inspector (FR-UI-1417).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorInfo {
    /// GUID.
    pub guid: String,
    /// Stored type.
    pub type_name: String,
    /// Name.
    pub name: String,
    /// Stereotypes.
    pub stereotypes: Vec<String>,
    /// Direction as stored.
    pub direction: String,
    /// Guard.
    pub guard: String,
    /// Notes.
    pub notes: String,
    /// Source end.
    pub source: EndInfo,
    /// Target end.
    pub target: EndInfo,
    /// Tagged values.
    pub tags: Vec<Tag>,
    /// Line colour on the diagram, empty for the default.
    pub line_color: String,
    /// Line width on the diagram, 0 for the default.
    #[ts(type = "number")]
    pub line_width: i64,
}

/// Diagram display options (FR-UI-1418).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[expect(clippy::struct_excessive_bools, reason = "one flag per option")]
pub struct DiagramOptionsInfo {
    /// Use Alias if Available.
    pub use_alias: bool,
    /// Show Element Stereotypes.
    pub show_element_stereotypes: bool,
    /// Attributes compartment.
    pub show_attributes: bool,
    /// Operations compartment.
    pub show_operations: bool,
    /// Notes compartment.
    pub show_notes: bool,
    /// Tags compartment.
    pub show_tags: bool,
    /// Constraints compartment.
    pub show_constraints: bool,
    /// Package contents.
    pub show_package_contents: bool,
    /// "(from Package)" labels.
    pub show_foreign: bool,
    /// Qualifiers and visibility indicators.
    pub show_qualifiers: bool,
    /// Feature stereotypes.
    pub show_feature_stereotypes: bool,
    /// Operation return types.
    pub show_return_type: bool,
    /// Property strings.
    pub show_property_string: bool,
    /// Suppress brackets.
    pub suppress_brackets: bool,
    /// Public features.
    pub show_public: bool,
    /// Protected features.
    pub show_protected: bool,
    /// Private features.
    pub show_private: bool,
    /// Package features.
    pub show_package: bool,
    /// Attribute types.
    pub attribute_types: bool,
    /// `none`, `typeOnly`, `fullDetails` or `nameOnly`.
    pub parameters: String,
    /// Suppress connector labels.
    pub suppress_connector_labels: bool,
}

impl From<DiagramDisplayOptions> for DiagramOptionsInfo {
    fn from(o: DiagramDisplayOptions) -> Self {
        Self {
            use_alias: o.use_alias,
            show_element_stereotypes: o.show_element_stereotypes,
            show_attributes: o.show_attributes,
            show_operations: o.show_operations,
            show_notes: o.show_notes,
            show_tags: o.show_tags,
            show_constraints: o.show_constraints,
            show_package_contents: o.show_package_contents,
            show_foreign: o.show_foreign,
            show_qualifiers: o.show_qualifiers,
            show_feature_stereotypes: o.show_feature_stereotypes,
            show_return_type: o.show_return_type,
            show_property_string: o.show_property_string,
            suppress_brackets: o.suppress_brackets,
            show_public: o.show_public,
            show_protected: o.show_protected,
            show_private: o.show_private,
            show_package: o.show_package,
            attribute_types: o.attribute_types,
            parameters: match o.parameters {
                ParameterDisplay::None => "none",
                ParameterDisplay::TypeOnly => "typeOnly",
                ParameterDisplay::FullDetails => "fullDetails",
                ParameterDisplay::NameOnly => "nameOnly",
            }
            .to_owned(),
            suppress_connector_labels: o.suppress_connector_labels,
        }
    }
}

/// A diagram in the Inspector (FR-UI-1418).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiagramInfo {
    /// GUID.
    pub guid: String,
    /// Stored type.
    pub type_name: String,
    /// Type name shown to users.
    pub type_label: String,
    /// Name.
    pub name: String,
    /// Notes.
    pub notes: String,
    /// Browser path.
    pub path: String,
    /// Number of placed elements.
    pub elements: u32,
    /// Number of shown connectors.
    pub connectors: u32,
    /// Display options.
    pub options: DiagramOptionsInfo,
}

/// A package in the Inspector (FR-UI-1419).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PackageInfo {
    /// GUID.
    pub guid: String,
    /// Name.
    pub name: String,
    /// Stereotype.
    pub stereotype: String,
    /// Notes.
    pub notes: String,
    /// Version.
    pub version: String,
    /// Number of direct children.
    pub children: u32,
    /// `true` for a model root, which cannot be moved or deleted from the
    /// Browser.
    pub is_root: bool,
}

/// What the Inspector shows for a selection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Inspection {
    /// A package.
    Package(PackageInfo),
    /// An element, or the owner of a selected feature.
    Element(Box<ElementInfo>),
    /// A connector.
    Connector(Box<ConnectorInfo>),
    /// A diagram.
    Diagram(Box<DiagramInfo>),
}

fn tags(list: Vec<oa_app::TagDetails>) -> Vec<Tag> {
    list.into_iter()
        .map(|t| Tag {
            name: t.name,
            value: t.value,
        })
        .collect()
}

/// What the Inspector shows for a diagram.
fn diagram_info(session: &Session, target: &Ref) -> BridgeResult<Inspection> {
    let q = session.query();
    let d = q.diagram_overview(target)?;
    let label = session
        .notation()
        .metamodel()
        .diagram_type(&d.summary.item_type)
        .map_or_else(|| d.summary.item_type.clone(), |t| t.label.clone());
    Ok(Inspection::Diagram(Box::new(DiagramInfo {
        guid: d.summary.guid.to_string(),
        type_label: label,
        type_name: d.summary.item_type.clone(),
        name: d.summary.name.clone(),
        notes: d.notes,
        path: d.summary.path.clone(),
        elements: count(d.elements),
        connectors: count(d.connectors),
        options: q.diagram_display_options(target)?.into(),
    })))
}

fn hex(c: Option<oa_model::codec::Colorref>) -> String {
    c.and_then(oa_model::codec::Colorref::to_hex)
        .unwrap_or_default()
}

fn end(e: EndDetails) -> EndInfo {
    EndInfo {
        element: e.element.name,
        role: e.role,
        multiplicity: e.multiplicity,
        aggregation: match e.aggregation {
            Aggregation::Shared => "shared",
            Aggregation::Composite => "composite",
            Aggregation::None | Aggregation::Other(_) => "none",
        }
        .to_owned(),
        navigability: e.navigability.as_str().to_owned(),
        access: e.access,
    }
}

fn element(d: ElementDetails, focus: Option<String>) -> ElementInfo {
    ElementInfo {
        guid: d.summary.guid.to_string(),
        type_name: d.summary.item_type,
        name: d.summary.name,
        alias: d.alias,
        stereotypes: d.stereotypes,
        scope: d.scope,
        status: d.status,
        version: d.version,
        phase: d.phase,
        author: d.author,
        keywords: d.keywords,
        notes: d.notes,
        is_abstract: d.is_abstract,
        is_leaf: d.is_leaf,
        is_root: d.is_root,
        is_active: d.is_active,
        path: d.summary.path,
        attributes: d
            .attributes
            .into_iter()
            .map(|a| AttributeInfo {
                guid: a.guid.to_string(),
                name: a.name,
                type_name: a.type_name,
                scope: a.scope,
                default: a.default,
                multiplicity: a.multiplicity,
                is_static: a.is_static,
                notes: a.notes,
                stereotypes: a.stereotypes,
            })
            .collect(),
        operations: d
            .operations
            .into_iter()
            .map(|o| OperationInfo {
                guid: o.guid.to_string(),
                name: o.name,
                return_type: o.return_type,
                scope: o.scope,
                is_static: o.is_static,
                is_abstract: o.is_abstract,
                notes: o.notes,
                stereotypes: o.stereotypes,
                parameters: o
                    .parameters
                    .into_iter()
                    .map(|p| ParameterInfo {
                        guid: p.guid.to_string(),
                        name: p.name,
                        type_name: p.type_name,
                        kind: p.kind,
                        default: p.default,
                    })
                    .collect(),
            })
            .collect(),
        tags: tags(d.tags),
        created: d.created,
        modified: d.modified,
        appearance: None,
        focus,
    }
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The Inspector record of an item; `diagram` is the diagram the
/// selection was made in, for appearance on that diagram.
///
/// # Errors
///
/// Fails when the item does not exist.
pub fn inspect(session: &Session, item: &str, diagram: Option<&str>) -> BridgeResult<Inspection> {
    let q = session.query();
    let r = Ref::parse(item);
    let resolver = Resolver::new(session.model(), None);
    let (target, focus) = match resolver.item(&r)? {
        Item::Attribute(a) => (
            Ref::Guid(session.model().element(a.owner)?.guid),
            Some(a.guid.to_string()),
        ),
        Item::Operation(o) => (
            Ref::Guid(session.model().element(o.owner)?.guid),
            Some(o.guid.to_string()),
        ),
        Item::Parameter(p) => {
            let operation = session.model().operation(p.operation)?;
            (
                Ref::Guid(session.model().element(operation.owner)?.guid),
                Some(operation.guid.to_string()),
            )
        }
        _ => (r.clone(), None),
    };
    // A package is read without its contents: a package may hold tens of
    // thousands of elements, and the Inspector only shows how many.
    if let Ok(p) = resolver.package(&target) {
        let node = q.browser_node(&Ref::Guid(p.guid.clone()))?;
        return Ok(PackageInfo {
            guid: p.guid.to_string(),
            name: p.name,
            stereotype: node.stereotype,
            notes: p.notes,
            version: p.version,
            children: count(node.child_count),
            is_root: p.parent.is_none(),
        }
        .into());
    }
    // A diagram without reading its contents: the Inspector shows counts.
    if resolver.diagram(&target).is_ok() {
        return diagram_info(session, &target);
    }
    Ok(match q.details(&target)? {
        Details::Package(_) => {
            return Err(crate::project::BridgeError::new(
                crate::project::BridgeErrorKind::NotFound,
                "The package does not exist any more.",
            ));
        }
        Details::Element(d) => {
            let mut info = element(*d, focus);
            if let Some(diagram) = diagram {
                // The placement's own row only: reading the diagram's
                // details would read every element on it.
                let model = session.model();
                info.appearance = resolver
                    .diagram(&Ref::parse(diagram))
                    .ok()
                    .zip(resolver.element(&target).ok())
                    .and_then(|(dd, e)| {
                        model
                            .diagram_objects(dd.id)
                            .ok()?
                            .into_iter()
                            .find(|o| o.element == e.id)
                    })
                    .map(|o| {
                        let a = o.style.appearance();
                        ObjectAppearance {
                            fill: hex(a.fill),
                            line: hex(a.line_color),
                            font: hex(a.font_color),
                            line_width: a.line_width.filter(|w| *w > 0).unwrap_or(0),
                        }
                    });
            }
            Inspection::Element(Box::new(info))
        }
        Details::Connector(c) => {
            let (mut line_color, mut line_width) = (String::new(), 0);
            // The link's own row only: projecting the diagram would read
            // all of it (FR-DGM-521).
            if let Some(diagram) = diagram
                && let Ok(dd) = resolver.diagram(&Ref::parse(diagram))
                && let Ok(stored) = resolver.connector(&target)
                && let Ok(links) = session.model().diagram_links(dd.id)
                && let Some(link) = links.iter().find(|l| l.connector == stored.id)
            {
                line_color = hex(link.style.color());
                line_width = link.style.width().filter(|w| *w > 0).unwrap_or(0);
            }
            Inspection::Connector(Box::new(ConnectorInfo {
                guid: c.guid.to_string(),
                type_name: c.connector_type,
                name: c.name,
                stereotypes: c.stereotypes,
                direction: c.direction,
                guard: c.guard,
                notes: c.notes,
                source: end(c.source),
                target: end(c.target),
                tags: tags(c.tags),
                line_color,
                line_width,
            }))
        }
        Details::Diagram(_) => diagram_info(session, &target)?,
    })
}

impl From<PackageInfo> for Inspection {
    fn from(p: PackageInfo) -> Self {
        Self::Package(p)
    }
}
