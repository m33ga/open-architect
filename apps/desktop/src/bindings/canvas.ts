// Generated from apps/desktop/src-tauri/src by ts-rs. Do not edit.

export type Handle = "topLeft" | "top" | "topRight" | "right" | "bottomRight" | "bottom" | "bottomLeft" | "left";

export type ConnectorEndName = "source" | "target";

export type CanvasHit = { "kind": "element",
/**
 * Element GUID (the package's element for a package).
 */
element: string,
/**
 * Package GUID when the element is a package.
 */
package: string | null, } | { "kind": "connector",
/**
 * Connector GUID.
 */
connector: string,
/**
 * The segment that was hit, counted from the drawn source.
 */
segment: number, } | { "kind": "label",
/**
 * Connector GUID.
 */
connector: string, } | { "kind": "handle",
/**
 * Element GUID.
 */
element: string,
/**
 * Which handle.
 */
handle: Handle, } | { "kind": "lineEnd",
/**
 * Connector GUID.
 */
connector: string,
/**
 * Which end of the drawn line; see `ConnectorGeometry::reversed`.
 */
end: ConnectorEndName, } | { "kind": "bendPoint",
/**
 * Connector GUID.
 */
connector: string,
/**
 * Position in the drawn waypoint order.
 */
index: number, };

export type Box2 = {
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

export type HandleBox = {
/**
 * Which handle.
 */
handle: Handle,
/**
 * Where it is drawn.
 */
rect: Box2, };

export type ElementGeometry = {
/**
 * Element GUID.
 */
element: string,
/**
 * Package GUID when the element is a package.
 */
package: string | null,
/**
 * Stored element type.
 */
elementType: string,
/**
 * Bounds as drawn.
 */
rect: Box2,
/**
 * Smallest width and height (FR-VIS-151).
 */
minWidth: number,
/**
 * See `min_width`.
 */
minHeight: number,
/**
 * The eight tracking handles (FR-VIS-101).
 */
handles: Array<HandleBox>, };

export type ConnectorGeometry = {
/**
 * Connector GUID.
 */
connector: string,
/**
 * Stored connector type.
 */
connectorType: string,
/**
 * The drawn line, from the drawn source to the drawn target.
 */
points: Array<[number, number]>,
/**
 * The user line points in drawn order.
 */
waypoints: Array<[number, number]>,
/**
 * GUID of the element at the drawn source.
 */
source: string,
/**
 * GUID of the element at the drawn target.
 */
target: string,
/**
 * `true` when the line is drawn from the stored target to the stored
 * source (an aggregation stored at its source end).
 */
reversed: boolean,
/**
 * Bounds of the labels.
 */
labels: Array<Box2>, };

export type Items = {
/**
 * Element GUIDs, back to front.
 */
elements: Array<string>,
/**
 * Connector GUIDs.
 */
connectors: Array<string>, };

export type SelectionGeometry = {
/**
 * Selected elements, back to front.
 */
elements: Array<ElementGeometry>,
/**
 * Selected connectors.
 */
connectors: Array<ConnectorGeometry>, };

export type ToolKind = "element" | "connector";

export type Tool = {
/**
 * Stable identifier.
 */
id: string,
/**
 * Label.
 */
label: string,
/**
 * Icon key.
 */
icon: string,
/**
 * `element` or `connector`.
 */
kind: ToolKind,
/**
 * Stored element or connector type.
 */
typeName: string,
/**
 * Stereotype applied on creation.
 */
stereotype: string | null,
/**
 * Aggregation set on a new connector's target end.
 */
aggregation: string | null,
/**
 * A new connector is directed from source to target.
 */
directed: boolean, };

export type ToolPage = {
/**
 * Stable identifier.
 */
id: string,
/**
 * Title.
 */
name: string,
/**
 * Tools.
 */
tools: Array<Tool>, };
