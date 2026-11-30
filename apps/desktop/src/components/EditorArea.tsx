// The editor area (FR-UI-1398 to FR-UI-1400): a tab per open diagram, the
// diagram view of the active tab, and the start page when nothing is open.

import {
  type KeyboardEvent,
  type MouseEvent,
  type ReactNode,
  useCallback,
  useEffect,
  useRef,
  useState,
} from "react";
import type { DiagramSummary } from "../bindings/diagram";
import { DiagramCanvas } from "../canvas/DiagramCanvas";
import { DiagramPreview } from "../canvas/DiagramPreview";
import type { CanvasEditor } from "../canvas/editor";
import { openRequested } from "../canvas/perf";
import { useLoadedDiagram } from "../canvas/useLoadedDiagram";
import type { Viewport } from "../canvas/viewport";
import type { DiagramControls } from "../shell/commands";
import { kindLabel } from "../shell/labels";
import { type EditorTab, tabKey, type WorkspaceState } from "../shell/workspace";
import { ContextMenu, type MenuEntry } from "./ContextMenu";
import { CloseIcon, DiagramIcon } from "./icons";
import { Keys } from "./Keys";
import { LogoMark } from "./LogoMark";
import type { SampleList } from "./SidePanel";

interface Props {
  workspace: WorkspaceState;
  samples: SampleList;
  paletteKeys: string[] | undefined;
  /** Model revision of the open project. */
  revision: number;
  /** Location shown in tab tooltips, for example the project file name. */
  projectName: string | null;
  /** The editing services of the active tab, when it shows a project diagram. */
  editor: CanvasEditor | null;
  /** The start page's project section. */
  projectStart: ReactNode;
  onActivate: (key: string) => void;
  onClose: (key: string) => void;
  /** Moves a tab to a position. */
  onMove: (key: string, to: number) => void;
  /** Pins or unpins a tab. */
  onPin: (key: string, pinned: boolean) => void;
  /** Closes every unpinned tab but `key` (all of them when `null`). */
  onCloseOthers: (key: string | null) => void;
  onOpen: (diagram: DiagramSummary) => void;
  onViewChange: (key: string, view: Viewport) => void;
  onControls: (controls: DiagramControls | null) => void;
  /** Reports the type and owner of the active project diagram once drawn. */
  onShown: (
    key: string,
    shown: { diagramType: string | null; owner: string | null; editable: boolean },
  ) => void;
}

function TabStrip({
  workspace,
  projectName,
  onActivate,
  onClose,
  onMove,
  onPin,
  onCloseOthers,
}: Pick<
  Props,
  "workspace" | "projectName" | "onActivate" | "onClose" | "onMove" | "onPin" | "onCloseOthers"
>) {
  const strip = useRef<HTMLDivElement>(null);
  const [menu, setMenu] = useState<{ x: number; y: number; entries: MenuEntry[] } | null>(null);
  const drag = useRef<{ key: string; x: number; moved: boolean } | null>(null);

  // The active tab is always scrolled into view.
  useEffect(() => {
    const tab = [...(strip.current?.querySelectorAll<HTMLElement>("[data-tab]") ?? [])].find(
      (t) => t.dataset["tab"] === workspace.active,
    );
    tab?.scrollIntoView?.({ block: "nearest", inline: "nearest" });
  }, [workspace.active]);

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const index = workspace.tabs.findIndex((t) => t.key === workspace.active);
    const active = workspace.tabs[index];
    if (active !== undefined && event.ctrlKey && event.shiftKey) {
      // Ctrl+Shift+Left and Right move the active tab.
      const to = { ArrowRight: index + 1, ArrowLeft: index - 1 }[event.key];
      if (to !== undefined) {
        event.preventDefault();
        onMove(active.key, to);
        return;
      }
    }
    const target = {
      ArrowRight: index + 1,
      ArrowLeft: index - 1,
      Home: 0,
      End: workspace.tabs.length - 1,
    }[event.key];
    const tab =
      target === undefined
        ? undefined
        : workspace.tabs[(target + workspace.tabs.length) % workspace.tabs.length];
    if (tab !== undefined) {
      event.preventDefault();
      onActivate(tab.key);
      event.currentTarget.querySelector<HTMLElement>(`[data-tab="${tab.key}"]`)?.focus();
    }
  };

  /** The tab position under a client x, for dropping a dragged tab. */
  const slotAt = (clientX: number): number => {
    const tabs = [...(strip.current?.querySelectorAll<HTMLElement>(".tab") ?? [])];
    const index = tabs.findIndex((t) => {
      const r = t.getBoundingClientRect();
      return clientX < r.left + r.width / 2;
    });
    return index < 0 ? tabs.length - 1 : index;
  };

  const tabMenu = (key: string, pinned: boolean, x: number, y: number) =>
    setMenu({
      x,
      y,
      entries: [
        {
          kind: "item",
          label: pinned ? "Unpin Tab" : "Pin Tab",
          keys: [],
          run: () => onPin(key, !pinned),
        },
        { kind: "divider" },
        { kind: "item", label: "Close", keys: [], run: () => onClose(key) },
        { kind: "item", label: "Close Other Tabs", keys: [], run: () => onCloseOthers(key) },
        { kind: "item", label: "Close All Tabs", keys: [], run: () => onCloseOthers(null) },
      ],
    });

  return (
    <div className="tabs-bar">
      <div
        ref={strip}
        className="tabs"
        role="tablist"
        aria-label="Open diagrams"
        onKeyDown={onKeyDown}
      >
        {workspace.tabs.map((tab) => {
          const active = tab.key === workspace.active;
          const onAuxClick = (event: MouseEvent) => {
            if (event.button === 1 && !tab.pinned) {
              event.preventDefault();
              onClose(tab.key);
            }
          };
          const where = tab.diagram.source === "sample" ? "Samples" : (projectName ?? "Project");
          return (
            <div
              key={tab.key}
              className={`tab${active ? " tab--active" : ""}${tab.pinned ? " tab--pinned" : ""}`}
              onAuxClick={onAuxClick}
            >
              <button
                type="button"
                role="tab"
                id={`tab-${tab.key}`}
                data-tab={tab.key}
                aria-selected={active}
                aria-controls="editor-panel"
                tabIndex={active ? 0 : -1}
                className="tab__label"
                title={`${where} / ${tab.title}${tab.pinned ? " (pinned)" : ""}`}
                onContextMenu={(event) => {
                  event.preventDefault();
                  tabMenu(tab.key, tab.pinned, event.clientX, event.clientY);
                }}
                onClick={() => {
                  if (drag.current?.moved !== true) {
                    onActivate(tab.key);
                  }
                }}
                onPointerDown={(event) => {
                  if (event.button === 0) {
                    event.currentTarget.setPointerCapture(event.pointerId);
                    drag.current = { key: tab.key, x: event.clientX, moved: false };
                  }
                }}
                onPointerMove={(event) => {
                  const d = drag.current;
                  if (d === null || d.key !== tab.key) {
                    return;
                  }
                  if (!d.moved && Math.abs(event.clientX - d.x) < 6) {
                    return;
                  }
                  d.moved = true;
                  onMove(tab.key, slotAt(event.clientX));
                }}
                onPointerUp={() => {
                  window.setTimeout(() => {
                    drag.current = null;
                  });
                }}
              >
                <DiagramIcon />
                <span className="tab__title">{tab.title}</span>
              </button>
              {tab.pinned ? (
                <span className="tab__pin" role="img" aria-label="Pinned">
                  <PinIcon />
                </span>
              ) : (
                <button
                  type="button"
                  className="tab__close"
                  aria-label={`Close ${tab.title}`}
                  title="Close"
                  tabIndex={-1}
                  onClick={() => onClose(tab.key)}
                >
                  <CloseIcon />
                </button>
              )}
            </div>
          );
        })}
      </div>
      <button
        type="button"
        className="tabs-bar__all icon-button"
        aria-label="All open diagrams"
        title="All open diagrams"
        onClick={(event) => {
          const r = event.currentTarget.getBoundingClientRect();
          setMenu({
            x: r.left,
            y: r.bottom,
            entries: workspace.tabs.map((t) => ({
              kind: "item",
              label: `${t.pinned ? "Pinned: " : ""}${t.title}`,
              keys: [],
              run: () => onActivate(t.key),
            })),
          });
        }}
      >
        <ChevronDownIcon />
      </button>
      {menu !== null ? (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          entries={menu.entries}
          label="Tab"
          onClose={() => setMenu(null)}
        />
      ) : null}
    </div>
  );
}

function PinIcon() {
  return (
    <svg className="icon" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <path
        d="M6 2h4l-.6 4 2.6 2.4V10H8.6L8 14l-.6-4H4V8.4L6.6 6 6 2z"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.2"
        strokeLinejoin="round"
      />
    </svg>
  );
}

function ChevronDownIcon() {
  return (
    <svg className="icon" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <path d="M4 6l4 4 4-4" fill="none" stroke="currentColor" strokeWidth="1.4" />
    </svg>
  );
}
function DiagramEditor({
  tab,
  revision,
  editor,
  onViewChange,
  onControls,
  onShown,
  onClose,
}: {
  tab: EditorTab;
  revision: number;
  editor: CanvasEditor | null;
  onViewChange: (key: string, view: Viewport) => void;
  onControls: (controls: DiagramControls | null) => void;
  onShown: Props["onShown"];
  onClose: (key: string) => void;
}) {
  const project = tab.diagram.source === "project";
  // biome-ignore lint/correctness/useExhaustiveDependencies: a tab that shows another diagram starts an open.
  useEffect(() => openRequested(), [tab.key]);
  const { result, retry } = useLoadedDiagram(tab, project ? revision : 0);
  const key = tab.key;
  const onView = useCallback((view: Viewport) => onViewChange(key, view), [key, onViewChange]);
  const view = result.state === "ready" ? result.diagram.view : null;
  useEffect(() => {
    if (view !== null) {
      onShown(key, { diagramType: view.diagramType, owner: view.owner, editable: view.editable });
    }
  }, [key, view, onShown]);
  // A diagram deleted from the model closes its tab.
  const missing = result.state === "failed" && result.missing && project;
  useEffect(() => {
    if (missing) {
      onClose(key);
    }
  }, [missing, key, onClose]);
  if (result.state === "failed") {
    return (
      <div className="editor-message" role="alert">
        <p className="editor-message__title">This diagram cannot be shown</p>
        <p className="editor-message__text">{result.message}</p>
        <button type="button" className="button" onClick={retry}>
          Try again
        </button>
      </div>
    );
  }
  if (result.state === "loading") {
    return (
      <div className="editor-loading" role="status" aria-busy="true">
        <span className="visually-hidden">Drawing {tab.title}</span>
      </div>
    );
  }
  return (
    <DiagramCanvas
      diagram={result.diagram}
      label={`${tab.title}, ${kindLabel(tab.kind)}`}
      initialView={tab.view}
      onViewChange={onView}
      onControls={onControls}
      editor={project ? editor : null}
    />
  );
}

function SampleCard({ diagram, onOpen }: { diagram: DiagramSummary; onOpen: () => void }) {
  const { result } = useLoadedDiagram({ diagram: diagram.reference, profile: null });
  return (
    <li>
      <button type="button" className="sample-card" onClick={onOpen}>
        <span className="sample-card__paper">
          {result.state === "ready" ? <DiagramPreview diagram={result.diagram.canvas} /> : null}
        </span>
        <span className="sample-card__name">{diagram.name}</span>
        <span className="sample-card__meta">{kindLabel(diagram.kind)}</span>
      </button>
    </li>
  );
}

function StartPage({
  samples,
  paletteKeys,
  projectStart,
  onOpen,
}: Pick<Props, "samples" | "paletteKeys" | "projectStart" | "onOpen">) {
  return (
    <div className="start">
      <div className="start__intro">
        <LogoMark size={56} />
        <h1 className="start__title">Open Architect</h1>
        <p className="start__lead">
          Open source UML modelling, with diagrams that look exactly as Enterprise Architect draws
          them.
        </p>
        <p className="start__hint">
          Create or open a project, open a sample diagram, or press{" "}
          {paletteKeys ? <Keys chords={paletteKeys} /> : "the command palette key"} to search every
          command.
        </p>
      </div>
      {projectStart}
      <section className="start__samples" aria-labelledby="start-samples">
        <h2 id="start-samples" className="start__heading">
          Sample diagrams
        </h2>
        {samples.state === "ready" ? (
          <ul className="sample-grid">
            {samples.diagrams.map((diagram) => (
              <SampleCard
                key={tabKey(diagram.reference)}
                diagram={diagram}
                onOpen={() => onOpen(diagram)}
              />
            ))}
          </ul>
        ) : samples.state === "failed" ? (
          <p className="panel__note panel__note--error" role="alert">
            {samples.message}
          </p>
        ) : null}
      </section>
    </div>
  );
}

export function EditorArea(props: Props) {
  const { workspace } = props;
  const active = workspace.tabs.find((t) => t.key === workspace.active) ?? null;
  return (
    <main className="editor" data-region="editor" tabIndex={-1}>
      {active === null ? (
        <StartPage
          samples={props.samples}
          paletteKeys={props.paletteKeys}
          projectStart={props.projectStart}
          onOpen={props.onOpen}
        />
      ) : (
        <>
          <TabStrip
            workspace={workspace}
            projectName={props.projectName}
            onActivate={props.onActivate}
            onClose={props.onClose}
            onMove={props.onMove}
            onPin={props.onPin}
            onCloseOthers={props.onCloseOthers}
          />
          <div
            id="editor-panel"
            className="editor__panel"
            role="tabpanel"
            aria-labelledby={`tab-${active.key}`}
          >
            <DiagramEditor
              key={active.key}
              tab={active}
              revision={props.revision}
              editor={props.editor}
              onViewChange={props.onViewChange}
              onControls={props.onControls}
              onShown={props.onShown}
              onClose={props.onClose}
            />
          </div>
        </>
      )}
    </main>
  );
}
