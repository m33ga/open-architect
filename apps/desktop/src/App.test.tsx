import { act, cleanup, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { App } from "./App";
import type { DiagramSummary } from "./bindings/diagram";

const SAMPLES: DiagramSummary[] = [
  {
    reference: { source: "sample", id: "domain-model" },
    name: "Order Domain Model",
    kind: "class",
    profile: "VP-A",
    elements: 13,
    connectors: 18,
  },
  {
    reference: { source: "sample", id: "use-case" },
    name: "Online Bookstore",
    kind: "uc",
    profile: "VP-A",
    elements: 9,
    connectors: 8,
  },
];

const PROJECT = {
  path: "C:/models/Shop.qea",
  fileName: "Shop.qea",
  name: "Model",
  format: "qea",
  readOnly: false,
};

const item = (guid: string, kind: string, name: string, childCount = 0, typeName = "Package") => ({
  kind,
  guid,
  name,
  typeName,
  stereotype: "",
  scope: "",
  childCount,
});

const TREE: Record<string, ReturnType<typeof item>[]> = {
  root: [item("{M}", "package", "Model", 1)],
  "{M}": [item("{P}", "package", "Shop", 2)],
  "{P}": [
    item("{D}", "diagram", "Orders", 0, "Logical"),
    item("{A}", "element", "Account", 0, "Class"),
  ],
};

const api = vi.hoisted(() => ({
  pick: vi.fn(),
  open: vi.fn(),
  edit: vi.fn(),
}));

vi.mock("./bridge", () => ({
  getAppInfo: vi.fn().mockResolvedValue({ name: "Open Architect", version: "0.1.0" }),
  listDiagrams: vi.fn(() => Promise.resolve(SAMPLES)),
  // Diagrams stay "being drawn": jsdom has no canvas to paint them on.
  renderDiagram: vi.fn(() => new Promise(() => {})),
  diagramErrorMessage: (error: unknown) => String(error),
  isDiagramError: () => false,
  errorMessage: (error: unknown) => String(error),
  setWindowTitle: vi.fn(() => Promise.resolve()),
  onProjectChanged: vi.fn(() => Promise.resolve(() => {})),
  onFileDropped: vi.fn(() => Promise.resolve(() => {})),
  projectApi: {
    current: vi.fn(() => Promise.resolve(null)),
    startup: vi.fn(() => Promise.resolve(null)),
    pick: api.pick,
    open: api.open,
    create: api.open,
    close: vi.fn(() => Promise.resolve()),
    children: vi.fn((parent: string | null) => Promise.resolve(TREE[parent ?? "root"] ?? [])),
    filter: vi.fn(() => Promise.resolve([])),
    ancestors: vi.fn(() => Promise.resolve([])),
    inspect: vi.fn(() =>
      Promise.resolve({
        kind: "package",
        guid: "{P}",
        name: "Shop",
        stereotype: "",
        notes: "",
        version: "1.0",
        children: 2,
        isRoot: false,
      }),
    ),
    edit: api.edit,
    undo: vi.fn(() => Promise.resolve(null)),
    redo: vi.fn(() => Promise.resolve(null)),
    history: vi.fn(() => Promise.resolve({ undo: [], redo: [] })),
    diagramTypes: vi.fn(() => Promise.resolve([])),
    checkConnection: vi.fn(() => Promise.resolve(null)),
  },
  canvasApi: {
    hit: vi.fn(() => Promise.resolve(null)),
    elementAt: vi.fn(() => Promise.resolve(null)),
    within: vi.fn(() => Promise.resolve({ elements: [], connectors: [] })),
    selection: vi.fn(() => Promise.resolve({ elements: [], connectors: [] })),
    toolbox: vi.fn(() => Promise.resolve([])),
  },
}));

function press(
  key: string,
  code: string,
  mods: { ctrl?: boolean; shift?: boolean; alt?: boolean } = {},
) {
  fireEvent.keyDown(document.activeElement ?? document.body, {
    key,
    code,
    ctrlKey: mods.ctrl ?? false,
    shiftKey: mods.shift ?? false,
    altKey: mods.alt ?? false,
  });
}

async function renderApp() {
  render(<App />);
  await screen.findByText("Open Architect 0.1.0");
  await screen.findAllByText("Order Domain Model");
}

beforeEach(() => {
  localStorage.clear();
  api.pick.mockResolvedValue(PROJECT.path);
  api.open.mockResolvedValue(PROJECT);
});

afterEach(() => {
  cleanup();
});

describe("App", () => {
  it("FR-UI-1345: renders the regions of the shell", async () => {
    await renderApp();
    expect(screen.getByRole("menubar", { name: "Main menu" })).toBeTruthy();
    expect(screen.getByRole("navigation", { name: "Views" })).toBeTruthy();
    expect(screen.getByRole("complementary", { name: "Browser" })).toBeTruthy();
    expect(screen.getByRole("main")).toBeTruthy();
    expect(screen.getByRole("complementary", { name: "Inspector" })).toBeTruthy();
    expect(screen.getByRole("contentinfo")).toBeTruthy();
  });

  it("shows clean empty states where data comes from an open project", async () => {
    await renderApp();
    expect(screen.getByText("No project open", { selector: ".empty-state__title" })).toBeTruthy();
    expect(screen.getByText("Nothing to inspect")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Toolbox" }));
    expect(screen.getByText("No tools for this view")).toBeTruthy();
  });

  it("FR-UI-1370: an activity bar entry switches the side panel and collapses it when shown", async () => {
    await renderApp();
    const toolbox = screen.getByRole("button", { name: "Toolbox" });
    fireEvent.click(toolbox);
    expect(toolbox.getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByRole("complementary", { name: "Toolbox" })).toBeTruthy();
    fireEvent.click(toolbox);
    expect(screen.queryByRole("complementary", { name: "Toolbox" })).toBeNull();
    expect(toolbox.getAttribute("aria-pressed")).toBe("false");
  });

  it("FR-UI-1398, FR-UI-1408: opens a sample as a tab and closes it with Ctrl+W", async () => {
    await renderApp();
    const browser = screen.getByRole("complementary", { name: "Browser" });
    fireEvent.click(within(browser).getByRole("button", { name: /Order Domain Model/ }));
    const tab = screen.getByRole("tab", { name: "Order Domain Model" });
    expect(tab.getAttribute("aria-selected")).toBe("true");
    expect(screen.getByRole("status", { busy: true })).toBeTruthy();
    // The inspector shows the diagram's properties.
    const inspector = screen.getByRole("complementary", { name: "Inspector" });
    expect(within(inspector).getByText("Class diagram")).toBeTruthy();
    expect(within(inspector).getByText("18")).toBeTruthy();
    press("w", "KeyW", { ctrl: true });
    expect(screen.queryByRole("tab")).toBeNull();
  });

  it("FR-UI-1456, FR-UI-1458: Ctrl+Shift+P opens the palette, which filters and runs commands", async () => {
    await renderApp();
    press("P", "KeyP", { ctrl: true, shift: true });
    const input = screen.getByRole("combobox", { name: "Command name" });
    expect(document.activeElement).toBe(input);
    fireEvent.change(input, { target: { value: "toggle insp" } });
    const options = screen.getAllByRole("option");
    expect(options[0]?.textContent).toContain("View: Toggle Inspector");
    fireEvent.keyDown(input, { key: "Enter" });
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(screen.queryByRole("complementary", { name: "Inspector" })).toBeNull();
  });

  it("FR-UI-1350: Ctrl+B toggles the side panel", async () => {
    await renderApp();
    press("b", "KeyB", { ctrl: true });
    expect(screen.queryByRole("complementary", { name: "Browser" })).toBeNull();
    press("b", "KeyB", { ctrl: true });
    expect(screen.getByRole("complementary", { name: "Browser" })).toBeTruthy();
  });

  it("FR-UI-1351: Ctrl+K Z enters Zen mode and Escape twice leaves it", async () => {
    await renderApp();
    press("k", "KeyK", { ctrl: true });
    expect(screen.getByText("Ctrl+K was pressed. Waiting for the second key.")).toBeTruthy();
    press("z", "KeyZ");
    expect(screen.queryByRole("navigation", { name: "Views" })).toBeNull();
    expect(screen.queryByRole("complementary", { name: "Inspector" })).toBeNull();
    expect(screen.getByRole("main")).toBeTruthy();
    press("Escape", "Escape");
    press("Escape", "Escape");
    expect(screen.getByRole("navigation", { name: "Views" })).toBeTruthy();
    expect(screen.getByRole("complementary", { name: "Inspector" })).toBeTruthy();
  });

  it("FR-UI-1442, FR-UI-1443: menus show shortcuts and explain disabled items", async () => {
    await renderApp();
    fireEvent.click(screen.getByRole("menuitem", { name: "Diagram" }));
    const menu = screen.getByRole("menu", { name: "Diagram" });
    const zoomIn = within(menu).getByRole("menuitem", { name: /Zoom In/ });
    expect(zoomIn.getAttribute("aria-disabled")).toBe("true");
    expect(zoomIn.getAttribute("title")).toBe("Open a diagram first.");
    expect(zoomIn.textContent).toContain("Ctrl");
  });

  it("FR-UI-1471, FR-UI-1456: switching to the EA keymap changes the bindings at once", async () => {
    await renderApp();
    fireEvent.click(screen.getByRole("menuitem", { name: "Settings" }));
    fireEvent.click(screen.getByRole("menuitemcheckbox", { name: /EA Keymap/ }));
    expect(screen.getByRole("button", { name: /EA/ })).toBeTruthy();
    press("P", "KeyP", { ctrl: true, shift: true });
    expect(screen.queryByRole("dialog")).toBeNull();
    press("Q", "KeyQ", { ctrl: true, shift: true });
    expect(screen.getByRole("dialog", { name: "Command palette" })).toBeTruthy();
  });

  it("FR-UI-1482: lists the shortcuts of the active keymap", async () => {
    await renderApp();
    fireEvent.click(screen.getByRole("button", { name: /Modern/ }));
    const dialog = screen.getByRole("dialog", { name: "Keyboard shortcuts" });
    expect(within(dialog).getByText("Toggle Zen Mode")).toBeTruthy();
    expect(within(dialog).getByText("Modern keymap")).toBeTruthy();
    fireEvent.keyDown(dialog, { key: "Escape" });
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("FR-UI-1490: applies the chosen theme to the document", async () => {
    await renderApp();
    fireEvent.click(screen.getByRole("menuitem", { name: "Settings" }));
    fireEvent.click(screen.getByRole("menuitemcheckbox", { name: /Dark Theme/ }));
    await act(async () => {});
    expect(document.documentElement.dataset["theme"]).toBe("dark");
  });

  it("FR-UI-002, FR-UI-1377, FR-UI-1389: opens a project, shows its tree and opens a diagram", async () => {
    await renderApp();
    const browser = screen.getByRole("complementary", { name: "Browser" });
    fireEvent.click(within(browser).getByRole("button", { name: "Open Project" }));
    // The model root opens by itself; its packages are listed.
    const shop = await within(browser).findByText("Shop");
    expect(api.open).toHaveBeenCalledWith(PROJECT.path, false);
    expect(screen.getByText("Opened Shop.qea.")).toBeTruthy();
    expect(document.title).toBe("Model - Shop.qea - Open Architect");
    // Expanding the package lists its diagram and element.
    const row = shop.closest('[role="treeitem"]');
    if (!(row instanceof HTMLElement)) {
      throw new Error("no tree row");
    }
    fireEvent.keyDown(within(browser).getByRole("tree"), { key: "ArrowDown" });
    fireEvent.doubleClick(row);
    const diagram = await within(browser).findByText("Orders");
    fireEvent.doubleClick(diagram.closest('[role="treeitem"]') as HTMLElement);
    const tab = await screen.findByRole("tab", { name: "Orders" });
    expect(tab.getAttribute("aria-selected")).toBe("true");
    // Recent projects remember it (FR-UI-011).
    expect(localStorage.getItem("oa.recentProjects.v1")).toContain("Shop.qea");
  });

  it("FR-UI-002: a project that cannot be opened is reported and nothing opens", async () => {
    api.open.mockRejectedValueOnce("C:/models/Shop.qea is in use by another program.");
    await renderApp();
    const browser = screen.getByRole("complementary", { name: "Browser" });
    fireEvent.click(within(browser).getByRole("button", { name: "Open Project" }));
    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.getByText(/in use by another program/)).toBeTruthy();
    expect(screen.getByText("No project open", { selector: ".empty-state__title" })).toBeTruthy();
  });
});
