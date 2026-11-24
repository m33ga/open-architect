import { type JSX, useState } from "react";
import { BrowserIcon, SearchIcon, SettingsIcon, ToolboxIcon } from "./components/icons";
import { LogoMark } from "./components/LogoMark";
import { StatusBar } from "./components/StatusBar";

type View = "browser" | "toolbox" | "search";

const VIEWS: ReadonlyArray<{
  id: View;
  label: string;
  icon: () => JSX.Element;
  empty: string;
}> = [
  { id: "browser", label: "Model browser", icon: BrowserIcon, empty: "No project open." },
  {
    id: "toolbox",
    label: "Toolbox",
    icon: ToolboxIcon,
    empty: "Open a diagram to use its toolbox.",
  },
  { id: "search", label: "Search", icon: SearchIcon, empty: "Open a project to search its model." },
];

/** The application shell: activity bar, side panel, editor area, inspector and status bar. */
export function App() {
  const [activeView, setActiveView] = useState<View>("browser");
  const current = VIEWS.find((view) => view.id === activeView) ?? VIEWS[0];

  return (
    <div className="shell">
      <nav className="activity-bar" aria-label="Views">
        <div className="activity-bar__group">
          {VIEWS.map(({ id, label, icon: ViewIcon }) => (
            <button
              key={id}
              type="button"
              className="activity-bar__button"
              aria-label={label}
              aria-pressed={id === activeView}
              title={label}
              onClick={() => setActiveView(id)}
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
            title="Settings"
            disabled
          >
            <SettingsIcon />
          </button>
        </div>
      </nav>

      <aside className="panel side-panel" aria-label={current?.label}>
        <h2 className="panel__title">{current?.label}</h2>
        <p className="panel__empty">{current?.empty}</p>
      </aside>

      <main className="editor-area">
        <section className="welcome" aria-labelledby="welcome-title">
          <LogoMark size={72} />
          <h1 id="welcome-title" className="welcome__title">
            Welcome to Open Architect
          </h1>
          <p className="welcome__lead">
            Open source UML and systems modeling, with a built-in MCP server for AI assistants.
          </p>
          <p className="welcome__note">
            This is an early development build. Projects and diagrams are not available yet.
          </p>
        </section>
      </main>

      <aside className="panel inspector" aria-label="Properties">
        <h2 className="panel__title">Properties</h2>
        <p className="panel__empty">Nothing selected.</p>
      </aside>

      <StatusBar />
    </div>
  );
}
