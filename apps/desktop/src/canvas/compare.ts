// Pixel comparison of two renderings of one display list, used by the
// agreement test between the canvas painter and the raster back end (D-05,
// NFR-041 to NFR-044).
//
// Two anti-aliasing rasterizers never agree exactly on the coverage of a
// pixel that an edge crosses, so the comparison splits pixels in two:
//
// - Flat pixels, whose reference value equals every reference pixel within
//   `FLAT_RADIUS` up to the colour tolerance: fills, paper and gradient
//   interiors. These must match within the colour tolerance of the fidelity
//   rule (SRS 1.7: two units per channel). A wrong colour, a missing fill or
//   a shifted shape fails here.
// - Edge pixels, the anti-aliased boundary of a shape. Their difference is
//   bounded by the edge tolerance. A missing or misplaced line or glyph turns
//   edge pixels into full contrast differences and fails here.

/** Thresholds of the comparison, in 8-bit channel units. */
export interface Tolerance {
  /** Largest difference of a flat pixel. */
  flat: number;
  /** Largest difference of an edge pixel. */
  edge: number;
  /** Largest mean difference over the whole image. */
  mean: number;
}

/** Where the largest difference was found. */
export interface Worst {
  x: number;
  y: number;
  difference: number;
}

/** Statistics of one comparison. */
export interface Comparison {
  width: number;
  height: number;
  /** Pixels compared. */
  pixels: number;
  /** Pixels whose channels are all identical. */
  identical: number;
  /** Mean of the per pixel difference (largest channel difference). */
  mean: number;
  /** Flat pixels and the largest difference among them. */
  flatPixels: number;
  flatWorst: Worst;
  /** Edge pixels and the largest difference among them. */
  edgePixels: number;
  edgeWorst: Worst;
  /** Edge pixels differing by more than the flat tolerance. */
  edgeOverFlat: number;
}

/** The difference of two RGBA pixels: the largest RGB channel difference. */
function pixelDifference(a: Uint8ClampedArray, b: Uint8ClampedArray, i: number): number {
  return Math.max(
    Math.abs((a[i] ?? 0) - (b[i] ?? 0)),
    Math.abs((a[i + 1] ?? 0) - (b[i + 1] ?? 0)),
    Math.abs((a[i + 2] ?? 0) - (b[i + 2] ?? 0)),
  );
}

/**
 * How far, in pixels, a reference pixel must be from any colour change to
 * count as flat. Two pixels, because a 1 pixel line at 200 percent is two
 * device pixels wide, and the anti-aliasing of overlapping strokes (for
 * example a connector meeting its arrowhead) reaches that far.
 */
export const FLAT_RADIUS = 2;

/** Whether a reference pixel equals its neighbours within `tolerance`. */
function isFlat(
  reference: Uint8ClampedArray,
  width: number,
  height: number,
  x: number,
  y: number,
  tolerance: number,
): boolean {
  const i = (y * width + x) * 4;
  for (let dy = -FLAT_RADIUS; dy <= FLAT_RADIUS; dy += 1) {
    for (let dx = -FLAT_RADIUS; dx <= FLAT_RADIUS; dx += 1) {
      const nx = x + dx;
      const ny = y + dy;
      if ((dx === 0 && dy === 0) || nx < 0 || ny < 0 || nx >= width || ny >= height) {
        continue;
      }
      const j = (ny * width + nx) * 4;
      const d = Math.max(
        Math.abs((reference[i] ?? 0) - (reference[j] ?? 0)),
        Math.abs((reference[i + 1] ?? 0) - (reference[j + 1] ?? 0)),
        Math.abs((reference[i + 2] ?? 0) - (reference[j + 2] ?? 0)),
      );
      if (d > tolerance) {
        return false;
      }
    }
  }
  return true;
}

/**
 * Compares a candidate RGBA image with a reference RGBA image of the same
 * size. `flatTolerance` decides which reference pixels count as flat.
 */
export function compareImages(
  reference: Uint8ClampedArray,
  candidate: Uint8ClampedArray,
  width: number,
  height: number,
  flatTolerance: number,
): Comparison {
  if (reference.length !== width * height * 4 || candidate.length !== reference.length) {
    throw new Error(
      `Image sizes differ: expected ${width} x ${height} pixels in both images, got ${reference.length / 4} and ${candidate.length / 4} pixels.`,
    );
  }
  let identical = 0;
  let sum = 0;
  let flatPixels = 0;
  let edgePixels = 0;
  let edgeOverFlat = 0;
  const flatWorst: Worst = { x: 0, y: 0, difference: 0 };
  const edgeWorst: Worst = { x: 0, y: 0, difference: 0 };
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      const d = pixelDifference(reference, candidate, (y * width + x) * 4);
      sum += d;
      if (d === 0) {
        identical += 1;
      }
      if (isFlat(reference, width, height, x, y, flatTolerance)) {
        flatPixels += 1;
        if (d > flatWorst.difference) {
          Object.assign(flatWorst, { x, y, difference: d });
        }
      } else {
        edgePixels += 1;
        if (d > flatTolerance) {
          edgeOverFlat += 1;
        }
        if (d > edgeWorst.difference) {
          Object.assign(edgeWorst, { x, y, difference: d });
        }
      }
    }
  }
  const pixels = width * height;
  return {
    width,
    height,
    pixels,
    identical,
    mean: pixels === 0 ? 0 : sum / pixels,
    flatPixels,
    flatWorst,
    edgePixels,
    edgeWorst,
    edgeOverFlat,
  };
}

/** The reasons a comparison exceeds a tolerance; empty when it agrees. */
export function violations(comparison: Comparison, tolerance: Tolerance): string[] {
  const out: string[] = [];
  const { flatWorst, edgeWorst } = comparison;
  if (flatWorst.difference > tolerance.flat) {
    out.push(
      `flat pixel (${flatWorst.x}, ${flatWorst.y}) differs by ${flatWorst.difference} > ${tolerance.flat}`,
    );
  }
  if (edgeWorst.difference > tolerance.edge) {
    out.push(
      `edge pixel (${edgeWorst.x}, ${edgeWorst.y}) differs by ${edgeWorst.difference} > ${tolerance.edge}`,
    );
  }
  if (comparison.mean > tolerance.mean) {
    out.push(`mean difference ${comparison.mean.toFixed(3)} > ${tolerance.mean}`);
  }
  return out;
}
