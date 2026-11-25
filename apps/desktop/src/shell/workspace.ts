// The open editor tabs and their view state (zoom, pan, visual profile),
// as a pure reducer persisted between sessions (FR-UI-1411).

import type { DiagramRef, VisualProfile } from "../bindings/diagram";
import { clampZoom, type Viewport } from "../canvas/viewport";
import { isRecord, type KeyValueStore, readJson, writeJson } from "./storage";

/** An open diagram. */
export interface EditorTab {
  /** Unique per diagram: one tab per diagram. */
  key: string;
  diagram: DiagramRef;
  title: string;
  /** Diagram kind abbreviation such as `class`, when known. */
  kind: string | null;
  /** Visual profile override; `null` draws with the diagram's own. */
  profile: VisualProfile | null;
  /** Zoom and pan; `null` until the diagram is first shown. */
  view: Viewport | null;
}

export interface WorkspaceState {
  tabs: EditorTab[];
  active: string | null;
}

export const EMPTY_WORKSPACE: WorkspaceState = { tabs: [], active: null };

export type WorkspaceAction =
  | { type: "open"; diagram: DiagramRef; title: string; kind: string | null }
  | { type: "close"; key: string }
  | { type: "activate"; key: string }
  | { type: "cycle"; direction: 1 | -1 }
  | { type: "setView"; key: string; view: Viewport }
  | { type: "setProfile"; key: string; profile: VisualProfile | null };

/** The tab key of a diagram. */
export function tabKey(diagram: DiagramRef): string {
  return `${diagram.source}:${diagram.id}`;
}

function update(state: WorkspaceState, key: string, change: Partial<EditorTab>): WorkspaceState {
  return { ...state, tabs: state.tabs.map((t) => (t.key === key ? { ...t, ...change } : t)) };
}

export function workspaceReducer(state: WorkspaceState, action: WorkspaceAction): WorkspaceState {
  switch (action.type) {
    case "open": {
      const key = tabKey(action.diagram);
      if (state.tabs.some((t) => t.key === key)) {
        return { ...state, active: key };
      }
      const tab: EditorTab = {
        key,
        diagram: action.diagram,
        title: action.title,
        kind: action.kind,
        profile: null,
        view: null,
      };
      // A new tab opens to the right of the active one.
      const at = state.tabs.findIndex((t) => t.key === state.active);
      const tabs = [...state.tabs];
      tabs.splice(at < 0 ? tabs.length : at + 1, 0, tab);
      return { tabs, active: key };
    }
    case "close": {
      const index = state.tabs.findIndex((t) => t.key === action.key);
      if (index < 0) {
        return state;
      }
      const tabs = state.tabs.filter((t) => t.key !== action.key);
      if (state.active !== action.key) {
        return { ...state, tabs };
      }
      // Closing the active tab activates its right neighbour, else its left.
      const next = tabs[index] ?? tabs[index - 1];
      return { tabs, active: next?.key ?? null };
    }
    case "activate":
      return state.tabs.some((t) => t.key === action.key)
        ? { ...state, active: action.key }
        : state;
    case "cycle": {
      if (state.tabs.length === 0) {
        return state;
      }
      const index = state.tabs.findIndex((t) => t.key === state.active);
      const n = state.tabs.length;
      const next = state.tabs[(index + action.direction + n) % n];
      return next ? { ...state, active: next.key } : state;
    }
    case "setView":
      return update(state, action.key, { view: action.view });
    case "setProfile":
      return update(state, action.key, { profile: action.profile });
  }
}

const STORAGE_KEY = "oa.workspace.v1";
const PROFILES: readonly VisualProfile[] = ["VP-A", "VP-B", "VP-C", "VP-D"];

function parseView(value: unknown): Viewport | null {
  if (!isRecord(value)) {
    return null;
  }
  const { zoom, x, y } = value;
  if (![zoom, x, y].every((n) => typeof n === "number" && Number.isFinite(n))) {
    return null;
  }
  return { zoom: clampZoom(zoom as number), x: x as number, y: y as number };
}

function parseTab(value: unknown): EditorTab | null {
  if (!isRecord(value) || !isRecord(value["diagram"])) {
    return null;
  }
  const { source, id } = value["diagram"];
  if (source !== "sample" || typeof id !== "string" || typeof value["title"] !== "string") {
    return null;
  }
  const diagram: DiagramRef = { source, id };
  return {
    key: tabKey(diagram),
    diagram,
    title: value["title"],
    kind: typeof value["kind"] === "string" ? value["kind"] : null,
    profile: PROFILES.find((p) => p === value["profile"]) ?? null,
    view: parseView(value["view"]),
  };
}

/** Parses persisted tabs, dropping invalid and duplicate entries. */
export function parseWorkspace(value: unknown): WorkspaceState | null {
  if (!isRecord(value) || !Array.isArray(value["tabs"])) {
    return null;
  }
  const tabs: EditorTab[] = [];
  for (const raw of value["tabs"]) {
    const tab = parseTab(raw);
    if (tab !== null && !tabs.some((t) => t.key === tab.key)) {
      tabs.push(tab);
    }
  }
  const active = tabs.find((t) => t.key === value["active"])?.key ?? tabs[0]?.key ?? null;
  return { tabs, active };
}

export function loadWorkspace(store: KeyValueStore | null): WorkspaceState {
  return readJson(store, STORAGE_KEY, parseWorkspace, EMPTY_WORKSPACE);
}

export function saveWorkspace(store: KeyValueStore | null, state: WorkspaceState): void {
  writeJson(store, STORAGE_KEY, state);
}
