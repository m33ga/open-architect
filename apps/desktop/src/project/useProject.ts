// The open project of the window as React state: what is open, the undo
// history, the model revision renderings follow, and the actions that
// open, create and close projects and run edits (FR-UI-001 to FR-UI-014).
// The model itself lives in the Rust session; this hook only mirrors the
// change notifications it sends.

import { useCallback, useEffect, useReducer, useRef, useState } from "react";
import type { EditOp, EditResult } from "../bindings/edit";
import type { BrowserChange, History, ProjectInfo } from "../bindings/project";
import { errorMessage, onFileDropped, onProjectChanged, projectApi } from "../bridge";
import { forgetProjectDiagrams } from "../canvas/diagramCache";
import { commandSent, commandStage } from "../canvas/perf";
import { loadRecent, recentReducer, saveRecent } from "../shell/recent";
import type { KeyValueStore } from "../shell/storage";

const EMPTY_HISTORY: History = { undo: [], redo: [] };

export interface ProjectState {
  info: ProjectInfo | null;
  history: History;
  /** Model revision: renderings of an older one are stale. */
  revision: number;
  /** Increases whenever packages, elements, features or diagrams changed. */
  structure: number;
  /**
   * The Browser items the last structural change touched, with the nodes
   * they are listed under; `null` when every loaded level must be read.
   */
  browser: BrowserChange[] | null;
  /** A project is being opened or created. */
  busy: boolean;
}

/** The project hook; `say` shows a status message, `fail` an error. */
export function useProject(
  store: KeyValueStore | null,
  say: (message: string) => void,
  fail: (message: string) => void,
) {
  const [state, setState] = useState<ProjectState>({
    info: null,
    history: EMPTY_HISTORY,
    revision: 0,
    structure: 0,
    browser: null,
    busy: false,
  });
  const [recent, recentDo] = useReducer(recentReducer, store, loadRecent);
  useEffect(() => saveRecent(store, recent), [store, recent]);

  // Change notifications of the session (FR-DGM-047: history in the menu).
  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let live = true;
    onProjectChanged((event) => {
      commandStage("changed");
      setState((s) => ({
        ...s,
        history: event.history,
        revision: Math.max(s.revision, event.revision),
        structure: event.structure ? s.structure + 1 : s.structure,
        browser: event.structure ? event.browser : s.browser,
      }));
    }).then((u) => {
      if (live) {
        unlisten = u;
      } else {
        u();
      }
    });
    return () => {
      live = false;
      unlisten?.();
    };
  }, []);

  const opened = useCallback(
    (info: ProjectInfo, what: string) => {
      forgetProjectDiagrams();
      setState((s) => ({
        info,
        history: EMPTY_HISTORY,
        revision: s.revision + 1,
        structure: s.structure + 1,
        browser: null,
        busy: false,
      }));
      recentDo({ type: "opened", path: info.path, name: info.name, at: new Date().toISOString() });
      say(`${what} ${info.fileName}${info.readOnly ? " read only" : ""}.`);
    },
    [say],
  );

  const open = useCallback(
    async (path: string, readOnly = false) => {
      setState((s) => ({ ...s, busy: true }));
      try {
        opened(await projectApi.open(path, readOnly), "Opened");
        return true;
      } catch (e) {
        setState((s) => ({ ...s, busy: false }));
        fail(errorMessage(e));
        return false;
      }
    },
    [opened, fail],
  );

  const create = useCallback(
    async (path: string) => {
      setState((s) => ({ ...s, busy: true }));
      try {
        opened(await projectApi.create(path), "Created");
        return true;
      } catch (e) {
        setState((s) => ({ ...s, busy: false }));
        fail(errorMessage(e));
        return false;
      }
    },
    [opened, fail],
  );

  const pickAndOpen = useCallback(
    async (readOnly: boolean) => {
      const path = await projectApi.pick(false);
      if (path !== null) {
        await open(path, readOnly);
      }
    },
    [open],
  );

  const pickAndCreate = useCallback(async () => {
    const path = await projectApi.pick(true);
    if (path !== null) {
      await create(path);
    }
  }, [create]);

  const close = useCallback(async () => {
    try {
      await projectApi.close();
    } catch (e) {
      fail(errorMessage(e));
    }
    forgetProjectDiagrams();
    setState((s) => ({ ...s, info: null, history: EMPTY_HISTORY, revision: s.revision + 1 }));
  }, [fail]);

  const run = useCallback(
    async (op: EditOp): Promise<EditResult | null> => {
      commandSent(op.op);
      try {
        return await projectApi.edit(op);
      } catch (e) {
        fail(errorMessage(e));
        return null;
      }
    },
    [fail],
  );

  const undoRedo = useCallback(
    async (redo: boolean) => {
      commandSent(redo ? "redo" : "undo");
      try {
        const step = redo ? await projectApi.redo() : await projectApi.undo();
        say(
          step === null
            ? `Nothing to ${redo ? "redo" : "undo"}.`
            : `${redo ? "Redid" : "Undid"} ${step}.`,
        );
      } catch (e) {
        fail(errorMessage(e));
      }
    },
    [say, fail],
  );

  // A project named on the command line, and one already open in this
  // window (after a reload of the user interface).
  const started = useRef(false);
  useEffect(() => {
    if (started.current) {
      return;
    }
    started.current = true;
    (async () => {
      try {
        const current = await projectApi.current();
        if (current !== null) {
          setState((s) => ({
            ...s,
            info: current,
            revision: s.revision + 1,
            structure: s.structure + 1,
            browser: null,
          }));
          const history = await projectApi.history();
          setState((s) => ({ ...s, history }));
          return;
        }
        const startup = await projectApi.startup();
        if (startup !== null) {
          await open(startup);
        }
      } catch {
        // Without the Rust side (unit tests), there is no project.
      }
    })();
  }, [open]);

  // A project file dropped on the window opens (drag and drop).
  useEffect(() => {
    let unlisten: (() => void) | null = null;
    let live = true;
    onFileDropped((path) => {
      if (/\.(qea|qeax)$/i.test(path)) {
        open(path);
      } else {
        fail(`${path} is not a project file. Drop a file ending in .qea or .qeax.`);
      }
    })
      .then((u) => {
        if (live) {
          unlisten = u;
        } else {
          u();
        }
      })
      .catch(() => {});
    return () => {
      live = false;
      unlisten?.();
    };
  }, [open, fail]);

  return {
    state,
    recent,
    recentDo,
    open,
    create,
    pickAndOpen,
    pickAndCreate,
    close,
    run,
    undo: () => undoRedo(false),
    redo: () => undoRedo(true),
  };
}
