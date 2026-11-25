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
}

export const DEFAULT_PREFERENCES: Preferences = { theme: "system", keymap: "modern" };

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
