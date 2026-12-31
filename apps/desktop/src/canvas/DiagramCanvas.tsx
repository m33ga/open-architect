// The diagram view: paints a prepared display list on an endless sheet of
// its paper, handles zoom and pan (FR-DGM-157 to FR-DGM-164, FR-VIS-047)
// and, for a project diagram, direct manipulation: selection, moving,
// resizing, creating elements from the Toolbox, drawing and reshaping
// connectors and renaming in place (SRS chapter 6, sections 24 to 53).
//
// The view state lives in refs and is painted in animation frames, so
// panning, zooming and drag previews never re-render React components.
// Every hit test and every piece of geometry comes from the Rust renderer;
// a drag shows its preview on the overlay and commits one command on
// release.

import {
  type KeyboardEvent,
  type MouseEvent,
  type PointerEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import type {
  Box2,
  CanvasHit,
  ConnectorGeometry,
  ElementGeometry,
  Handle,
  LabelMove,
  LabelSlotName,
  LinePoints,
  PreviewObject,
  SelectionGeometry,
  Tool,
} from "../bindings/canvas";
import type { EditResult } from "../bindings/edit";
import { canvasApi, projectApi } from "../bridge";
import { ContextMenu, type MenuEntry } from "../components/ContextMenu";
import type { DiagramControls } from "../shell/commands";
import { prepareForCanvas } from "./browser";
import type { LoadedDiagram } from "./diagramCache";
import {
  band,
  bandSelect,
  bendInsertIndex,
  clickSelect,
  EMPTY_SELECTION,
  handleCursor,
  isDrag,
  isEmpty,
  moved,
  moveOffset,
  type Pt,
  reduceTo,
  resized,
  type Selection,
  selectedIds,
  snapValue,
  whole,
} from "./editing";
import type { CanvasEditor } from "./editor";
import {
  EMPTY_OVERLAY,
  type OverlayColors,
  type OverlayState,
  overlayColors,
  paintOverlay,
} from "./overlay";
import { type CanvasDiagram, paintDiagram } from "./paint";
import { framePainted, inputEvent } from "./perf";
import {
  clampPan,
  deviceTransform,
  fitView,
  INITIAL_VIEW,
  panBy,
  type Size,
  stepZoom,
  toDiagram,
  type Viewport,
  wheelZoomFactor,
  zoomAround,
} from "./viewport";
import { ViewRenderer } from "./viewRenderer";

/** Keyboard panning step in CSS pixels (FR-DGM-157). */
const ARROW_STEP = 40;
/** A second click on a selected element within this window renames it. */
const SLOW_CLICK_MIN = 450;
const SLOW_CLICK_MAX = 1600;

/** A rendering of what the drag in progress would commit. */
interface Preview {
  canvas: CanvasDiagram;
  originX: number;
  originY: number;
}

/** What a drag preview is asked to show. */
interface PreviewRequest {
  objects: PreviewObject[];
  lines: LinePoints[];
  labels: LabelMove[];
}

/** The canvas size in device pixels and the device pixel ratio. */
interface Surface {
  css: Size;
  devicePixels: Size;
  ratio: number;
}

interface Props {
  diagram: LoadedDiagram;
  /** Accessible name, for example the diagram name. */
  label: string;
  /** The view to start with; `null` opens at 100 percent at the top left. */
  initialView: Viewport | null;
  /** Called after every zoom or pan. */
  onViewChange: (view: Viewport) => void;
  /** Receives the view controls while the view is mounted, then `null`. */
  onControls: (controls: DiagramControls | null) => void;
  /** Editing services; `null` for a sample diagram. */
  editor?: CanvasEditor | null;
}

interface Press {
  pointer: number;
  /** Diagram point and client point of the press. */
  at: Pt;
  client: Pt;
  toggle: boolean;
  constrain: boolean;
  time: number;
}

/** A pointer gesture in progress. */
type Gesture =
  | { kind: "pan"; pointer: number; x: number; y: number }
  /** Waiting for the hit test; `released` when the button is already up. */
  | (Press & { kind: "pressing"; released: boolean })
  | (Press & {
      kind: "pressed";
      hit: CanvasHit | null;
      /** The selection before the press, for click semantics. */
      before: string[];
    })
  | (Press & {
      kind: "move";
      ids: string[];
      boxes: Box2[] | null;
      anchor: Box2 | null;
      current: Pt;
    })
  | (Press & { kind: "resize"; element: ElementGeometry; handle: Handle; current: Pt })
  | (Press & { kind: "band"; current: Pt })
  | (Press & { kind: "connect"; tool: Tool; source: ElementGeometry; current: Pt; bends: Pt[] })
  | (Press & { kind: "bend"; connector: ConnectorGeometry; index: number; waypoints: Pt[] })
  /** A sequence diagram Message dragged up or down. */
  | (Press & { kind: "message"; connector: ConnectorGeometry; current: Pt })
  | (Press & {
      kind: "reattach";
      connector: ConnectorGeometry;
      end: "source" | "target";
      current: Pt;
    })
  | (Press & { kind: "link"; source: ElementGeometry; current: Pt })
  | (Press & {
      kind: "label";
      connector: string;
      slot: LabelSlotName;
      current: Pt;
    });

/** A Message of a sequence diagram: dragged, it moves up or down. */
function isSequenceMessage(diagramType: string | null, connector: ConnectorGeometry): boolean {
  return diagramType === "Sequence" && connector.connectorType === "Sequence";
}

/** The element under a dragged connector end and whether it may connect. */
interface DropTarget {
  element: ElementGeometry | null;
  refusal: string | null;
}

/** An in-place name editor (FR-DGM-263, FR-DGM-525). */
interface Renaming {
  id: string;
  box: Box2;
  value: string;
}

function center(b: Box2): Pt {
  return [b.x + b.w / 2, b.y + b.h / 2];
}

/** An interactive diagram view filling its container. */
export function DiagramCanvas({
  diagram,
  label,
  initialView,
  onViewChange,
  onControls,
  editor = null,
}: Props) {
  const hostRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const overlayRef = useRef<HTMLCanvasElement>(null);
  const view = useRef<Viewport>(initialView ?? INITIAL_VIEW);
  const surface = useRef<Surface>({
    css: { width: 0, height: 0 },
    devicePixels: { width: 0, height: 0 },
    ratio: 1,
  });
  const frame = useRef(0);
  /** The next frame shows a new rendering (for the latency probes). */
  const fresh = useRef(true);
  const gesture = useRef<Gesture | null>(null);
  const lastMove = useRef<Pt | null>(null);
  const overlay = useRef<OverlayState>(EMPTY_OVERLAY);
  const dropTarget = useRef<DropTarget>({ element: null, refusal: null });
  const preview = useRef<Preview | null>(null);
  /** Groups of the diagram that previews of this drag replaced. */
  const previewHidden = useRef<Set<string>>(new Set());
  const previewQueue = useRef<{
    busy: boolean;
    next: PreviewRequest | null;
    generation: number;
  }>({ busy: false, next: null, generation: 0 });
  /** The overlay colours of the theme, read once per theme. */
  const colors = useRef<OverlayColors | null>(null);
  const [spaceHeld, setSpaceHeld] = useState(false);
  const [dragging, setDragging] = useState(false);
  const [cursor, setCursor] = useState("");
  const [menu, setMenu] = useState<{ x: number; y: number; entries: MenuEntry[] } | null>(null);
  const [renaming, setRenaming] = useState<Renaming | null>(null);
  /** Find in Diagram: the text, its matches and the one shown. */
  /** The Pan & Zoom window is shown (FR-DGM-169). */
  const [panZoom, setPanZoom] = useState(false);
  /** Updates the scrollbars and the Pan & Zoom window after a frame. */
  const chrome = useRef<(v: Viewport) => void>(() => {});
  const hThumb = useRef<HTMLDivElement>(null);
  const vThumb = useRef<HTMLDivElement>(null);
  const overviewRef = useRef<HTMLCanvasElement>(null);
  const overviewImage = useRef<{
    canvas: HTMLCanvasElement;
    scale: number;
    ox: number;
    oy: number;
    key: unknown;
  } | null>(null);
  const [finding, setFinding] = useState<{
    text: string;
    matches: { id: string; connector: boolean }[];
    index: number;
  } | null>(null);
  const notify = useRef(onViewChange);
  notify.current = onViewChange;
  const editorRef = useRef(editor);
  editorRef.current = editor;
  const lastClick = useRef<{ id: string; time: number } | null>(null);

  const renderer = useRef<ViewRenderer | null>(null);
  const latestDiagram = useRef(diagram);
  latestDiagram.current = diagram;
  const originRef = useRef({ x: diagram.view.originX, y: diagram.view.originY });
  originRef.current = { x: diagram.view.originX, y: diagram.view.originY };
  const contentRef = useRef({ x: 0, y: 0, width: 0, height: 0 });
  contentRef.current = {
    x: diagram.view.originX,
    y: diagram.view.originY,
    width: diagram.view.list.width,
    height: diagram.view.list.height,
  };

  const paint = useCallback(() => {
    if (frame.current !== 0) {
      return;
    }
    frame.current = requestAnimationFrame(() => {
      frame.current = 0;
      const v = view.current;
      const o = originRef.current;
      const ratio = surface.current.ratio;
      // The display list starts at the diagram point `origin`.
      renderer.current?.draw(
        deviceTransform({ zoom: v.zoom, x: v.x + o.x * v.zoom, y: v.y + o.y * v.zoom }, ratio),
      );
      const target = overlayRef.current;
      // The software rasterizer, like the diagram canvas, so that a
      // preview has exactly the pixels of the committed rendering.
      const ctx = target?.getContext("2d", { willReadFrequently: true });
      if (ctx && target) {
        colors.current ??= overlayColors(target);
        const shown = preview.current;
        paintOverlay(
          ctx,
          v,
          ratio,
          overlay.current,
          colors.current,
          shown === null
            ? undefined
            : (c) =>
                paintDiagram(
                  c,
                  shown.canvas,
                  deviceTransform(
                    {
                      zoom: v.zoom,
                      x: v.x + shown.originX * v.zoom,
                      y: v.y + shown.originY * v.zoom,
                    },
                    ratio,
                  ),
                  undefined,
                  { paper: false },
                ),
        );
      }
      chrome.current(v);
      framePainted(fresh.current);
      fresh.current = false;
    });
  }, []);

  const setOverlay = useCallback(
    (change: Partial<OverlayState>) => {
      overlay.current = { ...overlay.current, ...change };
      paint();
    },
    [paint],
  );

  useLayoutEffect(() => {
    const canvas = canvasRef.current;
    if (canvas === null) {
      return;
    }
    const created = new ViewRenderer(canvas, latestDiagram.current.canvas, paint);
    renderer.current = created;
    return () => {
      created.dispose();
      renderer.current = null;
    };
  }, [paint]);

  /**
   * Asks the renderer for what the drag would commit and shows it in place
   * of the items it changes. One request is in flight at a time; pointer
   * moves meanwhile only keep the newest request.
   */
  const requestPreview = useCallback(
    (request: PreviewRequest) => {
      const e = editorRef.current;
      const queue = previewQueue.current;
      if (e === null) {
        return;
      }
      if (queue.busy) {
        queue.next = request;
        return;
      }
      queue.busy = true;
      const generation = queue.generation;
      canvasApi
        .preview(e.diagram, { ...request, include: [...previewHidden.current] })
        .then(async (answer) => {
          const canvas = await prepareForCanvas(answer.list);
          if (generation !== queue.generation) {
            return;
          }
          preview.current = { canvas, originX: answer.originX, originY: answer.originY };
          const hidden = previewHidden.current;
          if (answer.replaces.some((id) => !hidden.has(id))) {
            for (const id of answer.replaces) {
              hidden.add(id);
            }
            renderer.current?.setHidden(hidden);
          }
          // The rendering replaces the outlines of the first frames.
          setOverlay({ ghosts: [], line: null });
        })
        .catch(() => {
          // The dashed outlines stay; the release commits regardless.
        })
        .finally(() => {
          queue.busy = false;
          const next = queue.next;
          queue.next = null;
          if (next !== null && generation === queue.generation) {
            requestPreview(next);
          }
        });
    },
    [setOverlay],
  );

  /** Ends the preview of a drag and shows the whole diagram again. */
  const endPreview = useCallback(() => {
    const queue = previewQueue.current;
    queue.generation += 1;
    queue.next = null;
    preview.current = null;
    previewHidden.current = new Set();
    renderer.current?.setHidden(previewHidden.current);
    paint();
  }, [paint]);

  // The overlay colours follow the theme.
  useEffect(() => {
    const observer = new MutationObserver(() => {
      colors.current = null;
      paint();
    });
    observer.observe(document.documentElement, {
      attributes: true,
      attributeFilter: ["data-theme"],
    });
    return () => observer.disconnect();
  }, [paint]);

  useLayoutEffect(() => {
    renderer.current?.setDiagram(diagram.canvas);
    fresh.current = true;
    // A new rendering shows the committed change, so previews end.
    if (gesture.current === null) {
      endPreview();
      overlay.current = {
        ...overlay.current,
        ghosts: [],
        line: null,
        target: null,
        refused: false,
        dragging: false,
      };
    }
    paint();
  }, [diagram, paint, endPreview]);

  const setView = useCallback(
    (next: Viewport) => {
      const clamped = clampPan(next, contentRef.current, surface.current.css);
      view.current = clamped;
      paint();
      notify.current(clamped);
    },
    [paint],
  );

  // Keep both canvases at exactly the device pixel size of their box.
  useLayoutEffect(() => {
    const host = hostRef.current;
    const canvas = canvasRef.current;
    if (host === null || canvas === null) {
      return;
    }
    const resize = (entry?: ResizeObserverEntry) => {
      const ratio = window.devicePixelRatio || 1;
      const css = { width: host.clientWidth, height: host.clientHeight };
      const exact = entry?.devicePixelContentBoxSize?.[0];
      const devicePixels = exact
        ? { width: exact.inlineSize, height: exact.blockSize }
        : { width: Math.round(css.width * ratio), height: Math.round(css.height * ratio) };
      surface.current = { css, devicePixels, ratio };
      for (const c of [canvas, overlayRef.current]) {
        if (c === null) {
          continue;
        }
        c.width = devicePixels.width;
        c.height = devicePixels.height;
        c.style.width = `${devicePixels.width / ratio}px`;
        c.style.height = `${devicePixels.height / ratio}px`;
      }
      paint();
    };
    resize();
    const observer = new ResizeObserver((entries) => resize(entries[0]));
    try {
      observer.observe(host, { box: "device-pixel-content-box" });
    } catch {
      observer.observe(host);
    }
    // A move to a display with another scale factor changes the ratio only.
    let media: MediaQueryList | null = null;
    const watchRatio = () => {
      media?.removeEventListener("change", onRatio);
      media = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
      media.addEventListener("change", onRatio);
    };
    const onRatio = () => {
      resize();
      watchRatio();
    };
    watchRatio();
    return () => {
      observer.disconnect();
      media?.removeEventListener("change", onRatio);
    };
  }, [paint]);

  // A new rendering (another profile, an edit) keeps the view.
  // biome-ignore lint/correctness/useExhaustiveDependencies: a new rendering re-applies the view clamp.
  useEffect(() => {
    setView(view.current);
  }, [setView, diagram]);

  useEffect(
    () => () => {
      cancelAnimationFrame(frame.current);
      frame.current = 0;
    },
    [],
  );

  // The geometry of the selection, from the renderer, for the handles.
  const diagramId = editor?.diagram ?? null;
  const selection = editor?.selection ?? EMPTY_SELECTION;
  const selectionKey = selectedIds(selection).join(",");
  const contextId = selection.context;
  const [zoomKey, setZoomKey] = useState(view.current.zoom);
  const geometry = useRef<SelectionGeometry | null>(null);
  // biome-ignore lint/correctness/useExhaustiveDependencies: a new rendering changes the geometry of the same selection.
  useEffect(() => {
    if (diagramId === null || selectionKey === "") {
      geometry.current = null;
      setOverlay({ selection: null, context: null });
      return;
    }
    let live = true;
    canvasApi
      .selection(diagramId, selectionKey.split(","), zoomKey)
      .then((g) => {
        if (live) {
          geometry.current = g;
          setOverlay({
            selection: g,
            context: contextId,
            linker: editorRef.current?.editable === true,
          });
        }
      })
      .catch(() => {
        // The view is not rendered yet; the next rendering fetches again.
      });
    return () => {
      live = false;
    };
  }, [diagramId, selectionKey, contextId, zoomKey, diagram, setOverlay]);

  /** The diagram point under a client position. */
  const pointAt = useCallback((clientX: number, clientY: number): Pt => {
    const box = hostRef.current?.getBoundingClientRect();
    const p = toDiagram(view.current, clientX - (box?.left ?? 0), clientY - (box?.top ?? 0));
    return [p.x, p.y];
  }, []);

  const say = (text: string) => editorRef.current?.say(text);

  const createElement = (tool: Tool, at: Pt) => {
    const e = editorRef.current;
    if (e === null || !e.editable) {
      return;
    }
    e.run({
      op: "createElement",
      owner: e.owner,
      elementType: tool.typeName,
      subtype: tool.subtype,
      stereotype: tool.stereotype,
      name: null,
      place: {
        diagram: e.diagram,
        x: snapValue(at[0], e.grid),
        y: snapValue(at[1], e.grid),
        width: null,
        height: null,
      },
    }).then((result) => {
      const created = result?.created.find((c) => c.kind === "element");
      if (created) {
        e.setSelection(reduceTo(created.guid));
      }
    });
  };

  // ---- Quick Linker (FR-DGM-303 to FR-DGM-308) --------------------------

  /** The screen position of a diagram point, relative to the view. */
  const clientOf = (at: Pt): Pt => {
    const box = hostRef.current?.getBoundingClientRect();
    const v = view.current;
    return [(box?.left ?? 0) + v.x + at[0] * v.zoom, (box?.top ?? 0) + v.y + at[1] * v.zoom];
  };

  /** Offers the connectors from `source` to an existing `target`. */
  const linkTo = (source: ElementGeometry, target: ElementGeometry, at: Pt) => {
    const e = editorRef.current;
    if (e === null || e.diagramType === null) {
      return;
    }
    canvasApi
      .quickLinks(e.diagramType, source.elementType, target.elementType)
      .then((links) => {
        if (links.connectors.length === 0) {
          say(`No connector of this diagram's Toolbox joins these two elements.`);
          return;
        }
        const [x, y] = clientOf(at);
        setMenu({
          x,
          y,
          entries: links.connectors.map((tool) => ({
            kind: "item",
            label: tool.label,
            keys: [],
            run: () =>
              e
                .run({
                  op: "createConnector",
                  connectorType: tool.typeName,
                  stereotype: tool.stereotype,
                  aggregation: tool.aggregation,
                  directed: tool.directed,
                  source: source.element,
                  target: target.element,
                  diagram: e.diagram,
                  waypoints: [],
                  atY: null,
                })
                .then((result) => {
                  const created = result?.created.find((c) => c.kind === "connector");
                  if (created) {
                    e.setSelection({ elements: [], connectors: [created.guid], context: null });
                  }
                }),
          })),
        });
      })
      .catch(() => {});
  };

  /**
   * Offers new element types to create at `at` connected to `source`, then
   * the connectors that may join them (FR-DGM-304).
   */
  const linkNew = (source: ElementGeometry, at: Pt) => {
    const e = editorRef.current;
    if (e === null || e.diagramType === null || !e.editable) {
      return;
    }
    const diagramType = e.diagramType;
    const [x, y] = clientOf(at);
    canvasApi
      .quickLinks(diagramType, source.elementType, null)
      .then((links) => {
        setMenu({
          x,
          y,
          entries: links.elements.map((element) => ({
            kind: "item",
            label: element.label,
            keys: [],
            run: () =>
              canvasApi
                .quickLinks(diagramType, source.elementType, element.typeName)
                .then((second) =>
                  setMenu({
                    x,
                    y,
                    entries: second.connectors.map((tool) => ({
                      kind: "item",
                      label: tool.label,
                      keys: [],
                      run: () =>
                        e
                          .run({
                            op: "createLinked",
                            owner: e.owner,
                            elementType: element.typeName,
                            elementStereotype: element.stereotype,
                            place: {
                              diagram: e.diagram,
                              x: snapValue(at[0], e.grid),
                              y: snapValue(at[1], e.grid),
                              width: null,
                              height: null,
                            },
                            source: source.element,
                            connectorType: tool.typeName,
                            connectorStereotype: tool.stereotype,
                            aggregation: tool.aggregation,
                            directed: tool.directed,
                          })
                          .then((result) => {
                            const created = result?.created.find((c) => c.kind === "element");
                            if (created) {
                              e.setSelection(reduceTo(created.guid));
                            }
                          }),
                    })),
                  }),
                )
                .catch(() => {}),
          })),
        });
      })
      .catch(() => {});
  };

  /**
   * The Toolbox Shortcut menu (FR-DGM-239 to FR-DGM-241): the pages of the
   * diagram's Toolbox; an element is created at `at`, a connector tool
   * is armed for drawing.
   */
  const toolboxMenu = (at: Pt) => {
    const e = editorRef.current;
    if (e === null || e.diagramType === null || !e.editable) {
      return;
    }
    const [x, y] = clientOf(at);
    canvasApi
      .toolbox(e.diagramType)
      .then((pages) =>
        setMenu({
          x,
          y,
          entries: pages.map(
            (page): MenuEntry => ({
              kind: "submenu",
              label: page.name,
              entries: page.tools.map(
                (tool): MenuEntry => ({
                  kind: "item",
                  label: tool.label,
                  keys: [],
                  run: () => {
                    if (tool.kind === "element") {
                      createElement(tool, at);
                    } else {
                      e.arm(tool);
                    }
                  },
                }),
              ),
            }),
          ),
        }),
      )
      .catch(() => {});
  };

  /** Scrolls an element or connector into the middle of the view. */
  const reveal = (item: string) => {
    const e = editorRef.current;
    if (e === null) {
      return;
    }
    canvasApi
      .selection(e.diagram, [item], view.current.zoom)
      .then((g) => {
        const el = g.elements[0];
        const line = g.connectors[0];
        const box: Box2 | null = el
          ? el.rect
          : line && line.points.length > 0
            ? {
                x: Math.min(...line.points.map((p) => p[0])),
                y: Math.min(...line.points.map((p) => p[1])),
                w:
                  Math.max(...line.points.map((p) => p[0])) -
                  Math.min(...line.points.map((p) => p[0])),
                h:
                  Math.max(...line.points.map((p) => p[1])) -
                  Math.min(...line.points.map((p) => p[1])),
              }
            : null;
        if (box === null) {
          return;
        }
        const z = view.current.zoom;
        const { width, height } = surface.current.css;
        setView({
          zoom: z,
          x: width / 2 - (box.x + box.w / 2) * z,
          y: height / 2 - (box.y + box.h / 2) * z,
        });
      })
      .catch(() => {});
  };

  // ---- Scrollbars and the Pan & Zoom window (FR-DGM-158, FR-DGM-169) ----

  /** The view and the area the scrollbars span, in diagram pixels. */
  const extent = (v: Viewport) => {
    const c = contentRef.current;
    const { width, height } = surface.current.css;
    const z = v.zoom;
    const vx = -v.x / z;
    const vy = -v.y / z;
    const vw = width / z;
    const vh = height / z;
    return {
      vx,
      vy,
      vw,
      vh,
      x0: Math.min(c.x, vx),
      y0: Math.min(c.y, vy),
      x1: Math.max(c.x + c.width, vx + vw),
      y1: Math.max(c.y + c.height, vy + vh),
    };
  };

  /** Pans by a share of the scrollbar track, or by CSS pixels for a page. */
  const scrollBy = (dx: number, dy: number, page = false) => {
    const v = view.current;
    if (page) {
      setView(panBy(v, -dx, -dy));
      return;
    }
    const e = extent(v);
    setView(panBy(v, -dx * (e.x1 - e.x0) * v.zoom, -dy * (e.y1 - e.y0) * v.zoom));
  };

  /** Centres the view on a point of the Pan & Zoom image, in CSS pixels. */
  const centreOn = (px: number, py: number) => {
    const image = overviewImage.current;
    if (image === null) {
      return;
    }
    const c = contentRef.current;
    const ratio = window.devicePixelRatio || 1;
    const x = c.x + (px * ratio - image.ox) / image.scale;
    const y = c.y + (py * ratio - image.oy) / image.scale;
    const z = view.current.zoom;
    const { width, height } = surface.current.css;
    setView({ zoom: z, x: width / 2 - x * z, y: height / 2 - y * z });
  };

  chrome.current = (v: Viewport) => {
    const e = extent(v);
    const place = (thumb: HTMLDivElement | null, start: number, size: number, span: number) => {
      if (thumb === null) {
        return;
      }
      const share = size / span;
      thumb.parentElement?.classList.toggle("is-hidden", share >= 0.999);
      thumb.style.setProperty("--start", `${((start / span) * 100).toFixed(3)}%`);
      thumb.style.setProperty("--size", `${(share * 100).toFixed(3)}%`);
    };
    place(hThumb.current, e.vx - e.x0, e.vw, e.x1 - e.x0);
    place(vThumb.current, e.vy - e.y0, e.vh, e.y1 - e.y0);
    const target = overviewRef.current;
    const ctx = target?.getContext("2d");
    if (target === null || ctx === null || ctx === undefined) {
      return;
    }
    const ratio = window.devicePixelRatio || 1;
    const w = Math.round(target.clientWidth * ratio);
    const h = Math.round(target.clientHeight * ratio);
    if (target.width !== w || target.height !== h) {
      target.width = w;
      target.height = h;
      overviewImage.current = null;
    }
    const c = contentRef.current;
    const drawn = latestDiagram.current.canvas;
    let image = overviewImage.current;
    if (image === null || image.key !== drawn) {
      const scale = Math.min(w / Math.max(1, c.width), h / Math.max(1, c.height));
      const ox = Math.round((w - c.width * scale) / 2);
      const oy = Math.round((h - c.height * scale) / 2);
      const canvas = image?.canvas ?? document.createElement("canvas");
      canvas.width = w;
      canvas.height = h;
      const offscreen = canvas.getContext("2d");
      if (offscreen !== null) {
        paintDiagram(offscreen, drawn, { scale, x: ox, y: oy });
      }
      image = { canvas, scale, ox, oy, key: drawn };
      overviewImage.current = image;
    }
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.drawImage(image.canvas, 0, 0);
    const line = Math.max(1, Math.round(ratio));
    ctx.lineWidth = line;
    ctx.strokeStyle = colors.current?.band ?? "#1f5fbf";
    ctx.fillStyle = colors.current?.bandFill ?? "rgba(31, 95, 191, 0.08)";
    const rx = Math.round(image.ox + (e.vx - c.x) * image.scale);
    const ry = Math.round(image.oy + (e.vy - c.y) * image.scale);
    const rw = Math.round(e.vw * image.scale);
    const rh = Math.round(e.vh * image.scale);
    ctx.fillRect(rx, ry, rw, rh);
    ctx.strokeRect(rx + line / 2, ry + line / 2, rw - line, rh - line);
  };

  /** FR-DGM-307: Ctrl+Shift+Arrow creates a linked element off that edge. */
  const linkToward = (dx: number, dy: number) => {
    const source = geometry.current?.elements[0];
    if (source === undefined || (geometry.current?.elements.length ?? 0) !== 1) {
      say("Select one element to create a linked element beside it.");
      return;
    }
    const r = source.rect;
    const gap = 80;
    const at: Pt =
      dx > 0
        ? [r.x + r.w + gap, r.y]
        : dx < 0
          ? [r.x - gap - r.w, r.y]
          : dy > 0
            ? [r.x, r.y + r.h + gap]
            : [r.x, r.y - gap - r.h];
    linkNew(source, at);
  };

  // ---- Renaming --------------------------------------------------------

  const startRename = (id?: string) => {
    const e = editorRef.current;
    if (e === null || !e.editable) {
      return;
    }
    const target =
      id ??
      (e.selection.elements.length === 1 ? e.selection.elements[0] : e.selection.connectors[0]);
    if (target === undefined) {
      say("Select one element or connector to rename it.");
      return;
    }
    Promise.all([
      canvasApi.selection(e.diagram, [target], view.current.zoom),
      projectApi.inspect(target, e.diagram),
    ])
      .then(([geo, info]) => {
        const el = geo.elements[0];
        const line = geo.connectors[0];
        let box: Box2 | null = null;
        if (el) {
          // The name sits at the top of the shape.
          box = { x: el.rect.x, y: el.rect.y, w: Math.max(el.rect.w, 80), h: 22 };
        } else if (line) {
          const a = line.points[0];
          const b = line.points.at(-1);
          box =
            line.labels[0] ??
            (a && b
              ? { x: (a[0] + b[0]) / 2 - 60, y: (a[1] + b[1]) / 2 - 22, w: 120, h: 20 }
              : null);
        }
        if (box !== null) {
          setRenaming({ id: target, box, value: info.name });
        }
      })
      .catch(() => {});
  };

  const commitRename = (value: string | null) => {
    const r = renaming;
    setRenaming(null);
    hostRef.current?.focus();
    const e = editorRef.current;
    if (r === null || e === null || value === null || value === r.value) {
      return;
    }
    if (value.trim() === "") {
      say("A name cannot be empty. The name was not changed.");
      return;
    }
    e.run({ op: "rename", item: r.id, name: value.trim() });
  };

  /** Moves (or resizes) the selected elements by whole pixels. */
  const nudge = (dx: number, dy: number, resize: boolean) => {
    const e = editorRef.current;
    const geo = geometry.current;
    if (e === null || !e.editable || geo === null || geo.elements.length === 0) {
      return;
    }
    const n = geo.elements.length;
    e.run({
      op: "moveObjects",
      diagram: e.diagram,
      name: resize ? "Resize element" : n === 1 ? "Move element" : `Move ${n} elements`,
      objects: geo.elements.map((el) => {
        const r = el.rect;
        return resize
          ? {
              element: el.element,
              x: Math.round(r.x),
              y: Math.round(r.y),
              w: Math.max(Math.ceil(el.minWidth), Math.round(r.w + dx)),
              h: Math.max(Math.ceil(el.minHeight), Math.round(r.h + dy)),
            }
          : {
              element: el.element,
              x: Math.round(r.x + dx),
              y: Math.round(r.y + dy),
              w: Math.round(r.w),
              h: Math.round(r.h),
            };
      }),
    });
  };

  // View controls for the shell, plus drops from the Toolbox and Browser.
  // The shell gets one stable object that calls the newest closures, so
  // handing it over does not render the shell again (which rendered this
  // view again, which handed it over again, on every frame).
  const centre = () => ({ x: surface.current.css.width / 2, y: surface.current.css.height / 2 });
  const panZoomShown = useRef(panZoom);
  panZoomShown.current = panZoom;
  const controls = useRef<DiagramControls | null>(null);
  controls.current = {
    zoomStep: (direction) => {
      const { x, y } = centre();
      setView(zoomAround(view.current, stepZoom(view.current.zoom, direction), x, y));
    },
    zoomTo: (zoom) => {
      const { x, y } = centre();
      setView(zoomAround(view.current, zoom, x, y));
    },
    fit: () => setView(fitView(contentRef.current, surface.current.css)),
    dropTool: (tool, clientX, clientY) => {
      if (tool.kind === "element") {
        createElement(tool, pointAt(clientX, clientY));
      }
    },
    dropElements: (items, clientX, clientY) => {
      const e = editorRef.current;
      if (e === null || !e.editable || items.length === 0) {
        return;
      }
      const [x, y] = pointAt(clientX, clientY);
      e.run({
        op: "addToDiagram",
        diagram: e.diagram,
        elements: items.map((element, i) => ({
          element,
          x: snapValue(x + i * 20, e.grid),
          y: snapValue(y + i * 20, e.grid),
          w: 0,
          h: 0,
        })),
      });
    },
    dropAs: (item, kind, name, clientX, clientY) => {
      const e = editorRef.current;
      if (e === null || !e.editable) {
        return;
      }
      const [x, y] = pointAt(clientX, clientY);
      const place = {
        diagram: e.diagram,
        x: snapValue(x, e.grid),
        y: snapValue(y, e.grid),
        width: null,
        height: null,
      };
      if (kind === "link") {
        e.run({
          op: "addToDiagram",
          diagram: e.diagram,
          elements: [{ element: item, x: place.x, y: place.y, w: 0, h: 0 }],
        });
        return;
      }
      e.run({
        op: "dropAs",
        owner: e.owner,
        element: item,
        child: kind === "child",
        sequence: e.diagramType === "Sequence",
        name: name === "" ? null : name,
        place,
      }).then((result) => {
        const created = result?.created.find((c) => c.kind === "element");
        if (created) {
          e.setSelection(reduceTo(created.guid));
        }
      });
    },
    rename: () => startRename(),
    pointer: () => hoverPoint.current,
    find: () => setFinding((f) => f ?? { text: "", matches: [], index: -1 }),
    togglePanZoom: () => {
      setPanZoom((shown) => !shown);
      paint();
    },
    panZoomShown: () => panZoomShown.current,
    reveal: (item) => reveal(item),
    nudge,
  };
  useEffect(() => {
    const call = <K extends keyof DiagramControls>(key: K) =>
      ((...args: unknown[]) => {
        const target = controls.current;
        return target === null ? undefined : (target[key] as (...a: unknown[]) => unknown)(...args);
      }) as DiagramControls[K];
    onControls({
      zoomStep: call("zoomStep"),
      zoomTo: call("zoomTo"),
      fit: call("fit"),
      dropTool: call("dropTool"),
      dropElements: call("dropElements"),
      dropAs: call("dropAs"),
      rename: call("rename"),
      pointer: call("pointer"),
      find: call("find"),
      togglePanZoom: call("togglePanZoom"),
      panZoomShown: call("panZoomShown"),
      reveal: call("reveal"),
      nudge: call("nudge"),
    });
    return () => onControls(null);
  }, [onControls]);

  // Wheel: pan, Shift+wheel pans sideways, Ctrl+wheel zooms at the pointer.
  // Registered by hand because React's wheel listener cannot prevent the
  // page zoom.
  useEffect(() => {
    const host = hostRef.current;
    if (host === null) {
      return;
    }
    let settle = 0;
    const onWheel = (event: WheelEvent) => {
      event.preventDefault();
      inputEvent(event.timeStamp);
      const unit = event.deltaMode === 1 ? 16 : event.deltaMode === 2 ? host.clientHeight : 1;
      if (event.ctrlKey || event.metaKey) {
        const box = host.getBoundingClientRect();
        const factor = wheelZoomFactor(event.deltaY, event.deltaMode);
        setView(
          zoomAround(
            view.current,
            view.current.zoom * factor,
            event.clientX - box.left,
            event.clientY - box.top,
          ),
        );
        window.clearTimeout(settle);
        settle = window.setTimeout(() => setZoomKey(view.current.zoom), 150);
      } else if (event.shiftKey && event.deltaX === 0) {
        setView(panBy(view.current, -event.deltaY * unit, 0));
      } else {
        setView(panBy(view.current, -event.deltaX * unit, -event.deltaY * unit));
      }
    };
    host.addEventListener("wheel", onWheel, { passive: false });
    return () => {
      window.clearTimeout(settle);
      host.removeEventListener("wheel", onWheel);
    };
  }, [setView]);

  // Handles are sized for the zoom; zoom commands change it outside the
  // wheel handler.
  useEffect(() => {
    const id = window.setInterval(() => {
      if (Math.abs(view.current.zoom - zoomKey) > 1e-9 && gesture.current === null) {
        setZoomKey(view.current.zoom);
      }
    }, 250);
    return () => window.clearInterval(id);
  }, [zoomKey]);

  // ---- Gestures --------------------------------------------------------

  /**
   * Finds the element under a dragged connector end and asks whether the
   * connection is allowed (FR-UML-356). `fixed` is the element at the other
   * end, `fixedIsSource` whether it is the source.
   */
  const trackTarget = (
    at: Pt,
    fixed: string,
    fixedIsSource: boolean,
    connectorType: string,
    stereotype: string,
  ) => {
    const e = editorRef.current;
    if (e === null) {
      return;
    }
    canvasApi
      .elementAt(e.diagram, at[0], at[1], [])
      .then(async (element) => {
        let refusal: string | null = null;
        if (element !== null) {
          const [source, target] = fixedIsSource
            ? [fixed, element.element]
            : [element.element, fixed];
          refusal = await projectApi.checkConnection(connectorType, stereotype, source, target);
        }
        if (gesture.current === null) {
          return;
        }
        dropTarget.current = { element, refusal };
        setOverlay({ target: element?.rect ?? null, refused: refusal !== null });
      })
      .catch(() => {});
  };

  const previewMove = (g: Gesture & { kind: "move" }) => {
    const e = editorRef.current;
    if (e === null || g.boxes === null || g.anchor === null) {
      return;
    }
    const offset = moveOffset(
      g.anchor,
      g.current[0] - g.at[0],
      g.current[1] - g.at[1],
      e.grid,
      g.constrain,
    );
    const ghosts = g.boxes.map((b) => moved(b, offset));
    showMoved(g.ids, ghosts);
  };

  /**
   * Shows elements at new bounds: the exact rendering once the renderer
   * answered, dashed outlines until then.
   */
  const showMoved = (ids: string[], boxes: Box2[]) => {
    setOverlay({ ghosts: preview.current === null ? boxes : [], dragging: true });
    requestPreview({
      objects: ids.map((element, i) => {
        const b = boxes[i] ?? { x: 0, y: 0, w: 1, h: 1 };
        return {
          element,
          x: Math.round(b.x),
          y: Math.round(b.y),
          w: Math.round(b.w),
          h: Math.round(b.h),
        };
      }),
      lines: [],
      labels: [],
    });
  };

  const linePreview = (connector: ConnectorGeometry, waypoints: Pt[]): Pt[] => {
    const first = connector.points[0];
    const last = connector.points.at(-1);
    if (first === undefined || last === undefined) {
      return [];
    }
    return [[first[0], first[1]], ...waypoints, [last[0], last[1]]];
  };

  /** Turns a press whose hit is known into a drag of the right kind. */
  const beginDrag = (g: Gesture & { kind: "pressed" }) => {
    const e = editorRef.current;
    if (e === null) {
      return;
    }
    const hit = g.hit;
    const base: Press = {
      pointer: g.pointer,
      at: g.at,
      client: g.client,
      toggle: g.toggle,
      constrain: g.constrain,
      time: g.time,
    };
    if (hit === null) {
      gesture.current = { ...base, kind: "band", current: g.at };
      return;
    }
    if (!e.editable) {
      gesture.current = null;
      return;
    }
    const lineOf = (id: string) => geometry.current?.connectors.find((c) => c.connector === id);
    switch (hit.kind) {
      case "element": {
        const ids = e.selection.elements.includes(hit.element)
          ? e.selection.elements
          : [hit.element];
        const next: Gesture & { kind: "move" } = {
          ...base,
          kind: "move",
          ids,
          boxes: null,
          anchor: null,
          current: g.at,
        };
        gesture.current = next;
        canvasApi
          .selection(e.diagram, ids, view.current.zoom)
          .then((geo) => {
            if (gesture.current !== next) {
              return;
            }
            next.boxes = ids.map(
              (id) =>
                geo.elements.find((el) => el.element === id)?.rect ?? { x: 0, y: 0, w: 0, h: 0 },
            );
            next.anchor =
              geo.elements.find((el) => el.element === hit.element)?.rect ??
              geo.elements[0]?.rect ??
              null;
            previewMove(next);
          })
          .catch(() => {});
        return;
      }
      case "handle": {
        const element = geometry.current?.elements.find((el) => el.element === hit.element);
        gesture.current = element
          ? { ...base, kind: "resize", element, handle: hit.handle, current: g.at }
          : null;
        return;
      }
      case "quickLinker": {
        const source = geometry.current?.elements.find((el) => el.element === hit.element);
        gesture.current = source ? { ...base, kind: "link", source, current: g.at } : null;
        return;
      }
      case "lineEnd": {
        const connector = lineOf(hit.connector);
        if (connector !== undefined && isSequenceMessage(e.diagramType, connector)) {
          // The end of a Message moves the Message up or down.
          gesture.current = { ...base, kind: "message", connector, current: g.at };
          return;
        }
        gesture.current = connector
          ? { ...base, kind: "reattach", connector, end: hit.end, current: g.at }
          : null;
        return;
      }
      case "bendPoint": {
        const connector = lineOf(hit.connector);
        gesture.current = connector
          ? {
              ...base,
              kind: "bend",
              connector,
              index: hit.index,
              waypoints: connector.waypoints.map((w) => [w[0], w[1]] as Pt),
            }
          : null;
        return;
      }
      case "connector": {
        // Dragging a selected line inserts a line point and moves it
        // (FR-DGM-514).
        const connector = lineOf(hit.connector);
        if (connector === undefined) {
          gesture.current = null;
          return;
        }
        if (isSequenceMessage(e.diagramType, connector)) {
          // A Message moves up or down as in Enterprise Architect; it
          // has no line points.
          gesture.current = { ...base, kind: "message", connector, current: g.at };
          return;
        }
        const waypoints = connector.waypoints.map((w) => [w[0], w[1]] as Pt);
        const drawn = connector.points.map((p) => [p[0], p[1]] as Pt);
        const index = bendInsertIndex(drawn, waypoints, hit.segment);
        waypoints.splice(index, 0, g.at);
        gesture.current = { ...base, kind: "bend", connector, index, waypoints };
        return;
      }
      case "label":
        // FR-DGM-525: a label moves on its own, keeping its offset from
        // the default position.
        gesture.current = {
          ...base,
          kind: "label",
          connector: hit.connector,
          slot: hit.slot,
          current: g.at,
        };
        return;
    }
  };

  /** The whole pixel move of a dragged label. */
  const labelMove = (g: Gesture & { kind: "label" }) => ({
    connector: g.connector,
    slot: g.slot,
    dx: Math.round(g.current[0] - g.at[0]),
    dy: Math.round(g.current[1] - g.at[1]),
  });

  const continueGesture = (clientX: number, clientY: number, constrain: boolean) => {
    const g = gesture.current;
    if (g === null || g.kind === "pan" || g.kind === "pressing") {
      return;
    }
    const e = editorRef.current;
    const at = pointAt(clientX, clientY);
    switch (g.kind) {
      case "pressed":
        if (isDrag(clientX - g.client[0], clientY - g.client[1])) {
          beginDrag(g);
          continueGesture(clientX, clientY, constrain);
        }
        return;
      case "move":
        g.current = at;
        g.constrain = constrain;
        previewMove(g);
        return;
      case "resize":
        g.current = at;
        if (e) {
          showMoved(
            [g.element.element],
            [resized(g.element, g.handle, at[0] - g.at[0], at[1] - g.at[1], e.grid)],
          );
        }
        return;
      case "band":
        g.current = at;
        setOverlay({ band: band(g.at, at) });
        return;
      case "connect":
        g.current = at;
        setOverlay({
          line:
            e?.diagramType === "Sequence" && g.bends.length === 0
              ? // A Message is drawn level from where it starts.
                [
                  [center(g.source.rect)[0], g.at[1]],
                  [at[0], g.at[1]],
                ]
              : [center(g.source.rect), ...g.bends, at],
        });
        trackTarget(at, g.source.element, true, g.tool.typeName, g.tool.stereotype ?? "");
        return;
      case "bend": {
        const grid = e?.grid ?? { snap: false, size: 1 };
        g.waypoints[g.index] = [snapValue(at[0], grid), snapValue(at[1], grid)];
        setOverlay({
          line: preview.current === null ? linePreview(g.connector, g.waypoints) : null,
          dragging: true,
        });
        requestPreview({
          objects: [],
          lines: [{ connector: g.connector.connector, points: g.waypoints.map((p) => whole(p)) }],
          labels: [],
        });
        return;
      }
      case "message": {
        g.current = at;
        const dy = at[1] - g.at[1];
        setOverlay({
          line: g.connector.points.map((p) => [p[0], p[1] + dy] as Pt),
          dragging: true,
        });
        return;
      }
      case "reattach": {
        g.current = at;
        const fixedPoint = g.end === "source" ? g.connector.points.at(-1) : g.connector.points[0];
        if (fixedPoint !== undefined) {
          setOverlay({ line: [at, [fixedPoint[0], fixedPoint[1]]], dragging: true });
        }
        // The other end stays; for a line drawn reversed the stored ends
        // are the other way round.
        const fixed = g.end === "source" ? g.connector.target : g.connector.source;
        const fixedIsSource = (g.end === "target") !== g.connector.reversed;
        trackTarget(at, fixed, fixedIsSource, g.connector.connectorType, "");
        return;
      }
      case "link": {
        g.current = at;
        setOverlay({ line: [center(g.source.rect), at], dragging: true });
        if (e !== null) {
          canvasApi
            .elementAt(e.diagram, at[0], at[1], [g.source.element])
            .then((element) => {
              if (gesture.current !== g) {
                return;
              }
              dropTarget.current = { element, refusal: null };
              setOverlay({ target: element?.rect ?? null, refused: false });
            })
            .catch(() => {});
        }
        return;
      }
      case "label":
        g.current = at;
        setOverlay({ dragging: true });
        requestPreview({ objects: [], lines: [], labels: [labelMove(g)] });
        return;
    }
  };

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    if (menu !== null || renaming !== null) {
      return;
    }
    const middle = event.button === 1;
    if (middle && (event.ctrlKey || event.metaKey)) {
      // FR-DGM-164: Ctrl+middle click returns to 100 percent.
      event.preventDefault();
      const box = event.currentTarget.getBoundingClientRect();
      setView(zoomAround(view.current, 1, event.clientX - box.left, event.clientY - box.top));
      setZoomKey(1);
      return;
    }
    if (middle || (event.button === 0 && spaceHeld)) {
      event.preventDefault();
      event.currentTarget.focus();
      event.currentTarget.setPointerCapture(event.pointerId);
      gesture.current = {
        kind: "pan",
        pointer: event.pointerId,
        x: event.clientX,
        y: event.clientY,
      };
      setDragging(true);
      return;
    }
    const e = editorRef.current;
    if (event.button !== 0 || e === null) {
      return;
    }
    event.preventDefault();
    event.currentTarget.focus();
    event.currentTarget.setPointerCapture(event.pointerId);
    const at = pointAt(event.clientX, event.clientY);
    const press: Press = {
      pointer: event.pointerId,
      at,
      client: [event.clientX, event.clientY],
      toggle: event.ctrlKey || event.shiftKey || event.metaKey,
      constrain: event.shiftKey,
      time: event.timeStamp,
    };
    lastMove.current = null;
    const armed = e.armed;
    if (armed !== null && e.editable) {
      if (armed.tool.kind === "element") {
        createElement(armed.tool, at);
        e.toolUsed(true);
        return;
      }
      // A connector tool starts on an element (FR-DGM-488).
      const tool = armed.tool;
      const pending: Gesture & { kind: "pressing" } = {
        ...press,
        kind: "pressing",
        released: false,
      };
      gesture.current = pending;
      canvasApi
        .elementAt(e.diagram, at[0], at[1], [])
        .then((source) => {
          if (gesture.current !== pending) {
            return;
          }
          if (source === null || pending.released) {
            gesture.current = null;
          }
          if (source === null) {
            gesture.current = null;
            say(`Press on an element and drag to another one to draw the ${tool.label} connector.`);
            return;
          }
          if (pending.released) {
            return;
          }
          gesture.current = { ...press, kind: "connect", tool, source, current: at, bends: [] };
          setOverlay({ line: [center(source.rect), at], dragging: true });
        })
        .catch(() => {
          // The diagram changed under the press: it does nothing.
          if (gesture.current === pending) {
            gesture.current = null;
          }
        });
      return;
    }
    const pending: Gesture & { kind: "pressing" } = { ...press, kind: "pressing", released: false };
    gesture.current = pending;
    const before = selectedIds(e.selection);
    canvasApi
      .hit(e.diagram, at[0], at[1], view.current.zoom, before)
      .then((hit) => {
        if (gesture.current !== pending) {
          return;
        }
        const resolved: Gesture & { kind: "pressed" } = { ...press, kind: "pressed", hit, before };
        gesture.current = resolved;
        // The selection changes on press, so a drag moves what was pressed.
        if (hit?.kind === "element") {
          e.setSelection(
            clickSelect(e.selection, { kind: "element", id: hit.element }, press.toggle),
          );
          if (press.toggle && !before.includes(hit.element)) {
            // A Ctrl click that adds an element does not start a drag.
            gesture.current = null;
            return;
          }
        } else if (hit?.kind === "connector" || hit?.kind === "label") {
          const addsBend =
            hit.kind === "connector" && press.toggle && before.includes(hit.connector);
          if (!addsBend && !(before.includes(hit.connector) && !press.toggle)) {
            e.setSelection(
              clickSelect(e.selection, { kind: "connector", id: hit.connector }, press.toggle),
            );
          }
        } else if (hit?.kind === "bendPoint" && press.toggle) {
          // FR-DGM-512: Ctrl click on a line point removes it.
          const c = geometry.current?.connectors.find((x) => x.connector === hit.connector);
          if (c && e.editable) {
            const points = c.waypoints.filter((_, i) => i !== hit.index).map((p) => whole(p));
            e.run({ op: "setWaypoints", diagram: e.diagram, connector: c.connector, points });
          }
          gesture.current = null;
          return;
        }
        // A click released before the hit test answered takes effect now.
        if (pending.released) {
          gesture.current = null;
          click(e, resolved);
          return;
        }
        // A drag that started while the hit test ran takes effect now.
        const latest = lastMove.current;
        if (latest !== null) {
          continueGesture(latest[0], latest[1], press.constrain);
        }
      })
      .catch(() => {
        // The diagram changed under the press: it does nothing.
        if (gesture.current === pending) {
          gesture.current = null;
        }
      });
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const g = gesture.current;
    if (g !== null) {
      inputEvent(event.timeStamp);
    }
    if (g === null) {
      onHover(event);
      return;
    }
    if (g.kind === "pan") {
      if (g.pointer === event.pointerId) {
        gesture.current = { ...g, x: event.clientX, y: event.clientY };
        setView(panBy(view.current, event.clientX - g.x, event.clientY - g.y));
      }
      return;
    }
    if (g.pointer !== event.pointerId) {
      return;
    }
    lastMove.current = [event.clientX, event.clientY];
    if (g.kind === "connect" && event.shiftKey) {
      // FR-DGM-489: Shift while drawing inserts a bend point.
      const at = pointAt(event.clientX, event.clientY);
      const last = g.bends.at(-1) ?? center(g.source.rect);
      if (Math.hypot(at[0] - last[0], at[1] - last[1]) > 12) {
        g.bends.push(whole(at));
      }
    }
    continueGesture(event.clientX, event.clientY, event.shiftKey);
  };

  const clearPreview = () => {
    endPreview();
    setOverlay({
      ghosts: [],
      line: null,
      band: null,
      target: null,
      refused: false,
      dragging: false,
    });
  };

  const onPointerUp = (event: PointerEvent<HTMLDivElement>) => {
    const g = gesture.current;
    if (g === null || g.pointer !== event.pointerId) {
      return;
    }
    setDragging(false);
    if (g.kind === "pressing") {
      // The hit test has not answered yet; it finishes the click.
      g.released = true;
      return;
    }
    gesture.current = null;
    lastMove.current = null;
    const e = editorRef.current;
    if (g.kind === "pan" || e === null) {
      return;
    }
    // Keeps a preview until the new rendering replaces it, so the shape
    // does not jump back while the change is saved.
    const keep = (change: Partial<OverlayState>) =>
      setOverlay({ band: null, target: null, refused: false, dragging: true, ...change });
    // A failed edit, or one that changed nothing, brings no new rendering.
    const settle = (result: EditResult | null) => {
      if (result === null || result.step === "") {
        clearPreview();
      }
    };
    switch (g.kind) {
      case "pressed":
        click(e, g);
        return;
      case "band":
        setOverlay({ band: null });
        canvasApi
          .within(e.diagram, band(g.at, g.current))
          .then((items) => e.setSelection(bandSelect(e.selection, items, g.toggle)))
          .catch(() => {});
        return;
      case "move": {
        if (g.boxes === null || g.anchor === null) {
          clearPreview();
          return;
        }
        const offset = moveOffset(
          g.anchor,
          g.current[0] - g.at[0],
          g.current[1] - g.at[1],
          e.grid,
          g.constrain,
        );
        if (offset.dx === 0 && offset.dy === 0) {
          clearPreview();
          return;
        }
        const ghosts = g.boxes.map((b) => moved(b, offset));
        showMoved(g.ids, ghosts);
        keep({});
        e.run({
          op: "moveObjects",
          diagram: e.diagram,
          name: g.ids.length === 1 ? "Move element" : `Move ${g.ids.length} elements`,
          objects: g.ids.map((element, i) => {
            const b = ghosts[i] ?? { x: 0, y: 0, w: 1, h: 1 };
            return {
              element,
              x: Math.round(b.x),
              y: Math.round(b.y),
              w: Math.round(b.w),
              h: Math.round(b.h),
            };
          }),
        }).then(settle);
        return;
      }
      case "resize": {
        const box = resized(
          g.element,
          g.handle,
          g.current[0] - g.at[0],
          g.current[1] - g.at[1],
          e.grid,
        );
        const r = g.element.rect;
        if (box.x === r.x && box.y === r.y && box.w === r.w && box.h === r.h) {
          clearPreview();
          return;
        }
        showMoved([g.element.element], [box]);
        keep({});
        e.run({
          op: "moveObjects",
          diagram: e.diagram,
          name: "Resize element",
          objects: [{ element: g.element.element, x: box.x, y: box.y, w: box.w, h: box.h }],
        }).then(settle);
        return;
      }
      case "connect": {
        const target = dropTarget.current;
        dropTarget.current = { element: null, refusal: null };
        clearPreview();
        if (target.element === null) {
          say(`Release the ${g.tool.label} connector on an element to connect it.`);
          return;
        }
        if (target.refusal !== null) {
          say(target.refusal);
          return;
        }
        e.toolUsed(true);
        e.run({
          op: "createConnector",
          connectorType: g.tool.typeName,
          stereotype: g.tool.stereotype,
          aggregation: g.tool.aggregation,
          directed: g.tool.directed,
          source: g.source.element,
          target: target.element.element,
          diagram: e.diagram,
          waypoints: g.bends.map((p) => whole(p)),
          atY: g.bends.length === 0 ? Math.round(g.at[1]) : null,
        }).then((result) => {
          const created = result?.created.find((c) => c.kind === "connector");
          if (created) {
            e.setSelection({ elements: [], connectors: [created.guid], context: null });
          }
        });
        return;
      }
      case "message": {
        const dy = Math.round(g.current[1] - g.at[1]);
        const y = g.connector.points[0]?.[1];
        if (dy === 0 || y === undefined) {
          clearPreview();
          return;
        }
        keep({ line: g.connector.points.map((p) => [p[0], p[1] + dy] as Pt) });
        // Shift lets it pass other Messages (FR-UML-195).
        e.run({
          op: "moveMessage",
          connector: g.connector.connector,
          y: Math.round(y + dy),
          reorder: g.constrain,
        }).then(settle);
        return;
      }
      case "bend":
        keep({ line: preview.current === null ? linePreview(g.connector, g.waypoints) : null });
        e.run({
          op: "setWaypoints",
          diagram: e.diagram,
          connector: g.connector.connector,
          points: g.waypoints.map((p) => whole(p)),
        }).then(settle);
        return;
      case "link": {
        const target = dropTarget.current;
        dropTarget.current = { element: null, refusal: null };
        clearPreview();
        if (target.element !== null) {
          linkTo(g.source, target.element, g.current);
        } else {
          linkNew(g.source, g.current);
        }
        return;
      }
      case "label": {
        const move = labelMove(g);
        if (move.dx === 0 && move.dy === 0) {
          clearPreview();
          return;
        }
        requestPreview({ objects: [], lines: [], labels: [move] });
        keep({});
        e.run({ op: "moveLabel", diagram: e.diagram, ...move }).then(settle);
        return;
      }
      case "reattach": {
        const target = dropTarget.current;
        dropTarget.current = { element: null, refusal: null };
        clearPreview();
        if (target.element === null) {
          say("Release the connector end on an element to attach it there.");
          return;
        }
        if (target.refusal !== null) {
          say(target.refusal);
          return;
        }
        e.run({
          op: "reattach",
          diagram: e.diagram,
          connector: g.connector.connector,
          end: g.end,
          element: target.element.element,
        });
        return;
      }
    }
  };

  /** A press released without a drag. */
  const click = (e: CanvasEditor, g: Gesture & { kind: "pressed" }) => {
    const hit = g.hit;
    if (hit === null) {
      if (!g.toggle) {
        e.setSelection(EMPTY_SELECTION);
      }
      return;
    }
    if (hit.kind === "quickLinker") {
      linkToward(1, 0);
      return;
    }
    if (hit.kind === "element" && !g.toggle) {
      const wasSelected = g.before.includes(hit.element);
      if (wasSelected && g.before.length > 1) {
        e.setSelection(reduceTo(hit.element));
      }
      // FR-DGM-263: a slow second click on a selected element renames it.
      const previous = lastClick.current;
      const since = g.time - (previous?.time ?? 0);
      lastClick.current = { id: hit.element, time: g.time };
      if (
        wasSelected &&
        previous?.id === hit.element &&
        since > SLOW_CLICK_MIN &&
        since < SLOW_CLICK_MAX &&
        e.editable
      ) {
        lastClick.current = null;
        startRename(hit.element);
      }
      return;
    }
    if (hit.kind === "connector" && g.toggle && g.before.includes(hit.connector) && e.editable) {
      // FR-DGM-512: Ctrl or Shift click on a selected line adds a line point.
      const c = geometry.current?.connectors.find((x) => x.connector === hit.connector);
      if (c) {
        const waypoints = c.waypoints.map((w) => whole(w));
        const drawn = c.points.map((p) => [p[0], p[1]] as Pt);
        waypoints.splice(bendInsertIndex(drawn, c.waypoints, hit.segment), 0, whole(g.at));
        e.run({
          op: "setWaypoints",
          diagram: e.diagram,
          connector: c.connector,
          points: waypoints,
        });
      }
    }
  };

  const cancelGesture = () => {
    gesture.current = null;
    dropTarget.current = { element: null, refusal: null };
    setDragging(false);
    clearPreview();
  };

  // ---- Hover cursor ----------------------------------------------------

  const hoverTimer = useRef(0);
  /** S is held: arrow keys add to the selection (FR-DGM-334). */
  const keepHeld = useRef(false);
  /** The diagram point under the pointer, for pasting where it is. */
  const hoverPoint = useRef<Pt | null>(null);
  const onHover = (event: PointerEvent<HTMLDivElement>) => {
    if (menu !== null) {
      // A paste from the context menu goes where the menu was opened.
      return;
    }
    hoverPoint.current = pointAt(event.clientX, event.clientY);
    const e = editorRef.current;
    if (e === null || spaceHeld) {
      return;
    }
    if (e.armed !== null) {
      setCursor(e.armed.tool.kind === "element" ? "is-placing" : "is-connecting");
      return;
    }
    const at = pointAt(event.clientX, event.clientY);
    window.clearTimeout(hoverTimer.current);
    hoverTimer.current = window.setTimeout(() => {
      canvasApi
        .hit(e.diagram, at[0], at[1], view.current.zoom, selectedIds(e.selection))
        .then((hit) => {
          if (gesture.current !== null) {
            return;
          }
          if (!e.editable) {
            setCursor("");
          } else if (hit?.kind === "handle") {
            setCursor(`is-${handleCursor(hit.handle)}`);
          } else if (hit?.kind === "bendPoint" || hit?.kind === "lineEnd") {
            setCursor("is-move");
          } else if (hit?.kind === "element" && e.selection.elements.includes(hit.element)) {
            setCursor("is-move");
          } else {
            setCursor("");
          }
        })
        .catch(() => {});
    }, 12);
  };

  // ---- Keyboard --------------------------------------------------------

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.target !== event.currentTarget) {
      return;
    }
    const e = editorRef.current;
    if (event.key === "Escape") {
      if (gesture.current !== null) {
        event.preventDefault();
        cancelGesture();
        return;
      }
      if (e?.armed) {
        event.preventDefault();
        e.toolUsed(false);
        return;
      }
      if (e && !isEmpty(e.selection)) {
        event.preventDefault();
        e.setSelection(EMPTY_SELECTION);
        return;
      }
    }
    if (event.key === " ") {
      event.preventDefault();
      setSpaceHeld(true);
      return;
    }
    const arrows: Record<string, Pt> = {
      ArrowLeft: [-1, 0],
      ArrowRight: [1, 0],
      ArrowUp: [0, -1],
      ArrowDown: [0, 1],
    };
    const d = arrows[event.key];
    if (d !== undefined && e !== null && e.selection.elements.length > 0 && e.editable) {
      if (event.shiftKey && event.ctrlKey && !event.altKey) {
        event.preventDefault();
        linkToward(d[0], d[1]);
        return;
      }
      if (event.shiftKey && !event.ctrlKey && !event.altKey) {
        // FR-DGM-348: Shift+Arrow moves the selection by one pixel.
        event.preventDefault();
        nudge(d[0], d[1], false);
        return;
      }
      if (event.ctrlKey && !event.shiftKey && !event.altKey) {
        // FR-DGM-360: Ctrl+Arrow makes the selection wider, narrower,
        // taller or shorter.
        event.preventDefault();
        nudge(d[0], d[1], true);
        return;
      }
    }
    if (event.ctrlKey || event.altKey || event.metaKey) {
      return;
    }
    if (event.key === "Insert" && !event.shiftKey && e !== null) {
      // FR-DGM-239: the Toolbox Shortcut menu at the pointer.
      event.preventDefault();
      const at =
        hoverPoint.current ??
        pointAt(
          (hostRef.current?.getBoundingClientRect().left ?? 0) + surface.current.css.width / 2,
          (hostRef.current?.getBoundingClientRect().top ?? 0) + surface.current.css.height / 2,
        );
      toolboxMenu(at);
      return;
    }
    if (event.key === "s" || event.key === "S") {
      // FR-DGM-334: S keeps the selection while arrows move on.
      keepHeld.current = true;
      return;
    }
    if (d !== undefined && e !== null && !isEmpty(e.selection) && !event.shiftKey) {
      // FR-DGM-333, FR-DGM-337: arrows select the next element in that
      // direction, or the next connector.
      event.preventDefault();
      const from =
        e.selection.context ?? e.selection.elements.at(-1) ?? e.selection.connectors.at(-1);
      if (from === undefined) {
        return;
      }
      const keep = keepHeld.current;
      canvasApi
        .neighbour(e.diagram, from, d[0], d[1])
        .then((next) => {
          if (next === null) {
            return;
          }
          const isConnector = e.selection.connectors.includes(from);
          if (isConnector) {
            e.setSelection({ elements: [], connectors: [next], context: null });
          } else if (keep) {
            const elements = e.selection.elements.includes(next)
              ? e.selection.elements
              : [...e.selection.elements, next];
            e.setSelection({ elements, connectors: e.selection.connectors, context: next });
          } else {
            e.setSelection(reduceTo(next));
          }
        })
        .catch(() => {});
      return;
    }
    const { width, height } = surface.current.css;
    const page = Math.max(ARROW_STEP, height * 0.9);
    const step = event.shiftKey ? ARROW_STEP * 5 : ARROW_STEP;
    const z = view.current.zoom;
    const c = contentRef.current;
    let next: Viewport;
    switch (event.key) {
      case "ArrowLeft":
        next = panBy(view.current, step, 0);
        break;
      case "ArrowRight":
        next = panBy(view.current, -step, 0);
        break;
      case "ArrowUp":
        next = panBy(view.current, 0, step);
        break;
      case "ArrowDown":
        next = panBy(view.current, 0, -step);
        break;
      case "PageUp":
        next = panBy(view.current, 0, page);
        break;
      case "PageDown":
        next = panBy(view.current, 0, -page);
        break;
      case "Home":
        next = { zoom: z, x: -c.x * z, y: -c.y * z };
        break;
      case "End":
        next = {
          zoom: z,
          x: Math.min(-c.x * z, width - (c.x + c.width) * z),
          y: Math.min(-c.y * z, height - (c.y + c.height) * z),
        };
        break;
      default:
        return;
    }
    event.preventDefault();
    setView(next);
  };

  const onKeyUp = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === " ") {
      setSpaceHeld(false);
    }
    if (event.key === "s" || event.key === "S") {
      keepHeld.current = false;
    }
  };

  // ---- Context menu ----------------------------------------------------

  const menuEntries = (e: CanvasEditor, s: Selection, hit: CanvasHit | null): MenuEntry[] => {
    const command = (id: string, label: string, enabled: true | string = true): MenuEntry => ({
      kind: "item",
      label,
      keys: e.keysFor(id),
      enabled,
      run: () => e.runCommand(id),
    });
    const writable: true | string = e.editable ? true : "The project is open read only.";
    const properties: MenuEntry = {
      kind: "item",
      label: "Properties",
      keys: e.keysFor("workbench.showInspector"),
      run: () => e.showProperties(),
    };
    const action = (label: string, enabled: true | string, run: () => void): MenuEntry => ({
      kind: "item",
      label,
      keys: [],
      enabled,
      run,
    });
    const pasteMenu: MenuEntry = {
      kind: "submenu",
      label: "Paste",
      entries: [
        command(
          "edit.paste",
          "Element(s) as Link",
          e.canPaste ? writable : "Copy or cut elements first.",
        ),
        command(
          "edit.pasteAsNew",
          "Element(s) as New...",
          e.canPaste ? writable : "Copy or cut elements first.",
        ),
      ],
    };
    if (hit === null) {
      return [
        pasteMenu,
        { kind: "divider" },
        command("edit.selectAll", "Select All"),
        { kind: "divider" },
        command("diagram.zoomToFit", "Fit to View"),
        command("diagram.zoomTo100", "Zoom to 100%"),
        { kind: "divider" },
        command("diagram.layout", "Layout Diagram", writable),
        { kind: "divider" },
        { ...properties, label: "Diagram Properties" },
      ];
    }
    const lines = geometry.current?.connectors ?? [];
    const messages =
      s.connectors.length > 0 &&
      s.elements.length === 0 &&
      s.connectors.every((id) => {
        const line = lines.find((l) => l.connector === id);
        return line !== undefined && isSequenceMessage(e.diagramType, line);
      });
    if (messages) {
      // A Message has no line style or labels of its own to change; it
      // belongs to the diagram, so taking it off deletes it.
      return [
        command(
          "edit.rename",
          "Edit Name",
          s.connectors.length === 1 ? writable : "Select one message.",
        ),
        { kind: "divider" },
        command(
          "edit.removeFromDiagram",
          s.connectors.length === 1 ? "Delete Message" : "Delete Messages",
          writable,
        ),
        { kind: "divider" },
        properties,
      ];
    }
    if (s.connectors.length > 0 && s.elements.length === 0) {
      const one = s.connectors.length === 1 ? writable : "Select one connector.";
      const style = (id: string, label: string) =>
        command(`diagram.lineStyle.${id}`, label, writable);
      return [
        command("edit.rename", "Edit Name", one),
        {
          kind: "submenu",
          label: "Line Style",
          entries: [
            style("direct", "Direct"),
            style("autoRouting", "Auto Routing"),
            style("customLine", "Custom Line"),
            { kind: "divider" },
            style("treeVertical", "Tree Style Vertical"),
            style("treeHorizontal", "Tree Style Horizontal"),
            style("lateralVertical", "Lateral Vertical"),
            style("lateralHorizontal", "Lateral Horizontal"),
            { kind: "divider" },
            style("orthogonalSquare", "Orthogonal Square"),
            style("orthogonalRounded", "Orthogonal Rounded"),
          ],
        },
        command("diagram.reverseConnector", "Reverse Direction", one),
        {
          kind: "submenu",
          label: "Labels",
          entries: [
            ...(hit.kind === "label"
              ? [
                  action("Hide This Label", writable, () =>
                    e.run({
                      op: "setLabelVisibility",
                      diagram: e.diagram,
                      connectors: [hit.connector],
                      slot: hit.slot,
                      hidden: true,
                    }),
                  ),
                  action("Reset Label Position", writable, () =>
                    e.run({
                      op: "resetLabel",
                      diagram: e.diagram,
                      connector: hit.connector,
                      slot: hit.slot,
                    }),
                  ),
                  { kind: "divider" } as MenuEntry,
                ]
              : []),
            action("Hide All Labels", writable, () =>
              e.run({
                op: "setLabelVisibility",
                diagram: e.diagram,
                connectors: s.connectors,
                slot: null,
                hidden: true,
              }),
            ),
            action("Show All Labels", writable, () =>
              e.run({
                op: "setLabelVisibility",
                diagram: e.diagram,
                connectors: s.connectors,
                slot: null,
                hidden: false,
              }),
            ),
          ],
        },
        { kind: "divider" },
        command("edit.removeFromDiagram", "Hide Connector", writable),
        command("edit.deleteFromModel", "Delete Connector from Model", writable),
        { kind: "divider" },
        properties,
      ];
    }
    const many = !e.editable
      ? writable
      : s.elements.length > 1
        ? true
        : "Select two or more elements.";
    return [
      command(
        "edit.rename",
        "Edit Name",
        s.elements.length === 1 ? writable : "Select one element.",
      ),
      { kind: "divider" },
      command("edit.cut", "Cut", writable),
      command("edit.copy", "Copy"),
      command("edit.duplicate", "Duplicate", writable),
      pasteMenu,
      { kind: "divider" },
      {
        kind: "submenu",
        label: "Z-Order",
        entries: [
          command("diagram.bringForward", "Bring Forward", writable),
          command("diagram.sendBackward", "Send Backward", writable),
          command("diagram.bringToTop", "Bring to Top", writable),
          command("diagram.sendToBottom", "Send to Bottom", writable),
        ],
      },
      {
        kind: "submenu",
        label: "Align",
        entries: [
          command("diagram.alignLeft", "Align Left", many),
          command("diagram.alignRight", "Align Right", many),
          command("diagram.alignTop", "Align Top", many),
          command("diagram.alignBottom", "Align Bottom", many),
          { kind: "divider" },
          command("diagram.alignCentersVertically", "Align Centers Vertically", many),
          command("diagram.alignCentersHorizontally", "Align Centers Horizontally", many),
          { kind: "divider" },
          command("diagram.sameWidth", "Same Width", many),
          command("diagram.sameHeight", "Same Height", many),
          command("diagram.sameSize", "Same Height and Width", many),
        ],
      },
      command("diagram.layoutSelection", "Layout Selected Elements", many),
      { kind: "divider" },
      command("edit.removeFromDiagram", "Delete from Diagram", writable),
      command("edit.deleteFromModel", "Delete from Model", writable),
      { kind: "divider" },
      command("edit.locateInBrowser", "Find in Browser"),
      properties,
    ];
  };

  const onContextMenu = (event: MouseEvent<HTMLDivElement>) => {
    event.preventDefault();
    const e = editorRef.current;
    if (e === null || gesture.current !== null) {
      return;
    }
    const { clientX, clientY } = event;
    const at = pointAt(clientX, clientY);
    hoverPoint.current = at;
    canvasApi
      .hit(e.diagram, at[0], at[1], view.current.zoom, selectedIds(e.selection))
      .then((hit) => {
        let s = e.selection;
        if (hit?.kind === "element" || hit?.kind === "handle" || hit?.kind === "quickLinker") {
          // A right click on a selected element makes it the context element
          // (FR-DGM-328); on another element it selects that element.
          s = s.elements.includes(hit.element)
            ? { ...s, context: hit.element }
            : reduceTo(hit.element);
        } else if (hit !== null) {
          s = s.connectors.includes(hit.connector)
            ? s
            : { elements: [], connectors: [hit.connector], context: null };
        } else {
          s = EMPTY_SELECTION;
        }
        e.setSelection(s);
        setMenu({ x: clientX, y: clientY, entries: menuEntries(e, s, hit) });
      })
      .catch(() => {});
  };

  const panCursor = dragging ? "is-panning" : spaceHeld ? "is-pan-ready" : cursor;

  return (
    <div
      ref={hostRef}
      className={`diagram-canvas ${panCursor}`}
      role="application"
      aria-roledescription="diagram"
      aria-label={label}
      // biome-ignore lint/a11y/noNoninteractiveTabindex: the diagram view takes keyboard focus for panning, zoom and editing keys.
      tabIndex={0}
      data-diagram-view=""
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerLeave={() => {
        if (menu === null) {
          hoverPoint.current = null;
        }
      }}
      onPointerCancel={(event) => {
        if (gesture.current !== null && gesture.current.pointer === event.pointerId) {
          cancelGesture();
        }
      }}
      onDoubleClick={() => editorRef.current?.showProperties()}
      onContextMenu={onContextMenu}
      onKeyDown={onKeyDown}
      onKeyUp={onKeyUp}
      onBlur={() => setSpaceHeld(false)}
      // The middle button would otherwise start the browser's autoscroll.
      onAuxClick={(event) => event.preventDefault()}
    >
      <canvas ref={canvasRef} className="diagram-canvas__surface" />
      <canvas ref={overlayRef} className="diagram-canvas__overlay" />
      <Scrollbar
        thumb={hThumb}
        horizontal
        onDrag={(delta) => scrollBy(delta, 0)}
        onPage={(direction) => scrollBy(direction * surface.current.css.width * 0.9, 0, true)}
      />
      <Scrollbar
        thumb={vThumb}
        horizontal={false}
        onDrag={(delta) => scrollBy(0, delta)}
        onPage={(direction) => scrollBy(0, direction * surface.current.css.height * 0.9, true)}
      />
      {panZoom ? (
        <PanZoom
          canvas={overviewRef}
          onCenter={(x, y) => centreOn(x, y)}
          onZoom={(zoom) => {
            const { width, height } = surface.current.css;
            setView(zoomAround(view.current, zoom, width / 2, height / 2));
          }}
          onFit={() => setView(fitView(contentRef.current, surface.current.css))}
          zoom={zoomKey}
          onClose={() => setPanZoom(false)}
        />
      ) : null}
      {finding !== null ? (
        <FindBar
          finding={finding}
          onText={(text) => {
            const e = editorRef.current;
            if (e === null) {
              return;
            }
            setFinding({ text, matches: [], index: -1 });
            canvasApi
              .find(e.diagram, text)
              .then((found) => {
                const matches = [
                  ...found.elements.map((id) => ({ id, connector: false })),
                  ...found.connectors.map((id) => ({ id, connector: true })),
                ];
                setFinding((f) => (f !== null && f.text === text ? { ...f, matches } : f));
              })
              .catch(() => {});
          }}
          onStep={(forward) => {
            const f = finding;
            const e = editorRef.current;
            if (f === null || e === null || f.matches.length === 0) {
              return;
            }
            const n = f.matches.length;
            const index =
              f.index < 0 ? (forward ? 0 : n - 1) : (f.index + (forward ? 1 : n - 1)) % n;
            const match = f.matches[index];
            if (match === undefined) {
              return;
            }
            setFinding({ ...f, index });
            e.setSelection(
              match.connector
                ? { elements: [], connectors: [match.id], context: null }
                : reduceTo(match.id),
            );
            reveal(match.id);
          }}
          onClose={() => {
            setFinding(null);
            hostRef.current?.focus();
          }}
        />
      ) : null}
      {renaming !== null ? (
        <InlineName renaming={renaming} view={view.current} onCommit={commitRename} />
      ) : null}
      {menu !== null ? (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          entries={menu.entries}
          label="Diagram"
          onClose={() => setMenu(null)}
        />
      ) : null}
    </div>
  );
}

/** The in-place name editor over an element or connector label. */
function InlineName({
  renaming,
  view,
  onCommit,
}: {
  renaming: Renaming;
  view: Viewport;
  onCommit: (value: string | null) => void;
}) {
  const input = useRef<HTMLInputElement>(null);
  const done = useRef(false);
  useEffect(() => {
    input.current?.focus();
    input.current?.select();
  }, []);
  const commit = (value: string | null) => {
    if (!done.current) {
      done.current = true;
      onCommit(value);
    }
  };
  return (
    <input
      ref={input}
      className="inline-name"
      aria-label="Name"
      defaultValue={renaming.value}
      spellCheck={false}
      style={{
        left: view.x + renaming.box.x * view.zoom,
        top: view.y + renaming.box.y * view.zoom,
        width: Math.max(80, renaming.box.w * view.zoom),
        height: Math.max(22, renaming.box.h * view.zoom),
      }}
      onPointerDown={(event) => event.stopPropagation()}
      onKeyDown={(event) => {
        event.stopPropagation();
        if (event.key === "Enter") {
          event.preventDefault();
          commit(event.currentTarget.value);
        } else if (event.key === "Escape") {
          event.preventDefault();
          commit(null);
        }
      }}
      onBlur={(event) => commit(event.currentTarget.value)}
    />
  );
}

/** Find in Diagram: a field over the view, with the match count. */
function FindBar({
  finding,
  onText,
  onStep,
  onClose,
}: {
  finding: { text: string; matches: unknown[]; index: number };
  onText: (text: string) => void;
  onStep: (forward: boolean) => void;
  onClose: () => void;
}) {
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => {
    input.current?.focus();
    input.current?.select();
  }, []);
  const n = finding.matches.length;
  return (
    <form
      className="find-bar"
      aria-label="Find in diagram"
      onPointerDown={(event) => event.stopPropagation()}
      onSubmit={(event) => {
        event.preventDefault();
        onStep(true);
      }}
    >
      <input
        ref={input}
        className="input"
        aria-label="Find in diagram"
        placeholder="Find in diagram"
        value={finding.text}
        spellCheck={false}
        onChange={(event) => onText(event.target.value)}
        onKeyDown={(event) => {
          event.stopPropagation();
          if (event.key === "Enter") {
            event.preventDefault();
            onStep(!event.shiftKey);
          } else if (event.key === "Escape") {
            event.preventDefault();
            onClose();
          }
        }}
      />
      <span className="find-bar__count" role="status">
        {finding.text.trim() === ""
          ? ""
          : n === 0
            ? "No matches"
            : finding.index < 0
              ? `${n} ${n === 1 ? "match" : "matches"}`
              : `${finding.index + 1} of ${n}`}
      </span>
      <button
        type="button"
        className="icon-button"
        aria-label="Previous match"
        onClick={() => onStep(false)}
      >
        &#8593;
      </button>
      <button
        type="button"
        className="icon-button"
        aria-label="Next match"
        onClick={() => onStep(true)}
      >
        &#8595;
      </button>
      <button type="button" className="icon-button" aria-label="Close find" onClick={onClose}>
        &#215;
      </button>
    </form>
  );
}

/** A scrollbar of the diagram view; the thumb is placed by the frame loop. */
function Scrollbar({
  thumb,
  horizontal,
  onDrag,
  onPage,
}: {
  thumb: React.RefObject<HTMLDivElement | null>;
  horizontal: boolean;
  /** A drag by a share of the track. */
  onDrag: (share: number) => void;
  /** A click on the track before (-1) or after (1) the thumb. */
  onPage: (direction: 1 | -1) => void;
}) {
  const from = useRef<number | null>(null);
  const axis = (event: React.PointerEvent) => (horizontal ? event.clientX : event.clientY);
  return (
    <div
      className={`scrollbar scrollbar--${horizontal ? "h" : "v"}`}
      aria-hidden="true"
      onPointerDown={(event) => {
        event.stopPropagation();
        event.preventDefault();
        const t = thumb.current?.getBoundingClientRect();
        if (t === undefined) {
          return;
        }
        const at = axis(event);
        const start = horizontal ? t.left : t.top;
        const end = horizontal ? t.right : t.bottom;
        if (at < start || at > end) {
          onPage(at < start ? -1 : 1);
          return;
        }
        event.currentTarget.setPointerCapture(event.pointerId);
        from.current = at;
      }}
      onPointerMove={(event) => {
        if (from.current === null) {
          return;
        }
        const track = event.currentTarget.getBoundingClientRect();
        const length = horizontal ? track.width : track.height;
        const at = axis(event);
        onDrag((at - from.current) / Math.max(1, length));
        from.current = at;
      }}
      onPointerUp={() => {
        from.current = null;
      }}
    >
      <div ref={thumb} className="scrollbar__thumb" />
    </div>
  );
}

/** The Pan & Zoom window (FR-DGM-169, FR-DGM-170). */
function PanZoom({
  canvas,
  zoom,
  onCenter,
  onZoom,
  onFit,
  onClose,
}: {
  canvas: React.RefObject<HTMLCanvasElement | null>;
  zoom: number;
  onCenter: (x: number, y: number) => void;
  onZoom: (zoom: number) => void;
  onFit: () => void;
  onClose: () => void;
}) {
  const dragging = useRef(false);
  const at = (event: React.PointerEvent<HTMLCanvasElement>) => {
    const r = event.currentTarget.getBoundingClientRect();
    onCenter(event.clientX - r.left, event.clientY - r.top);
  };
  const percent = Math.round(zoom * 100);
  return (
    <section
      className="panzoom"
      aria-label="Pan and Zoom"
      onPointerDown={(event) => event.stopPropagation()}
      onWheel={(event) => event.stopPropagation()}
    >
      <div className="panzoom__bar">
        <span className="panzoom__title">Pan &amp; Zoom</span>
        <button
          type="button"
          className="icon-button"
          aria-label="Zoom out"
          onClick={() => onZoom(zoom / 1.1)}
        >
          &#8722;
        </button>
        <input
          type="range"
          className="panzoom__slider"
          aria-label="Zoom"
          min={10}
          max={400}
          value={percent}
          onChange={(event) => onZoom(Number(event.target.value) / 100)}
        />
        <button
          type="button"
          className="icon-button"
          aria-label="Zoom in"
          onClick={() => onZoom(zoom * 1.1)}
        >
          +
        </button>
        <button type="button" className="icon-button" aria-label="Zoom to fit" onClick={onFit}>
          Fit
        </button>
        <button
          type="button"
          className="icon-button"
          aria-label="Zoom to 100%"
          onClick={() => onZoom(1)}
        >
          1:1
        </button>
        <button
          type="button"
          className="icon-button"
          aria-label="Close Pan and Zoom"
          onClick={onClose}
        >
          &#215;
        </button>
      </div>
      <canvas
        ref={canvas}
        className="panzoom__view"
        onPointerDown={(event) => {
          event.currentTarget.setPointerCapture(event.pointerId);
          dragging.current = true;
          at(event);
        }}
        onPointerMove={(event) => {
          if (dragging.current) {
            at(event);
          }
        }}
        onPointerUp={() => {
          dragging.current = false;
        }}
      />
    </section>
  );
}
