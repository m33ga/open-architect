// The browser implementations of the painter's path and image hooks.

import type { DisplayList, DisplayPatch } from "../bindings/diagram";
import type { CanvasDiagram } from "./paint";
import { applyPatch, GlyphCache, type PathBackend, prepareDiagram } from "./prepare";

/** Paths are native `Path2D` objects, which parse SVG path data themselves. */
export const path2dBackend: PathBackend<Path2D> = {
  parse: (data) => new Path2D(data),
  combine: (parts) => {
    const out = new Path2D();
    for (const part of parts) {
      out.addPath(part.path, new DOMMatrix([part.scale, 0, 0, part.scale, part.x, part.y]));
    }
    return out;
  },
};

/**
 * Decodes an image from its `data:` URL. An image element is used because
 * the content security policy allows `data:` images but not `data:` fetches.
 */
export async function loadImage(src: string): Promise<CanvasImageSource> {
  const image = new Image();
  image.src = src;
  await image.decode();
  return image;
}

/**
 * The 2D context the painter draws into. `willReadFrequently` keeps the
 * canvas on the engine's software rasterizer: in Chromium that is Skia's
 * CPU back end, of which the raster back end (tiny-skia) is a port, so the
 * screen and exported images anti-alias alike. The GPU rasterizer differs
 * by up to 208 of 255 levels on glyph edges; see
 * docs/decisions/0002-desktop-shell.md.
 */
export function diagramContext(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  const ctx = canvas.getContext("2d", { alpha: false, willReadFrequently: true });
  if (ctx === null) {
    throw new Error("The diagram canvas has no 2D context. Restart the application.");
  }
  return ctx;
}

let shared: GlyphCache<Path2D> | undefined;

/** The glyph cache shared by every diagram in this window. */
function glyphCache(): GlyphCache<Path2D> {
  shared ??= new GlyphCache(path2dBackend);
  return shared;
}

/** Prepares a display list for painting in this window. */
export function prepareForCanvas(list: DisplayList): Promise<CanvasDiagram> {
  return prepareDiagram(list, path2dBackend, glyphCache(), loadImage);
}

/** Applies a display list patch to a diagram prepared in this window. */
export function patchForCanvas(
  previous: CanvasDiagram,
  list: DisplayList,
  patch: DisplayPatch,
): Promise<CanvasDiagram> {
  return applyPatch(previous, list, patch, path2dBackend, glyphCache(), loadImage);
}
