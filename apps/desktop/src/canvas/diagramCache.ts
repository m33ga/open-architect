// Rendered diagrams, shared by tabs, previews and re-visits, so switching
// tabs never renders a diagram twice.

import type { DiagramRef, DisplayList, VisualProfile } from "../bindings/diagram";
import { renderDiagram } from "../bridge";
import { prepareForCanvas } from "./browser";
import type { CanvasDiagram } from "./paint";

/** A rendered diagram, ready to paint. */
export interface LoadedDiagram {
  list: DisplayList;
  canvas: CanvasDiagram;
}

/** Diagrams kept in memory; older ones are rendered again when needed. */
const CAPACITY = 16;
const cache = new Map<string, Promise<LoadedDiagram>>();

/** Renders a diagram, or returns the rendering already made for it. */
export function loadDiagram(
  diagram: DiagramRef,
  profile: VisualProfile | null,
): Promise<LoadedDiagram> {
  const key = `${diagram.source}:${diagram.id}:${profile ?? "default"}`;
  const hit = cache.get(key);
  if (hit !== undefined) {
    cache.delete(key);
    cache.set(key, hit);
    return hit;
  }
  const loading = renderDiagram(diagram, { profile }).then(async (list) => ({
    list,
    canvas: await prepareForCanvas(list),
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
