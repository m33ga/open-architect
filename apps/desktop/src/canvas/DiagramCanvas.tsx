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
  SelectionGeometry,
  Tool,
} from "../bindings/canvas";
import { canvasApi, projectApi } from "../bridge";
import { ContextMenu, type MenuEntry } from "../components/ContextMenu";
import type { DiagramControls } from "../shell/commands";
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
import { EMPTY_OVERLAY, type OverlayState, overlayColors, paintOverlay } from "./overlay";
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
  | (Press & {
      kind: "reattach";
      connector: ConnectorGeometry;
      end: "source" | "target";
      current: Pt;
    });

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
  const gesture = useRef<Gesture | null>(null);
  const lastMove = useRef<Pt | null>(null);
  const overlay = useRef<OverlayState>(EMPTY_OVERLAY);
  const dropTarget = useRef<DropTarget>({ element: null, refusal: null });
  const [spaceHeld, setSpaceHeld] = useState(false);
  const [dragging, setDragging] = useState(false);
  const [cursor, setCursor] = useState("");
  const [menu, setMenu] = useState<{ x: number; y: number; entries: MenuEntry[] } | null>(null);
  const [renaming, setRenaming] = useState<Renaming | null>(null);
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
      const ctx = target?.getContext("2d");
      if (ctx && target) {
        paintOverlay(ctx, v, ratio, overlay.current, overlayColors(target));
      }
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

  useLayoutEffect(() => {
    renderer.current?.setDiagram(diagram.canvas);
    // A new rendering shows the committed change, so previews end.
    if (gesture.current === null) {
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
  }, [diagram, paint]);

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
          setOverlay({ selection: g, context: contextId });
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
    ]).then(([geo, info]) => {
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
          (a && b ? { x: (a[0] + b[0]) / 2 - 60, y: (a[1] + b[1]) / 2 - 22, w: 120, h: 20 } : null);
      }
      if (box !== null) {
        setRenaming({ id: target, box, value: info.name });
      }
    });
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
  // Re-created on every render so the closures see the current state.
  useEffect(() => {
    const centre = () => ({ x: surface.current.css.width / 2, y: surface.current.css.height / 2 });
    onControls({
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
      rename: () => startRename(),
      nudge,
    });
  });
  useEffect(() => () => onControls(null), [onControls]);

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
    setOverlay({ ghosts: g.boxes.map((b) => moved(b, offset)), dragging: true });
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
        canvasApi.selection(e.diagram, ids, view.current.zoom).then((geo) => {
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
        });
        return;
      }
      case "handle": {
        const element = geometry.current?.elements.find((el) => el.element === hit.element);
        gesture.current = element
          ? { ...base, kind: "resize", element, handle: hit.handle, current: g.at }
          : null;
        return;
      }
      case "lineEnd": {
        const connector = lineOf(hit.connector);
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
        const waypoints = connector.waypoints.map((w) => [w[0], w[1]] as Pt);
        const drawn = connector.points.map((p) => [p[0], p[1]] as Pt);
        const index = bendInsertIndex(drawn, waypoints, hit.segment);
        waypoints.splice(index, 0, g.at);
        gesture.current = { ...base, kind: "bend", connector, index, waypoints };
        return;
      }
      case "label":
        gesture.current = null;
        return;
    }
  };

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
          setOverlay({
            ghosts: [resized(g.element, g.handle, at[0] - g.at[0], at[1] - g.at[1], e.grid)],
            dragging: true,
          });
        }
        return;
      case "band":
        g.current = at;
        setOverlay({ band: band(g.at, at) });
        return;
      case "connect":
        g.current = at;
        setOverlay({ line: [center(g.source.rect), ...g.bends, at] });
        trackTarget(at, g.source.element, true, g.tool.typeName, g.tool.stereotype ?? "");
        return;
      case "bend": {
        const grid = e?.grid ?? { snap: false, size: 1 };
        g.waypoints[g.index] = [snapValue(at[0], grid), snapValue(at[1], grid)];
        setOverlay({ line: linePreview(g.connector, g.waypoints), dragging: true });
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
      canvasApi.elementAt(e.diagram, at[0], at[1], []).then((source) => {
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
      });
      return;
    }
    const pending: Gesture & { kind: "pressing" } = { ...press, kind: "pressing", released: false };
    gesture.current = pending;
    const before = selectedIds(e.selection);
    canvasApi.hit(e.diagram, at[0], at[1], view.current.zoom, before).then((hit) => {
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
        const addsBend = hit.kind === "connector" && press.toggle && before.includes(hit.connector);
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
    });
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const g = gesture.current;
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

  const clearPreview = () =>
    setOverlay({
      ghosts: [],
      line: null,
      band: null,
      target: null,
      refused: false,
      dragging: false,
    });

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
    const settle = (ok: boolean) => {
      if (!ok) {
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
          .then((items) => e.setSelection(bandSelect(e.selection, items, g.toggle)));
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
        keep({ ghosts });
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
        }).then((r) => settle(r !== null));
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
        keep({ ghosts: [box] });
        e.run({
          op: "moveObjects",
          diagram: e.diagram,
          name: "Resize element",
          objects: [{ element: g.element.element, x: box.x, y: box.y, w: box.w, h: box.h }],
        }).then((result) => settle(result !== null));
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
        }).then((result) => {
          const created = result?.created.find((c) => c.kind === "connector");
          if (created) {
            e.setSelection({ elements: [], connectors: [created.guid], context: null });
          }
        });
        return;
      }
      case "bend":
        keep({ line: linePreview(g.connector, g.waypoints) });
        e.run({
          op: "setWaypoints",
          diagram: e.diagram,
          connector: g.connector.connector,
          points: g.waypoints.map((p) => whole(p)),
        }).then((result) => settle(result !== null));
        return;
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
  const onHover = (event: PointerEvent<HTMLDivElement>) => {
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
    if (hit === null) {
      return [
        command("edit.selectAll", "Select All"),
        { kind: "divider" },
        command("diagram.zoomToFit", "Fit to View"),
        command("diagram.zoomTo100", "Zoom to 100%"),
        { kind: "divider" },
        { ...properties, label: "Diagram Properties" },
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
    canvasApi
      .hit(e.diagram, at[0], at[1], view.current.zoom, selectedIds(e.selection))
      .then((hit) => {
        let s = e.selection;
        if (hit?.kind === "element" || hit?.kind === "handle") {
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
      });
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
