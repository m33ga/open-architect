// The activity bar (FR-UI-1369 to FR-UI-1371): one entry per side panel
// view, with its shortcut in the tooltip, and the settings entry at the foot.

import type { JSX } from "react";
import { formatBinding } from "../commands/keys";
import type { SideView } from "../shell/layout";
import { AgentsIcon, BrowserIcon, SettingsIcon, ToolboxIcon } from "./icons";

const ENTRIES: ReadonlyArray<{
  view: SideView;
  label: string;
  command: string;
  icon: () => JSX.Element;
}> = [
  { view: "browser", label: "Browser", command: "workbench.showBrowser", icon: BrowserIcon },
  { view: "toolbox", label: "Toolbox", command: "workbench.showToolbox", icon: ToolboxIcon },
  { view: "agents", label: "Agents", command: "workbench.showAgents", icon: AgentsIcon },
];

interface Props {
  /** The view the side panel shows, or `null` while the panel is hidden. */
  shown: SideView | null;
  keysFor: (command: string) => string[][];
  onSelect: (view: SideView) => void;
  onSettings: () => void;
}

function tooltip(label: string, keys: string[] | undefined): string {
  return keys ? `${label} (${formatBinding(keys)})` : label;
}

export function ActivityBar({ shown, keysFor, onSelect, onSettings }: Props) {
  return (
    <nav className="activity-bar" aria-label="Views">
      <div className="activity-bar__group">
        {ENTRIES.map(({ view, label, command, icon: ViewIcon }) => (
          <button
            key={view}
            type="button"
            className="activity-bar__button"
            aria-label={label}
            aria-pressed={view === shown}
            title={tooltip(label, keysFor(command)[0])}
            onClick={() => onSelect(view)}
          >
            <ViewIcon />
          </button>
        ))}
      </div>
      <div className="activity-bar__group">
        <button
          type="button"
          className="activity-bar__button"
          aria-label="Settings"
          title="Settings: theme and keymap"
          onClick={onSettings}
        >
          <SettingsIcon />
        </button>
      </div>
    </nav>
  );
}
