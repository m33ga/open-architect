// Key chords: their canonical text ("Ctrl+Shift+P"), parsing of binding
// text ("Ctrl+K Z" is a two step chord) and translation of keyboard events.

/** Modifiers in canonical order. "Ctrl" is the Command key on macOS. */
const MODIFIERS = ["Ctrl", "Alt", "Shift"] as const;

/** Event `code` values with a fixed key name. */
const CODE_NAMES: Readonly<Record<string, string>> = {
  Escape: "Escape",
  Enter: "Enter",
  NumpadEnter: "Enter",
  Tab: "Tab",
  Space: "Space",
  Backspace: "Backspace",
  Delete: "Delete",
  Insert: "Insert",
  Home: "Home",
  End: "End",
  PageUp: "PageUp",
  PageDown: "PageDown",
  ArrowUp: "Up",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  ArrowRight: "Right",
  Equal: "=",
  Minus: "-",
  Backslash: "\\",
  Backquote: "`",
  BracketLeft: "[",
  BracketRight: "]",
  Semicolon: ";",
  Quote: "'",
  Comma: ",",
  Period: ".",
  Slash: "/",
  NumpadAdd: "Num+",
  NumpadSubtract: "Num-",
  NumpadMultiply: "Num*",
  NumpadDivide: "Num/",
  ContextMenu: "ContextMenu",
};

const NAMED_KEYS = new Set(Object.values(CODE_NAMES));

/** Whether `name` is a key this module can produce. */
function isKeyName(name: string): boolean {
  return (
    NAMED_KEYS.has(name) ||
    /^[A-Z0-9]$/.test(name) ||
    /^Num[0-9]$/.test(name) ||
    /^F([1-9]|1[0-9]|2[0-4])$/.test(name)
  );
}

/** Raised for binding text that is not a valid chord sequence. */
export class InvalidBinding extends Error {
  override name = "InvalidBinding";
}

/** The canonical form of one chord, for example `ctrl+shift+p` to `Ctrl+Shift+P`. */
export function normalizeChord(text: string): string {
  let rest = text.trim();
  const modifiers = new Set<string>();
  for (;;) {
    const name = MODIFIERS.find((m) => rest.toLowerCase().startsWith(`${m.toLowerCase()}+`));
    if (name === undefined) {
      break;
    }
    modifiers.add(name);
    rest = rest.slice(name.length + 1);
  }
  // What remains is the key, which may itself contain "+" ("Num+").
  const raw = rest;
  const key = raw.length === 1 ? raw.toUpperCase() : keyCase(raw);
  if (!isKeyName(key)) {
    throw new InvalidBinding(`"${raw}" in "${text}" is not a key name.`);
  }
  return [...MODIFIERS.filter((m) => modifiers.has(m)), key].join("+");
}

function keyCase(name: string): string {
  const known = [...NAMED_KEYS].find((k) => k.toLowerCase() === name.toLowerCase());
  if (known !== undefined) {
    return known;
  }
  return name.length > 1 && /^f\d+$/i.test(name)
    ? name.toUpperCase()
    : name.replace(/^num/i, "Num");
}

/** The chords of a binding such as `Ctrl+K Z`, each canonical. */
export function parseBinding(text: string): string[] {
  const chords = text.trim().split(/\s+/);
  if (chords.length === 0 || chords.length > 2 || chords[0] === "") {
    throw new InvalidBinding(`"${text}" must be one chord or two chords separated by a space.`);
  }
  return chords.map(normalizeChord);
}

/** The parts of a keyboard event this module reads. */
export interface KeyEventLike {
  key: string;
  code: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
}

/** Whether the platform uses the Command key where others use Ctrl. */
export function isMacPlatform(): boolean {
  return typeof navigator !== "undefined" && /Mac/i.test(navigator.platform);
}

/**
 * The canonical chord of a key event, or `null` for a bare modifier press.
 * Letters follow the keyboard layout; other keys use their physical position.
 */
export function chordFromEvent(event: KeyEventLike, mac = isMacPlatform()): string | null {
  let key: string | undefined;
  if (/^[a-z]$/i.test(event.key)) {
    key = event.key.toUpperCase();
  } else if (/^Key[A-Z]$/.test(event.code)) {
    key = event.code.slice(3);
  } else if (/^Digit[0-9]$/.test(event.code)) {
    key = event.code.slice(5);
  } else if (/^Numpad[0-9]$/.test(event.code)) {
    key = `Num${event.code.slice(6)}`;
  } else if (/^F([1-9]|1[0-9]|2[0-4])$/.test(event.code)) {
    key = event.code;
  } else {
    key = CODE_NAMES[event.code];
  }
  if (key === undefined) {
    return null;
  }
  const ctrl = mac ? event.metaKey : event.ctrlKey;
  const parts: string[] = [];
  if (ctrl) {
    parts.push("Ctrl");
  }
  if (event.altKey) {
    parts.push("Alt");
  }
  if (event.shiftKey) {
    parts.push("Shift");
  }
  parts.push(key);
  return parts.join("+");
}

/** A binding as shown to the user, with the Command key named on macOS. */
export function formatBinding(chords: readonly string[], mac = isMacPlatform()): string {
  return chords.map((chord) => (mac ? chord.replace(/^Ctrl\+/, "Cmd+") : chord)).join(" ");
}

/** Whether a chord would type text in an input field when pressed there. */
export function typesText(chord: string): boolean {
  return !/^(Ctrl|Alt)\+/.test(chord) && !/(^|\+)(F\d+|Escape)$/.test(chord);
}
