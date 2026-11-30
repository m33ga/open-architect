// The editing overlay of the diagram view: tracking handles, the hatched
// border of the context element, the selection rectangle, and the previews
// of moves, resizes and connectors while the pointer drags (FR-VIS-101 to
// FR-VIS-111, FR-DGM-306, FR-DGM-327, FR-DGM-488). It is drawn on its own
// canvas above the diagram, in screen pixels, and never into the diagram's
// display list, so it never appears in exported images (FR-VIS-311).
//
// Every position is a diagram position the renderer reported (handles,
// bounds, connector points) or a preview the editing rules computed from
// them; the overlay only maps diagram pixels to the screen.

import type { Box2, SelectionGeometry } from "../bindings/canvas";
import type { Pt } from "./editing";
import type { Viewport } from "./viewport";

/** What the overlay shows. */
export interface OverlayState {
  /** Geometry of the selection, from the renderer. */
  selection: SelectionGeometry | null;
  /** The context element of a multiple selection (FR-DGM-328). */
  context: string | null;
  /** Preview bounds of a move or resize. */
  ghosts: Box2[];
  /** The selection rectangle. */
  band: Box2 | null;
  /** A connector being drawn, reattached or reshaped: its polyline. */
  line: Pt[] | null;
  /** The element a dragged connector end would attach to. */
  target: Box2 | null;
  /** The connection to `target` is refused. */
  refused: boolean;
  /** Hide the handles while a drag previews another position. */
  dragging: boolean;
  /** Show the Quick Linker arrow of a single selected element. */
  linker: boolean;
}

export const EMPTY_OVERLAY: OverlayState = {
  selection: null,
  context: null,
  ghosts: [],
  band: null,
  line: null,
  target: null,
  refused: false,
  dragging: false,
  linker: false,
};

/** Overlay colours, read from the theme. */
export interface OverlayColors {
  handleFill: string;
  handleLine: string;
  hatch: string;
  hatchPaper: string;
  preview: string;
  refused: string;
  band: string;
  bandFill: string;
}

const HANDLE_LINE_WIDTH = 1;

function hatchPattern(
  ctx: CanvasRenderingContext2D,
  ratio: number,
  colors: OverlayColors,
): CanvasPattern | null {
  // 1 px diagonal lines (bottom left to top right) every 4 px on white
  // (FR-VIS-105), in device pixels so they stay sharp.
  const size = Math.max(4, Math.round(4 * ratio));
  const tile = document.createElement("canvas");
  tile.width = size;
  tile.height = size;
  const t = tile.getContext("2d");
  if (t === null) {
    return null;
  }
  t.fillStyle = colors.hatchPaper;
  t.fillRect(0, 0, size, size);
  t.strokeStyle = colors.hatch;
  t.lineWidth = Math.max(1, Math.round(ratio));
  t.beginPath();
  t.moveTo(-1, size + 1);
  t.lineTo(size + 1, -1);
  t.stroke();
  return ctx.createPattern(tile, "repeat");
}

/**
 * Paints the overlay. `ctx` covers the view at device resolution;
 * `underlay` paints below the editing marks.
 */
export function paintOverlay(
  ctx: CanvasRenderingContext2D,
  view: Viewport,
  ratio: number,
  state: OverlayState,
  colors: OverlayColors,
  underlay?: (ctx: CanvasRenderingContext2D) => void,
): void {
  const { width, height } = ctx.canvas;
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, width, height);
  if (underlay !== undefined) {
    // A drag preview: the rendering of what the drag would commit.
    ctx.save();
    underlay(ctx);
    ctx.restore();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
  }
  // Device pixel position of a diagram coordinate, on the pixel grid.
  const dx = (x: number) => Math.round((view.x + x * view.zoom) * ratio);
  const dy = (y: number) => Math.round((view.y + y * view.zoom) * ratio);
  const rectOf = (b: Box2) => {
    const x0 = dx(b.x);
    const y0 = dy(b.y);
    return { x: x0, y: y0, w: dx(b.x + b.w) - x0, h: dy(b.y + b.h) - y0 };
  };
  const line = Math.max(1, Math.round(ratio));
  const half = line % 2 === 1 ? 0.5 : 0;

  const selection = state.selection;
  if (selection !== null && !state.dragging) {
    const multiple = selection.elements.length + selection.connectors.length > 1;
    for (const e of selection.elements) {
      if (multiple && e.element === state.context) {
        // The hatched band outside the border of the context element.
        const pattern = hatchPattern(ctx, ratio, colors);
        const r = rectOf(e.rect);
        const band = Math.round(8 * ratio);
        if (pattern !== null) {
          ctx.fillStyle = pattern;
          ctx.beginPath();
          ctx.rect(r.x - band, r.y - band, r.w + 2 * band, r.h + 2 * band);
          ctx.rect(r.x, r.y + r.h, r.w, -r.h);
          ctx.fill("evenodd");
        }
      }
      for (const handle of e.handles) {
        const h = rectOf(handle.rect);
        ctx.fillStyle = colors.handleFill;
        ctx.fillRect(h.x, h.y, h.w, h.h);
        ctx.strokeStyle = colors.handleLine;
        ctx.lineWidth = HANDLE_LINE_WIDTH * line;
        ctx.strokeRect(h.x + half, h.y + half, h.w - line, h.h - line);
      }
    }
    const only = selection.elements[0];
    if (state.linker && only !== undefined && selection.elements.length === 1 && !multiple) {
      // The Quick Linker arrow (FR-DGM-303): a square with an arrow
      // pointing up and to the right.
      const r = rectOf(only.linker);
      ctx.fillStyle = colors.handleFill;
      ctx.fillRect(r.x, r.y, r.w, r.h);
      ctx.strokeStyle = colors.handleLine;
      ctx.lineWidth = line;
      ctx.strokeRect(r.x + half, r.y + half, r.w - line, r.h - line);
      const inset = Math.round(r.w * 0.25);
      const x0 = r.x + inset;
      const y0 = r.y + r.h - inset;
      const x1 = r.x + r.w - inset;
      const y1 = r.y + inset;
      const head = Math.max(2, Math.round(r.w * 0.28));
      ctx.beginPath();
      ctx.moveTo(x0, y0);
      ctx.lineTo(x1, y1);
      ctx.moveTo(x1 - head, y1);
      ctx.lineTo(x1, y1);
      ctx.lineTo(x1, y1 + head);
      ctx.stroke();
    }
    for (const c of selection.connectors) {
      const size = Math.round(8 * ratio);
      const points = [c.points[0], ...c.waypoints, c.points.at(-1)];
      for (const p of points) {
        if (p === undefined) {
          continue;
        }
        const x = dx(p[0]) - size / 2;
        const y = dy(p[1]) - size / 2;
        ctx.fillStyle = colors.handleFill;
        ctx.fillRect(x, y, size, size);
        ctx.strokeStyle = colors.handleLine;
        ctx.lineWidth = line;
        ctx.strokeRect(x + half, y + half, size - line, size - line);
      }
    }
  }

  if (state.target !== null) {
    // Hatched inner outline of the element under a connector end
    // (FR-DGM-306, FR-DGM-488).
    const r = rectOf(state.target);
    const band = Math.round(4 * ratio);
    const pattern = state.refused ? null : hatchPattern(ctx, ratio, colors);
    ctx.fillStyle = pattern ?? colors.refused;
    ctx.beginPath();
    ctx.rect(r.x, r.y, r.w, r.h);
    ctx.rect(r.x + band, r.y + r.h - band, r.w - 2 * band, -(r.h - 2 * band));
    ctx.fill("evenodd");
  }

  ctx.setLineDash([2 * line, 2 * line]);
  ctx.lineWidth = line;
  ctx.strokeStyle = colors.preview;
  for (const g of state.ghosts) {
    const r = rectOf(g);
    ctx.strokeRect(r.x + half, r.y + half, r.w - line, r.h - line);
  }
  if (state.line !== null && state.line.length >= 2) {
    ctx.strokeStyle = state.refused ? colors.refused : colors.preview;
    ctx.beginPath();
    state.line.forEach((p, i) => {
      const x = dx(p[0]) + half;
      const y = dy(p[1]) + half;
      if (i === 0) {
        ctx.moveTo(x, y);
      } else {
        ctx.lineTo(x, y);
      }
    });
    ctx.stroke();
  }
  if (state.band !== null) {
    const r = rectOf(state.band);
    ctx.fillStyle = colors.bandFill;
    ctx.fillRect(r.x, r.y, r.w, r.h);
    ctx.strokeStyle = colors.band;
    ctx.strokeRect(r.x + half, r.y + half, Math.max(0, r.w - line), Math.max(0, r.h - line));
  }
  ctx.setLineDash([]);
}

/** The overlay colours of the current theme, from CSS custom properties. */
export function overlayColors(element: Element): OverlayColors {
  const style = getComputedStyle(element);
  const get = (name: string, fallback: string) => style.getPropertyValue(name).trim() || fallback;
  return {
    handleFill: get("--overlay-handle-fill", "#ffffff"),
    handleLine: get("--overlay-handle-line", "#000000"),
    hatch: get("--overlay-hatch", "#000000"),
    hatchPaper: get("--overlay-hatch-paper", "#ffffff"),
    preview: get("--overlay-preview", "#000000"),
    refused: get("--overlay-refused", "#c42b1c"),
    band: get("--overlay-band", "#1f5fbf"),
    bandFill: get("--overlay-band-fill", "rgba(31, 95, 191, 0.08)"),
  };
}
