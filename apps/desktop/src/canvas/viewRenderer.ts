// Keeps panning and zooming smooth on large diagrams. The diagram is painted
// into an off-screen cache: the whole diagram when it fits a memory budget
// at the current zoom, otherwise the view plus a margin. A pan within the
// cache is a whole pixel copy, which gives exactly the pixels a direct paint
// would. A zoom on a diagram that is slow to paint shows the scaled cache
// until the gesture settles, then paints sharply at the new zoom.

import { diagramContext } from "./browser";
import { type CanvasDiagram, type DeviceTransform, paintDiagram } from "./paint";

/** A diagram painting faster than this repaints on every zoom step. */
const DIRECT_BUDGET_MS = 8;
/** Quiet time after a zoom gesture before the sharp repaint. */
const SETTLE_MS = 120;
/** Largest cache in device pixels (32 MB of RGBA). */
const MAX_CACHE_PIXELS = 8 * 1024 * 1024;
/** Device pixels kept around the diagram for anti-aliased edges. */
const EDGE = 2;

/** A rectangle in device pixels relative to the diagram origin. */
interface DeviceRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface Cache extends DeviceRect {
  canvas: HTMLCanvasElement;
  scale: number;
}

function contains(outer: DeviceRect, inner: DeviceRect): boolean {
  if (inner.width === 0 || inner.height === 0) {
    return true;
  }
  return (
    inner.x >= outer.x &&
    inner.y >= outer.y &&
    inner.x + inner.width <= outer.x + outer.width &&
    inner.y + inner.height <= outer.y + outer.height
  );
}

function intersection(a: DeviceRect, b: DeviceRect): DeviceRect {
  const x = Math.max(a.x, b.x);
  const y = Math.max(a.y, b.y);
  return {
    x,
    y,
    width: Math.max(0, Math.min(a.x + a.width, b.x + b.width) - x),
    height: Math.max(0, Math.min(a.y + a.height, b.y + b.height) - y),
  };
}

export class ViewRenderer {
  private cache: Cache | null = null;
  /** Milliseconds the last cache paint took. */
  private cost = 0;
  private settle = 0;
  private hidden: ReadonlySet<string> = new Set();

  /** `repaint` asks for another `draw` with the current view. */
  constructor(
    private readonly target: HTMLCanvasElement,
    private diagram: CanvasDiagram,
    private readonly repaint: () => void,
  ) {}

  /** Shows another rendering of the diagram from the next frame on. */
  setDiagram(diagram: CanvasDiagram): void {
    this.diagram = diagram;
    this.cache = null;
  }

  /**
   * Leaves groups out of the picture, for example the elements and lines a
   * drag preview shows at their new place; an empty set shows everything.
   */
  setHidden(hidden: ReadonlySet<string>): void {
    if (hidden.size === 0 && this.hidden.size === 0) {
      return;
    }
    this.hidden = new Set(hidden);
    this.cache = null;
    this.repaint();
  }

  dispose(): void {
    window.clearTimeout(this.settle);
  }

  /** Paints the view with the diagram origin at `transform`. */
  draw(transform: DeviceTransform): void {
    const { width, height } = this.target;
    if (width === 0 || height === 0) {
      return;
    }
    const ctx = diagramContext(this.target);
    const cache = this.cache;
    if (cache !== null && cache.scale !== transform.scale && this.cost > DIRECT_BUDGET_MS) {
      this.blit(ctx, cache, transform);
      window.clearTimeout(this.settle);
      this.settle = window.setTimeout(() => {
        this.cache = null;
        this.repaint();
      }, SETTLE_MS);
      return;
    }
    const view = { x: -transform.x, y: -transform.y, width, height };
    const diagram = this.diagramRect(transform.scale);
    const needed = intersection(view, diagram);
    const current =
      cache !== null && cache.scale === transform.scale && contains(cache, needed)
        ? cache
        : this.fill(view, diagram, transform.scale, transform.zoom);
    this.blit(ctx, current, transform);
  }

  /** The diagram's area in device pixels at `scale`, with an edge margin. */
  private diagramRect(scale: number): DeviceRect {
    return {
      x: -EDGE,
      y: -EDGE,
      width: Math.ceil(this.diagram.width * scale) + 2 * EDGE,
      height: Math.ceil(this.diagram.height * scale) + 2 * EDGE,
    };
  }

  /**
   * Paints the cache: the view and half a view on each side, within the
   * diagram. Painting what is visible only keeps a repaint cheap on large
   * diagrams, so zoom steps paint sharply at once instead of scaling a
   * whole diagram image; a pan within the margin is a copy.
   */
  private fill(view: DeviceRect, diagram: DeviceRect, scale: number, zoom?: number): Cache {
    const mx = Math.round(view.width / 2);
    const my = Math.round(view.height / 2);
    const around = {
      x: view.x - mx,
      y: view.y - my,
      width: view.width + 2 * mx,
      height: view.height + 2 * my,
    };
    let rect = intersection(around, diagram);
    if (rect.width * rect.height > MAX_CACHE_PIXELS) {
      rect = intersection(view, diagram);
    }
    const canvas = this.cache?.canvas ?? document.createElement("canvas");
    const width = Math.max(1, rect.width);
    const height = Math.max(1, rect.height);
    if (canvas.width !== width || canvas.height !== height) {
      canvas.width = width;
      canvas.height = height;
    }
    const started = performance.now();
    paintDiagram(
      diagramContext(canvas),
      this.diagram,
      zoom === undefined
        ? { scale, x: -rect.x, y: -rect.y }
        : { scale, x: -rect.x, y: -rect.y, zoom },
      {
        x0: rect.x / scale,
        y0: rect.y / scale,
        x1: (rect.x + width) / scale,
        y1: (rect.y + height) / scale,
      },
      { hidden: this.hidden },
    );
    this.cost = performance.now() - started;
    this.cache = { canvas, scale, ...rect, width, height };
    return this.cache;
  }

  /**
   * Paper everywhere, then the cache at the diagram origin. At the cache's
   * own zoom this is a whole pixel copy; at another zoom (during a zoom
   * gesture) the cache is scaled.
   */
  private blit(ctx: CanvasRenderingContext2D, cache: Cache, transform: DeviceTransform): void {
    const k = transform.scale / cache.scale;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.fillStyle = this.diagram.background;
    ctx.fillRect(0, 0, this.target.width, this.target.height);
    if (k === 1) {
      ctx.drawImage(cache.canvas, transform.x + cache.x, transform.y + cache.y);
      return;
    }
    ctx.imageSmoothingEnabled = true;
    ctx.imageSmoothingQuality = "medium";
    ctx.drawImage(
      cache.canvas,
      transform.x + cache.x * k,
      transform.y + cache.y * k,
      cache.width * k,
      cache.height * k,
    );
  }
}
