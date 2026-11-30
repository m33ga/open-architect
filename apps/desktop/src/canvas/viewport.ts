// Zoom and pan of a diagram view. Pure functions over a small value type, so
// every rule is unit tested without a canvas.

import type { DeviceTransform } from "./paint";

/** What part of a diagram a view shows. */
export interface Viewport {
  /** Magnification; 1 is 100 percent. */
  zoom: number;
  /** View position (CSS pixels) of the diagram origin. */
  x: number;
  y: number;
}

/** A width and a height. */
export interface Size {
  width: number;
  height: number;
}

/**
 * The area a diagram's drawing covers, in diagram pixels: its size and,
 * for a drawing that does not start at the diagram origin, its top left
 * corner (0, 0 when absent).
 */
export interface Content extends Size {
  x?: number;
  y?: number;
}

/** Zoom range (NFR-045: 10 to 400 percent). */
export const MIN_ZOOM = 0.1;
export const MAX_ZOOM = 4;

/** The zoom menu presets (FR-DGM-165). */
export const ZOOM_PRESETS: readonly number[] = [0.5, 0.6, 0.75, 0.8, 1, 1.5, 2];

/** Space kept around the diagram by "Fit to View", in CSS pixels. */
export const FIT_PADDING = 24;

/** How much of the diagram panning always leaves in view, in CSS pixels. */
export const KEEP_VISIBLE = 48;

/** A diagram opens at 100 percent with its top left corner at the view's. */
export const INITIAL_VIEW: Viewport = { zoom: 1, x: 0, y: 0 };

export function clampZoom(zoom: number): number {
  if (!Number.isFinite(zoom)) {
    return 1;
  }
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom));
}

/** Zooms to `zoom` keeping the diagram point under the anchor in place. */
export function zoomAround(
  view: Viewport,
  zoom: number,
  anchorX: number,
  anchorY: number,
): Viewport {
  const next = clampZoom(zoom);
  const k = next / view.zoom;
  return {
    zoom: next,
    x: anchorX - (anchorX - view.x) * k,
    y: anchorY - (anchorY - view.y) * k,
  };
}

/**
 * The next zoom level of a Zoom In (`direction` 1) or Zoom Out (-1) step:
 * 10 percentage points, aligned to whole tens (FR-DGM-162, FR-VIS-047).
 */
export function stepZoom(zoom: number, direction: 1 | -1): number {
  const tens = Math.round(zoom * 1000) / 100;
  const next = direction > 0 ? Math.floor(tens + 1e-9) + 1 : Math.ceil(tens - 1e-9) - 1;
  return clampZoom(next / 10);
}

/** Zoom factor of one wheel event: continuous zoom (FR-VIS-047). */
export function wheelZoomFactor(deltaY: number, deltaMode: number): number {
  const pixels = deltaMode === 1 ? deltaY * 16 : deltaMode === 2 ? deltaY * 400 : deltaY;
  return Math.exp(-pixels * 0.002);
}

/** Shows the whole diagram, centred (FR-DGM-163 "Fit to View"). */
export function fitView(content: Content, view: Size, padding = FIT_PADDING): Viewport {
  const availableWidth = Math.max(1, view.width - 2 * padding);
  const availableHeight = Math.max(1, view.height - 2 * padding);
  const zoom = clampZoom(
    Math.min(
      availableWidth / Math.max(1, content.width),
      availableHeight / Math.max(1, content.height),
    ),
  );
  return {
    zoom,
    x: (view.width - content.width * zoom) / 2 - (content.x ?? 0) * zoom,
    y: (view.height - content.height * zoom) / 2 - (content.y ?? 0) * zoom,
  };
}

/** Keeps at least a strip of the diagram in view on both axes. */
export function clampPan(view: Viewport, content: Content, size: Size): Viewport {
  const width = content.width * view.zoom;
  const height = content.height * view.zoom;
  const keepX = Math.min(KEEP_VISIBLE, width, size.width);
  const keepY = Math.min(KEEP_VISIBLE, height, size.height);
  // The screen position of the drawing's top left corner is clamped.
  const ox = (content.x ?? 0) * view.zoom;
  const oy = (content.y ?? 0) * view.zoom;
  return {
    zoom: view.zoom,
    x: Math.min(size.width - keepX, Math.max(keepX - width, view.x + ox)) - ox,
    y: Math.min(size.height - keepY, Math.max(keepY - height, view.y + oy)) - oy,
  };
}

/** The diagram point under a view position (CSS pixels). */
export function toDiagram(view: Viewport, x: number, y: number): { x: number; y: number } {
  return { x: (x - view.x) / view.zoom, y: (y - view.y) / view.zoom };
}

/** The view position (CSS pixels) of a diagram point. */
export function toView(view: Viewport, x: number, y: number): { x: number; y: number } {
  return { x: view.x + x * view.zoom, y: view.y + y * view.zoom };
}

/** Pans by a CSS pixel offset. */
export function panBy(view: Viewport, dx: number, dy: number): Viewport {
  return { zoom: view.zoom, x: view.x + dx, y: view.y + dy };
}

/**
 * The device transform of a view. The origin snaps to whole device pixels,
 * so at 100 percent on a 100 percent display every diagram pixel lands on
 * exactly one device pixel and stays crisp.
 */
export function deviceTransform(view: Viewport, pixelRatio: number): DeviceTransform {
  return {
    scale: view.zoom * pixelRatio,
    x: Math.round(view.x * pixelRatio),
    y: Math.round(view.y * pixelRatio),
    zoom: view.zoom,
  };
}

/** The zoom as a percentage label. */
export function formatZoom(zoom: number): string {
  return `${Math.round(zoom * 100)}%`;
}
