// The primary side panel and its views: the Browser (the project tree and
// the bundled sample diagrams), the Toolbox and the Agents panel.

import type { KeyboardEvent, ReactNode } from "react";
import type { DiagramSummary } from "../bindings/diagram";
import { kindLabel, profileLabel } from "../shell/labels";
import type { SideView } from "../shell/layout";
import { tabKey } from "../shell/workspace";
import { DiagramIcon, ProjectIcon } from "./icons";

/** The sample list while it loads, once loaded, or when it failed. */
export type SampleList =
  | { state: "loading" }
  | { state: "ready"; diagrams: DiagramSummary[] }
  | { state: "failed"; message: string };

interface Props {
  view: SideView;
  samples: SampleList;
  /** Tab key of the diagram in the active tab. */
  activeKey: string | null;
  onOpen: (diagram: DiagramSummary) => void;
  /** The project tree, or `null` when no project is open. */
  browser: ReactNode | null;
  /** Project actions shown when no project is open. */
  noProject: ReactNode;
  toolbox: ReactNode;
  /** The Agents panel. */
  agents: ReactNode;
}

function EmptyState({
  icon,
  title,
  children,
}: {
  icon: ReactNode;
  title: string;
  children: ReactNode;
}) {
  return (
    <div className="empty-state">
      <span className="empty-state__icon">{icon}</span>
      <p className="empty-state__title">{title}</p>
      <div className="empty-state__text">{children}</div>
    </div>
  );
}

/** Moves focus through a list of buttons with the arrow, Home and End keys. */
function onListKey(event: KeyboardEvent<HTMLUListElement>) {
  const items = [...event.currentTarget.querySelectorAll<HTMLButtonElement>("button")];
  const at = items.indexOf(document.activeElement as HTMLButtonElement);
  const target = {
    ArrowDown: at + 1,
    ArrowUp: at - 1,
    Home: 0,
    End: items.length - 1,
  }[event.key];
  if (target !== undefined) {
    event.preventDefault();
    items[Math.max(0, Math.min(items.length - 1, target))]?.focus();
  }
}

function Samples({ samples, activeKey, onOpen }: Pick<Props, "samples" | "activeKey" | "onOpen">) {
  if (samples.state === "loading") {
    return <p className="panel__note">Loading the sample diagrams.</p>;
  }
  if (samples.state === "failed") {
    return (
      <p className="panel__note panel__note--error" role="alert">
        {samples.message}
      </p>
    );
  }
  return (
    <ul className="sample-list" aria-label="Sample diagrams" onKeyDown={onListKey}>
      {samples.diagrams.map((diagram) => {
        const key = tabKey(diagram.reference);
        return (
          <li key={key}>
            <button
              type="button"
              className="sample-list__item"
              aria-current={key === activeKey ? "page" : undefined}
              onClick={() => onOpen(diagram)}
            >
              <DiagramIcon />
              <span className="sample-list__text">
                <span className="sample-list__name">{diagram.name}</span>
                <span className="sample-list__meta">
                  {kindLabel(diagram.kind)}, {profileLabel(diagram.profile)}
                </span>
              </span>
            </button>
          </li>
        );
      })}
    </ul>
  );
}

export function SidePanel({
  view,
  samples,
  activeKey,
  onOpen,
  browser,
  noProject,
  toolbox,
  agents,
}: Props) {
  const label = { browser: "Browser", toolbox: "Toolbox", agents: "Agents" }[view];
  return (
    <aside className="panel side-panel" aria-label={label} data-region="side" tabIndex={-1}>
      <h2 className="panel__title">{label}</h2>
      {view === "browser" ? (
        browser !== null ? (
          <div className="panel__body panel__body--browser">{browser}</div>
        ) : (
          <div className="panel__body">
            <section className="panel__section" aria-label="Project">
              <EmptyState icon={<ProjectIcon />} title="No project open">
                <p>The packages, elements and diagrams of an open project appear here.</p>
                {noProject}
              </EmptyState>
            </section>
            <section className="panel__section" aria-labelledby="samples-heading">
              <h3 id="samples-heading" className="panel__heading">
                Sample diagrams
              </h3>
              <Samples samples={samples} activeKey={activeKey} onOpen={onOpen} />
            </section>
          </div>
        )
      ) : view === "agents" ? (
        agents
      ) : (
        <div className="panel__body panel__body--browser">{toolbox}</div>
      )}
    </aside>
  );
}
