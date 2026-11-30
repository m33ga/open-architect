// Turns a display list into ready-to-paint operations. Every path is parsed
// once here, so painting a frame only issues canvas calls. Layout decisions
// and text measurement never happen in the web view (D-05): glyph runs are
// filled from the outlines the Rust renderer placed.

import type { DisplayList, DisplayPatch, LineCap, LineJoin, Paint } from "../bindings/diagram";

/** The display list format version this painter understands. */
export const SUPPORTED_VERSION = 1;

/** Creates and combines paths. `Path2D` in a browser; a fake in unit tests. */
export interface PathBackend<P> {
  /** Parses SVG path data. */
  parse(data: string): P;
  /** One path holding every part, each scaled uniformly and then translated. */
  combine(parts: ReadonlyArray<{ path: P; scale: number; x: number; y: number }>): P;
}

/** Decodes an image from a URL. */
export type ImageLoader<I> = (src: string) => Promise<I>;

/** An axis aligned rectangle in diagram pixels. */
export interface Bounds {
  x0: number;
  y0: number;
  x1: number;
  y1: number;
}

/**
 * The bounds of SVG path data with absolute coordinates, as the display
 * list writes it. Control points are included, so the bounds may be larger
 * than the path, never smaller. `null` for a path without points.
 */
export function pathBounds(data: string): Bounds | null {
  const numbers = data.match(/-?(?:\d+\.?\d*|\.\d+)(?:e[-+]?\d+)?/gi);
  if (numbers === null || numbers.length < 2) {
    return null;
  }
  const b = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
  for (let i = 0; i + 1 < numbers.length; i += 2) {
    const x = Number(numbers[i]);
    const y = Number(numbers[i + 1]);
    b.x0 = Math.min(b.x0, x);
    b.y0 = Math.min(b.y0, y);
    b.x1 = Math.max(b.x1, x);
    b.y1 = Math.max(b.y1, y);
  }
  return b;
}

function inflate(b: Bounds | null, by: number): Bounds | null {
  return b === null ? null : { x0: b.x0 - by, y0: b.y0 - by, x1: b.x1 + by, y1: b.y1 + by };
}

function union(a: Bounds | null, b: Bounds): Bounds {
  if (a === null) {
    return b;
  }
  return {
    x0: Math.min(a.x0, b.x0),
    y0: Math.min(a.y0, b.y0),
    x1: Math.max(a.x1, b.x1),
    y1: Math.max(a.y1, b.y1),
  };
}

/** Whether two rectangles overlap. */
export function intersects(a: Bounds, b: Bounds): boolean {
  return a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1;
}

/**
 * A paint operation with its path already built. Drawing operations carry
 * conservative bounds, so a view can skip what lies outside it; `null`
 * bounds are always drawn.
 */
export type PreparedOp<P, I> =
  | { kind: "fill"; path: P; paint: Paint; bounds: Bounds | null }
  | {
      kind: "stroke";
      path: P;
      color: string;
      width: number;
      dash: number[];
      cap: LineCap;
      join: LineJoin;
      bounds: Bounds | null;
    }
  | { kind: "glyphs"; path: P; color: string; bounds: Bounds | null }
  | {
      kind: "image";
      image: I;
      x: number;
      y: number;
      width: number;
      height: number;
      bounds: Bounds | null;
    }
  | { kind: "pushClip"; path: P }
  | { kind: "popClip" };

/** The operations `start` (inclusive) to `end` (exclusive) of a group. */
export interface OpRange {
  start: number;
  end: number;
}

/**
 * The operations of one segment of a display list: those before the first
 * group (key `""`), or one group (key `id#n`, its n-th occurrence). A
 * display list patch names segments by these keys.
 */
export interface PreparedSegment<P, I> {
  key: string;
  ops: PreparedOp<P, I>[];
}

/** A display list ready to paint any number of times. */
export interface PreparedDiagram<P, I> {
  width: number;
  height: number;
  background: string;
  ops: PreparedOp<P, I>[];
  /** The operations of each named group (an element or a connector). */
  groups: ReadonlyMap<string, OpRange>;
  /** The same operations by segment, for applying a patch. */
  segments: PreparedSegment<P, I>[];
}

/** The group id of a segment key, `null` for the items outside groups. */
function groupOf(key: string): string | null {
  const at = key.lastIndexOf("#");
  return at <= 0 ? null : key.slice(0, at);
}

/** A prepared diagram from its segments. */
export function assemble<P, I>(
  frame: { width: number; height: number; background: string },
  segments: PreparedSegment<P, I>[],
): PreparedDiagram<P, I> {
  const ops: PreparedOp<P, I>[] = [];
  const groups = new Map<string, OpRange>();
  for (const segment of segments) {
    const start = ops.length;
    for (const op of segment.ops) {
      ops.push(op);
    }
    const id = groupOf(segment.key);
    if (id !== null && !groups.has(id)) {
      groups.set(id, { start, end: ops.length });
    }
  }
  return {
    width: frame.width,
    height: frame.height,
    background: frame.background,
    ops,
    groups,
    segments,
  };
}

/** Raised for a display list this painter cannot replay. */
export class UnsupportedDisplayList extends Error {
  override name = "UnsupportedDisplayList";
}

/** A parsed glyph outline and its bounds in thousandths of an em. */
export interface GlyphEntry<P> {
  path: P;
  bounds: Bounds | null;
}

/**
 * Remembers glyph outline paths by their path data, so that glyphs shared
 * between runs, diagrams and re-renders are parsed once. Least recently used
 * entries are dropped beyond `capacity`.
 */
export class GlyphCache<P> {
  private readonly entries = new Map<string, GlyphEntry<P>>();

  constructor(
    private readonly backend: PathBackend<P>,
    private readonly capacity = 4096,
  ) {}

  get size(): number {
    return this.entries.size;
  }

  get(data: string): GlyphEntry<P> {
    const hit = this.entries.get(data);
    if (hit !== undefined) {
      this.entries.delete(data);
      this.entries.set(data, hit);
      return hit;
    }
    const entry = { path: this.backend.parse(data), bounds: pathBounds(data) };
    this.entries.set(data, entry);
    if (this.entries.size > this.capacity) {
      const oldest = this.entries.keys().next();
      if (oldest.done !== true) {
        this.entries.delete(oldest.value);
      }
    }
    return entry;
  }
}

/**
 * Builds the paint operations of a display list. Group markers carry no
 * drawing and are dropped; every other item becomes exactly one operation,
 * in the same order.
 */
export async function prepareDiagram<P, I>(
  list: DisplayList,
  backend: PathBackend<P>,
  glyphs: GlyphCache<P>,
  loadImage: ImageLoader<I>,
): Promise<PreparedDiagram<P, I>> {
  if (list.version !== SUPPORTED_VERSION) {
    throw new UnsupportedDisplayList(
      `This diagram was drawn in display list format ${list.version}, but the canvas understands format ${SUPPORTED_VERSION}. Update the application.`,
    );
  }
  const glyph = (index: number): GlyphEntry<P> => {
    const data = list.glyphs[index];
    if (data === undefined) {
      throw new UnsupportedDisplayList(
        `A text run refers to glyph ${index}, which the diagram does not contain. Render the diagram again.`,
      );
    }
    return glyphs.get(data);
  };
  const segments: PreparedSegment<P, I>[] = [];
  let ops: PreparedOp<P, I>[] = [];
  let key = "";
  let depth = 0;
  const seen = new Map<string, number>();
  const close = () => {
    if (ops.length > 0 || key !== "") {
      segments.push({ key, ops });
    }
    ops = [];
    key = "";
  };
  for (const item of list.items) {
    switch (item.op) {
      case "fill":
        ops.push({
          kind: "fill",
          path: backend.parse(item.path),
          paint: item.paint,
          bounds: pathBounds(item.path),
        });
        break;
      case "stroke":
        ops.push({
          kind: "stroke",
          path: backend.parse(item.path),
          color: item.color,
          width: item.width,
          dash: item.dash,
          cap: item.cap,
          join: item.join,
          // A miter join reaches twice the width out at the miter limit of 4.
          bounds: inflate(pathBounds(item.path), item.width * 2),
        });
        break;
      case "glyphs": {
        const scale = item.size / 1000;
        let bounds: Bounds | null = null;
        const parts = item.glyphs.map((g) => {
          const entry = glyph(g.glyph);
          const x = item.x + g.x;
          const y = item.y + g.y;
          const b = entry.bounds;
          if (b !== null) {
            bounds = union(bounds, {
              x0: x + b.x0 * scale,
              y0: y + b.y0 * scale,
              x1: x + b.x1 * scale,
              y1: y + b.y1 * scale,
            });
          }
          return { path: entry.path, scale, x, y };
        });
        ops.push({ kind: "glyphs", path: backend.combine(parts), color: item.color, bounds });
        break;
      }
      case "image":
        ops.push({
          kind: "image",
          image: await loadImage(item.src),
          x: item.x,
          y: item.y,
          width: item.width,
          height: item.height,
          bounds: { x0: item.x, y0: item.y, x1: item.x + item.width, y1: item.y + item.height },
        });
        break;
      case "pushClip":
        ops.push({ kind: "pushClip", path: backend.parse(item.path) });
        break;
      case "popClip":
        ops.push({ kind: "popClip" });
        break;
      case "beginGroup":
        if (depth === 0) {
          close();
          const n = (seen.get(item.id) ?? 0) + 1;
          seen.set(item.id, n);
          key = `${item.id}#${n}`;
        }
        depth += 1;
        break;
      case "endGroup":
        depth = Math.max(0, depth - 1);
        if (depth === 0) {
          close();
        }
        break;
    }
  }
  close();
  return assemble(list, segments);
}

/**
 * Applies a display list patch to the prepared diagram it was made from:
 * kept segments reuse their prepared operations, drawn ones are prepared.
 * `list` carries the new size, paper and glyph table.
 */
export async function applyPatch<P, I>(
  previous: PreparedDiagram<P, I>,
  list: DisplayList,
  patch: DisplayPatch,
  backend: PathBackend<P>,
  glyphs: GlyphCache<P>,
  loadImage: ImageLoader<I>,
): Promise<PreparedDiagram<P, I>> {
  const old = new Map(previous.segments.map((s) => [s.key, s.ops]));
  const segments: PreparedSegment<P, I>[] = [];
  for (const segment of patch.segments) {
    if (segment.kind === "kept") {
      const ops = old.get(segment.key);
      if (ops === undefined) {
        throw new UnsupportedDisplayList(
          `The change to the diagram refers to a part the canvas does not have (${segment.key}). Render the diagram again.`,
        );
      }
      segments.push({ key: segment.key, ops });
    } else {
      const drawn = await prepareDiagram(
        { ...list, items: segment.items },
        backend,
        glyphs,
        loadImage,
      );
      segments.push({ key: segment.key, ops: drawn.ops });
    }
  }
  return assemble(list, segments);
}
