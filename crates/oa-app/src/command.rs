//! The typed command set (decision D-04, SRS 12.3 and 12.4).
//!
//! Commands are plain data: front ends build them (the MCP server from JSON,
//! hence the serde derives) and a [`crate::Session`] executes them. Items are
//! addressed with [`Ref`]; commands that create an item accept a local alias
//! (`"as"`) by which later commands of the same batch can refer to it.

use serde::{Deserialize, Serialize};

use oa_layout::{CycleRemoval, Layering, LayoutDirection};
use oa_model::codec::{Appearance, DiagramPoint, LineStyle};
use oa_model::{Aggregation, ConnectorType, DiagramType, Direction, ElementType, Navigability};

use crate::edit::{Arrangement, DiagramOptionsPatch, LinkAppearance, ZOrder};
use crate::refs::Ref;

/// One end of a connector, for commands that address connector ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    /// The source (client) end.
    Source,
    /// The target (supplier) end.
    Target,
}

/// A tagged value to set when creating an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagSpec {
    /// Tag name.
    pub name: String,
    /// Tag value.
    pub value: String,
}

/// An attribute to create.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AttributeSpec {
    /// Name.
    pub name: String,
    /// Type name (default `int` per FR-UML-289 when empty and not a literal).
    #[serde(rename = "type")]
    pub type_name: String,
    /// Classifying element of the type.
    pub classifier: Option<Ref>,
    /// Scope; default `Private`.
    pub scope: Option<String>,
    /// Stereotypes, first one stored in the stereotype column.
    pub stereotypes: Vec<String>,
    /// Initial value.
    pub default: String,
    /// Static flag.
    pub is_static: bool,
    /// Enumeration literal flag.
    pub is_literal: bool,
    /// Multiplicity as `lower..upper` or a single bound.
    pub multiplicity: Option<String>,
    /// Notes.
    pub notes: String,
    /// Local alias.
    #[serde(rename = "as")]
    pub local: Option<String>,
}

/// A parameter to create.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParameterSpec {
    /// Name.
    pub name: String,
    /// Type name.
    #[serde(rename = "type")]
    pub type_name: String,
    /// Direction: `in` (default), `out`, `inout`, `return`.
    pub kind: Option<String>,
    /// Default value.
    pub default: String,
    /// Notes.
    pub notes: String,
}

/// An operation to create.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OperationSpec {
    /// Name.
    pub name: String,
    /// Return type; default `void`.
    pub return_type: Option<String>,
    /// Scope; default `Public`.
    pub scope: Option<String>,
    /// Parameters in order.
    pub parameters: Vec<ParameterSpec>,
    /// Static flag.
    pub is_static: bool,
    /// Abstract flag.
    pub is_abstract: bool,
    /// Stereotypes.
    pub stereotypes: Vec<String>,
    /// Notes.
    pub notes: String,
    /// Local alias.
    #[serde(rename = "as")]
    pub local: Option<String>,
}

/// An element to create (FR-MCP-041).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElementSpec {
    /// Element type.
    #[serde(rename = "type")]
    pub element_type: ElementType,
    /// Name.
    pub name: String,
    /// Alias property.
    #[serde(default)]
    pub alias: String,
    /// Notes.
    #[serde(default)]
    pub notes: String,
    /// Stereotypes.
    #[serde(default)]
    pub stereotypes: Vec<String>,
    /// Status; default `Proposed`.
    #[serde(default)]
    pub status: Option<String>,
    /// Scope; default `Public`.
    #[serde(default)]
    pub scope: Option<String>,
    /// Abstract flag.
    #[serde(default)]
    pub is_abstract: bool,
    /// Attributes.
    #[serde(default)]
    pub attributes: Vec<AttributeSpec>,
    /// Operations.
    #[serde(default)]
    pub operations: Vec<OperationSpec>,
    /// Tagged values.
    #[serde(default)]
    pub tags: Vec<TagSpec>,
    /// Stored subtype (`t_object.NType`): the kind of a pseudostate, the
    /// operator of a Combined Fragment, the orientation of a Partition.
    #[serde(default)]
    pub subtype: Option<i64>,
    /// Classifier of an instance (an Object's or Lifeline's class, a call
    /// behaviour Action's Activity).
    #[serde(default)]
    pub classifier: Option<Ref>,
    /// Partitions: Combined Fragment operands (their guards), State
    /// regions, Loop and Conditional node partitions.
    #[serde(default)]
    pub partitions: Vec<PartitionSpec>,
    /// States and transitions of a timing diagram lifeline (a `TimeLine`).
    #[serde(default)]
    pub timeline: Option<TimelineSpec>,
}

/// The states and transitions of a timing diagram State or Value Lifeline
/// (FR-UML-233 to FR-UML-236).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TimelineSpec {
    /// States (or values of a Value Lifeline), top to bottom.
    pub states: Vec<String>,
    /// Changes of state.
    pub transitions: Vec<TransitionSpec>,
}

/// A change of state of a timing diagram lifeline.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TransitionSpec {
    /// When it happens, in the diagram's time units.
    pub time: f64,
    /// The state (or value) it changes to.
    pub state: String,
    /// The event that causes it.
    pub event: String,
    /// Time constraint, `t..t+3`; stored without braces, drawn in them.
    pub time_constraint: String,
    /// Duration constraint on the state entered, `d..d*3`; stored without
    /// braces, drawn in them.
    pub duration_constraint: String,
}

/// A partition of an element: a Combined Fragment operand, a State region.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PartitionSpec {
    /// Name: the operand guard (without brackets) or region name.
    pub name: String,
    /// Extent in pixels across the dividing direction; chosen by the
    /// layout when absent.
    pub size: Option<i64>,
}

impl ElementSpec {
    /// A spec with only type and name.
    pub fn new(element_type: ElementType, name: impl Into<String>) -> Self {
        Self {
            element_type,
            name: name.into(),
            alias: String::new(),
            notes: String::new(),
            stereotypes: Vec::new(),
            status: None,
            scope: None,
            is_abstract: false,
            attributes: Vec::new(),
            operations: Vec::new(),
            tags: Vec::new(),
            subtype: None,
            classifier: None,
            partitions: Vec::new(),
            timeline: None,
        }
    }
}

/// Role properties of a connector end.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EndSpec {
    /// Role name.
    pub role: Option<String>,
    /// Multiplicity.
    pub multiplicity: Option<String>,
    /// Aggregation kind at this end.
    pub aggregation: Option<Aggregation>,
    /// Navigability.
    pub navigability: Option<Navigability>,
    /// Access (`Public`, ...).
    pub access: Option<String>,
    /// Owned by the opposite classifier.
    pub owned: Option<bool>,
    /// Ordered.
    pub ordered: Option<bool>,
    /// Role notes.
    pub notes: Option<String>,
}

/// Partial update of an element; absent fields keep their value (FR-MCP-042).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ElementPatch {
    /// Name.
    pub name: Option<String>,
    /// Alias.
    pub alias: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// Status.
    pub status: Option<String>,
    /// Version.
    pub version: Option<String>,
    /// Phase.
    pub phase: Option<String>,
    /// Author.
    pub author: Option<String>,
    /// Scope.
    pub scope: Option<String>,
    /// Keywords.
    pub keywords: Option<String>,
    /// Multiplicity.
    pub multiplicity: Option<String>,
    /// Complexity.
    pub complexity: Option<String>,
    /// Abstract flag.
    pub is_abstract: Option<bool>,
    /// Leaf flag.
    pub is_leaf: Option<bool>,
    /// Root flag.
    pub is_root: Option<bool>,
    /// Active flag.
    pub is_active: Option<bool>,
    /// Specification flag.
    pub is_spec: Option<bool>,
    /// Classifier of an instance; an empty path clears it.
    pub classifier: Option<Ref>,
}

/// Partial update of a package.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PackagePatch {
    /// Name.
    pub name: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// Version.
    pub version: Option<String>,
}

/// Partial update of an attribute (FR-MCP-043).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AttributePatch {
    /// Name.
    pub name: Option<String>,
    /// Type name.
    #[serde(rename = "type")]
    pub type_name: Option<String>,
    /// Scope.
    pub scope: Option<String>,
    /// Initial value.
    pub default: Option<String>,
    /// Static flag.
    pub is_static: Option<bool>,
    /// Constant flag.
    pub is_const: Option<bool>,
    /// Derived flag.
    pub is_derived: Option<bool>,
    /// Enumeration literal flag.
    pub is_literal: Option<bool>,
    /// Multiplicity `lower..upper`.
    pub multiplicity: Option<String>,
    /// Containment.
    pub containment: Option<String>,
    /// Notes.
    pub notes: Option<String>,
}

/// Partial update of an operation.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OperationPatch {
    /// Name.
    pub name: Option<String>,
    /// Return type.
    pub return_type: Option<String>,
    /// Scope.
    pub scope: Option<String>,
    /// Concurrency.
    pub concurrency: Option<String>,
    /// Static flag.
    pub is_static: Option<bool>,
    /// Abstract flag.
    pub is_abstract: Option<bool>,
    /// Query flag.
    pub is_query: Option<bool>,
    /// Notes.
    pub notes: Option<String>,
}

/// Partial update of a parameter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ParameterPatch {
    /// Name.
    pub name: Option<String>,
    /// Type name.
    #[serde(rename = "type")]
    pub type_name: Option<String>,
    /// Direction.
    pub kind: Option<String>,
    /// Default value.
    pub default: Option<String>,
    /// Notes.
    pub notes: Option<String>,
}

/// Partial update of a connector (FR-MCP-044).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConnectorPatch {
    /// Name.
    pub name: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// Direction.
    pub direction: Option<Direction>,
    /// Guard (flows and transitions).
    pub guard: Option<String>,
    /// Source end properties.
    pub source: Option<EndSpec>,
    /// Target end properties.
    pub target: Option<EndSpec>,
}

/// Partial update of a diagram.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiagramPatch {
    /// Name.
    pub name: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// Zoom percent.
    pub scale: Option<i64>,
    /// `P` or `L`.
    pub orientation: Option<String>,
    /// Locked flag.
    pub locked: Option<bool>,
    /// Show the diagram details note.
    pub show_details: Option<bool>,
    /// Show the attribute compartments (`PDATA HideAtts`).
    pub show_attributes: Option<bool>,
    /// Show the operation compartments (`PDATA HideOps`).
    pub show_operations: Option<bool>,
    /// Show element stereotypes (`PDATA HideEStereo`).
    pub show_element_stereotypes: Option<bool>,
    /// Show feature stereotypes (`PDATA HideStereo`).
    pub show_feature_stereotypes: Option<bool>,
    /// Show the tagged values compartment (`PDATA ShowTags`).
    pub show_tags: Option<bool>,
    /// Show the constraints compartment (`PDATA ShowCons`).
    pub show_constraints: Option<bool>,
    /// Show element notes in a compartment (`StyleEx ShowNotes`).
    pub show_notes: Option<bool>,
    /// Show `(from Package)` on elements owned elsewhere (`ShowForeign`).
    pub show_foreign: Option<bool>,
    /// Show aliases instead of names (`PDATA UseAlias`).
    pub use_alias: Option<bool>,
    /// Operation parameter detail (`PDATA OpParams`): 0 none, 1 type only,
    /// 2 full, 3 name only.
    pub parameter_detail: Option<i64>,
    /// Hide every connector label (`StyleEx SuppConnectorLabels`).
    pub suppress_connector_labels: Option<bool>,
}

/// Options of an automatic layout (FR-DGM-638, FR-MCP-065); absent fields
/// take the defaults of the layered layout.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutSpec {
    /// The side hierarchy arrows point to; `up` by default, so general
    /// elements sit above their specializations.
    pub direction: Option<LayoutDirection>,
    /// Free space between layers in pixels (default 70).
    pub layer_spacing: Option<i64>,
    /// Free space between neighbours of one layer in pixels (default 50).
    pub column_spacing: Option<i64>,
    /// Crossing reduction sweeps (default 8).
    pub iterations: Option<usize>,
    /// Cycle removal method.
    pub cycle_removal: Option<CycleRemoval>,
    /// Layer assignment method.
    pub layering: Option<Layering>,
    /// Enlarge objects that are too small for their content (default on).
    pub fit_to_content: Option<bool>,
}

/// An element to place on a diagram (FR-MCP-062).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placement {
    /// The element.
    pub element: Ref,
    /// Left edge; chosen automatically when absent.
    #[serde(default)]
    pub x: Option<i64>,
    /// Top edge (y-down); chosen automatically when absent.
    #[serde(default)]
    pub y: Option<i64>,
    /// Width; the type's default size when absent.
    #[serde(default)]
    pub width: Option<i64>,
    /// Height; the type's default size when absent.
    #[serde(default)]
    pub height: Option<i64>,
    /// A placed element to put the new one inside (a System Boundary, a
    /// Partition, a Combined Fragment, a composite State or Class); the
    /// position is chosen within it, and the container grows to fit.
    #[serde(default)]
    pub inside: Option<Ref>,
    /// The operand (0 first) of a Combined Fragment named by `inside`.
    #[serde(default)]
    pub operand: Option<usize>,
    /// Sequence diagrams: the lifelines an Interaction Use or Continuation
    /// covers; it spans from the leftmost to the rightmost of them. When
    /// empty it covers every lifeline there is at its height.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub covers: Vec<Ref>,
}

impl Placement {
    /// A placement of `element` at a free position with its default size.
    pub const fn new(element: Ref) -> Self {
        Self {
            element,
            x: None,
            y: None,
            width: None,
            height: None,
            inside: None,
            operand: None,
            covers: Vec::new(),
        }
    }
}

/// What a sequence diagram Message does (FR-UML-181, FR-UML-186).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    /// A synchronous call: filled arrowhead, the receiver activates.
    #[default]
    Synchronous,
    /// An asynchronous call or signal: open arrowhead.
    Asynchronous,
    /// A reply (return) to an earlier call: dashed with an open arrowhead.
    Reply,
    /// Creates the target lifeline, whose head moves down to the message.
    Create,
    /// Destroys the target lifeline, which ends with a cross.
    Delete,
}

/// The diagram bound properties of a Message (FR-UML-181 to FR-UML-192).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MessageSpec {
    /// The sequence, communication or timing diagram the Message belongs
    /// to; the only one of those showing both ends when absent.
    pub diagram: Option<Ref>,
    /// What the Message does.
    pub kind: MessageKind,
    /// Arguments shown in brackets after the name.
    pub arguments: String,
    /// Return value (of a reply).
    pub return_value: String,
    /// A Combined Fragment of the diagram that contains the Message.
    pub fragment: Option<Ref>,
    /// The operand of `fragment` (0 first).
    pub operand: Option<usize>,
    /// Vertical position on a sequence diagram; below everything else
    /// when absent. The Messages below move down as far as it is below
    /// the Message before it, as in Enterprise Architect.
    pub y: Option<i64>,
    /// On a sequence diagram: the Message it goes in front of, taking its
    /// place; that Message and what follows move down to make room.
    pub before: Option<Ref>,
    /// On a sequence diagram: the Message it goes right after; what
    /// follows moves down to make room.
    pub after: Option<Ref>,
    /// On a timing diagram: when the message is sent.
    pub send_time: Option<f64>,
    /// On a timing diagram: when it is received; the send time when
    /// absent.
    pub receive_time: Option<f64>,
}

/// An element to paste onto a diagram (FR-DGM-389 to FR-DGM-391).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastedElement {
    /// The copied element.
    pub element: Ref,
    /// Left edge on the target diagram.
    pub x: i64,
    /// Top edge on the target diagram.
    pub y: i64,
    /// Name of the new element when pasting as new; the original name
    /// when absent.
    #[serde(default)]
    pub name: Option<String>,
    /// Local alias of the pasted element (the copy when pasting as new).
    #[serde(default, rename = "as")]
    pub local: Option<String>,
}

fn yes() -> bool {
    true
}

/// A model change. See the module documentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Command {
    /// Creates a model root node (FR-REPO-168).
    CreateRoot {
        /// Name.
        name: String,
        /// Local alias.
        #[serde(default, rename = "as")]
        local: Option<String>,
    },
    /// Creates a package under a package (FR-MCP-040).
    CreatePackage {
        /// Parent package.
        parent: Ref,
        /// Name.
        name: String,
        /// Notes.
        #[serde(default)]
        notes: String,
        /// Local alias.
        #[serde(default, rename = "as")]
        local: Option<String>,
    },
    /// Updates package properties.
    UpdatePackage {
        /// The package.
        package: Ref,
        /// Changes.
        #[serde(flatten)]
        patch: PackagePatch,
    },
    /// Moves a package under another package.
    MovePackage {
        /// The package.
        package: Ref,
        /// New parent.
        parent: Ref,
    },
    /// Deletes a package with its contents.
    DeletePackage {
        /// The package.
        package: Ref,
    },
    /// Creates an element in a package or nested in an element.
    CreateElement {
        /// Package or owning element.
        owner: Ref,
        /// What to create.
        #[serde(flatten)]
        spec: ElementSpec,
        /// Local alias.
        #[serde(default, rename = "as")]
        local: Option<String>,
    },
    /// Updates element properties.
    UpdateElement {
        /// The element.
        element: Ref,
        /// Changes.
        #[serde(flatten)]
        patch: ElementPatch,
    },
    /// Moves an element to another package or owning element.
    MoveElement {
        /// The element.
        element: Ref,
        /// New package or owning element.
        owner: Ref,
    },
    /// Sets an element's position among its siblings (FR-REPO-208).
    ReorderElement {
        /// The element.
        element: Ref,
        /// New position.
        position: i64,
    },
    /// Deletes an element with what it owns.
    DeleteElement {
        /// The element.
        element: Ref,
    },
    /// Changes an element's type.
    ChangeElementType {
        /// The element.
        element: Ref,
        /// New type.
        #[serde(rename = "type")]
        element_type: ElementType,
    },
    /// Adds an attribute.
    AddAttribute {
        /// Owning element.
        owner: Ref,
        /// The attribute.
        #[serde(flatten)]
        spec: AttributeSpec,
        /// Position; the end when absent.
        #[serde(default)]
        position: Option<i64>,
    },
    /// Updates an attribute.
    UpdateAttribute {
        /// The attribute.
        attribute: Ref,
        /// Changes.
        #[serde(flatten)]
        patch: AttributePatch,
    },
    /// Adds an operation.
    AddOperation {
        /// Owning element.
        owner: Ref,
        /// The operation.
        #[serde(flatten)]
        spec: OperationSpec,
        /// Position; the end when absent.
        #[serde(default)]
        position: Option<i64>,
    },
    /// Updates an operation.
    UpdateOperation {
        /// The operation.
        operation: Ref,
        /// Changes.
        #[serde(flatten)]
        patch: OperationPatch,
    },
    /// Adds a parameter.
    AddParameter {
        /// Owning operation.
        operation: Ref,
        /// The parameter.
        #[serde(flatten)]
        spec: ParameterSpec,
        /// Position; the end when absent.
        #[serde(default)]
        position: Option<i64>,
    },
    /// Updates a parameter.
    UpdateParameter {
        /// The parameter.
        parameter: Ref,
        /// Changes.
        #[serde(flatten)]
        patch: ParameterPatch,
    },
    /// Removes an attribute, operation or parameter.
    RemoveFeature {
        /// The feature.
        feature: Ref,
    },
    /// Moves a feature to a position in its list (FR-UML-295).
    ReorderFeature {
        /// The feature.
        feature: Ref,
        /// New position.
        position: i64,
    },
    /// Moves an attribute or operation to another element (FR-REPO-243).
    MoveFeature {
        /// The feature.
        feature: Ref,
        /// New owner.
        owner: Ref,
    },
    /// Creates a connector (FR-MCP-044).
    CreateConnector {
        /// Connector type.
        #[serde(rename = "type")]
        connector_type: ConnectorType,
        /// Source element.
        source: Ref,
        /// Target element.
        target: Ref,
        /// Name.
        #[serde(default)]
        name: String,
        /// Stereotypes.
        #[serde(default)]
        stereotypes: Vec<String>,
        /// Direction; the type's default when absent.
        #[serde(default)]
        direction: Option<Direction>,
        /// Source end properties.
        #[serde(default)]
        source_end: EndSpec,
        /// Target end properties.
        #[serde(default)]
        target_end: EndSpec,
        /// Guard (flows and transitions).
        #[serde(default)]
        guard: String,
        /// Notes.
        #[serde(default)]
        notes: String,
        /// Local alias.
        #[serde(default, rename = "as")]
        local: Option<String>,
    },
    /// Creates a Message bound to a sequence, communication or timing
    /// diagram (FR-UML-181, research section 9.1): stored like EA stores
    /// it, ordered after the diagram's other Messages and placed below
    /// them.
    CreateMessage {
        /// Connector type: `Sequence` (sequence and timing diagrams) or
        /// `Collaboration` (communication diagrams).
        #[serde(rename = "type")]
        connector_type: ConnectorType,
        /// Sender.
        source: Ref,
        /// Receiver.
        target: Ref,
        /// Name (the operation or signal).
        #[serde(default)]
        name: String,
        /// Stereotypes.
        #[serde(default)]
        stereotypes: Vec<String>,
        /// Notes.
        #[serde(default)]
        notes: String,
        /// Message properties.
        #[serde(default, flatten)]
        spec: MessageSpec,
        /// Local alias.
        #[serde(default, rename = "as")]
        local: Option<String>,
    },
    /// Moves a Message of a sequence diagram up or down, as dragging it
    /// does in Enterprise Architect (FR-UML-195, FR-UML-213): to `y`, with
    /// the Messages, fragments and other blocks below it moved by as much
    /// and the fragments around it resized; with `reorder` (or `before`
    /// or `after`) it may pass other Messages and change places with them
    /// (`SeqNo`): what followed it moves up into the room it leaves and
    /// what follows its new place moves down to make room.
    MoveMessage {
        /// The Message.
        connector: Ref,
        /// Its new height on the diagram.
        #[serde(default)]
        y: Option<i64>,
        /// Let it pass other Messages (Shift held while dragging).
        #[serde(default)]
        reorder: bool,
        /// The Message it goes in front of.
        #[serde(default)]
        before: Option<Ref>,
        /// The Message it goes right after.
        #[serde(default)]
        after: Option<Ref>,
    },
    /// Updates a connector.
    UpdateConnector {
        /// The connector.
        connector: Ref,
        /// Changes.
        #[serde(flatten)]
        patch: ConnectorPatch,
    },
    /// Swaps source and target (FR-UML-305).
    ReverseConnector {
        /// The connector.
        connector: Ref,
    },
    /// Changes a connector's type (FR-ELM-274).
    ChangeConnectorType {
        /// The connector.
        connector: Ref,
        /// New type.
        #[serde(rename = "type")]
        connector_type: ConnectorType,
    },
    /// Reattaches one or both ends (FR-ELM-274).
    SetConnectorEnds {
        /// The connector.
        connector: Ref,
        /// New source.
        #[serde(default)]
        source: Option<Ref>,
        /// New target.
        #[serde(default)]
        target: Option<Ref>,
    },
    /// Deletes a connector.
    DeleteConnector {
        /// The connector.
        connector: Ref,
    },
    /// Sets a tagged value (FR-MCP-046).
    SetTaggedValue {
        /// Owner: element, package, attribute, operation, parameter or
        /// connector.
        owner: Ref,
        /// Connector end, for role tags.
        #[serde(default)]
        end: Option<End>,
        /// Tag name.
        name: String,
        /// Value.
        value: String,
    },
    /// Removes a tagged value.
    RemoveTaggedValue {
        /// Owner.
        owner: Ref,
        /// Connector end, for role tags.
        #[serde(default)]
        end: Option<End>,
        /// Tag name.
        name: String,
    },
    /// Replaces the stereotypes of an item.
    SetStereotypes {
        /// Owner.
        owner: Ref,
        /// Connector end.
        #[serde(default)]
        end: Option<End>,
        /// Stereotypes (`name` or `Profile::name`), first is the primary.
        stereotypes: Vec<String>,
    },
    /// Adds one stereotype.
    ApplyStereotype {
        /// Owner.
        owner: Ref,
        /// Connector end.
        #[serde(default)]
        end: Option<End>,
        /// Stereotype (`name` or `Profile::name`).
        stereotype: String,
    },
    /// Removes one stereotype.
    RemoveStereotype {
        /// Owner.
        owner: Ref,
        /// Connector end.
        #[serde(default)]
        end: Option<End>,
        /// Stereotype name.
        stereotype: String,
    },
    /// Adds or replaces a constraint (FR-UML-292).
    PutConstraint {
        /// Owner: element, attribute, operation or connector.
        owner: Ref,
        /// Constraint text.
        name: String,
        /// Type; for operations `Pre-condition` or `Post-condition`.
        #[serde(rename = "type")]
        kind: String,
        /// Notes.
        #[serde(default)]
        notes: String,
    },
    /// Removes a constraint.
    RemoveConstraint {
        /// Owner.
        owner: Ref,
        /// Constraint text.
        name: String,
        /// Type, needed for operations.
        #[serde(default, rename = "type")]
        kind: String,
    },
    /// Creates a diagram (FR-MCP-060).
    CreateDiagram {
        /// Package or owning element.
        owner: Ref,
        /// Diagram type.
        #[serde(rename = "type")]
        diagram_type: DiagramType,
        /// Name.
        name: String,
        /// Notes.
        #[serde(default)]
        notes: String,
        /// Local alias.
        #[serde(default, rename = "as")]
        local: Option<String>,
    },
    /// Updates diagram properties.
    UpdateDiagram {
        /// The diagram.
        diagram: Ref,
        /// Changes.
        #[serde(flatten)]
        patch: DiagramPatch,
    },
    /// Moves a diagram to another package or owning element.
    MoveDiagram {
        /// The diagram.
        diagram: Ref,
        /// New owner.
        owner: Ref,
    },
    /// Deletes a diagram (not its elements).
    DeleteDiagram {
        /// The diagram.
        diagram: Ref,
    },
    /// Places elements on a diagram; connectors between placed elements
    /// appear automatically (FR-MCP-062, FR-MCP-063).
    AddToDiagram {
        /// The diagram.
        diagram: Ref,
        /// Elements and optional bounds.
        elements: Vec<Placement>,
    },
    /// Sets bounds and z-order of a placed element (FR-MCP-064).
    MoveDiagramObject {
        /// The diagram.
        diagram: Ref,
        /// The placed element.
        element: Ref,
        /// New left edge.
        #[serde(default)]
        x: Option<i64>,
        /// New top edge.
        #[serde(default)]
        y: Option<i64>,
        /// New width.
        #[serde(default)]
        width: Option<i64>,
        /// New height.
        #[serde(default)]
        height: Option<i64>,
        /// New z-order (1 is in front).
        #[serde(default)]
        z_order: Option<i64>,
    },
    /// Removes elements from a diagram, not from the model.
    RemoveFromDiagram {
        /// The diagram.
        diagram: Ref,
        /// The elements.
        elements: Vec<Ref>,
    },
    /// Shows, hides or styles a connector on a diagram (FR-MCP-063).
    SetDiagramLink {
        /// The diagram.
        diagram: Ref,
        /// The connector.
        connector: Ref,
        /// Hidden flag.
        #[serde(default)]
        hidden: Option<bool>,
        /// Line style.
        #[serde(default)]
        line_style: Option<LineStyle>,
        /// Bend points, y-down.
        #[serde(default)]
        waypoints: Option<Vec<DiagramPoint>>,
        /// Hide or show every label of the connector on this diagram.
        #[serde(default)]
        labels_hidden: Option<bool>,
    },
    /// Sets appearance overrides of a placed element (FR-MCP-067).
    SetAppearance {
        /// The diagram.
        diagram: Ref,
        /// The placed element.
        element: Ref,
        /// Overrides; absent fields remove the override.
        appearance: Appearance,
    },
    /// Lays a diagram, or some of its elements, out automatically and
    /// resets the routes of the connectors between them (FR-DGM-626,
    /// FR-DGM-637, FR-MCP-065).
    LayoutDiagram {
        /// The diagram.
        diagram: Ref,
        /// Elements to lay out; the whole diagram when empty.
        #[serde(default)]
        elements: Vec<Ref>,
        /// Layout options.
        #[serde(default, flatten)]
        options: LayoutSpec,
    },
    /// Copies a diagram (FR-MCP-061, FR-DGM-058): a shallow copy shows the
    /// same elements, a deep copy shows copies of them.
    CopyDiagram {
        /// The diagram to copy.
        diagram: Ref,
        /// Package or element owning the copy; the original's owner when
        /// absent.
        #[serde(default)]
        owner: Option<Ref>,
        /// Name of the copy; the original name when absent.
        #[serde(default)]
        name: Option<String>,
        /// Copy the elements, their features and the connectors between
        /// them as well.
        #[serde(default)]
        deep: bool,
        /// Local alias.
        #[serde(default, rename = "as")]
        local: Option<String>,
    },
    /// Changes the z-order of placed elements (FR-DGM-381, FR-DGM-382).
    SetZOrder {
        /// The diagram.
        diagram: Ref,
        /// The placed elements.
        elements: Vec<Ref>,
        /// The change.
        order: ZOrder,
    },
    /// Aligns or sizes placed elements like a context element
    /// (FR-DGM-363, FR-DGM-367, FR-DGM-368).
    ArrangeObjects {
        /// The diagram.
        diagram: Ref,
        /// The placed elements to change.
        elements: Vec<Ref>,
        /// The placed element the others follow.
        context: Ref,
        /// What to match.
        arrangement: Arrangement,
    },
    /// Sets display options of a diagram (FR-DGM-084 to FR-DGM-122).
    SetDiagramOptions {
        /// The diagram.
        diagram: Ref,
        /// Changes.
        #[serde(flatten)]
        options: DiagramOptionsPatch,
    },
    /// Sets the line colour and width of a connector on one diagram
    /// (FR-DGM-521).
    SetLinkAppearance {
        /// The diagram.
        diagram: Ref,
        /// The connector.
        connector: Ref,
        /// Overrides; absent fields remove the override.
        appearance: LinkAppearance,
    },
    /// Sets a package's position among its sibling packages (FR-REPO-208).
    ReorderPackage {
        /// The package.
        package: Ref,
        /// New position.
        position: i64,
    },
    /// Spaces placed elements evenly between the outermost two, keeping
    /// their sizes: the same gap between neighbours from left to right, or
    /// from top to bottom (FR-DGM-369).
    SpaceEvenly {
        /// The diagram.
        diagram: Ref,
        /// The placed elements; at least three.
        elements: Vec<Ref>,
        /// Left to right instead of top to bottom.
        horizontal: bool,
    },
    /// Sizes placed elements to fit their content (Autosize, FR-DGM-361,
    /// FR-VIS-149): the type's default size enlarged to what the visible
    /// content needs, keeping the top left corner.
    Autosize {
        /// The diagram.
        diagram: Ref,
        /// The placed elements.
        elements: Vec<Ref>,
    },
    /// Moves, hides or shows one label of a connector on a diagram
    /// (FR-DGM-525, FR-DGM-526). A moved label keeps its offset from the
    /// default position (FR-VIS-259).
    SetLinkLabel {
        /// The diagram.
        diagram: Ref,
        /// The connector.
        connector: Ref,
        /// The stored label slot.
        slot: oa_model::codec::LabelSlot,
        /// Move the label by (dx, dy) pixels, y down, from where it is.
        #[serde(default)]
        moved_by: Option<(i64, i64)>,
        /// Return the label to its default position first.
        #[serde(default)]
        reset: bool,
        /// Hide or show the label.
        #[serde(default)]
        hidden: Option<bool>,
    },
    /// Copies an element with its features, stereotypes, tagged values and
    /// constraints under a package or element, as a Ctrl drag in the
    /// Browser does; a name already used there gets `- Copy`, `- Copy1`
    /// and so on (FR-DGM-402).
    DuplicateElement {
        /// The element to copy.
        element: Ref,
        /// The package or element to put the copy under.
        owner: Ref,
        /// Local alias of the copy.
        #[serde(default, rename = "as")]
        local: Option<String>,
    },
    /// Pastes copied elements onto a diagram (FR-DGM-389 to FR-DGM-391):
    /// as links, the elements themselves are placed and the connectors to
    /// elements already shown appear; as new, copies with their features,
    /// tagged values and constraints are created in the diagram's package,
    /// with copies of the connectors between them. Packages are always
    /// pasted as links (FR-DGM-393).
    PasteElements {
        /// The target diagram.
        diagram: Ref,
        /// The diagram the elements were copied from: pasted objects keep
        /// their size and appearance there.
        #[serde(default)]
        source: Option<Ref>,
        /// The elements and where they go.
        elements: Vec<PastedElement>,
        /// Create copies instead of placing the elements themselves.
        #[serde(default)]
        as_new: bool,
        /// With `as_new`, copy the connectors whose both ends are copied.
        #[serde(default = "yes")]
        include_connectors: bool,
    },
}

impl Command {
    /// A short name for the undo history.
    pub fn label(&self) -> String {
        match self {
            Self::CreateRoot { name, .. } => format!("Create root {name}"),
            Self::CreatePackage { name, .. } => format!("Create package {name}"),
            Self::UpdatePackage { .. } => "Update package".to_owned(),
            Self::MovePackage { .. } => "Move package".to_owned(),
            Self::DeletePackage { .. } => "Delete package".to_owned(),
            Self::CreateElement { spec, .. } => {
                format!("Create {} {}", spec.element_type, spec.name)
            }
            Self::UpdateElement { .. } => "Update element".to_owned(),
            Self::MoveElement { .. } => "Move element".to_owned(),
            Self::ReorderElement { .. } => "Reorder element".to_owned(),
            Self::DeleteElement { .. } => "Delete element".to_owned(),
            Self::ChangeElementType { element_type, .. } => {
                format!("Change element type to {element_type}")
            }
            Self::AddAttribute { spec, .. } => format!("Add attribute {}", spec.name),
            Self::UpdateAttribute { .. } => "Update attribute".to_owned(),
            Self::AddOperation { spec, .. } => format!("Add operation {}", spec.name),
            Self::UpdateOperation { .. } => "Update operation".to_owned(),
            Self::AddParameter { spec, .. } => format!("Add parameter {}", spec.name),
            Self::UpdateParameter { .. } => "Update parameter".to_owned(),
            Self::RemoveFeature { .. } => "Remove feature".to_owned(),
            Self::ReorderFeature { .. } => "Reorder feature".to_owned(),
            Self::MoveFeature { .. } => "Move feature".to_owned(),
            Self::CreateConnector { connector_type, .. } => format!("Create {connector_type}"),
            Self::CreateMessage { name, .. } => format!("Create message {name}"),
            Self::MoveMessage { .. } => "Move message".to_owned(),
            Self::UpdateConnector { .. } => "Update connector".to_owned(),
            Self::ReverseConnector { .. } => "Reverse connector".to_owned(),
            Self::ChangeConnectorType { connector_type, .. } => {
                format!("Change connector type to {connector_type}")
            }
            Self::SetConnectorEnds { .. } => "Set connector ends".to_owned(),
            Self::DeleteConnector { .. } => "Delete connector".to_owned(),
            Self::SetTaggedValue { name, .. } => format!("Set tagged value {name}"),
            Self::RemoveTaggedValue { name, .. } => format!("Remove tagged value {name}"),
            Self::SetStereotypes { .. } => "Set stereotypes".to_owned(),
            Self::ApplyStereotype { stereotype, .. } => format!("Apply stereotype {stereotype}"),
            Self::RemoveStereotype { stereotype, .. } => {
                format!("Remove stereotype {stereotype}")
            }
            Self::PutConstraint { .. } => "Set constraint".to_owned(),
            Self::RemoveConstraint { .. } => "Remove constraint".to_owned(),
            Self::CreateDiagram { name, .. } => format!("Create diagram {name}"),
            Self::UpdateDiagram { .. } => "Update diagram".to_owned(),
            Self::MoveDiagram { .. } => "Move diagram".to_owned(),
            Self::DeleteDiagram { .. } => "Delete diagram".to_owned(),
            Self::AddToDiagram { .. } => "Add to diagram".to_owned(),
            Self::MoveDiagramObject { .. } => "Move diagram object".to_owned(),
            Self::RemoveFromDiagram { .. } => "Remove from diagram".to_owned(),
            Self::SetDiagramLink { .. } => "Set diagram link".to_owned(),
            Self::SetAppearance { .. } => "Set appearance".to_owned(),
            Self::LayoutDiagram { .. } => "Layout diagram".to_owned(),
            Self::CopyDiagram { deep, .. } => if *deep {
                "Deep copy diagram"
            } else {
                "Copy diagram"
            }
            .to_owned(),
            Self::SetZOrder { order, .. } => order.label().to_owned(),
            Self::ArrangeObjects { arrangement, .. } => arrangement.label().to_owned(),
            Self::SetDiagramOptions { .. } => "Set diagram options".to_owned(),
            Self::SetLinkAppearance { .. } => "Set connector appearance".to_owned(),
            Self::ReorderPackage { .. } => "Reorder package".to_owned(),
            Self::SpaceEvenly {
                horizontal: true, ..
            } => "Space evenly horizontally".to_owned(),
            Self::SpaceEvenly { .. } => "Space evenly vertically".to_owned(),
            Self::DuplicateElement { .. } => "Copy element".to_owned(),
            Self::Autosize { .. } => "Autosize".to_owned(),
            Self::SetLinkLabel {
                hidden: Some(true), ..
            } => "Hide label".to_owned(),
            Self::SetLinkLabel {
                hidden: Some(false),
                ..
            } => "Show label".to_owned(),
            Self::SetLinkLabel { .. } => "Move label".to_owned(),
            Self::PasteElements { as_new, .. } => {
                if *as_new { "Paste as new" } else { "Paste" }.to_owned()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Command, ElementSpec};
    use crate::refs::Ref;
    use oa_model::ElementType;

    /// Commands are plain JSON for the MCP layer (FR-MCP-048).
    #[test]
    fn commands_read_from_json() {
        let json = r#"[
            {"op": "create_element", "owner": "Model", "type": "Class", "name": "Order",
             "attributes": [{"name": "id", "type": "int"}], "as": "order"},
            {"op": "create_connector", "type": "Association", "source": "$order",
             "target": "Model/Customer", "target_end": {"multiplicity": "1"}}
        ]"#;
        let commands: Vec<Command> = serde_json::from_str(json).unwrap();
        let Command::CreateElement { owner, spec, local } = &commands[0] else {
            panic!("{:?}", commands[0]);
        };
        assert_eq!(owner, &Ref::Path("Model".into()));
        assert_eq!(spec.element_type, ElementType::Class);
        assert_eq!(spec.attributes[0].type_name, "int");
        assert_eq!(local.as_deref(), Some("order"));
        let back = serde_json::to_string(&commands).unwrap();
        let again: Vec<Command> = serde_json::from_str(&back).unwrap();
        assert_eq!(again, commands);
        assert_eq!(
            Command::CreateElement {
                owner: Ref::Path("Model".into()),
                spec: ElementSpec::new(ElementType::Class, "A"),
                local: None
            }
            .label(),
            "Create Class A"
        );
    }
}
