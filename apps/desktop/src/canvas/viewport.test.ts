import { describe, expect, it } from "vitest";
import {
  clampPan,
  clampZoom,
  deviceTransform,
  fitView,
  formatZoom,
  MAX_ZOOM,
  MIN_ZOOM,
  panBy,
  stepZoom,
  toDiagram,
  toView,
  wheelZoomFactor,
  ZOOM_PRESETS,
  zoomAround,
} from "./viewport";

describe("viewport", () => {
  it("FR-DGM-162: zoom steps change magnification by 10 percentage points", () => {
    expect(stepZoom(1, 1)).toBeCloseTo(1.1);
    expect(stepZoom(1.1, -1)).toBeCloseTo(1);
    expect(stepZoom(0.75, 1)).toBeCloseTo(0.8);
    expect(stepZoom(0.75, -1)).toBeCloseTo(0.7);
    // Floating point noise does not skip a step.
    expect(stepZoom(0.1 + 0.2, 1)).toBeCloseTo(0.4);
  });

  it("NFR-045: zoom stays within 10 to 400 percent", () => {
    expect(stepZoom(MIN_ZOOM, -1)).toBe(MIN_ZOOM);
    expect(stepZoom(MAX_ZOOM, 1)).toBe(MAX_ZOOM);
    expect(clampZoom(12)).toBe(MAX_ZOOM);
    expect(clampZoom(0)).toBe(MIN_ZOOM);
    expect(clampZoom(Number.NaN)).toBe(1);
  });

  it("FR-VIS-047: wheel zoom is continuous and keeps the point under the pointer", () => {
    const factor = wheelZoomFactor(-100, 0);
    expect(factor).toBeGreaterThan(1);
    expect(factor).toBeLessThan(1.5);
    expect(wheelZoomFactor(100, 0) * factor).toBeCloseTo(1);
    // Lines and pages count as larger pixel deltas.
    expect(wheelZoomFactor(-3, 1)).toBeCloseTo(wheelZoomFactor(-48, 0));

    const view = { zoom: 1, x: 10, y: 20 };
    const next = zoomAround(view, 2, 110, 70);
    // The diagram point (100, 50) stays under the anchor.
    expect((110 - next.x) / next.zoom).toBeCloseTo(100);
    expect((70 - next.y) / next.zoom).toBeCloseTo(50);
  });

  it("FR-DGM-163: fit to view shows the whole diagram, centred", () => {
    const view = fitView({ width: 400, height: 200 }, { width: 848, height: 648 }, 24);
    expect(view.zoom).toBeCloseTo(2);
    expect(view.x).toBeCloseTo(24);
    expect(view.y).toBeCloseTo(124);
    // A huge diagram fits down to the minimum zoom only.
    expect(fitView({ width: 1e6, height: 10 }, { width: 800, height: 600 }).zoom).toBe(MIN_ZOOM);
  });

  it("FR-DGM-165: offers the zoom menu presets", () => {
    expect(ZOOM_PRESETS.map(formatZoom)).toEqual([
      "50%",
      "60%",
      "75%",
      "80%",
      "100%",
      "150%",
      "200%",
    ]);
  });

  it("panning keeps part of the diagram in view", () => {
    const content = { width: 500, height: 300 };
    const size = { width: 800, height: 600 };
    const far = clampPan(panBy({ zoom: 1, x: 0, y: 0 }, -5000, 5000), content, size);
    expect(far.x).toBe(48 - 500);
    expect(far.y).toBe(600 - 48);
    const inside = clampPan({ zoom: 1, x: 30, y: 40 }, content, size);
    expect(inside).toEqual({ zoom: 1, x: 30, y: 40 });
  });

  it("fits and clamps a drawing that does not start at the diagram origin", () => {
    const content = { x: -6, y: 94, width: 400, height: 200 };
    const view = fitView(content, { width: 848, height: 648 }, 24);
    // The drawing's corner lands where an origin based drawing would.
    expect(view.x + content.x * view.zoom).toBeCloseTo(24);
    expect(view.y + content.y * view.zoom).toBeCloseTo(124);
    const size = { width: 800, height: 600 };
    const far = clampPan({ zoom: 1, x: -5000, y: 0 }, content, size);
    expect(far.x + content.x).toBe(48 - 400);
    const point = toDiagram({ zoom: 2, x: 10, y: 20 }, 110, 220);
    expect(point).toEqual({ x: 50, y: 100 });
    expect(toView({ zoom: 2, x: 10, y: 20 }, 50, 100)).toEqual({ x: 110, y: 220 });
  });

  it("snaps the diagram origin to whole device pixels so 100 percent stays crisp", () => {
    expect(deviceTransform({ zoom: 1, x: 10.4, y: -3.6 }, 1)).toEqual({
      scale: 1,
      x: 10,
      y: -4,
      zoom: 1,
    });
    expect(deviceTransform({ zoom: 1, x: 10.4, y: 2 }, 1.25)).toEqual({
      scale: 1.25,
      x: 13,
      y: 3,
      zoom: 1,
    });
  });
});
