// Typed access to the agent commands and events of the desktop shell
// (src-tauri/src/mcp.rs). The payload types are generated from Rust.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  ActivityEntry,
  AgentAccess,
  AgentsStatus,
  ConfirmRequest,
  Connected,
  ConnectInfo,
  OpenDiagram,
  Reverted,
} from "../bindings/agents";

export const agentsApi = {
  status: () => invoke<AgentsStatus>("agents_status"),
  setEnabled: (enabled: boolean, port: number) =>
    invoke<AgentsStatus>("agents_set_enabled", { enabled, port }),
  setAccess: (access: AgentAccess) => invoke<AgentsStatus>("agents_set_access", { access }),
  activity: () => invoke<ActivityEntry[]>("agents_activity"),
  clearActivity: () => invoke<void>("agents_clear_activity"),
  /** Reports the window's selection for the agent's `selection_get`. */
  selection: (diagram: string | null, elements: string[], connectors: string[]) =>
    invoke<void>("agents_selection", { diagram, elements, connectors }),
  confirm: (id: number, allow: boolean) => invoke<void>("agents_confirm", { id, allow }),
  revert: () => invoke<Reverted>("agents_revert"),
  resetToken: () => invoke<void>("agents_reset_token"),
  connectInfo: (client: string, scope: string) =>
    invoke<ConnectInfo>("agents_connect_info", { client, scope }),
  connect: (client: string, scope: string) =>
    invoke<Connected>("agents_connect", { client, scope }),
};

/** Calls `handler` with every finished agent call. */
export function onActivity(handler: (entry: ActivityEntry) => void): Promise<UnlistenFn> {
  return listen<ActivityEntry>("agents://activity", (event) => handler(event.payload));
}

/** Calls `handler` whenever the agent status may have changed. */
export function onStatusChange(handler: () => void): Promise<UnlistenFn> {
  return listen<null>("agents://status", () => handler());
}

/** Calls `handler` when an agent asks to delete (live confirmation). */
export function onConfirmRequest(handler: (request: ConfirmRequest) => void): Promise<UnlistenFn> {
  return listen<ConfirmRequest>("agents://confirm", (event) => handler(event.payload));
}

/** Calls `handler` when an agent asks the window to show a diagram. */
export function onOpenDiagram(handler: (request: OpenDiagram) => void): Promise<UnlistenFn> {
  return listen<OpenDiagram>("agents://open-diagram", (event) => handler(event.payload));
}

/**
 * Keeps event subscriptions and returns the function that ends them. A
 * subscription that fails (outside the application window) is ignored.
 */
export function subscribe(listeners: Promise<UnlistenFn>[]): () => void {
  const ready = listeners.map((listener) => listener.catch(() => null));
  return () => {
    for (const r of ready) {
      r.then((unlisten) => unlisten?.()).catch(() => {});
    }
  };
}
