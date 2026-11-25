// The shell's commands. Each one only reads and changes shell state through
// the context it is given, so the set is unit tested without React.

import type { DiagramSummary } from "../bindings/diagram";
import { formatZoom, ZOOM_PRESETS } from "../canvas/viewport";
import type { KeymapId } from "../commands/keymaps";
import type { Command } from "../commands/registry";
import type { LayoutAction, LayoutState } from "./layout";
import type { Preferences, Theme, ThemePreference } from "./preferences";
import { tabKey, type WorkspaceAction, type WorkspaceState } from "./workspace";

/** Zoom controls of the diagram in the active tab. */
export interface DiagramControls {
  zoomStep(direction: 1 | -1): void;
  zoomTo(zoom: number): void;
  fit(): void;
}

/** What commands can read and change. */
export interface ShellContext {
  layout: LayoutState;
  workspace: WorkspaceState;
  preferences: Preferences;
  /** The theme in effect. */
  theme: Theme;
  diagrams: readonly DiagramSummary[];
  /** The diagram in the active tab, once it is shown. */
  diagram: DiagramControls | null;
  layoutDo(action: LayoutAction): void;
  workspaceDo(action: WorkspaceAction): void;
  setPreferences(preferences: Preferences): void;
  openPalette(): void;
  openShortcuts(): void;
  focusRegion(direction: 1 | -1): void;
}

export type ShellCommand = Command<ShellContext>;

const NO_DIAGRAM = "Open a diagram first.";
const NO_TAB = "No tab is open.";

const needsDiagram = (c: ShellContext) => c.diagram !== null || NO_DIAGRAM;
const needsTab = (c: ShellContext) => c.workspace.active !== null || NO_TAB;
const needsTabs = (c: ShellContext) => c.workspace.tabs.length > 1 || "Only one tab is open.";

function themeCommand(theme: ThemePreference, title: string, group: number): ShellCommand {
  return {
    id: `preferences.theme.${theme}`,
    title,
    category: "Preferences",
    keywords: ["Color Theme", "Appearance"],
    menu: { menu: "Settings", group },
    checked: (c) => c.preferences.theme === theme,
    run: (c) => c.setPreferences({ ...c.preferences, theme }),
  };
}

function keymapCommand(keymap: KeymapId, title: string): ShellCommand {
  return {
    id: `preferences.keymap.${keymap}`,
    title,
    category: "Preferences",
    keywords: ["Keyboard Shortcuts", "Key Bindings"],
    menu: { menu: "Settings", group: 2 },
    checked: (c) => c.preferences.keymap === keymap,
    run: (c) => c.setPreferences({ ...c.preferences, keymap }),
  };
}

/** The fixed commands of the shell. */
export function shellCommands(): ShellCommand[] {
  return [
    {
      id: "workbench.commandPalette",
      title: "Show All Commands",
      category: "View",
      keywords: ["Command Palette", "Find Command"],
      menu: { menu: "View", group: 0 },
      run: (c) => c.openPalette(),
    },
    {
      id: "workbench.showBrowser",
      title: "Show Browser",
      category: "View",
      keywords: ["Project Browser", "Model"],
      menu: { menu: "View", group: 1 },
      run: (c) => c.layoutDo({ type: "showView", view: "browser" }),
    },
    {
      id: "workbench.showToolbox",
      title: "Show Toolbox",
      category: "View",
      keywords: ["Diagram Toolbox", "Tools"],
      menu: { menu: "View", group: 1 },
      run: (c) => c.layoutDo({ type: "showView", view: "toolbox" }),
    },
    {
      id: "workbench.showInspector",
      title: "Show Inspector",
      category: "View",
      keywords: ["Properties"],
      menu: { menu: "View", group: 1 },
      run: (c) => c.layoutDo({ type: "show", panel: "inspector" }),
    },
    {
      id: "workbench.toggleSidePanel",
      title: "Toggle Side Panel",
      category: "View",
      menu: { menu: "View", group: 2 },
      checked: (c) => c.layout.side.visible && !c.layout.zen,
      run: (c) => c.layoutDo({ type: "toggle", panel: "side" }),
    },
    {
      id: "workbench.toggleInspector",
      title: "Toggle Inspector",
      category: "View",
      menu: { menu: "View", group: 2 },
      checked: (c) => c.layout.inspector.visible && !c.layout.zen,
      run: (c) => c.layoutDo({ type: "toggle", panel: "inspector" }),
    },
    {
      id: "workbench.toggleZenMode",
      title: "Toggle Zen Mode",
      category: "View",
      keywords: ["Full Screen Work Area", "Distraction Free"],
      menu: { menu: "View", group: 2 },
      checked: (c) => c.layout.zen,
      run: (c) => c.layoutDo({ type: "toggleZen" }),
    },
    {
      id: "workbench.resetLayout",
      title: "Reset Layout",
      category: "View",
      keywords: ["Reset View Locations", "Default Layout"],
      menu: { menu: "View", group: 3 },
      run: (c) => c.layoutDo({ type: "reset" }),
    },
    {
      id: "workbench.focusNextRegion",
      title: "Focus Next Region",
      category: "View",
      run: (c) => c.focusRegion(1),
    },
    {
      id: "workbench.focusPreviousRegion",
      title: "Focus Previous Region",
      category: "View",
      run: (c) => c.focusRegion(-1),
    },
    {
      id: "editor.closeTab",
      title: "Close Tab",
      category: "View",
      keywords: ["Close Diagram", "Close Window"],
      menu: { menu: "View", group: 4 },
      enabled: needsTab,
      run: (c) => {
        if (c.workspace.active !== null) {
          c.workspaceDo({ type: "close", key: c.workspace.active });
        }
      },
    },
    {
      id: "editor.nextTab",
      title: "Next Tab",
      category: "View",
      enabled: needsTabs,
      run: (c) => c.workspaceDo({ type: "cycle", direction: 1 }),
    },
    {
      id: "editor.previousTab",
      title: "Previous Tab",
      category: "View",
      enabled: needsTabs,
      run: (c) => c.workspaceDo({ type: "cycle", direction: -1 }),
    },
    {
      id: "diagram.zoomIn",
      title: "Zoom In",
      category: "Diagram",
      keywords: ["Magnify"],
      menu: { menu: "Diagram", group: 0 },
      enabled: needsDiagram,
      run: (c) => c.diagram?.zoomStep(1),
    },
    {
      id: "diagram.zoomOut",
      title: "Zoom Out",
      category: "Diagram",
      menu: { menu: "Diagram", group: 0 },
      enabled: needsDiagram,
      run: (c) => c.diagram?.zoomStep(-1),
    },
    {
      id: "diagram.zoomTo100",
      title: "Zoom to 100%",
      category: "Diagram",
      keywords: ["Actual Size", "Reset Zoom"],
      menu: { menu: "Diagram", group: 0 },
      enabled: needsDiagram,
      run: (c) => c.diagram?.zoomTo(1),
    },
    {
      id: "diagram.zoomToFit",
      title: "Fit to View",
      category: "Diagram",
      keywords: ["Zoom to Fit", "Best Scale"],
      menu: { menu: "Diagram", group: 0 },
      enabled: needsDiagram,
      run: (c) => c.diagram?.fit(),
    },
    ...ZOOM_PRESETS.filter((zoom) => zoom !== 1).map(
      (zoom): ShellCommand => ({
        id: `diagram.zoomTo${Math.round(zoom * 100)}`,
        title: `Zoom to ${formatZoom(zoom)}`,
        category: "Diagram",
        enabled: needsDiagram,
        run: (c) => c.diagram?.zoomTo(zoom),
      }),
    ),
    themeCommand("system", "Follow System Theme", 1),
    themeCommand("light", "Light Theme", 1),
    themeCommand("dark", "Dark Theme", 1),
    {
      id: "preferences.toggleTheme",
      title: "Toggle Light and Dark Theme",
      category: "Preferences",
      keywords: ["Color Theme", "Dark Mode"],
      run: (c) =>
        c.setPreferences({ ...c.preferences, theme: c.theme === "dark" ? "light" : "dark" }),
    },
    keymapCommand("modern", "Modern Keymap"),
    keymapCommand("ea", "EA Keymap"),
    {
      id: "help.keyboardShortcuts",
      title: "Keyboard Shortcuts Reference",
      category: "Help",
      keywords: ["Keyboard Accelerator Map", "Key Bindings"],
      menu: { menu: "Help", group: 0 },
      run: (c) => c.openShortcuts(),
    },
  ];
}

/** One "open" command per diagram that can be opened. */
export function diagramCommands(diagrams: readonly DiagramSummary[]): ShellCommand[] {
  return diagrams.map((summary) => ({
    id: `diagram.open.${tabKey(summary.reference)}`,
    title: `Open ${summary.name}`,
    category: "Samples",
    keywords: ["Open Diagram", summary.kind ?? "", summary.profile],
    run: (c) =>
      c.workspaceDo({
        type: "open",
        diagram: summary.reference,
        title: summary.name,
        kind: summary.kind,
      }),
  }));
}
