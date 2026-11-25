// The diagram view: paints a prepared display list on an endless sheet of
// its paper and handles zoom and pan (FR-DGM-157 to FR-DGM-164, FR-VIS-047).
// The view state lives in a ref and is painted in an animation frame, so
// panning and zooming never re-render React components.

import {
  type KeyboardEvent,
  type PointerEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import type { DiagramControls } from "../shell/commands";
import type { CanvasDiagram } from "./paint";
import {
  clampPan,
  deviceTransform,
  fitView,
  INITIAL_VIEW,
  panBy,
  type Size,
  stepZoom,
  type Viewport,
  wheelZoomFactor,
  zoomAround,
} from "./viewport";
import { ViewRenderer } from "./viewRenderer";

/** Keyboard panning step in CSS pixels (FR-DGM-157). */
const ARROW_STEP = 40;

/** The canvas size in device pixels and the device pixel ratio. */
interface Surface {
  css: Size;
  devicePixels: Size;
  ratio: number;
}

interface Props {
  diagram: CanvasDiagram;
  /** Accessible name, for example the diagram name. */
  label: string;
  /** The view to start with; `null` opens at 100 percent at the top left. */
  initialView: Viewport | null;
  /** Called after every zoom or pan. */
  onViewChange: (view: Viewport) => void;
  /** Receives the zoom controls while the view is mounted, then `null`. */
  onControls: (controls: DiagramControls | null) => void;
}

/** An interactive diagram view filling its container. */
export function DiagramCanvas({ diagram, label, initialView, onViewChange, onControls }: Props) {
  const hostRef = useRef<HTMLDivElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const view = useRef<Viewport>(initialView ?? INITIAL_VIEW);
  const surface = useRef<Surface>({
    css: { width: 0, height: 0 },
    devicePixels: { width: 0, height: 0 },
    ratio: 1,
  });
  const frame = useRef(0);
  const drag = useRef<{ pointer: number; x: number; y: number } | null>(null);
  const [spaceHeld, setSpaceHeld] = useState(false);
  const [dragging, setDragging] = useState(false);
  const notify = useRef(onViewChange);
  notify.current = onViewChange;

  const renderer = useRef<ViewRenderer | null>(null);
  const latestDiagram = useRef(diagram);
  latestDiagram.current = diagram;

  const paint = useCallback(() => {
    if (frame.current !== 0) {
      return;
    }
    frame.current = requestAnimationFrame(() => {
      frame.current = 0;
      renderer.current?.draw(deviceTransform(view.current, surface.current.ratio));
    });
  }, []);

  useLayoutEffect(() => {
    const canvas = canvasRef.current;
    if (canvas === null) {
      return;
    }
    const created = new ViewRenderer(canvas, latestDiagram.current, paint);
    renderer.current = created;
    return () => {
      created.dispose();
      renderer.current = null;
    };
  }, [paint]);

  useLayoutEffect(() => {
    renderer.current?.setDiagram(diagram);
    paint();
  }, [diagram, paint]);

  const setView = useCallback(
    (next: Viewport) => {
      const clamped = clampPan(next, diagram, surface.current.css);
      view.current = clamped;
      paint();
      notify.current(clamped);
    },
    [diagram, paint],
  );

  // Keep the canvas backing store at exactly the device pixel size of its box.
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
      canvas.width = devicePixels.width;
      canvas.height = devicePixels.height;
      canvas.style.width = `${devicePixels.width / ratio}px`;
      canvas.style.height = `${devicePixels.height / ratio}px`;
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

  // A new rendering (another profile, for example) keeps the view.
  useEffect(() => {
    setView(view.current);
  }, [setView]);

  useEffect(
    () => () => {
      cancelAnimationFrame(frame.current);
      frame.current = 0;
    },
    [],
  );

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
      fit: () => setView(fitView(diagram, surface.current.css)),
    });
    return () => onControls(null);
  }, [diagram, onControls, setView]);

  // Wheel: pan, Shift+wheel pans sideways, Ctrl+wheel zooms at the pointer.
  // Registered by hand because React's wheel listener cannot prevent the
  // page zoom.
  useEffect(() => {
    const host = hostRef.current;
    if (host === null) {
      return;
    }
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
      } else if (event.shiftKey && event.deltaX === 0) {
        setView(panBy(view.current, -event.deltaY * unit, 0));
      } else {
        setView(panBy(view.current, -event.deltaX * unit, -event.deltaY * unit));
      }
    };
    host.addEventListener("wheel", onWheel, { passive: false });
    return () => host.removeEventListener("wheel", onWheel);
  }, [setView]);

  const onPointerDown = (event: PointerEvent<HTMLDivElement>) => {
    const middle = event.button === 1;
    if (middle && (event.ctrlKey || event.metaKey)) {
      // FR-DGM-164: Ctrl+middle click returns to 100 percent.
      event.preventDefault();
      const box = event.currentTarget.getBoundingClientRect();
      setView(zoomAround(view.current, 1, event.clientX - box.left, event.clientY - box.top));
      return;
    }
    if (middle || (event.button === 0 && spaceHeld)) {
      event.preventDefault();
      event.currentTarget.focus();
      event.currentTarget.setPointerCapture(event.pointerId);
      drag.current = { pointer: event.pointerId, x: event.clientX, y: event.clientY };
      setDragging(true);
    }
  };

  const onPointerMove = (event: PointerEvent<HTMLDivElement>) => {
    const current = drag.current;
    if (current === null || current.pointer !== event.pointerId) {
      return;
    }
    drag.current = { ...current, x: event.clientX, y: event.clientY };
    setView(panBy(view.current, event.clientX - current.x, event.clientY - current.y));
  };

  const endDrag = (event: PointerEvent<HTMLDivElement>) => {
    if (drag.current?.pointer === event.pointerId) {
      drag.current = null;
      setDragging(false);
    }
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.ctrlKey || event.altKey || event.metaKey) {
      return;
    }
    const { width, height } = surface.current.css;
    const page = Math.max(ARROW_STEP, height * 0.9);
    const step = event.shiftKey ? ARROW_STEP * 5 : ARROW_STEP;
    const z = view.current.zoom;
    if (event.key === " ") {
      event.preventDefault();
      setSpaceHeld(true);
      return;
    }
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
        next = { zoom: z, x: 0, y: 0 };
        break;
      case "End":
        next = {
          zoom: z,
          x: Math.min(0, width - diagram.width * z),
          y: Math.min(0, height - diagram.height * z),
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

  const cursor = dragging ? "is-panning" : spaceHeld ? "is-pan-ready" : "";

  return (
    <div
      ref={hostRef}
      className={`diagram-canvas ${cursor}`}
      role="application"
      aria-roledescription="diagram"
      aria-label={label}
      // biome-ignore lint/a11y/noNoninteractiveTabindex: the diagram view takes keyboard focus for panning and zoom keys.
      tabIndex={0}
      data-diagram-view=""
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={endDrag}
      onPointerCancel={endDrag}
      onKeyDown={onKeyDown}
      onKeyUp={onKeyUp}
      onBlur={() => setSpaceHeld(false)}
      // The middle button would otherwise start the browser's autoscroll.
      onAuxClick={(event) => event.preventDefault()}
    >
      <canvas ref={canvasRef} className="diagram-canvas__surface" />
    </div>
  );
}
