// Check for Updates (NFR-125): looks for a new version on the release
// server, shows its notes, and downloads, verifies, installs and restarts on
// request. The check runs only when the user asks or switched on "Check for
// Updates at Start" (NFR-080).

import { useEffect, useState } from "react";
import {
  checkForUpdate,
  errorMessage,
  installUpdate,
  onUpdateProgress,
  type UpdateCheck,
  type UpdateProgress,
} from "../bridge";
import { Dialog } from "./Dialog";

type State =
  | { step: "checking" }
  | { step: "checked"; result: UpdateCheck }
  | { step: "installing"; version: string; progress: UpdateProgress | null }
  | { step: "failed"; message: string };

interface Props {
  /** A check already made (at start); the dialog checks itself otherwise. */
  found?: UpdateCheck;
  onClose: () => void;
}

/** "3.4 of 12.0 MB" or "3.4 MB". */
export function progressText(progress: UpdateProgress | null): string {
  if (progress === null) {
    return "Starting the download...";
  }
  const mb = (bytes: number) => (bytes / 1_048_576).toFixed(1);
  return progress.total === null
    ? `Downloaded ${mb(progress.downloaded)} MB`
    : `Downloaded ${mb(progress.downloaded)} of ${mb(progress.total)} MB`;
}

export function UpdateDialog({ found, onClose }: Props) {
  const [state, setState] = useState<State>(
    found === undefined ? { step: "checking" } : { step: "checked", result: found },
  );

  useEffect(() => {
    if (found !== undefined) {
      return;
    }
    let live = true;
    checkForUpdate().then(
      (result) => live && setState({ step: "checked", result }),
      (error: unknown) => live && setState({ step: "failed", message: errorMessage(error) }),
    );
    return () => {
      live = false;
    };
  }, [found]);

  const install = (version: string) => {
    setState({ step: "installing", version, progress: null });
    const unlisten = onUpdateProgress((progress) =>
      setState({ step: "installing", version, progress }),
    );
    // On success the application restarts and this never settles.
    installUpdate().catch((error: unknown) => {
      setState({ step: "failed", message: errorMessage(error) });
      unlisten.then(
        (stop) => stop(),
        () => undefined,
      );
    });
  };

  const busy = state.step === "installing";
  return (
    <Dialog
      label="Check for Updates"
      className="dialog--form dialog--update"
      onClose={busy ? () => undefined : onClose}
    >
      <h2 className="dialog__title">Check for Updates</h2>
      <UpdateBody state={state} />
      <div className="dialog__buttons">
        {state.step === "checked" && state.result.state === "available" ? (
          <>
            <button type="button" className="button" onClick={onClose}>
              Later
            </button>
            <button
              type="button"
              className="button button--primary"
              onClick={() => state.result.state === "available" && install(state.result.version)}
            >
              Install and Restart
            </button>
          </>
        ) : (
          <button type="button" className="button" disabled={busy} onClick={onClose}>
            Close
          </button>
        )}
      </div>
    </Dialog>
  );
}

function UpdateBody({ state }: { state: State }) {
  switch (state.step) {
    case "checking":
      return (
        <p className="dialog__text" role="status">
          Looking for a new version...
        </p>
      );
    case "failed":
      return (
        <p className="dialog__text" role="alert">
          {state.message}
        </p>
      );
    case "installing":
      return (
        <p className="dialog__text" role="status">
          Installing Open Architect {state.version}. {progressText(state.progress)}. The application
          restarts when the update is installed.
        </p>
      );
    case "checked":
      switch (state.result.state) {
        case "unavailable":
          return <p className="dialog__text">{state.result.reason}</p>;
        case "upToDate":
          return (
            <p className="dialog__text" role="status">
              Open Architect {state.result.current} is the newest version.
            </p>
          );
        case "available":
          return (
            <>
              <p className="dialog__text" role="status">
                Open Architect {state.result.version} is available; you have {state.result.current}.
                The download is checked against the project's signing key before it is installed.
              </p>
              {state.result.notes.trim() === "" ? null : (
                <section aria-label="Release notes">
                  {/* biome-ignore lint/a11y/noNoninteractiveTabindex: the notes must scroll by keyboard. */}
                  <pre className="update__notes" tabIndex={0}>
                    {state.result.notes}
                  </pre>
                </section>
              )}
            </>
          );
      }
  }
}
