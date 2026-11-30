// Rendered diagrams, shared by tabs, previews and re-visits, so switching
// tabs never renders a diagram twice. A project diagram is rendered again
// for every model revision; sample diagrams never change.

import type { DiagramRef, RenderedDiagram, VisualProfile } from "../bindings/diagram";
import { renderDiagram } from "../bridge";
import { patchForCanvas, prepareForCanvas } from "./browser";
import type { CanvasDiagram } from "./paint";
import { commandStage, measured } from "./perf";

/** A rendered diagram, ready to paint. */
export interface LoadedDiagram {
  /** What the renderer returned: the display list and its placement. */
  view: RenderedDiagram;
  canvas: CanvasDiagram;
}

/** Diagrams kept in memory; older ones are rendered again when needed. */
const CAPACITY = 16;
const cache = new Map<string, Promise<LoadedDiagram>>();
/**
 * The newest rendering of each project diagram and profile, which the next
 * one is asked for as a change from (a display list patch).
 */
const latest = new Map<string, LoadedDiagram>();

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
  const started = performance.now();
  commandStage("render requested");
  const base = renderKey(diagram, profile, 0);
  const previous = diagram.source === "project" ? latest.get(base) : undefined;
  const loading = renderDiagram(
    diagram,
    { profile },
    previous === undefined ? null : previous.view.revision,
  ).then(async (answer) => {
    let view = answer;
    const rendered = performance.now();
    measured("render", rendered - started);
    commandStage("render received");
    let canvas: CanvasDiagram | null = null;
    if (view.patch !== null) {
      const patch = view.patch;
      if (previous !== undefined && patch.base === previous.view.revision) {
        canvas = await patchForCanvas(previous.canvas, view.list, patch).catch(() => null);
      }
      if (canvas === null) {
        // The patch does not fit what this window has: the whole list.
        view = await renderDiagram(diagram, { profile }, null);
      }
    }
    canvas ??= await prepareForCanvas(view.list);
    measured("prepare", performance.now() - rendered);
    commandStage("prepared");
    const loaded = { view, canvas };
    if (diagram.source === "project") {
      const known = latest.get(base);
      if (known === undefined || known.view.revision <= view.revision) {
        latest.set(base, loaded);
      }
    }
    return loaded;
  });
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
  latest.clear();
}
