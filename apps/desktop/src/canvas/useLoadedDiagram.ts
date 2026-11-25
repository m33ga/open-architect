// A React hook over the shared diagram cache.

import { useEffect, useState } from "react";
import type { DiagramRef, VisualProfile } from "../bindings/diagram";
import { diagramErrorMessage } from "../bridge";
import { type LoadedDiagram, loadDiagram } from "./diagramCache";

/** A rendering in progress, done or failed. */
export type Loading =
  | { state: "loading" }
  | { state: "ready"; diagram: LoadedDiagram }
  | { state: "failed"; message: string };

/**
 * Loads a diagram through the shared cache; `retry` loads it again. While a
 * new rendering (another profile) loads, the previous one stays available.
 */
export function useLoadedDiagram(
  tab: { diagram: DiagramRef; profile: VisualProfile | null } | null,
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
    loadDiagram({ source, id }, profile).then(
      (diagram) => live && setResult({ state: "ready", diagram }),
      (error: unknown) =>
        live && setResult({ state: "failed", message: diagramErrorMessage(error) }),
    );
    return () => {
      live = false;
    };
  }, [source, id, profile, attempt]);
  return { result, retry: () => setAttempt((n) => n + 1) };
}
