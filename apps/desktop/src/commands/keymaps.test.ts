import { describe, expect, it } from "vitest";
import { KEYMAPS, KeybindingResolver, type KeyContext } from "./keymaps";
import {
  chordFromEvent,
  formatBinding,
  InvalidBinding,
  normalizeChord,
  parseBinding,
} from "./keys";

const plain: KeyContext = { diagramFocus: false, inputFocus: false };
const onDiagram: KeyContext = { diagramFocus: true, inputFocus: false };
const inInput: KeyContext = { diagramFocus: false, inputFocus: true };

function event(
  key: string,
  code: string,
  mods: Partial<Record<"ctrl" | "alt" | "shift" | "meta", boolean>> = {},
) {
  return {
    key,
    code,
    ctrlKey: mods.ctrl ?? false,
    altKey: mods.alt ?? false,
    shiftKey: mods.shift ?? false,
    metaKey: mods.meta ?? false,
  };
}

/** The command a preset runs for a binding text in a context. */
function run(keymap: keyof typeof KEYMAPS, keys: string, context = plain): string | null {
  const resolver = new KeybindingResolver(KEYMAPS[keymap].bindings);
  let result = null;
  for (const chord of parseBinding(keys)) {
    const r = resolver.resolve(chord, context);
    result = r.kind === "run" ? r.command : null;
  }
  return result;
}

describe("key chords", () => {
  it("normalizes binding text", () => {
    expect(normalizeChord("shift+ctrl+p")).toBe("Ctrl+Shift+P");
    expect(normalizeChord("ctrl+num+")).toBe("Ctrl+Num+");
    expect(normalizeChord("f6")).toBe("F6");
    expect(normalizeChord("Ctrl+pagedown")).toBe("Ctrl+PageDown");
    expect(parseBinding("Ctrl+K  z")).toEqual(["Ctrl+K", "Z"]);
    expect(() => normalizeChord("Hyper+X")).toThrow(InvalidBinding);
    expect(() => parseBinding("A B C")).toThrow(InvalidBinding);
  });

  it("translates keyboard events, following the layout for letters", () => {
    expect(chordFromEvent(event("P", "KeyP", { ctrl: true, shift: true }), false)).toBe(
      "Ctrl+Shift+P",
    );
    // On an AZERTY keyboard the key at the Q position types A.
    expect(chordFromEvent(event("a", "KeyQ", { ctrl: true }), false)).toBe("Ctrl+A");
    expect(chordFromEvent(event("=", "Equal", { ctrl: true }), false)).toBe("Ctrl+=");
    expect(chordFromEvent(event("+", "NumpadAdd", { ctrl: true }), false)).toBe("Ctrl+Num+");
    expect(chordFromEvent(event("Control", "ControlLeft", { ctrl: true }), false)).toBeNull();
    // The Command key acts as Ctrl on macOS.
    expect(chordFromEvent(event("p", "KeyP", { meta: true, shift: true }), true)).toBe(
      "Ctrl+Shift+P",
    );
  });

  it("formats bindings for display", () => {
    expect(formatBinding(["Ctrl+K", "Z"], false)).toBe("Ctrl+K Z");
    expect(formatBinding(["Ctrl+Shift+P"], true)).toBe("Cmd+Shift+P");
  });
});

describe("keymap presets", () => {
  it("every binding of both presets parses", () => {
    for (const keymap of Object.values(KEYMAPS)) {
      for (const binding of keymap.bindings) {
        expect(() => parseBinding(binding.key)).not.toThrow();
      }
    }
  });

  it("FR-UI-1456: opens the command palette with Ctrl+Shift+P and F1 (Modern) and Ctrl+Shift+Q (EA)", () => {
    expect(run("modern", "Ctrl+Shift+P")).toBe("workbench.commandPalette");
    expect(run("modern", "F1")).toBe("workbench.commandPalette");
    expect(run("ea", "Ctrl+Shift+Q")).toBe("workbench.commandPalette");
  });

  it("FR-UI-1350: toggles the side panel and inspector with Ctrl+B and Ctrl+Alt+B (Modern)", () => {
    expect(run("modern", "Ctrl+B")).toBe("workbench.toggleSidePanel");
    expect(run("modern", "Ctrl+Alt+B")).toBe("workbench.toggleInspector");
  });

  it("FR-UI-1351: enters Zen mode with the chord Ctrl+K Z (Modern)", () => {
    expect(run("modern", "Ctrl+K Z")).toBe("workbench.toggleZenMode");
  });

  it("FR-UI-1372: shows the Browser and Toolbox with Ctrl+Shift+E and Ctrl+Alt+T (Modern)", () => {
    expect(run("modern", "Ctrl+Shift+E")).toBe("workbench.showBrowser");
    expect(run("modern", "Ctrl+Alt+T")).toBe("workbench.showToolbox");
  });

  it("FR-UI-1478: cycles focus between regions with F6 and Shift+F6 (Modern)", () => {
    expect(run("modern", "F6")).toBe("workbench.focusNextRegion");
    expect(run("modern", "Shift+F6")).toBe("workbench.focusPreviousRegion");
  });

  it("FR-UI-1408: closes the active tab with Ctrl+W and Ctrl+F4 (Modern)", () => {
    expect(run("modern", "Ctrl+W")).toBe("editor.closeTab");
    expect(run("modern", "Ctrl+F4")).toBe("editor.closeTab");
  });

  it("FR-UI-1183, FR-UI-1184, FR-UI-1197: shows Browser, Properties and Toolbox with the EA keys", () => {
    expect(run("ea", "Ctrl+1")).toBe("workbench.showBrowser");
    expect(run("ea", "Ctrl+2")).toBe("workbench.showInspector");
    expect(run("ea", "Ctrl+Enter")).toBe("workbench.showInspector");
    expect(run("ea", "Ctrl+Shift+3")).toBe("workbench.showToolbox");
  });

  it("FR-UI-1194, FR-UI-1204: closes the view with Ctrl+F4 and toggles Zen mode with Ctrl+Shift+0 (EA)", () => {
    expect(run("ea", "Ctrl+F4")).toBe("editor.closeTab");
    expect(run("ea", "Ctrl+Shift+0")).toBe("workbench.toggleZenMode");
  });

  it("FR-UI-1473: the EA preset leaves baseline keys alone (F6 starts debugging there)", () => {
    expect(run("ea", "F6")).toBeNull();
    expect(run("ea", "Ctrl+B")).toBeNull();
    expect(run("ea", "Ctrl+Shift+P")).toBeNull();
  });

  it("FR-UI-1475: diagram zoom keys only work while a diagram has focus", () => {
    expect(run("modern", "Ctrl+=", onDiagram)).toBe("diagram.zoomIn");
    expect(run("modern", "Ctrl+-", onDiagram)).toBe("diagram.zoomOut");
    expect(run("modern", "Ctrl+0", onDiagram)).toBe("diagram.zoomTo100");
    expect(run("modern", "Ctrl+=")).toBeNull();
  });
});

describe("KeybindingResolver", () => {
  it("waits for the second chord and cancels an unknown one", () => {
    const resolver = new KeybindingResolver(KEYMAPS.modern.bindings);
    expect(resolver.resolve("Ctrl+K", plain)).toEqual({ kind: "pending", chord: "Ctrl+K" });
    expect(resolver.pendingChord).toBe("Ctrl+K");
    expect(resolver.resolve("Q", plain)).toEqual({ kind: "cancelled", chords: "Ctrl+K Q" });
    expect(resolver.pendingChord).toBeNull();
  });

  it("lets text fields receive plain typing", () => {
    const resolver = new KeybindingResolver([{ key: "Z", command: "quick" }]);
    expect(resolver.resolve("Z", inInput)).toEqual({ kind: "none" });
    expect(resolver.resolve("Z", plain)).toEqual({ kind: "run", command: "quick" });
    // Shortcuts with Ctrl still work in a text field.
    expect(run("modern", "Ctrl+Shift+P", inInput)).toBe("workbench.commandPalette");
  });

  it("FR-UI-1442: lists the keys of a command for menus and the palette", () => {
    const resolver = new KeybindingResolver(KEYMAPS.modern.bindings);
    expect(resolver.keysFor("workbench.commandPalette")).toEqual([["Ctrl+Shift+P"], ["F1"]]);
    expect(resolver.keysFor("workbench.toggleZenMode")).toEqual([["Ctrl+K", "Z"]]);
  });
});
