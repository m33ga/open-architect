//! Model changes requested by the user interface (decision D-04).
//!
//! The user interface describes an edit with an [`EditOp`]; this module
//! turns it into `oa-app` commands and runs them as one named undo step.
//! The user interface never computes model state: it names the items and
//! the values the user chose, and reads the result back.

use oa_app::{
    Arrangement, AttributePatch, AttributeSpec, Command, ConnectorPatch, DiagramOptionsPatch,
    DiagramPatch, ElementPatch, ElementSpec, End, EndSpec, Item, LayoutSpec, LinkAppearance,
    OperationPatch, OperationSpec, PackagePatch, ParameterDisplay, ParameterPatch, ParameterSpec,
    PastedElement, Placement, Ref, Resolver, Session, ZOrder,
};
use oa_model::codec::{Appearance, Colorref, DiagramPoint, LineStyle as StoredLineStyle};
use oa_model::{Aggregation, ConnectorType, DiagramType, Direction, ElementType, Navigability};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::canvas::{ConnectorEndName, LabelSlotName, ViewCache};
use crate::project::{BridgeError, BridgeErrorKind, BridgeResult, Workspace};

/// Where a new element is placed on a diagram.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlaceOn {
    /// Diagram GUID.
    pub diagram: String,
    /// Left edge.
    #[ts(type = "number")]
    pub x: i64,
    /// Top edge.
    #[ts(type = "number")]
    pub y: i64,
    /// Width; the type's default when `null`.
    #[ts(type = "number | null")]
    pub width: Option<i64>,
    /// Height; the type's default when `null`.
    #[ts(type = "number | null")]
    pub height: Option<i64>,
}

/// New bounds of a placed element.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
pub struct ObjectBounds {
    /// Element GUID.
    pub element: String,
    /// Left edge.
    #[ts(type = "number")]
    pub x: i64,
    /// Top edge.
    #[ts(type = "number")]
    pub y: i64,
    /// Width.
    #[ts(type = "number")]
    pub w: i64,
    /// Height.
    #[ts(type = "number")]
    pub h: i64,
}

/// An element to paste and where it goes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
pub struct PasteItem {
    /// GUID of the copied element.
    pub element: String,
    /// Left edge on the target diagram.
    #[ts(type = "number")]
    pub x: i64,
    /// Top edge on the target diagram.
    #[ts(type = "number")]
    pub y: i64,
    /// Name of the new element when pasting as new; `null` keeps the name.
    pub name: Option<String>,
}

/// A connector line style (FR-DGM-504).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LineStyle {
    /// Direct.
    Direct,
    /// Auto Routing.
    AutoRouting,
    /// Custom Line.
    CustomLine,
    /// Tree Style Vertical.
    TreeVertical,
    /// Tree Style Horizontal.
    TreeHorizontal,
    /// Lateral Vertical.
    LateralVertical,
    /// Lateral Horizontal.
    LateralHorizontal,
    /// Orthogonal, square corners.
    OrthogonalSquare,
    /// Orthogonal, rounded corners.
    OrthogonalRounded,
}

impl From<LineStyle> for StoredLineStyle {
    fn from(s: LineStyle) -> Self {
        match s {
            LineStyle::Direct => Self::Direct,
            LineStyle::AutoRouting => Self::AutoRouting,
            LineStyle::CustomLine => Self::Custom,
            LineStyle::TreeVertical => Self::TreeVertical,
            LineStyle::TreeHorizontal => Self::TreeHorizontal,
            LineStyle::LateralVertical => Self::LateralVertical,
            LineStyle::LateralHorizontal => Self::LateralHorizontal,
            LineStyle::OrthogonalSquare => Self::OrthogonalSquare,
            LineStyle::OrthogonalRounded => Self::OrthogonalRounded,
        }
    }
}

/// A z-order change (FR-DGM-382).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ZOrderChange {
    /// One step forward.
    BringForward,
    /// One step back.
    SendBackward,
    /// In front of everything.
    BringToTop,
    /// Behind everything.
    SendToBottom,
}

/// An alignment or size matching (FR-DGM-363, FR-DGM-367, FR-DGM-368).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ArrangeChange {
    /// Align left edges.
    AlignLeft,
    /// Align right edges.
    AlignRight,
    /// Align top edges.
    AlignTop,
    /// Align bottom edges.
    AlignBottom,
    /// Align centres on a vertical line.
    AlignCentersVertically,
    /// Align centres on a horizontal line.
    AlignCentersHorizontally,
    /// Same width.
    SameWidth,
    /// Same height.
    SameHeight,
    /// Same width and height.
    SameSize,
}

/// Element properties to change; `null` keeps a value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct ElementFields {
    /// Name.
    pub name: Option<String>,
    /// Alias.
    pub alias: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// Status.
    pub status: Option<String>,
    /// Scope (`Public`, `Protected`, `Private`, `Package`).
    pub scope: Option<String>,
    /// Keywords.
    pub keywords: Option<String>,
    /// Version.
    pub version: Option<String>,
    /// Phase.
    pub phase: Option<String>,
    /// Author.
    pub author: Option<String>,
    /// Abstract flag.
    pub is_abstract: Option<bool>,
    /// Leaf flag.
    pub is_leaf: Option<bool>,
    /// Root flag.
    pub is_root: Option<bool>,
    /// Active flag.
    pub is_active: Option<bool>,
}

/// Attribute properties to change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct AttributeFields {
    /// Name.
    pub name: Option<String>,
    /// Type name.
    pub type_name: Option<String>,
    /// Scope.
    pub scope: Option<String>,
    /// Initial value.
    pub default: Option<String>,
    /// Multiplicity `lower..upper`.
    pub multiplicity: Option<String>,
    /// Static flag.
    pub is_static: Option<bool>,
    /// Constant flag.
    pub is_const: Option<bool>,
    /// Derived flag.
    pub is_derived: Option<bool>,
    /// Notes.
    pub notes: Option<String>,
}

/// Operation properties to change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct OperationFields {
    /// Name.
    pub name: Option<String>,
    /// Return type.
    pub return_type: Option<String>,
    /// Scope.
    pub scope: Option<String>,
    /// Static flag.
    pub is_static: Option<bool>,
    /// Abstract flag.
    pub is_abstract: Option<bool>,
    /// Query flag.
    pub is_query: Option<bool>,
    /// Notes.
    pub notes: Option<String>,
}

/// Parameter properties to change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct ParameterFields {
    /// Name.
    pub name: Option<String>,
    /// Type name.
    pub type_name: Option<String>,
    /// Direction: `in`, `out`, `inout`, `return`.
    pub kind: Option<String>,
    /// Default value.
    pub default: Option<String>,
}

/// Connector end properties to change (FR-UI-1417).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct EndFields {
    /// Role name.
    pub role: Option<String>,
    /// Multiplicity.
    pub multiplicity: Option<String>,
    /// `none`, `shared` or `composite`.
    pub aggregation: Option<String>,
    /// `Navigable`, `Non-Navigable` or `Unspecified`.
    pub navigability: Option<String>,
    /// Access (`Public`, ...).
    pub access: Option<String>,
    /// Ordered.
    pub ordered: Option<bool>,
}

/// Connector properties to change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct ConnectorFields {
    /// Name.
    pub name: Option<String>,
    /// Notes.
    pub notes: Option<String>,
    /// `Unspecified`, `Source -> Destination`, `Destination -> Source` or
    /// `Bi-Directional`.
    pub direction: Option<String>,
    /// Guard.
    pub guard: Option<String>,
    /// Source end.
    pub source: Option<EndFields>,
    /// Target end.
    pub target: Option<EndFields>,
}

/// Diagram display options to change (FR-DGM-084 to FR-DGM-122).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct DiagramOptionFields {
    /// Use Alias if Available.
    pub use_alias: Option<bool>,
    /// Show Element Stereotypes.
    pub show_element_stereotypes: Option<bool>,
    /// Attributes compartment.
    pub show_attributes: Option<bool>,
    /// Operations compartment.
    pub show_operations: Option<bool>,
    /// Notes compartment.
    pub show_notes: Option<bool>,
    /// Tags compartment.
    pub show_tags: Option<bool>,
    /// Constraints compartment.
    pub show_constraints: Option<bool>,
    /// Package contents.
    pub show_package_contents: Option<bool>,
    /// "(from Package)" labels.
    pub show_foreign: Option<bool>,
    /// Qualifiers and visibility indicators.
    pub show_qualifiers: Option<bool>,
    /// Feature stereotypes.
    pub show_feature_stereotypes: Option<bool>,
    /// Operation return types.
    pub show_return_type: Option<bool>,
    /// Property strings.
    pub show_property_string: Option<bool>,
    /// Suppress brackets of operations without parameters.
    pub suppress_brackets: Option<bool>,
    /// Public features.
    pub show_public: Option<bool>,
    /// Protected features.
    pub show_protected: Option<bool>,
    /// Private features.
    pub show_private: Option<bool>,
    /// Package features.
    pub show_package: Option<bool>,
    /// Attribute types (`false`: Name Only).
    pub attribute_types: Option<bool>,
    /// `none`, `typeOnly`, `fullDetails` or `nameOnly`.
    pub parameters: Option<String>,
    /// Suppress all connector labels.
    pub suppress_connector_labels: Option<bool>,
}

/// One model change the user asked for.
#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum EditOp {
    /// Creates a package (FR-UI-1385).
    CreatePackage {
        /// Parent package GUID.
        parent: String,
        /// Name.
        name: String,
    },
    /// Creates a diagram and returns it (FR-DGM-001).
    CreateDiagram {
        /// Owning package or element GUID.
        owner: String,
        /// Stored diagram type.
        diagram_type: String,
        /// Name.
        name: String,
    },
    /// Creates an element, optionally placed on a diagram (FR-DGM-248).
    CreateElement {
        /// Owning package or element GUID.
        owner: String,
        /// Stored element type.
        element_type: String,
        /// Stored subtype that selects the notation (a pseudostate's kind,
        /// a Value Lifeline).
        #[serde(default)]
        #[ts(type = "number | null")]
        subtype: Option<i64>,
        /// Stereotype to apply.
        stereotype: Option<String>,
        /// Name; the default `<Type><n>` when `null` (FR-DGM-262).
        name: Option<String>,
        /// Where to place it.
        place: Option<PlaceOn>,
    },
    /// Places existing elements on a diagram (FR-DGM-271).
    AddToDiagram {
        /// Diagram GUID.
        diagram: String,
        /// Elements and their positions.
        elements: Vec<ObjectBounds>,
    },
    /// Creates a connector between two elements (FR-DGM-488).
    CreateConnector {
        /// Stored connector type.
        connector_type: String,
        /// Stereotype to apply.
        stereotype: Option<String>,
        /// Target end aggregation: `shared` or `composite`.
        aggregation: Option<String>,
        /// Directed from source to target.
        directed: bool,
        /// Source element GUID.
        source: String,
        /// Target element GUID.
        target: String,
        /// Diagram the connector is drawn on, for its bend points.
        diagram: Option<String>,
        /// Bend points inserted while drawing (FR-DGM-489).
        #[ts(type = "Array<[number, number]>")]
        waypoints: Vec<[i64; 2]>,
        /// Where the drawing started on a sequence diagram: a Message goes
        /// in at that height and pushes the Messages below it down, as in
        /// Enterprise Architect; below the others when `null`.
        #[serde(default)]
        #[ts(type = "number | null")]
        at_y: Option<i64>,
    },
    /// Moves a Message of a sequence diagram to another height, as
    /// dragging it does in Enterprise Architect: what followed it moves
    /// up, what follows its new place moves down.
    MoveMessage {
        /// Connector GUID.
        connector: String,
        /// The new height, y down.
        #[ts(type = "number")]
        y: i64,
        /// Let it pass other Messages (Shift held, FR-UML-195).
        reorder: bool,
    },
    /// Renames a package, element, diagram, connector or feature.
    Rename {
        /// GUID.
        item: String,
        /// New name.
        name: String,
    },
    /// Changes element properties.
    UpdateElement {
        /// Element GUID.
        element: String,
        /// Changes.
        fields: ElementFields,
    },
    /// Changes the same properties of several elements in one step
    /// (the Inspector of a multiple selection).
    UpdateElements {
        /// Element GUIDs.
        elements: Vec<String>,
        /// Changes.
        fields: ElementFields,
    },
    /// Changes package properties.
    UpdatePackage {
        /// Package GUID.
        package: String,
        /// Name.
        name: Option<String>,
        /// Notes.
        notes: Option<String>,
        /// Version.
        version: Option<String>,
    },
    /// Changes diagram properties.
    UpdateDiagram {
        /// Diagram GUID.
        diagram: String,
        /// Name.
        name: Option<String>,
        /// Notes.
        notes: Option<String>,
        /// Version.
        version: Option<String>,
    },
    /// Replaces the stereotypes of an item.
    SetStereotypes {
        /// GUID.
        item: String,
        /// Connector end, for role stereotypes.
        end: Option<ConnectorEndName>,
        /// Stereotypes, first is the primary.
        stereotypes: Vec<String>,
    },
    /// Deletes items from the model with what they own (FR-DGM-408).
    DeleteFromModel {
        /// GUIDs of packages, elements, diagrams, connectors or features.
        items: Vec<String>,
    },
    /// Removes elements from a diagram only (FR-DGM-407).
    RemoveFromDiagram {
        /// Diagram GUID.
        diagram: String,
        /// Element GUIDs.
        elements: Vec<String>,
    },
    /// Hides connectors on a diagram (FR-DGM-531).
    HideConnectors {
        /// Diagram GUID.
        diagram: String,
        /// Connector GUIDs.
        connectors: Vec<String>,
    },
    /// Moves and resizes placed elements in one step (FR-DGM-347,
    /// FR-DGM-359).
    MoveObjects {
        /// Diagram GUID.
        diagram: String,
        /// New bounds.
        objects: Vec<ObjectBounds>,
        /// Step name: "Move" or "Resize".
        name: String,
    },
    /// Changes the z-order (FR-DGM-382).
    SetZOrder {
        /// Diagram GUID.
        diagram: String,
        /// Element GUIDs.
        elements: Vec<String>,
        /// The change.
        change: ZOrderChange,
    },
    /// Aligns or sizes elements like the context element.
    Arrange {
        /// Diagram GUID.
        diagram: String,
        /// Element GUIDs.
        elements: Vec<String>,
        /// Context element GUID.
        context: String,
        /// The change.
        change: ArrangeChange,
    },
    /// Pastes copied or cut elements onto a diagram (FR-DGM-389 to
    /// FR-DGM-391); the pasted elements come to the front.
    Paste {
        /// Target diagram GUID.
        diagram: String,
        /// Diagram the elements were copied from, for their sizes.
        source: Option<String>,
        /// Elements and their positions.
        elements: Vec<PasteItem>,
        /// Create copies instead of placing the elements themselves.
        as_new: bool,
        /// With `as_new`, copy the connectors between copied elements.
        include_connectors: bool,
        /// A cut: remove the elements from this diagram in the same step.
        cut_from: Option<String>,
    },
    /// Places a new element made from a dropped Browser element
    /// (FR-DGM-273): an instance classified by it (a Lifeline on a sequence
    /// diagram), or with `child` a specialization of it.
    DropAs {
        /// Owning package or element GUID of the new element.
        owner: String,
        /// The dropped element.
        element: String,
        /// A specialization instead of an instance.
        child: bool,
        /// The diagram is a sequence diagram.
        sequence: bool,
        /// Name of the new element; a default name when `null`.
        name: Option<String>,
        /// Where to place it.
        place: PlaceOn,
    },
    /// Copies an element under a package or element (Ctrl drag in the
    /// Browser, FR-DGM-402).
    CopyInBrowser {
        /// The element.
        item: String,
        /// The new owner.
        parent: String,
    },
    /// Creates an element connected to an existing one, from the Quick
    /// Linker (FR-DGM-304, FR-DGM-307): one undo step.
    CreateLinked {
        /// Owning package or element GUID of the new element.
        owner: String,
        /// Stored element type.
        element_type: String,
        /// Stereotype of the new element.
        element_stereotype: Option<String>,
        /// Where to place it.
        place: PlaceOn,
        /// The existing element the connector starts at.
        source: String,
        /// Stored connector type.
        connector_type: String,
        /// Connector stereotype.
        connector_stereotype: Option<String>,
        /// Target end aggregation: shared or composite.
        aggregation: Option<String>,
        /// Directed from source to target.
        directed: bool,
    },
    /// Sizes elements to fit their content (Alt+Z, FR-DGM-361).
    Autosize {
        /// Diagram GUID.
        diagram: String,
        /// Element GUIDs.
        elements: Vec<String>,
    },
    /// Spaces three or more elements evenly (FR-DGM-369).
    SpaceEvenly {
        /// Diagram GUID.
        diagram: String,
        /// Element GUIDs.
        elements: Vec<String>,
        /// Left to right instead of top to bottom.
        horizontal: bool,
    },
    /// Moves a connector label by a drag (FR-DGM-525).
    MoveLabel {
        /// Diagram GUID.
        diagram: String,
        /// Connector GUID.
        connector: String,
        /// The label as drawn.
        slot: LabelSlotName,
        /// Horizontal move in pixels.
        #[ts(type = "number")]
        dx: i64,
        /// Vertical move in pixels, y down.
        #[ts(type = "number")]
        dy: i64,
    },
    /// Hides or shows connector labels on a diagram (FR-DGM-526): one
    /// label, or all labels of the connectors when `slot` is `null`.
    SetLabelVisibility {
        /// Diagram GUID.
        diagram: String,
        /// Connector GUIDs.
        connectors: Vec<String>,
        /// The label as drawn; every label when `null`.
        slot: Option<LabelSlotName>,
        /// Hide instead of show.
        hidden: bool,
    },
    /// Returns a moved connector label to its default position.
    ResetLabel {
        /// Diagram GUID.
        diagram: String,
        /// Connector GUID.
        connector: String,
        /// The label as drawn.
        slot: LabelSlotName,
    },
    /// Lays the diagram, or some of its elements, out automatically and
    /// resets the routes between them (FR-DGM-626, FR-DGM-637).
    LayoutDiagram {
        /// Diagram GUID.
        diagram: String,
        /// Element GUIDs to lay out; the whole diagram when empty.
        elements: Vec<String>,
    },
    /// Sets the line style of connectors (FR-DGM-504, FR-DGM-509).
    SetLineStyle {
        /// Diagram GUID.
        diagram: String,
        /// Connector GUIDs.
        connectors: Vec<String>,
        /// The style.
        style: LineStyle,
    },
    /// Sets the bend points of a connector, in drawn order (FR-DGM-511 to
    /// FR-DGM-514); a connector with bend points becomes a Custom Line.
    SetWaypoints {
        /// Diagram GUID.
        diagram: String,
        /// Connector GUID.
        connector: String,
        /// Points in drawn order.
        #[ts(type = "Array<[number, number]>")]
        points: Vec<[i64; 2]>,
    },
    /// Attaches a drawn end of a connector to another element (FR-DGM-539).
    Reattach {
        /// Diagram GUID.
        diagram: String,
        /// Connector GUID.
        connector: String,
        /// The drawn end.
        end: ConnectorEndName,
        /// The new element GUID.
        element: String,
    },
    /// Swaps source and target (FR-DGM-542).
    ReverseConnector {
        /// Connector GUID.
        connector: String,
    },
    /// Changes connector properties.
    UpdateConnector {
        /// Connector GUID.
        connector: String,
        /// Changes.
        fields: ConnectorFields,
    },
    /// Sets appearance overrides of placed elements (FR-DGM-417); `null`
    /// keeps a value, an empty string returns to the default.
    SetAppearance {
        /// Diagram GUID.
        diagram: String,
        /// Element GUIDs.
        elements: Vec<String>,
        /// Fill colour `#RRGGBB`.
        fill: Option<String>,
        /// Border colour `#RRGGBB`.
        line: Option<String>,
        /// Font colour `#RRGGBB`.
        font: Option<String>,
        /// Border width 1 to 5; 0 returns to the default.
        #[ts(type = "number | null")]
        line_width: Option<i64>,
    },
    /// Sets connector line colour and width on a diagram (FR-DGM-521).
    SetLinkAppearance {
        /// Diagram GUID.
        diagram: String,
        /// Connector GUIDs.
        connectors: Vec<String>,
        /// Colour `#RRGGBB`; empty for the default.
        color: String,
        /// Width 1 to 5; 0 for the default.
        #[ts(type = "number")]
        width: i64,
    },
    /// Sets diagram display options.
    SetDiagramOptions {
        /// Diagram GUID.
        diagram: String,
        /// Changes.
        options: DiagramOptionFields,
    },
    /// Adds an attribute.
    AddAttribute {
        /// Owner GUID.
        owner: String,
        /// Name.
        name: String,
        /// Type.
        type_name: String,
    },
    /// Changes an attribute.
    UpdateAttribute {
        /// Attribute GUID.
        attribute: String,
        /// Changes.
        fields: AttributeFields,
    },
    /// Adds an operation.
    AddOperation {
        /// Owner GUID.
        owner: String,
        /// Name.
        name: String,
        /// Return type.
        return_type: String,
    },
    /// Changes an operation.
    UpdateOperation {
        /// Operation GUID.
        operation: String,
        /// Changes.
        fields: OperationFields,
    },
    /// Adds a parameter.
    AddParameter {
        /// Operation GUID.
        operation: String,
        /// Name.
        name: String,
        /// Type.
        type_name: String,
    },
    /// Changes a parameter.
    UpdateParameter {
        /// Parameter GUID.
        parameter: String,
        /// Changes.
        fields: ParameterFields,
    },
    /// Moves an attribute, operation or parameter to a position.
    ReorderFeature {
        /// Feature GUID.
        feature: String,
        /// New position.
        #[ts(type = "number")]
        position: i64,
    },
    /// Sets a tagged value.
    SetTag {
        /// Owner GUID.
        owner: String,
        /// Connector end for role tags.
        end: Option<ConnectorEndName>,
        /// Tag name.
        name: String,
        /// Value.
        value: String,
    },
    /// Removes a tagged value.
    RemoveTag {
        /// Owner GUID.
        owner: String,
        /// Connector end for role tags.
        end: Option<ConnectorEndName>,
        /// Tag name.
        name: String,
    },
    /// Moves a Browser item under another package or element, optionally
    /// to a position among its siblings (FR-UI-1387).
    MoveInBrowser {
        /// GUID of the moved package, element or diagram.
        item: String,
        /// New parent package or element GUID.
        parent: String,
        /// Position among the siblings of the same kind.
        #[ts(type = "number | null")]
        position: Option<i64>,
    },
}

/// An item a step created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct Created {
    /// `package`, `element`, `diagram`, `connector`, ...
    pub kind: String,
    /// GUID.
    pub guid: String,
    /// Name.
    pub name: String,
}

/// The result of an edit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct EditResult {
    /// The step name in the undo history; empty when nothing changed.
    pub step: String,
    /// Created items.
    pub created: Vec<Created>,
}

fn guid(text: &str) -> Ref {
    Ref::parse(text)
}

fn guids(list: &[String]) -> Vec<Ref> {
    list.iter().map(|g| guid(g)).collect()
}

fn invalid(message: impl Into<String>) -> BridgeError {
    BridgeError::new(BridgeErrorKind::Invalid, message)
}

fn colour(text: &str) -> BridgeResult<Option<Colorref>> {
    if text.is_empty() {
        return Ok(None);
    }
    Colorref::from_hex(text)
        .map(Some)
        .ok_or_else(|| invalid(format!("{text} is not a colour. Use #RRGGBB.")))
}

fn end_of(end: Option<ConnectorEndName>) -> Option<End> {
    end.map(|e| match e {
        ConnectorEndName::Source => End::Source,
        ConnectorEndName::Target => End::Target,
    })
}

fn aggregation(text: &str) -> BridgeResult<Aggregation> {
    match text {
        "none" => Ok(Aggregation::None),
        "shared" => Ok(Aggregation::Shared),
        "composite" => Ok(Aggregation::Composite),
        other => Err(invalid(format!(
            "{other} is not an aggregation kind; use none, shared or composite."
        ))),
    }
}

fn end_spec(fields: &EndFields) -> BridgeResult<EndSpec> {
    Ok(EndSpec {
        role: fields.role.clone(),
        multiplicity: fields.multiplicity.clone(),
        aggregation: fields.aggregation.as_deref().map(aggregation).transpose()?,
        navigability: fields
            .navigability
            .as_deref()
            .map(|n| {
                Navigability::parse(n).ok_or_else(|| {
                    invalid(format!(
                        "{n} is not a navigability; use Navigable, Non-Navigable or Unspecified."
                    ))
                })
            })
            .transpose()?,
        access: fields.access.clone(),
        owned: None,
        ordered: fields.ordered,
        notes: None,
    })
}

fn parameters(text: &str) -> BridgeResult<ParameterDisplay> {
    Ok(match text {
        "none" => ParameterDisplay::None,
        "typeOnly" => ParameterDisplay::TypeOnly,
        "fullDetails" => ParameterDisplay::FullDetails,
        "nameOnly" => ParameterDisplay::NameOnly,
        other => return Err(invalid(format!("{other} is not a parameter display."))),
    })
}

fn rename(session: &Session, item: &str, name: &str) -> BridgeResult<Command> {
    let r = guid(item);
    let name = Some(name.to_owned());
    Ok(match Resolver::new(session.model(), None).item(&r)? {
        Item::Package(_) => Command::UpdatePackage {
            package: r,
            patch: PackagePatch {
                name,
                ..PackagePatch::default()
            },
        },
        Item::Element(e) if e.twin_package().is_some() => Command::UpdatePackage {
            package: r,
            patch: PackagePatch {
                name,
                ..PackagePatch::default()
            },
        },
        Item::Element(_) => Command::UpdateElement {
            element: r,
            patch: ElementPatch {
                name,
                ..ElementPatch::default()
            },
        },
        Item::Diagram(_) => Command::UpdateDiagram {
            diagram: r,
            patch: DiagramPatch {
                name,
                ..DiagramPatch::default()
            },
        },
        Item::Connector(_) => Command::UpdateConnector {
            connector: r,
            patch: ConnectorPatch {
                name,
                ..ConnectorPatch::default()
            },
        },
        Item::Attribute(_) => Command::UpdateAttribute {
            attribute: r,
            patch: AttributePatch {
                name,
                ..AttributePatch::default()
            },
        },
        Item::Operation(_) => Command::UpdateOperation {
            operation: r,
            patch: OperationPatch {
                name,
                ..OperationPatch::default()
            },
        },
        Item::Parameter(_) => Command::UpdateParameter {
            parameter: r,
            patch: ParameterPatch {
                name,
                ..ParameterPatch::default()
            },
        },
    })
}

fn delete(session: &Session, item: &str) -> BridgeResult<Command> {
    let r = guid(item);
    Ok(match Resolver::new(session.model(), None).item(&r)? {
        Item::Package(_) => Command::DeletePackage { package: r },
        Item::Element(e) if e.twin_package().is_some() => Command::DeletePackage { package: r },
        Item::Element(_) => Command::DeleteElement { element: r },
        Item::Diagram(_) => Command::DeleteDiagram { diagram: r },
        Item::Connector(_) => Command::DeleteConnector { connector: r },
        Item::Attribute(_) | Item::Operation(_) | Item::Parameter(_) => {
            Command::RemoveFeature { feature: r }
        }
    })
}

fn move_in_browser(
    session: &Session,
    item: &str,
    parent: &str,
    position: Option<i64>,
) -> BridgeResult<Vec<Command>> {
    let r = guid(item);
    let owner = guid(parent);
    let mut out = Vec::new();
    match Resolver::new(session.model(), None).item(&r)? {
        Item::Package(_) => {
            out.push(Command::MovePackage {
                package: r.clone(),
                parent: owner,
            });
            if let Some(position) = position {
                out.push(Command::ReorderPackage {
                    package: r,
                    position,
                });
            }
        }
        Item::Element(e) if e.twin_package().is_some() => {
            out.push(Command::MovePackage {
                package: r.clone(),
                parent: owner,
            });
            if let Some(position) = position {
                out.push(Command::ReorderPackage {
                    package: r,
                    position,
                });
            }
        }
        Item::Element(_) => {
            out.push(Command::MoveElement {
                element: r.clone(),
                owner,
            });
            if let Some(position) = position {
                out.push(Command::ReorderElement {
                    element: r,
                    position,
                });
            }
        }
        Item::Diagram(_) => out.push(Command::MoveDiagram { diagram: r, owner }),
        Item::Attribute(_) | Item::Operation(_) => {
            out.push(Command::MoveFeature { feature: r, owner });
        }
        other => {
            return Err(invalid(format!(
                "A {} cannot be moved in the Browser.",
                other.kind_name()
            )));
        }
    }
    Ok(out)
}

fn stored_end(views: &ViewCache, diagram: &str, connector: &str, end: ConnectorEndName) -> End {
    let reversed = views
        .with(diagram, |v| {
            v.index
                .links
                .iter()
                .any(|l| l.connector.to_string() == connector && l.reversed)
        })
        .unwrap_or(false);
    match (end, reversed) {
        (ConnectorEndName::Source, false) | (ConnectorEndName::Target, true) => End::Source,
        (ConnectorEndName::Target, false) | (ConnectorEndName::Source, true) => End::Target,
    }
}

/// Whether a connector is drawn from its stored target on a diagram.
fn drawn_reversed(views: &ViewCache, diagram: &str, connector: &str) -> bool {
    views
        .with(diagram, |v| {
            v.index
                .links
                .iter()
                .any(|l| l.connector.to_string() == connector && l.reversed)
        })
        .unwrap_or(false)
}

fn stored_slot(
    views: &ViewCache,
    diagram: &str,
    connector: &str,
    slot: LabelSlotName,
) -> oa_model::codec::LabelSlot {
    oa_app::stored_label_slot(slot.into(), drawn_reversed(views, diagram, connector))
}

fn element_patch(fields: &ElementFields) -> ElementPatch {
    ElementPatch {
        name: fields.name.clone(),
        alias: fields.alias.clone(),
        notes: fields.notes.clone(),
        status: fields.status.clone(),
        version: fields.version.clone(),
        phase: fields.phase.clone(),
        author: fields.author.clone(),
        scope: fields.scope.clone(),
        keywords: fields.keywords.clone(),
        is_abstract: fields.is_abstract,
        is_leaf: fields.is_leaf,
        is_root: fields.is_root,
        is_active: fields.is_active,
        ..ElementPatch::default()
    }
}

fn appearance_of(session: &Session, diagram: &str, element: &str) -> BridgeResult<Appearance> {
    let e = Resolver::new(session.model(), None).element(&guid(element))?;
    session
        .query()
        .diagram(&guid(diagram))?
        .objects
        .into_iter()
        .find(|o| o.element.guid == e.guid)
        .map(|o| o.appearance)
        .ok_or_else(|| invalid("The element is not on the diagram any more."))
}

/// The commands of an edit and the name of its undo step.
#[expect(clippy::too_many_lines, reason = "one arm per kind of edit")]
fn plan(session: &Session, views: &ViewCache, op: &EditOp) -> BridgeResult<(String, Vec<Command>)> {
    let q = session.query();
    Ok(match op {
        EditOp::CreatePackage { parent, name } => (
            format!("Create package {name}"),
            vec![Command::CreatePackage {
                parent: guid(parent),
                name: name.clone(),
                notes: String::new(),
                local: Some("new".into()),
            }],
        ),
        EditOp::CreateDiagram {
            owner,
            diagram_type,
            name,
        } => (
            format!("Create diagram {name}"),
            vec![Command::CreateDiagram {
                owner: guid(owner),
                diagram_type: DiagramType::parse(diagram_type),
                name: name.clone(),
                notes: String::new(),
                local: Some("new".into()),
            }],
        ),
        EditOp::CreateElement {
            owner,
            element_type,
            subtype,
            stereotype,
            name,
            place,
        } => {
            let name = match name {
                Some(n) => n.clone(),
                None => q.default_element_name(&guid(owner), element_type)?,
            };
            let mut spec = ElementSpec::new(ElementType::parse(element_type), name.clone());
            spec.stereotypes = stereotype.iter().cloned().collect();
            spec.subtype = *subtype;
            if element_type == "TimeLine" {
                // A new lifeline has one state, entered at time 0, as in
                // Enterprise Architect.
                spec.timeline = Some(oa_app::TimelineSpec {
                    states: vec!["Default".into()],
                    transitions: vec![oa_app::TransitionSpec {
                        time: 0.0,
                        state: "Default".into(),
                        ..oa_app::TransitionSpec::default()
                    }],
                });
            }
            let mut commands = vec![Command::CreateElement {
                owner: guid(owner),
                spec,
                local: Some("new".into()),
            }];
            if let Some(p) = place {
                commands.push(Command::AddToDiagram {
                    diagram: guid(&p.diagram),
                    elements: vec![Placement {
                        element: Ref::Alias("new".into()),
                        x: Some(p.x),
                        y: Some(p.y),
                        width: p.width,
                        height: p.height,
                        inside: None,
                        operand: None,
                        covers: Vec::new(),
                    }],
                });
                // A new element is drawn in front of the others.
                commands.push(Command::SetZOrder {
                    diagram: guid(&p.diagram),
                    elements: vec![Ref::Alias("new".into())],
                    order: ZOrder::BringToTop,
                });
            }
            (format!("Create {element_type} {name}"), commands)
        }
        EditOp::AddToDiagram { diagram, elements } => (
            "Add to diagram".to_owned(),
            vec![Command::AddToDiagram {
                diagram: guid(diagram),
                elements: elements
                    .iter()
                    .map(|b| Placement {
                        element: guid(&b.element),
                        x: Some(b.x),
                        y: Some(b.y),
                        width: (b.w > 0).then_some(b.w),
                        height: (b.h > 0).then_some(b.h),
                        inside: None,
                        operand: None,
                        covers: Vec::new(),
                    })
                    .collect(),
            }],
        ),
        EditOp::CreateConnector {
            connector_type,
            stereotype,
            aggregation: aggregate,
            directed,
            source,
            target,
            diagram,
            waypoints,
            at_y,
        } => {
            let ct = ConnectorType::parse(connector_type);
            if oa_app::is_message_type(&ct) {
                // A Message belongs to the diagram it is drawn on and goes
                // in where it was drawn on a sequence diagram, below the
                // messages already there otherwise (FR-UML-181).
                return Ok((
                    "Create message".to_owned(),
                    vec![Command::CreateMessage {
                        connector_type: ct,
                        source: guid(source),
                        target: guid(target),
                        name: String::new(),
                        stereotypes: stereotype.iter().cloned().collect(),
                        notes: String::new(),
                        spec: oa_app::MessageSpec {
                            diagram: diagram.as_deref().map(guid),
                            y: *at_y,
                            ..oa_app::MessageSpec::default()
                        },
                        local: Some("new".into()),
                    }],
                ));
            }
            let target_end = EndSpec {
                aggregation: aggregate.as_deref().map(aggregation).transpose()?,
                ..EndSpec::default()
            };
            let mut commands = vec![Command::CreateConnector {
                connector_type: ConnectorType::parse(connector_type),
                source: guid(source),
                target: guid(target),
                name: String::new(),
                stereotypes: stereotype.iter().cloned().collect(),
                direction: directed.then_some(Direction::SourceToDestination),
                source_end: EndSpec::default(),
                target_end,
                guard: String::new(),
                notes: String::new(),
                local: Some("new".into()),
            }];
            if let (Some(d), false) = (diagram, waypoints.is_empty()) {
                commands.push(Command::SetDiagramLink {
                    diagram: guid(d),
                    connector: Ref::Alias("new".into()),
                    hidden: None,
                    line_style: Some(StoredLineStyle::Custom),
                    waypoints: Some(
                        waypoints
                            .iter()
                            .map(|p| DiagramPoint { x: p[0], y: p[1] })
                            .collect(),
                    ),
                    labels_hidden: None,
                });
            }
            (format!("Create {connector_type}"), commands)
        }
        EditOp::Rename { item, name } => (
            format!("Rename to {name}"),
            vec![rename(session, item, name)?],
        ),
        EditOp::UpdateElement { element, fields } => (
            "Edit element properties".to_owned(),
            vec![Command::UpdateElement {
                element: guid(element),
                patch: element_patch(fields),
            }],
        ),
        EditOp::UpdateElements { elements, fields } => (
            format!("Edit {} elements", elements.len()),
            elements
                .iter()
                .map(|element| Command::UpdateElement {
                    element: guid(element),
                    patch: element_patch(fields),
                })
                .collect(),
        ),
        EditOp::UpdatePackage {
            package,
            name,
            notes,
            version,
        } => (
            "Edit package properties".to_owned(),
            vec![Command::UpdatePackage {
                package: guid(package),
                patch: PackagePatch {
                    name: name.clone(),
                    notes: notes.clone(),
                    version: version.clone(),
                },
            }],
        ),
        EditOp::UpdateDiagram {
            diagram,
            name,
            notes,
            version,
        } => {
            let _ = version;
            (
                "Edit diagram properties".to_owned(),
                vec![Command::UpdateDiagram {
                    diagram: guid(diagram),
                    patch: DiagramPatch {
                        name: name.clone(),
                        notes: notes.clone(),
                        ..DiagramPatch::default()
                    },
                }],
            )
        }
        EditOp::SetStereotypes {
            item,
            end,
            stereotypes,
        } => (
            "Set stereotypes".to_owned(),
            vec![Command::SetStereotypes {
                owner: guid(item),
                end: end_of(*end),
                stereotypes: stereotypes
                    .iter()
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty())
                    .collect(),
            }],
        ),
        EditOp::DeleteFromModel { items } => {
            let commands = items
                .iter()
                .map(|i| delete(session, i))
                .collect::<BridgeResult<Vec<_>>>()?;
            let name = if items.len() == 1 {
                "Delete from model".to_owned()
            } else {
                format!("Delete {} items from model", items.len())
            };
            (name, commands)
        }
        EditOp::RemoveFromDiagram { diagram, elements } => (
            "Remove from diagram".to_owned(),
            vec![Command::RemoveFromDiagram {
                diagram: guid(diagram),
                elements: guids(elements),
            }],
        ),
        EditOp::HideConnectors {
            diagram,
            connectors,
        } => {
            let resolver = Resolver::new(session.model(), None);
            let mut commands = Vec::with_capacity(connectors.len());
            let mut messages = 0;
            for c in connectors {
                // A Message belongs to the diagram it is drawn on: taken
                // off it, it is deleted, and the Messages below it move up,
                // as in Enterprise Architect.
                if resolver.connector(&guid(c))?.is_message() {
                    messages += 1;
                    commands.push(Command::DeleteConnector { connector: guid(c) });
                } else {
                    commands.push(Command::SetDiagramLink {
                        diagram: guid(diagram),
                        connector: guid(c),
                        hidden: Some(true),
                        line_style: None,
                        waypoints: None,
                        labels_hidden: None,
                    });
                }
            }
            let name = match messages {
                0 => "Hide connector",
                1 if connectors.len() == 1 => "Delete message",
                _ if messages == connectors.len() => "Delete messages",
                _ => "Hide connectors and delete messages",
            };
            (name.to_owned(), commands)
        }
        EditOp::MoveObjects {
            diagram,
            objects,
            name,
        } => (
            name.clone(),
            objects
                .iter()
                .map(|o| Command::MoveDiagramObject {
                    diagram: guid(diagram),
                    element: guid(&o.element),
                    x: Some(o.x),
                    y: Some(o.y),
                    width: Some(o.w.max(1)),
                    height: Some(o.h.max(1)),
                    z_order: None,
                })
                .collect(),
        ),
        EditOp::SetZOrder {
            diagram,
            elements,
            change,
        } => {
            let order = match change {
                ZOrderChange::BringForward => ZOrder::BringForward,
                ZOrderChange::SendBackward => ZOrder::SendBackward,
                ZOrderChange::BringToTop => ZOrder::BringToTop,
                ZOrderChange::SendToBottom => ZOrder::SendToBottom,
            };
            (
                order.label().to_owned(),
                vec![Command::SetZOrder {
                    diagram: guid(diagram),
                    elements: guids(elements),
                    order,
                }],
            )
        }
        EditOp::Arrange {
            diagram,
            elements,
            context,
            change,
        } => {
            let arrangement = match change {
                ArrangeChange::AlignLeft => Arrangement::AlignLeft,
                ArrangeChange::AlignRight => Arrangement::AlignRight,
                ArrangeChange::AlignTop => Arrangement::AlignTop,
                ArrangeChange::AlignBottom => Arrangement::AlignBottom,
                ArrangeChange::AlignCentersVertically => Arrangement::AlignCentersVertically,
                ArrangeChange::AlignCentersHorizontally => Arrangement::AlignCentersHorizontally,
                ArrangeChange::SameWidth => Arrangement::SameWidth,
                ArrangeChange::SameHeight => Arrangement::SameHeight,
                ArrangeChange::SameSize => Arrangement::SameSize,
            };
            (
                arrangement.label().to_owned(),
                vec![Command::ArrangeObjects {
                    diagram: guid(diagram),
                    elements: guids(elements),
                    context: guid(context),
                    arrangement,
                }],
            )
        }
        EditOp::Paste {
            diagram,
            source,
            elements,
            as_new,
            include_connectors,
            cut_from,
        } => {
            let aliases: Vec<String> = (0..elements.len()).map(|i| format!("pasted{i}")).collect();
            let mut commands = vec![Command::PasteElements {
                diagram: guid(diagram),
                source: source.as_deref().map(guid),
                elements: elements
                    .iter()
                    .zip(&aliases)
                    .map(|(e, alias)| PastedElement {
                        element: guid(&e.element),
                        x: e.x,
                        y: e.y,
                        name: e.name.clone(),
                        local: Some(alias.clone()),
                    })
                    .collect(),
                as_new: *as_new,
                include_connectors: *include_connectors,
            }];
            commands.push(Command::SetZOrder {
                diagram: guid(diagram),
                elements: aliases.iter().map(|a| Ref::Alias(a.clone())).collect(),
                order: ZOrder::BringToTop,
            });
            if let Some(from) = cut_from.as_deref().filter(|f| f != diagram) {
                commands.insert(
                    0,
                    Command::RemoveFromDiagram {
                        diagram: guid(from),
                        elements: elements.iter().map(|e| guid(&e.element)).collect(),
                    },
                );
            }
            let n = elements.len();
            let what = if n == 1 {
                "element".to_owned()
            } else {
                format!("{n} elements")
            };
            let name = if cut_from.is_some() {
                format!("Move {what} to diagram")
            } else if *as_new {
                format!("Paste {what} as new")
            } else {
                format!("Paste {what}")
            };
            (name, commands)
        }
        EditOp::DropAs {
            owner,
            element,
            child,
            sequence,
            name,
            place,
        } => {
            let source = Resolver::new(session.model(), None).element(&guid(element))?;
            let element_type = if *child {
                source.element_type.to_string()
            } else if *sequence {
                "Sequence".to_owned()
            } else {
                "Object".to_owned()
            };
            let name = match name.as_deref().map(str::trim) {
                Some(n) if !n.is_empty() => n.to_owned(),
                _ => q.default_element_name(&guid(owner), &element_type)?,
            };
            let mut commands = vec![Command::CreateElement {
                owner: guid(owner),
                spec: ElementSpec::new(ElementType::parse(&element_type), name.clone()),
                local: Some("new".into()),
            }];
            if *child {
                commands.push(Command::CreateConnector {
                    connector_type: ConnectorType::Generalization,
                    source: Ref::Alias("new".into()),
                    target: guid(element),
                    name: String::new(),
                    stereotypes: Vec::new(),
                    direction: None,
                    source_end: EndSpec::default(),
                    target_end: EndSpec::default(),
                    guard: String::new(),
                    notes: String::new(),
                    local: None,
                });
            } else {
                commands.push(Command::UpdateElement {
                    element: Ref::Alias("new".into()),
                    patch: ElementPatch {
                        classifier: Some(guid(element)),
                        ..ElementPatch::default()
                    },
                });
            }
            commands.push(Command::AddToDiagram {
                diagram: guid(&place.diagram),
                elements: vec![Placement {
                    element: Ref::Alias("new".into()),
                    x: Some(place.x),
                    y: Some(place.y),
                    width: place.width,
                    height: place.height,
                    inside: None,
                    operand: None,
                    covers: Vec::new(),
                }],
            });
            commands.push(Command::SetZOrder {
                diagram: guid(&place.diagram),
                elements: vec![Ref::Alias("new".into())],
                order: ZOrder::BringToTop,
            });
            (format!("Create {element_type} {name}"), commands)
        }
        EditOp::CopyInBrowser { item, parent } => (
            "Copy element".to_owned(),
            vec![Command::DuplicateElement {
                element: guid(item),
                owner: guid(parent),
                local: Some("copy".into()),
            }],
        ),
        EditOp::CreateLinked {
            owner,
            element_type,
            element_stereotype,
            place,
            source,
            connector_type,
            connector_stereotype,
            aggregation: aggregate,
            directed,
        } => {
            let name = q.default_element_name(&guid(owner), element_type)?;
            let mut spec = ElementSpec::new(ElementType::parse(element_type), name.clone());
            spec.stereotypes = element_stereotype.iter().cloned().collect();
            let commands = vec![
                Command::CreateElement {
                    owner: guid(owner),
                    spec,
                    local: Some("new".into()),
                },
                Command::AddToDiagram {
                    diagram: guid(&place.diagram),
                    elements: vec![Placement {
                        element: Ref::Alias("new".into()),
                        x: Some(place.x),
                        y: Some(place.y),
                        width: place.width,
                        height: place.height,
                        inside: None,
                        operand: None,
                        covers: Vec::new(),
                    }],
                },
                Command::SetZOrder {
                    diagram: guid(&place.diagram),
                    elements: vec![Ref::Alias("new".into())],
                    order: ZOrder::BringToTop,
                },
                Command::CreateConnector {
                    connector_type: ConnectorType::parse(connector_type),
                    source: guid(source),
                    target: Ref::Alias("new".into()),
                    name: String::new(),
                    stereotypes: connector_stereotype.iter().cloned().collect(),
                    direction: directed.then_some(Direction::SourceToDestination),
                    source_end: EndSpec::default(),
                    target_end: EndSpec {
                        aggregation: aggregate.as_deref().map(aggregation).transpose()?,
                        ..EndSpec::default()
                    },
                    guard: String::new(),
                    notes: String::new(),
                    local: Some("link".into()),
                },
            ];
            (format!("Create {element_type} {name}"), commands)
        }
        EditOp::Autosize { diagram, elements } => (
            "Autosize".to_owned(),
            vec![Command::Autosize {
                diagram: guid(diagram),
                elements: guids(elements),
            }],
        ),
        EditOp::SpaceEvenly {
            diagram,
            elements,
            horizontal,
        } => (
            if *horizontal {
                "Space evenly horizontally"
            } else {
                "Space evenly vertically"
            }
            .to_owned(),
            vec![Command::SpaceEvenly {
                diagram: guid(diagram),
                elements: guids(elements),
                horizontal: *horizontal,
            }],
        ),
        EditOp::MoveMessage {
            connector,
            y,
            reorder,
        } => (
            "Move message".to_owned(),
            vec![Command::MoveMessage {
                connector: guid(connector),
                y: Some(*y),
                reorder: *reorder,
                before: None,
                after: None,
            }],
        ),
        EditOp::MoveLabel {
            diagram,
            connector,
            slot,
            dx,
            dy,
        } => (
            "Move label".to_owned(),
            vec![Command::SetLinkLabel {
                diagram: guid(diagram),
                connector: guid(connector),
                slot: stored_slot(views, diagram, connector, *slot),
                moved_by: Some((*dx, *dy)),
                reset: false,
                hidden: None,
            }],
        ),
        EditOp::ResetLabel {
            diagram,
            connector,
            slot,
        } => (
            "Reset label position".to_owned(),
            vec![Command::SetLinkLabel {
                diagram: guid(diagram),
                connector: guid(connector),
                slot: stored_slot(views, diagram, connector, *slot),
                moved_by: None,
                reset: true,
                hidden: None,
            }],
        ),
        EditOp::SetLabelVisibility {
            diagram,
            connectors,
            slot,
            hidden,
        } => {
            let mut commands = Vec::new();
            for connector in connectors {
                if let Some(slot) = slot {
                    commands.push(Command::SetLinkLabel {
                        diagram: guid(diagram),
                        connector: guid(connector),
                        slot: stored_slot(views, diagram, connector, *slot),
                        moved_by: None,
                        reset: false,
                        hidden: Some(*hidden),
                    });
                } else {
                    // Every label: the link's own flag, and each slot shown
                    // again when showing all.
                    commands.push(Command::SetDiagramLink {
                        diagram: guid(diagram),
                        connector: guid(connector),
                        hidden: None,
                        line_style: None,
                        waypoints: None,
                        labels_hidden: Some(*hidden),
                    });
                    if !*hidden {
                        for slot in oa_model::codec::LabelSlot::ALL {
                            commands.push(Command::SetLinkLabel {
                                diagram: guid(diagram),
                                connector: guid(connector),
                                slot,
                                moved_by: None,
                                reset: false,
                                hidden: Some(false),
                            });
                        }
                    }
                }
            }
            (
                if *hidden {
                    "Hide labels"
                } else {
                    "Show labels"
                }
                .to_owned(),
                commands,
            )
        }
        EditOp::LayoutDiagram { diagram, elements } => (
            if elements.is_empty() {
                "Layout diagram".to_owned()
            } else {
                "Layout selected elements".to_owned()
            },
            vec![Command::LayoutDiagram {
                diagram: guid(diagram),
                elements: guids(elements),
                options: LayoutSpec::default(),
            }],
        ),
        EditOp::SetLineStyle {
            diagram,
            connectors,
            style,
        } => (
            "Set line style".to_owned(),
            connectors
                .iter()
                .map(|c| Command::SetDiagramLink {
                    diagram: guid(diagram),
                    connector: guid(c),
                    hidden: None,
                    line_style: Some((*style).into()),
                    // Routed and tree styles place their own bends.
                    waypoints: (*style != LineStyle::CustomLine).then(Vec::new),
                    labels_hidden: None,
                })
                .collect(),
        ),
        EditOp::SetWaypoints {
            diagram,
            connector,
            points,
        } => {
            let reversed = views
                .with(diagram, |v| {
                    v.index
                        .links
                        .iter()
                        .any(|l| l.connector.to_string() == *connector && l.reversed)
                })
                .unwrap_or(false);
            let mut stored: Vec<DiagramPoint> = points
                .iter()
                .map(|p| DiagramPoint { x: p[0], y: p[1] })
                .collect();
            if reversed {
                stored.reverse();
            }
            (
                "Edit line points".to_owned(),
                vec![Command::SetDiagramLink {
                    diagram: guid(diagram),
                    connector: guid(connector),
                    hidden: None,
                    line_style: Some(StoredLineStyle::Custom),
                    waypoints: Some(stored),
                    labels_hidden: None,
                }],
            )
        }
        EditOp::Reattach {
            diagram,
            connector,
            end,
            element,
        } => {
            let (source, target) = match stored_end(views, diagram, connector, *end) {
                End::Source => (Some(guid(element)), None),
                End::Target => (None, Some(guid(element))),
            };
            (
                "Reattach connector".to_owned(),
                vec![Command::SetConnectorEnds {
                    connector: guid(connector),
                    source,
                    target,
                }],
            )
        }
        EditOp::ReverseConnector { connector } => (
            "Reverse direction".to_owned(),
            vec![Command::ReverseConnector {
                connector: guid(connector),
            }],
        ),
        EditOp::UpdateConnector { connector, fields } => (
            "Edit connector properties".to_owned(),
            vec![Command::UpdateConnector {
                connector: guid(connector),
                patch: ConnectorPatch {
                    name: fields.name.clone(),
                    notes: fields.notes.clone(),
                    direction: fields.direction.as_deref().map(Direction::parse),
                    guard: fields.guard.clone(),
                    source: fields.source.as_ref().map(end_spec).transpose()?,
                    target: fields.target.as_ref().map(end_spec).transpose()?,
                },
            }],
        ),
        EditOp::SetAppearance {
            diagram,
            elements,
            fill,
            line,
            font,
            line_width,
        } => {
            let mut commands = Vec::new();
            for element in elements {
                let mut a = appearance_of(session, diagram, element)?;
                if let Some(c) = fill {
                    a.fill = colour(c)?;
                }
                if let Some(c) = line {
                    a.line_color = colour(c)?;
                }
                if let Some(c) = font {
                    a.font_color = colour(c)?;
                }
                if let Some(w) = line_width {
                    if !(0..=5).contains(w) {
                        return Err(invalid("A border width is 1 to 5 pixels."));
                    }
                    a.line_width = (*w > 0).then_some(*w);
                }
                commands.push(Command::SetAppearance {
                    diagram: guid(diagram),
                    element: guid(element),
                    appearance: a,
                });
            }
            ("Set appearance".to_owned(), commands)
        }
        EditOp::SetLinkAppearance {
            diagram,
            connectors,
            color,
            width,
        } => {
            let appearance = LinkAppearance {
                color: colour(color)?,
                width: (*width > 0).then_some(*width),
            };
            (
                "Set connector appearance".to_owned(),
                connectors
                    .iter()
                    .map(|c| Command::SetLinkAppearance {
                        diagram: guid(diagram),
                        connector: guid(c),
                        appearance,
                    })
                    .collect(),
            )
        }
        EditOp::SetDiagramOptions {
            diagram,
            options: o,
        } => (
            "Set diagram options".to_owned(),
            vec![Command::SetDiagramOptions {
                diagram: guid(diagram),
                options: DiagramOptionsPatch {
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
                    parameters: o.parameters.as_deref().map(parameters).transpose()?,
                    suppress_connector_labels: o.suppress_connector_labels,
                },
            }],
        ),
        EditOp::AddAttribute {
            owner,
            name,
            type_name,
        } => (
            format!("Add attribute {name}"),
            vec![Command::AddAttribute {
                owner: guid(owner),
                spec: AttributeSpec {
                    name: name.clone(),
                    type_name: type_name.clone(),
                    local: Some("new".into()),
                    ..AttributeSpec::default()
                },
                position: None,
            }],
        ),
        EditOp::UpdateAttribute { attribute, fields } => (
            "Edit attribute".to_owned(),
            vec![Command::UpdateAttribute {
                attribute: guid(attribute),
                patch: AttributePatch {
                    name: fields.name.clone(),
                    type_name: fields.type_name.clone(),
                    scope: fields.scope.clone(),
                    default: fields.default.clone(),
                    is_static: fields.is_static,
                    is_const: fields.is_const,
                    is_derived: fields.is_derived,
                    multiplicity: fields.multiplicity.clone(),
                    notes: fields.notes.clone(),
                    ..AttributePatch::default()
                },
            }],
        ),
        EditOp::AddOperation {
            owner,
            name,
            return_type,
        } => (
            format!("Add operation {name}"),
            vec![Command::AddOperation {
                owner: guid(owner),
                spec: OperationSpec {
                    name: name.clone(),
                    return_type: Some(return_type.clone()).filter(|r| !r.is_empty()),
                    local: Some("new".into()),
                    ..OperationSpec::default()
                },
                position: None,
            }],
        ),
        EditOp::UpdateOperation { operation, fields } => (
            "Edit operation".to_owned(),
            vec![Command::UpdateOperation {
                operation: guid(operation),
                patch: OperationPatch {
                    name: fields.name.clone(),
                    return_type: fields.return_type.clone(),
                    scope: fields.scope.clone(),
                    is_static: fields.is_static,
                    is_abstract: fields.is_abstract,
                    is_query: fields.is_query,
                    notes: fields.notes.clone(),
                    ..OperationPatch::default()
                },
            }],
        ),
        EditOp::AddParameter {
            operation,
            name,
            type_name,
        } => (
            format!("Add parameter {name}"),
            vec![Command::AddParameter {
                operation: guid(operation),
                spec: ParameterSpec {
                    name: name.clone(),
                    type_name: type_name.clone(),
                    ..ParameterSpec::default()
                },
                position: None,
            }],
        ),
        EditOp::UpdateParameter { parameter, fields } => (
            "Edit parameter".to_owned(),
            vec![Command::UpdateParameter {
                parameter: guid(parameter),
                patch: ParameterPatch {
                    name: fields.name.clone(),
                    type_name: fields.type_name.clone(),
                    kind: fields.kind.clone(),
                    default: fields.default.clone(),
                    notes: None,
                },
            }],
        ),
        EditOp::ReorderFeature { feature, position } => (
            "Reorder feature".to_owned(),
            vec![Command::ReorderFeature {
                feature: guid(feature),
                position: *position,
            }],
        ),
        EditOp::SetTag {
            owner,
            end,
            name,
            value,
        } => (
            format!("Set tagged value {name}"),
            vec![Command::SetTaggedValue {
                owner: guid(owner),
                end: end_of(*end),
                name: name.clone(),
                value: value.clone(),
            }],
        ),
        EditOp::RemoveTag { owner, end, name } => (
            format!("Remove tagged value {name}"),
            vec![Command::RemoveTaggedValue {
                owner: guid(owner),
                end: end_of(*end),
                name: name.clone(),
            }],
        ),
        EditOp::MoveInBrowser {
            item,
            parent,
            position,
        } => (
            "Move in Browser".to_owned(),
            move_in_browser(session, item, parent, *position)?,
        ),
    })
}

/// Runs an edit as one undo step.
///
/// # Errors
///
/// Fails, changing nothing, when no project is open, it is read only, or
/// the edit breaks a model rule; the message says why.
pub fn run(workspace: &mut Workspace, views: &ViewCache, op: &EditOp) -> BridgeResult<EditResult> {
    let project = workspace.writable()?;
    let (name, commands) = plan(&project.session, views, op)?;
    if commands.is_empty() {
        return Ok(EditResult {
            step: String::new(),
            created: Vec::new(),
        });
    }
    let outcome = project.session.execute_batch(&name, &commands)?;
    Ok(EditResult {
        step: if outcome.changes.is_empty() {
            String::new()
        } else {
            outcome.step
        },
        created: outcome
            .created
            .into_iter()
            .map(|c| Created {
                kind: c.kind,
                guid: c.guid.to_string(),
                name: c.name,
            })
            .collect(),
    })
}
