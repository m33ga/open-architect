import { describe, expect, it } from "vitest";
import {
  band,
  bandSelect,
  bendInsertIndex,
  clickSelect,
  DEFAULT_GRID,
  EMPTY_SELECTION,
  handleCursor,
  isDrag,
  moveOffset,
  prune,
  reduceTo,
  resized,
  type Selection,
  selectedIds,
  snapValue,
} from "./editing";

const element = (id: string) => ({ kind: "element" as const, id });
const connector = (id: string) => ({ kind: "connector" as const, id });

describe("selection", () => {
  it("FR-DGM-325: a click selects one item and makes it the context element", () => {
    const one = clickSelect(EMPTY_SELECTION, element("a"), false);
    expect(one).toEqual({ elements: ["a"], connectors: [], context: "a" });
    const line = clickSelect(one, connector("l"), false);
    expect(line).toEqual({ elements: [], connectors: ["l"], context: null });
  });

  it("FR-DGM-326: Ctrl or Shift click toggles items in and out", () => {
    let s: Selection = clickSelect(EMPTY_SELECTION, element("a"), false);
    s = clickSelect(s, element("b"), true);
    s = clickSelect(s, connector("l"), true);
    expect(s).toEqual({ elements: ["a", "b"], connectors: ["l"], context: "b" });
    s = clickSelect(s, element("b"), true);
    expect(s).toEqual({ elements: ["a"], connectors: ["l"], context: "a" });
    expect(selectedIds(s)).toEqual(["a", "l"]);
  });

  it("FR-DGM-328, FR-DGM-329: clicking a selected element keeps the selection for dragging", () => {
    const s = { elements: ["a", "b"], connectors: [], context: "a" };
    expect(clickSelect(s, element("b"), false)).toEqual({ ...s, context: "b" });
    expect(reduceTo("b")).toEqual({ elements: ["b"], connectors: [], context: "b" });
  });

  it("FR-DGM-327: the selection rectangle replaces or adds", () => {
    const s = { elements: ["a"], connectors: [], context: "a" };
    const within = { elements: ["b", "c"], connectors: ["l"] };
    expect(bandSelect(s, within, false)).toEqual({
      elements: ["b", "c"],
      connectors: ["l"],
      context: "c",
    });
    expect(bandSelect(s, within, true)).toEqual({
      elements: ["a", "b", "c"],
      connectors: ["l"],
      context: "a",
    });
  });

  it("drops items that no longer exist", () => {
    const s = { elements: ["a", "b"], connectors: ["l"], context: "b" };
    expect(prune(s, new Set(["a"]), new Set())).toEqual({
      elements: ["a"],
      connectors: [],
      context: "a",
    });
  });
});

describe("move and resize", () => {
  const anchor = { x: 40, y: 40, w: 90, h: 70 };

  it("FR-DGM-372: moves snap the anchor's corner to the grid", () => {
    expect(moveOffset(anchor, 13, 26, DEFAULT_GRID, false)).toEqual({ dx: 10, dy: 30 });
    expect(moveOffset(anchor, 13, 26, { snap: false, size: 10 }, false)).toEqual({
      dx: 13,
      dy: 26,
    });
    expect(snapValue(14.6, { snap: false, size: 10 })).toBe(15);
  });

  it("FR-DGM-349: Shift constrains a move to one axis", () => {
    expect(moveOffset(anchor, 37, 8, DEFAULT_GRID, true)).toEqual({ dx: 40, dy: 0 });
    expect(moveOffset(anchor, 3, -48, DEFAULT_GRID, true)).toEqual({ dx: 0, dy: -50 });
  });

  it("FR-DGM-359, FR-VIS-151: resizing moves the dragged edges and keeps the minimum size", () => {
    const e = { rect: anchor, minWidth: 20, minHeight: 15 };
    expect(resized(e, "bottomRight", 21, 9, DEFAULT_GRID)).toEqual({ x: 40, y: 40, w: 110, h: 80 });
    expect(resized(e, "topLeft", -12, 4, DEFAULT_GRID)).toEqual({ x: 30, y: 40, w: 100, h: 70 });
    expect(resized(e, "left", 500, 0, DEFAULT_GRID)).toEqual({ x: 110, y: 40, w: 20, h: 70 });
    expect(resized(e, "top", 0, 500, DEFAULT_GRID)).toEqual({ x: 40, y: 95, w: 90, h: 15 });
    expect(resized(e, "right", -500, 0, DEFAULT_GRID).w).toBe(20);
    expect(handleCursor("topRight")).toBe("nesw-resize");
    expect(handleCursor("left")).toBe("ew-resize");
  });

  it("starts a drag after three pixels", () => {
    expect(isDrag(1, 2)).toBe(false);
    expect(isDrag(2, 3)).toBe(true);
    expect(band([10, 50], [4, 20])).toEqual({ x: 4, y: 20, w: 6, h: 30 });
  });
});

describe("bend points", () => {
  it("FR-DGM-512: a new bend goes between the waypoints around the clicked segment", () => {
    const drawn: [number, number][] = [
      [0, 0],
      [50, 0],
      [50, 50],
      [100, 50],
    ];
    const waypoints: [number, number][] = [
      [50, 0],
      [50, 50],
    ];
    expect(bendInsertIndex(drawn, waypoints, 0)).toBe(0);
    expect(bendInsertIndex(drawn, waypoints, 1)).toBe(1);
    expect(bendInsertIndex(drawn, waypoints, 2)).toBe(2);
    // A routed line has more drawn points than waypoints.
    expect(
      bendInsertIndex(
        [
          [0, 0],
          [10, 0],
          [10, 10],
          [20, 10],
        ],
        [],
        1,
      ),
    ).toBe(0);
  });
});
