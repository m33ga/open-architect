// Original line icons for the activity bar, drawn on a 20 by 20 grid.

import type { ReactNode } from "react";

function Icon({ children }: { children: ReactNode }) {
  return (
    <svg
      className="icon"
      viewBox="0 0 20 20"
      width="20"
      height="20"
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
    <Icon>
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
    <Icon>
      <rect x="2.5" y="3" width="7" height="5" rx="1" />
      <circle cx="14" cy="14" r="3.5" />
      <path d="M6 8v6h4.5" />
    </Icon>
  );
}

/** A magnifier: search. */
export function SearchIcon() {
  return (
    <Icon>
      <circle cx="8.5" cy="8.5" r="5" />
      <path d="m12.5 12.5 4.5 4.5" />
    </Icon>
  );
}

/** Three sliders: settings. */
export function SettingsIcon() {
  return (
    <Icon>
      <path d="M3 5h14M3 10h14M3 15h14" />
      <circle cx="7" cy="5" r="1.75" fill="var(--color-activity-bar)" />
      <circle cx="13" cy="10" r="1.75" fill="var(--color-activity-bar)" />
      <circle cx="9" cy="15" r="1.75" fill="var(--color-activity-bar)" />
    </Icon>
  );
}
