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

vi.mock("./bridge", () => ({
  getAppInfo: vi.fn().mockResolvedValue({ name: "Open Architect", version: "0.1.0" }),
  listDiagrams: vi.fn(() => Promise.resolve(SAMPLES)),
  // Diagrams stay "being drawn": jsdom has no canvas to paint them on.
  renderDiagram: vi.fn(() => new Promise(() => {})),
  diagramErrorMessage: (error: unknown) => String(error),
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
});
