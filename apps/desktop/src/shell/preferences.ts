// User preferences of the shell: application theme (FR-UI-1489, FR-UI-1490)
// and keymap preset (FR-UI-1471), persisted per user.

import type { KeymapId } from "../commands/keymaps";
import { isRecord, type KeyValueStore, readJson, writeJson } from "./storage";

/** The theme setting: a fixed theme or the operating system's choice. */
export type ThemePreference = "system" | "light" | "dark";
/** The theme in effect. */
export type Theme = "light" | "dark";

export interface Preferences {
  theme: ThemePreference;
  keymap: KeymapId;
  /** Element edges snap to the grid while moving and resizing (FR-DGM-372). */
  snapToGrid: boolean;
  /** Grid pitch in diagram pixels (FR-DGM-373, FR-VIS-044). */
  gridSize: number;
  /**
   * Paste as New pastes copies with their names without asking
   * ("Hide diagram element paste as new dialog", FR-DGM-392).
   */
  hidePasteAsNewDialog: boolean;
  /** Toolbox pages pinned for every diagram type (FR-DGM-227). */
  pinnedToolboxPages: string[];
  /**
   * Look for a new version when the application starts (NFR-125). Off by
   * default: the application makes no network request the user did not ask
   * for (NFR-080).
   */
  checkForUpdatesAtStart: boolean;
}

/** Grid pitches offered; 10 px is the default (FR-VIS-044). */
export const GRID_SIZES: readonly number[] = [5, 10, 20];

export const DEFAULT_PREFERENCES: Preferences = {
  theme: "system",
  keymap: "modern",
  snapToGrid: true,
  gridSize: 10,
  hidePasteAsNewDialog: false,
  pinnedToolboxPages: [],
  checkForUpdatesAtStart: false,
};

const STORAGE_KEY = "oa.preferences.v1";
const THEMES: readonly ThemePreference[] = ["system", "light", "dark"];
const KEYMAP_IDS: readonly KeymapId[] = ["modern", "ea"];

export function parsePreferences(value: unknown): Preferences | null {
  if (!isRecord(value)) {
    return null;
  }
  return {
    theme: THEMES.find((t) => t === value["theme"]) ?? DEFAULT_PREFERENCES.theme,
    keymap: KEYMAP_IDS.find((k) => k === value["keymap"]) ?? DEFAULT_PREFERENCES.keymap,
    snapToGrid:
      typeof value["snapToGrid"] === "boolean"
        ? value["snapToGrid"]
        : DEFAULT_PREFERENCES.snapToGrid,
    gridSize: GRID_SIZES.find((g) => g === value["gridSize"]) ?? DEFAULT_PREFERENCES.gridSize,
    hidePasteAsNewDialog: value["hidePasteAsNewDialog"] === true,
    pinnedToolboxPages: Array.isArray(value["pinnedToolboxPages"])
      ? value["pinnedToolboxPages"].filter((p): p is string => typeof p === "string")
      : [],
    checkForUpdatesAtStart: value["checkForUpdatesAtStart"] === true,
  };
}

export function loadPreferences(store: KeyValueStore | null): Preferences {
  return readJson(store, STORAGE_KEY, parsePreferences, DEFAULT_PREFERENCES);
}

export function savePreferences(store: KeyValueStore | null, preferences: Preferences): void {
  writeJson(store, STORAGE_KEY, preferences);
}

/** The theme in effect for a preference and the system's dark mode. */
export function effectiveTheme(preference: ThemePreference, systemDark: boolean): Theme {
  if (preference === "system") {
    return systemDark ? "dark" : "light";
  }
  return preference;
}
