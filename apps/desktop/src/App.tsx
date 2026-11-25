import { useCallback, useEffect, useMemo, useReducer, useRef, useState } from "react";
import type { DiagramSummary, VisualProfile } from "./bindings/diagram";
import { diagramErrorMessage, listDiagrams } from "./bridge";
import type { Viewport } from "./canvas/viewport";
import { KEYMAPS, KeybindingResolver } from "./commands/keymaps";
import { chordFromEvent, formatBinding } from "./commands/keys";
import { CommandRegistry } from "./commands/registry";
import { ActivityBar } from "./components/ActivityBar";
import { CommandPalette } from "./components/CommandPalette";
import { EditorArea } from "./components/EditorArea";
import { Inspector } from "./components/Inspector";
import { MenuBar } from "./components/MenuBar";
import { ShortcutsDialog } from "./components/ShortcutsDialog";
import { type SampleList, SidePanel } from "./components/SidePanel";
import { Splitter } from "./components/Splitter";
import { StatusBar } from "./components/StatusBar";
import { TitleBar } from "./components/TitleBar";
import {
  type DiagramControls,
  diagramCommands,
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
import { loadWorkspace, saveWorkspace, tabKey, workspaceReducer } from "./shell/workspace";

/** How long a status message stays, in milliseconds. */
const MESSAGE_TIME = 3000;
/** Two Escape presses within this time leave Zen mode (FR-UI-1351). */
const DOUBLE_ESCAPE_TIME = 800;
/** Zoom and pan are saved this long after they stop changing. */
const VIEW_SAVE_DELAY = 250;
const RECENT_KEY = "oa.palette.recent.v1";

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
    !["button", "checkbox", "radio", "range", "submit"].includes(element.type)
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
  const [message, setMessage] = useState<string | null>(null);
  const [recent, setRecent] = useState<string[]>(() =>
    readJson(store, RECENT_KEY, parseRecent, []),
  );
  const theme = effectiveTheme(preferences.theme, useSystemDark());

  useEffect(() => saveLayout(store, layout), [layout]);
  useEffect(() => saveWorkspace(store, workspace), [workspace]);
  useEffect(() => savePreferences(store, preferences), [preferences]);
  useEffect(() => writeJson(store, RECENT_KEY, recent), [recent]);
  useEffect(() => {
    document.documentElement.dataset["theme"] = theme;
  }, [theme]);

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
    const timer = window.setTimeout(() => setMessage(null), MESSAGE_TIME);
    return () => window.clearTimeout(timer);
  }, [message]);

  const diagrams = useMemo<DiagramSummary[]>(
    () => (samples.state === "ready" ? samples.diagrams : []),
    [samples],
  );
  const registry = useMemo(() => {
    const r = new CommandRegistry<ShellContext>();
    for (const command of [...shellCommands(), ...diagramCommands(diagrams)]) {
      r.register(command);
    }
    return r;
  }, [diagrams]);
  const keymap = KEYMAPS[preferences.keymap];
  const resolver = useMemo(() => new KeybindingResolver(keymap.bindings), [keymap]);
  const keysFor = useCallback((id: string) => resolver.keysFor(id), [resolver]);

  const focusRegion = useCallback((direction: 1 | -1) => {
    const regions = [...document.querySelectorAll<HTMLElement>("[data-region]")];
    const at = regions.findIndex((region) => region.contains(document.activeElement));
    const next = regions[(at + direction + regions.length) % regions.length];
    next?.focus();
  }, []);

  const context: ShellContext = useMemo(
    () => ({
      layout,
      workspace,
      preferences,
      theme,
      diagrams,
      diagram,
      layoutDo,
      workspaceDo,
      setPreferences,
      openPalette: () => setPalette({ query: "" }),
      openShortcuts: () => setShortcuts(true),
      focusRegion,
    }),
    [layout, workspace, preferences, theme, diagrams, diagram, focusRegion],
  );
  const contextRef = useRef(context);
  contextRef.current = context;

  const run = useCallback(
    (id: string) => {
      if (registry.execute(id, contextRef.current)) {
        setRecent((list) => [id, ...list.filter((r) => r !== id)].slice(0, 10));
      }
    },
    [registry],
  );

  // Global keyboard shortcuts of the active keymap.
  const dialogOpen = palette !== null || shortcuts;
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
      const result = resolver.resolve(chord, {
        diagramFocus: active?.closest("[data-diagram-view]") != null,
        inputFocus: isTextInput(active),
      });
      if (result.kind === "none") {
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      if (result.kind === "run") {
        setMessage(null);
        run(result.command);
      } else if (result.kind === "pending") {
        setMessage(`${formatBinding([result.chord])} was pressed. Waiting for the second key.`);
      } else {
        setMessage(`${formatBinding(result.chords.split(" "))} is not a command.`);
      }
    };
    window.addEventListener("keydown", onKeyDown, { capture: true });
    return () => window.removeEventListener("keydown", onKeyDown, { capture: true });
  }, [dialogOpen, resolver, run]);

  // Zoom and pan of the active tab: shown at once, saved when they settle.
  const viewTimers = useRef(new Map<string, number>());
  const activeKey = workspace.active;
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

  const activeTab = workspace.tabs.find((t) => t.key === activeKey) ?? null;
  const activeSummary =
    activeTab === null
      ? null
      : (diagrams.find((d) => tabKey(d.reference) === activeTab.key) ?? null);
  const openDiagram = useCallback(
    (summary: DiagramSummary) =>
      workspaceDo({
        type: "open",
        diagram: summary.reference,
        title: summary.name,
        kind: summary.kind,
      }),
    [],
  );
  const setProfile = (profile: VisualProfile | null) => {
    if (activeKey !== null) {
      workspaceDo({ type: "setProfile", key: activeKey, profile });
    }
  };

  const zen = layout.zen;
  const showSide = layout.side.visible && !zen;
  const showInspector = layout.inspector.visible && !zen;
  const paletteKeys = keysFor("workbench.commandPalette")[0];

  return (
    <div className={`shell${zen ? " shell--zen" : ""}`}>
      {zen ? null : (
        <TitleBar
          menu={
            <MenuBar commands={registry.all()} context={context} keysFor={keysFor} onRun={run} />
          }
          location={activeTab === null ? null : "Samples"}
          title={activeTab?.title ?? null}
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
                onOpen={openDiagram}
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
          onActivate={(key) => workspaceDo({ type: "activate", key })}
          onClose={(key) => workspaceDo({ type: "close", key })}
          onOpen={openDiagram}
          onViewChange={onViewChange}
          onControls={setDiagram}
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
              <Inspector tab={activeTab} summary={activeSummary} onProfile={setProfile} />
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
          message={message}
          zoom={activeTab === null ? null : zoom}
          diagram={diagram}
          keymapLabel={keymap.label}
          onKeymapClick={() => setShortcuts(true)}
        />
      )}
      {palette ? (
        <CommandPalette
          commands={registry.all()}
          context={context}
          recent={recent}
          keysFor={keysFor}
          initialQuery={palette.query}
          onRun={run}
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
    </div>
  );
}
