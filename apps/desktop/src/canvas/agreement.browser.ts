// Agreement test between the canvas painter and the raster back end (D-05,
// NFR-041 to NFR-045). Runs in a real Chromium engine (the engine of the
// Windows web view) through Vitest browser mode; `cargo xtask agreement`
// writes the fixtures and starts it.
//
// For every fidelity scene and display scale, the painter replays the display
// list exactly as the bridge sends it, and the result is compared pixel by
// pixel with the PNG that the raster back end produced from the same list.

import { describe, expect, inject, it } from "vitest";
import { commands } from "vitest/browser";
import type { DisplayList } from "../bindings/diagram";
import { diagramContext, prepareForCanvas } from "./browser";
import { type Comparison, compareImages, type Tolerance, violations } from "./compare";
import { type DeviceTransform, paintDiagram } from "./paint";

declare module "vitest" {
  interface ProvidedContext {
    /** Absolute directory holding `manifest.json` and the fixtures. */
    agreementDir: string;
  }
}

/** What the fixture writer produced. */
interface Manifest {
  scenes: Array<{
    id: string;
    displayList: string;
    rasters: Array<{ scale: number; png: string }>;
  }>;
}

/**
 * The agreement tolerance in 8-bit channel units, justified in
 * docs/decisions/0002-desktop-shell.md: flat pixels within the fidelity
 * rule's colour tolerance, edge pixels within the coverage difference of the
 * two anti-aliasing algorithms (largest measured: 85), and a mean below one
 * level (largest measured: 0.47).
 */
const TOLERANCE: Tolerance = { flat: 2, edge: 96, mean: 1 };

const dir = inject("agreementDir");
const path = (file: string) => `${dir}/${file}`;

async function readJson<T>(file: string): Promise<T> {
  return JSON.parse(await commands.readFile(path(file))) as T;
}

async function decodePng(file: string): Promise<ImageData> {
  const base64 = await commands.readFile(path(file), "base64");
  const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
  const bitmap = await createImageBitmap(new Blob([bytes], { type: "image/png" }), {
    colorSpaceConversion: "none",
    premultiplyAlpha: "none",
  });
  const canvas = document.createElement("canvas");
  canvas.width = bitmap.width;
  canvas.height = bitmap.height;
  const ctx = diagramContext(canvas);
  ctx.drawImage(bitmap, 0, 0);
  return ctx.getImageData(0, 0, bitmap.width, bitmap.height);
}

/** Paints a display list onto a canvas of the reference's size. */
async function paint(list: DisplayList, transform: DeviceTransform, size: ImageData) {
  const canvas = document.createElement("canvas");
  canvas.width = size.width;
  canvas.height = size.height;
  const ctx = diagramContext(canvas);
  paintDiagram(ctx, await prepareForCanvas(list), transform);
  return { canvas, pixels: ctx.getImageData(0, 0, size.width, size.height) };
}

function compare(reference: ImageData, painted: ImageData): Comparison {
  return compareImages(
    reference.data,
    painted.data,
    reference.width,
    reference.height,
    TOLERANCE.flat,
  );
}

const manifest = await readJson<Manifest>("manifest.json");
const report: Array<{ scene: string; scale: number } & Comparison> = [];

describe("canvas painter and raster back end agree", () => {
  for (const scene of manifest.scenes) {
    for (const raster of scene.rasters) {
      it(`NFR-044: ${scene.id} at ${raster.scale * 100}%`, async () => {
        const list = await readJson<DisplayList>(scene.displayList);
        const reference = await decodePng(raster.png);
        const { canvas, pixels } = await paint(
          list,
          { scale: raster.scale, x: 0, y: 0 },
          reference,
        );
        // Kept beside the reference for visual review of any difference.
        const png = canvas.toDataURL("image/png").slice("data:image/png;base64,".length);
        await commands.writeFile(path(raster.png.replace(/\.png$/, ".canvas.png")), png, "base64");
        const comparison = compare(reference, pixels);
        report.push({ scene: scene.id, scale: raster.scale, ...comparison });
        expect(violations(comparison, TOLERANCE)).toEqual([]);
      });
    }
  }

  it("writes the agreement report", async () => {
    await commands.writeFile(
      path("report.json"),
      JSON.stringify({ tolerance: TOLERANCE, report }, null, 2),
    );
    expect(report).toHaveLength(manifest.scenes.reduce((n, s) => n + s.rasters.length, 0));
  });
});

describe("the agreement tolerance detects real differences", () => {
  const first = manifest.scenes[0];
  const raster = first?.rasters[0];

  it("fails a diagram shifted by one pixel", async () => {
    if (first === undefined || raster === undefined) {
      throw new Error("The manifest lists no scene.");
    }
    const list = await readJson<DisplayList>(first.displayList);
    const reference = await decodePng(raster.png);
    const { pixels } = await paint(list, { scale: raster.scale, x: 1, y: 0 }, reference);
    expect(violations(compare(reference, pixels), TOLERANCE)).not.toEqual([]);
  });

  it("fails a diagram missing its text", async () => {
    if (first === undefined || raster === undefined) {
      throw new Error("The manifest lists no scene.");
    }
    const list = await readJson<DisplayList>(first.displayList);
    const withoutText = { ...list, items: list.items.filter((item) => item.op !== "glyphs") };
    const reference = await decodePng(raster.png);
    const { pixels } = await paint(withoutText, { scale: raster.scale, x: 0, y: 0 }, reference);
    expect(violations(compare(reference, pixels), TOLERANCE)).not.toEqual([]);
  });

  it("fails a diagram with one connector or border in another grey", async () => {
    if (first === undefined || raster === undefined) {
      throw new Error("The manifest lists no scene.");
    }
    const list = await readJson<DisplayList>(first.displayList);
    let changed = false;
    const recoloured = {
      ...list,
      items: list.items.map((item) => {
        if (!changed && item.op === "stroke") {
          changed = true;
          return { ...item, color: "#808080" };
        }
        return item;
      }),
    };
    const reference = await decodePng(raster.png);
    const { pixels } = await paint(recoloured, { scale: raster.scale, x: 0, y: 0 }, reference);
    expect(violations(compare(reference, pixels), TOLERANCE)).not.toEqual([]);
  });
});
