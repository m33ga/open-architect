// Typed access to the Rust commands of the desktop shell. Every payload type
// is generated from Rust (see src/bindings), so a change on one side that the
// other does not follow fails the type check.

import { invoke } from "@tauri-apps/api/core";
import type { AppInfo } from "./bindings/AppInfo";
import type {
  DiagramError,
  DiagramRef,
  DiagramSummary,
  DisplayList,
  RenderOptions,
} from "./bindings/diagram";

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

/** Lists the diagrams that can be opened. */
export function listDiagrams(): Promise<DiagramSummary[]> {
  return invoke<DiagramSummary[]>("list_diagrams");
}

/** Renders a diagram into the display list the canvas painter replays. */
export function renderDiagram(diagram: DiagramRef, options: RenderOptions): Promise<DisplayList> {
  return invoke<DisplayList>("render_diagram", { diagram, options });
}
