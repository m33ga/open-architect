// The Agents panel's view of the agent connection, as pure functions so
// they are tested without the window: the connection state, the activity
// log (merge, filter, describe) and the clients that can be connected.

import type { ActivityEntry, AgentAccess, AgentsStatus } from "../bindings/agents";

/** The states the panel and the status bar show. */
export type ConnectionState =
  /** Agent connections are switched off. */
  | { kind: "off" }
  /** Switched on, but the server cannot run. */
  | { kind: "error"; message: string }
  /** Listening; no agent called recently. */
  | { kind: "idle" }
  /** An agent called in the last minutes. */
  | { kind: "connected"; clients: string[] }
  /** An agent call is running now. */
  | { kind: "busy"; clients: string[] };

/** Clients count as connected this long after their last call. */
export const CONNECTED_FOR_MS = 10 * 60 * 1000;

export function connectionState(status: AgentsStatus, now: number): ConnectionState {
  if (!status.enabled) {
    return { kind: "off" };
  }
  if (status.error !== null) {
    return { kind: "error", message: status.error };
  }
  if (!status.running) {
    return { kind: "error", message: "The agent connection is starting." };
  }
  const clients = status.clients
    .filter((c) => now - c.lastSeen <= CONNECTED_FOR_MS)
    .map((c) => c.name);
  if (status.busy > 0) {
    return { kind: "busy", clients };
  }
  return clients.length > 0 ? { kind: "connected", clients } : { kind: "idle" };
}

/** One line describing a state, for the panel header and the status bar. */
export function stateLabel(state: ConnectionState): string {
  switch (state.kind) {
    case "off":
      return "Agents off";
    case "error":
      return "Agents: not running";
    case "idle":
      return "Agents on, waiting";
    case "connected":
      return `Agents: ${joinNames(state.clients)} connected`;
    case "busy":
      return state.clients.length > 0
        ? `${joinNames(state.clients)} is editing`
        : "An agent is editing";
  }
}

function joinNames(names: string[]): string {
  if (names.length <= 2) {
    return names.join(" and ");
  }
  return `${names.slice(0, 2).join(", ")} and ${names.length - 2} more`;
}

/** The newest entries last, without duplicates, at most `limit`. */
export function mergeActivity(
  current: readonly ActivityEntry[],
  incoming: readonly ActivityEntry[],
  limit = 500,
): ActivityEntry[] {
  const bySeq = new Map<number, ActivityEntry>();
  for (const entry of [...current, ...incoming]) {
    bySeq.set(entry.seq, entry);
  }
  const all = [...bySeq.values()].sort((a, b) => a.seq - b.seq);
  return all.slice(Math.max(0, all.length - limit));
}

export interface ActivityFilter {
  /** Words that must appear in the tool, client, arguments or error. */
  text: string;
  /** Only failed calls. */
  errorsOnly: boolean;
  /** Only calls that changed the model. */
  changesOnly: boolean;
}

export const NO_FILTER: ActivityFilter = { text: "", errorsOnly: false, changesOnly: false };

export function changedCount(entry: ActivityEntry): number {
  return entry.elements.length + entry.connectors.length + entry.diagrams.length;
}

export function filterActivity(
  entries: readonly ActivityEntry[],
  filter: ActivityFilter,
): ActivityEntry[] {
  const words = filter.text.toLowerCase().split(/\s+/).filter(Boolean);
  return entries.filter((e) => {
    if (filter.errorsOnly && e.ok) {
      return false;
    }
    if (filter.changesOnly && changedCount(e) === 0) {
      return false;
    }
    const haystack = `${e.tool} ${e.client} ${e.arguments} ${e.error ?? ""}`.toLowerCase();
    return words.every((w) => haystack.includes(w));
  });
}

/** Tool names read better with spaces: `diagram_build` is "diagram build". */
export function toolLabel(tool: string): string {
  return tool.replaceAll("_", " ");
}

/** `850 ms`, `1.2 s`, `2 min 5 s`. */
export function formatDuration(millis: number): string {
  if (millis < 1000) {
    return `${Math.round(millis)} ms`;
  }
  if (millis < 60_000) {
    return `${(millis / 1000).toFixed(millis < 10_000 ? 1 : 0)} s`;
  }
  const minutes = Math.floor(millis / 60_000);
  const seconds = Math.round((millis % 60_000) / 1000);
  return `${minutes} min ${seconds} s`;
}

/** `14:03:27` in the user's time zone. */
export function formatTime(epochMillis: number): string {
  const d = new Date(epochMillis);
  const two = (n: number) => String(n).padStart(2, "0");
  return `${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())}`;
}

/** What a call changed, in words. */
export function changeSummary(entry: ActivityEntry): string {
  const parts: string[] = [];
  const count = (n: number, one: string) => {
    if (n > 0) {
      parts.push(`${n} ${one}${n === 1 ? "" : "s"}`);
    }
  };
  count(entry.elements.length, "element");
  count(entry.connectors.length, "connector");
  count(entry.diagrams.length, "diagram");
  return parts.length === 0 ? "" : `Changed ${parts.join(", ")}`;
}

/** The access levels in the order the panel offers them. */
export const ACCESS_LEVELS: ReadonlyArray<{ value: AgentAccess; label: string; detail: string }> = [
  {
    value: "confirm-destructive",
    label: "Change, ask before deleting",
    detail: "Deletions wait for your answer here.",
  },
  {
    value: "read-write",
    label: "Change without asking",
    detail: "Every change is still one undo step.",
  },
  { value: "read-only", label: "Read only", detail: "Agents see the model but change nothing." },
  { value: "off", label: "Off", detail: "Agents see nothing of this project." },
];

export interface ClientEntry {
  id: string;
  label: string;
  /** The user scope's description. */
  user: string;
  /** The project scope's description, when the client has one. */
  project: string | null;
}

/** The clients the panel connects, in the order of `oa_mcp::connect::Client::ALL`. */
export const CLIENTS: readonly ClientEntry[] = [
  {
    id: "claude-code",
    label: "Claude Code",
    user: "Every Claude Code session, through claude mcp add",
    project: "A .mcp.json in the project's folder",
  },
  {
    id: "claude-desktop",
    label: "Claude Desktop",
    user: "claude_desktop_config.json",
    project: null,
  },
  {
    id: "cursor",
    label: "Cursor",
    user: "~/.cursor/mcp.json",
    project: ".cursor/mcp.json in the project's folder",
  },
  {
    id: "vscode",
    label: "VS Code",
    user: "mcp.json of your VS Code profile",
    project: ".vscode/mcp.json in the project's folder",
  },
  {
    id: "codex",
    label: "Codex CLI",
    user: "~/.codex/config.toml",
    project: ".codex/config.toml in the project's folder",
  },
  {
    id: "gemini",
    label: "Gemini CLI",
    user: "~/.gemini/settings.json",
    project: ".gemini/settings.json in the project's folder",
  },
];

/** Prompts that work well, for copying into the agent. */
export const EXAMPLE_PROMPTS: readonly string[] = [
  "Look at the open diagram in Open Architect and explain it to me.",
  "Model an online shop in Open Architect: customers, orders, order lines, products and payments, as a class diagram with multiplicities.",
  "Draw a sequence diagram for checking out a cart: Customer, Web Shop, Payment Service, Warehouse.",
  "Review the selected classes against UML naming and relationship conventions and list problems before changing anything.",
  "Use code mode to add an `id: UUID` attribute to every class in the Domain package that has none.",
];

/** The argument summary of a call, or nothing for a call without any. */
export function argumentsLabel(text: string): string {
  return text === "{}" || text === "null" ? "" : text;
}
