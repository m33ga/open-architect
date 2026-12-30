//! Typed queries for the front ends (SRS 12.2): project information, the
//! package tree, element, connector and diagram details, search and
//! relationships.

use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::path::PathBuf;

use serde::Serialize;

use oa_model::codec::{Appearance, DiagramPoint};
use oa_model::{
    Aggregation, Connector, ConnectorEnd, ConnectorType, ConstraintOwner, Diagram, DiagramLink,
    Element, ElementId, Guid, Navigability, Package, PackageId, StereotypeOwner, TagOwner,
};
use oa_notation::NotationRegistry;
use oa_repo::{ModelRead, ProjectStats, Repository, SearchHit, SearchQuery};

use crate::error::{AppError, AppResult};
use crate::refs::{Item, Ref, Resolver};
use crate::scene::{DiagramProjection, Projector};

/// A short description of an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemSummary {
    /// GUID.
    pub guid: Guid,
    /// Name.
    pub name: String,
    /// Element, diagram or connector type; `Package` for packages.
    #[serde(rename = "type")]
    pub item_type: String,
    /// First stereotype.
    pub stereotype: String,
    /// Browser path.
    pub path: String,
}

/// Project information (FR-MCP-020).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectInfo {
    /// File path.
    pub path: PathBuf,
    /// File format from the extension (`qea`, `qeax`).
    pub format: String,
    /// Open read only.
    pub read_only: bool,
    /// Name of the first model root.
    pub name: String,
    /// Model roots.
    pub roots: Vec<ItemSummary>,
    /// Counts and identity.
    pub stats: ProjectStats,
    /// Backup copy taken in this session.
    pub backup: Option<PathBuf>,
}

/// A node of the package tree (FR-MCP-022).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TreeNode {
    /// `package`, `element` or `diagram`.
    pub kind: &'static str,
    /// GUID.
    pub guid: Guid,
    /// Name.
    pub name: String,
    /// Element or diagram type; `Package` for packages.
    #[serde(rename = "type")]
    pub item_type: String,
    /// First stereotype.
    pub stereotype: String,
    /// Number of direct children, listed or not.
    pub child_count: usize,
    /// Children down to the requested depth.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<TreeNode>,
}

/// A tagged value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TagDetails {
    /// Name.
    pub name: String,
    /// Effective value (memo text for long values).
    pub value: String,
}

/// A constraint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConstraintDetails {
    /// Constraint text.
    pub name: String,
    /// Type.
    #[serde(rename = "type")]
    pub kind: String,
    /// Notes.
    pub notes: String,
}

/// An attribute.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AttributeDetails {
    /// GUID.
    pub guid: Guid,
    /// Name.
    pub name: String,
    /// Type name.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Scope.
    pub scope: String,
    /// Stereotypes.
    pub stereotypes: Vec<String>,
    /// Multiplicity `lower..upper`.
    pub multiplicity: String,
    /// Initial value.
    pub default: String,
    /// Static flag.
    pub is_static: bool,
    /// Enumeration literal flag.
    pub is_literal: bool,
    /// Notes.
    pub notes: String,
    /// Tagged values.
    pub tags: Vec<TagDetails>,
    /// Constraints.
    pub constraints: Vec<ConstraintDetails>,
}

/// A parameter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParameterDetails {
    /// GUID.
    pub guid: Guid,
    /// Name.
    pub name: String,
    /// Type name.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Direction.
    pub kind: String,
    /// Default value.
    pub default: String,
}

/// An operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OperationDetails {
    /// GUID.
    pub guid: Guid,
    /// Name.
    pub name: String,
    /// Return type.
    pub return_type: String,
    /// Scope.
    pub scope: String,
    /// Stereotypes.
    pub stereotypes: Vec<String>,
    /// Static flag.
    pub is_static: bool,
    /// Abstract flag.
    pub is_abstract: bool,
    /// Parameters in order.
    pub parameters: Vec<ParameterDetails>,
    /// Notes.
    pub notes: String,
    /// Tagged values.
    pub tags: Vec<TagDetails>,
}

/// A connector seen from one of its ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkedConnector {
    /// Connector GUID.
    pub guid: Guid,
    /// Connector type.
    #[serde(rename = "type")]
    pub connector_type: String,
    /// Connector name.
    pub name: String,
    /// `source` when the element is the source end, else `target`.
    pub role: &'static str,
    /// The element at the other end.
    pub other: ItemSummary,
}

/// Everything about an element (FR-MCP-023).
#[expect(clippy::struct_excessive_bools, reason = "mirrors the element flags")]
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ElementDetails {
    /// Summary.
    #[serde(flatten)]
    pub summary: ItemSummary,
    /// All stereotypes, qualified where known.
    pub stereotypes: Vec<String>,
    /// Alias.
    pub alias: String,
    /// Notes.
    pub notes: String,
    /// Status.
    pub status: String,
    /// Version.
    pub version: String,
    /// Phase.
    pub phase: String,
    /// Author.
    pub author: String,
    /// Scope.
    pub scope: String,
    /// Keywords.
    pub keywords: String,
    /// Abstract flag.
    pub is_abstract: bool,
    /// Leaf flag.
    pub is_leaf: bool,
    /// Root flag.
    pub is_root: bool,
    /// Active flag.
    pub is_active: bool,
    /// Multiplicity.
    pub multiplicity: String,
    /// Owning package.
    pub package: ItemSummary,
    /// Owning element.
    pub parent: Option<ItemSummary>,
    /// Classifier of an instance.
    pub classifier: Option<ItemSummary>,
    /// Attributes in order.
    pub attributes: Vec<AttributeDetails>,
    /// Operations in order.
    pub operations: Vec<OperationDetails>,
    /// Tagged values.
    pub tags: Vec<TagDetails>,
    /// Constraints.
    pub constraints: Vec<ConstraintDetails>,
    /// Nested elements.
    pub children: Vec<ItemSummary>,
    /// Connectors at either end.
    pub connectors: Vec<LinkedConnector>,
    /// Diagrams the element appears on.
    pub diagrams: Vec<ItemSummary>,
    /// Child diagrams.
    pub child_diagrams: Vec<ItemSummary>,
    /// States and transitions of a timing diagram lifeline (a `TimeLine`).
    pub timeline: Option<crate::TimelineSpec>,
    /// Creation time as stored.
    pub created: String,
    /// Modification time as stored.
    pub modified: String,
}

/// One end of a connector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EndDetails {
    /// The element.
    pub element: ItemSummary,
    /// Role name.
    pub role: String,
    /// Multiplicity.
    pub multiplicity: String,
    /// Aggregation kind.
    pub aggregation: Aggregation,
    /// Navigability.
    pub navigability: Navigability,
    /// Access.
    pub access: String,
    /// Owned by the opposite classifier.
    pub owned: bool,
    /// Target scope (`instance` or `classifier`).
    pub scope: String,
    /// End stereotypes.
    pub stereotypes: Vec<String>,
    /// End tagged values.
    pub tags: Vec<TagDetails>,
}

/// Everything about a connector (FR-MCP-024).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConnectorDetails {
    /// GUID.
    pub guid: Guid,
    /// Type.
    #[serde(rename = "type")]
    pub connector_type: String,
    /// Subtype.
    pub subtype: String,
    /// Name.
    pub name: String,
    /// Stereotypes.
    pub stereotypes: Vec<String>,
    /// Direction.
    pub direction: String,
    /// Guard.
    pub guard: String,
    /// Notes.
    pub notes: String,
    /// Source end.
    pub source: EndDetails,
    /// Target end.
    pub target: EndDetails,
    /// Constraints.
    pub constraints: Vec<ConstraintDetails>,
    /// Tagged values.
    pub tags: Vec<TagDetails>,
}

/// An element placed on a diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ObjectDetails {
    /// The element.
    pub element: ItemSummary,
    /// Left edge.
    pub x: i64,
    /// Top edge (y-down).
    pub y: i64,
    /// Width.
    pub width: i64,
    /// Height.
    pub height: i64,
    /// Z-order, 1 in front.
    pub z_order: i64,
    /// GUID of the owning element, when nested.
    pub parent: Option<Guid>,
    /// Appearance overrides.
    pub appearance: Appearance,
}

/// A connector shown on a diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkDetails {
    /// Connector GUID.
    pub connector: Guid,
    /// Connector type.
    #[serde(rename = "type")]
    pub connector_type: String,
    /// Source element GUID.
    pub source: Guid,
    /// Target element GUID.
    pub target: Guid,
    /// Line style number (1 direct ... 9 orthogonal rounded).
    pub line_style: Option<i64>,
    /// Bend points, y-down.
    pub waypoints: Vec<DiagramPoint>,
    /// Hidden on this diagram.
    pub hidden: bool,
}

/// Everything about a diagram (FR-MCP-025).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiagramDetails {
    /// Summary.
    #[serde(flatten)]
    pub summary: ItemSummary,
    /// Extended type `Technology::Type`.
    pub extended_type: Option<String>,
    /// Notes.
    pub notes: String,
    /// Owning element of a child diagram.
    pub parent: Option<ItemSummary>,
    /// Zoom percent.
    pub scale: i64,
    /// Orientation.
    pub orientation: String,
    /// Placed elements, back to front.
    pub objects: Vec<ObjectDetails>,
    /// Shown connectors.
    pub links: Vec<LinkDetails>,
    /// Messages bound to the diagram (sequence, communication and timing
    /// diagrams), in order.
    pub messages: Vec<MessageDetails>,
}

/// A Message bound to a diagram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MessageDetails {
    /// Connector GUID.
    pub connector: Guid,
    /// Name.
    pub name: String,
    /// `synchronous`, `asynchronous`, `reply`, `create` or `delete`.
    pub kind: String,
    /// Sender element GUID.
    pub source: Guid,
    /// Receiver element GUID.
    pub target: Guid,
    /// Vertical position on a sequence diagram.
    pub y: Option<i64>,
}

/// A diagram without its contents (see [`Queries::diagram_overview`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiagramOverview {
    /// Summary.
    pub summary: ItemSummary,
    /// Notes.
    pub notes: String,
    /// Placed elements.
    pub elements: usize,
    /// Shown connectors.
    pub connectors: usize,
}

/// Direction filter for relationship queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Traverse {
    /// Follow connectors from source to target.
    Outgoing,
    /// Follow connectors from target to source.
    Incoming,
    /// Follow both ways.
    #[default]
    Both,
}

/// An element reached by a relationship query (FR-MCP-028).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RelatedElement {
    /// The element.
    pub element: ItemSummary,
    /// Number of hops from the start.
    pub depth: usize,
    /// The connector of the last hop.
    pub via: Guid,
    /// Its type.
    pub via_type: String,
    /// `outgoing` or `incoming`, seen from the previous element.
    pub direction: &'static str,
}

/// What a reference resolved to, with its details.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Details {
    /// A package with its direct contents.
    Package(TreeNode),
    /// An element.
    Element(Box<ElementDetails>),
    /// A connector.
    Connector(Box<ConnectorDetails>),
    /// A diagram.
    Diagram(Box<DiagramDetails>),
}

/// Queries over one model.
pub struct Queries<'a> {
    model: &'a dyn ModelRead,
    repo: Option<&'a dyn Repository>,
    notation: &'a NotationRegistry,
}

impl<'a> Queries<'a> {
    pub(crate) fn new(repo: &'a dyn Repository, notation: &'a NotationRegistry) -> Self {
        Self {
            model: repo,
            repo: Some(repo),
            notation,
        }
    }

    /// Queries over a model that is not a whole repository, such as the
    /// state inside an open [`crate::Transaction`]. [`Self::project_info`]
    /// needs the repository and fails there.
    pub fn over(model: &'a dyn ModelRead, notation: &'a NotationRegistry) -> Self {
        Self {
            model,
            repo: None,
            notation,
        }
    }

    /// The model the queries read.
    pub fn model(&self) -> &'a dyn ModelRead {
        self.model
    }

    /// The notation the queries describe the model with.
    pub fn notation(&self) -> &'a NotationRegistry {
        self.notation
    }

    /// A resolver of references over the model.
    pub fn resolver(&self) -> Resolver<'a> {
        Resolver::new(self.model(), None)
    }

    fn package_summary(&self, p: &Package) -> AppResult<ItemSummary> {
        let stereotype = match p.element {
            Some(twin) => self.model().element(twin)?.stereotype,
            None => String::new(),
        };
        Ok(ItemSummary {
            guid: p.guid.clone(),
            name: p.name.clone(),
            item_type: "Package".to_owned(),
            stereotype,
            path: self.resolver().package_path(p.id)?,
        })
    }

    fn element_summary(&self, e: &Element) -> AppResult<ItemSummary> {
        Ok(ItemSummary {
            guid: e.guid.clone(),
            name: e.name.clone(),
            item_type: e.element_type.to_string(),
            stereotype: e.stereotype.clone(),
            path: self.resolver().element_path(e)?,
        })
    }

    fn element_summary_by_id(&self, id: ElementId) -> AppResult<ItemSummary> {
        self.element_summary(&self.model().element(id)?)
    }

    fn diagram_summary(&self, d: &Diagram) -> AppResult<ItemSummary> {
        let owner = match d.parent {
            Some(parent) => self
                .resolver()
                .element_path(&self.model().element(parent)?)?,
            None => self.resolver().package_path(d.package)?,
        };
        Ok(ItemSummary {
            guid: d.guid.clone(),
            name: d.name.clone(),
            item_type: d.diagram_type.to_string(),
            stereotype: d.stereotype.clone(),
            path: format!("{owner}/{}", d.name),
        })
    }

    fn tags(&self, owner: &TagOwner) -> AppResult<Vec<TagDetails>> {
        Ok(self
            .model()
            .tagged_values(owner)?
            .into_iter()
            .map(|t| TagDetails {
                value: t.text().to_owned(),
                name: t.name,
            })
            .collect())
    }

    fn constraints(&self, owner: ConstraintOwner) -> AppResult<Vec<ConstraintDetails>> {
        Ok(self
            .model()
            .constraints(owner)?
            .into_iter()
            .map(|c| ConstraintDetails {
                name: c.name,
                kind: c.kind,
                notes: c.notes,
            })
            .collect())
    }

    fn stereotypes(&self, owner: StereotypeOwner) -> AppResult<Vec<String>> {
        Ok(self
            .model()
            .stereotypes(owner)?
            .iter()
            .map(|s| s.display_name().to_owned())
            .collect())
    }

    /// Project information (FR-MCP-020).
    ///
    /// # Errors
    ///
    /// Fails when the repository cannot be read.
    pub fn project_info(&self) -> AppResult<ProjectInfo> {
        let repo = self.repo.ok_or_else(|| {
            AppError::Invalid("project information is not available inside a transaction".into())
        })?;
        let roots = self.model().root_packages()?;
        let path = repo.location().to_path_buf();
        Ok(ProjectInfo {
            format: path
                .extension()
                .map_or_else(String::new, |e| e.to_string_lossy().to_ascii_lowercase()),
            path,
            read_only: repo.is_read_only(),
            name: roots.first().map_or_else(String::new, |r| r.name.clone()),
            roots: roots
                .iter()
                .map(|p| self.package_summary(p))
                .collect::<AppResult<_>>()?,
            stats: self.model().stats()?,
            backup: repo.backup_path().map(std::path::Path::to_path_buf),
        })
    }

    fn element_node(&self, e: &Element, depth: usize) -> AppResult<TreeNode> {
        let children = self.model().child_elements(e.id)?;
        let diagrams = self.model().element_diagrams(e.id)?;
        let mut nodes = Vec::new();
        if depth > 0 {
            for d in &diagrams {
                nodes.push(Self::diagram_node(d));
            }
            for c in &children {
                nodes.push(self.element_node(c, depth - 1)?);
            }
        }
        Ok(TreeNode {
            kind: "element",
            guid: e.guid.clone(),
            name: e.name.clone(),
            item_type: e.element_type.to_string(),
            stereotype: e.stereotype.clone(),
            child_count: children.len() + diagrams.len(),
            children: nodes,
        })
    }

    fn diagram_node(d: &Diagram) -> TreeNode {
        TreeNode {
            kind: "diagram",
            guid: d.guid.clone(),
            name: d.name.clone(),
            item_type: d.diagram_type.to_string(),
            stereotype: d.stereotype.clone(),
            child_count: 0,
            children: Vec::new(),
        }
    }

    fn package_node(&self, p: &Package, depth: usize) -> AppResult<TreeNode> {
        let packages = self.model().child_packages(p.id)?;
        let diagrams = self.model().package_diagrams(p.id)?;
        let elements = self.model().package_elements(p.id)?;
        let mut nodes = Vec::new();
        if depth > 0 {
            for child in &packages {
                nodes.push(self.package_node(child, depth - 1)?);
            }
            for d in &diagrams {
                nodes.push(Self::diagram_node(d));
            }
            for e in &elements {
                nodes.push(self.element_node(e, depth - 1)?);
            }
        }
        let summary = self.package_summary(p)?;
        Ok(TreeNode {
            kind: "package",
            guid: summary.guid,
            name: summary.name,
            item_type: summary.item_type,
            stereotype: summary.stereotype,
            child_count: packages.len() + diagrams.len() + elements.len(),
            children: nodes,
        })
    }

    /// The package tree below `start` (all roots when `None`) to `depth`
    /// levels (FR-MCP-022, FR-REPO-207 order: packages, diagrams, elements).
    ///
    /// # Errors
    ///
    /// Fails when `start` does not resolve to a package.
    pub fn package_tree(&self, start: Option<&Ref>, depth: usize) -> AppResult<Vec<TreeNode>> {
        match start {
            None => self
                .model()
                .root_packages()?
                .iter()
                .map(|p| self.package_node(p, depth))
                .collect(),
            Some(r) => match self.resolver().owner(r)? {
                crate::refs::Owner::Package(p) => Ok(vec![self.package_node(&p, depth)?]),
                crate::refs::Owner::Element(e) => Ok(vec![self.element_node(&e, depth)?]),
            },
        }
    }

    /// Everything about an element (FR-MCP-023).
    ///
    /// # Errors
    ///
    /// Fails when the reference is not an element.
    pub fn element(&self, r: &Ref) -> AppResult<ElementDetails> {
        let e = self.resolver().element(r)?;
        self.element_details(&e)
    }

    #[expect(clippy::too_many_lines, reason = "one field per element property")]
    fn element_details(&self, e: &Element) -> AppResult<ElementDetails> {
        let m = self.model();
        let attributes = m
            .attributes(e.id)?
            .into_iter()
            .map(|a| {
                Ok(AttributeDetails {
                    multiplicity: if a.lower_bound == a.upper_bound {
                        a.lower_bound.clone()
                    } else {
                        format!("{}..{}", a.lower_bound, a.upper_bound)
                    },
                    stereotypes: self.stereotypes(StereotypeOwner::Attribute(a.id))?,
                    tags: self.tags(&TagOwner::Attribute(a.id))?,
                    constraints: self.constraints(ConstraintOwner::Attribute(a.id))?,
                    is_literal: a.is_literal(),
                    guid: a.guid,
                    name: a.name,
                    type_name: a.type_name,
                    scope: a.scope,
                    default: a.default,
                    is_static: a.is_static,
                    notes: a.notes,
                })
            })
            .collect::<AppResult<_>>()?;
        let operations = m
            .operations(e.id)?
            .into_iter()
            .map(|o| {
                Ok(OperationDetails {
                    parameters: m
                        .parameters(o.id)?
                        .into_iter()
                        .map(|p| ParameterDetails {
                            guid: p.guid,
                            name: p.name,
                            type_name: p.type_name,
                            kind: p.kind.to_string(),
                            default: p.default,
                        })
                        .collect(),
                    stereotypes: self.stereotypes(StereotypeOwner::Operation(o.id))?,
                    tags: self.tags(&TagOwner::Operation(o.id))?,
                    guid: o.guid,
                    name: o.name,
                    return_type: o.return_type,
                    scope: o.scope,
                    is_static: o.is_static,
                    is_abstract: o.is_abstract,
                    notes: o.notes,
                })
            })
            .collect::<AppResult<_>>()?;
        let connectors = m
            .element_connectors(e.id)?
            .into_iter()
            .map(|c| {
                let source = c.source.element == e.id;
                let other = if source {
                    c.target.element
                } else {
                    c.source.element
                };
                Ok(LinkedConnector {
                    guid: c.guid,
                    connector_type: c.connector_type.to_string(),
                    name: c.name,
                    role: if source { "source" } else { "target" },
                    other: self.element_summary_by_id(other)?,
                })
            })
            .collect::<AppResult<_>>()?;
        let diagrams = m
            .diagrams_showing(e.id)?
            .into_iter()
            .map(|d| self.diagram_summary(&m.diagram(d)?))
            .collect::<AppResult<_>>()?;
        let child_diagrams = m
            .element_diagrams(e.id)?
            .iter()
            .map(|d| self.diagram_summary(d))
            .collect::<AppResult<_>>()?;
        Ok(ElementDetails {
            summary: self.element_summary(e)?,
            stereotypes: self.stereotypes(StereotypeOwner::Element(e.id))?,
            alias: e.alias.clone(),
            notes: e.notes.clone(),
            status: e.status.clone(),
            version: e.version.clone(),
            phase: e.phase.clone(),
            author: e.author.clone(),
            scope: e.scope.clone(),
            keywords: e.keywords.clone(),
            is_abstract: e.is_abstract,
            is_leaf: e.is_leaf,
            is_root: e.is_root,
            is_active: e.is_active,
            multiplicity: e.multiplicity.clone(),
            package: self.package_summary(&m.package(e.package)?)?,
            parent: e
                .parent
                .map(|p| self.element_summary_by_id(p))
                .transpose()?,
            classifier: e
                .classifier
                .map(|c| self.element_summary_by_id(c))
                .transpose()
                .ok()
                .flatten(),
            attributes,
            operations,
            tags: self.tags(&TagOwner::Element(e.id))?,
            constraints: self.constraints(ConstraintOwner::Element(e.id))?,
            children: m
                .child_elements(e.id)?
                .iter()
                .map(|c| self.element_summary(c))
                .collect::<AppResult<_>>()?,
            connectors,
            diagrams,
            child_diagrams,
            timeline: self.timeline(e)?,
            created: e.created.clone(),
            modified: e.modified.clone(),
        })
    }

    /// The stored states and transitions of a timing diagram lifeline.
    fn timeline(&self, e: &Element) -> AppResult<Option<crate::TimelineSpec>> {
        if !crate::timing::is_timeline(e) {
            return Ok(None);
        }
        let stored = crate::timing::timeline(self.model(), e)?;
        Ok(Some(crate::TimelineSpec {
            states: stored.states,
            transitions: stored
                .transitions
                .into_iter()
                .map(|t| crate::TransitionSpec {
                    time: t.time,
                    state: t.state,
                    event: t.event,
                    time_constraint: t.time_constraint,
                    duration_constraint: t.duration_constraint,
                })
                .collect(),
        }))
    }

    fn end(&self, c: &Connector, end: &ConnectorEnd, source: bool) -> AppResult<EndDetails> {
        let (stereo_owner, tag_owner) = if source {
            (
                StereotypeOwner::ConnectorSource(c.id),
                TagOwner::ConnectorSource(c.id),
            )
        } else {
            (
                StereotypeOwner::ConnectorTarget(c.id),
                TagOwner::ConnectorTarget(c.id),
            )
        };
        Ok(EndDetails {
            element: self.element_summary_by_id(end.element)?,
            role: end.role.clone(),
            multiplicity: end.multiplicity.clone(),
            aggregation: end.aggregation,
            navigability: end.navigability(),
            access: end.access.clone(),
            owned: end.owned(),
            scope: end.scope.clone(),
            stereotypes: self.stereotypes(stereo_owner)?,
            tags: self.tags(&tag_owner)?,
        })
    }

    /// Everything about a connector (FR-MCP-024).
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a connector.
    pub fn connector(&self, r: &Ref) -> AppResult<ConnectorDetails> {
        let c = self.resolver().connector(r)?;
        self.connector_details(&c)
    }

    fn connector_details(&self, c: &Connector) -> AppResult<ConnectorDetails> {
        Ok(ConnectorDetails {
            guid: c.guid.clone(),
            connector_type: c.connector_type.to_string(),
            subtype: c.subtype.clone(),
            name: c.name.clone(),
            stereotypes: self.stereotypes(StereotypeOwner::Connector(c.id))?,
            direction: c.direction.to_string(),
            guard: c.guard().to_owned(),
            notes: c.notes.clone(),
            source: self.end(c, &c.source, true)?,
            target: self.end(c, &c.target, false)?,
            constraints: self.constraints(ConstraintOwner::Connector(c.id))?,
            tags: self.tags(&TagOwner::Connector(c.id))?,
        })
    }

    /// A diagram with its objects and links (FR-MCP-025).
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a diagram.
    pub fn diagram(&self, r: &Ref) -> AppResult<DiagramDetails> {
        let d = self.resolver().diagram(r)?;
        self.diagram_details(&d)
    }

    fn diagram_details(&self, d: &Diagram) -> AppResult<DiagramDetails> {
        let m = self.model();
        let objects = m
            .diagram_objects(d.id)?
            .into_iter()
            .map(|o| {
                let e = m.element(o.element)?;
                let parent = e.parent.map(|p| m.element(p).map(|p| p.guid)).transpose()?;
                Ok(ObjectDetails {
                    element: self.element_summary(&e)?,
                    x: o.rect.left,
                    y: o.rect.top,
                    width: o.rect.width(),
                    height: o.rect.height(),
                    z_order: o.z_order,
                    parent,
                    appearance: o.style.appearance(),
                })
            })
            .collect::<AppResult<_>>()?;
        // A communication Message has a link of its own; it is listed with
        // the Messages.
        let links = m
            .diagram_links(d.id)?
            .into_iter()
            .map(|l| Ok((m.connector(l.connector)?, l)))
            .filter(|r: &AppResult<(Connector, DiagramLink)>| {
                r.as_ref()
                    .map_or(true, |(c, _)| !crate::is_message_type(&c.connector_type))
            })
            .map(|r| {
                let (c, l) = r?;
                Ok(LinkDetails {
                    connector: c.guid,
                    connector_type: c.connector_type.to_string(),
                    source: m.element(c.source.element)?.guid,
                    target: m.element(c.target.element)?.guid,
                    line_style: crate::exec::stored_line_style(&l)
                        .map(oa_model::codec::LineStyle::code),
                    waypoints: l.path.waypoints().unwrap_or_default(),
                    hidden: l.hidden,
                })
            })
            .collect::<AppResult<_>>()?;
        let mut bound: Vec<Connector> = Vec::new();
        let mut seen = HashSet::new();
        for o in m.diagram_objects(d.id)? {
            for c in m.element_connectors(o.element)? {
                if c.diagram == Some(d.id)
                    && crate::is_message_type(&c.connector_type)
                    && seen.insert(c.id)
                {
                    bound.push(c);
                }
            }
        }
        bound.sort_by_key(|c| (c.sequence, c.id.0));
        // On a sequence diagram, where Enterprise Architect draws each
        // Message (`crate::exec::drawn_ys`).
        let drawn: HashMap<oa_model::ConnectorId, i64> = if d.diagram_type.as_str() == "Sequence" {
            let ys = crate::exec::drawn_ys(&bound, crate::exec::top_margin(d));
            bound.iter().map(|c| c.id).zip(ys).collect()
        } else {
            HashMap::new()
        };
        let messages = bound
            .iter()
            .map(|c| {
                let kind = match crate::exec::message_kind(c) {
                    crate::MessageKind::Synchronous => "synchronous",
                    crate::MessageKind::Asynchronous => "asynchronous",
                    crate::MessageKind::Reply => "reply",
                    crate::MessageKind::Create => "create",
                    crate::MessageKind::Delete => "delete",
                };
                Ok(MessageDetails {
                    connector: c.guid.clone(),
                    name: c.name.clone(),
                    kind: kind.to_owned(),
                    source: m.element(c.source.element)?.guid,
                    target: m.element(c.target.element)?.guid,
                    y: drawn
                        .get(&c.id)
                        .copied()
                        .or_else(|| (c.start_point.1 != 0).then_some(-c.start_point.1)),
                })
            })
            .collect::<AppResult<_>>()?;
        Ok(DiagramDetails {
            summary: self.diagram_summary(d)?,
            extended_type: d.extended_type().map(str::to_owned),
            notes: d.notes.clone(),
            parent: d
                .parent
                .map(|p| self.element_summary_by_id(p))
                .transpose()?,
            scale: d.scale,
            orientation: d.orientation.clone(),
            objects,
            links,
            messages,
        })
    }

    /// A diagram projected into the renderer's scene: placed elements with
    /// their formatted compartments and appearance, shown connectors with
    /// labels, bend points and attach points, and the diagram options
    /// (D-05, D-07).
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a diagram or the model cannot be
    /// read.
    pub fn diagram_scene(&self, r: &Ref) -> AppResult<DiagramProjection> {
        let d = self.resolver().diagram(r)?;
        Projector::new(self.model(), self.notation).project(&d)
    }

    /// A diagram's summary, notes and how many elements and shown
    /// connectors it has, without reading them (the Inspector's view of a
    /// diagram, which [`Queries::diagram`] would make cost a read of every
    /// placed element).
    ///
    /// # Errors
    ///
    /// Fails when the reference is not a diagram or the model cannot be
    /// read.
    pub fn diagram_overview(&self, r: &Ref) -> AppResult<DiagramOverview> {
        let d = self.resolver().diagram(r)?;
        let m = self.model();
        Ok(DiagramOverview {
            summary: self.diagram_summary(&d)?,
            notes: d.notes.clone(),
            elements: m.diagram_objects(d.id)?.len(),
            connectors: m
                .diagram_links(d.id)?
                .iter()
                .filter(|l| !l.hidden)
                .map(|l| m.connector(l.connector))
                .collect::<Result<Vec<_>, _>>()?
                .iter()
                .filter(|c| !crate::is_message_type(&c.connector_type))
                .count(),
        })
    }

    /// The projection of a diagram after `changes`, given its projection
    /// `previous` from before them: only the moved, sized or restyled
    /// placements and links are projected again when that is all that
    /// changed, otherwise the whole diagram. The result always equals
    /// [`Queries::diagram_scene`].
    ///
    /// # Errors
    ///
    /// Fails like [`Queries::diagram_scene`].
    pub fn diagram_scene_after(
        &self,
        r: &Ref,
        previous: &DiagramProjection,
        changes: &[oa_repo::ModelChange],
    ) -> AppResult<DiagramProjection> {
        let d = self.resolver().diagram(r)?;
        let projector = Projector::new(self.model(), self.notation);
        match projector.update(&d, previous, changes)? {
            Some(projection) => Ok(projection),
            None => projector.project(&d),
        }
    }

    /// Every diagram of the model in package tree order, each with its
    /// browser path.
    ///
    /// # Errors
    ///
    /// Fails when the repository cannot be read.
    pub fn diagrams(&self) -> AppResult<Vec<ItemSummary>> {
        let m = self.model();
        let mut out = Vec::new();
        let mut stack: Vec<PackageId> = m.root_packages()?.iter().rev().map(|p| p.id).collect();
        while let Some(id) = stack.pop() {
            for d in m.package_diagrams(id)? {
                out.push(self.diagram_summary(&d)?);
            }
            // Child diagrams of elements (an activity graph under an
            // Activity, a scenario under a Use Case), at any nesting depth.
            let mut elements: Vec<Element> = m
                .package_elements(id)?
                .into_iter()
                .filter(|e| e.parent.is_none())
                .rev()
                .collect();
            while let Some(e) = elements.pop() {
                for d in m.element_diagrams(e.id)? {
                    out.push(self.diagram_summary(&d)?);
                }
                elements.extend(m.child_elements(e.id)?.into_iter().rev());
            }
            let children = m.child_packages(id)?;
            stack.extend(children.iter().rev().map(|p| p.id));
        }
        Ok(out)
    }

    /// Details of whatever a reference names: package, element, connector
    /// or diagram.
    ///
    /// # Errors
    ///
    /// Fails when nothing matches or the item is a feature.
    pub fn details(&self, r: &Ref) -> AppResult<Details> {
        match self.resolver().item(r)? {
            Item::Package(p) => Ok(Details::Package(self.package_node(&p, 1)?)),
            Item::Element(e) => match e.twin_package() {
                Some(p) => Ok(Details::Package(
                    self.package_node(&self.model().package(p)?, 1)?,
                )),
                None => Ok(Details::Element(Box::new(self.element_details(&e)?))),
            },
            Item::Connector(c) => Ok(Details::Connector(Box::new(self.connector_details(&c)?))),
            Item::Diagram(d) => Ok(Details::Diagram(Box::new(self.diagram_details(&d)?))),
            other => Err(AppError::invalid(format!(
                "{r} is a {}; show its owner instead",
                other.kind_name()
            ))),
        }
    }

    /// Text search with filters (FR-MCP-026).
    ///
    /// # Errors
    ///
    /// Fails when the repository cannot be read.
    pub fn search(&self, query: &SearchQuery) -> AppResult<Vec<SearchHit>> {
        Ok(self.model().search(query)?)
    }

    /// Elements reachable from `start` within `hops` connector hops
    /// (1 to 5), optionally only through the given connector types
    /// (FR-MCP-028).
    ///
    /// # Errors
    ///
    /// Fails when `start` is not an element or `hops` is out of range.
    pub fn relationships(
        &self,
        start: &Ref,
        hops: usize,
        types: &[ConnectorType],
        traverse: Traverse,
    ) -> AppResult<Vec<RelatedElement>> {
        if !(1..=5).contains(&hops) {
            return Err(AppError::invalid("hops must be between 1 and 5"));
        }
        let start = self.resolver().element(start)?;
        let mut seen: HashSet<ElementId> = HashSet::from([start.id]);
        let mut queue = VecDeque::from([(start.id, 0_usize)]);
        let mut out = Vec::new();
        let wanted: BTreeSet<&ConnectorType> = types.iter().collect();
        while let Some((at, depth)) = queue.pop_front() {
            if depth == hops {
                continue;
            }
            for c in self.model().element_connectors(at)? {
                if !wanted.is_empty() && !wanted.contains(&c.connector_type) {
                    continue;
                }
                let (next, direction) = if c.source.element == at {
                    (c.target.element, "outgoing")
                } else {
                    (c.source.element, "incoming")
                };
                let allowed = match traverse {
                    Traverse::Both => true,
                    Traverse::Outgoing => direction == "outgoing",
                    Traverse::Incoming => direction == "incoming",
                };
                if !allowed || !seen.insert(next) {
                    continue;
                }
                out.push(RelatedElement {
                    element: self.element_summary_by_id(next)?,
                    depth: depth + 1,
                    via: c.guid.clone(),
                    via_type: c.connector_type.to_string(),
                    direction,
                });
                queue.push_back((next, depth + 1));
            }
        }
        Ok(out)
    }

    /// The GUID of a package by id, for front ends holding ids.
    ///
    /// # Errors
    ///
    /// Fails when the package does not exist.
    pub fn package_guid(&self, id: PackageId) -> AppResult<Guid> {
        Ok(self.model().package(id)?.guid)
    }
}
