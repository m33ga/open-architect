// Typed access to the Rust commands of the desktop shell. Every payload type
// is generated from Rust (see src/bindings), so a change on one side that the
// other does not follow fails the type check.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppInfo } from "./bindings/AppInfo";
import type {
  Box2,
  CanvasHit,
  EditPreview,
  ElementGeometry,
  Items,
  PreviewRequest,
  QuickLinks,
  SelectionGeometry,
  ToolPage,
} from "./bindings/canvas";
import type {
  DiagramError,
  DiagramRef,
  DiagramSummary,
  RenderedDiagram,
  RenderOptions,
} from "./bindings/diagram";
import type { EditOp, EditResult } from "./bindings/edit";
import type { Inspection } from "./bindings/inspect";
import type {
  BridgeError,
  DiagramTypeInfo,
  History,
  ProjectChanged,
  ProjectInfo,
  TreeItem,
  TreeMatch,
} from "./bindings/project";

export type { AppInfo };

/** Returns the product name and version reported by the Rust side. */
export function getAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}

/** Whether a rejected command carried a diagram error. */
export function isDiagramError(error: unknown): error is DiagramError {
  return (
    typeof error === "object" &&
    error !== null &&
    "kind" in error &&
    "message" in error &&
    typeof error.message === "string"
  );
}

/** A user-facing message for any failure of a diagram command. */
export function diagramErrorMessage(error: unknown): string {
  if (isDiagramError(error)) {
    return error.message;
  }
  const detail = error instanceof Error ? error.message : String(error);
  return `The diagram could not be loaded: ${detail}. Try opening it again.`;
}

/** Whether a rejected command carried a project error. */
export function isBridgeError(error: unknown): error is BridgeError {
  return isDiagramError(error);
}

/** A user-facing message for any failure of a project command. */
export function errorMessage(error: unknown): string {
  if (isBridgeError(error)) {
    return error.message;
  }
  const detail = error instanceof Error ? error.message : String(error);
  return `The request failed: ${detail}. Try again.`;
}

/** Lists the sample diagrams. */
export function listDiagrams(): Promise<DiagramSummary[]> {
  return invoke<DiagramSummary[]>("list_diagrams");
}

/** Renders a diagram for the canvas. */
export function renderDiagram(
  diagram: DiagramRef,
  options: RenderOptions,
  since: number | null = null,
): Promise<RenderedDiagram> {
  return invoke<RenderedDiagram>("render_diagram", { diagram, options, since });
}

/** The project commands of the window. */
export const projectApi = {
  open: (path: string, readOnly: boolean) =>
    invoke<ProjectInfo>("project_open", { path, readOnly }),
  create: (path: string) => invoke<ProjectInfo>("project_new", { path }),
  close: () => invoke<void>("project_close"),
  current: () => invoke<ProjectInfo | null>("project_current"),
  startup: () => invoke<string | null>("project_startup"),
  pick: (create: boolean) => invoke<string | null>("pick_project_file", { create }),
  children: (parent: string | null) => invoke<TreeItem[]>("browser_children", { parent }),
  filter: (text: string) => invoke<TreeMatch[]>("browser_filter", { text }),
  ancestors: (item: string) => invoke<string[]>("browser_ancestors", { item }),
  inspect: (item: string, diagram: string | null) =>
    invoke<Inspection>("inspect_item", { item, diagram }),
  edit: (op: EditOp) => invoke<EditResult>("edit_model", { op }),
  undo: () => invoke<string | null>("undo"),
  redo: () => invoke<string | null>("redo"),
  history: () => invoke<History>("history"),
  diagramTypes: () => invoke<DiagramTypeInfo[]>("diagram_types"),
  checkConnection: (connectorType: string, stereotype: string, source: string, target: string) =>
    invoke<string | null>("check_connection", { connectorType, stereotype, source, target }),
};

/** Hit testing and geometry of a rendered project diagram. */
export const canvasApi = {
  hit: (diagram: string, x: number, y: number, zoom: number, selected: string[]) =>
    invoke<CanvasHit | null>("hit_test", { diagram, x, y, zoom, selected }),
  elementAt: (diagram: string, x: number, y: number, except: string[]) =>
    invoke<ElementGeometry | null>("element_at", { diagram, x, y, except }),
  /** Items wholly inside a rectangle, or every item without one. */
  within: (diagram: string, rect: Box2 | null) => invoke<Items>("items_within", { diagram, rect }),
  selection: (diagram: string, selected: string[], zoom: number) =>
    invoke<SelectionGeometry>("selection_geometry", { diagram, selected, zoom }),
  /** Elements and connectors whose name contains a text (Find in Diagram). */
  find: (diagram: string, text: string) => invoke<Items>("find_in_diagram", { diagram, text }),
  /** The element beside `from` in a direction, or the next connector. */
  neighbour: (diagram: string, from: string, dx: number, dy: number) =>
    invoke<string | null>("neighbour", { diagram, from, dx, dy }),
  /**
   * Renders what a drag would commit: elements with new bounds and lines
   * with new bend points; `include` are group ids to render as well.
   */
  preview: (diagram: string, request: PreviewRequest) =>
    invoke<EditPreview>("preview_edit", { diagram, request }),
  toolbox: (diagramType: string) => invoke<ToolPage[]>("toolbox", { diagramType }),
  /** Toolbox pages by identifier, for pinned pages. */
  toolboxPages: (ids: string[]) => invoke<ToolPage[]>("toolbox_pages", { ids }),
  /** The Quick Linker menus for a source type, and a target type when known. */
  quickLinks: (diagramType: string, source: string, target: string | null) =>
    invoke<QuickLinks>("quick_links", { diagramType, source, target }),
};

/** Calls `handler` after every change of the open project. */
export function onProjectChanged(handler: (event: ProjectChanged) => void): Promise<UnlistenFn> {
  return listen<ProjectChanged>("project-changed", (event) => handler(event.payload));
}

/** Calls `handler` with the path of a file dropped on the window. */
export function onFileDropped(handler: (path: string) => void): Promise<UnlistenFn> {
  return listen<string>("file-dropped", (event) => handler(event.payload));
}

/** Opens another application window with its own project (FR-UI-007). */
export function openWindow(): Promise<void> {
  return invoke<void>("open_window");
}

/** Sets the operating system title of this window. */
export async function setWindowTitle(title: string): Promise<void> {
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().setTitle(title);
}
