import { describe, expect, it } from "vitest";
import type { ActivityEntry, AgentsStatus } from "../bindings/agents";
import {
  argumentsLabel,
  CLIENTS,
  CONNECTED_FOR_MS,
  changeSummary,
  connectionState,
  filterActivity,
  formatDuration,
  mergeActivity,
  NO_FILTER,
  stateLabel,
  toolLabel,
} from "./model";

const NOW = 1_800_000_000_000;

function status(change: Partial<AgentsStatus> = {}): AgentsStatus {
  return {
    enabled: true,
    running: true,
    port: 7421,
    url: "http://127.0.0.1:7421/mcp",
    error: null,
    busy: 0,
    project: "D:\\models\\shop.qea",
    access: "confirm-destructive",
    clients: [],
    revertible: 0,
    ...change,
  };
}

function entry(seq: number, change: Partial<ActivityEntry> = {}): ActivityEntry {
  return {
    seq,
    time: NOW - 1000,
    client: "claude-code",
    tool: "element_create",
    arguments: '{"name":"Order"}',
    ok: true,
    error: null,
    millis: 12,
    elements: [],
    connectors: [],
    diagrams: [],
    ...change,
  };
}

describe("connection state (FR-MCP-104)", () => {
  it("is off until the user switches agents on", () => {
    expect(connectionState(status({ enabled: false }), NOW)).toEqual({ kind: "off" });
    expect(stateLabel({ kind: "off" })).toBe("Agents off");
  });

  it("reports why the server does not run", () => {
    const state = connectionState(status({ running: false, error: "Port 7421 is in use." }), NOW);
    expect(state).toEqual({ kind: "error", message: "Port 7421 is in use." });
  });

  it("is idle, connected or busy from the recent clients and running calls", () => {
    expect(connectionState(status(), NOW).kind).toBe("idle");
    const recent = { name: "claude-code", lastSeen: NOW - 1000, calls: 3 };
    const old = { name: "cursor", lastSeen: NOW - CONNECTED_FOR_MS - 1, calls: 1 };
    const connected = connectionState(status({ clients: [recent, old] }), NOW);
    expect(connected).toEqual({ kind: "connected", clients: ["claude-code"] });
    expect(stateLabel(connected)).toBe("Agents: claude-code connected");
    const busy = connectionState(status({ clients: [recent], busy: 1 }), NOW);
    expect(stateLabel(busy)).toBe("claude-code is editing");
    expect(stateLabel(connectionState(status({ busy: 2 }), NOW))).toBe("An agent is editing");
  });
});

describe("activity log (FR-MCP-103)", () => {
  it("merges by sequence, keeps order and caps the length", () => {
    const merged = mergeActivity([entry(2), entry(1)], [entry(3), entry(2)]);
    expect(merged.map((e) => e.seq)).toEqual([1, 2, 3]);
    const many = Array.from({ length: 10 }, (_, i) => entry(i + 1));
    expect(mergeActivity([], many, 4).map((e) => e.seq)).toEqual([7, 8, 9, 10]);
  });

  it("filters by words, errors and changes", () => {
    const all = [
      entry(1, { tool: "diagram_build", elements: ["{A}"], diagrams: ["{D}"] }),
      entry(2, { tool: "element_get" }),
      entry(3, { tool: "element_delete", ok: false, error: "needs the user's confirmation" }),
    ];
    expect(filterActivity(all, NO_FILTER)).toHaveLength(3);
    expect(filterActivity(all, { ...NO_FILTER, text: "ELEMENT" }).map((e) => e.seq)).toEqual([
      2, 3,
    ]);
    expect(filterActivity(all, { ...NO_FILTER, text: "confirmation" })).toHaveLength(1);
    expect(filterActivity(all, { ...NO_FILTER, errorsOnly: true }).map((e) => e.seq)).toEqual([3]);
    expect(filterActivity(all, { ...NO_FILTER, changesOnly: true }).map((e) => e.seq)).toEqual([1]);
  });

  it("describes calls in words", () => {
    expect(toolLabel("diagram_build")).toBe("diagram build");
    expect(formatDuration(850)).toBe("850 ms");
    expect(formatDuration(1234)).toBe("1.2 s");
    expect(formatDuration(42_000)).toBe("42 s");
    expect(formatDuration(125_000)).toBe("2 min 5 s");
    expect(argumentsLabel("{}")).toBe("");
    expect(argumentsLabel('{"a":1}')).toBe('{"a":1}');
    expect(changeSummary(entry(1))).toBe("");
    expect(changeSummary(entry(1, { elements: ["a", "b"], connectors: ["c"] }))).toBe(
      "Changed 2 elements, 1 connector",
    );
  });
});

describe("clients (FR-MCP-014)", () => {
  it("lists the six clients the server connects, in the Rust order", () => {
    expect(CLIENTS.map((c) => c.id)).toEqual([
      "claude-code",
      "claude-desktop",
      "cursor",
      "vscode",
      "codex",
      "gemini",
    ]);
    expect(CLIENTS.find((c) => c.id === "claude-desktop")?.project).toBeNull();
  });
});
