// What the diagram view needs from the shell to edit a project diagram.

import type { Tool } from "../bindings/canvas";
import type { EditOp, EditResult } from "../bindings/edit";
import type { Grid, Selection } from "./editing";

/** A Toolbox tool waiting for a click on the diagram (FR-UI-1393). */
export interface ArmedTool {
  tool: Tool;
  /** Stays armed after use (Shift held when it was chosen). */
  sticky: boolean;
}

/** The editing services of a project diagram view. */
export interface CanvasEditor {
  /** The diagram GUID. */
  diagram: string;
  /** GUID of the package or element owning the diagram. */
  owner: string;
  /** Stored diagram type, for the Quick Linker menus; `null` until drawn. */
  diagramType: string | null;
  /** `false` for a read only project: selection only. */
  editable: boolean;
  selection: Selection;
  setSelection(selection: Selection): void;
  armed: ArmedTool | null;
  /** Arms a tool, as a click on it in the Toolbox does. */
  arm(tool: Tool): void;
  /** Forgets the armed tool, or keeps it when it is sticky and `used`. */
  toolUsed(used: boolean): void;
  grid: Grid;
  /** Runs an edit; failures are reported to the user. */
  run(op: EditOp): Promise<EditResult | null>;
  /** Shows a short status message. */
  say(message: string): void;
  /** Key chords of a command, for menus. */
  keysFor(command: string): string[][];
  /** Shows the selection's properties in the Inspector. */
  showProperties(): void;
  /** Runs a shell command by identifier. */
  runCommand(id: string): void;
  /** Something was copied or cut, so Paste is available. */
  canPaste: boolean;
}
