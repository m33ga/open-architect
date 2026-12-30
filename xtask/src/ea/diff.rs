//! Pixel comparison of Enterprise Architect's image of a diagram with Open
//! Architect's.
//!
//! The numbers separate three kinds of difference:
//!
//! - **Colour.** Over the pixels that are flat in both images (the pixel
//!   and its eight neighbours differ by at most [`FLAT_SPREAD`] in every
//!   channel: fills, paper, the inside of thick lines, but no glyph or
//!   edge), the mean and largest per-channel difference. A flat pixel
//!   that differs by more than [`COLOUR_TOLERANCE`] is a colour mismatch.
//!   Wrong fills, gradients, shadows and paper colours show here, however
//!   well the shapes agree.
//! - **Shape.** A pixel is a shape mismatch when no pixel of the other
//!   image within one pixel of it is within [`NEIGHBOUR_TOLERANCE`] (in
//!   both directions), and it is not a colour mismatch. Glyph
//!   rasterization and anti-aliasing differences mostly pass this test or
//!   leave small scattered specks; a missing, moved or resized line, shape
//!   or label leaves connected regions, of which the largest is reported
//!   with its bounding box.
//! - **Alignment and size.** A different image size is reported, and the
//!   offset at which Open Architect's image best matches Enterprise
//!   Architect's, so a shifted image is named as such rather than as a
//!   field of differences. The numbers are always taken without shifting.

use std::collections::VecDeque;

use serde_json::{Value, json};

use super::image::Image;

/// Largest per-channel difference that counts as the same colour in the
/// "within tolerance" ratio.
pub(crate) const TOLERANCE: u8 = 8;
/// Largest per-channel difference for the one pixel neighbourhood test.
pub(crate) const NEIGHBOUR_TOLERANCE: u8 = 32;
/// Largest per-channel difference of two flat pixels that is still the
/// same colour (rounding of gradients).
pub(crate) const COLOUR_TOLERANCE: u8 = 2;
/// Largest channel spread inside a 3 by 3 block for its centre to be flat.
pub(crate) const FLAT_SPREAD: u8 = 2;
/// Smallest region, in pixels, that counts as a structural difference
/// rather than rasterization noise in the region count.
pub(crate) const REGION_MIN: usize = 24;

/// A connected region of differing pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Region {
    /// Number of pixels.
    pub(crate) pixels: usize,
    /// Bounding box: left, top, right, bottom (inclusive).
    pub(crate) bounds: [usize; 4],
}

/// The result of comparing two images.
#[derive(Debug, Clone)]
pub(crate) struct Comparison {
    /// Enterprise Architect's image size.
    pub(crate) ea_size: (usize, usize),
    /// Open Architect's image size.
    pub(crate) oa_size: (usize, usize),
    /// Pixels compared (the larger extent of both images).
    pub(crate) pixels: usize,
    /// Share of identical pixels.
    pub(crate) exact: f64,
    /// Share of pixels within [`TOLERANCE`].
    pub(crate) within_tolerance: f64,
    /// Share of pixels passing the one pixel neighbourhood test.
    pub(crate) neighbourhood: f64,
    /// Flat pixels (in both images) the colour numbers are taken over.
    pub(crate) flat_pixels: usize,
    /// Mean per-channel difference over the flat pixels.
    pub(crate) colour_mean: f64,
    /// Largest per-channel difference over the flat pixels.
    pub(crate) colour_max: u8,
    /// Flat pixels differing by more than [`COLOUR_TOLERANCE`].
    pub(crate) colour_mismatches: usize,
    /// Largest connected region of colour mismatches.
    pub(crate) colour_region: Region,
    /// Shape mismatches.
    pub(crate) shape_mismatches: usize,
    /// Largest connected region of shape mismatches.
    pub(crate) shape_region: Region,
    /// Shape mismatch regions of at least [`REGION_MIN`] pixels.
    pub(crate) shape_regions: usize,
    /// Offset (x, y) at which Open Architect's image matches best: its
    /// pixel at (x + dx, y + dy) shows what Enterprise Architect's shows
    /// at (x, y).
    pub(crate) offset: (isize, isize),
    /// Mean luminance difference without shifting, and at the offset.
    pub(crate) offset_gain: (f64, f64),
    /// Shape mismatches per pixel.
    pub(crate) shape_mask: Vec<bool>,
    /// Colour mismatches per pixel.
    pub(crate) colour_mask: Vec<bool>,
}

#[expect(
    clippy::cast_precision_loss,
    reason = "pixel counts are far below 2^52"
)]
fn share(n: usize, total: usize) -> f64 {
    n as f64 / total.max(1) as f64
}

fn delta(a: [u8; 3], b: [u8; 3]) -> u8 {
    (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap_or(0)
}

/// Whether the pixel at `x`, `y` and its neighbours inside the image are
/// all within [`FLAT_SPREAD`] of each other.
fn flat(image: &Image, x: usize, y: usize) -> bool {
    let mut low = [u8::MAX; 3];
    let mut high = [0_u8; 3];
    for ny in y.saturating_sub(1)..=(y + 1).min(image.height - 1) {
        for nx in x.saturating_sub(1)..=(x + 1).min(image.width - 1) {
            let p = image.at(nx, ny);
            for k in 0..3 {
                low[k] = low[k].min(p[k]);
                high[k] = high[k].max(p[k]);
            }
        }
    }
    (0..3).all(|k| high[k] - low[k] <= FLAT_SPREAD)
}

/// Whether some pixel of `other` within one pixel of `x`, `y` is within
/// [`NEIGHBOUR_TOLERANCE`] of `colour`.
fn near(other: &Image, x: usize, y: usize, colour: [u8; 3]) -> bool {
    for ny in y.saturating_sub(1)..=(y + 1).min(other.height - 1) {
        for nx in x.saturating_sub(1)..=(x + 1).min(other.width - 1) {
            if delta(other.at(nx, ny), colour) <= NEIGHBOUR_TOLERANCE {
                return true;
            }
        }
    }
    false
}

/// Compares Enterprise Architect's image `ea` with Open Architect's `oa`.
pub(crate) fn compare(ea: &Image, oa: &Image) -> Comparison {
    let width = ea.width.max(oa.width);
    let height = ea.height.max(oa.height);
    let pixels = width * height;
    let mut exact = 0;
    let mut within = 0;
    let mut neighbourhood = 0;
    let mut flat_pixels = 0;
    let mut colour_sum = 0_u64;
    let mut colour_max = 0_u8;
    let mut shape_mask = vec![false; pixels];
    let mut colour_mask = vec![false; pixels];
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            if x >= ea.width || y >= ea.height || x >= oa.width || y >= oa.height {
                shape_mask[i] = true;
                continue;
            }
            let (a, b) = (ea.at(x, y), oa.at(x, y));
            let d = delta(a, b);
            if d == 0 {
                exact += 1;
            }
            if d <= TOLERANCE {
                within += 1;
            }
            if flat(ea, x, y) && flat(oa, x, y) {
                flat_pixels += 1;
                colour_sum += (0..3).map(|k| u64::from(a[k].abs_diff(b[k]))).sum::<u64>();
                colour_max = colour_max.max(d);
                if d > COLOUR_TOLERANCE {
                    colour_mask[i] = true;
                }
            }
            if near(oa, x, y, a) && near(ea, x, y, b) {
                neighbourhood += 1;
            } else if !colour_mask[i] {
                shape_mask[i] = true;
            }
        }
    }
    let shape_found = regions(&shape_mask, width, height);
    let colour_found = regions(&colour_mask, width, height);
    let (offset, offset_gain) = best_offset(ea, oa);
    #[expect(
        clippy::cast_precision_loss,
        reason = "sums of bytes are far below 2^52"
    )]
    let colour_mean = colour_sum as f64 / (3 * flat_pixels).max(1) as f64;
    Comparison {
        ea_size: (ea.width, ea.height),
        oa_size: (oa.width, oa.height),
        pixels,
        exact: share(exact, pixels),
        within_tolerance: share(within, pixels),
        neighbourhood: share(neighbourhood, pixels),
        flat_pixels,
        colour_mean,
        colour_max,
        colour_mismatches: colour_mask.iter().filter(|m| **m).count(),
        colour_region: colour_found
            .iter()
            .copied()
            .max_by_key(|r| r.pixels)
            .unwrap_or_default(),
        shape_mismatches: shape_mask.iter().filter(|m| **m).count(),
        shape_region: shape_found
            .iter()
            .copied()
            .max_by_key(|r| r.pixels)
            .unwrap_or_default(),
        shape_regions: shape_found
            .iter()
            .filter(|r| r.pixels >= REGION_MIN)
            .count(),
        offset,
        offset_gain,
        shape_mask,
        colour_mask,
    }
}

impl Comparison {
    /// Whether the images have the same size.
    pub(crate) fn same_size(&self) -> bool {
        self.ea_size == self.oa_size
    }

    /// Whether Open Architect's image matches clearly better when shifted.
    pub(crate) fn shifted(&self) -> bool {
        self.offset != (0, 0) && self.offset_gain.1 < self.offset_gain.0 * 0.8
    }

    /// How different the images are, for ordering: the share of shape and
    /// colour mismatches, with a size difference counting as fully
    /// different.
    pub(crate) fn badness(&self) -> f64 {
        if !self.same_size() {
            return 1.0 + share(self.shape_mismatches, self.pixels);
        }
        share(self.shape_mismatches + self.colour_mismatches, self.pixels)
    }

    /// Whether the images are identical.
    pub(crate) fn identical(&self) -> bool {
        self.same_size() && self.shape_mismatches == 0 && self.colour_mismatches == 0
    }

    /// The numbers as JSON.
    pub(crate) fn to_json(&self) -> Value {
        let region = |r: &Region| json!({ "pixels": r.pixels, "bounds": r.bounds });
        json!({
            "size": {
                "ea": [self.ea_size.0, self.ea_size.1],
                "oa": [self.oa_size.0, self.oa_size.1],
                "equal": self.same_size(),
            },
            "alignment": {
                "offset": [self.offset.0, self.offset.1],
                "shifted": self.shifted(),
                "meanLuminanceDifference": round(self.offset_gain.0),
                "meanLuminanceDifferenceAtOffset": round(self.offset_gain.1),
            },
            "pixels": self.pixels,
            "exact": round(self.exact),
            "withinTolerance": round(self.within_tolerance),
            "neighbourhood": round(self.neighbourhood),
            "colour": {
                "flatPixels": self.flat_pixels,
                "meanDelta": round(self.colour_mean),
                "maxDelta": self.colour_max,
                "mismatches": self.colour_mismatches,
                "largestRegion": region(&self.colour_region),
            },
            "shape": {
                "mismatches": self.shape_mismatches,
                "regions": self.shape_regions,
                "largestRegion": region(&self.shape_region),
            },
            "identical": self.identical(),
            "badness": round(self.badness()),
        })
    }

    /// The difference image: Enterprise Architect's image faded, shape
    /// mismatches in red and colour mismatches in blue.
    pub(crate) fn difference_image(&self, ea: &Image) -> Image {
        let width = self.ea_size.0.max(self.oa_size.0);
        let height = self.ea_size.1.max(self.oa_size.1);
        let mut out = Image::filled(width, height, [255; 3]);
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let colour = if self.shape_mask[i] {
                    [230, 0, 0]
                } else if self.colour_mask[i] {
                    [0, 90, 255]
                } else if x < ea.width && y < ea.height {
                    ea.at(x, y).map(|c| 255 - (255 - c) / 4)
                } else {
                    [255; 3]
                };
                out.set(x, y, colour);
            }
        }
        out
    }
}

/// The overlay image: Enterprise Architect's luminance in the green and
/// blue channels, Open Architect's in the red channel. What both draw is
/// grey or black, what only Enterprise Architect draws is red, what only
/// Open Architect draws is cyan.
pub(crate) fn overlay_image(ea: &Image, oa: &Image) -> Image {
    let width = ea.width.max(oa.width);
    let height = ea.height.max(oa.height);
    let mut out = Image::filled(width, height, [255; 3]);
    for y in 0..height {
        for x in 0..width {
            let expected = if x < ea.width && y < ea.height {
                luminance(ea.at(x, y))
            } else {
                255
            };
            let actual = if x < oa.width && y < oa.height {
                luminance(oa.at(x, y))
            } else {
                255
            };
            out.set(x, y, [actual, expected, expected]);
        }
    }
    out
}

fn luminance(p: [u8; 3]) -> u8 {
    let l = (u32::from(p[0]) * 299 + u32::from(p[1]) * 587 + u32::from(p[2]) * 114) / 1000;
    u8::try_from(l).unwrap_or(u8::MAX)
}

fn round(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

/// Connected regions (eight neighbours) of the set pixels of `mask`.
fn regions(mask: &[bool], width: usize, height: usize) -> Vec<Region> {
    let mut seen = vec![false; mask.len()];
    let mut out = Vec::new();
    let mut queue = VecDeque::new();
    for start in 0..mask.len() {
        if !mask[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        queue.push_back(start);
        let mut region = Region {
            pixels: 0,
            bounds: [usize::MAX, usize::MAX, 0, 0],
        };
        while let Some(i) = queue.pop_front() {
            let (x, y) = (i % width, i / width);
            region.pixels += 1;
            region.bounds = [
                region.bounds[0].min(x),
                region.bounds[1].min(y),
                region.bounds[2].max(x),
                region.bounds[3].max(y),
            ];
            for ny in y.saturating_sub(1)..=(y + 1).min(height - 1) {
                for nx in x.saturating_sub(1)..=(x + 1).min(width - 1) {
                    let j = ny * width + nx;
                    if mask[j] && !seen[j] {
                        seen[j] = true;
                        queue.push_back(j);
                    }
                }
            }
        }
        out.push(region);
    }
    out
}

/// Mean luminance difference of `ea` and `oa` shifted by `dx`, `dy` over
/// their overlap, sampling every `step`th pixel; `f64::MAX` when they
/// overlap by less than half of the smaller image.
fn mismatch(ea: &[u8], oa: &[u8], size: [usize; 4], dx: isize, dy: isize, step: usize) -> f64 {
    let [ew, eh, ow, oh] = size;
    let mut sum = 0_u64;
    let mut n = 0_u64;
    for y in (0..eh).step_by(step) {
        let Some(oy) = y.checked_add_signed(dy).filter(|v| *v < oh) else {
            continue;
        };
        for x in (0..ew).step_by(step) {
            let Some(ox) = x.checked_add_signed(dx).filter(|v| *v < ow) else {
                continue;
            };
            sum += u64::from(ea[y * ew + x].abs_diff(oa[oy * ow + ox]));
            n += 1;
        }
    }
    let smaller = (ew * eh).min(ow * oh) / (step * step);
    if n == 0 || usize::try_from(n).unwrap_or(usize::MAX) * 2 < smaller {
        return f64::MAX;
    }
    #[expect(clippy::cast_precision_loss, reason = "sums are far below 2^52")]
    let mean = sum as f64 / n as f64;
    mean
}

/// Searches the offset of `oa` against `ea` within 64 pixels: coarse on
/// images shrunk by four, then exact around the best coarse offset.
/// Returns the offset and the mean luminance difference at no offset and
/// at the best one.
fn best_offset(ea: &Image, oa: &Image) -> ((isize, isize), (f64, f64)) {
    let lum = |image: &Image| {
        image
            .pixels
            .iter()
            .map(|p| luminance(*p))
            .collect::<Vec<u8>>()
    };
    let (full_expected, full_actual) = (lum(ea), lum(oa));
    let full = [ea.width, ea.height, oa.width, oa.height];
    let at_zero = mismatch(&full_expected, &full_actual, full, 0, 0, 1);
    let (small_expected, small_actual) = (ea.shrink(4), oa.shrink(4));
    let (coarse_expected, coarse_actual) = (lum(&small_expected), lum(&small_actual));
    let small = [
        small_expected.width,
        small_expected.height,
        small_actual.width,
        small_actual.height,
    ];
    let mut coarse = (
        0,
        0,
        mismatch(&coarse_expected, &coarse_actual, small, 0, 0, 1),
    );
    for dy in -16..=16 {
        for dx in -16..=16 {
            let m = mismatch(&coarse_expected, &coarse_actual, small, dx, dy, 1);
            if m < coarse.2 - 1e-9 {
                coarse = (dx, dy, m);
            }
        }
    }
    let mut best = (0, 0, at_zero);
    for dy in coarse.1 * 4 - 4..=coarse.1 * 4 + 4 {
        for dx in coarse.0 * 4 - 4..=coarse.0 * 4 + 4 {
            let m = mismatch(&full_expected, &full_actual, full, dx, dy, 2);
            if m < best.2 - 1e-9 {
                best = (dx, dy, m);
            }
        }
    }
    let at_best = mismatch(&full_expected, &full_actual, full, best.0, best.1, 1);
    ((best.0, best.1), (at_zero, at_best.min(at_zero)))
}

#[cfg(test)]
mod tests {
    use super::{COLOUR_TOLERANCE, compare};
    use crate::ea::image::Image;

    fn picture() -> Image {
        let mut image = Image::filled(60, 40, [255; 3]);
        for y in 10..30 {
            for x in 10..40 {
                image.set(x, y, [253, 233, 206]);
            }
        }
        for x in 10..40 {
            image.set(x, 10, [0; 3]);
            image.set(x, 29, [0; 3]);
        }
        image
    }

    #[test]
    fn identical_images_compare_equal() {
        let c = compare(&picture(), &picture());
        assert!(c.identical());
        assert!((c.exact - 1.0).abs() < f64::EPSILON);
        assert_eq!(c.offset, (0, 0));
    }

    #[test]
    fn a_wrong_fill_is_a_colour_mismatch_not_a_shape_mismatch() {
        let mut oa = picture();
        for y in 11..29 {
            for x in 10..40 {
                oa.set(x, y, [253, 233, 206 + COLOUR_TOLERANCE + 4]);
            }
        }
        let c = compare(&picture(), &oa);
        assert!(c.colour_mismatches > 300, "{}", c.colour_mismatches);
        assert_eq!(c.shape_mismatches, 0);
        assert_eq!(c.colour_max, COLOUR_TOLERANCE + 4);
        assert!(c.colour_region.pixels > 300);
    }

    #[test]
    fn a_missing_line_is_a_shape_region() {
        let mut oa = picture();
        for x in 10..40 {
            oa.set(x, 29, [253, 233, 206]);
        }
        let c = compare(&picture(), &oa);
        assert_eq!(c.shape_region.pixels, 30);
        assert_eq!(c.shape_region.bounds, [10, 29, 39, 29]);
        assert_eq!(c.shape_regions, 1);
    }

    #[test]
    fn a_shifted_image_is_reported_with_its_offset() {
        let ea = picture();
        let oa = ea.crop(-3, -2, ea.width, ea.height, [255; 3]);
        let c = compare(&ea, &oa);
        assert_eq!(c.offset, (3, 2));
        assert!(c.shifted());
    }

    #[test]
    fn a_size_difference_is_reported() {
        let ea = picture();
        let oa = ea.crop(0, 0, 62, 40, [255; 3]);
        let c = compare(&ea, &oa);
        assert!(!c.same_size());
        assert_eq!(c.shape_mismatches, 80);
        assert!(c.badness() >= 1.0);
    }
}
