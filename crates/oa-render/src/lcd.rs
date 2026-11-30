//! ClearType style sub-pixel text for the raster back end (FR-VIS-008).
//!
//! The baseline's screenshots show GDI ClearType text: a glyph is covered
//! at three times the horizontal resolution, one sample per red, green and
//! blue stripe of an RGB panel, and the coverage is spread over
//! neighbouring stripes by a five tap filter so that colour fringes stay
//! faint. Each colour channel of a pixel then blends the text colour with
//! the background by its own coverage. Vertical edges therefore carry
//! coloured fringes (orange on the left of a dark stem, blue on its right,
//! as in `exampleofaclassdiagram.png`), horizontal edges stay neutral.
//!
//! Only the raster back end can draw this way: the web canvas fills glyph
//! outlines with grey-scale anti-aliasing, and SVG leaves text to the
//! viewer. See decision 0007.

use oa_notation::Color;

/// The five tap filter that spreads stripe coverage to the neighbouring
/// stripes, in ninths: the original ClearType filter.
const FILTER: [u32; 5] = [1, 2, 3, 2, 1];
/// Sum of [`FILTER`].
const FILTER_SUM: u32 = 9;
/// Exponent applied to filtered coverage before blending. GDI blends
/// ClearType text with a contrast enhancement that keeps thin dark stems
/// dark; 1.0 would blend linearly.
const CONTRAST: f32 = 0.8;

/// Fills `paths` (in device pixels) in `color` onto `pixmap` with
/// sub-pixel coverage, limited by `clip` when given.
pub(crate) fn fill_text(
    pixmap: &mut tiny_skia::Pixmap,
    paths: &[tiny_skia::Path],
    color: Color,
    clip: Option<&tiny_skia::Mask>,
) {
    let Some(bounds) = paths.iter().map(tiny_skia::Path::bounds).reduce(|a, b| {
        tiny_skia::Rect::from_ltrb(
            a.left().min(b.left()),
            a.top().min(b.top()),
            a.right().max(b.right()),
            a.bottom().max(b.bottom()),
        )
        .unwrap_or(a)
    }) else {
        return;
    };
    let (pw, ph) = (pixmap.width(), pixmap.height());
    // One pixel of margin on each side takes the filter's spread.
    let x0 = clamp_floor(bounds.left(), pw).saturating_sub(1);
    let y0 = clamp_floor(bounds.top(), ph);
    let x1 = (clamp_floor(bounds.right(), pw) + 2).min(pw);
    let y1 = (clamp_floor(bounds.bottom(), ph) + 1).min(ph);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let Some(mut mask) = tiny_skia::Mask::new(w * 3, h) else {
        return;
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "pixel offsets are far below 2^24"
    )]
    let place = tiny_skia::Transform::from_row(3.0, 0.0, 0.0, 1.0, -3.0 * x0 as f32, -(y0 as f32));
    for p in paths {
        mask.fill_path(p, tiny_skia::FillRule::Winding, true, place);
    }
    let cov = mask.data();
    let stripes = (w * 3) as usize;
    let sample = |row: usize, k: isize| -> u32 {
        usize::try_from(k)
            .ok()
            .filter(|&k| k < stripes)
            .map_or(0, |k| u32::from(cov[row * stripes + k]))
    };
    let clip_data = clip.map(tiny_skia::Mask::data);
    let src = [color.r, color.g, color.b].map(f32::from);
    let opacity = f32::from(color.a) / 255.0;
    let pixels = pixmap.pixels_mut();
    for y in 0..h as usize {
        let py = y0 as usize + y;
        for x in 0..w as usize {
            let px = x0 as usize + x;
            let index = py * pw as usize + px;
            let clip_factor = clip_data.map_or(1.0, |d| f32::from(d[index]) / 255.0);
            if clip_factor <= 0.0 {
                continue;
            }
            let mut alpha = [0.0f32; 3];
            let mut any = false;
            for (c, a) in alpha.iter_mut().enumerate() {
                #[expect(clippy::cast_possible_wrap, reason = "small image widths")]
                let k = (3 * x + c) as isize;
                let filtered: u32 = FILTER
                    .iter()
                    .zip(-2isize..=2)
                    .map(|(f, d)| f * sample(y, k + d))
                    .sum();
                #[expect(clippy::cast_precision_loss, reason = "small integers")]
                let v = filtered as f32 / (255 * FILTER_SUM) as f32;
                *a = v.powf(CONTRAST) * clip_factor * opacity;
                any |= *a > 0.0;
            }
            if !any {
                continue;
            }
            let dst = pixels[index];
            let d = [dst.red(), dst.green(), dst.blue()].map(f32::from);
            let mix = |c: usize| -> u8 {
                let v = d[c] + (src[c] - d[c]) * alpha[c];
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped to 0..=255"
                )]
                let v = v.round().clamp(0.0, 255.0) as u8;
                v
            };
            if let Some(p) =
                tiny_skia::PremultipliedColorU8::from_rgba(mix(0), mix(1), mix(2), dst.alpha())
            {
                pixels[index] = p;
            }
        }
    }
}

/// `v` cut to a whole pixel index within `0..=limit`.
fn clamp_floor(v: f32, limit: u32) -> u32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "clamped to the image"
    )]
    let i = v.floor().clamp(0.0, limit as f32) as u32;
    i
}
