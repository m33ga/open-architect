// Persistence of shell state in the web view's local storage. Reads never
// throw: missing, unreadable or invalid data falls back to the defaults.

/** The storage the shell persists into; `localStorage` in the application. */
export interface KeyValueStore {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

/** The web view's local storage, or `null` where none is available. */
export function browserStore(): KeyValueStore | null {
  try {
    return typeof localStorage === "undefined" ? null : localStorage;
  } catch {
    return null;
  }
}

/** Reads a JSON value and validates it; `fallback` when absent or invalid. */
export function readJson<T>(
  store: KeyValueStore | null,
  key: string,
  parse: (value: unknown) => T | null,
  fallback: T,
): T {
  try {
    const text = store?.getItem(key);
    if (text === null || text === undefined) {
      return fallback;
    }
    return parse(JSON.parse(text)) ?? fallback;
  } catch {
    return fallback;
  }
}

/** Writes a JSON value; a full or unavailable store only loses the value. */
export function writeJson(store: KeyValueStore | null, key: string, value: unknown): void {
  try {
    store?.setItem(key, JSON.stringify(value));
  } catch {
    // Persistence is a convenience: the shell keeps working without it.
  }
}

/** Narrows an unknown value to a plain object. */
export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}
