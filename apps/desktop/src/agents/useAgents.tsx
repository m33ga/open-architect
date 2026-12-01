// What the agent connection needs from the window, in one hook so the
// shell gets only small hooks: the status bar indicator, confirmation of an
// agent's deletions (FR-MCP-101), showing a diagram or items an agent asked
// for or changed (FR-MCP-075), and reporting the selection for the agent's
// `selection_get` (FR-MCP-031).

import { type Dispatch, type ReactNode, useCallback, useEffect, useRef, useState } from "react";
import type { ActivityEntry, AgentsStatus, ConfirmRequest } from "../bindings/agents";
import { projectApi } from "../bridge";
import type { Selection } from "../canvas/editing";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { type EditorTab, tabKey, type WorkspaceAction } from "../shell/workspace";
import {
  agentsApi,
  onActivity,
  onConfirmRequest,
  onOpenDiagram,
  onStatusChange,
  subscribe,
} from "./api";
import { type ConnectionState, connectionState, stateLabel } from "./model";

interface Options {
  /** The active tab when it shows a project diagram. */
  activeProject: EditorTab | null;
  selection: Selection;
  setSelection: (selection: Selection) => void;
  workspaceDo: Dispatch<WorkspaceAction>;
}

export interface AgentsHook {
  /** The connection state for the status bar, `null` while agents are off. */
  indicator: { state: ConnectionState; label: string } | null;
  /** The confirmation dialog of a pending agent request. */
  dialog: ReactNode;
  /** Selects what an activity entry changed, opening its diagram. */
  showItems: (entry: ActivityEntry) => void;
}

interface Pending {
  key: string;
  elements: string[];
  connectors: string[];
}

export function useAgents({
  activeProject,
  selection,
  setSelection,
  workspaceDo,
}: Options): AgentsHook {
  const [status, setStatus] = useState<AgentsStatus | null>(null);
  const [questions, setQuestions] = useState<ConfirmRequest[]>([]);
  const [pending, setPending] = useState<Pending | null>(null);

  useEffect(() => {
    let alive = true;
    const refresh = () => {
      agentsApi.status().then(
        (next) => {
          if (alive) {
            setStatus(next);
          }
        },
        () => {},
      );
    };
    refresh();
    const stop = subscribe([
      onStatusChange(refresh),
      onActivity(refresh),
      onConfirmRequest((request) => setQuestions((all) => [...all, request])),
    ]);
    return () => {
      alive = false;
      stop();
    };
  }, []);

  /** Opens `diagram` (a GUID) and selects items on it once it is shown. */
  const reveal = useCallback(
    (diagram: string | null, elements: string[], connectors: string[]) => {
      const key = diagram === null ? null : tabKey({ source: "project", id: diagram });
      if (diagram === null || key === activeProject?.key) {
        setSelection({ elements, connectors, context: elements.at(-1) ?? null });
        return;
      }
      projectApi.inspect(diagram, null).then(
        (info) => {
          if (info.kind !== "diagram") {
            return;
          }
          workspaceDo({
            type: "open",
            diagram: { source: "project", id: diagram },
            title: info.name,
            kind: info.typeName,
          });
          setPending({ key: key ?? "", elements, connectors });
        },
        () => {},
      );
    },
    [activeProject, setSelection, workspaceDo],
  );

  // A diagram opened for an agent gets its selection once it is active.
  useEffect(() => {
    if (pending !== null && activeProject?.key === pending.key) {
      setSelection({
        elements: pending.elements,
        connectors: pending.connectors,
        context: pending.elements.at(-1) ?? null,
      });
      setPending(null);
    }
  }, [pending, activeProject, setSelection]);

  useEffect(() => {
    return subscribe([
      onOpenDiagram((request) => reveal(request.diagram, request.elements, request.connectors)),
    ]);
  }, [reveal]);

  // The agent's `selection_get` reads what this window reports.
  const diagramId = activeProject?.diagram.id ?? null;
  useEffect(() => {
    agentsApi.selection(diagramId, selection.elements, selection.connectors).catch(() => {});
  }, [diagramId, selection]);

  const showItems = useCallback(
    (entry: ActivityEntry) => {
      const diagram = entry.diagrams[0] ?? null;
      reveal(diagram, entry.elements, entry.connectors);
    },
    [reveal],
  );

  const question = questions[0] ?? null;
  // The dialog closes before it confirms, so a close waits a moment and
  // counts only when no answer came first.
  const answered = useRef(new Set<number>());
  const answer = (allow: boolean) => {
    if (question === null || answered.current.has(question.id)) {
      return;
    }
    answered.current.add(question.id);
    agentsApi.confirm(question.id, allow).catch(() => {});
    setQuestions((all) => all.filter((q) => q.id !== question.id));
  };
  const dialog =
    question === null ? null : (
      <ConfirmDialog
        title={
          question.client === "" ? "An agent wants to delete" : `${question.client} wants to delete`
        }
        message={`${question.message} Cancel keeps everything; an allowed deletion can still be undone.`}
        action="Allow"
        onConfirm={() => answer(true)}
        onClose={() => window.setTimeout(() => answer(false), 0)}
      />
    );

  let indicator: AgentsHook["indicator"] = null;
  if (status?.enabled) {
    const state = connectionState(status, Date.now());
    indicator = { state, label: stateLabel(state) };
  }
  return { indicator, dialog, showItems };
}
