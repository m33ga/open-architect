import { describe, expect, it, vi } from "vitest";
import {
  type Command,
  CommandRegistry,
  DuplicateCommand,
  fuzzyMatch,
  searchCommands,
} from "./registry";

interface Ctx {
  diagramOpen: boolean;
}

function command(id: string, title: string, category: string, extra: Partial<Command<Ctx>> = {}) {
  return { id, title, category, run: vi.fn(), ...extra } satisfies Command<Ctx>;
}

const zoomIn = command("diagram.zoomIn", "Zoom In", "Diagram", {
  enabled: (c) => c.diagramOpen || "Open a diagram first.",
});
const palette = command("workbench.commandPalette", "Show Command Palette", "View");
const browser = command("workbench.showBrowser", "Show Browser", "View", {
  keywords: ["Project Browser"],
});
const theme = command("preferences.toggleTheme", "Toggle Light and Dark Theme", "Preferences");

describe("CommandRegistry", () => {
  it("FR-UI-1455: registers commands under stable identifiers, once each", () => {
    const registry = new CommandRegistry<Ctx>();
    registry.register(zoomIn);
    expect(registry.get("diagram.zoomIn")).toBe(zoomIn);
    expect(() => registry.register(zoomIn)).toThrow(DuplicateCommand);
    registry.unregister("diagram.zoomIn");
    expect(registry.get("diagram.zoomIn")).toBeUndefined();
  });

  it("runs only enabled commands and reports why others cannot run", () => {
    const registry = new CommandRegistry<Ctx>();
    registry.register(zoomIn);
    expect(registry.execute("diagram.zoomIn", { diagramOpen: false })).toBe(false);
    expect(zoomIn.run).not.toHaveBeenCalled();
    expect(registry.availability("diagram.zoomIn", { diagramOpen: false })).toBe(
      "Open a diagram first.",
    );
    expect(registry.execute("diagram.zoomIn", { diagramOpen: true })).toBe(true);
    expect(zoomIn.run).toHaveBeenCalledWith({ diagramOpen: true });
    expect(registry.availability("missing", { diagramOpen: true })).toMatch(/no command/);
  });
});

describe("fuzzyMatch", () => {
  it("matches characters in order and ranks prefixes and word starts higher", () => {
    expect(fuzzyMatch("zi", "Zoom In")?.positions).toEqual([0, 5]);
    expect(fuzzyMatch("xz", "Zoom In")).toBeNull();
    const prefix = fuzzyMatch("zoom", "Zoom In")?.score ?? 0;
    const inner = fuzzyMatch("zoom", "Diagram: Zoom In")?.score ?? 0;
    const scattered = fuzzyMatch("zmn", "Diagram: Zoom In")?.score ?? 0;
    expect(prefix).toBeGreaterThan(inner);
    expect(inner).toBeGreaterThan(scattered);
  });
});

describe("searchCommands", () => {
  const all = [zoomIn, palette, browser, theme];

  it("FR-UI-1457: lists enabled commands with their category prefix", () => {
    const entries = searchCommands(all, "", { diagramOpen: false });
    expect(entries.map((e) => e.label)).toEqual([
      "Preferences: Toggle Light and Dark Theme",
      "View: Show Browser",
      "View: Show Command Palette",
    ]);
  });

  it("FR-UI-1458: matches title, category, identifier and synonyms, prefix matches first", () => {
    const ctx = { diagramOpen: true };
    expect(searchCommands(all, "zoom", ctx)[0]?.command.id).toBe("diagram.zoomIn");
    expect(searchCommands(all, "show", ctx).map((e) => e.command.id)).toEqual([
      "workbench.showBrowser",
      "workbench.commandPalette",
    ]);
    expect(searchCommands(all, "Project Browser", ctx)[0]?.command.id).toBe(
      "workbench.showBrowser",
    );
    expect(searchCommands(all, "togglet", ctx)[0]?.command.id).toBe("preferences.toggleTheme");
    expect(searchCommands(all, "qqq", ctx)).toEqual([]);
  });

  it("highlights the matched characters of the label", () => {
    const [entry] = searchCommands(all, "zi", { diagramOpen: true });
    expect(entry?.label).toBe("Diagram: Zoom In");
    expect(entry?.positions.map((p) => entry.label[p])).toEqual(["Z", "I"]);
  });

  it("FR-UI-1459: puts the recently used commands first when the query is empty", () => {
    const entries = searchCommands(all, "", { diagramOpen: true }, [
      "preferences.toggleTheme",
      "diagram.zoomIn",
    ]);
    expect(entries.map((e) => e.command.id).slice(0, 2)).toEqual([
      "preferences.toggleTheme",
      "diagram.zoomIn",
    ]);
  });
});
