// Replays a prepared display list onto a 2D canvas. The painter makes no
// layout decision and measures no text (D-05): it maps diagram pixels to
// device pixels and issues one canvas call per primitive.

import type { Paint } from "../bindings/diagram";
import { type Bounds, intersects, type PreparedDiagram } from "./prepare";

/** A prepared diagram for the browser canvas. */
export type CanvasDiagram = PreparedDiagram<Path2D, CanvasImageSource>;

/** Where the diagram lands on the canvas, in device pixels. */
export interface DeviceTransform {
  /** Device pixels per diagram pixel: zoom times device pixel ratio. */
  scale: number;
  /** Device position of the diagram origin. */
  x: number;
  y: number;
}

/**
 * The miter limit of the raster back end (tiny-skia's default). The canvas
 * default is 10, which would draw longer spikes on sharp corners.
 */
export const MITER_LIMIT = 4;

function fillStyle(ctx: CanvasRenderingContext2D, paint: Paint): string | CanvasGradient {
  if (paint.kind === "solid") {
    return paint.color;
  }
  // Canvas gradients pad beyond their ends, like the raster back end.
  const gradient = ctx.createLinearGradient(paint.x0, paint.y0, paint.x1, paint.y1);
  for (const stop of paint.stops) {
    gradient.addColorStop(Math.min(1, Math.max(0, stop.offset)), stop.color);
  }
  return gradient;
}

/**
 * Paints the whole canvas: the paper colour everywhere, as on an endless
 * sheet, then every primitive of the diagram in order. With `visible`, the
 * part of the diagram the canvas shows, primitives wholly outside it are
 * skipped; they would not change a pixel.
 */
export function paintDiagram(
  ctx: CanvasRenderingContext2D,
  diagram: CanvasDiagram,
  transform: DeviceTransform,
  visible?: Bounds,
): void {
  ctx.save();
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.fillStyle = diagram.background;
  ctx.fillRect(0, 0, ctx.canvas.width, ctx.canvas.height);
  ctx.setTransform(transform.scale, 0, 0, transform.scale, transform.x, transform.y);
  ctx.miterLimit = MITER_LIMIT;
  ctx.lineDashOffset = 0;
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = "high";
  let clips = 0;
  for (const op of diagram.ops) {
    if (
      visible !== undefined &&
      "bounds" in op &&
      op.bounds !== null &&
      !intersects(op.bounds, visible)
    ) {
      continue;
    }
    switch (op.kind) {
      case "fill":
        ctx.fillStyle = fillStyle(ctx, op.paint);
        ctx.fill(op.path, "nonzero");
        break;
      case "stroke":
        ctx.strokeStyle = op.color;
        ctx.lineWidth = op.width;
        ctx.lineCap = op.cap;
        ctx.lineJoin = op.join;
        ctx.setLineDash(op.dash);
        ctx.stroke(op.path);
        break;
      case "glyphs":
        ctx.fillStyle = op.color;
        ctx.fill(op.path, "nonzero");
        break;
      case "image":
        ctx.drawImage(op.image, op.x, op.y, op.width, op.height);
        break;
      case "pushClip":
        ctx.save();
        ctx.clip(op.path, "nonzero");
        clips += 1;
        break;
      case "popClip":
        if (clips > 0) {
          ctx.restore();
          clips -= 1;
        }
        break;
    }
  }
  for (; clips > 0; clips -= 1) {
    ctx.restore();
  }
  ctx.restore();
}
