// Generated from apps/desktop/src-tauri/src by ts-rs. Do not edit.

export type BridgeErrorKind = "noProject" | "readOnly" | "openFailed" | "invalid" | "notFound" | "storage" | "internal";

export type BridgeError = {
/**
 * The failure class.
 */
kind: BridgeErrorKind,
/**
 * Message for the user.
 */
message: string, };

export type ProjectInfo = {
/**
 * Full path of the project file.
 */
path: string,
/**
 * File name without the folder, for the title bar.
 */
fileName: string,
/**
 * Name of the first model root.
 */
name: string,
/**
 * `qea` or `qeax`.
 */
format: string,
/**
 * Opened read only: no command changes the model.
 */
readOnly: boolean, };

export type History = {
/**
 * Undoable step names, newest first.
 */
undo: Array<string>,
/**
 * Redoable step names, newest first.
 */
redo: Array<string>, };

export type BrowserChange = {
/**
 * GUID of the item.
 */
item: string,
/**
 * GUID of the package or element it is listed under; `""` for a
 * model root.
 */
parent: string, };

export type ProjectChanged = {
/**
 * Model revision after the change; renderings older than it are stale.
 */
revision: number,
/**
 * The names of the steps, oldest first.
 */
steps: Array<string>,
/**
 * `execute`, `undo` or `redo` of the last step.
 */
origin: string,
/**
 * Packages, elements, features or diagrams were created, deleted or
 * changed, so the Browser may show something else.
 */
structure: boolean,
/**
 * The Browser items that were created or changed, with the node they
 * are listed under now, so the Browser reads again only the levels
 * that show them; `null` when items were deleted, and every loaded
 * level must be read again.
 */
browser: Array<BrowserChange> | null,
/**
 * The history after the change.
 */
history: History, };

export type TreeItem = {
/**
 * `package`, `element`, `diagram`, `attribute` or `operation`.
 */
kind: string,
/**
 * GUID.
 */
guid: string,
/**
 * Name.
 */
name: string,
/**
 * Element or diagram type, `Package`, or the feature type.
 */
typeName: string,
/**
 * First stereotype.
 */
stereotype: string,
/**
 * Scope of an element or feature.
 */
scope: string,
/**
 * Number of children.
 */
childCount: number, };

export type TreeMatch = {
/**
 * The node.
 */
item: TreeItem,
/**
 * Ancestor GUIDs, root first.
 */
ancestors: Array<string>, };

export type DiagramTypeInfo = {
/**
 * Stored type name.
 */
name: string,
/**
 * Name shown to users.
 */
label: string,
/**
 * `true` when the Toolbox has pages of its own for the type, so its
 * elements can be drawn.
 */
hasTools: boolean, };
