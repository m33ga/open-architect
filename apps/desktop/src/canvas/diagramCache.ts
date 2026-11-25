// Rendered diagrams, shared by tabs, previews and re-visits, so switching
// tabs never renders a diagram twice. A project diagram is rendered again
// for every model revision; sample diagrams never change.

import type { DiagramRef, RenderedDiagram, VisualProfile } from "../bindings/diagram";
import { renderDiagram } from "../bridge";
import { prepareForCanvas } from "./browser";
import type { CanvasDiagram } from "./paint";

/** A rendered diagram, ready to paint. */
export interface LoadedDiagram {
  /** What the renderer returned: the display list and its placement. */
  view: RenderedDiagram;
  canvas: CanvasDiagram;
}

/** Diagrams kept in memory; older ones are rendered again when needed. */
const CAPACITY = 16;
const cache = new Map<string, Promise<LoadedDiagram>>();

/** The cache key of a rendering. */
export function renderKey(
  diagram: DiagramRef,
  profile: VisualProfile | null,
  revision: number,
): string {
  const version = diagram.source === "project" ? `:${revision}` : "";
  return `${diagram.source}:${diagram.id}:${profile ?? "default"}${version}`;
}

/** Renders a diagram, or returns the rendering already made for it. */
export function loadDiagram(
  diagram: DiagramRef,
  profile: VisualProfile | null,
  revision = 0,
): Promise<LoadedDiagram> {
  const key = renderKey(diagram, profile, revision);
  const hit = cache.get(key);
  if (hit !== undefined) {
    cache.delete(key);
    cache.set(key, hit);
    return hit;
  }
  const loading = renderDiagram(diagram, { profile }).then(async (view) => ({
    view,
    canvas: await prepareForCanvas(view.list),
  }));
  cache.set(key, loading);
  // A failed rendering is not remembered, so opening the diagram again retries.
  loading.catch(() => {
    if (cache.get(key) === loading) {
      cache.delete(key);
    }
  });
  if (cache.size > CAPACITY) {
    const oldest = cache.keys().next();
    if (oldest.done !== true) {
      cache.delete(oldest.value);
    }
  }
  return loading;
}

/** Forgets every project rendering, for example when the project closes. */
export function forgetProjectDiagrams(): void {
  for (const key of [...cache.keys()]) {
    if (key.startsWith("project:")) {
      cache.delete(key);
    }
  }
}
