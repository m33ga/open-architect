// The status bar (FR-UI-1576, FR-UI-1579): messages on the left; the zoom of
// the active diagram, the keymap and the version on the right.

import { useEffect, useId, useRef, useState } from "react";
import { type AppInfo, getAppInfo } from "../bridge";
import { formatZoom, MAX_ZOOM, MIN_ZOOM, ZOOM_PRESETS } from "../canvas/viewport";
import type { DiagramControls } from "../shell/commands";
import { FitIcon, KeyboardIcon, ZoomInIcon, ZoomOutIcon } from "./icons";

type VersionState =
  | { kind: "loading" }
  | { kind: "ready"; info: AppInfo }
  | { kind: "unavailable" };

function versionLabel(state: VersionState): string {
  switch (state.kind) {
    case "loading":
      return "Loading version";
    case "ready":
      return `${state.info.name} ${state.info.version}`;
    case "unavailable":
      return "Version unavailable";
  }
}

interface Props {
  /** A transient message, such as a pending key chord; "Ready" otherwise. */
  message?: string | null;
  /** The message reports a failure. */
  error?: boolean;
  /** The state of the open project, for example "Saved" or "Read only". */
  projectState?: string | null;
  /** Zoom of the active diagram, when one is shown. */
  zoom?: number | null;
  diagram?: DiagramControls | null;
  keymapLabel?: string;
  onKeymapClick?: () => void;
  /** The agent connection, while agents are switched on (FR-MCP-104). */
  agents?: { state: string; label: string } | null;
  onAgentsClick?: () => void;
}

/** The zoom percentage with a menu of presets and a slider (FR-DGM-165). */
function ZoomControl({ zoom, diagram }: { zoom: number; diagram: DiagramControls }) {
  const [open, setOpen] = useState(false);
  const menuId = useId();
  const root = useRef<HTMLFieldSetElement>(null);
  useEffect(() => {
    if (!open) {
      return;
    }
    const close = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener("pointerdown", close);
    return () => document.removeEventListener("pointerdown", close);
  }, [open]);
  return (
    <fieldset ref={root} className="zoom" aria-label="Zoom">
      <button
        type="button"
        className="status-bar__button"
        aria-label="Zoom out"
        title="Zoom out"
        onClick={() => diagram.zoomStep(-1)}
      >
        <ZoomOutIcon />
      </button>
      <button
        type="button"
        className="status-bar__button zoom__value"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-controls={menuId}
        title="Zoom level"
        onClick={() => setOpen(!open)}
      >
        {formatZoom(zoom)}
      </button>
      <button
        type="button"
        className="status-bar__button"
        aria-label="Zoom in"
        title="Zoom in"
        onClick={() => diagram.zoomStep(1)}
      >
        <ZoomInIcon />
      </button>
      <button
        type="button"
        className="status-bar__button"
        aria-label="Fit to view"
        title="Fit to view"
        onClick={() => diagram.fit()}
      >
        <FitIcon />
      </button>
      {open ? (
        <div
          id={menuId}
          className="zoom__popup"
          role="dialog"
          aria-label="Zoom level"
          onKeyDown={(event) => {
            if (event.key === "Escape") {
              event.stopPropagation();
              setOpen(false);
            }
          }}
        >
          <input
            className="zoom__slider"
            type="range"
            aria-label="Zoom"
            aria-valuetext={formatZoom(zoom)}
            min={MIN_ZOOM * 100}
            max={MAX_ZOOM * 100}
            step={10}
            value={Math.round(zoom * 100)}
            onChange={(event) => diagram.zoomTo(Number(event.target.value) / 100)}
          />
          <div className="zoom__presets">
            {ZOOM_PRESETS.map((preset) => (
              <button
                key={preset}
                type="button"
                className="zoom__preset"
                aria-pressed={Math.abs(preset - zoom) < 0.005}
                onClick={() => {
                  diagram.zoomTo(preset);
                  setOpen(false);
                }}
              >
                {formatZoom(preset)}
              </button>
            ))}
          </div>
        </div>
      ) : null}
    </fieldset>
  );
}

export function StatusBar({
  message = null,
  error = false,
  projectState = null,
  zoom = null,
  diagram = null,
  keymapLabel,
  onKeymapClick,
  agents = null,
  onAgentsClick,
}: Props) {
  const [version, setVersion] = useState<VersionState>({ kind: "loading" });

  useEffect(() => {
    let active = true;
    getAppInfo().then(
      (info) => {
        if (active) {
          setVersion({ kind: "ready", info });
        }
      },
      () => {
        if (active) {
          setVersion({ kind: "unavailable" });
        }
      },
    );
    return () => {
      active = false;
    };
  }, []);

  return (
    <footer className="status-bar" data-region="status" tabIndex={-1}>
      <span
        className={`status-bar__item status-bar__message${error ? " is-error" : ""}`}
        role={error ? "alert" : "status"}
        title={message ?? undefined}
      >
        {message ?? "Ready"}
      </span>
      <span className="status-bar__end">
        {agents !== null ? (
          <button
            type="button"
            className="status-bar__button status-bar__agents"
            data-state={agents.state}
            title="Show the Agents panel"
            onClick={onAgentsClick}
          >
            <span className="agents-dot" aria-hidden="true" />
            <span>{agents.label}</span>
          </button>
        ) : null}
        {projectState !== null ? (
          <span className="status-bar__item status-bar__project">{projectState}</span>
        ) : null}
        {zoom !== null && diagram !== null ? <ZoomControl zoom={zoom} diagram={diagram} /> : null}
        {keymapLabel !== undefined ? (
          <button
            type="button"
            className="status-bar__button"
            title="Keyboard shortcuts of this keymap"
            onClick={onKeymapClick}
          >
            <KeyboardIcon />
            <span>{keymapLabel}</span>
          </button>
        ) : null}
        <span className="status-bar__item" data-testid="app-version">
          {versionLabel(version)}
        </span>
      </span>
    </footer>
  );
}
