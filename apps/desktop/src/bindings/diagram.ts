// Generated from apps/desktop/src-tauri/src by ts-rs. Do not edit.

export type DiagramRef = { "source": "sample",
/**
 * The sample's identifier.
 */
id: string, } | { "source": "project",
/**
 * The diagram GUID.
 */
id: string, };

export type VisualProfile = "EA" | "VP-A" | "VP-B" | "VP-C" | "VP-D";

export type DiagramSummary = {
/**
 * How to ask for the diagram.
 */
reference: DiagramRef,
/**
 * Diagram name.
 */
name: string,
/**
 * Diagram kind abbreviation such as `class`, when known.
 */
kind: string | null,
/**
 * The visual profile the diagram is drawn with by default.
 */
profile: VisualProfile,
/**
 * Number of elements.
 */
elements: number,
/**
 * Number of connectors.
 */
connectors: number, };

export type RenderOptions = {
/**
 * Visual profile overriding the diagram's own; `null` keeps it.
 */
profile: VisualProfile | null, };

export type DiagramErrorKind = "unknownDiagram" | "invalidScene" | "renderFailed";

export type DiagramError = {
/**
 * The failure class.
 */
kind: DiagramErrorKind,
/**
 * Message for the user.
 */
message: string, };

export type DisplayList = {
/**
 * Format version of the underlying display list.
 */
version: number,
/**
 * Width in pixels at 100 percent.
 */
width: number,
/**
 * Height in pixels at 100 percent.
 */
height: number,
/**
 * Paper colour behind the whole diagram.
 */
background: string,
/**
 * `false` in the Basic renderer, which draws without anti-aliasing.
 */
antialias: boolean,
/**
 * Drawing primitives, back to front.
 */
items: Array<DisplayItem>,
/**
 * Glyph outlines referenced by glyph runs: SVG path data in
 * thousandths of an em, y down, origin on the baseline.
 */
glyphs: Array<string>, };

export type DisplayItem = { "op": "fill",
/**
 * SVG path data.
 */
path: string,
/**
 * Solid colour or linear gradient.
 */
paint: Paint, } | { "op": "stroke",
/**
 * SVG path data.
 */
path: string,
/**
 * Line colour.
 */
color: string,
/**
 * Line width in pixels.
 */
width: number,
/**
 * Dash pattern (on, off, ...); empty for a solid line.
 */
dash: Array<number>,
/**
 * End style.
 */
cap: LineCap,
/**
 * Corner style.
 */
join: LineJoin, } | { "op": "glyphs",
/**
 * Baseline start, x.
 */
x: number,
/**
 * Baseline start, y.
 */
y: number,
/**
 * Em size in pixels.
 */
size: number,
/**
 * Fill colour.
 */
color: string,
/**
 * The source text, for accessibility; never laid out.
 */
text: string,
/**
 * Glyphs with positions relative to the baseline start.
 */
glyphs: Array<PlacedGlyph>, } | { "op": "image",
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
width: number,
/**
 * Height.
 */
height: number,
/**
 * The image as a `data:image/png;base64,` URL.
 */
src: string, } | { "op": "pushClip",
/**
 * SVG path data.
 */
path: string, } | { "op": "popClip" } | { "op": "beginGroup",
/**
 * The scene id.
 */
id: string, } | { "op": "endGroup" };

export type PlacedGlyph = {
/**
 * Index into [`DisplayList::glyphs`].
 */
glyph: number,
/**
 * Horizontal offset from the run start.
 */
x: number,
/**
 * Vertical offset from the baseline (y down).
 */
y: number, };

export type Paint = { "kind": "solid",
/**
 * The colour.
 */
color: string, } | { "kind": "linearGradient",
/**
 * Axis start (offset 0), x.
 */
x0: number,
/**
 * Axis start, y.
 */
y0: number,
/**
 * Axis end (offset 1), x.
 */
x1: number,
/**
 * Axis end, y.
 */
y1: number,
/**
 * Colour stops in increasing offset order.
 */
stops: Array<GradientStop>, };

export type GradientStop = {
/**
 * Position along the axis, 0 to 1.
 */
offset: number,
/**
 * Colour at the position.
 */
color: string, };

export type LineCap = "butt" | "round" | "square";

export type LineJoin = "miter" | "round" | "bevel";

export type Segment = { "kind": "kept",
/**
 * The segment key: `""` for the items before the first group,
 * else the group id and its occurrence, `id#n`.
 */
key: string, } | { "kind": "drawn",
/**
 * See `Kept::key`.
 */
key: string,
/**
 * Its items, group markers included.
 */
items: Array<DisplayItem>, };

export type DisplayPatch = {
/**
 * The model revision of the rendering the patch applies to.
 */
base: number,
/**
 * Every segment, in drawing order.
 */
segments: Array<Segment>, };

export type RenderedDiagram = {
/**
 * The display list to paint. When `patch` is set, its items and
 * glyphs are left out: the patch says how to build them from the
 * rendering the canvas has.
 */
list: DisplayList,
/**
 * The change from the rendering of revision `patch.base`, which the
 * canvas asked for with `since`.
 */
patch: DisplayPatch | null,
/**
 * The diagram point drawn at display list position (0, 0).
 */
originX: number,
/**
 * See `origin_x`.
 */
originY: number,
/**
 * Model revision the rendering shows; 0 for sample diagrams.
 */
revision: number,
/**
 * `true` when the diagram belongs to a project open for editing.
 */
editable: boolean,
/**
 * Stored diagram type, for the Toolbox; `null` for samples.
 */
diagramType: string | null,
/**
 * GUID of the package or element that owns the diagram, where new
 * elements are created (FR-DGM-248); `null` for samples.
 */
owner: string | null,
/**
 * Diagram name.
 */
name: string,
/**
 * What the drawing cannot show faithfully yet, one sentence each.
 */
approximations: Array<string>, };
