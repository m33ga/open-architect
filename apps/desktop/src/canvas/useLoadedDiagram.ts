// A React hook over the shared diagram cache.

import { useEffect, useState } from "react";
import type { DiagramRef, VisualProfile } from "../bindings/diagram";
import { diagramErrorMessage, isDiagramError } from "../bridge";
import { type LoadedDiagram, loadDiagram } from "./diagramCache";

/** A rendering in progress, done or failed. */
export type Loading =
  | { state: "loading" }
  | { state: "ready"; diagram: LoadedDiagram }
  | { state: "failed"; message: string; missing: boolean };

/**
 * Loads a diagram through the shared cache; `retry` loads it again. While a
 * new rendering (another profile or model revision) loads, the previous one
 * stays shown, so editing never flickers.
 */
export function useLoadedDiagram(
  tab: { diagram: DiagramRef; profile: VisualProfile | null } | null,
  revision = 0,
) {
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
    loadDiagram({ source, id }, profile, revision).then(
      (diagram) => live && setResult({ state: "ready", diagram }),
      (error: unknown) =>
        live &&
        setResult({
          state: "failed",
          message: diagramErrorMessage(error),
          missing: isDiagramError(error) && error.kind === "unknownDiagram",
        }),
    );
    return () => {
      live = false;
    };
  }, [source, id, profile, revision, attempt]);
  return { result, retry: () => setAttempt((n) => n + 1) };
}
