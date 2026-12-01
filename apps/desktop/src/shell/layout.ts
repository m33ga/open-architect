// Layout of the workbench: which side regions are visible, how wide they
// are and which view the side panel shows. A pure reducer, persisted per
// user (FR-UI-1349, FR-UI-1366).

import { isRecord, type KeyValueStore, readJson, writeJson } from "./storage";

/** Views of the primary side panel. */
export type SideView = "browser" | "toolbox" | "agents";
export const SIDE_VIEWS: readonly SideView[] = ["browser", "toolbox", "agents"];

/** Regions with a size. */
export type Panel = "side" | "inspector";

export interface PanelState {
  visible: boolean;
  /** Width in CSS pixels, kept while the panel is hidden. */
  width: number;
}

export interface LayoutState {
  side: PanelState & { view: SideView };
  inspector: PanelState;
  /** Zen mode hides every region except the editor area (FR-UI-1351). */
  zen: boolean;
}

/** Smallest width of a side panel or the inspector (FR-UI-1359). */
export const PANEL_MIN = 170;
/** Largest width of a side panel or the inspector. */
export const PANEL_MAX = 640;
/** Default widths; the inspector's is fixed by FR-UI-1361. */
export const DEFAULT_WIDTH: Readonly<Record<Panel, number>> = { side: 272, inspector: 320 };

export const DEFAULT_LAYOUT: LayoutState = {
  side: { visible: true, width: DEFAULT_WIDTH.side, view: "browser" },
  inspector: { visible: true, width: DEFAULT_WIDTH.inspector },
  zen: false,
};

export type LayoutAction =
  | { type: "toggle"; panel: Panel }
  | { type: "show"; panel: Panel }
  /** A click on an activity bar entry (FR-UI-1370). */
  | { type: "activity"; view: SideView }
  /** Shows a side view, opening the panel if needed (FR-UI-1372). */
  | { type: "showView"; view: SideView }
  /** A splitter drag to `width` (FR-UI-1359, FR-UI-1360). */
  | { type: "resize"; panel: Panel; width: number }
  /** A splitter double click (FR-UI-1361). */
  | { type: "resetSize"; panel: Panel }
  | { type: "toggleZen" }
  | { type: "exitZen" }
  | { type: "reset" };

function withPanel(state: LayoutState, panel: Panel, change: Partial<PanelState>): LayoutState {
  return panel === "side"
    ? { ...state, side: { ...state.side, ...change } }
    : { ...state, inspector: { ...state.inspector, ...change } };
}

export function layoutReducer(state: LayoutState, action: LayoutAction): LayoutState {
  switch (action.type) {
    case "toggle":
      return {
        ...withPanel(state, action.panel, { visible: !state[action.panel].visible }),
        zen: false,
      };
    case "show":
      return { ...withPanel(state, action.panel, { visible: true }), zen: false };
    case "activity":
      if (state.side.view === action.view && state.side.visible && !state.zen) {
        return withPanel(state, "side", { visible: false });
      }
      return { ...state, side: { ...state.side, view: action.view, visible: true }, zen: false };
    case "showView":
      return { ...state, side: { ...state.side, view: action.view, visible: true }, zen: false };
    case "resize": {
      if (!Number.isFinite(action.width)) {
        return state;
      }
      // Dragged below half the minimum: collapse and keep the last width.
      if (action.width < PANEL_MIN / 2) {
        return withPanel(state, action.panel, { visible: false });
      }
      const width = Math.round(Math.min(PANEL_MAX, Math.max(PANEL_MIN, action.width)));
      return withPanel(state, action.panel, { visible: true, width });
    }
    case "resetSize":
      return withPanel(state, action.panel, { width: DEFAULT_WIDTH[action.panel] });
    case "toggleZen":
      return { ...state, zen: !state.zen };
    case "exitZen":
      return state.zen ? { ...state, zen: false } : state;
    case "reset":
      return DEFAULT_LAYOUT;
  }
}

const STORAGE_KEY = "oa.layout.v1";

function parsePanel(value: unknown, fallback: PanelState): PanelState {
  if (!isRecord(value)) {
    return fallback;
  }
  const width = typeof value["width"] === "number" ? value["width"] : fallback.width;
  return {
    visible: typeof value["visible"] === "boolean" ? value["visible"] : fallback.visible,
    width: Math.min(
      PANEL_MAX,
      Math.max(PANEL_MIN, Number.isFinite(width) ? width : fallback.width),
    ),
  };
}

/** Parses persisted layout data, repairing every invalid field. */
export function parseLayout(value: unknown): LayoutState | null {
  if (!isRecord(value)) {
    return null;
  }
  const side = isRecord(value["side"]) ? value["side"] : {};
  const view = SIDE_VIEWS.find((v) => v === side["view"]) ?? DEFAULT_LAYOUT.side.view;
  return {
    side: { ...parsePanel(side, DEFAULT_LAYOUT.side), view },
    inspector: parsePanel(value["inspector"], DEFAULT_LAYOUT.inspector),
    // Zen mode is a temporary state and never restored.
    zen: false,
  };
}

export function loadLayout(store: KeyValueStore | null): LayoutState {
  return readJson(store, STORAGE_KEY, parseLayout, DEFAULT_LAYOUT);
}

export function saveLayout(store: KeyValueStore | null, state: LayoutState): void {
  writeJson(store, STORAGE_KEY, { side: state.side, inspector: state.inspector });
}
