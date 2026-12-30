//! ClearType sub-pixel text for the raster back end, as GDI draws it and
//! as Enterprise Architect's saved images contain it (FR-VIS-008).
//!
//! GDI ClearType samples a glyph six times per pixel across and once per
//! pixel down, at the sample centres, with no partial coverage: a sample is
//! in the glyph or not. The red, green and blue stripes of a pixel each
//! count the samples in a window one pixel wide centred on the stripe, so a
//! stripe's coverage is one of seven levels, 0 to 6 sixths. Each colour
//! channel then blends the text colour with the background by its own
//! coverage, in a space of gamma 1.2. Vertical edges therefore carry
//! coloured fringes (orange on the left of a dark stem, blue on its right)
//! and horizontal edges stay sharp. The model reproduces Enterprise
//! Architect's text pixels exactly where the glyph outlines agree: black on
//! white gives only the channel values 00, 3A, 66, 90, B6, DB and FF.
//!
//! Only the raster back end can draw this way: the web canvas fills glyph
//! outlines with grey-scale anti-aliasing, and SVG leaves text to the
//! viewer. See decision 0007.

use oa_notation::Color;

/// Samples per pixel across.
const SAMPLES: u32 = 6;
/// Samples per colour stripe.
const STRIPE: isize = 2;
/// Samples a stripe counts: one pixel's worth, centred on the stripe.
const WINDOW: isize = 6;
/// The gamma of the space GDI blends ClearType coverage in.
const GAMMA: f32 = 1.2;
/// What each coverage level, 0 to 6 sixths, gives for black text on white
/// in Enterprise Architect's images: close to the sixths blended at
/// [`GAMMA`], but no one gamma gives all of them.
const BLACK_ON_WHITE: [u8; 7] = [0xFF, 0xDB, 0xB6, 0x90, 0x66, 0x3A, 0x00];

/// Fills `paths` (in device pixels, from whole pixel origins) in `color`
/// onto `pixmap` with GDI ClearType coverage, limited by `clip` when given.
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
    // One pixel of margin on each side takes the stripe windows' reach.
    let x0 = clamp_floor(bounds.left(), pw).saturating_sub(1);
    let y0 = clamp_floor(bounds.top(), ph);
    let x1 = (clamp_floor(bounds.right(), pw) + 2).min(pw);
    let y1 = (clamp_floor(bounds.bottom(), ph) + 1).min(ph);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let Some(mut mask) = tiny_skia::Mask::new(w * SAMPLES, h) else {
        return;
    };
    #[expect(
        clippy::cast_precision_loss,
        reason = "pixel offsets are far below 2^24"
    )]
    let place = tiny_skia::Transform::from_row(
        SAMPLES as f32,
        0.0,
        0.0,
        1.0,
        -((SAMPLES * x0) as f32),
        -(y0 as f32),
    );
    // Without anti-aliasing a sample is covered when its centre is inside.
    for p in paths {
        mask.fill_path(p, tiny_skia::FillRule::Winding, false, place);
    }
    let samples = mask.data();
    let row_len = (w * SAMPLES) as usize;
    let clip_data = clip.map(tiny_skia::Mask::data);
    let linear = |v: u8| (f32::from(v) / 255.0).powf(GAMMA);
    let src = [linear(color.r), linear(color.g), linear(color.b)];
    let opacity = f32::from(color.a) / 255.0;
    // The weight of the text colour at each level in the blending space.
    let weights = BLACK_ON_WHITE.map(|v| 1.0 - linear(v));
    let pixels = pixmap.pixels_mut();
    for y in 0..h as usize {
        let row = &samples[y * row_len..(y + 1) * row_len];
        let covered = |i: isize| {
            usize::try_from(i)
                .ok()
                .and_then(|i| row.get(i))
                .is_some_and(|&v| v > 0)
        };
        for x in 0..w as usize {
            let index = (y0 as usize + y) * pw as usize + x0 as usize + x;
            let clip_factor = clip_data.map_or(1.0, |d| f32::from(d[index]) / 255.0);
            if clip_factor <= 0.0 {
                continue;
            }
            let mut alpha = [0.0f32; 3];
            let mut any = false;
            for (c, a) in alpha.iter_mut().enumerate() {
                #[expect(clippy::cast_possible_wrap, reason = "small image widths")]
                let centre = (SAMPLES as usize * x) as isize + STRIPE * c as isize + STRIPE / 2;
                let start = centre - WINDOW / 2;
                let count = (start..start + WINDOW).filter(|&i| covered(i)).count();
                *a = weights[count] * clip_factor * opacity;
                any |= count > 0;
            }
            if !any {
                continue;
            }
            let dst = pixels[index];
            let d = [dst.red(), dst.green(), dst.blue()];
            let mix = |c: usize| -> u8 {
                let v = linear(d[c]).mul_add(1.0 - alpha[c], src[c] * alpha[c]);
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "clamped to 0..=255"
                )]
                let v = (v.powf(1.0 / GAMMA) * 255.0).round().clamp(0.0, 255.0) as u8;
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws a vertical bar `left..right` pixels wide, black on white.
    fn bar(left: f32, right: f32) -> Vec<[u8; 3]> {
        let mut pixmap = tiny_skia::Pixmap::new(8, 3).unwrap();
        pixmap.fill(tiny_skia::Color::WHITE);
        let path = tiny_skia::PathBuilder::from_rect(
            tiny_skia::Rect::from_ltrb(left, 0.0, right, 3.0).unwrap(),
        );
        fill_text(&mut pixmap, &[path], Color::rgb(0, 0, 0), None);
        (0..8)
            .map(|x| {
                let p = pixmap.pixel(x, 1).unwrap();
                [p.red(), p.green(), p.blue()]
            })
            .collect()
    }

    #[test]
    fn fr_vis_008_cleartype_levels_are_gdis() {
        // A stem of 10 samples from a third of a pixel left of pixel 3, as
        // the "l" of a 15 pixel Calibri title in Enterprise Architect's
        // image: FFB666 000000 66B6FF.
        let row = bar(3.0 - 2.0 / 6.0, 4.0 + 2.0 / 6.0);
        assert_eq!(row[2], [0xFF, 0xB6, 0x66]);
        assert_eq!(row[3], [0x00, 0x00, 0x00]);
        assert_eq!(row[4], [0x66, 0xB6, 0xFF]);
        assert_eq!(row[1], [0xFF, 0xFF, 0xFF]);
        assert_eq!(row[5], [0xFF, 0xFF, 0xFF]);
        // Every level of black on white is one of GDI's seven.
        let levels = [0x00, 0x3A, 0x66, 0x90, 0xB6, 0xDB, 0xFF];
        for k in 0..12u8 {
            let row = bar(2.0 + f32::from(k) / 6.0, 3.5 + f32::from(k) / 6.0);
            for p in row {
                for v in p {
                    assert!(levels.contains(&v), "{v:02X}");
                }
            }
        }
    }

    #[test]
    fn fr_vis_008_cleartype_keeps_horizontal_edges_sharp() {
        let mut pixmap = tiny_skia::Pixmap::new(6, 6).unwrap();
        pixmap.fill(tiny_skia::Color::WHITE);
        let path = tiny_skia::PathBuilder::from_rect(
            tiny_skia::Rect::from_ltrb(0.0, 1.6, 6.0, 3.6).unwrap(),
        );
        fill_text(&mut pixmap, &[path], Color::rgb(0, 0, 0), None);
        let column: Vec<u8> = (0..6)
            .map(|y| pixmap.pixel(3, y).unwrap().green())
            .collect();
        assert_eq!(column, [0xFF, 0xFF, 0x00, 0x00, 0xFF, 0xFF]);
    }
}
