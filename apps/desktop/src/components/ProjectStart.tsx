// Project actions where no project is open (FR-UI-1546 to FR-UI-1548): New
// Project, Open Project and the recent and pinned projects.

import type { ProjectInfo } from "../bindings/project";
import { fileName, folderOf, type RecentAction, type RecentProject } from "../shell/recent";
import { ProjectIcon } from "./icons";

interface Props {
  busy: boolean;
  recent: readonly RecentProject[];
  /** The open project, shown instead of the actions on the start page. */
  open?: ProjectInfo | null;
  /** A short form for the side panel. */
  compact?: boolean;
  onNew: () => void;
  onOpen: (readOnly: boolean) => void;
  onOpenRecent: (path: string) => void;
  onRecent: (action: RecentAction) => void;
}

function when(iso: string): string {
  const date = new Date(iso);
  return Number.isNaN(date.getTime())
    ? ""
    : date.toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
}

export function ProjectStart({
  busy,
  recent,
  open = null,
  compact = false,
  onNew,
  onOpen,
  onOpenRecent,
  onRecent,
}: Props) {
  const actions = (
    <div className={compact ? "project-actions project-actions--compact" : "project-actions"}>
      {/* The compact actions sit beside the start page, which carries the
          primary one; here both stay secondary so one screen has one. */}
      <button
        type="button"
        className={compact ? "button" : "button button--primary"}
        disabled={busy}
        onClick={onNew}
      >
        New Project
      </button>
      <button type="button" className="button" disabled={busy} onClick={() => onOpen(false)}>
        Open Project
      </button>
    </div>
  );
  if (compact) {
    return actions;
  }
  return (
    <section className="start__project" aria-labelledby="start-project">
      <h2 id="start-project" className="start__heading">
        {open === null ? "Projects" : "Open project"}
      </h2>
      {open !== null ? (
        <p className="start__open">
          <ProjectIcon />
          <span>
            <strong>{open.name}</strong> in {open.fileName}
            {open.readOnly ? ", read only" : ""}. Open a diagram from the Browser.
          </span>
        </p>
      ) : (
        actions
      )}
      {recent.length > 0 ? (
        <ul className="recent" aria-label="Recent projects">
          {recent.map((p) => (
            <li key={p.path} className="recent__item">
              <button
                type="button"
                className="recent__open"
                disabled={busy}
                title={p.path}
                onClick={() => onOpenRecent(p.path)}
              >
                <ProjectIcon />
                <span className="recent__text">
                  <span className="recent__name">
                    {fileName(p.path)}
                    {p.name !== "" ? <span className="recent__model"> {p.name}</span> : null}
                  </span>
                  <span className="recent__path">
                    {folderOf(p.path)}
                    {p.opened !== "" ? `, ${when(p.opened)}` : ""}
                  </span>
                </span>
              </button>
              <button
                type="button"
                className={`recent__pin${p.pinned ? " is-pinned" : ""}`}
                aria-pressed={p.pinned}
                aria-label={p.pinned ? `Unpin ${fileName(p.path)}` : `Pin ${fileName(p.path)}`}
                title={p.pinned ? "Unpin" : "Pin to the top"}
                onClick={() => onRecent({ type: "pin", path: p.path, pinned: !p.pinned })}
              >
                <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
                  <path
                    d="M6 2.5H10L9.5 6.5L12 9H4L6.5 6.5Z M8 9V14"
                    fill={p.pinned ? "currentColor" : "none"}
                    stroke="currentColor"
                    strokeWidth="1.2"
                    strokeLinejoin="round"
                  />
                </svg>
              </button>
              <button
                type="button"
                className="recent__remove"
                aria-label={`Remove ${fileName(p.path)} from the list`}
                title="Remove from the list"
                onClick={() => onRecent({ type: "remove", path: p.path })}
              >
                <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true">
                  <path d="M3 3L9 9M9 3L3 9" fill="none" stroke="currentColor" strokeWidth="1.3" />
                </svg>
              </button>
            </li>
          ))}
        </ul>
      ) : open === null ? (
        <p className="start__note">
          Recently opened projects appear here. You can also drop a project file on the window.
        </p>
      ) : null}
    </section>
  );
}
