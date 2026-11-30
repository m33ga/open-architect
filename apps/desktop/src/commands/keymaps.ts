// The two keymap presets of FR-UI-1471 and the resolver that turns key
// chords into command identifiers, including two step chords ("Ctrl+K Z").

import { parseBinding, typesText } from "./keys";

/** A keymap preset. */
export type KeymapId = "modern" | "ea";

/** Contexts a binding can be restricted to (FR-UI-1475). */
export type When = "diagramFocus";

/** One key binding. */
export interface Keybinding {
  /** One chord or two chords separated by a space, for example `Ctrl+K Z`. */
  key: string;
  /** Command identifier. */
  command: string;
  /** Only active in this context. */
  when?: When;
}

/** A named set of bindings. */
export interface Keymap {
  label: string;
  bindings: readonly Keybinding[];
}

/**
 * The presets. "Modern" follows current desktop editor conventions; "EA"
 * keeps every default shortcut of the baseline (section UI.38) and binds
 * shell commands only to keys the baseline does not use (FR-UI-1473).
 * Commands without a binding in a preset stay reachable from the command
 * palette and the menus.
 */
export const KEYMAPS: Readonly<Record<KeymapId, Keymap>> = {
  modern: {
    label: "Modern",
    bindings: [
      { key: "Ctrl+Shift+P", command: "workbench.commandPalette" },
      { key: "F1", command: "workbench.commandPalette" },
      { key: "Ctrl+N", command: "file.newProject" },
      { key: "Ctrl+O", command: "file.openProject" },
      { key: "Ctrl+Shift+N", command: "workbench.newWindow" },
      { key: "Ctrl+Z", command: "edit.undo" },
      { key: "Ctrl+Y", command: "edit.redo" },
      { key: "F2", command: "edit.rename", when: "diagramFocus" },
      { key: "Delete", command: "edit.removeFromDiagram", when: "diagramFocus" },
      { key: "Ctrl+Delete", command: "edit.deleteFromModel", when: "diagramFocus" },
      { key: "Ctrl+A", command: "edit.selectAll", when: "diagramFocus" },
      { key: "Ctrl+C", command: "edit.copy", when: "diagramFocus" },
      { key: "Ctrl+X", command: "edit.cut", when: "diagramFocus" },
      { key: "Ctrl+V", command: "edit.paste", when: "diagramFocus" },
      { key: "Shift+Insert", command: "edit.paste", when: "diagramFocus" },
      { key: "Ctrl+Shift+V", command: "edit.pasteAsNew", when: "diagramFocus" },
      { key: "Ctrl+D", command: "edit.duplicate", when: "diagramFocus" },
      { key: "Ctrl+F", command: "edit.findInDiagram", when: "diagramFocus" },
      { key: "Ctrl+Shift+F", command: "edit.findInModel" },
      { key: "Ctrl+K Ctrl+P", command: "diagram.panZoom" },
      { key: "Alt+Z", command: "diagram.autosize", when: "diagramFocus" },
      { key: "Alt+G", command: "edit.locateInBrowser", when: "diagramFocus" },
      { key: "Ctrl+Alt+Left", command: "diagram.alignLeft", when: "diagramFocus" },
      { key: "Ctrl+Alt+Right", command: "diagram.alignRight", when: "diagramFocus" },
      { key: "Ctrl+Alt+Up", command: "diagram.alignTop", when: "diagramFocus" },
      { key: "Ctrl+Alt+Down", command: "diagram.alignBottom", when: "diagramFocus" },
      { key: "Ctrl+Shift+Z", command: "edit.redo" },
      { key: "Ctrl+B", command: "workbench.toggleSidePanel" },
      { key: "Ctrl+Alt+B", command: "workbench.toggleInspector" },
      { key: "Ctrl+K Z", command: "workbench.toggleZenMode" },
      { key: "Ctrl+Shift+E", command: "workbench.showBrowser" },
      { key: "Ctrl+Alt+T", command: "workbench.showToolbox" },
      { key: "F6", command: "workbench.focusNextRegion" },
      { key: "Shift+F6", command: "workbench.focusPreviousRegion" },
      { key: "Ctrl+W", command: "editor.closeTab" },
      { key: "Ctrl+F4", command: "editor.closeTab" },
      { key: "Ctrl+PageDown", command: "editor.nextTab" },
      { key: "Ctrl+PageUp", command: "editor.previousTab" },
      { key: "Ctrl+=", command: "diagram.zoomIn", when: "diagramFocus" },
      { key: "Ctrl+Num+", command: "diagram.zoomIn", when: "diagramFocus" },
      { key: "Ctrl+-", command: "diagram.zoomOut", when: "diagramFocus" },
      { key: "Ctrl+Num-", command: "diagram.zoomOut", when: "diagramFocus" },
      { key: "Ctrl+0", command: "diagram.zoomTo100", when: "diagramFocus" },
      { key: "Ctrl+Alt+0", command: "diagram.zoomToFit", when: "diagramFocus" },
      { key: "Ctrl+K Ctrl+T", command: "preferences.toggleTheme" },
      { key: "Ctrl+K Ctrl+S", command: "help.keyboardShortcuts" },
    ],
  },
  ea: {
    label: "EA",
    bindings: [
      { key: "Ctrl+Shift+Q", command: "workbench.commandPalette" },
      { key: "Ctrl+N", command: "file.newProject" },
      { key: "Ctrl+O", command: "file.openProject" },
      { key: "Ctrl+Z", command: "edit.undo" },
      { key: "Ctrl+Y", command: "edit.redo" },
      { key: "F2", command: "edit.rename", when: "diagramFocus" },
      { key: "Delete", command: "edit.removeFromDiagram", when: "diagramFocus" },
      { key: "Ctrl+Delete", command: "edit.deleteFromModel", when: "diagramFocus" },
      { key: "Ctrl+A", command: "edit.selectAll", when: "diagramFocus" },
      { key: "Alt+G", command: "edit.locateInBrowser", when: "diagramFocus" },
      { key: "Ctrl+Alt+Left", command: "diagram.alignLeft", when: "diagramFocus" },
      { key: "Ctrl+Alt+Right", command: "diagram.alignRight", when: "diagramFocus" },
      { key: "Ctrl+Alt+Up", command: "diagram.alignTop", when: "diagramFocus" },
      { key: "Ctrl+Alt+Down", command: "diagram.alignBottom", when: "diagramFocus" },
      { key: "Ctrl+D", command: "edit.removeFromDiagram", when: "diagramFocus" },
      { key: "Ctrl+C", command: "edit.copy", when: "diagramFocus" },
      { key: "Ctrl+X", command: "edit.cut", when: "diagramFocus" },
      { key: "Ctrl+V", command: "edit.paste", when: "diagramFocus" },
      { key: "Shift+Insert", command: "edit.paste", when: "diagramFocus" },
      { key: "Ctrl+Shift+V", command: "edit.pasteAsNew", when: "diagramFocus" },
      { key: "Alt+Z", command: "diagram.autosize", when: "diagramFocus" },
      { key: "Ctrl+Insert", command: "diagram.new" },
      { key: "Ctrl+Shift+D", command: "diagram.lineStyle.direct", when: "diagramFocus" },
      { key: "Ctrl+Shift+A", command: "diagram.lineStyle.autoRouting", when: "diagramFocus" },
      { key: "Ctrl+Shift+C", command: "diagram.lineStyle.customLine", when: "diagramFocus" },
      { key: "Ctrl+1", command: "workbench.showBrowser" },
      { key: "Ctrl+2", command: "workbench.showInspector" },
      { key: "Ctrl+Enter", command: "workbench.showInspector" },
      { key: "Ctrl+Shift+3", command: "workbench.showToolbox" },
      { key: "Ctrl+Shift+0", command: "workbench.toggleZenMode" },
      { key: "Ctrl+F4", command: "editor.closeTab" },
    ],
  },
};

/** The state a binding's context and typing protection depend on. */
export interface KeyContext {
  /** Keyboard focus is in a diagram view. */
  diagramFocus: boolean;
  /** Keyboard focus is in a text field. */
  inputFocus: boolean;
}

/** What a key press means. */
export type Resolution =
  | { kind: "run"; command: string }
  | { kind: "pending"; chord: string }
  | { kind: "cancelled"; chords: string }
  | { kind: "none" };

interface ParsedBinding {
  chords: string[];
  command: string;
  when: When | undefined;
}

/** Resolves key chords against a keymap, remembering a pending first chord. */
export class KeybindingResolver {
  private readonly bindings: ParsedBinding[];
  private pending: string | null = null;

  constructor(bindings: readonly Keybinding[]) {
    // Context specific bindings win over general ones on the same key.
    this.bindings = bindings
      .map((b) => ({ chords: parseBinding(b.key), command: b.command, when: b.when }))
      .sort((a, b) => Number(b.when !== undefined) - Number(a.when !== undefined));
  }

  /** The first chord of a two step chord, while waiting for the second. */
  get pendingChord(): string | null {
    return this.pending;
  }

  /** Forgets a pending first chord. */
  reset(): void {
    this.pending = null;
  }

  /** Resolves one pressed chord. */
  resolve(chord: string, context: KeyContext): Resolution {
    const active = this.bindings.filter(
      (b) => b.when === undefined || (b.when === "diagramFocus" && context.diagramFocus),
    );
    if (this.pending !== null) {
      const first = this.pending;
      this.pending = null;
      const hit = active.find(
        (b) => b.chords.length === 2 && b.chords[0] === first && b.chords[1] === chord,
      );
      return hit
        ? { kind: "run", command: hit.command }
        : { kind: "cancelled", chords: `${first} ${chord}` };
    }
    if (context.inputFocus && typesText(chord)) {
      return { kind: "none" };
    }
    if (active.some((b) => b.chords.length === 2 && b.chords[0] === chord)) {
      this.pending = chord;
      return { kind: "pending", chord };
    }
    const hit = active.find((b) => b.chords.length === 1 && b.chords[0] === chord);
    return hit ? { kind: "run", command: hit.command } : { kind: "none" };
  }

  /** The bindings of a command, context specific ones first, then in preset order. */
  keysFor(command: string): string[][] {
    return this.bindings.filter((b) => b.command === command).map((b) => b.chords);
  }
}
