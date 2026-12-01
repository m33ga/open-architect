// Original line icons of the shell (FR-UI-1612, FR-UI-1613): 1.5 pixel
// strokes tinted with the current text colour, on a 16 pixel grid, or on a
// 20 pixel grid for the activity bar and empty states.

import type { ReactNode } from "react";

function Icon({ children, size = 16 }: { children: ReactNode; size?: 16 | 20 }) {
  return (
    <svg
      className="icon"
      viewBox={`0 0 ${size} ${size}`}
      width={size}
      height={size}
      fill="none"
      stroke="currentColor"
      strokeWidth="1.5"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
    >
      {children}
    </svg>
  );
}

/** A small tree of three nodes: the model browser. */
export function BrowserIcon() {
  return (
    <Icon size={20}>
      <rect x="3" y="3" width="6" height="4" rx="1" />
      <rect x="11" y="9" width="6" height="4" rx="1" />
      <rect x="11" y="14.5" width="6" height="3" rx="1" />
      <path d="M6 7v9h5M6 11h5" />
    </Icon>
  );
}

/** Two shapes joined by a connector: the diagram toolbox. */
export function ToolboxIcon() {
  return (
    <Icon size={20}>
      <rect x="2.5" y="3" width="7" height="5" rx="1" />
      <circle cx="14" cy="14" r="3.5" />
      <path d="M6 8v6h4.5" />
    </Icon>
  );
}

/** A node with two links: agents connected to the model. */
export function AgentsIcon() {
  return (
    <Icon size={20}>
      <rect x="7" y="7" width="6" height="6" rx="1.5" />
      <circle cx="4" cy="4" r="2" />
      <circle cx="16" cy="16" r="2" />
      <path d="M5.5 5.5 7 7M13 13l1.5 1.5M16 4v5M11 4h5" />
    </Icon>
  );
}

/** Three sliders: settings. */
export function SettingsIcon() {
  return (
    <Icon size={20}>
      <path d="M3 5h14M3 10h14M3 15h14" />
      <circle cx="7" cy="5" r="1.75" fill="var(--color-activity-bar)" />
      <circle cx="13" cy="10" r="1.75" fill="var(--color-activity-bar)" />
      <circle cx="9" cy="15" r="1.75" fill="var(--color-activity-bar)" />
    </Icon>
  );
}

/** A magnifier: search commands. */
export function SearchIcon() {
  return (
    <Icon>
      <circle cx="7" cy="7" r="4.25" />
      <path d="m10.25 10.25 3.5 3.5" />
    </Icon>
  );
}

/** A cross: close. */
export function CloseIcon() {
  return (
    <Icon>
      <path d="m4.5 4.5 7 7m0-7-7 7" />
    </Icon>
  );
}

/** A sheet with a class box and a line: a diagram. */
export function DiagramIcon() {
  return (
    <Icon>
      <rect x="2" y="2.5" width="12" height="11" rx="1.5" />
      <path d="M4.75 5.5h3v3h-3zM7.75 7h3.5v3.5" />
    </Icon>
  );
}

/** A magnifier with a plus: zoom in. */
export function ZoomInIcon() {
  return (
    <Icon>
      <circle cx="7" cy="7" r="4.25" />
      <path d="m10.25 10.25 3.5 3.5M5 7h4M7 5v4" />
    </Icon>
  );
}

/** A magnifier with a minus: zoom out. */
export function ZoomOutIcon() {
  return (
    <Icon>
      <circle cx="7" cy="7" r="4.25" />
      <path d="m10.25 10.25 3.5 3.5M5 7h4" />
    </Icon>
  );
}

/** Four corners around a box: fit to view. */
export function FitIcon() {
  return (
    <Icon>
      <path d="M2.5 5.5v-3h3M10.5 2.5h3v3M13.5 10.5v3h-3M5.5 13.5h-3v-3" />
      <rect x="5.5" y="5.5" width="5" height="5" rx="0.5" />
    </Icon>
  );
}

/** A tick: the current choice. */
export function CheckIcon() {
  return (
    <Icon>
      <path d="m3.5 8.5 3 3 6-7" />
    </Icon>
  );
}

/** A keyboard: key bindings. */
export function KeyboardIcon() {
  return (
    <Icon>
      <rect x="1.75" y="4" width="12.5" height="8" rx="1.5" />
      <path d="M4.5 7h.01M7 7h.01M9.5 7h.01M12 7h.01M5.5 9.5h5" />
    </Icon>
  );
}

/** A folder holding a small model tree: a project. */
export function ProjectIcon() {
  return (
    <Icon size={20}>
      <path d="M2.75 6V4.75c0-.7.55-1.25 1.25-1.25h3.6l1.6 1.75H16c.7 0 1.25.55 1.25 1.25V15c0 .7-.55 1.25-1.25 1.25H4c-.7 0-1.25-.55-1.25-1.25z" />
      <path d="M6.5 9.25h3M8 9.25v4h3.5" />
    </Icon>
  );
}

/** Four tool shapes: element and connector tools. */
export function ToolsIcon() {
  return (
    <Icon size={20}>
      <rect x="3" y="3" width="5.5" height="5.5" rx="1" />
      <circle cx="14.25" cy="5.75" r="2.75" />
      <path d="m5.75 11.5 2.75 5H3zM11.5 11.5h5.5v5h-5.5z" />
    </Icon>
  );
}

/** A selection frame: properties of a selection. */
export function SelectionIcon() {
  return (
    <Icon size={20}>
      <path d="M3 6V3h3M14 3h3v3M17 14v3h-3M6 17H3v-3" />
      <rect x="7" y="7" width="6" height="6" rx="1" />
    </Icon>
  );
}
