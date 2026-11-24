import { useEffect, useState } from "react";
import { type AppInfo, getAppInfo } from "../bridge";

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

/** The bottom status bar: application state on the left, version on the right. */
export function StatusBar() {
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
    <footer className="status-bar">
      <span className="status-bar__item">Ready</span>
      <span className="status-bar__item" data-testid="app-version">
        {versionLabel(version)}
      </span>
    </footer>
  );
}
