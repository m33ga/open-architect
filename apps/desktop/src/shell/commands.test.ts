import { describe, expect, it, vi } from "vitest";
import { CommandRegistry } from "../commands/registry";
import {
  type DiagramControls,
  diagramCommands,
  type EditControls,
  type ProjectControls,
  recentCommands,
  type ShellContext,
  shellCommands,
} from "./commands";
import { DEFAULT_LAYOUT } from "./layout";
import { DEFAULT_PREFERENCES } from "./preferences";
import { EMPTY_WORKSPACE } from "./workspace";

function project(over: Partial<ProjectControls> = {}): ProjectControls {
  return {
    info: null,
    history: { undo: [], redo: [] },
    recent: [],
    newProject: vi.fn(),
    openProject: vi.fn(),
    openRecent: vi.fn(),
    closeProject: vi.fn(),
    undo: vi.fn(),
    redo: vi.fn(),
    newDiagram: vi.fn(),
    ...over,
  };
}

function controls(): DiagramControls {
  return {
    zoomStep: vi.fn(),
    zoomTo: vi.fn(),
    fit: vi.fn(),
    dropTool: vi.fn(),
    dropElements: vi.fn(),
    dropAs: vi.fn(),
    rename: vi.fn(),
    nudge: vi.fn(),
    pointer: () => null,
    find: vi.fn(),
    togglePanZoom: vi.fn(),
    panZoomShown: () => false,
    reveal: vi.fn(),
  };
}

function context(
  diagram: DiagramControls | null = null,
  over: Partial<ShellContext> = {},
): ShellContext {
  return {
    layout: DEFAULT_LAYOUT,
    workspace: EMPTY_WORKSPACE,
    preferences: DEFAULT_PREFERENCES,
    theme: "light",
    diagrams: [],
    diagram,
    project: project(),
    edit: null,
    layoutDo: vi.fn(),
    workspaceDo: vi.fn(),
    setPreferences: vi.fn(),
    openPalette: vi.fn(),
    openShortcuts: vi.fn(),
    openAbout: vi.fn(),
    openUpdates: vi.fn(),
    focusRegion: vi.fn(),
    openFindInModel: vi.fn(),
    newWindow: vi.fn(),
    ...over,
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
    const view = controls();
    const r = registry();
    expect(r.availability("diagram.zoomIn", context())).toBe("Open a diagram first.");
    const ctx = context(view);
    r.execute("diagram.zoomIn", ctx);
    r.execute("diagram.zoomOut", ctx);
    r.execute("diagram.zoomTo100", ctx);
    r.execute("diagram.zoomTo75", ctx);
    r.execute("diagram.zoomToFit", ctx);
    expect(vi.mocked(view.zoomStep).mock.calls).toEqual([[1], [-1]]);
    expect(vi.mocked(view.zoomTo).mock.calls).toEqual([[1], [0.75]]);
    expect(view.fit).toHaveBeenCalledOnce();
  });

  it("FR-UI-1489: the theme commands set and toggle the theme", () => {
    const r = registry();
    const ctx = context();
    r.execute("preferences.theme.dark", ctx);
    r.execute("preferences.toggleTheme", ctx);
    expect(ctx.setPreferences).toHaveBeenNthCalledWith(1, {
      ...DEFAULT_PREFERENCES,
      theme: "dark",
    });
    expect(ctx.setPreferences).toHaveBeenNthCalledWith(2, {
      ...DEFAULT_PREFERENCES,
      theme: "dark",
    });
    expect(r.get("preferences.theme.system")?.checked?.(ctx)).toBe(true);
  });

  it("NFR-125: updates are checked on request, and at start only when switched on", () => {
    const r = registry();
    const ctx = context();
    expect(DEFAULT_PREFERENCES.checkForUpdatesAtStart).toBe(false);
    expect(r.get("preferences.checkForUpdatesAtStart")?.checked?.(ctx)).toBe(false);
    r.execute("preferences.checkForUpdatesAtStart", ctx);
    expect(ctx.setPreferences).toHaveBeenCalledWith({
      ...DEFAULT_PREFERENCES,
      checkForUpdatesAtStart: true,
    });
    r.execute("help.checkForUpdates", ctx);
    expect(ctx.openUpdates).toHaveBeenCalledTimes(1);
    r.execute("help.about", ctx);
    expect(ctx.openAbout).toHaveBeenCalledTimes(1);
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

describe("project and editing commands", () => {
  const info = {
    path: "C:/m/Shop.qea",
    fileName: "Shop.qea",
    name: "Model",
    format: "qea",
    readOnly: false,
  };

  function editing(over: Partial<EditControls> = {}): EditControls {
    return {
      diagram: "{D}",
      editable: true,
      selection: { elements: [], connectors: [], context: null },
      setSelection: vi.fn(),
      run: vi.fn(),
      confirmDelete: vi.fn(),
      locate: vi.fn(),
      selectAll: vi.fn(),
      copy: vi.fn(),
      paste: vi.fn(),
      duplicate: vi.fn(),
      canPaste: false,
      ...over,
    };
  }

  it("FR-UI-001, FR-UI-002, FR-UI-004: project commands", () => {
    const r = registry();
    const p = project();
    const ctx = context(null, { project: p });
    r.execute("file.newProject", ctx);
    r.execute("file.openProjectReadOnly", ctx);
    expect(p.newProject).toHaveBeenCalledOnce();
    expect(p.openProject).toHaveBeenCalledWith(true);
    expect(r.availability("file.closeProject", ctx)).toBe("Open or create a project first.");
    const open = context(null, { project: project({ info }) });
    expect(r.availability("file.closeProject", open)).toBe(true);
  });

  it("FR-DGM-047: undo and redo name the step and need one", () => {
    const r = registry();
    const p = project({ info, history: { undo: ["Move element"], redo: [] } });
    const ctx = context(null, { project: p });
    expect(r.get("edit.undo")?.menuTitle?.(ctx)).toBe("Undo Move element");
    expect(r.availability("edit.redo", ctx)).toBe("There is nothing to redo.");
    r.execute("edit.undo", ctx);
    expect(p.undo).toHaveBeenCalledOnce();
    const readOnly = context(null, { project: project({ info: { ...info, readOnly: true } }) });
    expect(r.availability("edit.undo", readOnly)).toBe("The project is open read only.");
  });

  it("FR-DGM-407, FR-DGM-408: delete from diagram and from model", () => {
    const r = registry();
    const e = editing({ selection: { elements: ["{A}"], connectors: ["{L}"], context: "{A}" } });
    const ctx = context(null, { edit: e });
    r.execute("edit.removeFromDiagram", ctx);
    expect(e.run).toHaveBeenCalledWith({
      op: "removeFromDiagram",
      diagram: "{D}",
      elements: ["{A}"],
    });
    expect(e.run).toHaveBeenCalledWith({
      op: "hideConnectors",
      diagram: "{D}",
      connectors: ["{L}"],
    });
    r.execute("edit.deleteFromModel", ctx);
    expect(e.confirmDelete).toHaveBeenCalledWith(["{A}", "{L}"]);
    expect(r.availability("edit.removeFromDiagram", context(null, { edit: editing() }))).toBe(
      "Select something on the diagram first.",
    );
  });

  it("FR-DGM-367, FR-DGM-382: alignment follows the context element; z-order needs elements", () => {
    const r = registry();
    const e = editing({ selection: { elements: ["{A}", "{B}"], connectors: [], context: "{B}" } });
    const ctx = context(null, { edit: e });
    r.execute("diagram.alignLeft", ctx);
    expect(e.run).toHaveBeenCalledWith({
      op: "arrange",
      diagram: "{D}",
      elements: ["{A}", "{B}"],
      context: "{B}",
      change: "alignLeft",
    });
    r.execute("diagram.bringToTop", ctx);
    expect(e.run).toHaveBeenCalledWith({
      op: "setZOrder",
      diagram: "{D}",
      elements: ["{A}", "{B}"],
      change: "bringToTop",
    });
    const one = context(null, {
      edit: editing({ selection: { elements: ["{A}"], connectors: [], context: "{A}" } }),
    });
    expect(r.availability("diagram.alignLeft", one)).toMatch(/two or more/);
    expect(r.availability("diagram.lineStyle.direct", one)).toMatch(/connectors/);
  });

  it("FR-UI-011: recent projects become commands", () => {
    const commands = recentCommands([
      { path: "C:/m/Shop.qea", name: "Model", opened: "", pinned: true },
    ]);
    const p = project();
    commands[0]?.run(context(null, { project: p }));
    expect(p.openRecent).toHaveBeenCalledWith("C:/m/Shop.qea");
    expect(commands[0]?.menuTitle?.(context())).toBe("Pinned: Shop.qea");
  });
});
