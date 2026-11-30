// The Browser tree as data: lazily loaded child lists, expansion, the
// flattened rows a virtualised list shows, keyboard movement and the
// filtered view that keeps the ancestors of every match visible
// (FR-UI-1377 to FR-UI-1382). Pure functions, unit tested without React.

import type { BrowserChange, TreeItem } from "../bindings/project";

/** The key of the model roots in the child map. */
export const ROOT = "";

/** Child lists by parent GUID (ROOT for the model roots). */
export type Children = ReadonlyMap<string, readonly TreeItem[]>;

/** One visible row. */
export interface Row {
  item: TreeItem;
  depth: number;
  /** Parent GUID, ROOT for a model root. */
  parent: string;
  expanded: boolean;
  /** The children are being loaded. */
  loading: boolean;
}

/**
 * The loaded levels a structural change makes stale: the level an item is
 * listed under now, the level that listed it before (a move), and the
 * level listing its parent, whose child count may have changed. Levels
 * that are not loaded are read when they are opened.
 */
export function levelsShowing(children: Children, changes: readonly BrowserChange[]): string[] {
  const out = new Set<string>();
  const holding = (guid: string) => {
    for (const [parent, items] of children) {
      if (items.some((i) => i.guid === guid)) {
        out.add(parent);
      }
    }
  };
  for (const change of changes) {
    if (children.has(change.parent)) {
      out.add(change.parent);
    }
    holding(change.item);
    holding(change.parent);
  }
  return [...out];
}

/** Whether a node can be expanded. */
export function hasChildren(item: TreeItem): boolean {
  return item.childCount > 0;
}

/**
 * The rows of the tree: every node whose ancestors are all expanded, in
 * Browser order. With `only`, just the nodes in that set (the matches of a
 * filter and their ancestors), every ancestor expanded.
 */
export function flatten(
  children: Children,
  expanded: ReadonlySet<string>,
  only: ReadonlySet<string> | null = null,
): Row[] {
  const rows: Row[] = [];
  const walk = (parent: string, depth: number) => {
    for (const item of children.get(parent) ?? []) {
      if (only !== null && !only.has(item.guid)) {
        continue;
      }
      const open =
        hasChildren(item) &&
        (only !== null
          ? children.has(item.guid) && hasVisibleChild(item.guid)
          : expanded.has(item.guid));
      rows.push({
        item,
        depth,
        parent,
        expanded: open,
        loading: expanded.has(item.guid) && !children.has(item.guid) && hasChildren(item),
      });
      if (open) {
        walk(item.guid, depth + 1);
      }
    }
  };
  const hasVisibleChild = (guid: string) =>
    (children.get(guid) ?? []).some((c) => only === null || only.has(c.guid));
  walk(ROOT, 0);
  return rows;
}

/** The row index a key moves to (FR-UI-1379), or `null` to expand/collapse instead. */
export function keyTarget(
  rows: readonly Row[],
  at: number,
  key: string,
  page: number,
): number | null {
  const last = rows.length - 1;
  switch (key) {
    case "ArrowDown":
      return Math.min(last, at + 1);
    case "ArrowUp":
      return Math.max(0, at - 1);
    case "Home":
      return 0;
    case "End":
      return last;
    case "PageDown":
      return Math.min(last, at + page);
    case "PageUp":
      return Math.max(0, at - page);
    case "ArrowLeft": {
      // Collapsing is the caller's; otherwise move to the parent.
      const row = rows[at];
      if (row === undefined || row.expanded) {
        return null;
      }
      const parent = rows.findIndex((r) => r.item.guid === row.parent);
      return parent >= 0 ? parent : at;
    }
    case "ArrowRight": {
      const row = rows[at];
      if (row === undefined || !row.expanded) {
        return null;
      }
      return rows[at + 1]?.parent === row.item.guid ? at + 1 : at;
    }
    default:
      return null;
  }
}

/**
 * The next row whose name starts with the typed prefix, searching after
 * the current row and wrapping (FR-UI-1379 type-ahead).
 */
export function typeAhead(rows: readonly Row[], at: number, prefix: string): number | null {
  const p = prefix.toLowerCase();
  for (let i = 1; i <= rows.length; i += 1) {
    const index = (at + i) % rows.length;
    if (rows[index]?.item.name.toLowerCase().startsWith(p)) {
      return index;
    }
  }
  return null;
}

/** The rows between two GUIDs, inclusive, for Shift selection. */
export function range(rows: readonly Row[], from: string, to: string): string[] {
  const a = rows.findIndex((r) => r.item.guid === from);
  const b = rows.findIndex((r) => r.item.guid === to);
  if (a < 0 || b < 0) {
    return [to];
  }
  const [lo, hi] = a <= b ? [a, b] : [b, a];
  return rows.slice(lo, hi + 1).map((r) => r.item.guid);
}

/** Where a dragged node lands relative to a row (FR-UI-1387). */
export type DropPlace = "before" | "into" | "after";

/** The drop place for a pointer at `fraction` (0 top, 1 bottom) of a row. */
export function dropPlace(target: TreeItem, fraction: number): DropPlace {
  const container = target.kind === "package" || target.kind === "element";
  if (!container) {
    return fraction < 0.5 ? "before" : "after";
  }
  if (fraction < 0.25) {
    return "before";
  }
  return fraction > 0.75 ? "after" : "into";
}

/**
 * Where a dropped node goes: the new parent and, for "before" and
 * "after", its position among the siblings of the same kind. `null` when
 * the drop is not possible (onto itself or one of its descendants).
 */
export function dropDestination(
  rows: readonly Row[],
  dragged: TreeItem,
  target: Row,
  place: DropPlace,
  ancestorsOfTarget: readonly string[],
): { parent: string; position: number | null } | null {
  if (target.item.guid === dragged.guid || ancestorsOfTarget.includes(dragged.guid)) {
    return null;
  }
  if (place === "into") {
    return { parent: target.item.guid, position: null };
  }
  if (target.parent === ROOT) {
    // Model roots have no parent to move into.
    return null;
  }
  const siblings = rows
    .filter((r) => r.parent === target.parent && r.item.kind === dragged.kind)
    .map((r) => r.item.guid)
    .filter((g) => g !== dragged.guid);
  const index = siblings.indexOf(target.item.guid);
  const position =
    target.item.kind !== dragged.kind ? null : place === "before" ? index : index + 1;
  return { parent: target.parent, position: position !== null && position < 0 ? null : position };
}
