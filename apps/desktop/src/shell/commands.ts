// The shell's commands. Each one only reads and changes shell state through
// the context it is given, so the set is unit tested without React.

import type { Tool } from "../bindings/canvas";
import type { DiagramSummary } from "../bindings/diagram";
import type { ArrangeChange, EditOp, LineStyle, ZOrderChange } from "../bindings/edit";
import type { History, ProjectInfo } from "../bindings/project";
import type { Selection } from "../canvas/editing";
import { formatZoom, ZOOM_PRESETS } from "../canvas/viewport";
import type { KeymapId } from "../commands/keymaps";
import type { Command } from "../commands/registry";
import type { LayoutAction, LayoutState } from "./layout";
import type { Preferences, Theme, ThemePreference } from "./preferences";
import { fileName, type RecentProject } from "./recent";
import { tabKey, type WorkspaceAction, type WorkspaceState } from "./workspace";

/** Controls of the diagram view in the active tab. */
export interface DiagramControls {
  zoomStep(direction: 1 | -1): void;
  zoomTo(zoom: number): void;
  fit(): void;
  /** Creates an element of a Toolbox tool at a window position. */
  dropTool(tool: Tool, clientX: number, clientY: number): void;
  /** Places Browser elements at a window position (FR-DGM-271). */
  dropElements(items: string[], clientX: number, clientY: number): void;
  /**
   * Places a Browser element as chosen in the drop dialog (FR-DGM-273):
   * itself, an instance classified by it, or a specialization of it.
   */
  dropAs(
    item: string,
    kind: "link" | "instance" | "child",
    name: string,
    clientX: number,
    clientY: number,
  ): void;
  /** Starts renaming the selected element or connector in place. */
  rename(): void;
  /** Moves the selection, or resizes it when `resize` is set. */
  nudge(dx: number, dy: number, resize: boolean): void;
  /** The diagram point under the pointer while it is over the view. */
  pointer(): readonly [number, number] | null;
  /** Opens Find in Diagram. */
  find(): void;
  /** Shows or hides the Pan & Zoom window. */
  togglePanZoom(): void;
  /** Whether the Pan & Zoom window is shown. */
  panZoomShown(): boolean;
  /** Scrolls an element or connector into the middle of the view. */
  reveal(item: string): void;
}

/** The open project and what the shell does with projects. */
export interface ProjectControls {
  info: ProjectInfo | null;
  history: History;
  recent: readonly RecentProject[];
  newProject(): void;
  openProject(readOnly: boolean): void;
  openRecent(path: string): void;
  closeProject(): void;
  undo(): void;
  redo(): void;
  /** Starts the "New Diagram" dialog under the selected package. */
  newDiagram(): void;
}

/** The project diagram in the active tab and its selection. */
export interface EditControls {
  /** Diagram GUID. */
  diagram: string;
  editable: boolean;
  selection: Selection;
  setSelection(selection: Selection): void;
  /** Runs an edit as one undo step. */
  run(op: EditOp): void;
  /** Asks before deleting items from the model, then deletes them. */
  confirmDelete(items: string[]): void;
  /** Shows an item in the Browser (FR-UI-1383). */
  locate(item: string): void;
  /** Selects every element and connector of the diagram. */
  selectAll(): void;
  /** Copies the selected elements, or cuts them when `cut` is set. */
  copy(cut: boolean): void;
  /** Pastes the copied elements as links, or as new elements. */
  paste(asNew: boolean): void;
  /** Pastes copies of the selected elements beside them. */
  duplicate(): void;
  /** Something was copied or cut. */
  canPaste: boolean;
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
  project: ProjectControls;
  /** The active tab's project diagram, when it shows one. */
  edit: EditControls | null;
  layoutDo(action: LayoutAction): void;
  workspaceDo(action: WorkspaceAction): void;
  setPreferences(preferences: Preferences): void;
  openPalette(): void;
  openShortcuts(): void;
  /** Opens the About dialog with the version and licences. */
  openAbout(): void;
  /** Opens the update dialog, which checks for a new version. */
  openUpdates(): void;
  /** Opens the Find in Model dialog. */
  openFindInModel(): void;
  /** Opens another window. */
  newWindow(): void;
  focusRegion(direction: 1 | -1): void;
}

export type ShellCommand = Command<ShellContext>;

const NO_DIAGRAM = "Open a diagram first.";
const NO_TAB = "No tab is open.";
const NO_PROJECT = "Open or create a project first.";
const READ_ONLY = "The project is open read only.";

const needsDiagram = (c: ShellContext) => c.diagram !== null || NO_DIAGRAM;
const needsTab = (c: ShellContext) => c.workspace.active !== null || NO_TAB;
const needsTabs = (c: ShellContext) => c.workspace.tabs.length > 1 || "Only one tab is open.";
const needsProject = (c: ShellContext) => c.project.info !== null || NO_PROJECT;
const needsWritable = (c: ShellContext) =>
  c.project.info === null ? NO_PROJECT : !c.project.info.readOnly || READ_ONLY;

/** An editable project diagram with a selection matching `want`. */
function needsSelection(want: "any" | "elements" | "many" | "one" | "connectors") {
  return (c: ShellContext): true | string => {
    const e = c.edit;
    if (e === null) {
      return "Open a project diagram first.";
    }
    if (!e.editable) {
      return READ_ONLY;
    }
    const { elements, connectors } = e.selection;
    switch (want) {
      case "any":
        return elements.length + connectors.length > 0 || "Select something on the diagram first.";
      case "elements":
        return elements.length > 0 || "Select one or more elements first.";
      case "many":
        return (
          elements.length > 1 || "Select two or more elements; the last one clicked is followed."
        );
      case "one":
        return elements.length + connectors.length === 1 || "Select one element or connector.";
      case "connectors":
        return connectors.length > 0 || "Select one or more connectors first.";
    }
  };
}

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

/** The project commands: File menu, undo and redo. */
function projectCommands(): ShellCommand[] {
  return [
    {
      id: "file.newProject",
      title: "New Project...",
      category: "File",
      keywords: ["Create Project", "New Model"],
      menu: { menu: "File", group: 0 },
      run: (c) => c.project.newProject(),
    },
    {
      id: "file.openProject",
      title: "Open Project...",
      category: "File",
      keywords: ["Open Model", "Open File"],
      menu: { menu: "File", group: 0 },
      run: (c) => c.project.openProject(false),
    },
    {
      id: "file.openProjectReadOnly",
      title: "Open Project Read Only...",
      category: "File",
      keywords: ["Open Model", "View Only"],
      menu: { menu: "File", group: 0 },
      run: (c) => c.project.openProject(true),
    },
    {
      id: "file.closeProject",
      title: "Close Project",
      category: "File",
      menu: { menu: "File", group: 2 },
      enabled: needsProject,
      run: (c) => c.project.closeProject(),
    },
    {
      id: "diagram.new",
      title: "New Diagram...",
      category: "Diagram",
      keywords: ["Add Diagram", "Create Diagram"],
      menu: { menu: "Diagram", group: 0 },
      enabled: needsWritable,
      run: (c) => c.project.newDiagram(),
    },
    {
      id: "edit.undo",
      title: "Undo",
      category: "Edit",
      menu: { menu: "Edit", group: 0 },
      menuTitle: (c) => {
        const step = c.project.history.undo[0];
        return step === undefined ? "Undo" : `Undo ${step}`;
      },
      enabled: (c) => {
        const ok = needsWritable(c);
        return ok !== true ? ok : c.project.history.undo.length > 0 || "There is nothing to undo.";
      },
      run: (c) => c.project.undo(),
    },
    {
      id: "edit.redo",
      title: "Redo",
      category: "Edit",
      menu: { menu: "Edit", group: 0 },
      menuTitle: (c) => {
        const step = c.project.history.redo[0];
        return step === undefined ? "Redo" : `Redo ${step}`;
      },
      enabled: (c) => {
        const ok = needsWritable(c);
        return ok !== true ? ok : c.project.history.redo.length > 0 || "There is nothing to redo.";
      },
      run: (c) => c.project.redo(),
    },
  ];
}

/** One command per recent project (FR-UI-011). */
export function recentCommands(recent: readonly RecentProject[]): ShellCommand[] {
  return recent.map((p) => ({
    id: `file.openRecent.${p.path}`,
    title: `Open Recent: ${fileName(p.path)}`,
    category: "File",
    keywords: [p.name, p.path],
    menu: { menu: "File", group: 1 },
    menuTitle: () => `${p.pinned ? "Pinned: " : ""}${fileName(p.path)}`,
    run: (c) => c.project.openRecent(p.path),
  }));
}

const Z_ORDER: ReadonlyArray<[ZOrderChange, string, string]> = [
  ["bringForward", "diagram.bringForward", "Bring Forward"],
  ["sendBackward", "diagram.sendBackward", "Send Backward"],
  ["bringToTop", "diagram.bringToTop", "Bring to Top"],
  ["sendToBottom", "diagram.sendToBottom", "Send to Bottom"],
];

const ARRANGE: ReadonlyArray<[ArrangeChange, string, string]> = [
  ["alignLeft", "diagram.alignLeft", "Align Left"],
  ["alignRight", "diagram.alignRight", "Align Right"],
  ["alignTop", "diagram.alignTop", "Align Top"],
  ["alignBottom", "diagram.alignBottom", "Align Bottom"],
  ["alignCentersVertically", "diagram.alignCentersVertically", "Align Centers Vertically"],
  ["alignCentersHorizontally", "diagram.alignCentersHorizontally", "Align Centers Horizontally"],
  ["sameWidth", "diagram.sameWidth", "Same Width"],
  ["sameHeight", "diagram.sameHeight", "Same Height"],
  ["sameSize", "diagram.sameSize", "Same Height and Width"],
];

const LINE_STYLES: ReadonlyArray<[LineStyle, string]> = [
  ["direct", "Direct"],
  ["autoRouting", "Auto Routing"],
  ["customLine", "Custom Line"],
  ["treeVertical", "Tree Style Vertical"],
  ["treeHorizontal", "Tree Style Horizontal"],
  ["lateralVertical", "Lateral Vertical"],
  ["lateralHorizontal", "Lateral Horizontal"],
  ["orthogonalSquare", "Orthogonal Square"],
  ["orthogonalRounded", "Orthogonal Rounded"],
];

/** The editing commands of a project diagram (SRS chapter 6). */
function editCommands(): ShellCommand[] {
  const any = needsSelection("any");
  const elements = needsSelection("elements");
  const many = needsSelection("many");
  const connectors = needsSelection("connectors");
  const pasteable = (c: ShellContext): true | string => {
    const e = c.edit;
    if (e === null) {
      return "Open a project diagram first.";
    }
    if (!e.editable) {
      return READ_ONLY;
    }
    return e.canPaste || "Copy or cut elements on a diagram first.";
  };
  return [
    {
      id: "edit.rename",
      title: "Rename",
      category: "Edit",
      keywords: ["Edit Name", "In-place Edit"],
      menu: { menu: "Edit", group: 1 },
      enabled: needsSelection("one"),
      run: (c) => c.diagram?.rename(),
    },
    {
      id: "edit.removeFromDiagram",
      title: "Delete from Diagram",
      category: "Edit",
      keywords: ["Remove from Diagram", "Hide Connector"],
      menu: { menu: "Edit", group: 1 },
      enabled: any,
      run: (c) => {
        const e = c.edit;
        if (e === null) {
          return;
        }
        const { elements: els, connectors: lines } = e.selection;
        if (els.length > 0) {
          e.run({ op: "removeFromDiagram", diagram: e.diagram, elements: els });
        }
        if (lines.length > 0) {
          e.run({ op: "hideConnectors", diagram: e.diagram, connectors: lines });
        }
        e.setSelection({ elements: [], connectors: [], context: null });
      },
    },
    {
      id: "edit.deleteFromModel",
      title: "Delete from Model...",
      category: "Edit",
      keywords: ["Delete Element", "Delete Connector"],
      menu: { menu: "Edit", group: 1 },
      enabled: any,
      run: (c) => {
        const e = c.edit;
        if (e !== null) {
          e.confirmDelete([...e.selection.elements, ...e.selection.connectors]);
        }
      },
    },
    {
      id: "edit.copy",
      title: "Copy",
      category: "Edit",
      keywords: ["Copy Elements", "Clipboard"],
      menu: { menu: "Edit", group: 1 },
      enabled: elements,
      run: (c) => c.edit?.copy(false),
    },
    {
      id: "edit.cut",
      title: "Cut",
      category: "Edit",
      keywords: ["Move to Another Diagram", "Clipboard"],
      menu: { menu: "Edit", group: 1 },
      enabled: elements,
      run: (c) => c.edit?.copy(true),
    },
    {
      id: "edit.paste",
      title: "Paste",
      category: "Edit",
      keywords: ["Paste Element(s) as Link", "Clipboard"],
      menu: { menu: "Edit", group: 1 },
      enabled: pasteable,
      run: (c) => c.edit?.paste(false),
    },
    {
      id: "edit.pasteAsNew",
      title: "Paste as New...",
      category: "Edit",
      keywords: ["Paste Element(s) as New", "Copy Elements"],
      menu: { menu: "Edit", group: 1 },
      enabled: pasteable,
      run: (c) => c.edit?.paste(true),
    },
    {
      id: "edit.duplicate",
      title: "Duplicate",
      category: "Edit",
      keywords: ["Copy Elements", "Paste as New"],
      menu: { menu: "Edit", group: 1 },
      enabled: elements,
      run: (c) => c.edit?.duplicate(),
    },
    {
      id: "edit.findInDiagram",
      title: "Find in Diagram",
      category: "Edit",
      keywords: ["Search Diagram", "Find Element"],
      menu: { menu: "Edit", group: 2 },
      enabled: (c) => c.edit !== null || "Open a project diagram first.",
      run: (c) => c.diagram?.find(),
    },
    {
      id: "edit.findInModel",
      title: "Find in Model...",
      category: "Edit",
      keywords: ["Find in Project", "Model Search", "Search"],
      menu: { menu: "Edit", group: 2 },
      enabled: needsProject,
      run: (c) => c.openFindInModel(),
    },
    {
      id: "edit.selectAll",
      title: "Select All",
      category: "Edit",
      keywords: ["Select All Elements"],
      menu: { menu: "Edit", group: 2 },
      enabled: (c) => c.edit !== null || "Open a project diagram first.",
      run: (c) => c.edit?.selectAll(),
    },
    {
      id: "edit.locateInBrowser",
      title: "Find in Browser",
      category: "Edit",
      keywords: ["Locate in Browser", "Find in Project Browser"],
      menu: { menu: "Edit", group: 2 },
      enabled: (c) => {
        const e = c.edit;
        if (e === null) {
          return "Open a project diagram first.";
        }
        return (
          e.selection.elements.length + e.selection.connectors.length <= 1 || "Select one element."
        );
      },
      run: (c) => {
        const e = c.edit;
        if (e !== null) {
          e.locate(e.selection.elements[0] ?? e.diagram);
        }
      },
    },
    ...Z_ORDER.map(
      ([change, id, title]): ShellCommand => ({
        id,
        title,
        category: "Diagram",
        keywords: ["Z-Order"],
        menu: { menu: "Diagram", group: 2 },
        enabled: elements,
        run: (c) => {
          const e = c.edit;
          if (e !== null) {
            e.run({ op: "setZOrder", diagram: e.diagram, elements: e.selection.elements, change });
          }
        },
      }),
    ),
    ...ARRANGE.map(
      ([change, id, title]): ShellCommand => ({
        id,
        title,
        category: "Diagram",
        keywords: ["Alignment", "Arrange"],
        menu: { menu: "Diagram", group: 3 },
        enabled: many,
        run: (c) => {
          const e = c.edit;
          const context = e?.selection.context ?? e?.selection.elements.at(-1);
          if (e !== null && context !== undefined && context !== null) {
            e.run({
              op: "arrange",
              diagram: e.diagram,
              elements: e.selection.elements,
              context,
              change,
            });
          }
        },
      }),
    ),
    ...LINE_STYLES.map(
      ([style, title]): ShellCommand => ({
        id: `diagram.lineStyle.${style}`,
        title: `Line Style: ${title}`,
        category: "Diagram",
        keywords: ["Connector Style", "Line Style"],
        enabled: connectors,
        run: (c) => {
          const e = c.edit;
          if (e !== null) {
            e.run({
              op: "setLineStyle",
              diagram: e.diagram,
              connectors: e.selection.connectors,
              style,
            });
          }
        },
      }),
    ),
    {
      id: "diagram.autosize",
      title: "Autosize",
      category: "Diagram",
      keywords: ["Size to Fit", "Fit Content"],
      menu: { menu: "Diagram", group: 3 },
      enabled: elements,
      run: (c) => {
        const e = c.edit;
        if (e !== null) {
          e.run({ op: "autosize", diagram: e.diagram, elements: e.selection.elements });
        }
      },
    },
    ...([true, false] as const).map(
      (horizontal): ShellCommand => ({
        id: horizontal ? "diagram.spaceEvenlyHorizontally" : "diagram.spaceEvenlyVertically",
        title: horizontal ? "Space Evenly Horizontally" : "Space Evenly Vertically",
        category: "Diagram",
        keywords: ["Distribute", "Alignment", "Arrange"],
        menu: { menu: "Diagram", group: 3 },
        enabled: (c) => {
          const ok = elements(c);
          if (ok !== true) {
            return ok;
          }
          return (c.edit?.selection.elements.length ?? 0) >= 3 || "Select three or more elements.";
        },
        run: (c) => {
          const e = c.edit;
          if (e !== null) {
            e.run({
              op: "spaceEvenly",
              diagram: e.diagram,
              elements: e.selection.elements,
              horizontal,
            });
          }
        },
      }),
    ),
    {
      id: "diagram.layout",
      title: "Layout Diagram",
      category: "Diagram",
      keywords: ["Auto Layout", "Layout Tools", "Arrange Diagram", "Digraph"],
      menu: { menu: "Diagram", group: 3 },
      enabled: (c) =>
        c.edit === null ? "Open a project diagram first." : c.edit.editable || READ_ONLY,
      run: (c) => {
        const e = c.edit;
        if (e !== null) {
          e.run({ op: "layoutDiagram", diagram: e.diagram, elements: [] });
        }
      },
    },
    {
      id: "diagram.layoutSelection",
      title: "Layout Selected Elements",
      category: "Diagram",
      keywords: ["Auto Layout", "Layout Tools"],
      menu: { menu: "Diagram", group: 3 },
      enabled: many,
      run: (c) => {
        const e = c.edit;
        if (e !== null) {
          e.run({ op: "layoutDiagram", diagram: e.diagram, elements: e.selection.elements });
        }
      },
    },
    {
      id: "diagram.reverseConnector",
      title: "Reverse Direction",
      category: "Diagram",
      keywords: ["Swap Source and Target"],
      enabled: (c) => {
        const ok = connectors(c);
        if (ok !== true) {
          return ok;
        }
        return c.edit?.selection.connectors.length === 1 || "Select one connector.";
      },
      run: (c) => {
        const id = c.edit?.selection.connectors[0];
        if (c.edit && id !== undefined) {
          c.edit.run({ op: "reverseConnector", connector: id });
        }
      },
    },
    {
      id: "diagram.toggleSnapToGrid",
      title: "Snap to Grid",
      category: "Diagram",
      keywords: ["Standard Grid", "Grid"],
      menu: { menu: "Diagram", group: 4 },
      checked: (c) => c.preferences.snapToGrid,
      run: (c) => c.setPreferences({ ...c.preferences, snapToGrid: !c.preferences.snapToGrid }),
    },
  ];
}

/** The fixed commands of the shell. */
export function shellCommands(): ShellCommand[] {
  return [
    ...projectCommands(),
    ...editCommands(),
    {
      id: "workbench.commandPalette",
      title: "Show All Commands",
      category: "View",
      keywords: ["Command Palette", "Find Command"],
      menu: { menu: "View", group: 0 },
      run: (c) => c.openPalette(),
    },
    {
      id: "workbench.newWindow",
      title: "New Window",
      category: "View",
      keywords: ["Open Window", "Second Project"],
      menu: { menu: "File", group: 2 },
      run: (c) => c.newWindow(),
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
      id: "workbench.showAgents",
      title: "Show Agents",
      category: "View",
      keywords: ["MCP", "AI", "Claude", "Connect agent", "Activity"],
      menu: { menu: "View", group: 1 },
      run: (c) => c.layoutDo({ type: "showView", view: "agents" }),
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
      menu: { menu: "Diagram", group: 1 },
      enabled: needsDiagram,
      run: (c) => c.diagram?.zoomStep(1),
    },
    {
      id: "diagram.panZoom",
      title: "Pan & Zoom Window",
      category: "Diagram",
      keywords: ["Overview", "Navigator", "Thumbnail"],
      menu: { menu: "Diagram", group: 1 },
      enabled: needsDiagram,
      checked: (c) => c.diagram?.panZoomShown() ?? false,
      run: (c) => c.diagram?.togglePanZoom(),
    },
    {
      id: "diagram.zoomOut",
      title: "Zoom Out",
      category: "Diagram",
      menu: { menu: "Diagram", group: 1 },
      enabled: needsDiagram,
      run: (c) => c.diagram?.zoomStep(-1),
    },
    {
      id: "diagram.zoomTo100",
      title: "Zoom to 100%",
      category: "Diagram",
      keywords: ["Actual Size", "Reset Zoom"],
      menu: { menu: "Diagram", group: 1 },
      enabled: needsDiagram,
      run: (c) => c.diagram?.zoomTo(1),
    },
    {
      id: "diagram.zoomToFit",
      title: "Fit to View",
      category: "Diagram",
      keywords: ["Zoom to Fit", "Best Scale"],
      menu: { menu: "Diagram", group: 1 },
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
    {
      id: "help.checkForUpdates",
      title: "Check for Updates...",
      category: "Help",
      keywords: ["Update", "New Version"],
      menu: { menu: "Help", group: 1 },
      run: (c) => c.openUpdates(),
    },
    {
      id: "preferences.checkForUpdatesAtStart",
      title: "Check for Updates at Start",
      category: "Preferences",
      keywords: ["Update", "Automatic Updates"],
      menu: { menu: "Settings", group: 3 },
      checked: (c) => c.preferences.checkForUpdatesAtStart,
      run: (c) =>
        c.setPreferences({
          ...c.preferences,
          checkForUpdatesAtStart: !c.preferences.checkForUpdatesAtStart,
        }),
    },
    {
      id: "help.about",
      title: "About Open Architect",
      category: "Help",
      keywords: ["Version", "License", "Third Party Notices"],
      menu: { menu: "Help", group: 2 },
      run: (c) => c.openAbout(),
    },
  ];
}

/** One "open" command per sample diagram. */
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
