import { describe, expect, it } from "vitest";
import { compareImages, violations } from "./compare";

/** An RGBA image filled with one grey, with optional pixel overrides. */
function image(
  width: number,
  height: number,
  grey: number,
  pixels: Array<[number, number, number]> = [],
) {
  const data = new Uint8ClampedArray(width * height * 4);
  for (let i = 0; i < width * height; i += 1) {
    data.set([grey, grey, grey, 255], i * 4);
  }
  for (const [x, y, value] of pixels) {
    data.set([value, value, value, 255], (y * width + x) * 4);
  }
  return data;
}

const tolerance = { flat: 2, edge: 96, mean: 1 };

describe("compareImages", () => {
  it("reports identical images as identical", () => {
    const a = image(8, 8, 200);
    const result = compareImages(a, image(8, 8, 200), 8, 8, 2);
    expect(result.identical).toBe(64);
    expect(result.mean).toBe(0);
    expect(violations(result, tolerance)).toEqual([]);
  });

  it("NFR-040: holds flat areas to the two unit colour tolerance", () => {
    const result = compareImages(image(8, 8, 200), image(8, 8, 203), 8, 8, 2);
    expect(result.flatPixels).toBe(64);
    expect(result.flatWorst.difference).toBe(3);
    expect(violations(result, tolerance)).toHaveLength(2);
    expect(
      violations(compareImages(image(8, 8, 200), image(8, 8, 202), 8, 8, 2), {
        ...tolerance,
        mean: 2,
      }),
    ).toEqual([]);
  });

  it("allows anti-aliasing differences on edges but not a missing line", () => {
    // A vertical black line at x = 4 on white.
    const line: Array<[number, number, number]> = Array.from({ length: 12 }, (_, y) => [4, y, 0]);
    const reference = image(12, 12, 255, line);
    const softer = image(
      12,
      12,
      255,
      line.map(([x, y]) => [x, y, 60]),
    );
    const soft = compareImages(reference, softer, 12, 12, 2);
    expect(soft.edgeWorst.difference).toBe(60);
    expect(violations(soft, { ...tolerance, mean: 10 })).toEqual([]);

    const missing = compareImages(reference, image(12, 12, 255), 12, 12, 2);
    expect(missing.edgeWorst).toEqual({ x: 4, y: 0, difference: 255 });
    expect(violations(missing, tolerance)[0]).toMatch(/edge pixel \(4, 0\) differs by 255/);
  });

  it("treats pixels within two pixels of a colour change as edge pixels", () => {
    const reference = image(9, 1, 255, [[4, 0, 0]]);
    const result = compareImages(reference, reference, 9, 1, 2);
    // Columns 2 to 6 are near the dark pixel; 0, 1, 7 and 8 are flat.
    expect(result.edgePixels).toBe(5);
    expect(result.flatPixels).toBe(4);
  });

  it("rejects images of different sizes with a clear message", () => {
    expect(() => compareImages(image(2, 2, 0), image(3, 2, 0), 2, 2, 2)).toThrow(
      /expected 2 x 2 pixels/,
    );
  });
});
