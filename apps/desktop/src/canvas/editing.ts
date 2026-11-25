// Pure rules of direct manipulation on the diagram view: selection changes,
// grid snapping, the preview of a move or a resize, and the bend point list
// of a connector being reshaped. Positions come from the geometry the
// renderer reported (see src-tauri/src/canvas.rs); these functions only turn
// pointer movement into the values a command commits, so the preview and
// the committed change are the same numbers.

import type { Box2, ElementGeometry, Handle } from "../bindings/canvas";

/** What is selected on a diagram. */
export interface Selection {
  /** Selected element GUIDs, in selection order. */
  elements: string[];
  /** Selected connector GUIDs. */
  connectors: string[];
  /**
   * The context element: alignment and size matching follow it
   * (FR-DGM-328); the last element clicked.
   */
  context: string | null;
}

export const EMPTY_SELECTION: Selection = { elements: [], connectors: [], context: null };

/** Every selected GUID, elements first. */
export function selectedIds(selection: Selection): string[] {
  return [...selection.elements, ...selection.connectors];
}

export function isEmpty(selection: Selection): boolean {
  return selection.elements.length === 0 && selection.connectors.length === 0;
}

/** What a click on an item does to the selection (FR-DGM-325, FR-DGM-326). */
export function clickSelect(
  selection: Selection,
  item: { kind: "element" | "connector"; id: string },
  toggle: boolean,
): Selection {
  const list = item.kind === "element" ? selection.elements : selection.connectors;
  const has = list.includes(item.id);
  if (!toggle) {
    if (has) {
      // A selected item keeps the selection, so it can be dragged as a
      // whole; it becomes the context element (FR-DGM-328).
      return item.kind === "element" ? { ...selection, context: item.id } : selection;
    }
    return item.kind === "element"
      ? { elements: [item.id], connectors: [], context: item.id }
      : { elements: [], connectors: [item.id], context: null };
  }
  const next = has ? list.filter((id) => id !== item.id) : [...list, item.id];
  if (item.kind === "element") {
    const context = has
      ? selection.context === item.id
        ? (next.at(-1) ?? null)
        : selection.context
      : item.id;
    return { ...selection, elements: next, context };
  }
  return { ...selection, connectors: next };
}

/**
 * A plain click without a drag on an element that was already part of a
 * multiple selection reduces the selection to that element (FR-DGM-329).
 */
export function reduceTo(id: string): Selection {
  return { elements: [id], connectors: [], context: id };
}

/** The selection after a selection rectangle (FR-DGM-327). */
export function bandSelect(
  selection: Selection,
  within: { elements: string[]; connectors: string[] },
  additive: boolean,
): Selection {
  if (!additive) {
    return {
      elements: within.elements,
      connectors: within.connectors,
      context: within.elements.at(-1) ?? null,
    };
  }
  const elements = [
    ...selection.elements,
    ...within.elements.filter((e) => !selection.elements.includes(e)),
  ];
  const connectors = [
    ...selection.connectors,
    ...within.connectors.filter((c) => !selection.connectors.includes(c)),
  ];
  return { elements, connectors, context: selection.context ?? elements.at(-1) ?? null };
}

/** Keeps only selected items that still exist. */
export function prune(
  selection: Selection,
  elements: ReadonlySet<string>,
  connectors: ReadonlySet<string>,
): Selection {
  const kept = selection.elements.filter((e) => elements.has(e));
  return {
    elements: kept,
    connectors: selection.connectors.filter((c) => connectors.has(c)),
    context:
      selection.context !== null && elements.has(selection.context)
        ? selection.context
        : (kept.at(-1) ?? null),
  };
}

/** Grid options (FR-DGM-371 to FR-DGM-373). */
export interface Grid {
  snap: boolean;
  /** Grid pitch in diagram pixels. */
  size: number;
}

export const DEFAULT_GRID: Grid = { snap: true, size: 10 };

export function snapValue(value: number, grid: Grid): number {
  return grid.snap && grid.size > 0 ? Math.round(value / grid.size) * grid.size : Math.round(value);
}

/**
 * The offset of a move: the pointer offset, constrained to one axis with
 * Shift (FR-DGM-349), adjusted so the anchor element's top left corner
 * lands on the grid (FR-DGM-372). Whole pixels.
 */
export function moveOffset(
  anchor: Box2,
  dx: number,
  dy: number,
  grid: Grid,
  constrain: boolean,
): { dx: number; dy: number } {
  let x = dx;
  let y = dy;
  if (constrain) {
    if (Math.abs(x) >= Math.abs(y)) {
      y = 0;
    } else {
      x = 0;
    }
  }
  const left = snapValue(anchor.x + x, grid);
  const top = snapValue(anchor.y + y, grid);
  return {
    dx: x === 0 && constrain ? 0 : left - anchor.x,
    dy: y === 0 && constrain ? 0 : top - anchor.y,
  };
}

/** Moves boxes by an offset. */
export function moved(box: Box2, offset: { dx: number; dy: number }): Box2 {
  return { x: box.x + offset.dx, y: box.y + offset.dy, w: box.w, h: box.h };
}

const EDGES: Readonly<Record<Handle, readonly [number, number]>> = {
  topLeft: [-1, -1],
  top: [0, -1],
  topRight: [1, -1],
  right: [1, 0],
  bottomRight: [1, 1],
  bottom: [0, 1],
  bottomLeft: [-1, 1],
  left: [-1, 0],
};

/**
 * The bounds after dragging a resize handle by a pointer offset: the
 * dragged edges follow the pointer and snap to the grid, the opposite
 * edges stay, and the size never drops below the element's minimum
 * (FR-DGM-359, FR-VIS-151).
 */
export function resized(
  element: Pick<ElementGeometry, "rect" | "minWidth" | "minHeight">,
  handle: Handle,
  dx: number,
  dy: number,
  grid: Grid,
): Box2 {
  const [hx, hy] = EDGES[handle];
  const r = element.rect;
  let left = r.x;
  let right = r.x + r.w;
  let top = r.y;
  let bottom = r.y + r.h;
  const minW = Math.max(1, Math.ceil(element.minWidth));
  const minH = Math.max(1, Math.ceil(element.minHeight));
  if (hx < 0) {
    left = Math.min(snapValue(r.x + dx, grid), right - minW);
  } else if (hx > 0) {
    right = Math.max(snapValue(r.x + r.w + dx, grid), left + minW);
  }
  if (hy < 0) {
    top = Math.min(snapValue(r.y + dy, grid), bottom - minH);
  } else if (hy > 0) {
    bottom = Math.max(snapValue(r.y + r.h + dy, grid), top + minH);
  }
  return { x: left, y: top, w: right - left, h: bottom - top };
}

/** The CSS cursor of a resize handle. */
export function handleCursor(handle: Handle): string {
  switch (handle) {
    case "topLeft":
    case "bottomRight":
      return "nwse-resize";
    case "topRight":
    case "bottomLeft":
      return "nesw-resize";
    case "top":
    case "bottom":
      return "ns-resize";
    case "left":
    case "right":
      return "ew-resize";
  }
}

/** A point. */
export type Pt = readonly [number, number];

/**
 * Where a new bend point goes in a connector's waypoint list when the user
 * adds one on drawn segment `segment` (FR-DGM-512): the drawn line runs
 * source, waypoints..., target, so segment `i` starts at waypoint `i - 1`.
 * With routed styles the drawn line has more points than waypoints; the
 * new point then goes after every waypoint that lies before the segment.
 */
export function bendInsertIndex(
  drawn: readonly Pt[],
  waypoints: readonly Pt[],
  segment: number,
): number {
  if (drawn.length === waypoints.length + 2) {
    return Math.min(segment, waypoints.length);
  }
  // Count the waypoints that the drawn line passes before the segment.
  let count = 0;
  for (let i = 1; i <= segment && i < drawn.length; i += 1) {
    const p = drawn[i];
    if (p !== undefined && waypoints.some((w) => w[0] === p[0] && w[1] === p[1])) {
      count += 1;
    }
  }
  return Math.min(count, waypoints.length);
}

/** Rounds a point to whole pixels. */
export function whole(p: Pt): [number, number] {
  return [Math.round(p[0]), Math.round(p[1])];
}

/** Normalises a rectangle drawn from one corner to another. */
export function band(a: Pt, b: Pt): Box2 {
  return {
    x: Math.min(a[0], b[0]),
    y: Math.min(a[1], b[1]),
    w: Math.abs(a[0] - b[0]),
    h: Math.abs(a[1] - b[1]),
  };
}

/** Whether a pointer moved far enough to start a drag, in CSS pixels. */
export function isDrag(dx: number, dy: number): boolean {
  return Math.hypot(dx, dy) >= 3;
}
