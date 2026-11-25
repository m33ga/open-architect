// Generated from apps/desktop/src-tauri/src by ts-rs. Do not edit.

export type Tag = {
/**
 * Name.
 */
name: string,
/**
 * Value.
 */
value: string, };

export type ParameterInfo = {
/**
 * GUID.
 */
guid: string,
/**
 * Name.
 */
name: string,
/**
 * Type.
 */
typeName: string,
/**
 * Direction.
 */
kind: string,
/**
 * Default value.
 */
default: string, };

export type AttributeInfo = {
/**
 * GUID.
 */
guid: string,
/**
 * Name.
 */
name: string,
/**
 * Type.
 */
typeName: string,
/**
 * Scope.
 */
scope: string,
/**
 * Initial value.
 */
default: string,
/**
 * Multiplicity.
 */
multiplicity: string,
/**
 * Static flag.
 */
isStatic: boolean,
/**
 * Notes.
 */
notes: string,
/**
 * Stereotypes.
 */
stereotypes: Array<string>, };

export type OperationInfo = {
/**
 * GUID.
 */
guid: string,
/**
 * Name.
 */
name: string,
/**
 * Return type.
 */
returnType: string,
/**
 * Scope.
 */
scope: string,
/**
 * Static flag.
 */
isStatic: boolean,
/**
 * Abstract flag.
 */
isAbstract: boolean,
/**
 * Notes.
 */
notes: string,
/**
 * Stereotypes.
 */
stereotypes: Array<string>,
/**
 * Parameters in order.
 */
parameters: Array<ParameterInfo>, };

export type ObjectAppearance = {
/**
 * Fill colour `#RRGGBB`, empty for the default.
 */
fill: string,
/**
 * Border colour.
 */
line: string,
/**
 * Font colour.
 */
font: string,
/**
 * Border width, 0 for the default.
 */
lineWidth: bigint, };

export type ElementInfo = {
/**
 * GUID.
 */
guid: string,
/**
 * Stored type.
 */
typeName: string,
/**
 * Name.
 */
name: string,
/**
 * Alias.
 */
alias: string,
/**
 * Stereotypes.
 */
stereotypes: Array<string>,
/**
 * Scope.
 */
scope: string,
/**
 * Status.
 */
status: string,
/**
 * Version.
 */
version: string,
/**
 * Phase.
 */
phase: string,
/**
 * Author.
 */
author: string,
/**
 * Keywords.
 */
keywords: string,
/**
 * Notes.
 */
notes: string,
/**
 * Abstract flag.
 */
isAbstract: boolean,
/**
 * Leaf flag.
 */
isLeaf: boolean,
/**
 * Root flag.
 */
isRoot: boolean,
/**
 * Active flag.
 */
isActive: boolean,
/**
 * Browser path.
 */
path: string,
/**
 * Attributes.
 */
attributes: Array<AttributeInfo>,
/**
 * Operations.
 */
operations: Array<OperationInfo>,
/**
 * Tagged values.
 */
tags: Array<Tag>,
/**
 * Creation time as stored.
 */
created: string,
/**
 * Modification time as stored.
 */
modified: string,
/**
 * Appearance on the diagram the selection was made in.
 */
appearance: ObjectAppearance | null,
/**
 * The attribute or operation the user selected, when the selection was
 * a feature.
 */
focus: string | null, };

export type EndInfo = {
/**
 * Element name.
 */
element: string,
/**
 * Role.
 */
role: string,
/**
 * Multiplicity.
 */
multiplicity: string,
/**
 * `none`, `shared` or `composite`.
 */
aggregation: string,
/**
 * `Navigable`, `Non-Navigable` or `Unspecified`.
 */
navigability: string,
/**
 * Access.
 */
access: string, };

export type ConnectorInfo = {
/**
 * GUID.
 */
guid: string,
/**
 * Stored type.
 */
typeName: string,
/**
 * Name.
 */
name: string,
/**
 * Stereotypes.
 */
stereotypes: Array<string>,
/**
 * Direction as stored.
 */
direction: string,
/**
 * Guard.
 */
guard: string,
/**
 * Notes.
 */
notes: string,
/**
 * Source end.
 */
source: EndInfo,
/**
 * Target end.
 */
target: EndInfo,
/**
 * Tagged values.
 */
tags: Array<Tag>,
/**
 * Line colour on the diagram, empty for the default.
 */
lineColor: string,
/**
 * Line width on the diagram, 0 for the default.
 */
lineWidth: bigint, };

export type DiagramOptionsInfo = {
/**
 * Use Alias if Available.
 */
useAlias: boolean,
/**
 * Show Element Stereotypes.
 */
showElementStereotypes: boolean,
/**
 * Attributes compartment.
 */
showAttributes: boolean,
/**
 * Operations compartment.
 */
showOperations: boolean,
/**
 * Notes compartment.
 */
showNotes: boolean,
/**
 * Tags compartment.
 */
showTags: boolean,
/**
 * Constraints compartment.
 */
showConstraints: boolean,
/**
 * Package contents.
 */
showPackageContents: boolean,
/**
 * "(from Package)" labels.
 */
showForeign: boolean,
/**
 * Qualifiers and visibility indicators.
 */
showQualifiers: boolean,
/**
 * Feature stereotypes.
 */
showFeatureStereotypes: boolean,
/**
 * Operation return types.
 */
showReturnType: boolean,
/**
 * Property strings.
 */
showPropertyString: boolean,
/**
 * Suppress brackets.
 */
suppressBrackets: boolean,
/**
 * Public features.
 */
showPublic: boolean,
/**
 * Protected features.
 */
showProtected: boolean,
/**
 * Private features.
 */
showPrivate: boolean,
/**
 * Package features.
 */
showPackage: boolean,
/**
 * Attribute types.
 */
attributeTypes: boolean,
/**
 * `none`, `typeOnly`, `fullDetails` or `nameOnly`.
 */
parameters: string,
/**
 * Suppress connector labels.
 */
suppressConnectorLabels: boolean, };

export type DiagramInfo = {
/**
 * GUID.
 */
guid: string,
/**
 * Stored type.
 */
typeName: string,
/**
 * Type name shown to users.
 */
typeLabel: string,
/**
 * Name.
 */
name: string,
/**
 * Notes.
 */
notes: string,
/**
 * Browser path.
 */
path: string,
/**
 * Number of placed elements.
 */
elements: number,
/**
 * Number of shown connectors.
 */
connectors: number,
/**
 * Display options.
 */
options: DiagramOptionsInfo, };

export type PackageInfo = {
/**
 * GUID.
 */
guid: string,
/**
 * Name.
 */
name: string,
/**
 * Stereotype.
 */
stereotype: string,
/**
 * Notes.
 */
notes: string,
/**
 * Version.
 */
version: string,
/**
 * Number of direct children.
 */
children: number,
/**
 * `true` for a model root, which cannot be moved or deleted from the
 * Browser.
 */
isRoot: boolean, };

export type Inspection = { "kind": "package" } & PackageInfo | { "kind": "element" } & ElementInfo | { "kind": "connector" } & ConnectorInfo | { "kind": "diagram" } & DiagramInfo;
