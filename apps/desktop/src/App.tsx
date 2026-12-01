import { useCallback, useEffect, useMemo, useReducer, useRef, useState } from "react";
import { AgentsPanel } from "./agents/AgentsPanel";
import { useAgents } from "./agents/useAgents";
import type { Tool } from "./bindings/canvas";
import type { DiagramSummary, VisualProfile } from "./bindings/diagram";
import type { EditOp } from "./bindings/edit";
import type { TreeItem } from "./bindings/project";
import {
  canvasApi,
  checkForUpdate,
  diagramErrorMessage,
  errorMessage,
  listDiagrams,
  openWindow,
  projectApi,
  setWindowTitle,
  type UpdateCheck,
} from "./bridge";
import { Browser } from "./browser/Browser";
import { EMPTY_SELECTION, isEmpty, prune, type Selection } from "./canvas/editing";
import type { ArmedTool, CanvasEditor } from "./canvas/editor";
import type { Viewport } from "./canvas/viewport";
import { KEYMAPS, KeybindingResolver } from "./commands/keymaps";
import { chordFromEvent, formatBinding } from "./commands/keys";
import { CommandRegistry } from "./commands/registry";
import { AboutDialog } from "./components/AboutDialog";
import { ActivityBar } from "./components/ActivityBar";
import { CommandPalette } from "./components/CommandPalette";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { DropAsDialog } from "./components/DropAsDialog";
import { EditorArea } from "./components/EditorArea";
import { FindInModelDialog } from "./components/FindInModelDialog";
import { Inspector } from "./components/Inspector";
import { MenuBar } from "./components/MenuBar";
import { NewDiagramDialog } from "./components/NewDiagramDialog";
import {
  PasteAsNewDialog,
  type PasteCandidate,
  type PasteChoice,
} from "./components/PasteAsNewDialog";
import { ProjectStart } from "./components/ProjectStart";
import { ShortcutsDialog } from "./components/ShortcutsDialog";
import { type SampleList, SidePanel } from "./components/SidePanel";
import { Splitter } from "./components/Splitter";
import { StatusBar } from "./components/StatusBar";
import { TitleBar } from "./components/TitleBar";
import { Toolbox } from "./components/Toolbox";
import { UpdateDialog } from "./components/UpdateDialog";
import type { InspectTarget } from "./inspector/Inspector";
import { useProject } from "./project/useProject";
import {
  type DiagramControls,
  diagramCommands,
  type EditControls,
  recentCommands,
  type ShellContext,
  shellCommands,
} from "./shell/commands";
import { layoutReducer, loadLayout, saveLayout } from "./shell/layout";
import {
  effectiveTheme,
  loadPreferences,
  type Preferences,
  savePreferences,
} from "./shell/preferences";
import { browserStore, readJson, writeJson } from "./shell/storage";
import {
  loadProjectTabs,
  loadWorkspace,
  saveProjectTabs,
  saveWorkspace,
  tabKey,
  workspaceReducer,
} from "./shell/workspace";

/** How long a status message stays, in milliseconds. */
const MESSAGE_TIME = 4000;
/** An error stays longer, so it can be read. */
const ERROR_TIME = 9000;
/** Two Escape presses within this time leave Zen mode (FR-UI-1351). */
const DOUBLE_ESCAPE_TIME = 800;
/** Zoom and pan are saved this long after they stop changing. */
const VIEW_SAVE_DELAY = 250;
const RECENT_KEY = "oa.palette.recent.v1";
/** Commands that a text field handles itself while it has focus. */
const TEXT_COMMANDS = new Set([
  "edit.undo",
  "edit.redo",
  "edit.selectAll",
  "edit.removeFromDiagram",
  "edit.deleteFromModel",
  "edit.copy",
  "edit.cut",
  "edit.paste",
  "edit.pasteAsNew",
]);

const store = browserStore();

function parseRecent(value: unknown): string[] | null {
  return Array.isArray(value) ? value.filter((v): v is string => typeof v === "string") : null;
}

/** Whether keyboard focus is in a field that takes typed text. */
function isTextInput(element: Element | null): boolean {
  if (!(element instanceof HTMLElement)) {
    return false;
  }
  if (element.isContentEditable || element instanceof HTMLTextAreaElement) {
    return true;
  }
  return (
    element instanceof HTMLInputElement &&
    !["button", "checkbox", "radio", "range", "submit", "color"].includes(element.type)
  );
}

/** Follows the operating system's dark mode setting (FR-UI-1490). */
function useSystemDark(): boolean {
  const query = "(prefers-color-scheme: dark)";
  const [dark, setDark] = useState(() => window.matchMedia?.(query).matches ?? false);
  useEffect(() => {
    const media = window.matchMedia?.(query);
    if (media === undefined) {
      return;
    }
    const update = () => setDark(media.matches);
    media.addEventListener("change", update);
    return () => media.removeEventListener("change", update);
  }, []);
  return dark;
}

/** What the window knows about a project diagram once it is drawn. */
interface Shown {
  diagramType: string | null;
  owner: string | null;
  editable: boolean;
}

/**
 * Elements copied or cut from a diagram, with their positions there
 * (FR-DGM-389, FR-DGM-390). It names model items only; the model stays in
 * the session.
 */
interface Clip {
  diagram: string;
  items: { element: string; x: number; y: number }[];
  cut: boolean;
}

/** A pending confirmation of a destructive action. */
interface Confirmation {
  title: string;
  message: string;
  items: string[];
  action: string;
  run: () => void;
}

/** The application shell. */
export function App() {
  const [layout, layoutDo] = useReducer(layoutReducer, store, loadLayout);
  const [workspace, workspaceDo] = useReducer(workspaceReducer, store, loadWorkspace);
  const [preferences, setPreferences] = useState<Preferences>(() => loadPreferences(store));
  const [samples, setSamples] = useState<SampleList>({ state: "loading" });
  const [diagram, setDiagram] = useState<DiagramControls | null>(null);
  const [zoom, setZoom] = useState<number | null>(null);
  const [palette, setPalette] = useState<{ query: string } | null>(null);
  const [shortcuts, setShortcuts] = useState(false);
  const [about, setAbout] = useState(false);
  // `null`: closed; `undefined`: open and checking; a result: found at start.
  const [updates, setUpdates] = useState<UpdateCheck | undefined | null>(null);
  const [message, setMessage] = useState<{ text: string; error: boolean } | null>(null);
  const [recent, setRecent] = useState<string[]>(() =>
    readJson(store, RECENT_KEY, parseRecent, []),
  );
  const [selections, setSelections] = useState<Record<string, Selection>>({});
  const [shown, setShown] = useState<Record<string, Shown>>({});
  const [armed, setArmed] = useState<ArmedTool | null>(null);
  const [inspect, setInspect] = useState<InspectTarget | null>(null);
  const [reveal, setReveal] = useState<{ item: string; seq: number } | null>(null);
  const [confirm, setConfirm] = useState<Confirmation | null>(null);
  const [newDiagram, setNewDiagram] = useState<{ owner: string; name: string } | null>(null);
  const [clipboard, setClipboard] = useState<Clip | null>(null);
  const [findInModel, setFindInModel] = useState(false);
  /** A Browser element dropped with Ctrl held, waiting for how to drop it. */
  const [dropAs, setDropAs] = useState<{ item: TreeItem; x: number; y: number } | null>(null);
  const [pasteDialog, setPasteDialog] = useState<{
    candidates: PasteCandidate[];
    paste: (choice: PasteChoice) => void;
  } | null>(null);
  const browserItem = useRef<TreeItem | null>(null);
  const theme = effectiveTheme(preferences.theme, useSystemDark());

  const say = useCallback((text: string) => setMessage({ text, error: false }), []);
  const fail = useCallback((text: string) => setMessage({ text, error: true }), []);
  const project = useProject(store, say, fail);
  const info = project.state.info;

  useEffect(() => saveLayout(store, layout), [layout]);
  useEffect(() => saveWorkspace(store, workspace), [workspace]);
  useEffect(() => savePreferences(store, preferences), [preferences]);

  // Check for Updates at Start (NFR-125): only when the user switched it on,
  // once per start, in the first window; only a new version interrupts.
  const checkAtStart = useRef(preferences.checkForUpdatesAtStart);
  useEffect(() => {
    if (!checkAtStart.current) {
      return;
    }
    let live = true;
    import("@tauri-apps/api/window")
      .then(({ getCurrentWindow }) =>
        getCurrentWindow().label === "main" ? checkForUpdate() : null,
      )
      .then(
        (result) => {
          if (live && result?.state === "available") {
            setUpdates(result);
          }
        },
        () => undefined,
      );
    return () => {
      live = false;
    };
  }, []);
  useEffect(() => writeJson(store, RECENT_KEY, recent), [recent]);
  useEffect(() => {
    document.documentElement.dataset["theme"] = theme;
  }, [theme]);

  // The project's tabs are remembered per project (FR-UI-1411).
  const projectPath = info?.path ?? null;
  const restoredFor = useRef<string | null>(null);
  useEffect(() => {
    if (projectPath === null) {
      if (restoredFor.current !== null) {
        // A closed project leaves the Browser with its project actions.
        layoutDo({ type: "showView", view: "browser" });
      }
      if (restoredFor.current !== null || !project.state.busy) {
        workspaceDo({ type: "closeSource", source: "project" });
      }
      restoredFor.current = null;
      return;
    }
    if (restoredFor.current !== projectPath) {
      restoredFor.current = projectPath;
      workspaceDo({ type: "closeSource", source: "project" });
      const saved = loadProjectTabs(store, projectPath);
      workspaceDo({ type: "restore", tabs: saved.tabs, active: saved.active });
      setSelections({});
      setInspect(null);
      browserItem.current = null;
      layoutDo({ type: "showView", view: "browser" });
    }
  }, [projectPath, project.state.busy]);
  useEffect(() => {
    if (projectPath !== null && restoredFor.current === projectPath) {
      saveProjectTabs(store, projectPath, workspace);
    }
  }, [projectPath, workspace]);

  // The window title names the open project.
  useEffect(() => {
    const title =
      info === null ? "Open Architect" : `${info.name} - ${info.fileName} - Open Architect`;
    document.title = title;
    setWindowTitle(title).catch(() => {});
  }, [info]);

  useEffect(() => {
    let live = true;
    listDiagrams().then(
      (diagrams) => live && setSamples({ state: "ready", diagrams }),
      (error: unknown) =>
        live && setSamples({ state: "failed", message: diagramErrorMessage(error) }),
    );
    return () => {
      live = false;
    };
  }, []);

  // A status message disappears after a while.
  useEffect(() => {
    if (message === null) {
      return;
    }
    const timer = window.setTimeout(
      () => setMessage(null),
      message.error ? ERROR_TIME : MESSAGE_TIME,
    );
    return () => window.clearTimeout(timer);
  }, [message]);

  const diagrams = useMemo<DiagramSummary[]>(
    () => (samples.state === "ready" ? samples.diagrams : []),
    [samples],
  );
  const registry = useMemo(() => {
    const r = new CommandRegistry<ShellContext>();
    for (const command of [
      ...shellCommands(),
      ...diagramCommands(diagrams),
      ...recentCommands(project.recent),
    ]) {
      r.register(command);
    }
    return r;
  }, [diagrams, project.recent]);
  const keymap = KEYMAPS[preferences.keymap];
  const resolver = useMemo(() => new KeybindingResolver(keymap.bindings), [keymap]);
  const keysFor = useCallback((id: string) => resolver.keysFor(id), [resolver]);

  const focusRegion = useCallback((direction: 1 | -1) => {
    const regions = [...document.querySelectorAll<HTMLElement>("[data-region]")];
    const at = regions.findIndex((region) => region.contains(document.activeElement));
    const next = regions[(at + direction + regions.length) % regions.length];
    next?.focus();
  }, []);

  // ---- The active tab ----------------------------------------------------

  const activeKey = workspace.active;
  const activeTab = workspace.tabs.find((t) => t.key === activeKey) ?? null;
  const activeProject = activeTab?.diagram.source === "project" ? activeTab : null;
  const activeShown = activeProject === null ? null : (shown[activeProject.key] ?? null);
  const selection =
    activeProject === null ? EMPTY_SELECTION : (selections[activeProject.key] ?? EMPTY_SELECTION);
  const readOnly = info?.readOnly ?? true;

  const run = project.run;

  const setSelection = useCallback(
    (next: Selection) => {
      if (activeProject === null) {
        return;
      }
      setSelections((all) => ({ ...all, [activeProject.key]: next }));
      // The Inspector follows the diagram selection (FR-UI-1415); several
      // elements show their shared properties.
      const one =
        next.elements.length + next.connectors.length === 1
          ? (next.elements[0] ?? next.connectors[0] ?? null)
          : null;
      setInspect({
        item: one ?? activeProject.diagram.id,
        diagram: activeProject.diagram.id,
        ...(next.elements.length > 1 ? { elements: next.elements } : {}),
      });
    },
    [activeProject],
  );

  // The agent connection: status bar, confirmations, live mode (FR-MCP-104).
  const agents = useAgents({ activeProject, selection, setSelection, workspaceDo });

  // A selection keeps only items that still exist after a change.
  const revision = project.state.revision;
  // biome-ignore lint/correctness/useExhaustiveDependencies: runs once per model revision, with the selection of that moment.
  useEffect(() => {
    if (activeProject === null || revision === 0) {
      return;
    }
    const current = selections[activeProject.key];
    if (current === undefined || isEmpty(current)) {
      return;
    }
    canvasApi
      .within(activeProject.diagram.id, null)
      .then((items) => {
        const next = prune(current, new Set(items.elements), new Set(items.connectors));
        if (
          next.elements.length !== current.elements.length ||
          next.connectors.length !== current.connectors.length
        ) {
          setSelections((all) => ({ ...all, [activeProject.key]: next }));
        }
      })
      .catch(() => {});
  }, [revision]);

  const confirmDelete = useCallback(
    async (items: string[]) => {
      if (items.length === 0) {
        return;
      }
      const names = await Promise.all(
        items.map((i) =>
          projectApi
            .inspect(i, null)
            .then((x) => x.name || "(unnamed)")
            .catch(() => i),
        ),
      );
      const n = items.length;
      setConfirm({
        title: "Delete from Model",
        message:
          n === 1
            ? `"${names[0]}" will be deleted from the model and from every diagram, with everything it owns and its connectors.`
            : `${n} items will be deleted from the model and from every diagram, with everything they own and their connectors.`,
        items: n === 1 ? [] : names,
        action: n === 1 ? "Delete" : `Delete ${n} Items`,
        run: () =>
          run({ op: "deleteFromModel", items }).then((r) => {
            if (r !== null) {
              say(
                n === 1
                  ? `Deleted "${names[0]}". Undo restores it.`
                  : `Deleted ${n} items. Undo restores them.`,
              );
            }
          }),
      });
    },
    [run, say],
  );

  // ---- Copy, cut and paste (FR-DGM-389 to FR-DGM-392) -------------------

  const copySelection = useCallback(
    async (cut: boolean) => {
      if (activeProject === null || selection.elements.length === 0) {
        return;
      }
      const diagramId = activeProject.diagram.id;
      try {
        const geometry = await canvasApi.selection(diagramId, selection.elements, 1);
        const items = geometry.elements.map((e) => ({
          element: e.element,
          x: Math.round(e.rect.x),
          y: Math.round(e.rect.y),
        }));
        setClipboard({ diagram: diagramId, items, cut });
        const n = items.length;
        const what = n === 1 ? "1 element" : `${n} elements`;
        say(
          cut
            ? `Cut ${what}. Paste on another diagram to move ${n === 1 ? "it" : "them"} there.`
            : `Copied ${what}.`,
        );
      } catch (e) {
        fail(errorMessage(e));
      }
    },
    [activeProject, selection, say, fail],
  );

  const pasteClip = useCallback(
    async (asNew: boolean, clip: Clip | null, duplicate = false) => {
      if (activeProject === null || clip === null || clip.items.length === 0) {
        say("Copy or cut elements on a diagram first.");
        return;
      }
      const target = activeProject.diagram.id;
      const same = clip.diagram === target;
      if (clip.cut && same) {
        say("The cut elements are already on this diagram.");
        return;
      }
      // An element shows once per diagram, so a paste onto its own
      // diagram creates copies.
      const copies = asNew || same;
      const left = Math.min(...clip.items.map((i) => i.x));
      const top = Math.min(...clip.items.map((i) => i.y));
      const at = duplicate ? null : (diagram?.pointer() ?? null);
      const snap = (v: number) =>
        preferences.snapToGrid ? Math.round(v / preferences.gridSize) * preferences.gridSize : v;
      const [dx, dy] =
        at !== null ? [snap(at[0]) - left, snap(at[1]) - top] : same ? [20, 20] : [0, 0];
      const paste = (names: Map<string, string> | null, includeConnectors: boolean) => {
        const items = clip.items.filter((i) => names === null || names.has(i.element));
        return run({
          op: "paste",
          diagram: target,
          source: clip.diagram,
          elements: items.map((i) => ({
            element: i.element,
            x: Math.round(i.x + dx),
            y: Math.round(i.y + dy),
            name: names?.get(i.element) ?? null,
          })),
          asNew: copies,
          includeConnectors,
          cutFrom: clip.cut ? clip.diagram : null,
        }).then((result) => {
          if (result === null) {
            return;
          }
          if (clip.cut) {
            setClipboard(null);
          }
          const pasted = copies
            ? result.created.filter((c) => c.kind === "element").map((c) => c.guid)
            : items.map((i) => i.element);
          setSelection({ elements: pasted, connectors: [], context: pasted.at(-1) ?? null });
        });
      };
      if (!asNew || duplicate || preferences.hidePasteAsNewDialog) {
        await paste(null, true);
        return;
      }
      const candidates = await Promise.all(
        clip.items.map((i) =>
          projectApi
            .inspect(i.element, null)
            .then((x) => ({
              element: i.element,
              name: x.name,
              typeName: "typeName" in x ? x.typeName : "Package",
            }))
            .catch(() => ({ element: i.element, name: "", typeName: "" })),
        ),
      );
      setPasteDialog({
        candidates,
        paste: (choice) => {
          if (choice.hideDialog) {
            setPreferences({ ...preferences, hidePasteAsNewDialog: true });
          }
          paste(new Map(choice.elements.map((e) => [e.element, e.name])), choice.includeConnectors);
        },
      });
    },
    [activeProject, diagram, preferences, run, say, setSelection],
  );

  const edit: EditControls | null = useMemo(
    () =>
      activeProject === null
        ? null
        : {
            diagram: activeProject.diagram.id,
            editable: activeShown?.editable ?? !readOnly,
            selection,
            setSelection,
            run: (op: EditOp) => {
              run(op);
            },
            confirmDelete,
            locate: (item: string) => {
              layoutDo({ type: "showView", view: "browser" });
              setReveal({ item, seq: Date.now() });
            },
            selectAll: () =>
              canvasApi
                .within(activeProject.diagram.id, null)
                .then((items) =>
                  setSelection({
                    elements: items.elements,
                    connectors: items.connectors,
                    context: items.elements.at(-1) ?? null,
                  }),
                )
                .catch(() => {}),
            copy: (cut: boolean) => {
              copySelection(cut);
            },
            paste: (asNew: boolean) => {
              pasteClip(asNew, clipboard);
            },
            duplicate: () => {
              if (selection.elements.length === 0) {
                return;
              }
              canvasApi
                .selection(activeProject.diagram.id, selection.elements, 1)
                .then((g) =>
                  pasteClip(
                    true,
                    {
                      diagram: activeProject.diagram.id,
                      cut: false,
                      items: g.elements.map((e) => ({
                        element: e.element,
                        x: Math.round(e.rect.x),
                        y: Math.round(e.rect.y),
                      })),
                    },
                    true,
                  ),
                )
                .catch(() => {});
            },
            canPaste: clipboard !== null,
          },
    [
      activeProject,
      activeShown,
      readOnly,
      selection,
      setSelection,
      run,
      confirmDelete,
      copySelection,
      pasteClip,
      clipboard,
    ],
  );

  const openNewDiagram = useCallback(
    async (owner?: string) => {
      const target =
        owner ??
        (browserItem.current &&
        (browserItem.current.kind === "package" || browserItem.current.kind === "element")
          ? browserItem.current.guid
          : (activeShown?.owner ?? null)) ??
        (await projectApi
          .children(null)
          .then((roots) => roots[0]?.guid ?? null)
          .catch(() => null));
      if (target === null) {
        fail("Select a package in the Browser to create a diagram in it.");
        return;
      }
      const name = await projectApi
        .inspect(target, null)
        .then((x) => x.name)
        .catch(() => "Diagram");
      setNewDiagram({ owner: target, name });
    },
    [activeShown, fail],
  );

  const context: ShellContext = useMemo(
    () => ({
      layout,
      workspace,
      preferences,
      theme,
      diagrams,
      diagram,
      project: {
        info,
        history: project.state.history,
        recent: project.recent,
        newProject: () => project.pickAndCreate(),
        openProject: (ro: boolean) => project.pickAndOpen(ro),
        openRecent: (path: string) => project.open(path),
        closeProject: () => project.close(),
        undo: () => project.undo(),
        redo: () => project.redo(),
        newDiagram: () => openNewDiagram(),
      },
      edit,
      layoutDo,
      workspaceDo,
      setPreferences,
      openPalette: () => setPalette({ query: "" }),
      openShortcuts: () => setShortcuts(true),
      openAbout: () => setAbout(true),
      openUpdates: () => setUpdates(undefined),
      openFindInModel: () => setFindInModel(true),
      newWindow: () => {
        openWindow().catch((e: unknown) => fail(errorMessage(e)));
      },
      focusRegion,
    }),
    [
      layout,
      workspace,
      preferences,
      theme,
      diagrams,
      diagram,
      info,
      project,
      edit,
      openNewDiagram,
      focusRegion,
      fail,
    ],
  );
  const contextRef = useRef(context);
  contextRef.current = context;

  const runCommand = useCallback(
    (id: string) => {
      const availability = registry.availability(id, contextRef.current);
      if (availability !== true) {
        say(availability);
        return;
      }
      if (registry.execute(id, contextRef.current)) {
        setRecent((list) => [id, ...list.filter((r) => r !== id)].slice(0, 10));
      }
    },
    [registry, say],
  );

  // Global keyboard shortcuts of the active keymap.
  const dialogOpen =
    palette !== null ||
    shortcuts ||
    about ||
    updates !== null ||
    confirm !== null ||
    newDiagram !== null ||
    pasteDialog !== null;
  const lastEscape = useRef(0);
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.isComposing || dialogOpen) {
        return;
      }
      const chord = chordFromEvent(event);
      if (chord === null) {
        return;
      }
      if (chord === "Escape" && contextRef.current.layout.zen) {
        if (event.timeStamp - lastEscape.current < DOUBLE_ESCAPE_TIME) {
          layoutDo({ type: "exitZen" });
          lastEscape.current = 0;
        } else {
          lastEscape.current = event.timeStamp;
        }
        return;
      }
      const active = document.activeElement;
      const inputFocus = isTextInput(active);
      const result = resolver.resolve(chord, {
        diagramFocus: active?.closest("[data-diagram-view]") != null,
        inputFocus,
      });
      if (result.kind === "none") {
        return;
      }
      if (result.kind === "run" && inputFocus && TEXT_COMMANDS.has(result.command)) {
        // The text field undoes, selects and deletes its own text.
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      if (result.kind === "run") {
        setMessage(null);
        runCommand(result.command);
      } else if (result.kind === "pending") {
        say(`${formatBinding([result.chord])} was pressed. Waiting for the second key.`);
      } else {
        say(`${formatBinding(result.chords.split(" "))} is not a command.`);
      }
    };
    window.addEventListener("keydown", onKeyDown, { capture: true });
    return () => window.removeEventListener("keydown", onKeyDown, { capture: true });
  }, [dialogOpen, resolver, runCommand, say]);

  // Zoom and pan of the active tab: shown at once, saved when they settle.
  const viewTimers = useRef(new Map<string, number>());
  const onViewChange = useCallback(
    (key: string, view: Viewport) => {
      if (key === activeKey) {
        setZoom(view.zoom);
      }
      window.clearTimeout(viewTimers.current.get(key));
      viewTimers.current.set(
        key,
        window.setTimeout(() => workspaceDo({ type: "setView", key, view }), VIEW_SAVE_DELAY),
      );
    },
    [activeKey],
  );

  const activeSummary =
    activeTab === null
      ? null
      : (diagrams.find((d) => tabKey(d.reference) === activeTab.key) ?? null);
  const openSample = useCallback(
    (summary: DiagramSummary) =>
      workspaceDo({
        type: "open",
        diagram: summary.reference,
        title: summary.name,
        kind: summary.kind,
      }),
    [],
  );
  const openProjectDiagram = useCallback((item: TreeItem) => {
    workspaceDo({
      type: "open",
      diagram: { source: "project", id: item.guid },
      title: item.name,
      kind: item.typeName,
    });
  }, []);
  const setProfile = (profile: VisualProfile | null) => {
    if (activeKey !== null) {
      workspaceDo({ type: "setProfile", key: activeKey, profile });
    }
  };
  const onShown = useCallback((key: string, value: Shown) => {
    setShown((all) => {
      const old = all[key];
      return old !== undefined &&
        old.diagramType === value.diagramType &&
        old.owner === value.owner &&
        old.editable === value.editable
        ? all
        : { ...all, [key]: value };
    });
  }, []);
  const closeTab = useCallback((key: string) => workspaceDo({ type: "close", key }), []);

  // The tab title follows a renamed diagram.
  // biome-ignore lint/correctness/useExhaustiveDependencies: runs once per model revision and tab.
  useEffect(() => {
    if (activeProject === null || revision === 0) {
      return;
    }
    projectApi
      .inspect(activeProject.diagram.id, null)
      .then((x) => {
        if (x.kind === "diagram") {
          workspaceDo({ type: "retitle", key: activeProject.key, title: x.name, kind: x.typeName });
        }
      })
      .catch(() => {});
  }, [revision, activeProject?.key]);

  // The armed tool belongs to the diagram type shown.
  const diagramType = activeShown?.diagramType ?? null;
  // biome-ignore lint/correctness/useExhaustiveDependencies: another diagram or diagram type disarms the tool.
  useEffect(() => {
    setArmed(null);
  }, [diagramType, activeKey]);

  // A project diagram shown in the active tab: the Inspector shows its
  // selection, or the diagram itself when nothing is selected.
  const activeDiagramId = activeProject?.diagram.id ?? null;
  // biome-ignore lint/correctness/useExhaustiveDependencies: only a change of tab re-targets the Inspector.
  useEffect(() => {
    if (activeDiagramId === null || activeProject === null) {
      return;
    }
    const s = selections[activeProject.key] ?? EMPTY_SELECTION;
    const one =
      s.elements.length + s.connectors.length === 1
        ? (s.elements[0] ?? s.connectors[0])
        : undefined;
    setInspect({ item: one ?? activeDiagramId, diagram: activeDiagramId });
  }, [activeDiagramId]);

  const dropOnDiagram = (clientX: number, clientY: number) => {
    const target = document.elementFromPoint(clientX, clientY);
    return target?.closest("[data-diagram-view]") != null;
  };

  const canvasEditor: CanvasEditor | null =
    activeProject === null || edit === null
      ? null
      : {
          diagram: activeProject.diagram.id,
          owner: activeShown?.owner ?? "",
          diagramType: activeShown?.diagramType ?? null,
          editable: edit.editable,
          selection,
          setSelection,
          armed,
          arm: (tool: Tool) => {
            setArmed({ tool, sticky: false });
            say(`Drag from one element to another to draw ${tool.label}.`);
          },
          toolUsed: (used: boolean) => {
            if (!used || !armed?.sticky) {
              setArmed(null);
              setMessage(null);
            }
          },
          grid: { snap: preferences.snapToGrid, size: preferences.gridSize },
          run,
          say,
          keysFor,
          showProperties: () => layoutDo({ type: "show", panel: "inspector" }),
          runCommand,
          canPaste: clipboard !== null,
        };

  const zen = layout.zen;
  const showSide = layout.side.visible && !zen;
  const showInspector = layout.inspector.visible && !zen;
  const paletteKeys = keysFor("workbench.commandPalette")[0];
  const projectState =
    info === null
      ? null
      : info.readOnly
        ? "Read only"
        : project.state.history.undo.length > 0
          ? "All changes saved"
          : "Saved";

  return (
    <div className={`shell${zen ? " shell--zen" : ""}`}>
      {zen ? null : (
        <TitleBar
          menu={
            <MenuBar
              commands={registry.all()}
              context={context}
              keysFor={keysFor}
              onRun={runCommand}
            />
          }
          location={
            activeTab === null
              ? (info?.fileName ?? null)
              : activeProject
                ? (info?.fileName ?? null)
                : "Samples"
          }
          title={activeTab?.title ?? (info === null ? null : info.name)}
          paletteKeys={paletteKeys}
          onOpenPalette={() => setPalette({ query: "" })}
        />
      )}
      <div className="workbench">
        {zen ? null : (
          <ActivityBar
            shown={showSide ? layout.side.view : null}
            keysFor={keysFor}
            onSelect={(view) => layoutDo({ type: "activity", view })}
            onSettings={() => setPalette({ query: "Preferences: " })}
          />
        )}
        {showSide ? (
          <>
            <div className="region region--side" style={{ flexBasis: layout.side.width }}>
              <SidePanel
                view={layout.side.view}
                samples={samples}
                activeKey={activeKey}
                onOpen={openSample}
                noProject={
                  <ProjectStart
                    compact
                    busy={project.state.busy}
                    recent={project.recent}
                    onNew={() => project.pickAndCreate()}
                    onOpen={(ro) => project.pickAndOpen(ro)}
                    onOpenRecent={(path) => project.open(path)}
                    onRecent={project.recentDo}
                  />
                }
                browser={
                  info === null ? null : (
                    <Browser
                      project={info.path}
                      structure={project.state.structure}
                      changed={project.state.browser}
                      readOnly={readOnly}
                      activeDiagram={activeKey}
                      reveal={reveal}
                      onOpenDiagram={openProjectDiagram}
                      onSelect={(item) => {
                        browserItem.current = item;
                        if (item !== null) {
                          setInspect({ item: item.guid, diagram: null });
                        }
                      }}
                      onDelete={(items) => confirmDelete(items.map((i) => i.guid))}
                      onNewDiagram={(owner) => openNewDiagram(owner)}
                      onDropOnDiagram={(items, x, y, ask) => {
                        if (!dropOnDiagram(x, y) || diagram === null) {
                          return false;
                        }
                        const one = items[0];
                        if (
                          ask &&
                          one !== undefined &&
                          items.length === 1 &&
                          one.kind === "element"
                        ) {
                          setDropAs({ item: one, x, y });
                          return true;
                        }
                        diagram.dropElements(
                          items.map((i) => i.guid),
                          x,
                          y,
                        );
                        return true;
                      }}
                      run={run}
                      say={say}
                    />
                  )
                }
                agents={
                  <AgentsPanel
                    onShowItems={agents.showItems}
                    say={(text, error) => (error ? fail(text) : say(text))}
                  />
                }
                toolbox={
                  <Toolbox
                    diagramType={diagramType}
                    editable={edit?.editable ?? false}
                    pinned={preferences.pinnedToolboxPages}
                    onPin={(page, pin) =>
                      setPreferences({
                        ...preferences,
                        pinnedToolboxPages: pin
                          ? [...preferences.pinnedToolboxPages.filter((p) => p !== page), page]
                          : preferences.pinnedToolboxPages.filter((p) => p !== page),
                      })
                    }
                    armed={armed}
                    onArm={(next) => {
                      setArmed(next);
                      if (next !== null) {
                        say(
                          next.tool.kind === "element"
                            ? `Click on the diagram to place a ${next.tool.label}.`
                            : `Drag from one element to another to draw ${next.tool.label}.`,
                        );
                      }
                    }}
                    onDrop={(tool: Tool, x: number, y: number) => {
                      if (!dropOnDiagram(x, y) || diagram === null) {
                        return false;
                      }
                      diagram.dropTool(tool, x, y);
                      return true;
                    }}
                  />
                }
              />
            </div>
            <Splitter
              label={layout.side.view === "browser" ? "Resize Browser" : "Resize Toolbox"}
              width={layout.side.width}
              side="start"
              onResize={(width) => layoutDo({ type: "resize", panel: "side", width })}
              onReset={() => layoutDo({ type: "resetSize", panel: "side" })}
            />
          </>
        ) : null}
        <EditorArea
          workspace={workspace}
          samples={samples}
          paletteKeys={paletteKeys}
          revision={revision}
          projectName={info?.fileName ?? null}
          editor={canvasEditor}
          projectStart={
            <ProjectStart
              busy={project.state.busy}
              recent={project.recent}
              onNew={() => project.pickAndCreate()}
              onOpen={(ro) => project.pickAndOpen(ro)}
              onOpenRecent={(path) => project.open(path)}
              onRecent={project.recentDo}
              open={info}
            />
          }
          onActivate={(key) => workspaceDo({ type: "activate", key })}
          onClose={closeTab}
          onMove={(key, to) => workspaceDo({ type: "move", key, to })}
          onPin={(key, pinned) => workspaceDo({ type: "pin", key, pinned })}
          onCloseOthers={(key) => workspaceDo({ type: "closeOthers", key })}
          onOpen={openSample}
          onViewChange={onViewChange}
          onControls={setDiagram}
          onShown={onShown}
        />
        {showInspector ? (
          <>
            <Splitter
              label="Resize Inspector"
              width={layout.inspector.width}
              side="end"
              onResize={(width) => layoutDo({ type: "resize", panel: "inspector", width })}
              onReset={() => layoutDo({ type: "resetSize", panel: "inspector" })}
            />
            <div className="region region--inspector" style={{ flexBasis: layout.inspector.width }}>
              <Inspector
                tab={activeTab}
                summary={activeSummary}
                onProfile={setProfile}
                project={info !== null}
                target={inspect}
                revision={revision}
                readOnly={readOnly}
                run={run}
              />
            </div>
          </>
        ) : null}
        {zen ? (
          <p className="zen-hint" role="status">
            Zen mode. Press Escape twice to bring the panels back.
          </p>
        ) : null}
      </div>
      {zen ? null : (
        <StatusBar
          message={message?.text ?? null}
          error={message?.error ?? false}
          projectState={projectState}
          zoom={activeTab === null ? null : zoom}
          diagram={diagram}
          keymapLabel={keymap.label}
          onKeymapClick={() => setShortcuts(true)}
          agents={
            agents.indicator === null
              ? null
              : { state: agents.indicator.state.kind, label: agents.indicator.label }
          }
          onAgentsClick={() => layoutDo({ type: "showView", view: "agents" })}
        />
      )}
      {palette ? (
        <CommandPalette
          commands={registry.all()}
          context={context}
          recent={recent}
          keysFor={keysFor}
          initialQuery={palette.query}
          onRun={runCommand}
          onClose={() => setPalette(null)}
        />
      ) : null}
      {shortcuts ? (
        <ShortcutsDialog
          keymapLabel={keymap.label}
          commands={registry.all()}
          keysFor={keysFor}
          onClose={() => setShortcuts(false)}
        />
      ) : null}
      {about ? <AboutDialog onClose={() => setAbout(false)} /> : null}
      {updates !== null ? (
        <UpdateDialog
          {...(updates === undefined ? {} : { found: updates })}
          onClose={() => setUpdates(null)}
        />
      ) : null}
      {agents.dialog}
      {confirm !== null ? (
        <ConfirmDialog
          title={confirm.title}
          message={confirm.message}
          items={confirm.items}
          action={confirm.action}
          onConfirm={confirm.run}
          onClose={() => setConfirm(null)}
        />
      ) : null}
      {dropAs !== null ? (
        <DropAsDialog
          name={dropAs.item.name}
          typeName={dropAs.item.typeName}
          sequence={diagramType === "Sequence"}
          onClose={() => setDropAs(null)}
          onDrop={(kind, name) => diagram?.dropAs(dropAs.item.guid, kind, name, dropAs.x, dropAs.y)}
        />
      ) : null}
      {findInModel ? (
        <FindInModelDialog
          onClose={() => setFindInModel(false)}
          onOpenDiagram={(match) =>
            workspaceDo({
              type: "open",
              diagram: { source: "project", id: match.item.guid },
              title: match.item.name,
              kind: match.item.typeName,
            })
          }
          onLocate={(match) => {
            layoutDo({ type: "showView", view: "browser" });
            setReveal({ item: match.item.guid, seq: Date.now() });
            browserItem.current = match.item;
            setInspect({ item: match.item.guid, diagram: null });
          }}
        />
      ) : null}
      {pasteDialog !== null ? (
        <PasteAsNewDialog
          candidates={pasteDialog.candidates}
          onPaste={pasteDialog.paste}
          onClose={() => setPasteDialog(null)}
        />
      ) : null}
      {newDiagram !== null ? (
        <NewDiagramDialog
          ownerName={newDiagram.name}
          onClose={() => setNewDiagram(null)}
          onCreate={(name, diagramType) =>
            run({ op: "createDiagram", owner: newDiagram.owner, diagramType, name }).then((r) => {
              const created = r?.created.find((c) => c.kind === "diagram");
              if (created) {
                // FR-DGM-011: the new diagram opens.
                workspaceDo({
                  type: "open",
                  diagram: { source: "project", id: created.guid },
                  title: created.name,
                  kind: diagramType,
                });
                layoutDo({ type: "showView", view: "toolbox" });
              }
            })
          }
        />
      ) : null}
    </div>
  );
}
