// Turns a display list into ready-to-paint operations. Every path is parsed
// once here, so painting a frame only issues canvas calls. Layout decisions
// and text measurement never happen in the web view (D-05): glyph runs are
// filled from the outlines the Rust renderer placed.

import type { DisplayList, LineCap, LineJoin, Paint } from "../bindings/diagram";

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

/** A paint operation with its path already built. */
export type PreparedOp<P, I> =
  | { kind: "fill"; path: P; paint: Paint }
  | {
      kind: "stroke";
      path: P;
      color: string;
      width: number;
      dash: number[];
      cap: LineCap;
      join: LineJoin;
    }
  | { kind: "glyphs"; path: P; color: string }
  | { kind: "image"; image: I; x: number; y: number; width: number; height: number }
  | { kind: "pushClip"; path: P }
  | { kind: "popClip" };

/** A display list ready to paint any number of times. */
export interface PreparedDiagram<P, I> {
  width: number;
  height: number;
  background: string;
  ops: PreparedOp<P, I>[];
}

/** Raised for a display list this painter cannot replay. */
export class UnsupportedDisplayList extends Error {
  override name = "UnsupportedDisplayList";
}

/**
 * Remembers glyph outline paths by their path data, so that glyphs shared
 * between runs, diagrams and re-renders are parsed once. Least recently used
 * entries are dropped beyond `capacity`.
 */
export class GlyphCache<P> {
  private readonly entries = new Map<string, P>();

  constructor(
    private readonly backend: PathBackend<P>,
    private readonly capacity = 4096,
  ) {}

  get size(): number {
    return this.entries.size;
  }

  get(data: string): P {
    const hit = this.entries.get(data);
    if (hit !== undefined) {
      this.entries.delete(data);
      this.entries.set(data, hit);
      return hit;
    }
    const path = this.backend.parse(data);
    this.entries.set(data, path);
    if (this.entries.size > this.capacity) {
      const oldest = this.entries.keys().next();
      if (oldest.done !== true) {
        this.entries.delete(oldest.value);
      }
    }
    return path;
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
  const glyphPath = (index: number): P => {
    const data = list.glyphs[index];
    if (data === undefined) {
      throw new UnsupportedDisplayList(
        `A text run refers to glyph ${index}, which the diagram does not contain. Render the diagram again.`,
      );
    }
    return glyphs.get(data);
  };
  const ops: PreparedOp<P, I>[] = [];
  for (const item of list.items) {
    switch (item.op) {
      case "fill":
        ops.push({ kind: "fill", path: backend.parse(item.path), paint: item.paint });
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
        });
        break;
      case "glyphs": {
        const scale = item.size / 1000;
        const path = backend.combine(
          item.glyphs.map((g) => ({
            path: glyphPath(g.glyph),
            scale,
            x: item.x + g.x,
            y: item.y + g.y,
          })),
        );
        ops.push({ kind: "glyphs", path, color: item.color });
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
        });
        break;
      case "pushClip":
        ops.push({ kind: "pushClip", path: backend.parse(item.path) });
        break;
      case "popClip":
        ops.push({ kind: "popClip" });
        break;
      case "beginGroup":
      case "endGroup":
        break;
    }
  }
  return { width: list.width, height: list.height, background: list.background, ops };
}
