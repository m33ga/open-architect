// The recent projects list (FR-UI-011, FR-UI-012, FR-UI-1548): the projects
// opened last, newest first, with up to 10 pinned ones kept at the top,
// persisted per user.

import { isRecord, type KeyValueStore, readJson, writeJson } from "./storage";

/** A project opened before. */
export interface RecentProject {
  /** Full path of the project file. */
  path: string;
  /** The model's name when it was last opened. */
  name: string;
  /** When it was last opened, as an ISO 8601 time. */
  opened: string;
  /** Kept at the top and never dropped. */
  pinned: boolean;
}

/** Unpinned entries kept. */
export const RECENT_LIMIT = 10;
/** Pinned entries allowed. */
export const PINNED_LIMIT = 10;

export type RecentAction =
  | { type: "opened"; path: string; name: string; at: string }
  | { type: "remove"; path: string }
  | { type: "pin"; path: string; pinned: boolean };

const samePath = (a: string, b: string) => a.toLowerCase() === b.toLowerCase();

/** Pinned first, then the rest by last opening, newest first. */
function order(list: RecentProject[]): RecentProject[] {
  const pinned = list.filter((p) => p.pinned);
  const rest = list
    .filter((p) => !p.pinned)
    .sort((a, b) => b.opened.localeCompare(a.opened))
    .slice(0, RECENT_LIMIT);
  return [...pinned, ...rest];
}

export function recentReducer(state: RecentProject[], action: RecentAction): RecentProject[] {
  switch (action.type) {
    case "opened": {
      const existing = state.find((p) => samePath(p.path, action.path));
      const entry: RecentProject = {
        path: action.path,
        name: action.name,
        opened: action.at,
        pinned: existing?.pinned ?? false,
      };
      return order([entry, ...state.filter((p) => !samePath(p.path, action.path))]);
    }
    case "remove":
      return state.filter((p) => !samePath(p.path, action.path));
    case "pin": {
      if (action.pinned && state.filter((p) => p.pinned).length >= PINNED_LIMIT) {
        return state;
      }
      return order(
        state.map((p) => (samePath(p.path, action.path) ? { ...p, pinned: action.pinned } : p)),
      );
    }
  }
}

const STORAGE_KEY = "oa.recentProjects.v1";

export function parseRecent(value: unknown): RecentProject[] | null {
  if (!Array.isArray(value)) {
    return null;
  }
  const out: RecentProject[] = [];
  for (const item of value) {
    if (
      isRecord(item) &&
      typeof item["path"] === "string" &&
      typeof item["name"] === "string" &&
      typeof item["opened"] === "string" &&
      !out.some((p) => samePath(p.path, item["path"] as string))
    ) {
      out.push({
        path: item["path"],
        name: item["name"],
        opened: item["opened"],
        pinned: item["pinned"] === true,
      });
    }
  }
  return order(out);
}

export function loadRecent(store: KeyValueStore | null): RecentProject[] {
  return readJson(store, STORAGE_KEY, parseRecent, []);
}

export function saveRecent(store: KeyValueStore | null, list: RecentProject[]): void {
  writeJson(store, STORAGE_KEY, list);
}

/** The file name of a path, for compact lists. */
export function fileName(path: string): string {
  return path.split(/[/\\]/).pop() ?? path;
}

/** The folder of a path. */
export function folderOf(path: string): string {
  const name = fileName(path);
  return path.slice(0, Math.max(0, path.length - name.length - 1));
}
