// The editor area (FR-UI-1398 to FR-UI-1400): a tab per open diagram, the
// diagram view of the active tab, and the start page when nothing is open.

import { type KeyboardEvent, type MouseEvent, useCallback, useEffect, useState } from "react";
import type { DiagramSummary } from "../bindings/diagram";
import { diagramErrorMessage } from "../bridge";
import { DiagramCanvas } from "../canvas/DiagramCanvas";
import { DiagramPreview } from "../canvas/DiagramPreview";
import { type LoadedDiagram, loadDiagram } from "../canvas/diagramCache";
import type { Viewport } from "../canvas/viewport";
import type { DiagramControls } from "../shell/commands";
import { kindLabel } from "../shell/labels";
import { type EditorTab, tabKey, type WorkspaceState } from "../shell/workspace";
import { CloseIcon, DiagramIcon } from "./icons";
import { Keys } from "./Keys";
import { LogoMark } from "./LogoMark";
import type { SampleList } from "./SidePanel";

/** A rendering in progress, done or failed. */
type Loading =
  | { state: "loading" }
  | { state: "ready"; diagram: LoadedDiagram }
  | { state: "failed"; message: string };

/** Loads a diagram through the shared cache; `retry` loads it again. */
export function useLoadedDiagram(tab: Pick<EditorTab, "diagram" | "profile"> | null) {
  const [result, setResult] = useState<Loading>({ state: "loading" });
  const [attempt, setAttempt] = useState(0);
  const source = tab?.diagram.source;
  const id = tab?.diagram.id;
  const profile = tab?.profile ?? null;
  // biome-ignore lint/correctness/useExhaustiveDependencies: attempt re-runs the load on retry.
  useEffect(() => {
    if (source === undefined || id === undefined) {
      return;
    }
    let live = true;
    // The previous rendering stays on screen until the new one is ready.
    loadDiagram({ source, id }, profile).then(
      (diagram) => live && setResult({ state: "ready", diagram }),
      (error: unknown) =>
        live && setResult({ state: "failed", message: diagramErrorMessage(error) }),
    );
    return () => {
      live = false;
    };
  }, [source, id, profile, attempt]);
  return { result, retry: () => setAttempt((n) => n + 1) };
}

interface Props {
  workspace: WorkspaceState;
  samples: SampleList;
  paletteKeys: string[] | undefined;
  onActivate: (key: string) => void;
  onClose: (key: string) => void;
  onOpen: (diagram: DiagramSummary) => void;
  onViewChange: (key: string, view: Viewport) => void;
  onControls: (controls: DiagramControls | null) => void;
}

function TabStrip({
  workspace,
  onActivate,
  onClose,
}: Pick<Props, "workspace" | "onActivate" | "onClose">) {
  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    const index = workspace.tabs.findIndex((t) => t.key === workspace.active);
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
  return (
    <div className="tabs" role="tablist" aria-label="Open diagrams" onKeyDown={onKeyDown}>
      {workspace.tabs.map((tab) => {
        const active = tab.key === workspace.active;
        const onAuxClick = (event: MouseEvent) => {
          if (event.button === 1) {
            event.preventDefault();
            onClose(tab.key);
          }
        };
        return (
          <div
            key={tab.key}
            className={`tab${active ? " tab--active" : ""}`}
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
              title={`Samples / ${tab.title}`}
              onClick={() => onActivate(tab.key)}
            >
              <DiagramIcon />
              <span className="tab__title">{tab.title}</span>
            </button>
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
          </div>
        );
      })}
    </div>
  );
}

function DiagramEditor({
  tab,
  onViewChange,
  onControls,
}: {
  tab: EditorTab;
  onViewChange: (key: string, view: Viewport) => void;
  onControls: (controls: DiagramControls | null) => void;
}) {
  const { result, retry } = useLoadedDiagram(tab);
  const key = tab.key;
  const onView = useCallback((view: Viewport) => onViewChange(key, view), [key, onViewChange]);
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
      diagram={result.diagram.canvas}
      label={`${tab.title}, ${kindLabel(tab.kind)}`}
      initialView={tab.view}
      onViewChange={onView}
      onControls={onControls}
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
  onOpen,
}: Pick<Props, "samples" | "paletteKeys" | "onOpen">) {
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
          Open a sample diagram, or press{" "}
          {paletteKeys ? <Keys chords={paletteKeys} /> : "the command palette key"} to search every
          command.
        </p>
      </div>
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
        <StartPage samples={props.samples} paletteKeys={props.paletteKeys} onOpen={props.onOpen} />
      ) : (
        <>
          <TabStrip workspace={workspace} onActivate={props.onActivate} onClose={props.onClose} />
          <div
            id="editor-panel"
            className="editor__panel"
            role="tabpanel"
            aria-labelledby={`tab-${active.key}`}
          >
            <DiagramEditor
              key={active.key}
              tab={active}
              onViewChange={props.onViewChange}
              onControls={props.onControls}
            />
          </div>
        </>
      )}
    </main>
  );
}
