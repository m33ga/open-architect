import { describe, expect, it, vi } from "vitest";
import { CommandRegistry } from "../commands/registry";
import {
  type DiagramControls,
  diagramCommands,
  type ShellContext,
  shellCommands,
} from "./commands";
import { DEFAULT_LAYOUT } from "./layout";
import { DEFAULT_PREFERENCES } from "./preferences";
import { EMPTY_WORKSPACE } from "./workspace";

function context(diagram: DiagramControls | null = null): ShellContext {
  return {
    layout: DEFAULT_LAYOUT,
    workspace: EMPTY_WORKSPACE,
    preferences: DEFAULT_PREFERENCES,
    theme: "light",
    diagrams: [],
    diagram,
    layoutDo: vi.fn(),
    workspaceDo: vi.fn(),
    setPreferences: vi.fn(),
    openPalette: vi.fn(),
    openShortcuts: vi.fn(),
    focusRegion: vi.fn(),
  };
}

function registry() {
  const r = new CommandRegistry<ShellContext>();
  for (const command of shellCommands()) {
    r.register(command);
  }
  return r;
}

describe("shell commands", () => {
  it("FR-UI-1455: every command has a unique identifier, a title and a category", () => {
    const commands = shellCommands();
    expect(new Set(commands.map((c) => c.id)).size).toBe(commands.length);
    for (const command of commands) {
      expect(command.title).not.toBe("");
      expect(command.category).not.toBe("");
    }
  });

  it("FR-DGM-162, FR-DGM-163: zoom commands drive the active diagram and need one", () => {
    const controls = { zoomStep: vi.fn(), zoomTo: vi.fn(), fit: vi.fn() };
    const r = registry();
    expect(r.availability("diagram.zoomIn", context())).toBe("Open a diagram first.");
    const ctx = context(controls);
    r.execute("diagram.zoomIn", ctx);
    r.execute("diagram.zoomOut", ctx);
    r.execute("diagram.zoomTo100", ctx);
    r.execute("diagram.zoomTo75", ctx);
    r.execute("diagram.zoomToFit", ctx);
    expect(controls.zoomStep.mock.calls).toEqual([[1], [-1]]);
    expect(controls.zoomTo.mock.calls).toEqual([[1], [0.75]]);
    expect(controls.fit).toHaveBeenCalledOnce();
  });

  it("FR-UI-1489: the theme commands set and toggle the theme", () => {
    const r = registry();
    const ctx = context();
    r.execute("preferences.theme.dark", ctx);
    r.execute("preferences.toggleTheme", ctx);
    expect(ctx.setPreferences).toHaveBeenNthCalledWith(1, { theme: "dark", keymap: "modern" });
    expect(ctx.setPreferences).toHaveBeenNthCalledWith(2, { theme: "dark", keymap: "modern" });
    expect(r.get("preferences.theme.system")?.checked?.(ctx)).toBe(true);
  });

  it("FR-UI-1349: every region toggle maps to its layout action", () => {
    const r = registry();
    const ctx = context();
    r.execute("workbench.toggleSidePanel", ctx);
    r.execute("workbench.toggleInspector", ctx);
    r.execute("workbench.toggleZenMode", ctx);
    r.execute("workbench.showToolbox", ctx);
    expect(vi.mocked(ctx.layoutDo).mock.calls.map(([action]) => action)).toEqual([
      { type: "toggle", panel: "side" },
      { type: "toggle", panel: "inspector" },
      { type: "toggleZen" },
      { type: "showView", view: "toolbox" },
    ]);
  });

  it("adds one open command per diagram", () => {
    const [open] = diagramCommands([
      {
        reference: { source: "sample", id: "use-case" },
        name: "Online Bookstore",
        kind: "uc",
        profile: "VP-A",
        elements: 9,
        connectors: 8,
      },
    ]);
    expect(open?.id).toBe("diagram.open.sample:use-case");
    expect(open?.title).toBe("Open Online Bookstore");
    const ctx = context();
    open?.run(ctx);
    expect(ctx.workspaceDo).toHaveBeenCalledWith({
      type: "open",
      diagram: { source: "sample", id: "use-case" },
      title: "Online Bookstore",
      kind: "uc",
    });
  });
});
