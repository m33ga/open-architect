// Generated from apps/desktop/src-tauri/src by ts-rs. Do not edit.

import type { ConnectorEndName, LabelSlotName } from "./canvas";

export type PlaceOn = {
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Left edge.
 */
x: number,
/**
 * Top edge.
 */
y: number,
/**
 * Width; the type's default when `null`.
 */
width: number | null,
/**
 * Height; the type's default when `null`.
 */
height: number | null, };

export type ObjectBounds = {
/**
 * Element GUID.
 */
element: string,
/**
 * Left edge.
 */
x: number,
/**
 * Top edge.
 */
y: number,
/**
 * Width.
 */
w: number,
/**
 * Height.
 */
h: number, };

export type PasteItem = {
/**
 * GUID of the copied element.
 */
element: string,
/**
 * Left edge on the target diagram.
 */
x: number,
/**
 * Top edge on the target diagram.
 */
y: number,
/**
 * Name of the new element when pasting as new; `null` keeps the name.
 */
name: string | null, };

export type LineStyle = "direct" | "autoRouting" | "customLine" | "treeVertical" | "treeHorizontal" | "lateralVertical" | "lateralHorizontal" | "orthogonalSquare" | "orthogonalRounded";

export type ZOrderChange = "bringForward" | "sendBackward" | "bringToTop" | "sendToBottom";

export type ArrangeChange = "alignLeft" | "alignRight" | "alignTop" | "alignBottom" | "alignCentersVertically" | "alignCentersHorizontally" | "sameWidth" | "sameHeight" | "sameSize";

export type ElementFields = {
/**
 * Name.
 */
name: string | null,
/**
 * Alias.
 */
alias: string | null,
/**
 * Notes.
 */
notes: string | null,
/**
 * Status.
 */
status: string | null,
/**
 * Scope (`Public`, `Protected`, `Private`, `Package`).
 */
scope: string | null,
/**
 * Keywords.
 */
keywords: string | null,
/**
 * Version.
 */
version: string | null,
/**
 * Phase.
 */
phase: string | null,
/**
 * Author.
 */
author: string | null,
/**
 * Abstract flag.
 */
isAbstract: boolean | null,
/**
 * Leaf flag.
 */
isLeaf: boolean | null,
/**
 * Root flag.
 */
isRoot: boolean | null,
/**
 * Active flag.
 */
isActive: boolean | null, };

export type AttributeFields = {
/**
 * Name.
 */
name: string | null,
/**
 * Type name.
 */
typeName: string | null,
/**
 * Scope.
 */
scope: string | null,
/**
 * Initial value.
 */
default: string | null,
/**
 * Multiplicity `lower..upper`.
 */
multiplicity: string | null,
/**
 * Static flag.
 */
isStatic: boolean | null,
/**
 * Constant flag.
 */
isConst: boolean | null,
/**
 * Derived flag.
 */
isDerived: boolean | null,
/**
 * Notes.
 */
notes: string | null, };

export type OperationFields = {
/**
 * Name.
 */
name: string | null,
/**
 * Return type.
 */
returnType: string | null,
/**
 * Scope.
 */
scope: string | null,
/**
 * Static flag.
 */
isStatic: boolean | null,
/**
 * Abstract flag.
 */
isAbstract: boolean | null,
/**
 * Query flag.
 */
isQuery: boolean | null,
/**
 * Notes.
 */
notes: string | null, };

export type ParameterFields = {
/**
 * Name.
 */
name: string | null,
/**
 * Type name.
 */
typeName: string | null,
/**
 * Direction: `in`, `out`, `inout`, `return`.
 */
kind: string | null,
/**
 * Default value.
 */
default: string | null, };

export type EndFields = {
/**
 * Role name.
 */
role: string | null,
/**
 * Multiplicity.
 */
multiplicity: string | null,
/**
 * `none`, `shared` or `composite`.
 */
aggregation: string | null,
/**
 * `Navigable`, `Non-Navigable` or `Unspecified`.
 */
navigability: string | null,
/**
 * Access (`Public`, ...).
 */
access: string | null,
/**
 * Ordered.
 */
ordered: boolean | null, };

export type ConnectorFields = {
/**
 * Name.
 */
name: string | null,
/**
 * Notes.
 */
notes: string | null,
/**
 * `Unspecified`, `Source -> Destination`, `Destination -> Source` or
 * `Bi-Directional`.
 */
direction: string | null,
/**
 * Guard.
 */
guard: string | null,
/**
 * Source end.
 */
source: EndFields | null,
/**
 * Target end.
 */
target: EndFields | null, };

export type DiagramOptionFields = {
/**
 * Use Alias if Available.
 */
useAlias: boolean | null,
/**
 * Show Element Stereotypes.
 */
showElementStereotypes: boolean | null,
/**
 * Attributes compartment.
 */
showAttributes: boolean | null,
/**
 * Operations compartment.
 */
showOperations: boolean | null,
/**
 * Notes compartment.
 */
showNotes: boolean | null,
/**
 * Tags compartment.
 */
showTags: boolean | null,
/**
 * Constraints compartment.
 */
showConstraints: boolean | null,
/**
 * Package contents.
 */
showPackageContents: boolean | null,
/**
 * "(from Package)" labels.
 */
showForeign: boolean | null,
/**
 * Qualifiers and visibility indicators.
 */
showQualifiers: boolean | null,
/**
 * Feature stereotypes.
 */
showFeatureStereotypes: boolean | null,
/**
 * Operation return types.
 */
showReturnType: boolean | null,
/**
 * Property strings.
 */
showPropertyString: boolean | null,
/**
 * Suppress brackets of operations without parameters.
 */
suppressBrackets: boolean | null,
/**
 * Public features.
 */
showPublic: boolean | null,
/**
 * Protected features.
 */
showProtected: boolean | null,
/**
 * Private features.
 */
showPrivate: boolean | null,
/**
 * Package features.
 */
showPackage: boolean | null,
/**
 * Attribute types (`false`: Name Only).
 */
attributeTypes: boolean | null,
/**
 * `none`, `typeOnly`, `fullDetails` or `nameOnly`.
 */
parameters: string | null,
/**
 * Suppress all connector labels.
 */
suppressConnectorLabels: boolean | null, };

export type EditOp = { "op": "createPackage",
/**
 * Parent package GUID.
 */
parent: string,
/**
 * Name.
 */
name: string, } | { "op": "createDiagram",
/**
 * Owning package or element GUID.
 */
owner: string,
/**
 * Stored diagram type.
 */
diagramType: string,
/**
 * Name.
 */
name: string, } | { "op": "createElement",
/**
 * Owning package or element GUID.
 */
owner: string,
/**
 * Stored element type.
 */
elementType: string,
/**
 * Stored subtype that selects the notation (a pseudostate's kind,
 * a Value Lifeline).
 */
subtype: number | null,
/**
 * Stereotype to apply.
 */
stereotype: string | null,
/**
 * Name; the default `<Type><n>` when `null` (FR-DGM-262).
 */
name: string | null,
/**
 * Where to place it.
 */
place: PlaceOn | null, } | { "op": "addToDiagram",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Elements and their positions.
 */
elements: Array<ObjectBounds>, } | { "op": "createConnector",
/**
 * Stored connector type.
 */
connectorType: string,
/**
 * Stereotype to apply.
 */
stereotype: string | null,
/**
 * Target end aggregation: `shared` or `composite`.
 */
aggregation: string | null,
/**
 * Directed from source to target.
 */
directed: boolean,
/**
 * Source element GUID.
 */
source: string,
/**
 * Target element GUID.
 */
target: string,
/**
 * Diagram the connector is drawn on, for its bend points.
 */
diagram: string | null,
/**
 * Bend points inserted while drawing (FR-DGM-489).
 */
waypoints: Array<[number, number]>,
/**
 * Where the drawing started on a sequence diagram: a Message goes
 * in at that height and pushes the Messages below it down, as in
 * Enterprise Architect; below the others when `null`.
 */
atY: number | null, } | { "op": "moveMessage",
/**
 * Connector GUID.
 */
connector: string,
/**
 * The new height, y down.
 */
y: number,
/**
 * Let it pass other Messages (Shift held, FR-UML-195).
 */
reorder: boolean, } | { "op": "rename",
/**
 * GUID.
 */
item: string,
/**
 * New name.
 */
name: string, } | { "op": "updateElement",
/**
 * Element GUID.
 */
element: string,
/**
 * Changes.
 */
fields: ElementFields, } | { "op": "updateElements",
/**
 * Element GUIDs.
 */
elements: Array<string>,
/**
 * Changes.
 */
fields: ElementFields, } | { "op": "updatePackage",
/**
 * Package GUID.
 */
package: string,
/**
 * Name.
 */
name: string | null,
/**
 * Notes.
 */
notes: string | null,
/**
 * Version.
 */
version: string | null, } | { "op": "updateDiagram",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Name.
 */
name: string | null,
/**
 * Notes.
 */
notes: string | null,
/**
 * Version.
 */
version: string | null, } | { "op": "setStereotypes",
/**
 * GUID.
 */
item: string,
/**
 * Connector end, for role stereotypes.
 */
end: ConnectorEndName | null,
/**
 * Stereotypes, first is the primary.
 */
stereotypes: Array<string>, } | { "op": "deleteFromModel",
/**
 * GUIDs of packages, elements, diagrams, connectors or features.
 */
items: Array<string>, } | { "op": "removeFromDiagram",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Element GUIDs.
 */
elements: Array<string>, } | { "op": "hideConnectors",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Connector GUIDs.
 */
connectors: Array<string>, } | { "op": "moveObjects",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * New bounds.
 */
objects: Array<ObjectBounds>,
/**
 * Step name: "Move" or "Resize".
 */
name: string, } | { "op": "setZOrder",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Element GUIDs.
 */
elements: Array<string>,
/**
 * The change.
 */
change: ZOrderChange, } | { "op": "arrange",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Element GUIDs.
 */
elements: Array<string>,
/**
 * Context element GUID.
 */
context: string,
/**
 * The change.
 */
change: ArrangeChange, } | { "op": "paste",
/**
 * Target diagram GUID.
 */
diagram: string,
/**
 * Diagram the elements were copied from, for their sizes.
 */
source: string | null,
/**
 * Elements and their positions.
 */
elements: Array<PasteItem>,
/**
 * Create copies instead of placing the elements themselves.
 */
asNew: boolean,
/**
 * With `as_new`, copy the connectors between copied elements.
 */
includeConnectors: boolean,
/**
 * A cut: remove the elements from this diagram in the same step.
 */
cutFrom: string | null, } | { "op": "dropAs",
/**
 * Owning package or element GUID of the new element.
 */
owner: string,
/**
 * The dropped element.
 */
element: string,
/**
 * A specialization instead of an instance.
 */
child: boolean,
/**
 * The diagram is a sequence diagram.
 */
sequence: boolean,
/**
 * Name of the new element; a default name when `null`.
 */
name: string | null,
/**
 * Where to place it.
 */
place: PlaceOn, } | { "op": "copyInBrowser",
/**
 * The element.
 */
item: string,
/**
 * The new owner.
 */
parent: string, } | { "op": "createLinked",
/**
 * Owning package or element GUID of the new element.
 */
owner: string,
/**
 * Stored element type.
 */
elementType: string,
/**
 * Stereotype of the new element.
 */
elementStereotype: string | null,
/**
 * Where to place it.
 */
place: PlaceOn,
/**
 * The existing element the connector starts at.
 */
source: string,
/**
 * Stored connector type.
 */
connectorType: string,
/**
 * Connector stereotype.
 */
connectorStereotype: string | null,
/**
 * Target end aggregation: shared or composite.
 */
aggregation: string | null,
/**
 * Directed from source to target.
 */
directed: boolean, } | { "op": "autosize",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Element GUIDs.
 */
elements: Array<string>, } | { "op": "spaceEvenly",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Element GUIDs.
 */
elements: Array<string>,
/**
 * Left to right instead of top to bottom.
 */
horizontal: boolean, } | { "op": "moveLabel",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Connector GUID.
 */
connector: string,
/**
 * The label as drawn.
 */
slot: LabelSlotName,
/**
 * Horizontal move in pixels.
 */
dx: number,
/**
 * Vertical move in pixels, y down.
 */
dy: number, } | { "op": "setLabelVisibility",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Connector GUIDs.
 */
connectors: Array<string>,
/**
 * The label as drawn; every label when `null`.
 */
slot: LabelSlotName | null,
/**
 * Hide instead of show.
 */
hidden: boolean, } | { "op": "resetLabel",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Connector GUID.
 */
connector: string,
/**
 * The label as drawn.
 */
slot: LabelSlotName, } | { "op": "layoutDiagram",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Element GUIDs to lay out; the whole diagram when empty.
 */
elements: Array<string>, } | { "op": "setLineStyle",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Connector GUIDs.
 */
connectors: Array<string>,
/**
 * The style.
 */
style: LineStyle, } | { "op": "setWaypoints",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Connector GUID.
 */
connector: string,
/**
 * Points in drawn order.
 */
points: Array<[number, number]>, } | { "op": "reattach",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Connector GUID.
 */
connector: string,
/**
 * The drawn end.
 */
end: ConnectorEndName,
/**
 * The new element GUID.
 */
element: string, } | { "op": "reverseConnector",
/**
 * Connector GUID.
 */
connector: string, } | { "op": "updateConnector",
/**
 * Connector GUID.
 */
connector: string,
/**
 * Changes.
 */
fields: ConnectorFields, } | { "op": "setAppearance",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Element GUIDs.
 */
elements: Array<string>,
/**
 * Fill colour `#RRGGBB`.
 */
fill: string | null,
/**
 * Border colour `#RRGGBB`.
 */
line: string | null,
/**
 * Font colour `#RRGGBB`.
 */
font: string | null,
/**
 * Border width 1 to 5; 0 returns to the default.
 */
lineWidth: number | null, } | { "op": "setLinkAppearance",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Connector GUIDs.
 */
connectors: Array<string>,
/**
 * Colour `#RRGGBB`; empty for the default.
 */
color: string,
/**
 * Width 1 to 5; 0 for the default.
 */
width: number, } | { "op": "setDiagramOptions",
/**
 * Diagram GUID.
 */
diagram: string,
/**
 * Changes.
 */
options: DiagramOptionFields, } | { "op": "addAttribute",
/**
 * Owner GUID.
 */
owner: string,
/**
 * Name.
 */
name: string,
/**
 * Type.
 */
typeName: string, } | { "op": "updateAttribute",
/**
 * Attribute GUID.
 */
attribute: string,
/**
 * Changes.
 */
fields: AttributeFields, } | { "op": "addOperation",
/**
 * Owner GUID.
 */
owner: string,
/**
 * Name.
 */
name: string,
/**
 * Return type.
 */
returnType: string, } | { "op": "updateOperation",
/**
 * Operation GUID.
 */
operation: string,
/**
 * Changes.
 */
fields: OperationFields, } | { "op": "addParameter",
/**
 * Operation GUID.
 */
operation: string,
/**
 * Name.
 */
name: string,
/**
 * Type.
 */
typeName: string, } | { "op": "updateParameter",
/**
 * Parameter GUID.
 */
parameter: string,
/**
 * Changes.
 */
fields: ParameterFields, } | { "op": "reorderFeature",
/**
 * Feature GUID.
 */
feature: string,
/**
 * New position.
 */
position: number, } | { "op": "setTag",
/**
 * Owner GUID.
 */
owner: string,
/**
 * Connector end for role tags.
 */
end: ConnectorEndName | null,
/**
 * Tag name.
 */
name: string,
/**
 * Value.
 */
value: string, } | { "op": "removeTag",
/**
 * Owner GUID.
 */
owner: string,
/**
 * Connector end for role tags.
 */
end: ConnectorEndName | null,
/**
 * Tag name.
 */
name: string, } | { "op": "moveInBrowser",
/**
 * GUID of the moved package, element or diagram.
 */
item: string,
/**
 * New parent package or element GUID.
 */
parent: string,
/**
 * Position among the siblings of the same kind.
 */
position: number | null, };

export type Created = {
/**
 * `package`, `element`, `diagram`, `connector`, ...
 */
kind: string,
/**
 * GUID.
 */
guid: string,
/**
 * Name.
 */
name: string, };

export type EditResult = {
/**
 * The step name in the undo history; empty when nothing changed.
 */
step: string,
/**
 * Created items.
 */
created: Array<Created>, };
