// A small, static picture of a whole diagram, fitted into its box.

import { useLayoutEffect, useRef } from "react";
import { diagramContext } from "./browser";
import { type CanvasDiagram, paintDiagram } from "./paint";
import { deviceTransform, fitView } from "./viewport";

/** Space around the fitted diagram, in CSS pixels. */
const PADDING = 10;

/** Paints `diagram` scaled to fit, never above 100 percent. */
export function DiagramPreview({ diagram }: { diagram: CanvasDiagram }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useLayoutEffect(() => {
    const canvas = canvasRef.current;
    const box = canvas?.parentElement;
    if (canvas === null || box === null || box === undefined) {
      return;
    }
    const draw = () => {
      const ratio = window.devicePixelRatio || 1;
      const size = { width: box.clientWidth, height: box.clientHeight };
      canvas.width = Math.round(size.width * ratio);
      canvas.height = Math.round(size.height * ratio);
      if (canvas.width === 0 || canvas.height === 0) {
        return;
      }
      const fitted = fitView(diagram, size, PADDING);
      const zoom = Math.min(1, fitted.zoom);
      const view = {
        zoom,
        x: (size.width - diagram.width * zoom) / 2,
        y: (size.height - diagram.height * zoom) / 2,
      };
      paintDiagram(diagramContext(canvas), diagram, deviceTransform(view, ratio));
    };
    draw();
    const observer = new ResizeObserver(draw);
    observer.observe(box);
    return () => observer.disconnect();
  }, [diagram]);

  return <canvas ref={canvasRef} className="diagram-preview" />;
}
