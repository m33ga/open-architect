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
  /** Kept at the left and by "Close Other Tabs" and "Close All Tabs". */
  pinned: boolean;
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
  | { type: "setProfile"; key: string; profile: VisualProfile | null }
  /** Renames the tab of a diagram, after the diagram was renamed. */
  | { type: "retitle"; key: string; title: string; kind: string | null }
  /** Closes every tab of a source, for example when the project closes. */
  | { type: "closeSource"; source: DiagramRef["source"] }
  /** Reopens tabs saved for a project (FR-UI-1411). */
  | { type: "restore"; tabs: EditorTab[]; active: string | null }
  /** Moves a tab to a position, within its group (pinned or not). */
  | { type: "move"; key: string; to: number }
  /** Pins or unpins a tab. */
  | { type: "pin"; key: string; pinned: boolean }
  /** Closes every unpinned tab except `key` (all unpinned when `null`). */
  | { type: "closeOthers"; key: string | null };

/** Pinned tabs first, each group in its own order. */
function pinnedFirst(tabs: EditorTab[]): EditorTab[] {
  return [...tabs.filter((t) => t.pinned), ...tabs.filter((t) => !t.pinned)];
}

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
        pinned: false,
      };
      // A new tab opens to the right of the active one, after the pinned.
      const at = state.tabs.findIndex((t) => t.key === state.active);
      const tabs = [...state.tabs];
      tabs.splice(at < 0 ? tabs.length : at + 1, 0, tab);
      return { tabs: pinnedFirst(tabs), active: key };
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
    case "retitle": {
      const tab = state.tabs.find((t) => t.key === action.key);
      return tab === undefined || (tab.title === action.title && tab.kind === action.kind)
        ? state
        : update(state, action.key, { title: action.title, kind: action.kind });
    }
    case "closeSource": {
      const tabs = state.tabs.filter((t) => t.diagram.source !== action.source);
      if (tabs.length === state.tabs.length) {
        return state;
      }
      const active = tabs.some((t) => t.key === state.active)
        ? state.active
        : (tabs[0]?.key ?? null);
      return { tabs, active };
    }
    case "move": {
      const from = state.tabs.findIndex((t) => t.key === action.key);
      const tab = state.tabs[from];
      if (tab === undefined) {
        return state;
      }
      const tabs = state.tabs.filter((t) => t.key !== action.key);
      const to = Math.max(0, Math.min(tabs.length, action.to));
      tabs.splice(to, 0, tab);
      const ordered = pinnedFirst(tabs);
      return ordered.every((t, i) => t === state.tabs[i]) ? state : { ...state, tabs: ordered };
    }
    case "pin": {
      const tab = state.tabs.find((t) => t.key === action.key);
      if (tab === undefined || tab.pinned === action.pinned) {
        return state;
      }
      // A pinned tab goes to the end of the pinned ones; an unpinned one
      // to the start of the others.
      const rest = state.tabs.filter((t) => t.key !== action.key);
      const changed = { ...tab, pinned: action.pinned };
      const pinned = rest.filter((t) => t.pinned);
      const others = rest.filter((t) => !t.pinned);
      return {
        ...state,
        tabs: [...pinned, changed, ...others].sort((a, b) => Number(b.pinned) - Number(a.pinned)),
      };
    }
    case "closeOthers": {
      const tabs = state.tabs.filter((t) => t.pinned || t.key === action.key);
      if (tabs.length === state.tabs.length) {
        return state;
      }
      const active = tabs.some((t) => t.key === state.active)
        ? state.active
        : (action.key ?? tabs[0]?.key ?? null);
      return { tabs, active };
    }
    case "restore": {
      const tabs = [...state.tabs];
      for (const tab of action.tabs) {
        if (!tabs.some((t) => t.key === tab.key)) {
          tabs.push(tab);
        }
      }
      const active =
        action.active !== null && tabs.some((t) => t.key === action.active)
          ? action.active
          : state.active;
      return { tabs, active };
    }
  }
}

const STORAGE_KEY = "oa.workspace.v1";
const PROFILES: readonly VisualProfile[] = ["EA", "VP-A", "VP-B", "VP-C", "VP-D"];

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
  if (
    (source !== "sample" && source !== "project") ||
    typeof id !== "string" ||
    typeof value["title"] !== "string"
  ) {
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
    pinned: value["pinned"] === true,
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
  return { tabs: pinnedFirst(tabs), active };
}

export function loadWorkspace(store: KeyValueStore | null): WorkspaceState {
  return readJson(store, STORAGE_KEY, parseWorkspace, EMPTY_WORKSPACE);
}

export function saveWorkspace(store: KeyValueStore | null, state: WorkspaceState): void {
  writeJson(store, STORAGE_KEY, state);
}

const PROJECT_TABS_KEY = "oa.projectTabs.v1";
/** Projects whose tabs are remembered. */
const PROJECT_TABS_LIMIT = 20;

/** The tabs saved for each project, by project path (FR-UI-1411). */
export function loadProjectTabs(store: KeyValueStore | null, path: string): WorkspaceState {
  const all = readJson(store, PROJECT_TABS_KEY, (v) => (isRecord(v) ? v : null), {});
  return parseWorkspace(all[path.toLowerCase()]) ?? EMPTY_WORKSPACE;
}

/** Saves the project tabs of a workspace for the project at `path`. */
export function saveProjectTabs(
  store: KeyValueStore | null,
  path: string,
  state: WorkspaceState,
): void {
  const all = readJson(store, PROJECT_TABS_KEY, (v) => (isRecord(v) ? v : null), {});
  const tabs = state.tabs.filter((t) => t.diagram.source === "project");
  const active = tabs.some((t) => t.key === state.active) ? state.active : (tabs[0]?.key ?? null);
  const next: Record<string, unknown> = { ...all };
  delete next[path.toLowerCase()];
  next[path.toLowerCase()] = { tabs, active };
  const keys = Object.keys(next);
  for (const old of keys.slice(0, Math.max(0, keys.length - PROJECT_TABS_LIMIT))) {
    delete next[old];
  }
  writeJson(store, PROJECT_TABS_KEY, next);
}
