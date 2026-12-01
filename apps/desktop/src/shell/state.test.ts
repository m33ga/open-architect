import { describe, expect, it } from "vitest";
import {
  DEFAULT_LAYOUT,
  DEFAULT_WIDTH,
  type LayoutState,
  layoutReducer,
  loadLayout,
  PANEL_MAX,
  PANEL_MIN,
  saveLayout,
} from "./layout";
import {
  DEFAULT_PREFERENCES,
  effectiveTheme,
  loadPreferences,
  type Preferences,
  savePreferences,
} from "./preferences";
import type { KeyValueStore } from "./storage";
import {
  EMPTY_WORKSPACE,
  loadWorkspace,
  parseWorkspace,
  saveWorkspace,
  type WorkspaceAction,
  type WorkspaceState,
  workspaceReducer,
} from "./workspace";

function memoryStore(initial: Record<string, string> = {}): KeyValueStore {
  const data = new Map(Object.entries(initial));
  return {
    getItem: (key) => data.get(key) ?? null,
    setItem: (key, value) => void data.set(key, value),
  };
}

describe("layout", () => {
  it("FR-UI-1350: toggling a region twice restores it with its previous size", () => {
    const wide = layoutReducer(DEFAULT_LAYOUT, { type: "resize", panel: "side", width: 400 });
    const hidden = layoutReducer(wide, { type: "toggle", panel: "side" });
    expect(hidden.side.visible).toBe(false);
    const shown = layoutReducer(hidden, { type: "toggle", panel: "side" });
    expect(shown.side).toEqual({ visible: true, width: 400, view: "browser" });
  });

  it("FR-UI-1359: splitters stop at the minimum width", () => {
    const narrow = layoutReducer(DEFAULT_LAYOUT, {
      type: "resize",
      panel: "inspector",
      width: 120,
    });
    expect(narrow.inspector).toEqual({ visible: true, width: PANEL_MIN });
    const wide = layoutReducer(DEFAULT_LAYOUT, { type: "resize", panel: "inspector", width: 5000 });
    expect(wide.inspector.width).toBe(PANEL_MAX);
  });

  it("FR-UI-1360: dragging below half the minimum collapses and keeps the size", () => {
    const sized = layoutReducer(DEFAULT_LAYOUT, { type: "resize", panel: "side", width: 300 });
    const collapsed = layoutReducer(sized, { type: "resize", panel: "side", width: 60 });
    expect(collapsed.side.visible).toBe(false);
    expect(collapsed.side.width).toBe(300);
  });

  it("FR-UI-1361: a double click resets the inspector to 320 pixels", () => {
    const sized = layoutReducer(DEFAULT_LAYOUT, { type: "resize", panel: "inspector", width: 500 });
    expect(layoutReducer(sized, { type: "resetSize", panel: "inspector" }).inspector.width).toBe(
      320,
    );
    expect(DEFAULT_WIDTH.inspector).toBe(320);
  });

  it("FR-UI-1370: clicking the shown activity entry collapses the side panel", () => {
    const toolbox = layoutReducer(DEFAULT_LAYOUT, { type: "activity", view: "toolbox" });
    expect(toolbox.side).toMatchObject({ visible: true, view: "toolbox" });
    const collapsed = layoutReducer(toolbox, { type: "activity", view: "toolbox" });
    expect(collapsed.side.visible).toBe(false);
    const reopened = layoutReducer(collapsed, { type: "activity", view: "toolbox" });
    expect(reopened.side.visible).toBe(true);
  });

  it("FR-UI-1372: a show view command opens the panel instead of collapsing it", () => {
    const state = layoutReducer(DEFAULT_LAYOUT, { type: "showView", view: "browser" });
    expect(state.side).toMatchObject({ visible: true, view: "browser" });
  });

  it("FR-UI-1351: Zen mode hides regions and leaves their state for the way back", () => {
    const zen = layoutReducer(DEFAULT_LAYOUT, { type: "toggleZen" });
    expect(zen.zen).toBe(true);
    expect(zen.side.visible).toBe(true);
    expect(layoutReducer(zen, { type: "exitZen" })).toEqual(DEFAULT_LAYOUT);
  });

  it("FR-UI-1366: persists sizes and visibility, never Zen mode, and repairs bad data", () => {
    const store = memoryStore();
    const state: LayoutState = {
      side: { visible: false, width: 333, view: "toolbox" },
      inspector: { visible: true, width: 288 },
      zen: true,
    };
    saveLayout(store, state);
    expect(loadLayout(store)).toEqual({ ...state, zen: false });

    const broken = memoryStore({
      "oa.layout.v1": JSON.stringify({ side: { width: -5, view: "nope" }, inspector: "x" }),
    });
    expect(loadLayout(broken)).toEqual({
      side: { visible: true, width: PANEL_MIN, view: "browser" },
      inspector: DEFAULT_LAYOUT.inspector,
      zen: false,
    });
    expect(loadLayout(memoryStore({ "oa.layout.v1": "{not json" }))).toEqual(DEFAULT_LAYOUT);
  });
});

describe("preferences", () => {
  it("FR-UI-1490: the system theme follows the operating system", () => {
    expect(effectiveTheme("system", true)).toBe("dark");
    expect(effectiveTheme("system", false)).toBe("light");
    expect(effectiveTheme("light", true)).toBe("light");
  });

  it("FR-UI-1471: persists the theme and keymap choice", () => {
    const store = memoryStore();
    const chosen: Preferences = {
      theme: "dark",
      keymap: "ea",
      snapToGrid: false,
      gridSize: 20,
      hidePasteAsNewDialog: true,
      pinnedToolboxPages: ["class"],
      checkForUpdatesAtStart: true,
    };
    savePreferences(store, chosen);
    expect(loadPreferences(store)).toEqual(chosen);
    expect(
      loadPreferences(
        memoryStore({
          "oa.preferences.v1": '{"theme":"neon","keymap":"vim","snapToGrid":3,"gridSize":7}',
        }),
      ),
    ).toEqual(DEFAULT_PREFERENCES);
  });
});

describe("workspace", () => {
  const a = {
    type: "open",
    diagram: { source: "sample", id: "a" },
    title: "A",
    kind: "class",
  } as const;
  const b = {
    type: "open",
    diagram: { source: "sample", id: "b" },
    title: "B",
    kind: null,
  } as const;
  const c = {
    type: "open",
    diagram: { source: "sample", id: "c" },
    title: "C",
    kind: null,
  } as const;

  function opened(): WorkspaceState {
    return [a, b, c].reduce(workspaceReducer, EMPTY_WORKSPACE);
  }

  it("FR-UI-1398: opens each diagram once, as a tab right of the active one", () => {
    const state = opened();
    expect(state.tabs.map((t) => t.title)).toEqual(["A", "B", "C"]);
    expect(state.active).toBe("sample:c");
    const again = workspaceReducer(
      workspaceReducer(state, { type: "activate", key: "sample:a" }),
      b,
    );
    expect(again.tabs).toHaveLength(3);
    expect(again.active).toBe("sample:b");
  });

  it("FR-UI-1408: closing the active tab activates its neighbour", () => {
    const middle = workspaceReducer(opened(), { type: "activate", key: "sample:b" });
    const closed = workspaceReducer(middle, { type: "close", key: "sample:b" });
    expect(closed.active).toBe("sample:c");
    const last = workspaceReducer(closed, { type: "close", key: "sample:c" });
    expect(last.active).toBe("sample:a");
    expect(workspaceReducer(last, { type: "close", key: "sample:a" })).toEqual(EMPTY_WORKSPACE);
  });

  it("cycles through tabs in both directions", () => {
    const state = opened();
    expect(workspaceReducer(state, { type: "cycle", direction: 1 }).active).toBe("sample:a");
    expect(workspaceReducer(state, { type: "cycle", direction: -1 }).active).toBe("sample:b");
  });

  it("FR-UI-1411: restores tabs with their zoom, pan and profile", () => {
    const store = memoryStore();
    let state = opened();
    state = workspaceReducer(state, {
      type: "setView",
      key: "sample:a",
      view: { zoom: 1.5, x: -20, y: 4 },
    });
    state = workspaceReducer(state, { type: "setProfile", key: "sample:a", profile: "VP-C" });
    saveWorkspace(store, state);
    expect(loadWorkspace(store)).toEqual(state);
  });

  it("drops invalid persisted tabs", () => {
    const store = memoryStore({
      "oa.workspace.v1": JSON.stringify({
        tabs: [
          { diagram: { source: "sample", id: "a" }, title: "A", view: { zoom: 99, x: 0, y: 0 } },
          { diagram: { source: "elsewhere", id: "b" }, title: "B" },
          { diagram: { source: "sample", id: "a" }, title: "duplicate" },
        ],
        active: "sample:missing",
      }),
    });
    const state = loadWorkspace(store);
    expect(state.tabs).toHaveLength(1);
    expect(state.tabs[0]?.view?.zoom).toBe(4);
    expect(state.active).toBe("sample:a");
  });
});

describe("tab order and pinned tabs", () => {
  const open = (id: string): WorkspaceAction => ({
    type: "open",
    diagram: { source: "project", id },
    title: id,
    kind: null,
  });
  const keys = (s: WorkspaceState) => s.tabs.map((t) => `${t.diagram.id}${t.pinned ? "*" : ""}`);
  const start = [open("a"), open("b"), open("c")].reduce(workspaceReducer, EMPTY_WORKSPACE);

  it("moves a tab by dragging it", () => {
    expect(keys(workspaceReducer(start, { type: "move", key: "project:c", to: 0 }))).toEqual([
      "c",
      "a",
      "b",
    ]);
  });

  it("keeps pinned tabs at the left and through Close Other Tabs", () => {
    const pinned = workspaceReducer(start, { type: "pin", key: "project:c", pinned: true });
    expect(keys(pinned)).toEqual(["c*", "a", "b"]);
    // An unpinned tab cannot move between the pinned ones.
    expect(keys(workspaceReducer(pinned, { type: "move", key: "project:b", to: 0 }))).toEqual([
      "c*",
      "b",
      "a",
    ]);
    const others = workspaceReducer(pinned, { type: "closeOthers", key: "project:a" });
    expect(keys(others)).toEqual(["c*", "a"]);
    expect(keys(workspaceReducer(pinned, { type: "closeOthers", key: null }))).toEqual(["c*"]);
    const unpinned = workspaceReducer(pinned, { type: "pin", key: "project:c", pinned: false });
    expect(keys(unpinned)).toEqual(["c", "a", "b"]);
  });

  it("remembers pinned tabs", () => {
    const pinned = workspaceReducer(start, { type: "pin", key: "project:b", pinned: true });
    expect(keys(parseWorkspace(JSON.parse(JSON.stringify(pinned))) ?? EMPTY_WORKSPACE)).toEqual([
      "b*",
      "a",
      "c",
    ]);
  });
});
